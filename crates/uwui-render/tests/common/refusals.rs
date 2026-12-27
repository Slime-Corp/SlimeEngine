//! Functions that stand in for Vulkan's own, between a renderer and the driver: they count its calls
//! that may fail and the objects that it made and did not destroy, and refuse its calls from one on,
//! with any result, so that each refusal is tested without a driver that gives it.
//!
//! What they count and refuse is a thread's own: a test and its renderers run on one.

#![expect(
    unsafe_code,
    non_snake_case,
    reason = "the functions are Vulkan's, by its names, called through its pointers"
)]

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};

use ash::vk;
use uwui_render::Error;
use uwui_render::vulkan::GetInstanceProcAddr;

thread_local! {
    static STATE: State = const { State {
        own: Cell::new(None),
        own_of_device: Cell::new(None),
        own_barrier: Cell::new(None),
        own_copy: Cell::new(None),
        calls: RefCell::new(Vec::new()),
        refusal: Cell::new(None),
        live: Cell::new(0),
        barriers: Cell::new(0),
        copies: Cell::new(0),
        dependencies: RefCell::new(Vec::new()),
    } };
}

struct State {
    /// The library's own functions that find the others.
    own: Cell<Option<GetInstanceProcAddr>>,
    own_of_device: Cell<Option<vk::PFN_vkGetDeviceProcAddr>>,
    own_barrier: Cell<Option<vk::PFN_vkCmdPipelineBarrier>>,
    own_copy: Cell<Option<vk::PFN_vkCmdCopyBuffer>>,
    /// The calls that could fail, since they were last [taken](take_calls).
    calls: RefCell<Vec<&'static str>>,
    /// How many calls are still let through, then what the next ones answer.
    refusal: Cell<Option<(usize, vk::Result)>>,
    /// The objects made and not destroyed.
    live: Cell<usize>,
    /// The barriers recorded, since they were last [taken](take_barriers).
    barriers: Cell<usize>,
    /// The copies between buffers recorded, since they were last [taken](take_copies).
    copies: Cell<usize>,
    /// The dependencies of the passes made, since they were last [taken](take_dependencies).
    dependencies: RefCell<Vec<vk::SubpassDependency>>,
}

/// What finds the functions that stand in, before `own`, the library's.
pub fn stand_in(own: GetInstanceProcAddr) -> GetInstanceProcAddr {
    STATE.with(|state| {
        state.own.set(Some(own));
        state.calls.take();
        state.refusal.set(None);
        state.live.set(0);
        state.barriers.set(0);
        state.copies.set(0);
        state.dependencies.take();
    });
    find
}

/// The calls that could fail since the last time they were taken, by their names.
pub fn take_calls() -> Vec<&'static str> {
    STATE.with(|state| state.calls.take())
}

/// The barriers recorded since the last time they were taken.
pub fn take_barriers() -> usize {
    STATE.with(|state| state.barriers.take())
}

/// The copies between buffers recorded since the last time they were taken.
pub fn take_copies() -> usize {
    STATE.with(|state| state.copies.take())
}

/// The dependencies of the passes made since the last time they were taken.
pub fn take_dependencies() -> Vec<vk::SubpassDependency> {
    STATE.with(|state| state.dependencies.take())
}

/// Lets the next `through` calls that can fail do so by themselves, then answers `result` to all.
pub fn refuse_after(through: usize, result: vk::Result) {
    STATE.with(|state| state.refusal.set(Some((through, result))));
}

/// Refuses no call anymore.
pub fn refuse_none() {
    STATE.with(|state| state.refusal.set(None));
}

/// How many objects were made and not destroyed.
pub fn live() -> usize {
    STATE.with(|state| state.live.get())
}

/// Counts the call `name`, and gives what it answers if it is refused.
fn refused(name: &'static str) -> Option<vk::Result> {
    STATE.with(|state| {
        state.calls.borrow_mut().push(name);
        let (through, result) = state.refusal.get()?;
        if through == 0 {
            return Some(result);
        }
        state.refusal.set(Some((through - 1, result)));
        None
    })
}

/// Counts an object made, if `result` says that it was.
fn made(result: vk::Result) -> vk::Result {
    if result == vk::Result::SUCCESS {
        STATE.with(|state| state.live.set(state.live.get() + 1));
    }
    result
}

