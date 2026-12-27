//! A bare Vulkan device for `uwui-render`'s tests, as a host that is not the engine opens one, with
//! `ash`: the host of `uwui_render::vulkan`'s contract. It opens the device, submits, waits, and
//! puts images in the layouts that the renderer asks for. It gives the shared tests what every host
//! of theirs does, by the same names.
//!
//! Where Vulkan's validation layer is installed, it checks every call, those that must wait for one
//! another included (its synchronization validation), and a device that heard a message from it
//! fails its test as it closes. The crate's README says how to name the layer's folder.

#![expect(unsafe_code, reason = "a host calls Vulkan, through ash")]

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ffi::{CStr, c_void};
use std::rc::Rc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use ash::vk::{self, Handle};
pub use uwui_render::Error;
use uwui_render::canvas::{Canvas, CanvasStats, MAX_CANVAS_ITEMS};
use uwui_render::vulkan::{
    CanvasRenderer, DrawContext, GetInstanceProcAddr, ImageView, LentDevice, Target, TargetFormat,
};

use crate::images::{FloatImage, Image, f16s};

const LAYER: &CStr = c"VK_LAYER_KHRONOS_validation";

/// A format of the tests' images.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat {
    R8Unorm,
    Rgba8Unorm,
    Rgba8UnormSrgb,
    Bgra8Unorm,
    Bgra8UnormSrgb,
    Rgba16Float,
}

impl TextureFormat {
    fn vulkan(self) -> vk::Format {
        match self {
            Self::R8Unorm => vk::Format::R8_UNORM,
            Self::Rgba8Unorm => vk::Format::R8G8B8A8_UNORM,
            Self::Rgba8UnormSrgb => vk::Format::R8G8B8A8_SRGB,
            Self::Bgra8Unorm => vk::Format::B8G8R8A8_UNORM,
            Self::Bgra8UnormSrgb => vk::Format::B8G8R8A8_SRGB,
            Self::Rgba16Float => vk::Format::R16G16B16A16_SFLOAT,
        }
    }

    /// The renderer's name for it.
    pub fn target(self) -> TargetFormat {
        match self {
            Self::R8Unorm => panic!("the canvas draws into no target of one channel"),
            Self::Rgba8Unorm => TargetFormat::Rgba8Unorm,
            Self::Rgba8UnormSrgb => TargetFormat::Rgba8UnormSrgb,
            Self::Bgra8Unorm => TargetFormat::Bgra8Unorm,
            Self::Bgra8UnormSrgb => TargetFormat::Bgra8UnormSrgb,
            Self::Rgba16Float => TargetFormat::Rgba16Float,
        }
    }

    /// The bytes of a texel.
    fn size(self) -> u32 {
        match self {
            Self::R8Unorm => 1,
            Self::Rgba8Unorm | Self::Rgba8UnormSrgb | Self::Bgra8Unorm | Self::Bgra8UnormSrgb => 4,
            Self::Rgba16Float => 8,
        }
    }
}

/// What the validation layer said.
type Messages = Mutex<Vec<String>>;

/// An open device, its queue, and the frames submitted to it. All that is made with it holds it, so
/// that it closes last.
struct Open {
    /// The library, whose functions all the others are.
    _entry: ash::Entry,
    get_instance_proc_addr: GetInstanceProcAddr,
    instance: ash::Instance,
    /// Where the validation layer speaks, if it is installed.
    layer: Option<Layer>,
    physical: vk::PhysicalDevice,
    memory: vk::PhysicalDeviceMemoryProperties,
    device: ash::Device,
    family: u32,
    times: bool,
    queue: vk::Queue,
    pool: vk::CommandPool,
    frames: RefCell<Frames>,
}

struct Layer {
    functions: ash::ext::debug_utils::Instance,
    messenger: vk::DebugUtilsMessengerEXT,
    messages: Arc<Messages>,
}

/// The frames of a device, numbered from 1.
#[derive(Default)]
struct Frames {
    /// The last one begun.
    last: u64,
    /// The last one that the GPU finished, with all those before it.
    finished: u64,
    in_flight: VecDeque<Flight>,
}

/// A frame submitted, that the GPU was not seen to finish.
struct Flight {
    frame: u64,
    commands: vk::CommandBuffer,
    done: vk::Fence,
}

