//! What one draw reads with Direct3D 12, in the slot that the shared rule gives it
//! ([`Slots`](crate::canvas::slots::Slots)).

use std::iter;
use std::time::Duration;

use windows::Win32::Foundation::E_OUTOFMEMORY;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_BUFFER_SRV, D3D12_BUFFER_SRV_FLAG_RAW, D3D12_CPU_DESCRIPTOR_HANDLE,
    D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
    D3D12_GPU_DESCRIPTOR_HANDLE, D3D12_HEAP_TYPE_DEFAULT, D3D12_HEAP_TYPE_READBACK,
    D3D12_HEAP_TYPE_UPLOAD, D3D12_QUERY_HEAP_DESC, D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
    D3D12_RESOURCE_STATE_COMMON, D3D12_RESOURCE_STATE_COPY_DEST,
    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
    D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, D3D12_RESOURCE_STATES,
    D3D12_SHADER_RESOURCE_VIEW_DESC, D3D12_SHADER_RESOURCE_VIEW_DESC_0, D3D12_SRV_DIMENSION_BUFFER,
    D3D12_SRV_DIMENSION_TEXTURE2D, D3D12_TEX2D_SRV, ID3D12DescriptorHeap,
    ID3D12GraphicsCommandList, ID3D12QueryHeap, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R32_TYPELESS,
};

use super::ImageView;
use super::atlas::{self, Uploads};
use super::device::{Buffer, Descriptors, Device, buffer_of, given, refused, transition};
use crate::canvas::slots::{Hold, fits};
use crate::canvas::{FRAME_SIZE, ImageId, grown_size};
use crate::error::Error;

/// Where the store starts in a slot's buffers, after the frame's values: Direct3D reads constants by
/// blocks of 256 bytes.
const STORE_OFFSET: u64 = 256;
const _: () = assert!(FRAME_SIZE <= STORE_OFFSET);

/// The bytes of an element of a raw view.
const ELEMENT: u64 = 4;

/// The names of a slot's two buffers, in an error.
const WRITTEN: &str = "canvas items and the glyphs uploaded with them";
const LABEL: &str = "canvas items";

/// How the shader reads a slot's store: its two stages, and the frame's values as constants.
const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATES(
    D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER.0
        | D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0
        | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0,
);

/// What a draw asks of its slot.
pub(super) struct Needs {
    /// The bytes that its shader reads: the frame's values, then the store, at [`STORE_OFFSET`].
    read: u64,
    /// Where the texels of the glyphs that it uploads start, after these, for the processor.
    texels: u64,
    /// The bytes that the processor writes: all of them.
    pub(super) written: u64,
    /// The images that it names.
    images: usize,
}

impl Needs {
    /// What a draw asks whose store holds `store` bytes, which uploads `uploads` and names `images`
    /// images.
    pub(super) fn new(store: usize, uploads: &Uploads<'_>, images: usize) -> Self {
        let read = STORE_OFFSET + store as u64;
        let texels = read.next_multiple_of(atlas::PLACEMENT);
        Self {
            read,
            texels,
            written: texels + uploads.size(),
            images,
        }
    }
}

/// What one draw reads: a buffer that the processor writes, another into which the GPU copies what
/// the shader reads of it, the descriptors that name that, and its two timestamps.
///
/// The buffer that the processor writes holds the frame's values, the store, and the texels of the
/// glyphs that the draw uploads. The bytes of each are a power of two: the largest canvas then takes
/// 128 MiB of each, what Direct3D gives one resource on the smallest device.
pub(super) struct Held {
    written: Buffer,
    store: Store,
    views: Views,
    /// The timestamps of its draw's start and end; none where its host has none timed.
    pub(super) times: Option<Times>,
}

impl Hold for Held {
    /// Nothing: Direct3D copies the view of a target into the command list.
    type Kept = ();

    fn size(&self) -> u64 {
        self.written.size as u64
    }

    fn time(&self) -> Result<Option<Duration>, Error> {
        // SAFETY: the slot was in flight, and is freed because the host says that its frame is
        // finished: by the contract of the module, the command list that wrote the times was
        // submitted, or the slot would have been abandoned, which asks no time.
        Ok(self
            .times
            .as_ref()
            .and_then(|times| unsafe { times.read() }))
    }
}

