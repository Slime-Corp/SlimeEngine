//! What Vulkan's half chooses: the GPU, the images' format, how they are shown and their size. Plain
//! values in, plain values out: nothing here calls Vulkan.

use ash::vk;
use uwui_render::vulkan::TargetFormat;

/// The environment variable that names which GPU draws, where the machine has several: `low`, the one
/// that uses the least power, as without it, or `high`, the one that draws the fastest.
const PREFERENCE_VARIABLE: &str = "UWUI_POWER_PREFERENCE";

/// A GPU, as a preference places it among the others.
#[derive(Clone, Copy)]
pub(super) struct Candidate {
    pub(super) kind: vk::PhysicalDeviceType,
    /// Whether its driver passed a version of Vulkan's conformance tests, or says nothing of it.
    pub(super) conformant: bool,
}

/// Which GPU draws the windows, where several can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Preference {
    /// The one that uses the least power: an integrated GPU before a discrete one.
    LowPower,
    /// The one that draws the fastest: a discrete GPU before an integrated one.
    HighPerformance,
}

impl Preference {
    /// What the environment asks: the least power where it asks nothing.
    pub(super) fn from_env() -> Self {
        let Some(asked) = std::env::var_os(PREFERENCE_VARIABLE) else {
            return Self::LowPower;
        };
        asked.to_str().and_then(Self::named).unwrap_or_else(|| {
            tracing::warn!(
                ?asked,
                "{PREFERENCE_VARIABLE} is `low` or `high`: the GPU that uses the least power draws"
            );
            Self::LowPower
        })
    }

    /// The preference that the variable's value names.
    fn named(value: &str) -> Option<Self> {
        match value {
            "low" => Some(Self::LowPower),
            "high" => Some(Self::HighPerformance),
            _ => None,
        }
    }

    /// The place of `gpu` among the others: the lowest is tried first. One whose driver says that it
    /// passed no version of Vulkan's conformance tests, as Mesa's for some old GPUs, comes after all
    /// those that did: it may draw wrong. One on the processor is always the last.
    fn place(self, gpu: Candidate) -> (bool, bool, u32) {
        let on_the_processor = gpu.kind == vk::PhysicalDeviceType::CPU;
        let by_kind = match (gpu.kind, self) {
            (vk::PhysicalDeviceType::INTEGRATED_GPU, Self::LowPower)
            | (vk::PhysicalDeviceType::DISCRETE_GPU, Self::HighPerformance) => 0,
            (vk::PhysicalDeviceType::INTEGRATED_GPU | vk::PhysicalDeviceType::DISCRETE_GPU, _) => 1,
            (vk::PhysicalDeviceType::VIRTUAL_GPU, _) => 3,
            _ => 2,
        };
        (on_the_processor, !gpu.conformant, by_kind)
    }

    /// The first of `gpus` that `fits`, which is given its place in them, asked in the order of the
    /// preference, and in the system's where it is the same: what it gives. The GPUs after it are not
    /// asked.
    pub(super) fn first<T>(
        self,
        gpus: &[Candidate],
        fits: impl FnMut(usize) -> Option<T>,
    ) -> Option<T> {
        let mut order: Vec<usize> = (0..gpus.len()).collect();
        order.sort_by_key(|&at| self.place(gpus[at]));
        order.into_iter().find_map(fits)
    }
}

/// The first format of `offered` that the canvas draws a window's images in, by Vulkan's name and by
/// the canvas's: of 8 bits a channel, without an encoding of its own, since the canvas writes its
/// colors encoded, and shown as sRGB.
pub(super) fn format(offered: &[vk::SurfaceFormatKHR]) -> Option<(vk::Format, TargetFormat)> {
    offered
        .iter()
        .filter(|each| each.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR)
        .find_map(|each| {
            let format = match each.format {
                vk::Format::B8G8R8A8_UNORM => TargetFormat::Bgra8Unorm,
                vk::Format::R8G8B8A8_UNORM => TargetFormat::Rgba8Unorm,
                _ => return None,
            };
            Some((each.format, format))
        })
}

/// How images are presented: Mailbox where the surface offers it, under which presenting never waits
/// (`docs/adr/0021-present-modes.md`), else FIFO, which every surface offers.
pub(super) fn present_mode(offered: &[vk::PresentModeKHR]) -> vk::PresentModeKHR {
    if offered.contains(&vk::PresentModeKHR::MAILBOX) {
        vk::PresentModeKHR::MAILBOX
    } else {
        vk::PresentModeKHR::FIFO
    }
}

/// The alpha of a window's images, of what the surface `offers`: premultiplied where the window is
/// `translucent` and the surface offers it; opaque otherwise, or, where the surface knows no opaque
/// images, what the platform's own window decides, or the only one offered.
pub(super) fn alpha(
    offers: vk::CompositeAlphaFlagsKHR,
    translucent: bool,
) -> vk::CompositeAlphaFlagsKHR {
    let premultiplied = vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED;
    if translucent && offers.contains(premultiplied) {
        return premultiplied;
    }
    [
        vk::CompositeAlphaFlagsKHR::OPAQUE,
        vk::CompositeAlphaFlagsKHR::INHERIT,
        vk::CompositeAlphaFlagsKHR::POST_MULTIPLIED,
    ]
    .into_iter()
    .find(|&each| offers.contains(each))
    .unwrap_or(premultiplied)
}

