//! The driver refuses each call in turn: what follows is an error told, by which the device is lost or
//! goes on, never a panic, a wait without end, an object left or one destroyed while it is in use, which
//! the validation layers would tell.
//!
//! The functions of the driver are found by their names, one by one, as an instance opens and then its
//! device: here each that may fail is found as one of this file's, which fails when it is told to, or calls
//! the driver's. Nothing of it is in what programs run.

use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_void};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

use super::*;
use crate::gpu::{LARGEST_STAGING, LossKind};

/// Which calls fail, and how.
#[derive(Clone, Copy, Debug)]
pub(super) enum Fault {
    /// The call of this number, counted from 0.
    Once(usize, vk::Result),
    /// For lack of memory, that call and all those after it, but the waits.
    Since(usize),
    /// The next call of this name.
    Next(&'static str, vk::Result),
    /// Every call of this name.
    #[cfg_attr(
        not(feature = "uwui"),
        expect(dead_code, reason = "asked of uwui's calls alone")
    )]
    Each(&'static str, vk::Result),
}

/// What is asked of the driver on this thread.
#[derive(Debug, Default)]
struct Calls {
    /// Whether the driver's functions are to be replaced, for what this thread opens.
    injected: bool,
    fault: Option<Fault>,
    /// How many of the next waits for the whole device fail, for lack of memory.
    waits: usize,
    /// The name of each call made that may fail.
    made: Vec<&'static str>,
    /// The first that failed.
    failed: Option<&'static str>,
    /// Whether what is asked now is asked again, whole, when memory lacks.
    tried_again: bool,
    /// Whether the first that failed was made for such a thing.
    failed_tried_again: bool,
}

thread_local! {
    static CALLS: RefCell<Calls> = RefCell::default();
}

const WAIT: &str = "vkDeviceWaitIdle";

/// The error of a call that lacks memory.
const LACKS: vk::Result = vk::Result::ERROR_OUT_OF_HOST_MEMORY;

/// The error with which the call of `name` that is made now is to fail, if it is.
fn fault(name: &'static str) -> Option<vk::Result> {
    CALLS.with_borrow_mut(|calls| {
        let error = calls.next(name);
        if error.is_some() && calls.failed.is_none() {
            calls.failed = Some(name);
            calls.failed_tried_again = calls.tried_again;
        }
        error
    })
}

impl Calls {
    /// Counts a call of `name`, and gives the error with which it is to fail, if it is.
    fn next(&mut self, name: &'static str) -> Option<vk::Result> {
        let number = self.made.len();
        self.made.push(name);
        if name == WAIT && self.waits > 0 {
            self.waits -= 1;
            return Some(LACKS);
        }
        match self.fault? {
            Fault::Once(failing, error) => (failing == number).then_some(error),
            Fault::Since(first) => {
                let waits = [WAIT, "vkWaitSemaphores"].contains(&name);
                (first <= number && !waits).then_some(LACKS)
            }
            Fault::Next(next, error) => (next == name).then(|| {
                self.fault = None;
                error
            }),
            Fault::Each(each, error) => (each == name).then_some(error),
        }
    }
}

/// Makes the calls of this thread fail as `fault` says, from now on, and counts them from 0.
pub(super) fn inject(fault: Option<Fault>) {
    CALLS.set(Calls {
        injected: true,
        fault,
        ..Calls::default()
    });
}

/// Makes the next `count` waits for the whole device fail on this thread.
pub(super) fn fail_waits(count: usize) {
    CALLS.with_borrow_mut(|calls| calls.waits = count);
}

/// How many calls of `name` this thread made since the last [`inject`].
pub(super) fn calls(name: &str) -> usize {
    made().iter().filter(|call| **call == name).count()
}

/// How many waits are still to fail on this thread.
fn waits_to_fail() -> usize {
    CALLS.with_borrow(|calls| calls.waits)
}

/// The first call that failed on this thread since the last [`inject`].
pub(super) fn failed() -> Option<&'static str> {
    CALLS.with_borrow(|calls| calls.failed)
}

/// The calls made on this thread since the last [`inject`].
pub(super) fn made() -> Vec<&'static str> {
    CALLS.with_borrow(|calls| calls.made.clone())
}

