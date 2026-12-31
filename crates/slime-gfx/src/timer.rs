//! Timing the GPU's work: how long render passes take on the GPU, when the adapter can tell.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use crate::backed::Backed;
use crate::error::GfxError;
use crate::gpu::Gpu;
use crate::native::own;

/// How many timed submissions can be in flight with their times not read yet; beyond that,
/// passes go untimed until one is read.
const SLOTS: usize = 4;
/// Two timestamps per pass: its start and its end.
const QUERIES_PER_PASS: u32 = 2;
/// The most passes one submission can time: wgpu's query sets hold at most 4096 queries, two per
/// pass in each of the four slots.
const MAX_PASSES: u32 = 512;

/// Numbers the timers, so that a submission tells apart the timers its passes name.
static NEXT_ID: AtomicU64 = AtomicU64::new(0);

/// Measures how long render passes take on the GPU: a timestamp is written when a pass that
/// uses the timer ([`RenderPassDescriptor::timer`](crate::RenderPassDescriptor::timer),
/// [`DepthPassDescriptor::timer`](crate::DepthPassDescriptor::timer)) starts and ends, and read
/// back a few frames later, so that nothing waits for the GPU.
///
/// [`Gpu::create_timer`] gives one only when the adapter supports timestamp queries;
/// [`Gpu::can_time`] tells.
///
/// A timer times the passes of one submission ([`Gpu::submit`], or the single pass of
/// [`Gpu::render`]): the passes that name it are numbered from 0 in the order they are recorded,
/// up to the number it was created for, and [`latest`](Self::latest) gives each one's time. The
/// times a timer gives all come from the same submission. Timers are independent: the times of
/// two timers can come from different frames. On Vulkan, wgpu writes both timestamps once the
/// work before them is done, so a pass's time runs from the end of the previous work to the end of
/// the pass: the sum of a frame's pass times leaves out the gaps between submissions, and is not a
/// frame time.
///
/// At most four submissions can wait for their times: while four do, the passes of the next ones go
/// untimed.
pub struct GpuTimer {
    /// The identity of the device that created it, which each use checks.
    pub(crate) gpu: crate::gpu::GpuId,
    /// Tells this timer apart from the others in a submission.
    id: u64,
    /// The most passes one submission times; the others go untimed.
    passes: u32,
    /// For each slot, whether a submission has taken it and its times have not been read yet.
    in_flight: [Cell<bool>; SLOTS],
    times: Backed<WgpuTimes, OwnTimes>,
    /// The time of each pass of the latest submission whose times came back.
    latest: Box<[Cell<Option<Duration>>]>,
}

/// How wgpu times.
struct WgpuTimes {
    query_set: wgpu::QuerySet,
    slots: Vec<Slot>,
    /// The slots whose readback is mapped, sent by wgpu's callbacks with how many passes each
    /// timed.
    mapped: mpsc::Receiver<(usize, u32)>,
    sender: mpsc::Sender<(usize, u32)>,
    /// Nanoseconds per timestamp tick.
    period: f32,
}

/// The buffers of one timed submission.
struct Slot {
    /// Where the timestamps are resolved.
    resolve: wgpu::Buffer,
    /// Where they are copied for the CPU to read.
    readback: wgpu::Buffer,
}

/// How the engine's own backend times.
struct OwnTimes {
    device: Arc<own::Device>,
    queries: Arc<own::Queries>,
    /// What was submitted since the last look.
    submitted: mpsc::Receiver<Sent>,
    sender: mpsc::Sender<Sent>,
    /// What had not ended at the last look, the oldest first.
    waiting: RefCell<VecDeque<Sent>>,
}

/// A timed submission on its way.
#[derive(Clone, Copy)]
struct Sent {
    slot: usize,
    timed: u32,
    number: own::Number,
}

impl Gpu {
    /// Whether the adapter can time its work: whether it supports timestamp queries. lavapipe,
    /// RADV and WARP do; `crates/slime-gfx/tests/timing.rs` prints the answer for the adapter it
    /// runs on.
    pub fn can_time(&self) -> bool {
        match &self.way {
            Backed::Wgpu(wgpu) => wgpu
                .device
                .features()
                .contains(wgpu::Features::TIMESTAMP_QUERY),
            Backed::Own(device) => device.clock.is_some(),
        }
    }

