//! The open device: its queue, the frames in flight, the wait for the GPU, and its loss.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fmt::Display;
use std::ptr::NonNull;
use std::rc::Rc;
use std::task::Poll;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::ns_string;
use objc2_metal::{MTLCommandBuffer, MTLCommandQueue, MTLCopyAllDevices, MTLDevice};
use uwui_render::metal;

use super::super::GpuError;

/// The frames that the GPU may have unfinished at once, every window's together: one that it draws,
/// and one that the program records meanwhile.
pub(super) const FRAMES: usize = 2;

/// How long a frame waits for the GPU before it is put off.
pub(super) const PATIENCE: Duration = Duration::from_secs(1);

/// The pause between two questions to Metal while a frame waits for the GPU, which happens only where
/// the GPU is late by two frames: Metal's own wait (`waitUntilCompleted`) has no limit.
const PAUSE: Duration = Duration::from_micros(100);

/// A frame of the interface: its number, from 1, and the commands that draw it, which retain what they
/// use until the GPU has ended them.
#[derive(Debug)]
pub(super) struct Frame {
    pub(super) number: u64,
    pub(super) commands: Retained<ProtocolObject<dyn MTLCommandBuffer>>,
}

/// An open device, its queue and its frames, numbered in the order in which they are committed.
pub(super) struct Open {
    pub(super) device: Retained<ProtocolObject<dyn MTLDevice>>,
    pub(super) queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    /// The frames committed, the oldest first, until Metal says how each ended.
    in_flight: RefCell<VecDeque<Frame>>,
    /// The last frame begun.
    begun: Cell<u64>,
    /// The last frame that the GPU has finished with all those before it, none of which failed.
    finished: Cell<u64>,
    lost: Cell<bool>,
}

impl Open {
    /// Opens `device`.
    pub(super) fn new(
        device: Retained<ProtocolObject<dyn MTLDevice>>,
    ) -> Result<Rc<Self>, GpuError> {
        let queue = device
            .newCommandQueue()
            .ok_or_else(|| GpuError("Metal gives no queue of commands".to_owned()))?;
        queue.setLabel(Some(ns_string!("uwui-desktop")));
        Ok(Rc::new(Self {
            device,
            queue,
            in_flight: RefCell::default(),
            begun: Cell::new(0),
            finished: Cell::new(0),
            lost: Cell::new(false),
        }))
    }

    /// Whether the device is lost: nothing more is drawn with it. A frame that failed is heard here.
    pub(super) fn lost(&self) -> bool {
        self.hear();
        self.lost.get()
    }

    /// The device is lost, for `cause`.
    pub(super) fn lose(&self, cause: impl Display) {
        if !self.lost.replace(true) {
            tracing::error!(%cause, "the GPU's device is lost");
        }
    }

    /// Loses the device if its GPU was unplugged from the Mac. A window's layer that gives no image is the
    /// one sign of it where no frame is in flight, for none is then drawn, whose failure would tell.
    pub(super) fn check_plugged(&self) {
        let own = self.device.registryID();
        let there = || {
            MTLCopyAllDevices()
                .iter()
                .any(|gpu| gpu.registryID() == own)
        };
        if self.device.isRemovable() && !there() {
            self.lose("its GPU was unplugged");
        }
    }

    /// The last frame that the GPU has finished with all those before it, as the renderer is told it.
    pub(super) fn finished(&self) -> u64 {
        self.finished.get()
    }

    /// Begins the next frame: its number.
    pub(super) fn begin(&self) -> u64 {
        self.begun.set(self.begun.get() + 1);
        self.begun.get()
    }

    /// Commits `frame`, begun after the last one committed, no encoder open.
    pub(super) fn commit(&self, frame: Frame) {
        frame.commands.commit();
        self.in_flight.borrow_mut().push_back(frame);
    }

    /// Waits until the next frame has room, no more than [`FRAMES`] being in flight, for `limit` at most:
    /// whether it has. Never on a lost device, which is not waited for.
    pub(super) fn has_room(&self, limit: Duration) -> bool {
        self.falls_to(FRAMES - 1, limit)
    }

    /// Waits until `left` frames at most are in flight, for `limit` at most: whether it is so, and the
    /// device not lost.
    pub(super) fn falls_to(&self, left: usize, limit: Duration) -> bool {
        let start = Instant::now();
        loop {
            if self.lost() {
                return false;
            }
            if self.in_flight.borrow().len() <= left {
                return true;
            }
            if start.elapsed() >= limit {
                return false;
            }
            std::thread::sleep(PAUSE);
        }
    }

    /// Asks Metal how the frames in flight ended, those that have: a frame that failed loses the device.
    fn hear(&self) {
        let mut in_flight = self.in_flight.borrow_mut();
        while let Some(frame) = in_flight.front() {
            // SAFETY: the frame holds its command buffer, which outlives this call.
            match unsafe { metal::ended(NonNull::from(&*frame.commands).cast()) } {
                Poll::Pending => return,
                Poll::Ready(Ok(())) if !self.lost.get() => self.finished.set(frame.number),
                Poll::Ready(Ok(())) => {}
                Poll::Ready(Err(cause)) => self.lose(cause),
            }
            in_flight.pop_front();
        }
    }

    /// How many frames are in flight, by what Metal says now.
    #[cfg(test)]
    pub(super) fn in_flight(&self) -> usize {
        self.hear();
        self.in_flight.borrow().len()
    }
}