/// A function that fails when it is told to, for each function of Vulkan's named, of the type and with the
/// arguments given.
macro_rules! failing {
    ($($name:ident: $type:ident($($argument:ident: $of:ty),*);)*) => {
        /// The functions that may fail.
        pub(super) const MAY_FAIL: &[&str] = &[$(stringify!($name)),*];

        /// What takes the place of `real`, the driver's function `name`, if that may fail.
        #[expect(unsafe_code, reason = "functions called as the driver's are")]
        fn failing(name: &str, real: *const c_void) -> Option<*const c_void> {
            match name {
                $(stringify!($name) => {
                    static REAL: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
                    unsafe extern "system" fn failing($($argument: $of),*) -> vk::Result {
                        let error = fault(stringify!($name));
                        // The work of a device that is lost is over, which only the driver can make true.
                        let ends = stringify!($name) == WAIT && error == Some(vk::Result::ERROR_DEVICE_LOST);
                        if let Some(error) = error.filter(|_| !ends) {
                            return error;
                        }
                        let real = REAL.load(Ordering::Relaxed);
                        // SAFETY: the driver gave this address for the function of this name, whose type
                        // it is, and the caller keeps to what Vulkan asks of it.
                        let result = unsafe {
                            std::mem::transmute::<*mut c_void, vk::$type>(real)($($argument),*)
                        };
                        error.unwrap_or(result)
                    }
                    // Every device of the process has the same: one driver, one set of layers.
                    REAL.store(real.cast_mut(), Ordering::Relaxed);
                    let failing: vk::$type = failing;
                    Some(failing as *const c_void)
                })*
                _ => None,
            }
        }
    };
}

type Allocator<'a> = *const vk::AllocationCallbacks<'a>;