/// How many images the swap chain is asked for: three, one shown, one waiting to be and one drawn,
/// within what the surface allows.
pub(super) fn image_count(surface: &vk::SurfaceCapabilitiesKHR) -> u32 {
    let count = surface.min_image_count.max(3);
    // Zero says that there is no greatest count.
    match surface.max_image_count {
        0 => count,
        most => count.min(most),
    }
}

/// What Vulkan calls the extent of a surface whose size its images decide, as on Wayland.
const DECIDED_BY_THE_IMAGES: u32 = u32::MAX;

/// Whether the surface's size follows its images', rather than its window's.
pub(super) fn follows_the_images(surface: &vk::SurfaceCapabilitiesKHR) -> bool {
    surface.current_extent.width == DECIDED_BY_THE_IMAGES
}

/// The images' size: the window's own where the surface tells one, as on X11, else `asked`, within
/// what the surface allows; none while the window holds no pixel, as one minimized.
pub(super) fn extent(
    surface: &vk::SurfaceCapabilitiesKHR,
    [width, height]: [u32; 2],
) -> Option<vk::Extent2D> {
    let extent = if follows_the_images(surface) {
        let (least, most) = (surface.min_image_extent, surface.max_image_extent);
        vk::Extent2D {
            width: width.max(least.width).min(most.width),
            height: height.max(least.height).min(most.height),
        }
    } else {
        surface.current_extent
    };
    (extent.width > 0 && extent.height > 0).then_some(extent)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DISCRETE: Candidate = conformant(vk::PhysicalDeviceType::DISCRETE_GPU);
    const INTEGRATED: Candidate = conformant(vk::PhysicalDeviceType::INTEGRATED_GPU);
    const VIRTUAL: Candidate = conformant(vk::PhysicalDeviceType::VIRTUAL_GPU);
    const PROCESSOR: Candidate = conformant(vk::PhysicalDeviceType::CPU);
    const OTHER: Candidate = conformant(vk::PhysicalDeviceType::OTHER);

    const fn conformant(kind: vk::PhysicalDeviceType) -> Candidate {
        Candidate {
            kind,
            conformant: true,
        }
    }

    /// `gpu`, of a driver that passed no version of the conformance tests.
    const fn untested(gpu: Candidate) -> Candidate {
        Candidate {
            conformant: false,
            ..gpu
        }
    }

    /// The order in which `preference` asks `gpus`, by their places.
    fn asked(preference: Preference, gpus: &[Candidate]) -> Vec<usize> {
        let mut asked = Vec::new();
        let none: Option<()> = preference.first(gpus, |at| {
            asked.push(at);
            None
        });
        assert_eq!(none, None);
        asked
    }

    #[test]
    fn the_gpu_that_uses_the_least_power_is_asked_first_unless_the_other_is_preferred() {
        let kinds = [PROCESSOR, VIRTUAL, OTHER, DISCRETE, INTEGRATED];
        assert_eq!(asked(Preference::LowPower, &kinds), [4, 3, 2, 1, 0]);
        assert_eq!(asked(Preference::HighPerformance, &kinds), [3, 4, 2, 1, 0]);
        // Two of a kind keep the system's order.
        let twins = [DISCRETE, INTEGRATED, DISCRETE, INTEGRATED];
        assert_eq!(asked(Preference::LowPower, &twins), [1, 3, 0, 2]);
        assert_eq!(asked(Preference::HighPerformance, &twins), [0, 2, 1, 3]);
        assert!(asked(Preference::LowPower, &[]).is_empty());
    }

    #[test]
    fn a_gpu_whose_driver_passed_no_test_is_asked_after_the_others_and_before_the_processor() {
        let gpus = [
            PROCESSOR,
            untested(INTEGRATED),
            untested(DISCRETE),
            VIRTUAL,
            DISCRETE,
        ];
        assert_eq!(asked(Preference::LowPower, &gpus), [4, 3, 1, 2, 0]);
        assert_eq!(asked(Preference::HighPerformance, &gpus), [4, 3, 2, 1, 0]);
        let last = [untested(PROCESSOR), untested(OTHER), PROCESSOR];
        assert_eq!(asked(Preference::LowPower, &last), [1, 2, 0]);
    }

    #[test]
    fn a_gpu_that_cannot_draw_into_the_window_leaves_its_place_and_none_is_asked_after_the_first() {
        let kinds = [DISCRETE, PROCESSOR, INTEGRATED];
        let mut asked = Vec::new();
        let chosen = Preference::LowPower.first(&kinds, |at| {
            asked.push(at);
            (at == 0).then_some(at)
        });
        assert_eq!(chosen, Some(0));
        assert_eq!(asked, [2, 0]);
    }

    #[test]
    fn the_preference_is_named_low_or_high() {
        assert_eq!(Preference::named("low"), Some(Preference::LowPower));
        assert_eq!(Preference::named("high"), Some(Preference::HighPerformance));
        for other in ["", "none", "LOW", "low "] {
            assert_eq!(Preference::named(other), None, "{other:?}");
        }
    }

    fn offered(format: vk::Format, color_space: vk::ColorSpaceKHR) -> vk::SurfaceFormatKHR {
        vk::SurfaceFormatKHR {
            format,
            color_space,
        }
    }

    #[test]
    fn the_format_holds_colors_encoded_by_the_canvas_and_shown_as_srgb() {
        let srgb = vk::ColorSpaceKHR::SRGB_NONLINEAR;
        let wide = vk::ColorSpaceKHR::DISPLAY_P3_NONLINEAR_EXT;
        let bgra = offered(vk::Format::B8G8R8A8_UNORM, srgb);
        let rgba = offered(vk::Format::R8G8B8A8_UNORM, srgb);
        let others = [
            offered(vk::Format::B8G8R8A8_SRGB, srgb),
            offered(vk::Format::A2B10G10R10_UNORM_PACK32, srgb),
            offered(vk::Format::R16G16B16A16_SFLOAT, srgb),
            offered(vk::Format::B8G8R8A8_UNORM, wide),
        ];
        let is_bgra = Some((vk::Format::B8G8R8A8_UNORM, TargetFormat::Bgra8Unorm));
        let is_rgba = Some((vk::Format::R8G8B8A8_UNORM, TargetFormat::Rgba8Unorm));
        let after = |last: &[vk::SurfaceFormatKHR]| format(&[&others, last].concat());
        assert_eq!(after(&[bgra, rgba]), is_bgra);
        assert_eq!(after(&[rgba, bgra]), is_rgba);
        assert_eq!(after(&[]), None);
        assert_eq!(format(&[]), None);
    }

    #[test]
    fn images_are_presented_without_a_wait_where_the_surface_can() {
        let fifo = vk::PresentModeKHR::FIFO;
        let mailbox = vk::PresentModeKHR::MAILBOX;
        let immediate = vk::PresentModeKHR::IMMEDIATE;
        assert_eq!(present_mode(&[immediate, fifo, mailbox]), mailbox);
        assert_eq!(present_mode(&[immediate, fifo]), fifo);
        assert_eq!(present_mode(&[]), fifo);
    }

    #[test]
    fn the_alpha_is_premultiplied_only_where_asked_and_offered() {
        let opaque = vk::CompositeAlphaFlagsKHR::OPAQUE;
        let inherit = vk::CompositeAlphaFlagsKHR::INHERIT;
        let premultiplied = vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED;
        assert_eq!(alpha(opaque | premultiplied, true), premultiplied);
        assert_eq!(alpha(opaque | premultiplied, false), opaque);
        assert_eq!(alpha(opaque | inherit, true), opaque);
        // X11's windows with an alpha of their own offer no opaque images.
        assert_eq!(alpha(inherit | premultiplied, false), inherit);
        assert_eq!(alpha(premultiplied, false), premultiplied);
    }

    fn surface(current: [u32; 2]) -> vk::SurfaceCapabilitiesKHR {
        let extent = |[width, height]: [u32; 2]| vk::Extent2D { width, height };
        vk::SurfaceCapabilitiesKHR {
            min_image_count: 2,
            max_image_count: 0,
            current_extent: extent(current),
            min_image_extent: extent([1, 1]),
            max_image_extent: extent([4096, 2048]),
            ..vk::SurfaceCapabilitiesKHR::default()
        }
    }

    #[test]
    fn the_images_take_the_windows_size_where_it_has_one_and_else_the_one_asked() {
        let given = |surface: &vk::SurfaceCapabilitiesKHR, asked| {
            extent(surface, asked).map(|extent| [extent.width, extent.height])
        };
        let wayland = surface([DECIDED_BY_THE_IMAGES; 2]);
        assert_eq!(given(&wayland, [640, 480]), Some([640, 480]));
        assert_eq!(given(&wayland, [5000, 5000]), Some([4096, 2048]));
        assert_eq!(given(&wayland, [0, 7]), Some([1, 7]));
        let x11 = surface([800, 600]);
        assert_eq!(given(&x11, [640, 480]), Some([800, 600]));
        assert_eq!(given(&surface([0, 0]), [640, 480]), None);
        assert_eq!(given(&surface([800, 0]), [640, 480]), None);
        assert!(follows_the_images(&wayland) && !follows_the_images(&x11));
    }

    #[test]
    fn three_images_are_asked_within_what_the_surface_allows() {
        let counted = |least, most| {
            image_count(&vk::SurfaceCapabilitiesKHR {
                min_image_count: least,
                max_image_count: most,
                ..surface([1, 1])
            })
        };
        assert_eq!(counted(1, 0), 3);
        assert_eq!(counted(2, 8), 3);
        assert_eq!(counted(4, 0), 4);
        assert_eq!(counted(1, 2), 2);
    }
}