/// Keeps what the validation layer says.
///
/// # Safety
///
/// `said` is live, and `messages` points to live [`Messages`].
unsafe extern "system" fn hear(
    _: vk::DebugUtilsMessageSeverityFlagsEXT,
    _: vk::DebugUtilsMessageTypeFlagsEXT,
    said: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
    messages: *mut c_void,
) -> vk::Bool32 {
    // SAFETY: the caller's word, which Vulkan keeps: `said` lives for the call, its texts end with a
    // nul, and `messages` is what `Open::new` gave, which outlives the instance.
    let (name, text, messages) = unsafe {
        (
            (*said).message_id_name_as_c_str(),
            (*said).message_as_c_str(),
            &*messages.cast::<Messages>(),
        )
    };
    let [name, text] = [name, text].map(|text| text.unwrap_or(c"").to_string_lossy());
    messages
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(format!("{name}: {text}"));
    vk::FALSE
}

impl Open {
    /// Opens the most capable device, with nothing turned on; `through` gives the function that
    /// finds Vulkan's, from the library's own, for the renderers made on it.
    fn new(through: fn(GetInstanceProcAddr) -> GetInstanceProcAddr) -> Self {
        // SAFETY: the library is the system's loader of Vulkan, whose start and end do as Vulkan
        // says.
        let entry = unsafe { ash::Entry::load() }
            .expect("Vulkan's loader must be installed; CONTRIBUTING.md lists the drivers");
        // SAFETY: the library is loaded, and this call only reads what is installed.
        let layers = unsafe { entry.enumerate_instance_layer_properties() }.expect("listed");
        let installed = layers
            .iter()
            .any(|layer| layer.layer_name_as_c_str() == Ok(LAYER));
        let messages = Arc::new(Messages::default());
        let mut listener = vk::DebugUtilsMessengerCreateInfoEXT::default()
            .message_severity(
                vk::DebugUtilsMessageSeverityFlagsEXT::WARNING
                    | vk::DebugUtilsMessageSeverityFlagsEXT::ERROR,
            )
            .message_type(
                vk::DebugUtilsMessageTypeFlagsEXT::VALIDATION
                    | vk::DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
            )
            .pfn_user_callback(Some(hear))
            .user_data(Arc::as_ptr(&messages).cast_mut().cast());
        let yes = vk::TRUE;
        let settings = [vk::LayerSettingEXT {
            // The layer reads one `VkBool32` there, at its alignment, as the instance is made.
            value_count: 1,
            p_values: (&raw const yes).cast(),
            ..vk::LayerSettingEXT::default()
                .layer_name(LAYER)
                .setting_name(c"validate_sync")
                .ty(vk::LayerSettingTypeEXT::BOOL32)
        }];
        let mut settings = vk::LayerSettingsCreateInfoEXT::default().settings(&settings);
        let layers = [LAYER.as_ptr()];
        let extensions = [
            vk::EXT_DEBUG_UTILS_NAME.as_ptr(),
            vk::EXT_LAYER_SETTINGS_NAME.as_ptr(),
        ];
        // The oldest version that the renderer draws with.
        let program = vk::ApplicationInfo::default().api_version(vk::API_VERSION_1_1);
        let mut info = vk::InstanceCreateInfo::default().application_info(&program);
        if installed {
            info = info
                .enabled_layer_names(&layers)
                .enabled_extension_names(&extensions)
                .push_next(&mut settings)
                .push_next(&mut listener);
        }
        // SAFETY: the description is whole, and what it points to lives; the layer, which is there,
        // gives both extensions.
        let instance = unsafe { entry.create_instance(&info, None) }.expect("Vulkan 1.1 starts");
        let layer = installed.then(|| {
            let functions = ash::ext::debug_utils::Instance::new(&entry, &instance);
            // SAFETY: the instance is live, its extension turned on, and `messages` lives as long.
            let messenger = unsafe { functions.create_debug_utils_messenger(&listener, None) }
                .expect("the layer is heard");
            Layer {
                functions,
                messenger,
                messages,
            }
        });
        // SAFETY: the instance is live; these calls read what its devices are.
        let physical = unsafe {
            let devices = instance.enumerate_physical_devices().expect("listed");
            devices
                .into_iter()
                .min_by_key(|&device| {
                    match instance.get_physical_device_properties(device).device_type {
                        vk::PhysicalDeviceType::DISCRETE_GPU => 0,
                        vk::PhysicalDeviceType::INTEGRATED_GPU => 1,
                        vk::PhysicalDeviceType::VIRTUAL_GPU => 2,
                        _ => 3,
                    }
                })
                .expect("a GPU must be available; CONTRIBUTING.md lists the drivers")
        };
        // SAFETY: as above.
        let (families, memory) = unsafe {
            (
                instance.get_physical_device_queue_family_properties(physical),
                instance.get_physical_device_memory_properties(physical),
            )
        };
        let family = families
            .iter()
            .position(|family| family.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            .expect("the device draws");
        let times = families[family].timestamp_valid_bits > 0;
        let family = family as u32;
        let queues = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(family)
            .queue_priorities(&[1.0])];
        let info = vk::DeviceCreateInfo::default().queue_create_infos(&queues);
        // SAFETY: the physical device is the instance's, with a queue in that family. The pool is
        // made with the device just opened.
        let (device, queue, pool) = unsafe {
            let device = instance
                .create_device(physical, &info, None)
                .expect("the device opens");
            let queue = device.get_device_queue(family, 0);
            let info = vk::CommandPoolCreateInfo::default().queue_family_index(family);
            let pool = device.create_command_pool(&info, None).expect("made");
            (device, queue, pool)
        };
        // SAFETY: the two types are one function pointer under two names: `vk::Instance` is a
        // transparent wrapper of a pointer.
        let own = unsafe {
            std::mem::transmute::<vk::PFN_vkGetInstanceProcAddr, GetInstanceProcAddr>(
                entry.static_fn().get_instance_proc_addr,
            )
        };
        Self {
            _entry: entry,
            get_instance_proc_addr: through(own),
            instance,
            layer,
            physical,
            memory,
            device,
            family,
            times,
            queue,
            pool,
            frames: RefCell::default(),
        }
    }

