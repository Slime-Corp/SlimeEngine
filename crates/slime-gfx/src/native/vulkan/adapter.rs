//! Which card draws: what each offers, what the engine needs of it, and its limits.

use std::ffi::CStr;

use ash::{ext, khr, vk};

use super::device::DEPTH_FORMAT;
use super::instance::{Instance, offers};
use super::window::Surface;
use crate::bound::MOST_GROUPS;
use crate::error::GfxError;

/// A card or a program that draws with Vulkan, as its driver tells of it.
#[derive(Clone, Debug)]
pub(super) struct Adapter {
    pub(super) raw: vk::PhysicalDevice,
    pub(super) name: String,
    /// The driver and its version, as it tells them.
    pub(super) driver: String,
    pub(super) kind: vk::PhysicalDeviceType,
    /// The major version of the conformance tests that the driver passed: 0 for none.
    conformance: u8,
    /// What the engine needs and it does not have, if anything.
    lacks: Option<&'static str>,
    pub(super) limits: wgpu::Limits,
    /// The largest block of memory that it gives, and how many at once.
    pub(super) largest_allocation: u64,
    pub(super) allocations: u32,
    /// The queues that draw, and that show images in the window, if there is one.
    pub(super) queue_family: u32,
    /// Whether it shows images in the window, if there is one.
    shows: bool,
    /// Whether a window's images can be drawn into without their sRGB encoding.
    pub(super) shows_unencoded: bool,
    /// Whether it says what it was doing as it was lost.
    pub(super) tells_faults: bool,
    /// What times its work, where it can.
    pub(super) clock: Option<Clock>,
    /// Whether shaders sample textures of compressed blocks, the BC formats.
    pub(super) samples_blocks: bool,
}

/// How the card's timestamps count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Clock {
    /// The nanoseconds that a tick lasts.
    pub(crate) period: f32,
    /// How many of a timestamp's bits count.
    pub(crate) bits: u32,
}

