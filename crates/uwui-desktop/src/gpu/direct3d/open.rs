//! The open device: its queue, the frames in flight, the waits for the GPU, and its loss.

use std::cell::Cell;
use std::mem::ManuallyDrop;
use std::rc::Rc;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12_FENCE_FLAG_NONE,
    D3D12_RESOURCE_BARRIER, D3D12_RESOURCE_BARRIER_0, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
    D3D12_RESOURCE_BARRIER_TYPE_TRANSITION, D3D12_RESOURCE_STATES,
    D3D12_RESOURCE_TRANSITION_BARRIER, ID3D12CommandAllocator, ID3D12CommandList,
    ID3D12CommandQueue, ID3D12Device, ID3D12Device5, ID3D12Fence, ID3D12GraphicsCommandList,
    ID3D12PipelineState, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_ERROR_DEVICE_HUNG, DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_DEVICE_RESET,
    DXGI_ERROR_DRIVER_INTERNAL_ERROR, DXGI_ERROR_WAIT_TIMEOUT,
};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::{Error, Interface, Owned, PCWSTR, Result};

use super::super::{FRAMES, LAST_PATIENCE, PATIENCE};
use super::debug_layer::Messages;
use super::instance::Instance;

/// Whether `cause` says that the device is lost: the GPU does nothing more of it then.
pub(super) fn is_loss(cause: &Error) -> bool {
    [
        DXGI_ERROR_DEVICE_REMOVED,
        DXGI_ERROR_DEVICE_RESET,
        DXGI_ERROR_DEVICE_HUNG,
        DXGI_ERROR_DRIVER_INTERNAL_ERROR,
    ]
    .contains(&cause.code())
}

/// Waits until Windows signals `object`, for `limit` at most: whether it has.
pub(super) fn signaled(object: &Owned<HANDLE>, limit: Duration) -> Result<bool> {
    // Rounded up, so that a wait does not end just before its limit, again and again.
    let limit = limit.as_micros().div_ceil(1000).try_into();
    // SAFETY: the handle is live, its owner's. The limit is one: Windows waits forever for the greatest
    // number alone, which no wait of the host's comes near.
    let answered = unsafe { WaitForSingleObject(**object, limit.unwrap_or(u32::MAX - 1)) };
    match answered {
        WAIT_OBJECT_0 => Ok(true),
        WAIT_TIMEOUT => Ok(false),
        _ => Err(Error::from_thread()),
    }
}

/// An open device, its queue and its frames. All that is made with it holds it, so that it closes last:
/// Direct3D opens a GPU again, once its device is lost, only after every object of the lost one is let
/// go.
///
/// Its queue is marked with numbers that grow from 1, each once what comes before it is done, by one
/// fence: a frame's number is its mark, and the waits for the whole queue ([`Open::drained`]) take
/// numbers too.
pub(super) struct Open {
    pub(super) device: ID3D12Device,
    pub(super) queue: ID3D12CommandQueue,
    /// Where each frame is recorded, one at a time.
    pub(super) commands: ID3D12GraphicsCommandList,
    /// The memory of the frames' commands: the frame `n` has that of `n % FRAMES`.
    memory: [ID3D12CommandAllocator; FRAMES],
    /// The last mark that the GPU has passed.
    passed: ID3D12Fence,
    /// Signaled as the GPU passes the mark that a wait asked for; or one that an earlier wait gave up.
    event: Owned<HANDLE>,
    /// The last mark given to the queue; 0 before the first.
    marked: Cell<u64>,
    lost: Cell<bool>,
    /// Whether a [last wait](Self::done) expired: the GPU is given no more time.
    silent: Cell<bool>,
    pub(super) messages: Messages,
    pub(super) instance: Instance,
}