    /// Sees which frames the GPU has finished, once it has finished all if `all`.
    ///
    /// A driver was seen to give up a wait without a limit too early: the wait is asked again then,
    /// for a minute at most.
    fn look(&self, all: bool) {
        let start = Instant::now();
        let mut frames = self.frames.borrow_mut();
        while let Some(first) = frames.in_flight.front() {
            let limit = if all { u64::MAX } else { 0 };
            // SAFETY: the device is live, and the fence was submitted with its frame, which is
            // finished once it is signaled: nothing reads the fence nor the command buffer then.
            unsafe {
                match self.device.wait_for_fences(&[first.done], true, limit) {
                    Ok(()) => {}
                    Err(vk::Result::TIMEOUT) if !all => return,
                    Err(vk::Result::TIMEOUT) => {
                        assert!(start.elapsed() < Duration::from_secs(60), "the GPU answers");
                        continue;
                    }
                    Err(error) => panic!("the device answers: {error}"),
                }
                self.device.destroy_fence(first.done, None);
                self.device
                    .free_command_buffers(self.pool, &[first.commands]);
            }
            frames.finished = first.frame;
            frames.in_flight.pop_front();
        }
    }

    /// Memory of the kind `kind` for what `needs` it.
    fn memory(
        &self,
        needs: vk::MemoryRequirements,
        kind: vk::MemoryPropertyFlags,
    ) -> vk::DeviceMemory {
        let index = self
            .memory
            .memory_types_as_slice()
            .iter()
            .enumerate()
            .position(|(index, memory)| {
                needs.memory_type_bits & (1 << index) != 0 && memory.property_flags.contains(kind)
            })
            .expect("the device has such memory");
        let info = vk::MemoryAllocateInfo::default()
            .allocation_size(needs.size)
            .memory_type_index(index as u32);
        // SAFETY: the device is live, and the type one of its own.
        unsafe { self.device.allocate_memory(&info, None) }.expect("allocated")
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // All that was made with the device holds it, and is gone.
        self.look(true);
        // SAFETY: the GPU has finished every frame, nothing made with the device or the instance is
        // left but what is destroyed here, each once, and the listener's messages live until the
        // end of this function, after the instance.
        unsafe {
            self.device.destroy_command_pool(self.pool, None);
            self.device.destroy_device(None);
            if let Some(layer) = &self.layer {
                layer
                    .functions
                    .destroy_debug_utils_messenger(layer.messenger, None);
            }
            self.instance.destroy_instance(None);
        }
        let Some(layer) = &self.layer else { return };
        let messages = layer
            .messages
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if !std::thread::panicking() {
            assert!(
                messages.is_empty(),
                "the validation layer said:\n{}",
                messages.join("\n")
            );
        }
    }
}