/// Counts an object destroyed.
fn destroyed() {
    STATE.with(|state| {
        let live = state.live.get();
        state.live.set(live.saturating_sub(1));
    });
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
    let own = STATE.with(|state| state.own.get())?;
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
        STATE.with(|state| state.own_of_device.set(Some(own)));
        Some(std::mem::transmute::<
            vk::PFN_vkGetDeviceProcAddr,
            unsafe extern "system" fn(),
        >(find_of_device))
    }
}

/// `vkCmdPipelineBarrier`, counted.
///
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
    STATE.with(|state| state.barriers.set(state.barriers.get() + 1));
    let own = STATE.with(|state| state.own_barrier.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same.
    unsafe {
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
    }
}

/// `vkCmdCopyBuffer`, counted.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkCmdCopyBuffer(
    commands: vk::CommandBuffer,
    from: vk::Buffer,
    to: vk::Buffer,
    count: u32,
    regions: *const vk::BufferCopy,
) {
    STATE.with(|state| state.copies.set(state.copies.get() + 1));
    let own = STATE.with(|state| state.own_copy.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same.
    unsafe { own(commands, from, to, count, regions) };
}

/// `vkCreateRenderPass`, whose dependencies are kept.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn keep_dependencies(
    device: vk::Device,
    info: *const vk::RenderPassCreateInfo<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    pass: *mut vk::RenderPass,
) -> vk::Result {
    // SAFETY: the caller's word: the description is whole, and names as many dependencies as it says.
    let dependencies = unsafe {
        std::slice::from_raw_parts((*info).p_dependencies, (*info).dependency_count as usize)
    };
    STATE.with(|state| {
        state
            .dependencies
            .borrow_mut()
            .extend_from_slice(dependencies)
    });
    // SAFETY: the caller's word, which is the same.
    unsafe { vkCreateRenderPass(device, info, allocator, pass) }
}

