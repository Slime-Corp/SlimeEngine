//! What the GPU reads of each draw while its frame is in flight, kept by the number that the host
//! gave the frame, and used again once the host says that the GPU has finished it: the rule that
//! the paths that call a graphics interface themselves share, whatever a slot holds there, with what
//! each of their draws does first ([`Slots::begin`]).

use std::time::Duration;

use slime_color::LinearColor;

use super::{Canvas, CanvasStats, Drawn, MAX_CANVAS_ITEMS};
use crate::error::Error;

/// The most draws of one renderer that the GPU has not finished: the frames that a host keeps in
/// flight times the draws of each. Past them, a draw is refused with [`Error::OutOfMemory`], so that
/// a host that never says what is finished does not fill the memory.
pub const MAX_DRAWS_IN_FLIGHT: usize = 256;

/// How many draws a free slot is kept for once none takes it: what a burst asked for, more draws in
/// flight or larger ones, is let go after it. Counted in draws, so that a renderer at rest does
/// nothing: about four seconds of an animation at 240 frames a second. A slot that a draw needs only
/// now and then is made again once in so many draws at most.
const KEPT_FOR: u64 = 1000;

/// The slots of a renderer: one for each draw in flight, made when none is free and dropped once no
/// draw takes it anymore, each holding a `Held`, what one draw reads.
pub(crate) struct Slots<Held: Hold> {
    slots: Vec<Slot<Held>>,
    /// How many draws it has given a slot to.
    draws: u64,
    /// The time of the latest draw whose time came back, and that draw's place among them.
    latest: Option<(u64, Duration)>,
    warned_of_items: bool,
}

/// What a slot holds for its draw, on one graphics interface.
pub(crate) trait Hold {
    /// What a draw keeps until its frame is finished, and no longer: the view of its target.
    type Kept;

    /// The bytes that its store holds.
    fn size(&self) -> u64;

    /// How long the GPU took for its draw, now finished, or for the one before it in the same slot,
    /// where the interface tells a time late; none where it is not known.
    ///
    /// # Errors
    ///
    /// [`Error::DeviceLost`], as the driver may say when it is asked.
    fn time(&self) -> Result<Option<Duration>, Error>;
}

/// Whether a store of `held` bytes is of a size for a draw that asks for `length`: it holds them, and
/// is not many times as large, so that what one draw alone asked for, a burst of glyphs, is not kept
/// for ever. Small ones are kept, whose making again costs more than their memory.
pub(crate) fn fits(held: u64, length: u64) -> bool {
    const SMALL: u64 = 1 << 20;
    held >= length && (held <= SMALL || held / 8 <= length)
}

/// The place of one draw.
pub(crate) struct Slot<Held: Hold> {
    /// The frame that the GPU has not finished and that reads it, with what the draw keeps until
    /// then; none while the slot is free, when alone it is written.
    flight: Option<(u64, Held::Kept)>,
    /// The place of its latest draw among the renderer's.
    draw: u64,
    pub(crate) held: Held,
}

impl<Held: Hold> Slots<Held> {
    pub(crate) fn new() -> Self {
        Self {
            slots: Vec::new(),
            draws: 0,
            latest: None,
            warned_of_items: false,
        }
    }

