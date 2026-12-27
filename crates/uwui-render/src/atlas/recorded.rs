//! The changes of an atlas's textures on an interface that records them in the frames of its host:
//! the rule that such interfaces share, whatever they record.
//!
//! A frame recorded may never be submitted, while others, recorded before its host said so, read
//! what it was to write. So no frame counts on one before it: each records again every change that
//! no finished frame is known to have made, and a change is forgotten once a frame that recorded it
//! is finished. A glyph's image is thus copied once for each frame in flight when it comes, and
//! never after.

use super::{Atlas, Change};

/// The changes that no finished frame is known to have made.
pub(crate) struct Recorded {
    /// Each with the first frame that recorded it, since when every frame that recorded anything did:
    /// none for one that no frame did yet, or whose first frame was abandoned.
    ///
    /// A page's own change comes before those of its glyphs, and its frame is never a later one, so
    /// that a frame which starts a page anew also writes all that the page holds.
    changes: Vec<(Option<u64>, Change)>,
    /// The last frame that recorded them.
    last: Option<u64>,
}

impl Recorded {
    pub(crate) fn new() -> Self {
        Self {
            changes: Vec::new(),
            last: None,
        }
    }

    /// Takes the changes that `atlas` gives, and forgets those that a frame up to `finished`, the
    /// last one that the GPU has finished, made, and those of what has left the atlas: their room
    /// may be another's.
    pub(crate) fn take<T>(&mut self, atlas: &mut Atlas<T>, finished: u64) {
        self.changes.retain(|(first, change)| {
            first.is_none_or(|first| first > finished) && atlas.holds(change)
        });
        let new = atlas.take_changes().into_iter();
        self.changes.extend(new.map(|change| (None, change)));
    }

    /// The changes that a draw of the frame `frame` records before it reads the atlas, in their
    /// order: all of them, but for those that an earlier draw of the frame recorded. No two write
    /// one texel.
    pub(crate) fn lacking(&self, frame: u64) -> impl Iterator<Item = &Change> {
        let recorded = self.last == Some(frame);
        self.changes
            .iter()
            .filter(move |(first, _)| first.is_none() || !recorded)
            .map(|(_, change)| change)
    }

    /// Says that a draw of the frame `frame` recorded what that frame [lacked](Recorded::lacking).
    pub(crate) fn record(&mut self, frame: u64) {
        for (first, _) in &mut self.changes {
            first.get_or_insert(frame);
        }
        self.last = Some(frame);
    }