    /// Creates a timer for up to `passes` passes per submission, or `None` when the adapter
    /// cannot time its work ([`Gpu::can_time`]). `label` names its GPU objects in error messages
    /// and in GPU capture tools.
    ///
    /// # Errors
    ///
    /// [`GfxError::OutOfMemory`] if the GPU's memory cannot hold its queries and buffers, and
    /// [`GfxError::DeviceLost`] once the device is lost ([`Gpu::check`]): nothing is created then.
    ///
    /// # Panics
    ///
    /// If `passes` is 0 or more than 512: wgpu's query sets hold at most 4096 queries, two per pass
    /// in each of the four submissions a timer can have in flight.
    #[track_caller]
    pub fn create_timer(&self, label: &str, passes: u32) -> Result<Option<GpuTimer>, GfxError> {
        assert!(
            (1..=MAX_PASSES).contains(&passes),
            "timer `{label}` for {passes} passes per submission; a timer times 1 to {MAX_PASSES}"
        );
        if !self.can_time() {
            return Ok(None);
        }
        let times = match &self.way {
            Backed::Wgpu(wgpu) => {
                let make = || create_timer_objects(&wgpu.device, label, passes);
                let (query_set, slots) = self.create(label, make)?;
                let (sender, mapped) = mpsc::channel();
                Backed::Wgpu(WgpuTimes {
                    query_set,
                    slots,
                    mapped,
                    sender,
                    period: wgpu.queue.timestamp_period(),
                })
            }
            Backed::Own(device) => {
                let make = || device.create_queries(label, passes * SLOTS as u32);
                let queries = Arc::new(self.make(label, make)?);
                let (sender, submitted) = mpsc::channel();
                Backed::Own(OwnTimes {
                    device: Arc::clone(device),
                    queries,
                    submitted,
                    sender,
                    waiting: RefCell::default(),
                })
            }
        };
        Ok(Some(GpuTimer {
            gpu: self.id,
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            passes,
            in_flight: Default::default(),
            times,
            latest: (0..passes).map(|_| Cell::new(None)).collect(),
        }))
    }
}

/// The query set and the slots of a timer for `passes` passes per submission.
fn create_timer_objects(
    device: &wgpu::Device,
    label: &str,
    passes: u32,
) -> (wgpu::QuerySet, Vec<Slot>) {
    let query_set = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some(label),
        ty: wgpu::QueryType::Timestamp,
        count: QUERIES_PER_PASS * passes * SLOTS as u32,
    });
    let size = u64::from(QUERIES_PER_PASS * passes * wgpu::QUERY_SIZE);
    let slots = (0..SLOTS)
        .map(|_| Slot {
            resolve: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("{label} timestamps")),
                size,
                usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            }),
            readback: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(&format!("{label} timestamps readback")),
                size,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            }),
        })
        .collect();
    (query_set, slots)
}

impl GpuTimer {
    /// The time the GPU took for pass `pass` (from 0, in the order the passes that name this timer
    /// were recorded) of the latest submission whose times have come back: `None` until the first
    /// one does, and for a pass that this submission did not time; the time before, for a pass during
    /// which the GPU's counter started again from zero, about once an hour on some. A time comes back once wgpu has
    /// seen that the GPU finished the submission, which it checks whenever work is submitted (by
    /// the next frame's passes, for example) and in [`Gpu::wait_idle`]: a frame or more after it.
    /// Reading takes no time worth measuring and never waits for the GPU.
    ///
    /// # Panics
    ///
    /// If `pass` is not below the number of passes the timer was created for.
    pub fn latest(&self, pass: usize) -> Option<Duration> {
        match &self.times {
            Backed::Wgpu(times) => self.look_by_wgpu(times),
            Backed::Own(times) => self.look(times),
        }
        self.latest[pass].get()
    }

    /// Reads the times that have come back through wgpu.
    fn look_by_wgpu(&self, times: &WgpuTimes) {
        // The callbacks of the readbacks run when work is submitted. Polling the device here would
        // run them sooner, but wgpu treats a poll that finds a lost Vulkan device as fatal, and
        // panics, where a submission only reports the loss (ADR-0022).
        while let Ok((index, timed)) = times.mapped.try_recv() {
            let slot = &times.slots[index];
            match slot.readback.get_mapped_range(..) {
                Ok(mapped) => {
                    let timestamp = |at: usize| {
                        let bytes: [u8; 8] = mapped[at..at + 8].try_into().unwrap_or([0; 8]);
                        u64::from_le_bytes(bytes)
                    };
                    for (pass, latest) in self.latest.iter().enumerate() {
                        if pass >= timed as usize {
                            latest.set(None);
                            continue;
                        }
                        let (start, end) = (timestamp(16 * pass), timestamp(16 * pass + 8));
                        // A counter of 36 bits, as Intel's, wraps about once an hour: a pass that
                        // ends before it starts keeps its time before.
                        if let Some(ticks) = end.checked_sub(start) {
                            let nanoseconds = ticks as f64 * f64::from(times.period);
                            latest.set(Some(Duration::from_nanos(nanoseconds as u64)));
                        }
                    }
                }
                // wgpu reports the readback as mapped but refuses to give it: nothing to read.
                Err(_) => tracing::debug!("a timed submission could not be read back"),
            }
            slot.readback.unmap();
            self.in_flight[index].set(false);
        }
    }

