//! Functions that stand in for Vulkan's own, between a renderer and the driver, and keep what the
//! renderer records: its barriers, its copies and its passes, in their order. A driver that
//! draws on the processor runs one command after the other whatever a barrier says, and the validation
//! layer does not hear all that one lacks: a test reads here what each names.
//!
//! What they keep is a thread's own: a test and its renderers run on one.

#![expect(
    unsafe_code,
    non_snake_case,
    reason = "the functions are Vulkan's, by its names, called through its pointers"
)]

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};
use std::fmt;

use ash::vk;
use uwui_render::vulkan::GetInstanceProcAddr;

/// A command that a renderer recorded.
pub enum Command {
    /// A barrier between two stages, the images that it turns, and the bytes of buffers that it makes
    /// one use wait for another.
    Barrier {
        before: vk::PipelineStageFlags,
        after: vk::PipelineStageFlags,
        images: Vec<Turn>,
        buffers: Vec<Bytes>,
    },
    /// A copy of the first bytes of a buffer into another, as many.
    CopyOfBytes { into: vk::Buffer, size: u64 },
    /// Copies into an image, in the layout named.
    Copy {
        image: vk::Image,
        layout: vk::ImageLayout,
        regions: Vec<vk::BufferImageCopy>,
    },
    /// A pass begun.
    Pass,
}

/// `ash` names no value of Vulkan's without a feature that nothing else needs: a command is told by its
/// kind alone.
impl fmt::Debug for Command {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Barrier { .. } => "Barrier",
            Self::CopyOfBytes { .. } => "CopyOfBytes",
            Self::Copy { .. } => "Copy",
            Self::Pass => "Pass",
        })
    }
}

/// An image that a barrier turns from a use to another.
#[derive(PartialEq, Eq)]
pub struct Turn {
    pub image: vk::Image,
    pub layouts: [vk::ImageLayout; 2],
    pub accesses: [vk::AccessFlags; 2],
}

/// The first bytes of a buffer, of which a barrier makes one use wait for another.
#[derive(PartialEq, Eq)]
pub struct Bytes {
    pub buffer: vk::Buffer,
    pub size: u64,
    pub accesses: [vk::AccessFlags; 2],
}

thread_local! {
    static STATE: State = const { State {
        instance: Cell::new(None),
        device: Cell::new(None),
        barrier: Cell::new(None),
        copy_of_bytes: Cell::new(None),
        copy: Cell::new(None),
        pass: Cell::new(None),
        commands: RefCell::new(Vec::new()),
    } };
}

/// The functions behind those that stand in, and what these kept.
struct State {
    instance: Cell<Option<GetInstanceProcAddr>>,
    device: Cell<Option<vk::PFN_vkGetDeviceProcAddr>>,
    barrier: Cell<Option<vk::PFN_vkCmdPipelineBarrier>>,
    copy_of_bytes: Cell<Option<vk::PFN_vkCmdCopyBuffer>>,
    copy: Cell<Option<vk::PFN_vkCmdCopyBufferToImage>>,
    pass: Cell<Option<vk::PFN_vkCmdBeginRenderPass>>,
    commands: RefCell<Vec<Command>>,
}

/// What finds the functions that stand in, before `own`, the library's or others that stand in.
pub fn stand_in(own: GetInstanceProcAddr) -> GetInstanceProcAddr {
    STATE.with(|state| {
        state.instance.set(Some(own));
        state.commands.take();
    });
    find
}

/// The commands recorded since the last time they were taken.
pub fn take() -> Vec<Command> {
    STATE.with(|state| state.commands.take())
}

fn keep(command: Command) {
    STATE.with(|state| state.commands.borrow_mut().push(command));
}

/// The `count` values at `values`.
///
/// # Safety
///
/// They are live, that many, or none.
unsafe fn listed<'a, T>(values: *const T, count: u32) -> &'a [T] {
    if count == 0 {
        return &[];
    }
    // SAFETY: the caller's word.
    unsafe { std::slice::from_raw_parts(values, count as usize) }
}

/// `vkGetInstanceProcAddr`, which finds this file's `vkGetDeviceProcAddr`.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn find(
    instance: *mut c_void,
    name: *const c_char,
) -> Option<unsafe extern "system" fn()> {
    let own = STATE.with(|state| state.instance.get())?;
    // SAFETY: the caller's word, which is the same.
    let (found, name) = unsafe { (own(instance, name)?, CStr::from_ptr(name)) };
    if name != c"vkGetDeviceProcAddr" {
        return Some(found);
    }
    // SAFETY: the function found by that name is of that type, and `find_of_device` too, which goes
    // back to who asked for it by its name.
    unsafe {
        let own =
            std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkGetDeviceProcAddr>(found);
        STATE.with(|state| state.device.set(Some(own)));
        Some(std::mem::transmute::<
            vk::PFN_vkGetDeviceProcAddr,
            unsafe extern "system" fn(),
        >(find_of_device))
    }
}