impl Adapter {
    /// The card to draw with, one that shows images in the window of `surface` if there is one.
    ///
    /// # Errors
    ///
    /// [`GfxError::NoAdapter`] if there is none; [`GfxError::Lacks`] if none has all that the engine
    /// needs, for the one it would rather take.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn choose(instance: &Instance, surface: Option<&Surface>) -> Result<Self, GfxError> {
        // SAFETY: the instance lives.
        let all = unsafe { instance.raw.enumerate_physical_devices() }
            .map_err(|error| GfxError::NoAdapter(Box::new(error)))?;
        let all = all
            .into_iter()
            .map(|raw| Self::read(instance, raw, surface));
        best(all.collect())
    }

    /// Whether it draws on the processor.
    pub(super) fn is_software(&self) -> bool {
        self.kind == vk::PhysicalDeviceType::CPU
    }

    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    fn read(instance: &Instance, raw: vk::PhysicalDevice, surface: Option<&Surface>) -> Self {
        let instance = &instance.raw;
        // SAFETY: here and below, `raw` is one of the living instance's.
        let first = unsafe { instance.get_physical_device_properties(raw) };
        let mut adapter = Self {
            raw,
            name: name(&first),
            driver: String::new(),
            kind: first.device_type,
            conformance: 0,
            lacks: None,
            limits: wgpu::Limits::default(),
            largest_allocation: 0,
            allocations: first.limits.max_memory_allocation_count,
            queue_family: 0,
            shows: true,
            shows_unencoded: false,
            tells_faults: false,
            clock: None,
            samples_blocks: false,
        };
        if first.api_version < vk::API_VERSION_1_3 {
            // What follows is asked in the words of 1.3.
            adapter.lacks = Some("Vulkan 1.3");
            // Not hidden for a number that it cannot tell.
            adapter.conformance = 1;
            return adapter;
        }

        let (mut core_1_1, mut core_1_2, mut core_1_3) = (
            vk::PhysicalDeviceVulkan11Properties::default(),
            vk::PhysicalDeviceVulkan12Properties::default(),
            vk::PhysicalDeviceVulkan13Properties::default(),
        );
        let mut properties = vk::PhysicalDeviceProperties2::default()
            .push_next(&mut core_1_1)
            .push_next(&mut core_1_2)
            .push_next(&mut core_1_3);
        // SAFETY: a device of Vulkan 1.3 knows each structure asked.
        unsafe { instance.get_physical_device_properties2(raw, &mut properties) };
        adapter.conformance = core_1_2.conformance_version.major;
        adapter.driver = driver(&core_1_2);
        adapter.largest_allocation = core_1_1.max_memory_allocation_size;
        adapter.limits = limits(&Offered {
            core: &first.limits,
            vendor: first.vendor_id,
            driver: core_1_2.driver_id,
            most_descriptors: core_1_1.max_per_set_descriptors,
            largest_buffer: core_1_3
                .max_buffer_size
                .min(core_1_1.max_memory_allocation_size),
            linux: cfg!(target_os = "linux"),
        });

        // SAFETY: as above.
        let families = unsafe { instance.get_physical_device_queue_family_properties(raw) };
        // The families that draw also copy.
        let mut draw = (0..)
            .zip(&families)
            .filter(|(_, family)| family.queue_flags.contains(vk::QueueFlags::GRAPHICS));
        let Some(first_family) = draw.next() else {
            adapter.lacks = Some("a queue that draws");
            return adapter;
        };
        // SAFETY: as above.
        let extensions = unsafe { instance.enumerate_device_extension_properties(raw) };
        let Ok(extensions) = extensions else {
            adapter.lacks = Some("a driver that lists its extensions");
            return adapter;
        };
        let has = |wanted: &CStr| offers(&extensions, wanted);
        let mut chosen = Some(first_family);
        if let Some(surface) = surface {
            let takes = |&(index, _): &(u32, _)| surface.takes(raw, index);
            let has_images = has(khr::swapchain::NAME);
            chosen = (std::iter::once(first_family).chain(draw).find(takes)).filter(|_| has_images);
        }
        adapter.shows = chosen.is_some();
        adapter.shows_unencoded = has(khr::swapchain_mutable_format::NAME);
        let (index, family) = chosen.unwrap_or(first_family);
        adapter.queue_family = index;
        let bits = family.timestamp_valid_bits;
        adapter.clock = (bits > 0).then_some(Clock {
            period: first.limits.timestamp_period,
            bits,
        });
        // SAFETY: as above.
        let features = unsafe { instance.get_physical_device_features(raw) };
        adapter.samples_blocks = features.texture_compression_bc == vk::TRUE;
        adapter.lacks = lacking(instance, raw, &has);
        if has(ext::device_fault::NAME) {
            let mut faults = vk::PhysicalDeviceFaultFeaturesEXT::default();
            let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut faults);
            // SAFETY: as above, and the driver has the extension of the structure asked.
            unsafe { instance.get_physical_device_features2(raw, &mut features) };
            adapter.tells_faults = faults.device_fault == vk::TRUE;
        }
        adapter
    }
}

/// What the engine needs and `raw`, of Vulkan 1.3 and of the extensions that it `has`, does not have, if
/// anything.
#[expect(unsafe_code, reason = "calls of Vulkan's")]
fn lacking(
    instance: &ash::Instance,
    raw: vk::PhysicalDevice,
    has: &impl Fn(&CStr) -> bool,
) -> Option<&'static str> {
    // The features of 1.3 that the engine uses are those that every driver of 1.3 has.
    if !has(ext::robustness2::NAME) {
        return Some("VK_EXT_robustness2");
    }
    let mut robustness = vk::PhysicalDeviceRobustness2FeaturesEXT::default();
    let mut features = vk::PhysicalDeviceFeatures2::default().push_next(&mut robustness);
    // SAFETY: here and below, `raw` is one of the living instance's; the driver has the extension of the
    // structure asked.
    unsafe { instance.get_physical_device_features2(raw, &mut features) };
    let robust =
        robustness.robust_buffer_access2 == vk::TRUE && robustness.robust_image_access2 == vk::TRUE;
    if !robust {
        return Some("robustBufferAccess2 and robustImageAccess2");
    }
    // SAFETY: as above.
    let depth = unsafe { instance.get_physical_device_format_properties(raw, DEPTH_FORMAT) };
    // The shadows are read through a filter, which Vulkan does not promise for a depth.
    let read = vk::FormatFeatureFlags::DEPTH_STENCIL_ATTACHMENT
        | vk::FormatFeatureFlags::SAMPLED_IMAGE
        | vk::FormatFeatureFlags::SAMPLED_IMAGE_FILTER_LINEAR;
    let filters = depth.optimal_tiling_features.contains(read);
    (!filters).then_some("the filtering of 32-bit depths")
}