    /// Begins a draw of `canvas` in the frame `frame`, given `images` images, once the slots of the
    /// frames up to `finished`, the last that the GPU has finished, are free: what it draws, and what
    /// it says of it. Where the target is `fresh`, holding nothing to keep, the pass clears it first,
    /// to opaque black unless the canvas gives its window's color. A canvas that draws nothing takes
    /// no pass otherwise ([`CanvasStats::passes`]), and its draw ends there.
    ///
    /// # Errors
    ///
    /// Those of [`Hold::time`].
    ///
    /// # Panics
    ///
    /// If `frame` is not above `finished`. If an item drawn reads an image that is not below `images`.
    pub(crate) fn begin<'c>(
        &mut self,
        canvas: &'c Canvas,
        images: usize,
        fresh: bool,
        frame: u64,
        finished: u64,
    ) -> Result<(Drawn<'c>, CanvasStats), Error> {
        assert!(
            frame > finished,
            "a canvas is drawn in the frame {frame}, which the GPU has finished: the last one is \
             {finished}"
        );
        let mut drawn = canvas.drawn(MAX_CANVAS_ITEMS, images);
        if fresh {
            drawn.clear.get_or_insert(LinearColor::rgb(0.0, 0.0, 0.0));
        }
        drawn.warn_of_items(MAX_CANVAS_ITEMS, &mut self.warned_of_items);
        self.finish(finished)?;
        let stats = CanvasStats {
            items: drawn.count(),
            left_out: drawn.left_out,
            draws: drawn.batches.len(),
            passes: usize::from(drawn.draws()),
            gpu_time: self.latest(),
        };
        Ok((drawn, stats))
    }

    /// Frees the slots of the frames up to `finished`, their times read: what they hold is written, or
    /// dropped, from then on. Its caller has its host's word, in the contract of its `draw`, that the
    /// GPU has finished them.
    ///
    /// # Errors
    ///
    /// Those of [`Hold::time`].
    pub(crate) fn finish(&mut self, finished: u64) -> Result<(), Error> {
        for slot in &mut self.slots {
            if slot
                .flight
                .take_if(|(frame, _)| *frame <= finished)
                .is_none()
            {
                continue;
            }
            if let Some(time) = slot.held.time()?
                && self.latest.is_none_or(|(draw, _)| draw < slot.draw)
            {
                self.latest = Some((slot.draw, time));
            }
        }
        Ok(())
    }

    /// Frees the slots of the frame `frame`, whose draws the GPU will never see, by its host's word.
    pub(crate) fn abandon(&mut self, frame: u64) {
        for slot in &mut self.slots {
            slot.flight.take_if(|(of, _)| *of == frame);
        }
    }

    /// Whether a draw of a frame up to `frame`, after `finished`, the last that the GPU has finished,
    /// is in flight: whether what those draws read is still read.
    #[cfg(any(
        feature = "vulkan",
        all(feature = "d3d12", windows),
        all(feature = "metal", target_os = "macos"),
        test
    ))]
    pub(crate) fn read_up_to(&self, frame: u64, finished: u64) -> bool {
        self.slots.iter().any(|slot| {
            slot.flight
                .as_ref()
                .is_some_and(|(of, _)| (finished + 1..=frame).contains(of))
        })
    }

    /// The time of the latest draw whose time came back.
    pub(crate) fn latest(&self) -> Option<Duration> {
        self.latest.map(|(_, time)| time)
    }

    /// A free slot for a store of `length` bytes: the smallest that holds it, else the largest one,
    /// which `fit` grows, else a new one, which `make` makes. `fit` is given every slot found, so that
    /// it makes smaller a store that is no longer of a [size](fits) for its draws, and looks at the rest
    /// of what the draw asks. In a steady frame, each draw finds one as it is, and nothing is allocated.
    /// The free slots that no draw has taken for [`KEPT_FOR`] draws are dropped.
    ///
    /// # Errors
    ///
    /// Those of `fit` and `make`, and [`Error::OutOfMemory`] once [`MAX_DRAWS_IN_FLIGHT`] are taken.
    pub(crate) fn free(
        &mut self,
        length: u64,
        fit: impl FnOnce(&mut Held) -> Result<(), Error>,
        make: impl FnOnce() -> Result<Held, Error>,
    ) -> Result<&mut Slot<Held>, Error> {
        let draws = self.draws;
        self.slots
            .retain(|slot| slot.flight.is_some() || draws - slot.draw < KEPT_FOR);
        let free = self
            .slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.flight.is_none())
            .min_by_key(|(_, slot)| {
                let held = slot.held.size();
                let grows = held < length;
                (grows, if grows { u64::MAX - held } else { held })
            })
            .map(|(index, _)| index);
        let index = match free {
            Some(index) => {
                fit(&mut self.slots[index].held)?;
                index
            }
            None if self.slots.len() < MAX_DRAWS_IN_FLIGHT => {
                self.slots.push(Slot {
                    flight: None,
                    draw: 0,
                    held: make()?,
                });
                self.slots.len() - 1
            }
            None => {
                tracing::warn!(
                    "{MAX_DRAWS_IN_FLIGHT} draws of a canvas are in flight, and none more is taken: \
                     the host does not say which frames the GPU has finished"
                );
                return Err(Error::OutOfMemory {
                    label: "canvas items".to_owned(),
                });
            }
        };
        self.draws += 1;
        let slot = &mut self.slots[index];
        slot.draw = self.draws;
        Ok(slot)
    }
}