    /// Says that the frame `frame` is never submitted. What it recorded first is recorded again, and
    /// so is all that came after, in the pages that it was to start. Its number is never a later
    /// frame's, as the contract of the draws asks: that frame would pass for one that recorded.
    pub(crate) fn abandon(&mut self, frame: u64) {
        for (first, _) in &mut self.changes {
            first.take_if(|first| *first >= frame);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use uwui::text::Fonts;

    use super::*;
    use crate::atlas::tests::letters;
    use crate::atlas::{ATLAS_PAGE_SIZE, Placed};
    use crate::error::Error;

    /// A region of an image: its top left texel, its size, and its texels' bytes, row after row.
    struct Region {
        image: usize,
        corner: [u32; 2],
        size: [u32; 2],
        bytes: Vec<u8>,
    }

    /// What a frame records, in its order.
    enum Command {
        /// The image holds nothing that is known from there on.
        Forget(usize),
        Write(Region),
        /// A draw reads the region, which must hold those bytes.
        Read(Region),
    }

    /// The images of a GPU that runs its commands as they are submitted, a byte a texel: `UNKNOWN`
    /// where nothing wrote since the image was made or forgotten, no texel at all for an image that no
    /// command ever put in a layout.
    #[derive(Default)]
    struct Gpu(Vec<Vec<u8>>);

    /// No glyph is of this byte alone, and the texels around each are 0.
    const UNKNOWN: u8 = 0x5A;

    impl Gpu {
        fn run(&mut self, commands: Vec<Command>) {
            for command in commands {
                match command {
                    Command::Forget(image) => {
                        self.0[image] = vec![UNKNOWN; (ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE) as usize];
                    }
                    Command::Write(region) => {
                        for (row, bytes) in rows(&region) {
                            self.0[region.image][row].copy_from_slice(bytes);
                        }
                    }
                    Command::Read(region) => {
                        for (row, bytes) in rows(&region) {
                            assert!(self.0[region.image][row] == *bytes, "read by a draw");
                        }
                    }
                }
            }
        }
    }

    /// Each row of a region: its texels in its image, and their bytes.
    fn rows(region: &Region) -> impl Iterator<Item = (Range<usize>, &[u8])> {
        let ([x, y], [width, _]) = (region.corner, region.size);
        let rows = region.bytes.chunks_exact(width as usize).zip(y..);
        rows.map(move |(bytes, y)| {
            let start = (y * ATLAS_PAGE_SIZE + x) as usize;
            (start..start + bytes.len(), bytes)
        })
    }

    /// Frames of draws that ask for glyphs by chance, in an atlas of one page that holds a part of
    /// them: submitted at once or several later, dropped, the renderer hearing of it at once or once
    /// others are recorded; finished one by one or not for long; and a page refused now and then, or a
    /// draw that draws nothing. Whatever comes, each draw of each frame submitted reads its own glyphs.
    #[test]
    fn each_frame_submitted_reads_its_own_glyphs_whichever_are_dropped() {
        let mut fonts = Fonts::new();
        let glyphs = letters(&mut fonts);
        let page = u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE);
        let (mut reads, mut writes) = (0, 0);
        for seed in 1..=60u64 {
            // Numbers by chance, the same at each run (xorshift64).
            let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
            let mut chance = |among: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 32) % among
            };
            let mut atlas = Atlas::new(page);
            let mut recorded = Recorded::new();
            let mut gpu = Gpu::default();
            // The frames recorded that the host still holds; those that it dropped, and has not said;
            // the last one submitted, and the last one that the renderer is told is finished.
            let (mut held, mut dropped) = (Vec::new(), Vec::new());
            let (mut submitted, mut finished) = (0, 0);
            for frame in 1..=60u64 {
                let mut commands = Vec::new();
                for _ in 0..=chance(3) {
                    atlas.begin();
                    let mut asked = Vec::new();
                    for _ in 0..chance(9) {
                        let (key, size, bytes) = &glyphs[chance(glyphs.len() as u64) as usize];
                        let place = atlas.place(&fonts, *key, &mut Placed::default());
                        asked.extend(place.map(|place| (place, *size, bytes)));
                    }
                    let refused = chance(8) == 0;
                    let made = atlas.make_pages(
                        |_| {},
                        |_| {
                            if refused {
                                return Err(Error::DeviceLost);
                            }
                            gpu.0.push(Vec::new());
                            Ok(gpu.0.len() - 1)
                        },
                    );
                    if made.is_err() {
                        continue;
                    }
                    recorded.take(&mut atlas, finished);
                    if chance(8) == 0 {
                        // The draw has nothing to draw, or is refused.
                        continue;
                    }
                    let mut written: Vec<([u32; 2], [u32; 2])> = Vec::new();
                    for change in recorded.lacking(frame) {
                        commands.push(match change {
                            &Change::NewPage { page, .. } => Command::Forget(*atlas.texture(page)),
                            Change::Glyph(glyph) => {
                                let start = [glyph.x, glyph.y];
                                let end = [glyph.x + glyph.width, glyph.y + glyph.height];
                                let apart = |(from, to): &([u32; 2], [u32; 2])| {
                                    (0..2).any(|axis| {
                                        end[axis] <= from[axis] || to[axis] <= start[axis]
                                    })
                                };
                                assert!(written.iter().all(apart), "a texel written twice");
                                written.push((start, end));
                                writes += 1;
                                Command::Write(Region {
                                    image: *atlas.texture(glyph.page),
                                    corner: start,
                                    size: [glyph.width, glyph.height],
                                    bytes: glyph.texels.clone(),
                                })
                            }
                        });
                    }
                    recorded.record(frame);
                    reads += asked.len();
                    commands.extend(asked.into_iter().map(|(place, size, bytes)| {
                        Command::Read(Region {
                            image: *atlas.texture(place.page),
                            corner: [place.x - 1, place.y - 1],
                            size,
                            bytes: bytes.clone(),
                        })
                    }));
                }
                held.push((frame, commands));
                // What the host does of the frames that it holds, the oldest first.
                while held.len() > 3 || (!held.is_empty() && chance(2) == 0) {
                    let (frame, commands) = held.remove(0);
                    if chance(4) == 0 {
                        dropped.push(frame);
                    } else {
                        gpu.run(commands);
                        submitted = frame;
                    }
                }
                // It says what it dropped before it says that a later frame is finished.
                let said = chance(3) == 0;
                if said {
                    dropped.drain(..).for_each(|frame| recorded.abandon(frame));
                }
                if dropped.is_empty() && chance(2) == 0 {
                    finished = submitted;
                }
            }
        }
        assert!(
            reads > 10_000 && writes > 10_000,
            "{reads} read, {writes} written"
        );
    }

    /// Once a frame that made them is finished, no change is recorded again.
    #[test]
    fn a_change_is_forgotten_once_a_frame_that_made_it_is_finished() {
        let mut fonts = Fonts::new();
        let glyphs = letters(&mut fonts);
        let mut atlas = Atlas::new(u64::from(ATLAS_PAGE_SIZE * ATLAS_PAGE_SIZE));
        let mut recorded = Recorded::new();
        // The frames 1 and 2 record all, the first is dropped, and the third records all once more.
        for (frame, finished, lacking) in [(1, 0, 2), (2, 0, 2), (3, 0, 2), (4, 2, 2), (5, 3, 0)] {
            atlas.begin();
            let place = atlas.place(&fonts, glyphs[0].0, &mut Placed::default());
            assert!(place.is_some());
            atlas
                .make_pages(|()| {}, |_| Ok::<_, Error>(()))
                .expect("made");
            recorded.take(&mut atlas, finished);
            // The page and its glyph.
            assert_eq!(recorded.lacking(frame).count(), lacking, "frame {frame}");
            recorded.record(frame);
            assert_eq!(
                recorded.lacking(frame).count(),
                0,
                "a second draw of {frame}"
            );
            if frame == 2 {
                recorded.abandon(1);
            }
        }
    }
}