/// A device of the machine's most capable GPU, and its queue.
#[derive(Clone)]
pub struct Bare {
    open: Rc<Open>,
}

/// A frame being recorded.
pub struct Recording {
    /// What a renderer draws with.
    pub context: DrawContext,
}

impl Recording {
    fn commands(&self) -> vk::CommandBuffer {
        vk::CommandBuffer::from_raw(self.context.commands)
    }
}

impl Bare {
    pub fn new() -> Self {
        Self::through(|own| own)
    }

    /// A device whose renderers find Vulkan's functions with what `through` gives, from the
    /// library's own.
    pub fn through(through: fn(GetInstanceProcAddr) -> GetInstanceProcAddr) -> Self {
        Self {
            open: Rc::new(Open::new(through)),
        }
    }

    /// What the validation layer said since the last call, which a test takes on itself; none where
    /// the layer is not installed.
    pub fn heard(&self) -> Option<Vec<String>> {
        let layer = self.open.layer.as_ref()?;
        let mut messages = layer
            .messages
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        Some(std::mem::take(&mut *messages))
    }

    /// The device as a renderer takes it.
    pub fn lent(&self) -> LentDevice {
        let open = &self.open;
        LentDevice {
            get_instance_proc_addr: open.get_instance_proc_addr,
            instance: open.instance.handle().as_raw(),
            physical_device: open.physical.as_raw(),
            device: open.device.handle().as_raw(),
            queue_family: open.family,
        }
    }

    /// A renderer of canvases into targets of `format`.
    pub fn renderer(&self, format: TextureFormat) -> Result<Renderer, Error> {
        // SAFETY: the handles are the device's, of Vulkan 1.1, which `Renderer` keeps open; it waits
        // for the GPU before it drops the renderer, and what follows keeps the contract.
        let own = unsafe { CanvasRenderer::new(&self.lent(), format.target())? };
        Ok(Renderer {
            own,
            gpu: self.clone(),
        })
    }

    /// A format of 8 bits a channel into which the canvas writes colors encoded as sRGB.
    pub fn encoded(&self) -> TextureFormat {
        TextureFormat::Rgba8UnormSrgb
    }

    /// Whether the device views an sRGB target without its encoding, as every one does.
    pub fn views_without_srgb(&self) -> bool {
        true
    }

    /// Whether lavapipe draws, which drew the images of `references.rs`. It names its device after
    /// llvmpipe.
    pub fn is_lavapipe(&self) -> bool {
        // SAFETY: the instance is live, and the physical device its own.
        let device = unsafe {
            self.open
                .instance
                .get_physical_device_properties(self.open.physical)
        };
        device
            .device_name_as_c_str()
            .is_ok_and(|name| name.to_bytes().starts_with(b"llvmpipe"))
    }

    /// Whether the device times passes.
    pub fn can_time(&self) -> bool {
        self.open.times
    }

    /// A target of `width` × `height` pixels of `format`, which can be viewed without its sRGB
    /// encoding, sampled and read back, cleared to opaque black.
    pub fn target(&self, label: &str, width: u32, height: u32, format: TextureFormat) -> Texture {
        self.target_of(label, width, height, format, 1)
    }

    /// A target as [`Bare::target`], of `samples` samples a pixel.
    pub fn target_of(
        &self,
        _label: &str,
        width: u32,
        height: u32,
        format: TextureFormat,
        samples: u32,
    ) -> Texture {
        let usage = vk::ImageUsageFlags::COLOR_ATTACHMENT
            | vk::ImageUsageFlags::SAMPLED
            | vk::ImageUsageFlags::TRANSFER_SRC
            | vk::ImageUsageFlags::TRANSFER_DST;
        let target = self.image([width, height], format, samples, usage);
        self.record(|recording| {
            target.0.turn(recording.commands(), Use::WRITTEN);
            let black = vk::ClearColorValue {
                float32: [0.0, 0.0, 0.0, 1.0],
            };
            // SAFETY: the command buffer is being recorded, and the image, in the layout named,
            // lives until the GPU has finished it, as `Allocated` waits.
            unsafe {
                self.open.device.cmd_clear_color_image(
                    recording.commands(),
                    target.0.image,
                    Use::WRITTEN.layout,
                    &black,
                    &[WHOLE],
                );
            }
        });
        target
    }