/// The best of `adapters`: one that has all that the engine needs, a discrete card first, then an
/// integrated one, then a virtual one, and what draws on the processor last; of two alike, the first. None
/// that does not show images in the window.
fn best(mut known: Vec<Adapter>) -> Result<Adapter, GfxError> {
    let rank = |adapter: &Adapter| match adapter.kind {
        vk::PhysicalDeviceType::DISCRETE_GPU => 0,
        vk::PhysicalDeviceType::INTEGRATED_GPU => 1,
        vk::PhysicalDeviceType::VIRTUAL_GPU => 2,
        vk::PhysicalDeviceType::CPU => 4,
        _ => 3,
    };
    // A driver that passed no conformance test is still being written, as Mesa's for a card just out:
    // wgpu-hal hides it too (30.0.2, `expose_adapter` of `vulkan/adapter.rs`).
    known.retain(|adapter| adapter.conformance > 0);
    let there_are = !known.is_empty();
    known.retain(|adapter| adapter.shows);
    known.sort_by_key(rank);
    let Some(first) = known.first() else {
        let why = if there_are {
            "no GPU shows images in the window"
        } else {
            "no driver of Vulkan offers a GPU, or none that passed Vulkan's conformance tests"
        };
        return Err(GfxError::NoAdapter(why.into()));
    };
    match known.iter().find(|adapter| adapter.lacks.is_none()) {
        Some(able) => Ok(able.clone()),
        None => Err(GfxError::Lacks {
            adapter: first.name.clone(),
            what: first.lacks.expect("none has all"),
        }),
    }
}

/// What a driver says that bears on [`limits`].
#[derive(Clone, Copy)]
struct Offered<'a> {
    core: &'a vk::PhysicalDeviceLimits,
    /// The maker of the card, by its number on the PCI bus.
    vendor: u32,
    driver: vk::DriverId,
    /// The most descriptors that a set holds, whatever their kinds.
    most_descriptors: u32,
    largest_buffer: u64,
    /// Whether the driver runs on Linux.
    linux: bool,
}

const NVIDIA: u32 = 0x10de;
const INTEL: u32 = 0x8086;
const AMD: u32 = 0x1002;
const IMAGINATION: u32 = 0x1010;

/// The card's name, as `properties` tell it.
fn name(properties: &vk::PhysicalDeviceProperties) -> String {
    let name = properties.device_name_as_c_str();
    let name = name.unwrap_or(c"a GPU without a name");
    name.to_string_lossy().into_owned()
}

/// The driver and its version, as `properties` tell them.
fn driver(properties: &vk::PhysicalDeviceVulkan12Properties<'_>) -> String {
    let told = [
        properties.driver_name_as_c_str(),
        properties.driver_info_as_c_str(),
    ];
    let told = told.map(|text| text.unwrap_or_default().to_string_lossy().into_owned());
    told.join(" ").trim().to_owned()
}

/// The most color targets of a pass that the engine counts on.
const MOST_COLORS: u32 = 8;