/// `vkGetDeviceProcAddr`, which finds this file's functions, and the others behind them.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn find_of_device(
    device: vk::Device,
    name: *const c_char,
) -> vk::PFN_vkVoidFunction {
    let own = STATE.with(|state| state.device.get())?;
    // SAFETY: the caller's word, which is the same.
    let (found, name) = unsafe { (own(device, name)?, CStr::from_ptr(name)) };
    type Any = unsafe extern "system" fn();
    // SAFETY: the function found by a name is of the type that Vulkan gives that name, and so is the
    // one that stands in for it, which goes back to who asked for it by that name.
    unsafe {
        Some(match name.to_bytes() {
            b"vkCmdPipelineBarrier" => {
                let own = std::mem::transmute::<Any, vk::PFN_vkCmdPipelineBarrier>(found);
                STATE.with(|state| state.barrier.set(Some(own)));
                std::mem::transmute::<vk::PFN_vkCmdPipelineBarrier, Any>(vkCmdPipelineBarrier)
            }
            b"vkCmdCopyBuffer" => {
                let own = std::mem::transmute::<Any, vk::PFN_vkCmdCopyBuffer>(found);
                STATE.with(|state| state.copy_of_bytes.set(Some(own)));
                std::mem::transmute::<vk::PFN_vkCmdCopyBuffer, Any>(vkCmdCopyBuffer)
            }
            b"vkCmdCopyBufferToImage" => {
                let own = std::mem::transmute::<Any, vk::PFN_vkCmdCopyBufferToImage>(found);
                STATE.with(|state| state.copy.set(Some(own)));
                std::mem::transmute::<vk::PFN_vkCmdCopyBufferToImage, Any>(vkCmdCopyBufferToImage)
            }
            b"vkCmdBeginRenderPass" => {
                let own = std::mem::transmute::<Any, vk::PFN_vkCmdBeginRenderPass>(found);
                STATE.with(|state| state.pass.set(Some(own)));
                std::mem::transmute::<vk::PFN_vkCmdBeginRenderPass, Any>(vkCmdBeginRenderPass)
            }
            _ => found,
        })
    }
}

/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkCmdPipelineBarrier(
    commands: vk::CommandBuffer,
    before: vk::PipelineStageFlags,
    after: vk::PipelineStageFlags,
    flags: vk::DependencyFlags,
    memory_count: u32,
    memory: *const vk::MemoryBarrier<'_>,
    buffer_count: u32,
    buffers: *const vk::BufferMemoryBarrier<'_>,
    image_count: u32,
    images: *const vk::ImageMemoryBarrier<'_>,
) {
    let own = STATE.with(|state| state.barrier.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same.
    let (turned, ordered) = unsafe {
        own(
            commands,
            before,
            after,
            flags,
            memory_count,
            memory,
            buffer_count,
            buffers,
            image_count,
            images,
        );
        (listed(images, image_count), listed(buffers, buffer_count))
    };
    keep(Command::Barrier {
        before,
        after,
        images: turned
            .iter()
            .map(|turned| Turn {
                image: turned.image,
                layouts: [turned.old_layout, turned.new_layout],
                accesses: [turned.src_access_mask, turned.dst_access_mask],
            })
            .collect(),
        buffers: ordered
            .iter()
            .map(|ordered| {
                assert_eq!(ordered.offset, 0, "not the first bytes of a buffer");
                Bytes {
                    buffer: ordered.buffer,
                    size: ordered.size,
                    accesses: [ordered.src_access_mask, ordered.dst_access_mask],
                }
            })
            .collect(),
    });
}

/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkCmdCopyBuffer(
    commands: vk::CommandBuffer,
    from: vk::Buffer,
    into: vk::Buffer,
    count: u32,
    regions: *const vk::BufferCopy,
) {
    let own = STATE.with(|state| state.copy_of_bytes.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same.
    let regions = unsafe {
        own(commands, from, into, count, regions);
        listed(regions, count)
    };
    let [region] = regions else {
        panic!("{count} parts of a buffer copied, not its first bytes");
    };
    assert_eq!((region.src_offset, region.dst_offset), (0, 0));
    keep(Command::CopyOfBytes {
        into,
        size: region.size,
    });
}

/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkCmdCopyBufferToImage(
    commands: vk::CommandBuffer,
    buffer: vk::Buffer,
    image: vk::Image,
    layout: vk::ImageLayout,
    count: u32,
    regions: *const vk::BufferImageCopy,
) {
    let own = STATE.with(|state| state.copy.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same.
    let regions = unsafe {
        own(commands, buffer, image, layout, count, regions);
        listed(regions, count).to_vec()
    };
    keep(Command::Copy {
        image,
        layout,
        regions,
    });
}

/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkCmdBeginRenderPass(
    commands: vk::CommandBuffer,
    begin: *const vk::RenderPassBeginInfo<'_>,
    contents: vk::SubpassContents,
) {
    let own = STATE.with(|state| state.pass.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same.
    unsafe { own(commands, begin, contents) };
    keep(Command::Pass);
}