/// Writes functions that stand in for Vulkan's, and `find_of_device`, which finds them.
macro_rules! functions {
    (
        $(make $make:ident($made_type:ident, $make_type:ident, $info:ident);)*
        $(destroy $destroy:ident($destroyed_type:ident, $destroy_type:ident);)*
        $(call $call:ident($call_type:ident)($($argument:ident: $kind:ty),* $(,)?)
            $(makes $object:ident)?;)*
    ) => {
        $(
            /// # Safety
            ///
            /// As Vulkan's.
            unsafe extern "system" fn $make(
                device: vk::Device,
                info: *const vk::$info<'_>,
                allocator: *const vk::AllocationCallbacks<'_>,
                object: *mut vk::$made_type,
            ) -> vk::Result {
                if let Some(result) = refused(stringify!($make)) {
                    return result;
                }
                // SAFETY: the function found by that name is of that type, and the caller's word,
                // which is the same.
                unsafe {
                    let own = own::<vk::$make_type>(device, concat!(stringify!($make), "\0"));
                    made(own(device, info, allocator, object))
                }
            }
        )*
        $(
            /// # Safety
            ///
            /// As Vulkan's.
            unsafe extern "system" fn $destroy(
                device: vk::Device,
                object: vk::$destroyed_type,
                allocator: *const vk::AllocationCallbacks<'_>,
            ) {
                destroyed();
                // SAFETY: the function found by that name is of that type, and the caller's word,
                // which is the same.
                unsafe {
                    let own = own::<vk::$destroy_type>(device, concat!(stringify!($destroy), "\0"));
                    own(device, object, allocator);
                }
            }
        )*
        $(
            /// # Safety
            ///
            /// As Vulkan's.
            unsafe extern "system" fn $call(
                device: vk::Device,
                $($argument: $kind),*
            ) -> vk::Result {
                if let Some(result) = refused(stringify!($call)) {
                    // SAFETY: the caller's word: Vulkan writes one object there, null if refused.
                    $(unsafe { $object.write(Default::default()) };)?
                    return result;
                }
                // SAFETY: the function found by that name is of that type, and the caller's word,
                // which is the same.
                unsafe {
                    let own = own::<vk::$call_type>(device, concat!(stringify!($call), "\0"));
                    let result = own(device, $($argument),*);
                    $(
                        let _ = $object;
                        let result = made(result);
                    )?
                    result
                }
            }
        )*

        /// `vkGetDeviceProcAddr`, which finds this file's functions, and the driver's others.
        ///
        /// # Safety
        ///
        /// As Vulkan's.
        unsafe extern "system" fn find_of_device(
            device: vk::Device,
            name: *const c_char,
        ) -> vk::PFN_vkVoidFunction {
            let own = STATE.with(|state| state.own_of_device.get())?;
            // SAFETY: the caller's word, which is the same.
            let (found, name) = unsafe { (own(device, name)?, CStr::from_ptr(name)) };
            // SAFETY: each function goes back to who asked for it by its name, of the type that
            // Vulkan gives that name: a pointer of a function like any other.
            unsafe {
                Some(match name.to_str().unwrap_or("") {
                    "vkCmdPipelineBarrier" => {
                        let own = std::mem::transmute::<
                            unsafe extern "system" fn(),
                            vk::PFN_vkCmdPipelineBarrier,
                        >(found);
                        STATE.with(|state| state.own_barrier.set(Some(own)));
                        std::mem::transmute::<
                            vk::PFN_vkCmdPipelineBarrier,
                            unsafe extern "system" fn(),
                        >(vkCmdPipelineBarrier)
                    }
                    "vkCmdCopyBuffer" => {
                        let own = std::mem::transmute::<
                            unsafe extern "system" fn(),
                            vk::PFN_vkCmdCopyBuffer,
                        >(found);
                        STATE.with(|state| state.own_copy.set(Some(own)));
                        std::mem::transmute::<vk::PFN_vkCmdCopyBuffer, unsafe extern "system" fn()>(
                            vkCmdCopyBuffer,
                        )
                    }
                    "vkCreateRenderPass" => {
                        std::mem::transmute::<
                            vk::PFN_vkCreateRenderPass,
                            unsafe extern "system" fn(),
                        >(keep_dependencies)
                    }
                    $(stringify!($make) => {
                        std::mem::transmute::<vk::$make_type, unsafe extern "system" fn()>($make)
                    })*
                    $(stringify!($destroy) => {
                        std::mem::transmute::<vk::$destroy_type, unsafe extern "system" fn()>(
                            $destroy,
                        )
                    })*
                    $(stringify!($call) => {
                        std::mem::transmute::<vk::$call_type, unsafe extern "system" fn()>($call)
                    })*
                    _ => found,
                })
            }
        }
    };
}

/// The driver's function `name`, which ends with a nul.
///
/// # Safety
///
/// `device` is live, and `F` is the type that Vulkan gives to the function of that name.
unsafe fn own<F: Copy>(device: vk::Device, name: &'static str) -> F {
    let find = STATE.with(|state| state.own_of_device.get());
    let find = find.expect("the renderer found its functions first");
    let name = CStr::from_bytes_with_nul(name.as_bytes()).expect("one nul, at its end");
    const { assert!(size_of::<F>() == size_of::<unsafe extern "system" fn()>()) };
    // SAFETY: the caller's word: the device is live, and the function of that type, a pointer.
    unsafe {
        let found = find(device, name.as_ptr()).expect("the driver has it");
        std::mem::transmute_copy::<unsafe extern "system" fn(), F>(&found)
    }
}