/// The limits of a device, in wgpu's terms, in which this crate checks what it is asked. Those that
/// nothing asks yet are at the engine's floor.
///
/// Vulkan bounds the kinds of resources alone and together, where the engine checks each alone: each is
/// lowered until their sum fits, as wgpu-hal does (30.0.2, `to_wgpu_limits` of `vulkan/adapter.rs`), from
/// which come the drivers' faults that this avoids.
fn limits(offered: &Offered<'_>) -> wgpu::Limits {
    let core = offered.core;
    // A group may be read by the two stages at once, while Vulkan bounds the whole pipeline.
    let per_stage = |stage: u32, pipeline: u32| stage.min(pipeline / 2);
    let mut textures = per_stage(
        core.max_per_stage_descriptor_sampled_images,
        core.max_descriptor_set_sampled_images,
    );
    let mut samplers = per_stage(
        core.max_per_stage_descriptor_samplers,
        core.max_descriptor_set_samplers,
    );
    let mut uniforms = per_stage(
        core.max_per_stage_descriptor_uniform_buffers,
        core.max_descriptor_set_uniform_buffers,
    );
    let mut storages = per_stage(
        core.max_per_stage_descriptor_storage_buffers,
        core.max_descriptor_set_storage_buffers,
    );
    let mut colors = core
        .max_color_attachments
        .min(core.max_fragment_output_attachments)
        .min(MOST_COLORS);
    // These drivers give for `maxFragmentCombinedOutputResources` far less than they take:
    // https://github.com/gpuweb/gpuweb/issues/3631, https://github.com/gpuweb/gpuweb/issues/4018.
    let misreported = [INTEL, NVIDIA, AMD, IMAGINATION].contains(&offered.vendor)
        || offered.driver == vk::DriverId::MESA_AGXV;
    if !misreported {
        share(
            core.max_fragment_combined_output_resources,
            [&mut storages, &mut colors],
        );
    }
    share(
        core.max_per_stage_resources,
        [&mut textures, &mut uniforms, &mut storages, &mut colors],
    );
    share(
        offered.most_descriptors / 2,
        [&mut textures, &mut uniforms, &mut storages, &mut samplers],
    );
    // Mesa's drivers go wrong on larger buffers, which wgpu-hal caps on Linux but for NVIDIA's own.
    let largest_buffer = if offered.linux && offered.vendor != NVIDIA {
        offered.largest_buffer.min(LARGEST_ON_MESA)
    } else {
        offered.largest_buffer
    };
    let bound = |range: u32| u64::from(range).min(LARGEST_ON_MESA);
    wgpu::Limits {
        max_texture_dimension_2d: core
            .max_image_dimension2_d
            .min(core.max_image_dimension_cube)
            .min(core.max_framebuffer_width)
            .min(core.max_framebuffer_height),
        max_bind_groups: core.max_bound_descriptor_sets.min(MOST_GROUPS as u32),
        // Those of each kind are bounded above; Vulkan bounds no binding's number.
        max_bindings_per_bind_group: offered.most_descriptors.max(1000),
        max_dynamic_uniform_buffers_per_pipeline_layout: core
            .max_descriptor_set_uniform_buffers_dynamic
            .min(uniforms),
        max_sampled_textures_per_shader_stage: textures,
        max_samplers_per_shader_stage: samplers,
        max_storage_buffers_per_shader_stage: storages,
        max_uniform_buffers_per_shader_stage: uniforms,
        max_buffers_and_acceleration_structures_per_shader_stage: u32::MAX,
        max_uniform_buffer_binding_size: bound(core.max_uniform_buffer_range),
        max_storage_buffer_binding_size: bound(core.max_storage_buffer_range),
        max_buffer_size: largest_buffer,
        max_vertex_attributes: core.max_vertex_input_attributes,
        // An attribute, which is within its vertex, then begins no further than the driver takes.
        max_vertex_buffer_array_stride: core
            .max_vertex_input_binding_stride
            .min(core.max_vertex_input_attribute_offset.saturating_add(1)),
        min_uniform_buffer_offset_alignment: alignment(core.min_uniform_buffer_offset_alignment),
        min_storage_buffer_offset_alignment: alignment(core.min_storage_buffer_offset_alignment),
        // One is taken by the position.
        max_inter_stage_shader_variables: core
            .max_vertex_output_components
            .min(core.max_fragment_input_components)
            / 4
            - 1,
        max_color_attachments: colors,
        ..wgpu::Limits::default()
    }
}

/// The largest buffer, and range of one, on Mesa: past it, its compilers count a byte's place in 32
/// bits with a sign.
const LARGEST_ON_MESA: u64 = i32::MAX as u64;

/// An alignment that Vulkan gives in 64 bits: 256 at most, as it promises.
fn alignment(bytes: vk::DeviceSize) -> u32 {
    u32::try_from(bytes).unwrap_or(u32::MAX)
}