impl Open {
    /// What draws and shows images on `device`, which `instance` opened.
    pub(super) fn new(instance: Instance, device: ID3D12Device) -> Result<Rc<Self>> {
        let direct = D3D12_COMMAND_LIST_TYPE_DIRECT;
        let queue = D3D12_COMMAND_QUEUE_DESC {
            Type: direct,
            ..D3D12_COMMAND_QUEUE_DESC::default()
        };
        // SAFETY: the device is live, the descriptions live for the calls, and each object goes to its one
        // owner. The list records nothing in the memory that it is made with: it is closed at once, as a
        // frame begins it anew in its own.
        unsafe {
            let memory: [ID3D12CommandAllocator; FRAMES] = [
                device.CreateCommandAllocator(direct)?,
                device.CreateCommandAllocator(direct)?,
            ];
            let commands: ID3D12GraphicsCommandList =
                device.CreateCommandList(0, direct, &memory[0], None::<&ID3D12PipelineState>)?;
            commands.Close()?;
            Ok(Rc::new(Self {
                queue: device.CreateCommandQueue(&queue)?,
                commands,
                memory,
                passed: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
                event: Owned::new(CreateEventW(None, false, false, PCWSTR::null())?),
                marked: Cell::new(0),
                lost: Cell::new(false),
                silent: Cell::new(false),
                messages: Messages::of(&device),
                instance,
                device,
            }))
        }
    }

    /// Whether the device is lost: nothing more is asked of it.
    pub(super) fn lost(&self) -> bool {
        self.lost.get()
    }

    /// The device is lost: `what` answered `cause`, which the host cannot go on without.
    pub(super) fn lose(&self, what: &str, cause: &Error) {
        if !self.lost.replace(true) {
            let removed = self.removed();
            tracing::error!(%what, %cause, ?removed, "the GPU's device is lost");
        }
    }

    /// Why Direct3D took the device away, if it did: the GPU does nothing more of it then.
    fn removed(&self) -> Option<Error> {
        // SAFETY: the device is live.
        unsafe { self.device.GetDeviceRemovedReason() }.err()
    }

    /// The last mark that the GPU has passed; `u64::MAX` once the device is taken away.
    pub(super) fn passed(&self) -> u64 {
        // SAFETY: the fence is live.
        unsafe { self.passed.GetCompletedValue() }
    }

    /// Waits until the GPU has passed `mark`, for `limit` at most: whether it has.
    ///
    /// # Errors
    ///
    /// That the device is lost.
    pub(super) fn reached(&self, mark: u64, limit: Duration) -> Result<bool> {
        let start = Instant::now();
        let mut asked = false;
        loop {
            match self.passed() {
                u64::MAX => return Err(DXGI_ERROR_DEVICE_REMOVED.into()),
                passed if passed >= mark => return Ok(true),
                _ => {}
            }
            let left = limit.saturating_sub(start.elapsed());
            if left.is_zero() {
                return Ok(false);
            }
            if !asked {
                // SAFETY: the fence and the event are live. The event outlives the fence, which this value
                // lets go before it.
                unsafe { self.passed.SetEventOnCompletion(mark, *self.event) }?;
                asked = true;
            }
            // An earlier wait's mark may end it: what the GPU has passed says so.
            signaled(&self.event, left)?;
        }
    }

    /// Waits until the next frame has room, no more than [`FRAMES`] being in flight, for `limit` at most:
    /// whether it has.
    ///
    /// # Errors
    ///
    /// As [`Open::reached`].
    pub(super) fn has_room(&self, limit: Duration) -> Result<bool> {
        let next = self.marked.get() + 1;
        self.reached(next.saturating_sub(FRAMES as u64), limit)
    }

    /// Begins to record the next frame, once it has room: its number; none if it has none within
    /// [`PATIENCE`].
    pub(super) fn begin(&self) -> Result<Option<u64>> {
        if !self.has_room(PATIENCE)? {
            return Ok(None);
        }
        let frame = self.marked.get() + 1;
        let memory = &self.memory[(frame % FRAMES as u64) as usize];
        // SAFETY: the GPU has finished the frame that had this memory, whose commands go: it was
        // `FRAMES` marks before this one at least. The list is closed: the last frame was submitted, or
        // the device lost.
        unsafe {
            memory.Reset()?;
            self.commands.Reset(memory, None::<&ID3D12PipelineState>)?;
        }
        Ok(Some(frame))
    }