functions! {
    make vkCreateSampler(Sampler, PFN_vkCreateSampler, SamplerCreateInfo);
    make vkCreateDescriptorSetLayout(
        DescriptorSetLayout, PFN_vkCreateDescriptorSetLayout, DescriptorSetLayoutCreateInfo);
    make vkCreatePipelineLayout(
        PipelineLayout, PFN_vkCreatePipelineLayout, PipelineLayoutCreateInfo);
    make vkCreateRenderPass(RenderPass, PFN_vkCreateRenderPass, RenderPassCreateInfo);
    make vkCreateShaderModule(ShaderModule, PFN_vkCreateShaderModule, ShaderModuleCreateInfo);
    make vkCreateImage(Image, PFN_vkCreateImage, ImageCreateInfo);
    make vkCreateImageView(ImageView, PFN_vkCreateImageView, ImageViewCreateInfo);
    make vkCreateBuffer(Buffer, PFN_vkCreateBuffer, BufferCreateInfo);
    make vkCreateDescriptorPool(
        DescriptorPool, PFN_vkCreateDescriptorPool, DescriptorPoolCreateInfo);
    make vkCreateQueryPool(QueryPool, PFN_vkCreateQueryPool, QueryPoolCreateInfo);
    make vkCreateFramebuffer(Framebuffer, PFN_vkCreateFramebuffer, FramebufferCreateInfo);
    make vkAllocateMemory(DeviceMemory, PFN_vkAllocateMemory, MemoryAllocateInfo);
    destroy vkDestroySampler(Sampler, PFN_vkDestroySampler);
    destroy vkDestroyDescriptorSetLayout(DescriptorSetLayout, PFN_vkDestroyDescriptorSetLayout);
    destroy vkDestroyPipelineLayout(PipelineLayout, PFN_vkDestroyPipelineLayout);
    destroy vkDestroyRenderPass(RenderPass, PFN_vkDestroyRenderPass);
    destroy vkDestroyShaderModule(ShaderModule, PFN_vkDestroyShaderModule);
    destroy vkDestroyImage(Image, PFN_vkDestroyImage);
    destroy vkDestroyImageView(ImageView, PFN_vkDestroyImageView);
    destroy vkDestroyBuffer(Buffer, PFN_vkDestroyBuffer);
    destroy vkDestroyDescriptorPool(DescriptorPool, PFN_vkDestroyDescriptorPool);
    destroy vkDestroyQueryPool(QueryPool, PFN_vkDestroyQueryPool);
    destroy vkDestroyFramebuffer(Framebuffer, PFN_vkDestroyFramebuffer);
    destroy vkDestroyPipeline(Pipeline, PFN_vkDestroyPipeline);
    destroy vkFreeMemory(DeviceMemory, PFN_vkFreeMemory);
    call vkCreateGraphicsPipelines(PFN_vkCreateGraphicsPipelines)(
        cache: vk::PipelineCache, count: u32, infos: *const vk::GraphicsPipelineCreateInfo<'_>,
        allocator: *const vk::AllocationCallbacks<'_>, pipeline: *mut vk::Pipeline)
        makes pipeline;
    call vkBindImageMemory(PFN_vkBindImageMemory)(
        image: vk::Image, memory: vk::DeviceMemory, offset: vk::DeviceSize);
    call vkBindBufferMemory(PFN_vkBindBufferMemory)(
        buffer: vk::Buffer, memory: vk::DeviceMemory, offset: vk::DeviceSize);
    call vkMapMemory(PFN_vkMapMemory)(
        memory: vk::DeviceMemory, offset: vk::DeviceSize, size: vk::DeviceSize,
        flags: vk::MemoryMapFlags, mapped: *mut *mut c_void);
    call vkAllocateDescriptorSets(PFN_vkAllocateDescriptorSets)(
        info: *const vk::DescriptorSetAllocateInfo<'_>, sets: *mut vk::DescriptorSet);
    call vkGetQueryPoolResults(PFN_vkGetQueryPoolResults)(
        queries: vk::QueryPool, first: u32, count: u32, size: usize, data: *mut c_void,
        stride: vk::DeviceSize, flags: vk::QueryResultFlags);
}

/// What a call is refused with in turn.
pub const RESULTS: [vk::Result; 4] = [
    vk::Result::ERROR_OUT_OF_HOST_MEMORY,
    vk::Result::ERROR_OUT_OF_DEVICE_MEMORY,
    vk::Result::ERROR_DEVICE_LOST,
    vk::Result::ERROR_UNKNOWN,
];

/// Whether `error` is what the crate says of `result`, answered to the call `name`.
pub fn says(error: &Error, name: &str, result: vk::Result) -> bool {
    match result {
        vk::Result::ERROR_DEVICE_LOST => matches!(error, Error::DeviceLost),
        vk::Result::ERROR_UNKNOWN => match name {
            "vkCreateShaderModule" | "vkCreateGraphicsPipelines" => {
                matches!(error, Error::Pipeline { .. })
            }
            _ => matches!(error, Error::Refused { .. }),
        },
        _ => matches!(error, Error::OutOfMemory { .. }),
    }
}
