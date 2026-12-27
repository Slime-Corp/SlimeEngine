//! The device that a host lends, and what the renderer makes with it: buffers that the processor
//! reaches, and places for descriptors. An object of Direct3D's holds its device, and is destroyed
//! once its last reference is dropped.

use std::ffi::c_void;
use std::ptr::NonNull;

use windows::Win32::Foundation::{E_OUTOFMEMORY, E_POINTER};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_DESCRIPTOR_HEAP_DESC, D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
    D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, D3D12_DESCRIPTOR_HEAP_TYPE, D3D12_HEAP_FLAG_NONE,
    D3D12_HEAP_PROPERTIES, D3D12_HEAP_TYPE, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_DESC,
    D3D12_RESOURCE_DIMENSION_BUFFER, D3D12_RESOURCE_STATE_COPY_DEST,
    D3D12_RESOURCE_STATE_GENERIC_READ, D3D12_TEXTURE_LAYOUT_ROW_MAJOR, ID3D12DescriptorHeap,
    ID3D12Device, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;
use windows::Win32::Graphics::Dxgi::{
    DXGI_ERROR_DEVICE_HUNG, DXGI_ERROR_DEVICE_REMOVED, DXGI_ERROR_DEVICE_RESET,
    DXGI_ERROR_DRIVER_INTERNAL_ERROR,
};
use windows::core::Interface;

use super::LentDevice;
use crate::error::Error;

/// A lent device, which the renderer holds as its objects do.
pub(super) struct Device {
    pub(super) own: ID3D12Device,
    /// The ticks a second of the timestamps of the host's queue; 0 where no draw is timed.
    pub(super) timestamp_frequency: u64,
}

impl Device {
    /// The device `lent`.
    ///
    /// # Safety
    ///
    /// `lent` is as [`LentDevice`] asks.
    ///
    /// # Panics
    ///
    /// If its device is null.
    pub(super) unsafe fn hold(lent: &LentDevice) -> Self {
        // SAFETY: the caller's word: the pointer is a live device's, or null, which gives none. The
        // clone takes a reference of the renderer's own.
        let own = unsafe { ID3D12Device::from_raw_borrowed(&lent.device) };
        Self {
            own: own.expect("a device is lent, not a null pointer").clone(),
            timestamp_frequency: lent.timestamp_frequency,
        }
    }

    /// Asks whether the device is still there.
    ///
    /// # Errors
    ///
    /// [`Error::DeviceLost`] if it is not, whatever the reason, which the host can ask it too.
    pub(super) fn present(&self) -> Result<(), Error> {
        // SAFETY: the device is live, and this call only reads its state.
        unsafe { self.own.GetDeviceRemovedReason() }.map_err(|_| Error::DeviceLost)
    }
}

/// A buffer that the processor reaches as long as it lives, in memory of its own: the machine's,
/// which the GPU reads or writes where it is.
///
/// A renderer makes a few for each draw in flight, `MAX_DRAWS_IN_FLIGHT` at most, and none in a
/// steady frame: they are not parts of a memory shared with others.
pub(super) struct Buffer {
    /// Where its bytes are mapped.
    mapped: NonNull<u8>,
    size: usize,
    pub(super) resource: ID3D12Resource,
}

// SAFETY: `mapped` points into memory that `resource` alone owns, and that no thread is bound to;
// `resource` may cross threads by itself.
unsafe impl Send for Buffer {}
// SAFETY: through a shared reference, `mapped` is only read (`Buffer::read`); it is written through
// `&mut self` alone.
unsafe impl Sync for Buffer {}

impl Buffer {
    /// The buffer `label`, of `size` bytes: that the processor writes and the GPU reads
    /// (`D3D12_HEAP_TYPE_UPLOAD`), or the reverse (`D3D12_HEAP_TYPE_READBACK`).
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the machine cannot hold it.
    pub(super) fn new(
        device: &Device,
        label: &str,
        kind: D3D12_HEAP_TYPE,
        size: u64,
    ) -> Result<Self, Error> {
        let bytes = usize::try_from(size).map_err(|_| refused(label, E_OUTOFMEMORY.into()))?;
        let memory = D3D12_HEAP_PROPERTIES {
            Type: kind,
            ..D3D12_HEAP_PROPERTIES::default()
        };
        let description = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..D3D12_RESOURCE_DESC::default()
        };
        // The state that Direct3D gives a buffer of such memory, which never leaves it.
        let state = if kind == D3D12_HEAP_TYPE_READBACK {
            D3D12_RESOURCE_STATE_COPY_DEST
        } else {
            D3D12_RESOURCE_STATE_GENERIC_READ
        };
        let mut resource: Option<ID3D12Resource> = None;
        // SAFETY: the device is live, the two descriptions are whole and live for the call, and the
        // result goes to its one owner.
        let made = unsafe {
            device.own.CreateCommittedResource(
                &memory,
                D3D12_HEAP_FLAG_NONE,
                &description,
                state,
                None,
                &mut resource,
            )
        };
        let resource = given(label, made.map(|()| resource))?;
        let mut mapped: *mut c_void = std::ptr::null_mut();
        // SAFETY: the buffer has one subresource, of a memory that the processor reaches, and the
        // pointer is written for the call. Direct3D allows a buffer to stay mapped as long as it
        // lives, and unmaps it as it goes.
        let done = unsafe { resource.Map(0, None, Some(&mut mapped)) };
        let mapped = given(label, done.map(|()| NonNull::new(mapped.cast())))?;
        Ok(Self {
            mapped,
            size: bytes,
            resource,
        })
    }

    /// Writes `bytes` from its byte `offset` on. The GPU sees them in what is submitted afterwards.
    ///
    /// # Safety
    ///
    /// The buffer is of the memory that the processor writes, and the GPU does not read those bytes.
    ///
    /// # Panics
    ///
    /// If they do not lie within it.
    pub(super) unsafe fn write(&mut self, offset: usize, bytes: &[u8]) {
        assert!(
            offset <= self.size && bytes.len() <= self.size - offset,
            "a buffer of {} bytes is written {} from its byte {offset} on",
            self.size,
            bytes.len()
        );
        // SAFETY: the mapping holds `size` bytes, among which those written lie, as checked above; it
        // is this value's alone, no memory of the program's lies in it, and the caller's word: the
        // GPU does not read them now.
        unsafe {
            self.mapped
                .as_ptr()
                .add(offset)
                .copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
        }
    }

    /// The first two numbers that it holds.
    ///
    /// # Safety
    ///
    /// The buffer is of the memory that the processor reads, and the GPU has finished what wrote
    /// them.
    ///
    /// # Panics
    ///
    /// If it holds fewer bytes.
    pub(super) unsafe fn read(&self) -> [u64; 2] {
        assert!(self.size >= size_of::<[u64; 2]>(), "two numbers are held");
        // SAFETY: the mapping holds that many bytes, as checked above, and starts at a page's start:
        // the numbers are aligned, and any bytes make some. The caller's word: the GPU does not write
        // them now.
        unsafe { self.mapped.cast::<[u64; 2]>().read_volatile() }
    }
}