failing! {
    vkEnumeratePhysicalDevices: PFN_vkEnumeratePhysicalDevices(instance: vk::Instance, count: *mut u32, devices: *mut vk::PhysicalDevice);
    vkEnumerateDeviceExtensionProperties: PFN_vkEnumerateDeviceExtensionProperties(device: vk::PhysicalDevice, layer: *const c_char, count: *mut u32, properties: *mut vk::ExtensionProperties);
    vkCreateDevice: PFN_vkCreateDevice(adapter: vk::PhysicalDevice, info: *const vk::DeviceCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::Device);
    vkCreateSemaphore: PFN_vkCreateSemaphore(device: vk::Device, info: *const vk::SemaphoreCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::Semaphore);
    vkGetSemaphoreCounterValue: PFN_vkGetSemaphoreCounterValue(device: vk::Device, semaphore: vk::Semaphore, value: *mut u64);
    vkWaitSemaphores: PFN_vkWaitSemaphores(device: vk::Device, info: *const vk::SemaphoreWaitInfo<'_>, timeout: u64);
    vkDeviceWaitIdle: PFN_vkDeviceWaitIdle(device: vk::Device);
    vkQueueSubmit2: PFN_vkQueueSubmit2(queue: vk::Queue, count: u32, submissions: *const vk::SubmitInfo2<'_>, fence: vk::Fence);
    vkCreateCommandPool: PFN_vkCreateCommandPool(device: vk::Device, info: *const vk::CommandPoolCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::CommandPool);
    vkResetCommandPool: PFN_vkResetCommandPool(device: vk::Device, pool: vk::CommandPool, flags: vk::CommandPoolResetFlags);
    vkAllocateCommandBuffers: PFN_vkAllocateCommandBuffers(device: vk::Device, info: *const vk::CommandBufferAllocateInfo<'_>, made: *mut vk::CommandBuffer);
    vkBeginCommandBuffer: PFN_vkBeginCommandBuffer(commands: vk::CommandBuffer, info: *const vk::CommandBufferBeginInfo<'_>);
    vkEndCommandBuffer: PFN_vkEndCommandBuffer(commands: vk::CommandBuffer);
    vkAllocateMemory: PFN_vkAllocateMemory(device: vk::Device, info: *const vk::MemoryAllocateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::DeviceMemory);
    vkMapMemory: PFN_vkMapMemory(device: vk::Device, memory: vk::DeviceMemory, offset: vk::DeviceSize, size: vk::DeviceSize, flags: vk::MemoryMapFlags, start: *mut *mut c_void);
    vkCreateBuffer: PFN_vkCreateBuffer(device: vk::Device, info: *const vk::BufferCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::Buffer);
    vkBindBufferMemory: PFN_vkBindBufferMemory(device: vk::Device, buffer: vk::Buffer, memory: vk::DeviceMemory, offset: vk::DeviceSize);
    vkCreateImage: PFN_vkCreateImage(device: vk::Device, info: *const vk::ImageCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::Image);
    vkBindImageMemory: PFN_vkBindImageMemory(device: vk::Device, image: vk::Image, memory: vk::DeviceMemory, offset: vk::DeviceSize);
    vkCreateImageView: PFN_vkCreateImageView(device: vk::Device, info: *const vk::ImageViewCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::ImageView);
    vkCreateSampler: PFN_vkCreateSampler(device: vk::Device, info: *const vk::SamplerCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::Sampler);
    vkCreateDescriptorSetLayout: PFN_vkCreateDescriptorSetLayout(device: vk::Device, info: *const vk::DescriptorSetLayoutCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::DescriptorSetLayout);
    vkCreateDescriptorPool: PFN_vkCreateDescriptorPool(device: vk::Device, info: *const vk::DescriptorPoolCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::DescriptorPool);
    vkAllocateDescriptorSets: PFN_vkAllocateDescriptorSets(device: vk::Device, info: *const vk::DescriptorSetAllocateInfo<'_>, made: *mut vk::DescriptorSet);
    vkCreateShaderModule: PFN_vkCreateShaderModule(device: vk::Device, info: *const vk::ShaderModuleCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::ShaderModule);
    vkCreatePipelineLayout: PFN_vkCreatePipelineLayout(device: vk::Device, info: *const vk::PipelineLayoutCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::PipelineLayout);
    vkCreateRenderPass: PFN_vkCreateRenderPass(device: vk::Device, info: *const vk::RenderPassCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::RenderPass);
    vkCreateFramebuffer: PFN_vkCreateFramebuffer(device: vk::Device, info: *const vk::FramebufferCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::Framebuffer);
    vkCreateGraphicsPipelines: PFN_vkCreateGraphicsPipelines(device: vk::Device, cache: vk::PipelineCache, count: u32, infos: *const vk::GraphicsPipelineCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::Pipeline);
    vkCreateQueryPool: PFN_vkCreateQueryPool(device: vk::Device, info: *const vk::QueryPoolCreateInfo<'_>, allocator: Allocator<'_>, made: *mut vk::QueryPool);
    vkGetQueryPoolResults: PFN_vkGetQueryPoolResults(device: vk::Device, pool: vk::QueryPool, first: u32, count: u32, size: usize, data: *mut c_void, stride: vk::DeviceSize, flags: vk::QueryResultFlags);
    vkCreateHeadlessSurfaceEXT: PFN_vkCreateHeadlessSurfaceEXT(instance: vk::Instance, info: *const vk::HeadlessSurfaceCreateInfoEXT<'_>, allocator: Allocator<'_>, made: *mut vk::SurfaceKHR);
    vkGetPhysicalDeviceSurfaceSupportKHR: PFN_vkGetPhysicalDeviceSurfaceSupportKHR(adapter: vk::PhysicalDevice, family: u32, surface: vk::SurfaceKHR, supported: *mut vk::Bool32);
    vkGetPhysicalDeviceSurfaceCapabilitiesKHR: PFN_vkGetPhysicalDeviceSurfaceCapabilitiesKHR(adapter: vk::PhysicalDevice, surface: vk::SurfaceKHR, capabilities: *mut vk::SurfaceCapabilitiesKHR);
    vkGetPhysicalDeviceSurfaceFormatsKHR: PFN_vkGetPhysicalDeviceSurfaceFormatsKHR(adapter: vk::PhysicalDevice, surface: vk::SurfaceKHR, count: *mut u32, formats: *mut vk::SurfaceFormatKHR);
    vkGetPhysicalDeviceSurfacePresentModesKHR: PFN_vkGetPhysicalDeviceSurfacePresentModesKHR(adapter: vk::PhysicalDevice, surface: vk::SurfaceKHR, count: *mut u32, modes: *mut vk::PresentModeKHR);
    vkCreateSwapchainKHR: PFN_vkCreateSwapchainKHR(device: vk::Device, info: *const vk::SwapchainCreateInfoKHR<'_>, allocator: Allocator<'_>, made: *mut vk::SwapchainKHR);
    vkGetSwapchainImagesKHR: PFN_vkGetSwapchainImagesKHR(device: vk::Device, swapchain: vk::SwapchainKHR, count: *mut u32, images: *mut vk::Image);
    vkAcquireNextImageKHR: PFN_vkAcquireNextImageKHR(device: vk::Device, swapchain: vk::SwapchainKHR, timeout: u64, semaphore: vk::Semaphore, fence: vk::Fence, index: *mut u32);
    vkQueuePresentKHR: PFN_vkQueuePresentKHR(queue: vk::Queue, info: *const vk::PresentInfoKHR<'_>);
    vkSetDebugUtilsObjectNameEXT: PFN_vkSetDebugUtilsObjectNameEXT(device: vk::Device, info: *const vk::DebugUtilsObjectNameInfoEXT<'_>);
}

/// The functions that give no error, by the start of their names. The last always succeeds, Vulkan says.
const NEVER_FAIL: [&str; 14] = [
    "vkDestroy",
    "vkCmd",
    "vkFreeMemory",
    "vkUpdateDescriptorSets",
    "vkGetDeviceQueue",
    "vkGetBufferMemoryRequirements",
    "vkGetImageMemoryRequirements",
    "vkGetPhysicalDeviceProperties",
    "vkGetPhysicalDeviceFeatures",
    "vkGetPhysicalDeviceQueueFamilyProperties",
    "vkGetPhysicalDeviceMemoryProperties",
    "vkGetPhysicalDeviceFormatProperties",
    "vkFreeCommandBuffers",
    "vkFreeDescriptorSets",
];

/// Whether the function `name` serves windows alone.
pub(super) fn of_a_window(name: &str) -> bool {
    name.ends_with("KHR") || name == "vkCreateHeadlessSurfaceEXT"
}

/// Whether uwui's renderer alone calls the function `name`.
fn of_an_interface(name: &str) -> bool {
    ["vkCreateRenderPass", "vkCreateFramebuffer"].contains(&name)
}

/// The address given for the function `name`, `real` being the driver's. None for one that this file does
/// not know: `ash` then ends the program with its name, should it be called. It is to be added above.
fn found(name: &CStr, real: *const c_void) -> *const c_void {
    let name = name.to_str().expect("Vulkan's names are plain");
    if real.is_null() || NEVER_FAIL.iter().any(|start| name.starts_with(start)) {
        return real;
    }
    failing(name, real).unwrap_or(std::ptr::null())
}

/// Vulkan's own way to find a device's functions, with the loader that it belongs to: closed with the last
/// instance, its library would come back at another address.
static FIND: OnceLock<(ash::Entry, vk::PFN_vkGetDeviceProcAddr)> = OnceLock::new();

/// Finds a device's functions, as `vkGetDeviceProcAddr`.
#[expect(unsafe_code, reason = "called as the driver's function is")]
unsafe extern "system" fn find(device: vk::Device, name: *const c_char) -> vk::PFN_vkVoidFunction {
    let (_, find) = FIND.get().expect("set as the instance opened");
    // SAFETY: the caller keeps to what Vulkan asks: a device that lives, and a name that ends with a zero.
    let (real, name) = unsafe { (find(device, name), CStr::from_ptr(name)) };
    let real = real.map_or(std::ptr::null(), |real| real as *const c_void);
    // SAFETY: an address of a function, or null, which is none.
    unsafe { std::mem::transmute(found(name, real)) }
}

/// Finds an instance's functions, as `vkGetInstanceProcAddr`, those of the windows among them.
#[expect(unsafe_code, reason = "called as the loader's function is")]
unsafe extern "system" fn find_of_instance(
    instance: vk::Instance,
    name: *const c_char,
) -> vk::PFN_vkVoidFunction {
    let (entry, _) = FIND.get().expect("set as the instance opened");
    // SAFETY: the caller keeps to what Vulkan asks: an instance that lives, and a name that ends with a zero.
    let (real, name) = unsafe {
        (
            entry.get_instance_proc_addr(instance, name),
            CStr::from_ptr(name),
        )
    };
    let real = real.map_or(std::ptr::null(), |real| real as *const c_void);
    let given = if name == c"vkGetDeviceProcAddr" {
        let find: vk::PFN_vkGetDeviceProcAddr = find;
        find as *const c_void
    } else {
        found(name, real)
    };
    // SAFETY: an address of a function, or null, which is none.
    unsafe { std::mem::transmute(given) }
}

/// Whether the errors may be made here: never on a graphics card, which they might hang.
pub(super) fn on_the_processor() -> bool {
    let opened = Device::open(Opening {
        loss: Arc::default(),
        memory_budget: None,
        lost: None,
    });
    let opened = opened.expect("a driver of Vulkan 1.3 must be there");
    if !opened.software {
        eprintln!("skipped: no error is made on a graphics card");
    }
    opened.software
}

/// `instance`, whose functions and those of its devices fail as [`inject`] says, if this thread injects.
#[expect(unsafe_code, reason = "functions put in the place of the driver's")]
pub(in super::super) fn under_faults(mut instance: instance::Instance) -> instance::Instance {
    if !CALLS.with_borrow(|calls| calls.injected) {
        return instance;
    }
    let handle = instance.raw.handle();
    // SAFETY: the loader's start has no condition; it is open already, for the instance.
    let entry = unsafe { ash::Entry::load() }.expect("the loader is there");
    let _ = FIND.set((entry.clone(), instance.raw.fp_v1_0().get_device_proc_addr));
    let functions = ash::StaticFn {
        get_instance_proc_addr: find_of_instance,
    };
    // SAFETY: each address is that of a function of the type that its name has, or null.
    instance.raw = unsafe { ash::Instance::load(&functions, handle) };
    // SAFETY: as above. The loader's library lives as long as `FIND`.
    instance.entry = unsafe { ash::Entry::from_static_fn(functions) };
    instance
}

/// A device whose driver fails as [`inject`] says.
pub(super) fn open() -> Result<Gpu, GfxError> {
    assert!(CALLS.with_borrow(|calls| calls.injected));
    Gpu::new_by(GpuBackend::Own)
}

/// Reads a texture through a sampler, blocks that are zeros, and a storage buffer.
const SUM: &str = "
@group(0) @binding(0) var colors: texture_2d<f32>;
@group(0) @binding(1) var blocks: texture_2d<f32>;
@group(0) @binding(2) var<storage, read> values: array<vec4<f32>>;
@group(0) @binding(3) var nearest: sampler;

@vertex
fn vs(@location(0) at: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4(at, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = vec2<i32>(at.xy);
    let color = textureSampleLevel(colors, nearest, (vec2<f32>(texel) + 0.5) / 2.0, 0.0);
    return color + textureLoad(blocks, texel, 0) + values[0];
}
";

const COLORS: [u8; 16] = [
    10, 20, 30, 0, 40, 50, 60, 0, 70, 80, 90, 0, 100, 110, 120, 0,
];
/// What [`work`] draws: each of the [`COLORS`], and the opaque green of the storage buffer.
const DRAWN: [u8; 16] = [
    10, 255, 30, 255, 40, 255, 60, 255, 70, 255, 90, 255, 100, 255, 120, 255,
];

/// What [`work`] gives when nothing fails.
fn expected() -> Vec<u8> {
    #[cfg_attr(
        not(feature = "uwui"),
        expect(unused_mut, reason = "it is drawn whole")
    )]
    let mut read = [DRAWN; 2].concat();
    #[cfg(feature = "uwui")]
    read.extend(super::interface::as_written());
    read
}

/// Every kind of thing that the backend does: makes objects of each kind, some of them large, writes them,
/// draws into several samples and resolves them, blended, times, waits, and reads back. Gives [`DRAWN`],
/// twice, then an interface.
fn work(gpu: &Gpu) -> Result<Vec<u8>, GfxError> {
    static PACKAGE: OnceLock<slime_shader::ShaderPackage> = OnceLock::new();
    let package = PACKAGE.get_or_init(|| super::package(SUM).expect("the shader compiles"));
    let shader = gpu.create_shader_module("sum", package)?;
    let entry = |binding, ty| BindGroupLayoutEntry {
        binding,
        visible_to: ShaderStages::Fragment,
        ty,
    };
    let layout = gpu.create_bind_group_layout(
        "sum",
        &[
            entry(0, BindingType::Texture),
            entry(1, BindingType::Texture),
            entry(2, BindingType::StorageBuffer { size: 16 }),
            entry(3, BindingType::Sampler),
        ],
    )?;
    let format = TextureFormat::Rgba8Unorm;
    let pipeline = gpu.create_render_pipeline(&RenderPipelineDescriptor {
        label: "sum",
        shader: &shader,
        vertex_entry_point: "vs",
        vertex_layout: Some(VertexLayout {
            stride: 8,
            attributes: &[VertexAttribute {
                location: 0,
                offset: 0,
                format: VertexFormat::Float32x2,
            }],
        }),
        fragment: Some(FragmentState {
            entry_point: "fs",
            target_format: Some(format),
            blend: Some(Blend::Alpha),
        }),
        bind_group_layouts: &[&layout],
        depth: None,
        cull: CullMode::None,
        multisampled: true,
    })?;
    // More than a megabyte, which goes by a way of its own.
    let mut corners = bytes(&[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    corners.resize((1 << 20) + 8, 0);
    let corners = gpu.create_vertex_buffer("corners", &corners)?;
    let green = gpu.create_storage_buffer("green", 16)?;
    gpu.write_storage_buffer(&green, 0, &bytes(&[0.0, 1.0, 0.0, 1.0]));
    let colors = gpu.create_texture_with_levels("colors", 2, 2, format, &[&COLORS])?;
    // As an uploader does, whose copies never come.
    let (blocks, _) = gpu.stage_texture(
        "blocks",
        (4, 4, 1),
        TextureFormat::Bc7RgbaUnorm,
        &[&[255; 16]],
        LARGEST_STAGING,
        |size| gpu.create_staging("blocks", size),
    )?;
    gpu.zero_texture("blocks", &blocks)?;
    let nearest = SamplerDescriptor {
        mag_filter: Filter::Nearest,
        min_filter: Filter::Nearest,
        ..SamplerDescriptor::default()
    };
    let nearest = gpu.create_sampler("nearest", &nearest)?;
    let held = [
        BindingResource::Texture(&colors),
        BindingResource::Texture(&blocks),
        BindingResource::StorageBuffer(&green),
        BindingResource::Sampler(&nearest),
    ];
    let mut binding = 0..;
    let held = held.map(|resource| BindGroupEntry {
        binding: binding.next().expect("numbers have no end"),
        resource,
    });
    let group = gpu.create_bind_group("sum", &layout, &held)?;
    let timer = gpu.create_timer("sum", 1)?.expect("lavapipe times");
    let depth = gpu.create_depth_target("depth", 2, 2)?;
    let mut read = Vec::new();
    for _ in 0..2 {
        let into = gpu.create_render_target("into", 2, 2, format)?;
        let samples = gpu.create_multisampled_render_target("samples", 2, 2, format)?;
        gpu.submit("sum", |commands| {
            commands.render_depth(&DepthPassDescriptor::new(&depth), |_| {});
            let targets = [ColorTarget::cleared(&samples, LinearColor::BLACK).resolved_into(&into)];
            let pass = RenderPassDescriptor::new(&targets).with_timer(&timer);
            commands.render(&pass, |pass| {
                pass.set_pipeline(&pipeline);
                pass.set_bind_group(0, &group, &[]);
                pass.set_vertex_buffer(0, &corners);
                pass.draw(0..3);
            });
        });
        let reading = gpu.read_render_target_later(&into)?;
        gpu.wait_idle()?;
        let _ = timer.latest(0);
        read.extend(reading.try_read(gpu).expect("the wait is over")?);
    }
    #[cfg(feature = "uwui")]
    read.extend(super::interface::written(gpu)?);
    gpu.check()?;
    Ok(read)
}

/// Does `ask`, which is asked again, whole, when a call that it makes lacks memory.
#[cfg_attr(
    not(feature = "uwui"),
    expect(dead_code, reason = "asked of uwui's calls alone")
)]
pub(super) fn tried_again<T>(ask: impl FnOnce() -> T) -> T {
    CALLS.with_borrow_mut(|calls| calls.tried_again = true);
    let done = ask();
    CALLS.with_borrow_mut(|calls| calls.tried_again = false);
    done
}

/// The calls without which the work is done all the same when they lack memory: the names of objects, the
/// times of a pass, the last wait, tried again, as memory is asked for again, and the buffer of a write,
/// made again at the write's own size.
const DONE_WITHOUT: [&str; 7] = [
    "vkSetDebugUtilsObjectNameEXT",
    "vkGetQueryPoolResults",
    WAIT,
    "vkAllocateMemory",
    "vkMapMemory",
    "vkCreateBuffer",
    "vkBindBufferMemory",
];

/// Opens a device and works with it as `fault` says, and checks what is told of
/// it.
fn check(fault: Fault) {
    inject(Some(fault));
    let gpu = match open() {
        Ok(gpu) => gpu,
        Err(GfxError::DeviceLost { .. } | GfxError::OutOfMemory { .. }) => {
            panic!("an error of a device that is open")
        }
        // Told as it opened.
        Err(_) => return,
    };
    let done = work(&gpu);
    let tried_again = CALLS.with_borrow(|calls| calls.failed_tried_again);
    let Some(name) = CALLS.with_borrow(|calls| calls.failed) else {
        // The call is one of those made as the device closes.
        assert_eq!(done.expect("nothing has failed"), expected());
        drop(gpu);
        return inject(None);
    };
    inject(None);
    match (&done, gpu.check()) {
        (Ok(read), Ok(())) => {
            assert_eq!(*read, expected());
            let done_without = match fault {
                Fault::Once(_, vk::Result::ERROR_DEVICE_LOST) => DONE_WITHOUT[..1].contains(&name),
                _ => tried_again || DONE_WITHOUT.contains(&name),
            };
            assert!(done_without, "the error of {name} is not told");
        }
        (Err(GfxError::OutOfMemory { .. }), Ok(()))
            if !matches!(fault, Fault::Once(_, vk::Result::ERROR_DEVICE_LOST)) => {}
        (Err(GfxError::DeviceLost { .. }), Err(GfxError::DeviceLost { kind, .. })) => {
            let lacks = !matches!(fault, Fault::Once(_, vk::Result::ERROR_DEVICE_LOST));
            let expected = if lacks {
                LossKind::OutOfMemory
            } else {
                LossKind::Driver
            };
            assert_eq!(kind, expected);
        }
        (done, state) => panic!("{done:?} on a device that is {state:?}"),
    }
    if gpu.check().is_ok() {
        // It goes on, as if nothing had failed.
        let again = work(&gpu).expect("nothing fails any more");
        assert_eq!(again, expected());
    }
}

/// The calls that the work makes when none fails.
fn all_calls() -> Vec<&'static str> {
    inject(None);
    let gpu = open().expect("nothing fails");
    let read = work(&gpu).expect("nothing fails");
    assert_eq!(read, expected());
    drop(gpu);
    made()
}

/// Does `check` for each call, on a few threads.
fn for_each_call(fault: impl Fn(usize) -> Fault + Sync) {
    let calls = all_calls();
    for name in MAY_FAIL {
        // Those of the windows have a test of their own, and objects have names for the layers alone.
        let names = name.ends_with("NameEXT") && !instance::validation_is_asked();
        let interface = of_an_interface(name) && !cfg!(feature = "uwui");
        if names || interface || of_a_window(name) {
            continue;
        }
        assert!(calls.contains(name), "the work never calls {name}");
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads.min(4) {
            scope.spawn(|| {
                loop {
                    let number = next.fetch_add(1, Ordering::Relaxed);
                    let Some(name) = calls.get(number) else { break };
                    let checked = catch_unwind(AssertUnwindSafe(|| check(fault(number))));
                    if let Err(panic) = checked {
                        eprintln!("when the call {number}, {name}, fails");
                        std::panic::resume_unwind(panic);
                    }
                }
            });
        }
    });
}

#[test]
fn a_call_that_lacks_memory_is_told() {
    if !on_the_processor() {
        return;
    }
    for_each_call(|number| Fault::Once(number, vk::Result::ERROR_OUT_OF_DEVICE_MEMORY));
}

#[test]
fn a_call_that_loses_the_device_is_told() {
    if !on_the_processor() {
        return;
    }
    for_each_call(|number| Fault::Once(number, vk::Result::ERROR_DEVICE_LOST));
}

#[test]
fn memory_that_lacks_for_good_is_told() {
    if !on_the_processor() {
        return;
    }
    for_each_call(Fault::Since);
}

/// Nobody hears of the error of a write into a buffer that exists: without memory for its bytes, even at
/// its own size, the device is given up, which [`Gpu::check`] says.
#[test]
fn a_small_write_that_no_memory_carries_gives_the_device_up() {
    if !on_the_processor() {
        return;
    }
    inject(None);
    let gpu = open().expect("nothing fails");
    let buffer = gpu.create_storage_buffer("written", 16);
    let buffer = buffer.expect("nothing fails");
    gpu.check().expect("nothing has failed");
    inject(Some(Fault::Since(0)));
    gpu.write_storage_buffer(&buffer, 0, &[1; 16]);
    inject(None);
    let state = gpu.check();
    let kind = LossKind::OutOfMemory;
    assert!(
        matches!(&state, Err(GfxError::DeviceLost { kind: told, .. }) if *told == kind),
        "{state:?}"
    );
}

/// The writes of a large object are submitted as it is made: refused, they lose the device, and nothing is
/// given to who asked for it.
#[test]
fn an_object_whose_writes_are_refused_is_not_given() {
    if !on_the_processor() {
        return;
    }
    let texels = vec![7; 2048 * 2048 * 4];
    let format = TextureFormat::Rgba8Unorm;
    let size = (2048, 2048, 1);
    let texture = |gpu: &Gpu| {
        gpu.create_texture_with_levels("large", 2048, 2048, format, &[&texels])
            .map(drop)
    };
    let zeros = |gpu: &Gpu| {
        let staging = |size| gpu.create_staging("large", size);
        let made = gpu.stage_texture("large", size, format, &[&texels], LARGEST_STAGING, staging);
        gpu.zero_texture("large", &made?.0)
    };
    // Its zeros alone: the copies of an uploader's are its thread's to submit.
    let uploaded = |gpu: &Gpu| {
        let uploader = crate::Uploader::new(gpu, 64 << 10);
        let rank = crate::UploadRank::default();
        let made = uploader.texture("large", &rank, (2048, 2048), format, &[&texels], |_| {});
        made.map(drop)
    };
    let buffer = |gpu: &Gpu| gpu.create_vertex_buffer("large", &texels).map(drop);
    let refused = |make: &dyn Fn(&Gpu) -> Result<(), GfxError>| {
        inject(None);
        let gpu = open().expect("nothing fails");
        inject(Some(Fault::Next("vkQueueSubmit2", LACKS)));
        let made = make(&gpu);
        inject(None);
        assert!(matches!(made, Err(GfxError::DeviceLost { .. })), "{made:?}");
    };
    refused(&texture);
    refused(&zeros);
    refused(&uploaded);
    refused(&buffer);
}

/// A texture of an uploader's is zeros until its copies run. Those of blocks come from a buffer, the second
/// that the first such texture makes: without memory for it, the error names the texture.
#[test]
fn an_uploaders_texture_whose_zeros_lack_memory_is_named() {
    if !on_the_processor() {
        return;
    }
    let make = |fault| {
        inject(None);
        let gpu = open().expect("nothing fails");
        let uploader = crate::Uploader::new(&gpu, 64 << 10);
        inject(fault);
        let rank = crate::UploadRank::default();
        let format = TextureFormat::Bc7RgbaUnorm;
        let texture = uploader.texture("rock", &rank, (4, 4), format, &[&[0; 16]], |_| {});
        let calls = made();
        inject(None);
        (texture.map(drop), calls)
    };
    let (texture, calls) = make(None);
    texture.expect("nothing fails");
    let mut buffers = (calls.iter().enumerate()).filter(|(_, name)| **name == "vkCreateBuffer");
    let (zeros, _) = buffers.nth(1).expect("a buffer of zeros");
    let lacks = vk::Result::ERROR_OUT_OF_DEVICE_MEMORY;
    let (texture, _) = make(Some(Fault::Once(zeros, lacks)));
    let error = texture.expect_err("the zeros lack memory");
    assert!(
        matches!(&error, GfxError::OutOfMemory { label } if label == "rock"),
        "{error}"
    );
}

/// Keeps the GPU at work for a while.
const LONG: &str = "
@vertex
fn vs(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return vec4(f32(index & 1u) * 4.0 - 1.0, f32(index >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    var value = at.x;
    for (var turn = 0; turn < 3000; turn++) {
        value = sin(value) + at.y;
    }
    return vec4(value);
}
";

/// What keeps the GPU at work for a while, each time that it is drawn.
pub(super) struct Long {
    pipeline: RenderPipeline,
    into: RenderTarget,
}

impl Long {
    pub(super) fn new(gpu: &Gpu) -> Self {
        let shader = shader(gpu, "long", LONG);
        let pipeline = gpu.create_render_pipeline(&RenderPipelineDescriptor {
            label: "long",
            shader: &shader,
            vertex_entry_point: "vs",
            vertex_layout: None,
            fragment: Some(FragmentState {
                entry_point: "fs",
                target_format: Some(TextureFormat::Rgba8Unorm),
                blend: None,
            }),
            bind_group_layouts: &[],
            depth: None,
            cull: CullMode::None,
            multisampled: false,
        });
        Self {
            pipeline: pipeline.expect("the pipeline is made"),
            into: target(gpu, "long", (512, 512), TextureFormat::Rgba8Unorm),
        }
    }

    pub(super) fn draw(&self, gpu: &Gpu) {
        gpu.submit("long", |commands| {
            let targets = [ColorTarget::cleared(&self.into, LinearColor::BLACK)];
            commands.render(&RenderPassDescriptor::new(&targets), |pass| {
                pass.set_pipeline(&self.pipeline);
                pass.draw(0..3);
            });
        });
    }
}

/// A device lost by a submission that lacks memory, while the GPU is at work on the one before it, whose
/// objects have no other holder left. The next `waits` for its work fail.
fn lose_at_work(waits: usize) -> Gpu {
    inject(None);
    let gpu = open().expect("nothing fails");
    let long = Long::new(&gpu);
    long.draw(&gpu);
    lose_as_it_is_given_work(&gpu, &long, waits);
    gpu
}

/// Has the submission of `long` lack memory, by which the device is lost, then the next `waits` for its work.
pub(super) fn lose_as_it_is_given_work(gpu: &Gpu, long: &Long, waits: usize) {
    inject(Some(Fault::Next("vkQueueSubmit2", LACKS)));
    fail_waits(waits);
    long.draw(gpu);
    let state = gpu.check();
    assert!(
        matches!(
            state,
            Err(GfxError::DeviceLost {
                kind: LossKind::OutOfMemory,
                ..
            })
        ),
        "{state:?}"
    );
}

#[test]
fn a_device_given_up_is_waited_for_until_it_is_over() {
    if !on_the_processor() {
        return;
    }
    drop(lose_at_work(5));
    // Had anything been destroyed before, the layers would have told it.
    assert_eq!(waits_to_fail(), 0);
}

#[test]
fn a_device_that_cannot_be_waited_for_is_left_open() {
    if !on_the_processor() {
        return;
    }
    let all = usize::MAX;
    let gpu = lose_at_work(all);
    let before = waits_to_fail();
    let start = std::time::Instant::now();
    drop(gpu);
    assert!(before - waits_to_fail() > 1, "it was not tried again");
    assert!(start.elapsed().as_secs() < 5, "it never gave up");
    fail_waits(0);
}