    /// A texture of `width` × `height` texels of `format`, holding `texels`, row after row.
    pub fn texture(
        &self,
        _label: &str,
        width: u32,
        height: u32,
        format: TextureFormat,
        texels: &[u8],
    ) -> Texture {
        assert_eq!(texels.len() as u32, width * height * format.size());
        let usage = vk::ImageUsageFlags::SAMPLED | vk::ImageUsageFlags::TRANSFER_DST;
        let texture = self.image([width, height], format, 1, usage);
        let mut given = Buffer::new(&self.open, texels.len(), vk::BufferUsageFlags::TRANSFER_SRC);
        given.bytes().copy_from_slice(texels);
        self.record(|recording| {
            texture.0.turn(recording.commands(), Use::WRITTEN);
            // SAFETY: the command buffer is being recorded; the buffer holds the image's texels and
            // the image is in the layout named; both live until the GPU has finished, which is
            // waited for below.
            unsafe {
                self.open.device.cmd_copy_buffer_to_image(
                    recording.commands(),
                    given.buffer,
                    texture.0.image,
                    Use::WRITTEN.layout,
                    &[texture.0.copied()],
                );
            }
        });
        self.wait_idle();
        texture
    }

    /// An image of `size` texels, holding nothing yet.
    fn image(
        &self,
        [width, height]: [u32; 2],
        format: TextureFormat,
        samples: u32,
        usage: vk::ImageUsageFlags,
    ) -> Texture {
        let flags = match format {
            TextureFormat::Rgba8UnormSrgb | TextureFormat::Bgra8UnormSrgb => {
                vk::ImageCreateFlags::MUTABLE_FORMAT
            }
            _ => vk::ImageCreateFlags::empty(),
        };
        let info = vk::ImageCreateInfo::default()
            .flags(flags)
            .image_type(vk::ImageType::TYPE_2D)
            .format(format.vulkan())
            .extent(extent(width, height))
            .mip_levels(1)
            .array_layers(1)
            .samples(vk::SampleCountFlags::from_raw(samples))
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(usage);
        let device = &self.open.device;
        // SAFETY: the device is live, and every one makes such an image; its memory is of a type and
        // a size that it asks for.
        let (image, memory) = unsafe {
            let image = device.create_image(&info, None).expect("made");
            let needs = device.get_image_memory_requirements(image);
            let memory = self.open.memory(needs, vk::MemoryPropertyFlags::empty());
            device.bind_image_memory(image, memory, 0).expect("bound");
            (image, memory)
        };
        Texture(Rc::new(Allocated {
            open: Rc::clone(&self.open),
            image,
            memory,
            size: [width, height],
            claimed: Cell::new([width, height]),
            fresh: Cell::new(false),
            format,
            samples,
            last: Cell::new(Use::NONE),
        }))
    }

    /// Begins a frame: its number is above that of every frame begun before.
    pub fn begin(&self) -> Recording {
        self.open.look(false);
        let device = &self.open.device;
        let info = vk::CommandBufferAllocateInfo::default()
            .command_pool(self.open.pool)
            .command_buffer_count(1);
        let begin = vk::CommandBufferBeginInfo::default()
            .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        // SAFETY: the pool is the device's, of this thread alone, and the command buffer new.
        let commands = unsafe {
            let commands = device.allocate_command_buffers(&info).expect("made")[0];
            device
                .begin_command_buffer(commands, &begin)
                .expect("begun");
            commands
        };
        let mut frames = self.open.frames.borrow_mut();
        frames.last += 1;
        Recording {
            context: DrawContext {
                commands: commands.as_raw(),
                frame: frames.last,
                finished: frames.finished,
            },
        }
    }

    /// Submits a frame, after those begun before it.
    pub fn submit(&self, recording: Recording) {
        let device = &self.open.device;
        let commands = [recording.commands()];
        let info = [vk::SubmitInfo::default().command_buffers(&commands)];
        // SAFETY: the command buffer was begun by `begin`, and what it holds outside a pass, whole;
        // the queue is of this thread alone, and the fence new.
        let done = unsafe {
            device.end_command_buffer(commands[0]).expect("ended");
            let done = device
                .create_fence(&vk::FenceCreateInfo::default(), None)
                .expect("made");
            device
                .queue_submit(self.open.queue, &info, done)
                .expect("submitted");
            done
        };
        let mut frames = self.open.frames.borrow_mut();
        let frame = recording.context.frame;
        assert!(
            frames
                .in_flight
                .back()
                .is_none_or(|last| last.frame < frame),
            "frames are submitted in the order in which they were begun"
        );
        frames.in_flight.push_back(Flight {
            frame,
            commands: commands[0],
            done,
        });
    }