/// Lowers `limits` so that all of them together stay within `sum`: the smallest are kept whole, and the
/// others share what is left.
fn share<const N: usize>(sum: u32, mut limits: [&mut u32; N]) {
    limits.sort();
    let (mut left, mut sharing) = (sum, N as u32);
    for limit in limits {
        *limit = (*limit).min(left / sharing);
        left -= *limit;
        sharing -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adapter(name: &str, kind: vk::PhysicalDeviceType, lacks: Option<&'static str>) -> Adapter {
        Adapter {
            raw: vk::PhysicalDevice::null(),
            name: name.to_owned(),
            driver: String::new(),
            kind,
            conformance: 1,
            lacks,
            limits: wgpu::Limits::default(),
            largest_allocation: 1 << 30,
            allocations: 4096,
            queue_family: 0,
            shows: true,
            shows_unencoded: true,
            tells_faults: false,
            clock: None,
            samples_blocks: true,
        }
    }

    #[test]
    fn a_card_comes_before_the_processor_and_one_that_lacks_something_after() {
        let processor = adapter("processor", vk::PhysicalDeviceType::CPU, None);
        let integrated = adapter("integrated", vk::PhysicalDeviceType::INTEGRATED_GPU, None);
        let discrete = adapter("discrete", vk::PhysicalDeviceType::DISCRETE_GPU, None);
        let old = adapter(
            "old",
            vk::PhysicalDeviceType::DISCRETE_GPU,
            Some("Vulkan 1.3"),
        );
        let chosen = |adapters: &[&Adapter]| {
            best(adapters.iter().copied().cloned().collect()).map(|adapter| adapter.name)
        };
        let name = |adapters: &[&Adapter]| chosen(adapters).expect("one is able");
        assert_eq!(name(&[&processor, &integrated, &discrete]), "discrete");
        assert_eq!(name(&[&processor, &integrated]), "integrated");
        assert_eq!(name(&[&old, &processor]), "processor");
        assert_eq!(
            chosen(&[&processor_lacking(), &old])
                .expect_err("none is able")
                .to_string(),
            "the GPU adapter old lacks Vulkan 1.3, which the engine needs"
        );
        assert!(matches!(chosen(&[]), Err(GfxError::NoAdapter(_))));
    }

    fn processor_lacking() -> Adapter {
        adapter(
            "processor",
            vk::PhysicalDeviceType::CPU,
            Some("a queue that draws"),
        )
    }

    /// A fault that wgpu-hal avoids: a driver still being written draws anything.
    #[test]
    fn a_driver_that_passed_no_conformance_test_is_not_taken() {
        let unfinished = Adapter {
            conformance: 0,
            ..adapter("unfinished", vk::PhysicalDeviceType::DISCRETE_GPU, None)
        };
        let processor = adapter("processor", vk::PhysicalDeviceType::CPU, None);
        let chosen = best(vec![unfinished.clone(), processor]).expect("one is able");
        assert_eq!(chosen.name, "processor");
        assert!(matches!(
            best(vec![unfinished]),
            Err(GfxError::NoAdapter(_))
        ));
    }

    /// The card of a computer with two may not be the one of its display.
    #[test]
    fn a_card_that_does_not_show_images_in_the_window_is_not_taken() {
        let elsewhere = Adapter {
            shows: false,
            ..adapter("elsewhere", vk::PhysicalDeviceType::DISCRETE_GPU, None)
        };
        let integrated = adapter("integrated", vk::PhysicalDeviceType::INTEGRATED_GPU, None);
        let chosen = best(vec![elsewhere.clone(), integrated]).expect("one is able");
        assert_eq!(chosen.name, "integrated");
        let refused = best(vec![elsewhere]).expect_err("none is able");
        let GfxError::NoAdapter(why) = refused else {
            panic!("{refused:?}");
        };
        assert_eq!(why.to_string(), "no GPU shows images in the window");
    }

    /// The limits that a card of a desktop computer gives.
    fn core() -> vk::PhysicalDeviceLimits {
        vk::PhysicalDeviceLimits {
            max_image_dimension2_d: 16_384,
            max_image_dimension_cube: 16_384,
            max_framebuffer_width: 16_384,
            max_framebuffer_height: 16_384,
            max_bound_descriptor_sets: 32,
            max_per_stage_descriptor_sampled_images: 1_000_000,
            max_descriptor_set_sampled_images: 1_000_000,
            max_per_stage_descriptor_samplers: 1_000_000,
            max_descriptor_set_samplers: 1_000_000,
            max_per_stage_descriptor_uniform_buffers: 1_000_000,
            max_descriptor_set_uniform_buffers: 1_000_000,
            max_descriptor_set_uniform_buffers_dynamic: 15,
            max_per_stage_descriptor_storage_buffers: 1_000_000,
            max_descriptor_set_storage_buffers: 1_000_000,
            max_per_stage_resources: 4_000_000,
            max_color_attachments: 8,
            max_fragment_output_attachments: 8,
            max_fragment_combined_output_resources: 16,
            max_uniform_buffer_range: u32::MAX,
            max_storage_buffer_range: u32::MAX,
            max_vertex_input_attributes: 32,
            max_vertex_input_binding_stride: 4096,
            max_vertex_input_attribute_offset: 2047,
            max_vertex_output_components: 128,
            max_fragment_input_components: 128,
            min_uniform_buffer_offset_alignment: 64,
            min_storage_buffer_offset_alignment: 16,
            ..vk::PhysicalDeviceLimits::default()
        }
    }

    fn offered(core: &vk::PhysicalDeviceLimits, vendor: u32) -> Offered<'_> {
        Offered {
            core,
            vendor,
            driver: vk::DriverId::MESA_RADV,
            most_descriptors: 2_000_000,
            largest_buffer: 1 << 40,
            linux: true,
        }
    }

    #[test]
    fn the_limits_of_a_desktop_card_are_above_the_floor() {
        let core = core();
        let limits = limits(&offered(&core, AMD));
        assert!(wgpu::Limits::default().check_limits(&limits), "{limits:#?}");
        assert_eq!(limits.max_texture_dimension_2d, 16_384);
        assert_eq!(limits.min_uniform_buffer_offset_alignment, 64);
        assert_eq!(limits.max_bind_groups, 8);
        assert_eq!(limits.max_vertex_buffer_array_stride, 2048);
        assert_eq!(limits.max_inter_stage_shader_variables, 31);
        assert_eq!(limits.max_dynamic_uniform_buffers_per_pipeline_layout, 15);
    }

    /// A fault that wgpu-hal avoids: these drivers give 16 where they take many more.
    #[test]
    fn the_outputs_of_a_fragment_shader_are_bounded_where_the_driver_tells_the_truth() {
        let core = core();
        for vendor in [INTEL, NVIDIA, AMD, IMAGINATION] {
            let limits = limits(&offered(&core, vendor));
            assert!(
                limits.max_storage_buffers_per_shader_stage > 1000,
                "{vendor:#x}"
            );
            assert_eq!(limits.max_color_attachments, 8);
        }
        let limits = limits(&offered(&core, 0));
        assert_eq!(
            limits.max_storage_buffers_per_shader_stage + limits.max_color_attachments,
            16
        );
    }

    /// A fault that wgpu-hal avoids on Linux, but with NVIDIA's own driver.
    #[test]
    fn a_buffer_of_mesa_s_keeps_within_31_bits() {
        let core = core();
        let largest = |vendor, linux| {
            limits(&Offered {
                linux,
                ..offered(&core, vendor)
            })
            .max_buffer_size
        };
        assert_eq!(largest(AMD, true), i32::MAX as u64);
        assert_eq!(largest(NVIDIA, true), 1 << 40);
        assert_eq!(largest(AMD, false), 1 << 40);
    }

    #[test]
    fn the_resources_of_a_stage_fit_together_in_what_the_driver_gives() {
        let narrow = vk::PhysicalDeviceLimits {
            max_per_stage_resources: 128,
            max_per_stage_descriptor_uniform_buffers: 12,
            ..core()
        };
        let limits = limits(&Offered {
            most_descriptors: 200,
            ..offered(&narrow, AMD)
        });
        let read = limits.max_sampled_textures_per_shader_stage
            + limits.max_uniform_buffers_per_shader_stage
            + limits.max_storage_buffers_per_shader_stage;
        assert!(read + limits.max_color_attachments <= 128, "{read}");
        assert!(read + limits.max_samplers_per_shader_stage <= 100, "{read}");
        assert_eq!(
            limits.max_uniform_buffers_per_shader_stage, 12,
            "small enough"
        );
    }

    #[test]
    fn a_sum_is_shared_from_the_smallest() {
        let shared = |sum, mut limits: [u32; 3]| {
            share(sum, limits.each_mut());
            limits
        };
        assert_eq!(shared(3, [3, 3, 3]), [1, 1, 1]);
        assert_eq!(shared(6, [1, 2, 3]), [1, 2, 3]);
        assert_eq!(shared(6, [100, 1, 8]), [3, 1, 2]);
        assert_eq!(shared(12, [80, 2, 80]), [5, 2, 5]);
    }
}