impl Held {
    /// What a draw that asks for `needs` reads.
    ///
    /// # Errors
    ///
    /// [`Error::OutOfMemory`] if the GPU cannot hold it.
    pub(super) fn new(device: &Device, needs: &Needs) -> Result<Self, Error> {
        Ok(Self {
            written: written(device, needs.written)?,
            store: Store::new(device, needs.read)?,
            views: Views::new(device, needs.images)?,
            times: match device.timestamp_frequency {
                0 => None,
                _ => Some(Times::new(device)?),
            },
        })
    }

    /// Makes each of its buffers again if it is not of a [size](fits) for what `needs` asks, and its
    /// descriptors if they do not name as many images. No draw in flight reads it.
    ///
    /// # Errors
    ///
    /// As [`Held::new`].
    pub(super) fn fit(&mut self, device: &Device, needs: &Needs) -> Result<(), Error> {
        if !fits(self.written.size as u64, needs.written) {
            self.written = written(device, needs.written)?;
        }
        if !fits(self.store.size, needs.read) {
            self.store = Store::new(device, needs.read)?;
        }
        if self.views.images() < needs.images {
            self.views = Views::new(device, needs.images)?;
        }
        Ok(())
    }

    /// Writes what its draw reads: the frame's `values`, the `store`, the texels of `uploads`, and the
    /// descriptors that name the store and `images`.
    ///
    /// # Safety
    ///
    /// Its slot is free, and fits `needs`, those of that store, those uploads and those images; the
    /// images are live descriptors, as [`ImageView`] says.
    pub(super) unsafe fn fill(
        &mut self,
        device: &Device,
        needs: &Needs,
        values: &[u8],
        store: &[u8],
        uploads: &Uploads<'_>,
        images: &[ImageView],
    ) {
        // SAFETY: the caller's word: the slot is free, so that the GPU reads nothing of its buffers
        // nor of its descriptors, and the images' descriptors are live.
        unsafe {
            self.written.write(0, values);
            self.written.write(STORE_OFFSET as usize, store);
            for (place, row) in uploads.rows() {
                self.written.write((needs.texels + place) as usize, row);
            }
            self.views
                .name(device, &self.store.resource, store.len() as u64);
            self.views.copy(device, images);
        }
    }

    /// Records what its draw asks before its pass, once it is [filled](Held::fill): the copies of what
    /// the shader reads into the card's own memory, and of `uploads` into their pages, then what makes
    /// the draw, and those after it, wait for them.
    ///
    /// The store is copied as far as the draw wrote it, no further, with the few bytes between the
    /// frame's values and it. It asks for nothing before: Direct3D brings a buffer back to its common
    /// state, from which a copy may write it, at the end of each execution, and a slot is of one draw
    /// in each. A page asks for a transition, which makes the copies wait for the pixel shaders of all
    /// that was executed before: a frame in flight may still read what lies there.
    ///
    /// # Safety
    ///
    /// `commands` is live and being recorded, a direct one, outside a render pass, and is executed
    /// after those of the draws before. The slot was filled with `uploads`, for `needs`; it stays as it
    /// is, and the pages of `uploads` live, until the GPU has finished `commands`.
    pub(super) unsafe fn copy(
        &self,
        commands: &ID3D12GraphicsCommandList,
        needs: &Needs,
        uploads: &Uploads<'_>,
    ) {
        let copied = D3D12_RESOURCE_STATE_COPY_DEST;
        let before: Vec<_> = uploads.turned(atlas::READ, copied).collect();
        let after: Vec<_> = iter::once(transition(&self.store.resource, copied, READ))
            .chain(uploads.turned(copied, atlas::READ))
            .collect();
        // SAFETY: the caller's word for the command list and for what lives. The two buffers hold the
        // bytes copied; each page is in the state that its barrier names, since every draw leaves it
        // so, and the store in the common one; and the buffer that the processor wrote stays in the
        // state from which it is copied.
        unsafe {
            if !before.is_empty() {
                commands.ResourceBarrier(&before);
            }
            let (store, written) = (&self.store.resource, &self.written.resource);
            commands.CopyBufferRegion(store, 0, written, 0, needs.read);
            uploads.record(commands, written, needs.texels);
            commands.ResourceBarrier(&after);
        }
    }