impl<Held: Hold> Slot<Held> {
    /// Takes the slot for the frame `frame`, whose draw keeps `kept`: it is free again once the host
    /// says that the GPU has finished that frame.
    pub(crate) fn take(&mut self, frame: u64, kept: Held::Kept) {
        self.flight = Some((frame, kept));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slot of a test: the bytes that it holds, and the time that its draw takes.
    struct Held(u64, Option<Duration>);

    impl Hold for Held {
        type Kept = ();

        fn size(&self) -> u64 {
            self.0
        }

        fn time(&self) -> Result<Option<Duration>, Error> {
            Ok(self.1)
        }
    }

    /// Takes a slot of `length` bytes in the frame `frame`, and says how large it is.
    fn take(slots: &mut Slots<Held>, frame: u64, length: u64) -> Result<u64, Error> {
        let time = Some(Duration::from_nanos(frame));
        let slot = slots.free(
            length,
            |held| {
                *held = Held(held.0.max(length), time);
                Ok(())
            },
            || Ok(Held(length, time)),
        )?;
        slot.take(frame, ());
        Ok(slot.held.0)
    }

    #[test]
    fn a_slot_is_used_again_once_its_frame_is_finished_and_the_smallest_that_holds_the_draw() {
        let mut slots = Slots::new();
        for (frame, length) in [(1, 10), (2, 30), (3, 20)] {
            assert_eq!(take(&mut slots, frame, length), Ok(length));
        }
        assert_eq!(slots.slots.len(), 3, "none is finished");
        slots.finish(3).expect("finished");
        assert_eq!(slots.latest(), Some(Duration::from_nanos(3)));
        assert_eq!(
            take(&mut slots, 4, 15),
            Ok(20),
            "the smallest that holds it"
        );
        assert_eq!(take(&mut slots, 4, 40), Ok(40), "the largest one, grown");
        assert_eq!(slots.slots.len(), 3);
        // Taken by the frame 4, which is dropped: free again, its times unknown.
        slots.abandon(4);
        assert_eq!(take(&mut slots, 5, 40), Ok(40));
        assert_eq!(slots.latest(), Some(Duration::from_nanos(3)));
        assert_eq!(slots.slots.len(), 3);
    }

    /// The first slot is taken again by the third draw, while the second one's is in flight: it comes
    /// before it among the slots, and after it among the draws.
    #[test]
    fn the_time_told_is_the_latest_draw_s_whatever_the_order_of_the_slots() {
        let mut slots = Slots::new();
        for (frame, finished) in [(1, 0), (2, 0), (3, 1)] {
            slots.finish(finished).expect("finished");
            take(&mut slots, frame, 10).expect("a slot");
        }
        let draws = [slots.slots[0].draw, slots.slots[1].draw];
        assert_eq!((slots.slots.len(), draws), (2, [3, 2]));
        assert_eq!(slots.latest(), Some(Duration::from_nanos(1)));
        slots.finish(3).expect("finished");
        assert_eq!(slots.latest(), Some(Duration::from_nanos(3)));
    }

    /// Large draws, three in flight, then small ones, two at a time: the third slot goes with what it
    /// holds, and no other is made.
    #[test]
    fn a_slot_that_no_draw_takes_anymore_is_dropped() {
        let mut slots = Slots::new();
        for frame in 1..=3 {
            take(&mut slots, frame, 100).expect("a slot");
        }
        for frame in 4..=KEPT_FOR + 10 {
            // Two are in flight as the next is drawn: this one's and the one's before it.
            slots.finish(frame - 2).expect("finished");
            take(&mut slots, frame, 1).expect("a slot");
            let kept = if slots.draws <= KEPT_FOR + 3 { 3 } else { 2 };
            assert_eq!(slots.slots.len(), kept, "after {} draws", slots.draws);
        }
    }

    /// Two draws in flight, once in as many draws as a slot is kept for: the second slot stays.
    #[test]
    fn a_slot_taken_now_and_then_is_kept() {
        let mut slots = Slots::new();
        let mut frame = 0;
        let mut made = 0;
        for _ in 0..3 {
            for in_flight in 0..KEPT_FOR {
                frame += 1;
                // The first two of the round are in flight together.
                let finished = if in_flight == 1 { frame - 2 } else { frame - 1 };
                slots.finish(finished).expect("finished");
                let slot = slots
                    .free(
                        1,
                        |_| Ok(()),
                        || {
                            made += 1;
                            Ok(Held(1, None))
                        },
                    )
                    .expect("a slot");
                slot.take(frame, ());
            }
        }
        assert_eq!((made, slots.slots.len()), (2, 2));
    }

    #[test]
    fn a_store_many_times_what_its_draw_asks_is_not_kept_but_for_a_small_one() {
        const MIB: u64 = 1 << 20;
        assert!(!fits(100, 101), "too small");
        assert!(fits(MIB, 1), "small");
        assert!(fits(16 * MIB, 2 * MIB));
        assert!(!fits(16 * MIB, 2 * MIB - 1));
    }

    #[test]
    fn what_a_frame_reads_is_read_until_it_is_finished_or_abandoned() {
        let mut slots = Slots::new();
        for frame in [2, 4, 4] {
            take(&mut slots, frame, 10).expect("a slot");
        }
        assert!(!slots.read_up_to(1, 0));
        assert!(slots.read_up_to(3, 1));
        assert!(!slots.read_up_to(3, 2), "the frame 2 is finished");
        assert!(slots.read_up_to(4, 2));
        slots.abandon(4);
        assert!(!slots.read_up_to(4, 2), "the frame 4 is dropped");
    }

    #[test]
    fn a_host_that_never_says_what_is_finished_is_refused_a_draw() {
        let mut slots = Slots::new();
        for frame in 0..MAX_DRAWS_IN_FLIGHT as u64 {
            take(&mut slots, frame + 1, 1).expect("a slot");
        }
        assert!(matches!(
            take(&mut slots, 1000, 1),
            Err(Error::OutOfMemory { .. })
        ));
        slots.finish(1).expect("finished");
        take(&mut slots, 1000, 1).expect("one is free");
    }
}