    /// Records, in the frame begun, that `buffer` turns from the state `from` to the state `to`.
    ///
    /// # Safety
    ///
    /// A frame is being recorded, and `buffer`, of the device's, is in the state `from` there. It lives
    /// until that frame is finished.
    pub(super) unsafe fn turn(
        &self,
        buffer: &ID3D12Resource,
        from: D3D12_RESOURCE_STATES,
        to: D3D12_RESOURCE_STATES,
    ) {
        // SAFETY: the pointer is a live resource's. What is made of it is never dropped, so that it gives
        // back no reference, as it took none.
        let named = ManuallyDrop::new(Some(unsafe { ID3D12Resource::from_raw(buffer.as_raw()) }));
        let turn = D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                    pResource: named,
                    Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                    StateBefore: from,
                    StateAfter: to,
                }),
            },
            ..D3D12_RESOURCE_BARRIER::default()
        };
        // SAFETY: the caller's word, and the barrier lives for the call.
        unsafe { self.commands.ResourceBarrier(&[turn]) };
    }

    /// Submits the frame `frame`, recorded whole; Direct3D takes the device away just before where
    /// `lose`, as after a reset of the driver.
    pub(super) fn submit(&self, frame: u64, lose: bool) -> Result<()> {
        // SAFETY: the list was begun for this frame, and what it reads and writes lives until the GPU has
        // finished it: the renderer's memory by its own rule and `Device`'s, the window's image as its
        // swap chain waits before it lets it go. The marks grow.
        unsafe {
            self.commands.Close()?;
            if lose {
                match self.device.cast::<ID3D12Device5>() {
                    Ok(device) => device.RemoveDevice(),
                    Err(cause) => tracing::warn!(%cause, "the device is lost by its word alone"),
                }
            }
            let commands: ID3D12CommandList = self.commands.cast()?;
            self.queue.ExecuteCommandLists(&[Some(commands)]);
        }
        self.mark(frame)?;
        if lose {
            return Err(DXGI_ERROR_DEVICE_REMOVED.into());
        }
        Ok(())
    }

    /// Marks the queue with `mark`, the one after the last.
    fn mark(&self, mark: u64) -> Result<()> {
        // SAFETY: the queue and its fence are live.
        unsafe { self.queue.Signal(&self.passed, mark) }?;
        self.marked.set(mark);
        Ok(())
    }

    /// Waits until the GPU is done with all that the queue was given, the images shown among it, for
    /// `limit` at most: whether it is.
    ///
    /// # Errors
    ///
    /// That the device is lost.
    pub(super) fn drained(&self, limit: Duration) -> Result<bool> {
        let mark = self.marked.get() + 1;
        self.mark(mark)?;
        self.reached(mark, limit)
    }

    /// Waits as [`Open::drained`], longer, before what is let go is released: whether that is safe. Where
    /// it is not, for the GPU never answers, what it may still use is to be kept until the process ends,
    /// this value too; the device is lost, and what is let go after is given no time.
    pub(super) fn done(&self) -> bool {
        if self.removed().is_some() {
            return true;
        }
        let limit = if self.silent.get() {
            Duration::ZERO
        } else {
            LAST_PATIENCE
        };
        let what = "the last wait for its frames";
        match self.drained(limit) {
            Ok(true) => return true,
            Ok(false) => {
                self.silent.set(true);
                self.lose(what, &DXGI_ERROR_WAIT_TIMEOUT.into());
            }
            Err(cause) => {
                self.lose(what, &cause);
                // The fence may tell the loss before the device says why.
                if is_loss(&cause) {
                    return true;
                }
            }
        }
        self.removed().is_some()
    }
}

#[cfg(test)]
impl Open {
    /// The fence that tells what the GPU has passed.
    pub(super) fn fence(&self) -> &ID3D12Fence {
        &self.passed
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // What the layers said of the last objects released, and of what was drawn last.
        self.messages.tell();
    }
}