    /// Drops a frame that is never submitted.
    pub fn forget(&self, recording: Recording) {
        // SAFETY: the command buffer is the pool's, and was not submitted.
        unsafe {
            self.open
                .device
                .free_command_buffers(self.open.pool, &[recording.commands()]);
        }
    }

    /// Records what `record` draws in a frame, then submits it, without waiting for the GPU.
    pub fn record<T>(&self, record: impl FnOnce(&mut Recording) -> T) -> T {
        let mut recording = self.begin();
        let drawn = record(&mut recording);
        self.submit(recording);
        drawn
    }

    /// Waits until the GPU has finished what was submitted.
    pub fn wait_idle(&self) {
        self.open.look(true);
    }

    /// Two writes of one image that nothing orders: what the validation layer must hear.
    pub fn race(&self, target: &Texture) {
        self.record(|recording| {
            target.0.turn(recording.commands(), Use::WRITTEN);
            for _ in 0..2 {
                // SAFETY: as in `target_of`; the two write one color, whose order changes nothing.
                unsafe {
                    self.open.device.cmd_clear_color_image(
                        recording.commands(),
                        target.0.image,
                        Use::WRITTEN.layout,
                        &vk::ClearColorValue::default(),
                        &[WHOLE],
                    );
                }
            }
        });
    }

    /// The pixels of `target`, `Rgba16Float`, as floats.
    pub fn read_floats(&self, target: &Texture) -> FloatImage {
        assert_eq!(target.0.format, TextureFormat::Rgba16Float);
        FloatImage {
            width: target.0.size[0],
            pixels: f16s(&self.read_bytes_of(target)),
        }
    }

    /// The pixels of `target`, of 4 bytes a pixel.
    pub fn read_bytes(&self, target: &Texture) -> Image {
        assert_eq!(target.0.format.size(), 4);
        Image {
            pixels: self.read_bytes_of(target),
        }
    }

    /// The bytes of `target`'s pixels, row after row.
    pub fn read_bytes_of(&self, target: &Texture) -> Vec<u8> {
        let [width, height] = target.0.size;
        let length = (width * height * target.0.format.size()) as usize;
        let mut read = Buffer::new(&self.open, length, vk::BufferUsageFlags::TRANSFER_DST);
        self.record(|recording| {
            target.0.turn(recording.commands(), Use::READ);
            let to_host = [vk::MemoryBarrier::default()
                .src_access_mask(vk::AccessFlags::TRANSFER_WRITE)
                .dst_access_mask(vk::AccessFlags::HOST_READ)];
            // SAFETY: the command buffer is being recorded; the image is in the layout named, and
            // the buffer holds its texels; both live until the GPU has finished, which is waited for
            // below.
            unsafe {
                self.open.device.cmd_copy_image_to_buffer(
                    recording.commands(),
                    target.0.image,
                    Use::READ.layout,
                    read.buffer,
                    &[target.0.copied()],
                );
                self.open.device.cmd_pipeline_barrier(
                    recording.commands(),
                    vk::PipelineStageFlags::TRANSFER,
                    vk::PipelineStageFlags::HOST,
                    vk::DependencyFlags::empty(),
                    &to_host,
                    &[],
                    &[],
                );
            }
        });
        self.wait_idle();
        read.bytes().to_vec()
    }
}

/// A renderer that keeps its device open, and that the GPU has finished with when it is dropped.
pub struct Renderer {
    pub own: CanvasRenderer,
    gpu: Bare,
}

impl Renderer {
    /// The most items that one canvas draws with it: every device of Vulkan's has storage buffers
    /// that hold them.
    pub fn max_items(&self) -> usize {
        MAX_CANVAS_ITEMS
    }

    /// Draws `canvas` over `target`, once it and `images` are in the layouts that the renderer asks
    /// for.
    pub fn draw(
        &mut self,
        recording: &mut Recording,
        canvas: &Canvas,
        images: &[&TextureView],
        target: &Texture,
    ) -> Result<CanvasStats, Error> {
        let images: Vec<_> = images
            .iter()
            .map(|image| image.read_in(recording))
            .collect();
        let target = target.drawn_in(recording);
        // SAFETY: the frame is the host's, being recorded; the images and the target are the
        // device's, put in their layouts above, and are destroyed once the GPU is idle (`Allocated`,
        // `TextureView`); `begin` read the frames finished, and `submit` keeps their order. A test
        // that does not submit a frame abandons it.
        unsafe { self.own.draw(&recording.context, canvas, &images, &target) }
    }