    /// Where the GPU reads the frame's values.
    pub(super) fn values(&self) -> u64 {
        self.store.address
    }

    /// The descriptor of the store.
    pub(super) fn store(&self) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        self.views.at(Views::STORE)
    }

    /// The descriptor of `image`, or of no image at all.
    pub(super) fn image(&self, image: Option<ImageId>) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        self.views
            .at(image.map_or(Views::NONE, |ImageId(index)| Views::FIRST_IMAGE + index))
    }

    /// The heap that holds these descriptors.
    pub(super) fn heap(&self) -> &ID3D12DescriptorHeap {
        &self.views.descriptors.heap
    }
}

/// A buffer of `length` bytes at least, that the processor writes.
fn written(device: &Device, length: u64) -> Result<Buffer, Error> {
    Buffer::new(device, WRITTEN, D3D12_HEAP_TYPE_UPLOAD, grown_size(length))
}

/// The buffer that the shader reads, in the card's own memory: a pixel reads its item there several
/// times, where it would cross to the machine's memory each time that no cache holds it. The frame's
/// values lie at its start, the store at [`STORE_OFFSET`].
struct Store {
    resource: ID3D12Resource,
    /// Where the GPU finds it.
    address: u64,
    /// The bytes that it holds.
    size: u64,
}

impl Store {
    /// A buffer of `length` bytes at least.
    fn new(device: &Device, length: u64) -> Result<Self, Error> {
        let size = grown_size(length);
        let resource = device.resource(
            LABEL,
            D3D12_HEAP_TYPE_DEFAULT,
            &buffer_of(size),
            // The one in which Direct3D makes every buffer of that memory, whatever it is asked.
            D3D12_RESOURCE_STATE_COMMON,
        )?;
        // SAFETY: the buffer is live, and this call only reads where it lies.
        let address = unsafe { resource.GetGPUVirtualAddress() };
        Ok(Self {
            resource,
            address,
            size,
        })
    }
}

/// The descriptors of a slot, which name what its draw reads, written again at each: a heap of their
/// own, which the draw sets in the command list.
struct Views {
    descriptors: Descriptors,
    /// The place of the first descriptor, for the GPU.
    start: u64,
}

impl Views {
    /// The place of the store's descriptor.
    const STORE: u32 = 0;
    /// The place of the descriptor of no image, for the items that read none: Direct3D asks for one
    /// wherever a pipeline may read it, and gives zeros to who reads through this one.
    const NONE: u32 = 1;
    /// The place of the descriptor of the first image that the draw is given; the others follow.
    const FIRST_IMAGE: u32 = 2;

