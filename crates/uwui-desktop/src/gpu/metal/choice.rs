//! What Metal's half chooses: the GPU, and the images' size. Plain values in, plain values out: nothing
//! here calls Metal.

/// The environment variable that names which GPU draws, where the Mac has several: `low`, the one that
/// uses the least power, as without it, or `high`, the one that draws the fastest.
const PREFERENCE_VARIABLE: &str = "UWUI_POWER_PREFERENCE";

/// The longest side of an image, in pixels, that every GPU which macOS 15 runs on draws into.
const LONGEST_SIDE: u32 = 16_384;

/// Which GPU draws the windows, where the Mac has several.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::gpu) enum Preference {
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
}

/// What Metal says of a GPU.
#[derive(Clone, Copy, Debug)]
pub(super) struct Kind {
    /// Whether it is the integrated GPU of a Mac that has another: not so for Apple's own, which are
    /// alone.
    pub(super) low_power: bool,
    /// Whether no display can be plugged into it.
    pub(super) headless: bool,
    /// Whether it lies outside the Mac, and may be unplugged.
    pub(super) removable: bool,
}

/// The place in `gpus` of the one that uses the least power, the first of several: an integrated one,
/// else one within the Mac that shows images itself, then one outside it, a headless one last.
pub(super) fn least_power(gpus: &[Kind]) -> Option<usize> {
    (0..gpus.len()).min_by_key(|&at| {
        let gpu = gpus[at];
        (gpu.headless, gpu.removable, !gpu.low_power)
    })
}

/// The place in `gpus` of the one that draws the fastest: one that is not integrated, where there is one.
/// Of several, the one that drives the main display, which is at `shows`: its images need no copy to be
/// shown. Else one within the Mac, whose images are copied faster than those of one outside it.
pub(super) fn fastest(gpus: &[Kind], shows: Option<usize>) -> Option<usize> {
    (0..gpus.len()).min_by_key(|&at| {
        let gpu = gpus[at];
        let shows = shows == Some(at);
        (gpu.low_power, !shows, gpu.removable, gpu.headless)
    })
}

/// The size of the images of a window of `size` pixels: what Metal draws into, one pixel at least each
/// way.
pub(super) fn image_size(size: [u32; 2]) -> [u32; 2] {
    size.map(|side| side.clamp(1, LONGEST_SIDE))
}

#[cfg(test)]
mod tests {
    use super::*;

    const INTEGRATED: Kind = Kind {
        low_power: true,
        headless: false,
        removable: false,
    };
    /// A discrete GPU, or Apple's own.
    const BUILT_IN: Kind = Kind {
        low_power: false,
        ..INTEGRATED
    };
    const EXTERNAL: Kind = Kind {
        removable: true,
        ..BUILT_IN
    };
    const COMPUTES: Kind = Kind {
        headless: true,
        ..BUILT_IN
    };

    #[test]
    fn the_integrated_gpu_draws_unless_it_is_not_there() {
        assert_eq!(least_power(&[BUILT_IN, INTEGRATED]), Some(1));
        assert_eq!(least_power(&[INTEGRATED, BUILT_IN]), Some(0));
        assert_eq!(least_power(&[BUILT_IN]), Some(0));
        assert_eq!(least_power(&[]), None);
    }

    #[test]
    fn a_gpu_that_may_be_unplugged_or_shows_nothing_draws_only_where_it_is_the_last() {
        assert_eq!(least_power(&[COMPUTES, EXTERNAL, BUILT_IN]), Some(2));
        assert_eq!(least_power(&[COMPUTES, EXTERNAL]), Some(1));
        assert_eq!(least_power(&[COMPUTES, COMPUTES]), Some(0));
    }

    /// A Mac that switches between its GPUs by itself has the integrated one drive the display.
    #[test]
    fn the_fastest_gpu_is_the_discrete_one_whichever_drives_the_display() {
        for shows in [None, Some(0), Some(1)] {
            assert_eq!(fastest(&[INTEGRATED, BUILT_IN], shows), Some(1));
        }
        assert_eq!(fastest(&[EXTERNAL, INTEGRATED], Some(1)), Some(0));
    }

    #[test]
    fn a_gpu_outside_the_mac_passes_after_one_within_unless_it_drives_the_display() {
        let gpus = [INTEGRATED, EXTERNAL, BUILT_IN];
        assert_eq!(fastest(&gpus, Some(0)), Some(2));
        assert_eq!(fastest(&gpus, Some(1)), Some(1));
        assert_eq!(fastest(&gpus, Some(2)), Some(2));
    }

    #[test]
    fn of_two_gpus_alike_the_fastest_is_the_one_that_drives_the_display() {
        assert_eq!(fastest(&[COMPUTES, BUILT_IN], None), Some(1));
        for gpu in [BUILT_IN, INTEGRATED] {
            assert_eq!(fastest(&[gpu, gpu], Some(1)), Some(1));
            assert_eq!(fastest(&[gpu], None), Some(0));
        }
        assert_eq!(fastest(&[], None), None);
    }

    #[test]
    fn the_variable_names_two_choices() {
        assert_eq!(Preference::named("low"), Some(Preference::LowPower));
        assert_eq!(Preference::named("high"), Some(Preference::HighPerformance));
        for other in ["", "High", "none"] {
            assert_eq!(Preference::named(other), None);
        }
    }

    #[test]
    fn an_image_has_a_pixel_at_least_and_no_more_than_metal_draws_into() {
        assert_eq!(image_size([0, 7]), [1, 7]);
        assert_eq!(image_size([3840, 2160]), [3840, 2160]);
        assert_eq!(image_size([1, 40_000]), [1, 16_384]);
    }
}