    /// Takes back what the draws of `recording` hold, then drops that frame.
    pub fn abandon(&mut self, recording: Recording) {
        let frame = recording.context.frame;
        self.gpu.forget(recording);
        // SAFETY: the frame's one command buffer is gone, and was not submitted.
        unsafe { self.own.abandon(frame) };
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.gpu.wait_idle();
    }
}

/// How the GPU uses an image: the layout that it is in, and what reads or writes it.
#[derive(Clone, Copy)]
struct Use {
    layout: vk::ImageLayout,
    stage: vk::PipelineStageFlags,
    access: vk::AccessFlags,
}

impl Use {
    const NONE: Self = Self {
        layout: vk::ImageLayout::UNDEFINED,
        stage: vk::PipelineStageFlags::TOP_OF_PIPE,
        access: vk::AccessFlags::empty(),
    };
    /// Drawn into by a pass of a renderer's.
    const DRAWN: Self = Self {
        layout: vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        stage: vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT,
        access: vk::AccessFlags::from_raw(
            vk::AccessFlags::COLOR_ATTACHMENT_READ.as_raw()
                | vk::AccessFlags::COLOR_ATTACHMENT_WRITE.as_raw(),
        ),
    };
    /// Read by a renderer's fragment shader.
    const SAMPLED: Self = Self {
        layout: vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        stage: vk::PipelineStageFlags::FRAGMENT_SHADER,
        access: vk::AccessFlags::SHADER_READ,
    };
    /// Copied from.
    const READ: Self = Self {
        layout: vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
        stage: vk::PipelineStageFlags::TRANSFER,
        access: vk::AccessFlags::TRANSFER_READ,
    };
    /// Cleared or copied into.
    const WRITTEN: Self = Self {
        layout: vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        stage: vk::PipelineStageFlags::TRANSFER,
        access: vk::AccessFlags::TRANSFER_WRITE,
    };
}

const WHOLE: vk::ImageSubresourceRange = vk::ImageSubresourceRange {
    aspect_mask: vk::ImageAspectFlags::COLOR,
    base_mip_level: 0,
    level_count: 1,
    base_array_layer: 0,
    layer_count: 1,
};

/// An image and its memory.
pub struct Texture(Rc<Allocated>);

struct Allocated {
    open: Rc<Open>,
    image: vk::Image,
    memory: vk::DeviceMemory,
    size: [u32; 2],
    /// The size that a renderer is told.
    claimed: Cell<[u32; 2]>,
    /// Whether a renderer is told that it holds nothing to keep.
    fresh: Cell<bool>,
    format: TextureFormat,
    samples: u32,
    /// How the last command recorded uses it.
    last: Cell<Use>,
}

impl Texture {
    /// The image as a target that a renderer draws into in the frame `recording`, put in the layout
    /// that it asks for.
    pub fn drawn_in(&self, recording: &Recording) -> Target {
        self.0.turn(recording.commands(), Use::DRAWN);
        self.lent()
    }

    /// The image as a target lent to a renderer.
    pub fn lent(&self) -> Target {
        Target {
            image: self.0.image.as_raw(),
            format: self.0.format.target(),
            width: self.0.claimed.get()[0],
            height: self.0.claimed.get()[1],
            samples: self.0.samples,
            fresh: self.0.fresh.get(),
        }
    }

    /// Has renderers told another size than the image's.
    pub fn claim(&self, size: [u32; 2]) {
        self.0.claimed.set(size);
    }

    /// Has renderers told that the image holds nothing to keep.
    pub fn renew(&self) {
        self.0.fresh.set(true);
    }
}

impl TextureView {
    /// The view as an image that a renderer reads in the frame `recording`, put in the layout that it
    /// asks for.
    pub fn read_in(&self, recording: &Recording) -> ImageView {
        self.of.turn(recording.commands(), Use::SAMPLED);
        ImageView(self.view.as_raw())
    }
}