    /// Reads the times that have come back through the engine's own backend.
    fn look(&self, times: &OwnTimes) {
        let mut waiting = times.waiting.borrow_mut();
        waiting.extend(times.submitted.try_iter());
        let has_ended = |sent: &mut Sent| times.device.has_ended(sent.number) == Ok(true);
        while let Some(Sent { slot, timed, .. }) = waiting.pop_front_if(has_ended) {
            if let Some(read) = times.queries.read(slot as u32 * self.passes, timed) {
                let mut read = read.into_iter();
                for latest in &self.latest {
                    latest.set(read.next());
                }
            }
            self.in_flight[slot].set(false);
        }
    }

    /// Tells this timer apart from the others in a submission.
    pub(crate) fn id(&self) -> u64 {
        self.id
    }

    /// Takes a slot for the passes of a submission: what times them and reads their timestamps
    /// back once submitted; `None` when every slot is in flight.
    pub(crate) fn time_submission(&self) -> Option<TimedSubmission> {
        let slot = self.in_flight.iter().position(|taken| !taken.get())?;
        self.in_flight[slot].set(true);
        let by = match &self.times {
            Backed::Wgpu(times) => {
                let Slot { resolve, readback } = &times.slots[slot];
                Backed::Wgpu(TimedByWgpu {
                    query_set: times.query_set.clone(),
                    resolve: resolve.clone(),
                    readback: readback.clone(),
                    sender: times.sender.clone(),
                })
            }
            Backed::Own(times) => Backed::Own((Arc::clone(&times.queries), times.sender.clone())),
        };
        Some(TimedSubmission {
            timer: self.id,
            by,
            slot,
            passes: self.passes,
            timed: 0,
        })
    }
}

/// The passes of one submission that a timer times, recorded and not submitted yet.
pub(crate) struct TimedSubmission {
    /// The [`GpuTimer::id`] of the timer.
    pub(crate) timer: u64,
    by: Backed<TimedByWgpu, (Arc<own::Queries>, mpsc::Sender<Sent>)>,
    slot: usize,
    /// The most passes it times.
    passes: u32,
    /// The passes timed so far.
    timed: u32,
}

/// What wgpu needs of the timer until the submission's times come back.
struct TimedByWgpu {
    query_set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    readback: wgpu::Buffer,
    sender: mpsc::Sender<(usize, u32)>,
}

impl TimedSubmission {
    /// The number among the timer's of the next pass that names it, or `None` once the timer's number of
    /// passes is timed: that pass goes untimed.
    fn next(&mut self) -> Option<u32> {
        if self.timed == self.passes {
            return None;
        }
        self.timed += 1;
        Some(self.slot as u32 * self.passes + self.timed - 1)
    }

    /// The timestamps that the [`next`](Self::next) pass writes, by the engine's own backend.
    pub(crate) fn next_pair(&mut self) -> Option<own::Pair> {
        let pass = self.next()?;
        let (queries, _) = self.by.own();
        Some(queries.pair(pass))
    }

    /// Says that the passes were submitted, by the engine's own backend, as `number`.
    pub(crate) fn sent(self, number: own::Number) {
        let (_, sender) = self.by.own();
        // The timer may be gone by then: nobody reads its times.
        let _ = sender.send(Sent {
            slot: self.slot,
            timed: self.timed,
            number,
        });
    }