    /// Descriptors that name `images` images at least.
    fn new(device: &Device, images: usize) -> Result<Self, Error> {
        let label = "canvas images";
        let count = u32::try_from(images)
            .ok()
            .and_then(|images| images.checked_add(Self::FIRST_IMAGE))
            .and_then(u32::checked_next_power_of_two)
            .ok_or_else(|| refused(label, E_OUTOFMEMORY.into()))?
            .max(4);
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        let descriptors = Descriptors::new(device, label, kind, count, true)?;
        let none = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV {
                    MipLevels: 1,
                    ..D3D12_TEX2D_SRV::default()
                },
            },
        };
        // SAFETY: the device and the heap, which shaders read, are live; a description without a
        // resource makes a descriptor of none; its place is in the heap, which no draw reads yet.
        let start = unsafe {
            device.own.CreateShaderResourceView(
                None::<&ID3D12Resource>,
                Some(&none),
                descriptors.place(Self::NONE),
            );
            descriptors.heap.GetGPUDescriptorHandleForHeapStart().ptr
        };
        Ok(Self { descriptors, start })
    }

    /// The images that it can name.
    fn images(&self) -> usize {
        (self.descriptors.count - Self::FIRST_IMAGE) as usize
    }

    /// The descriptor `index`, for the GPU.
    fn at(&self, index: u32) -> D3D12_GPU_DESCRIPTOR_HANDLE {
        assert!(
            index < self.descriptors.count,
            "a descriptor is read in its heap"
        );
        D3D12_GPU_DESCRIPTOR_HANDLE {
            ptr: self.start + u64::from(index) * u64::from(self.descriptors.step),
        }
    }

    /// Names the store that `buffer` holds, of `length` bytes: what was written alone, for the shader
    /// reads zeros past it.
    ///
    /// # Safety
    ///
    /// The GPU does not read these descriptors, and the buffer holds the store.
    unsafe fn name(&mut self, device: &Device, buffer: &ID3D12Resource, length: u64) {
        let store = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_R32_TYPELESS,
            ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_SRV {
                    FirstElement: STORE_OFFSET / ELEMENT,
                    // 2^19 items of 144 bytes at most (`MAX_CANVAS_ITEMS`), and the transforms.
                    NumElements: (length / ELEMENT) as u32,
                    StructureByteStride: 0,
                    Flags: D3D12_BUFFER_SRV_FLAG_RAW,
                },
            },
        };
        // SAFETY: the device and the buffer are live, the elements lie within the buffer and the
        // place in the heap, and the caller's word: the GPU does not read it.
        unsafe {
            device.own.CreateShaderResourceView(
                buffer,
                Some(&store),
                self.descriptors.place(Self::STORE),
            );
        }
    }

    /// Copies the descriptors of `images` in their places.
    ///
    /// # Safety
    ///
    /// The GPU does not read these descriptors, and `images` are live, as [`ImageView`] says.
    unsafe fn copy(&mut self, device: &Device, images: &[ImageView]) {
        for (index, image) in (Self::FIRST_IMAGE..).zip(images) {
            // SAFETY: the caller's word for the source and for the GPU; the place is in the heap, and
            // both are of the one kind of descriptors named.
            unsafe {
                device.own.CopyDescriptorsSimple(
                    1,
                    self.descriptors.place(index),
                    D3D12_CPU_DESCRIPTOR_HANDLE { ptr: image.0 },
                    D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                );
            }
        }
    }
}

/// The two timestamps of a draw, and where the processor reads them.
pub(super) struct Times {
    pub(super) queries: ID3D12QueryHeap,
    read: Buffer,
    /// The ticks a second.
    frequency: u64,
}

impl Times {
    /// How many there are.
    pub(super) const COUNT: u32 = 2;

    fn new(device: &Device) -> Result<Self, Error> {
        let label = "canvas timestamps";
        let description = D3D12_QUERY_HEAP_DESC {
            Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
            Count: Self::COUNT,
            NodeMask: 0,
        };
        let mut queries = None;
        // SAFETY: the device is live, the description is whole and lives for the call, and the
        // queries go to their one owner.
        let made = unsafe { device.own.CreateQueryHeap(&description, &mut queries) };
        Ok(Self {
            queries: given(label, made.map(|()| queries))?,
            read: Buffer::new(
                device,
                label,
                D3D12_HEAP_TYPE_READBACK,
                size_of::<[u64; Self::COUNT as usize]>() as u64,
            )?,
            frequency: device.timestamp_frequency,
        })
    }

    /// The buffer that the GPU writes them in, from its start.
    pub(super) fn written(&self) -> &ID3D12Resource {
        &self.read.resource
    }

    /// The time from one to the other.
    ///
    /// # Safety
    ///
    /// The GPU has finished the command list that wrote them.
    unsafe fn read(&self) -> Option<Duration> {
        // SAFETY: the buffer is of the memory that the processor reads, and the caller's word.
        elapsed(unsafe { self.read.read() }, self.frequency)
    }
}

/// The time between two timestamps of a clock of `frequency` ticks a second; none where they make
/// none.
fn elapsed([start, end]: [u64; 2], frequency: u64) -> Option<Duration> {
    let ticks = end.checked_sub(start)?;
    Duration::try_from_secs_f64(ticks as f64 / frequency as f64).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_that_between_two_timestamps_and_none_where_they_make_none() {
        let second = Duration::from_secs(1);
        assert_eq!(elapsed([5, 10_000_005], 10_000_000), Some(second));
        assert_eq!(elapsed([5, 4], 10_000_000), None, "a clock that went back");
        assert_eq!(elapsed([0, u64::MAX], 1), None, "no time holds it");
        assert_eq!(elapsed([0, 5], 0), None, "a clock that does not count");
    }
}