impl Allocated {
    /// Records what makes the image ready for `next`, after its last use. A pass of a renderer's
    /// after another one needs nothing: it waits by itself.
    fn turn(&self, commands: vk::CommandBuffer, next: Use) {
        let last = self.last.replace(next);
        if last.layout == next.layout {
            return;
        }
        let barrier = [vk::ImageMemoryBarrier::default()
            .src_access_mask(last.access)
            .dst_access_mask(next.access)
            .old_layout(last.layout)
            .new_layout(next.layout)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(self.image)
            .subresource_range(WHOLE)];
        // SAFETY: the command buffer is being recorded, outside a pass; the image is live and in the
        // layout that its last use left it in.
        unsafe {
            self.open.device.cmd_pipeline_barrier(
                commands,
                last.stage,
                next.stage,
                vk::DependencyFlags::empty(),
                &[],
                &[],
                &barrier,
            );
        }
    }

    /// The whole image, copied from or into a buffer that holds it without padding.
    fn copied(&self) -> vk::BufferImageCopy {
        vk::BufferImageCopy {
            image_subresource: vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                mip_level: 0,
                base_array_layer: 0,
                layer_count: 1,
            },
            image_extent: extent(self.size[0], self.size[1]),
            ..vk::BufferImageCopy::default()
        }
    }
}

impl Drop for Allocated {
    fn drop(&mut self) {
        self.open.look(true);
        // SAFETY: the GPU has finished every frame submitted, no view is left, which would hold
        // this, and nothing else owns the image or its memory.
        unsafe {
            self.open.device.destroy_image(self.image, None);
            self.open.device.free_memory(self.memory, None);
        }
    }
}

/// The view of the whole of an image, in its format.
pub struct TextureView {
    view: vk::ImageView,
    of: Rc<Allocated>,
}

/// The view of the whole of `texture`, in its format.
pub fn view(texture: &Texture) -> TextureView {
    let of = Rc::clone(&texture.0);
    let info = vk::ImageViewCreateInfo::default()
        .image(of.image)
        .view_type(vk::ImageViewType::TYPE_2D)
        .format(of.format.vulkan())
        .subresource_range(WHOLE);
    // SAFETY: the device and the image, bound to its memory, are live.
    let view = unsafe { of.open.device.create_image_view(&info, None) }.expect("made");
    TextureView { view, of }
}

impl Drop for TextureView {
    fn drop(&mut self) {
        self.of.open.look(true);
        // SAFETY: the GPU has finished every frame submitted, and nothing else owns the view.
        unsafe { self.of.open.device.destroy_image_view(self.view, None) };
    }
}

/// A buffer that the program reaches.
struct Buffer {
    open: Rc<Open>,
    buffer: vk::Buffer,
    memory: vk::DeviceMemory,
    mapped: *mut u8,
    length: usize,
}

impl Buffer {
    fn new(open: &Rc<Open>, length: usize, usage: vk::BufferUsageFlags) -> Self {
        let info = vk::BufferCreateInfo::default()
            .size(length as u64)
            .usage(usage);
        let kind = vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
        let device = &open.device;
        // SAFETY: the device is live; the memory is of a type and a size that the buffer asks for,
        // and the program's to reach.
        let (buffer, memory, mapped) = unsafe {
            let buffer = device.create_buffer(&info, None).expect("made");
            let memory = open.memory(device.get_buffer_memory_requirements(buffer), kind);
            device.bind_buffer_memory(buffer, memory, 0).expect("bound");
            let mapped = device
                .map_memory(memory, 0, vk::WHOLE_SIZE, vk::MemoryMapFlags::empty())
                .expect("mapped");
            // What the program reads before the GPU writes is then a value.
            mapped.write_bytes(0, length);
            (buffer, memory, mapped.cast())
        };
        Self {
            open: Rc::clone(open),
            buffer,
            memory,
            mapped,
            length,
        }
    }

    /// Its bytes, once the GPU has finished every frame.
    fn bytes(&mut self) -> &mut [u8] {
        self.open.look(true);
        // SAFETY: the mapping holds that many bytes, written once at least, is this buffer's alone,
        // lent as it is, and the GPU has finished every frame.
        unsafe { std::slice::from_raw_parts_mut(self.mapped, self.length) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.open.look(true);
        // SAFETY: the GPU has finished every frame submitted, and nothing else owns the buffer or
        // its memory, which freeing unmaps.
        unsafe {
            self.open.device.destroy_buffer(self.buffer, None);
            self.open.device.free_memory(self.memory, None);
        }
    }
}

fn extent(width: u32, height: u32) -> vk::Extent3D {
    vk::Extent3D {
        width,
        height,
        depth: 1,
    }
}