    /// The timestamps that the [`next`](Self::next) pass writes, by wgpu.
    pub(crate) fn next_pass(&mut self) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let first = QUERIES_PER_PASS * self.next()?;
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &self.by.wgpu().query_set,
            beginning_of_pass_write_index: Some(first),
            end_of_pass_write_index: Some(first + 1),
        })
    }

    /// Records, after the submission's passes, the copy of their timestamps into the readback
    /// buffer.
    pub(crate) fn resolve(&self, encoder: &mut wgpu::CommandEncoder) {
        let first = QUERIES_PER_PASS * self.slot as u32 * self.passes;
        let queries = QUERIES_PER_PASS * self.timed;
        let by = self.by.wgpu();
        encoder.resolve_query_set(&by.query_set, first..first + queries, &by.resolve, 0);
        encoder.copy_buffer_to_buffer(
            &by.resolve,
            0,
            &by.readback,
            0,
            u64::from(queries * wgpu::QUERY_SIZE),
        );
    }

    /// Asks for the readback to be mapped once the submitted work is done; the callback reports it
    /// to [`GpuTimer::latest`].
    pub(crate) fn map(self) {
        let (slot, timed) = (self.slot, self.timed);
        let TimedByWgpu {
            readback, sender, ..
        } = self.by.wgpu();
        let sender = sender.clone();
        readback.map_async(wgpu::MapMode::Read, .., move |result| {
            // The timer may be gone by then; a slot that nobody reads is no loss.
            if result.is_ok() {
                let _ = sender.send((slot, timed));
            }
        });
    }
}

impl std::fmt::Debug for GpuTimer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GpuTimer")
            .field("passes", &self.passes)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::both_ways;
    use crate::{ColorTarget, RenderPassDescriptor, TextureFormat};
    use slime_color::LinearColor;

    #[test]
    fn passes_beyond_the_slots_go_untimed_until_reading_frees_them() {
        for gpu in both_ways() {
            let Some(timer) = gpu
                .create_timer("slots", 1)
                .expect("the GPU has memory for it")
            else {
                eprintln!("adapter `{}` cannot time its work", gpu.adapter_name());
                continue;
            };
            let target = gpu
                .create_render_target("timed", 4, 4, TextureFormat::Rgba8UnormSrgb)
                .expect("the GPU has memory for it");
            let targets = [ColorTarget::cleared(&target, LinearColor::BLACK)];
            let pass = RenderPassDescriptor::new(&targets).with_timer(&timer);
            let in_flight = || timer.in_flight.iter().filter(|slot| slot.get()).count();

            // One pass more than there are slots, none of them read: the last finds every slot
            // waiting for its time, and goes untimed rather than map a readback whose map is pending,
            // which wgpu would reject.
            for _ in 0..=SLOTS {
                gpu.render(&pass, |_pass| {});
            }
            assert_eq!(in_flight(), SLOTS, "every slot waits for its time");

            gpu.wait_idle().expect("the GPU finishes the passes");
            assert!(timer.latest(0).is_some(), "the times have come back");
            assert_eq!(in_flight(), 0, "reading them frees every slot");

            gpu.render(&pass, |_pass| {});
            assert_eq!(in_flight(), 1, "a freed slot times the next pass");
            gpu.wait_idle().expect("the GPU finishes the pass");
            // `latest` still gives the time read before, so only the slot shows this one was read.
            timer.latest(0);
            assert_eq!(in_flight(), 0, "reading its time frees the slot again");
        }
    }

    #[test]
    fn one_slot_times_the_passes_of_a_submission_up_to_the_timer_s_number() {
        for gpu in both_ways() {
            let Some(timer) = gpu
                .create_timer("passes", 2)
                .expect("the GPU has memory for it")
            else {
                eprintln!("adapter `{}` cannot time its work", gpu.adapter_name());
                continue;
            };
            let target = gpu
                .create_render_target("timed", 4, 4, TextureFormat::Rgba8UnormSrgb)
                .expect("the GPU has memory for it");
            let targets = [ColorTarget::cleared(&target, LinearColor::BLACK)];
            let pass = RenderPassDescriptor::new(&targets).with_timer(&timer);
            let in_flight = || timer.in_flight.iter().filter(|slot| slot.get()).count();

            // Three passes for a timer of two: one slot, the third pass untimed.
            gpu.submit("three passes", |commands| {
                for _ in 0..3 {
                    commands.render(&pass, |_pass| {});
                }
                assert_eq!(in_flight(), 1, "one slot for the whole submission");
            });
            gpu.wait_idle().expect("the GPU finishes the passes");
            assert!(timer.latest(0).is_some() && timer.latest(1).is_some());
            assert_eq!(in_flight(), 0, "reading the times frees the slot");

            // A submission of one pass: the second pass's time goes with the older submission.
            gpu.render(&pass, |_pass| {});
            gpu.wait_idle().expect("the GPU finishes the pass");
            assert!(timer.latest(0).is_some());
            assert_eq!(
                timer.latest(1),
                None,
                "the latest submission timed one pass"
            );
        }
    }
}