/// Places for descriptors, one after another.
pub(super) struct Descriptors {
    pub(super) heap: ID3D12DescriptorHeap,
    /// The place of the first, for the processor.
    start: usize,
    /// The bytes from one to the next, for the processor and the GPU alike.
    pub(super) step: u32,
    pub(super) count: u32,
}

impl Descriptors {
    /// The heap `label`, of `count` descriptors of `kind`, which shaders read where `visible`.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the device cannot hold it.
    pub(super) fn new(
        device: &Device,
        label: &str,
        kind: D3D12_DESCRIPTOR_HEAP_TYPE,
        count: u32,
        visible: bool,
    ) -> Result<Self, Error> {
        let description = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: kind,
            NumDescriptors: count,
            Flags: if visible {
                D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE
            } else {
                D3D12_DESCRIPTOR_HEAP_FLAG_NONE
            },
            NodeMask: 0,
        };
        // SAFETY: the device is live, the description is whole and lives for the call, and the heap
        // goes to its one owner.
        let made = unsafe { device.own.CreateDescriptorHeap(&description) };
        let heap: ID3D12DescriptorHeap = made.map_err(|error| refused(label, error))?;
        // SAFETY: the heap and the device are live, and these calls only read what they are.
        let (start, step) = unsafe {
            (
                heap.GetCPUDescriptorHandleForHeapStart().ptr,
                device.own.GetDescriptorHandleIncrementSize(kind),
            )
        };
        Ok(Self {
            heap,
            start,
            step,
            count,
        })
    }

    /// The place of the descriptor `index`, for the processor.
    ///
    /// # Panics
    ///
    /// If it is not one of the heap's.
    pub(super) fn place(&self, index: u32) -> D3D12_CPU_DESCRIPTOR_HANDLE {
        assert!(index < self.count, "a descriptor is written in its heap");
        D3D12_CPU_DESCRIPTOR_HANDLE {
            ptr: self.start + index as usize * self.step as usize,
        }
    }
}

/// The object `label` that Direct3D says it `made`, or why it was refused; one that it says made and
/// gives none of is refused too.
pub(super) fn given<T>(label: &str, made: windows::core::Result<Option<T>>) -> Result<T, Error> {
    made.and_then(|object| object.ok_or_else(|| E_POINTER.into()))
        .map_err(|error| refused(label, error))
}

/// Why the device refused the object `label`, by the `error` that it answered.
pub(super) fn refused(label: &str, error: windows::core::Error) -> Error {
    let label = label.to_owned();
    match error.code() {
        DXGI_ERROR_DEVICE_REMOVED
        | DXGI_ERROR_DEVICE_HUNG
        | DXGI_ERROR_DEVICE_RESET
        | DXGI_ERROR_DRIVER_INTERNAL_ERROR => Error::DeviceLost,
        E_OUTOFMEMORY => Error::OutOfMemory { label },
        _ => Error::Refused {
            label,
            message: error.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::Foundation::E_INVALIDARG;

    use super::*;

    #[test]
    #[should_panic(expected = "a device is lent, not a null pointer")]
    fn a_null_pointer_is_no_device() {
        let lent = LentDevice {
            device: std::ptr::null_mut(),
            timestamp_frequency: 0,
        };
        // SAFETY: the pointer is null, which the function takes.
        let _ = unsafe { Device::hold(&lent) };
    }

    #[test]
    fn an_answer_of_direct3d_s_is_the_crate_s_error() {
        assert!(matches!(
            refused("canvas", E_OUTOFMEMORY.into()),
            Error::OutOfMemory { label } if label == "canvas"
        ));
        for lost in [
            DXGI_ERROR_DEVICE_REMOVED,
            DXGI_ERROR_DEVICE_HUNG,
            DXGI_ERROR_DEVICE_RESET,
            DXGI_ERROR_DRIVER_INTERNAL_ERROR,
        ] {
            assert_eq!(refused("canvas", lost.into()), Error::DeviceLost);
        }
        assert!(matches!(
            refused("canvas", E_INVALIDARG.into()),
            Error::Refused { label, message } if label == "canvas" && message.contains("0x80070057")
        ));
        assert!(matches!(
            given::<u32>("canvas", Ok(None)),
            Err(Error::Refused { .. })
        ));
    }
}
