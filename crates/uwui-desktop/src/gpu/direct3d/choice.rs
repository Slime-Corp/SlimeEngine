//! What Direct3D's half chooses: the GPU, and the color around an image smaller than its window. Plain
//! values in, plain values out: nothing here calls Direct3D nor DXGI.

/// The environment variable that names which GPU draws, where the machine has several: `low`, the one
/// that uses the least power, as without it, or `high`, the one that draws the fastest.
const PREFERENCE_VARIABLE: &str = "UWUI_POWER_PREFERENCE";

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
}

/// What DXGI tells of a GPU.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Gpu {
    pub(super) name: String,
    /// Its maker, and its model among the maker's, as the PCI bus numbers them.
    pub(super) vendor: u32,
    pub(super) device: u32,
    /// Whether DXGI says that it is the processor.
    pub(super) said_software: bool,
}

/// Microsoft, among the makers of GPUs: WARP, its renderer on the processor, is all that it has.
const MICROSOFT: u32 = 0x1414;
const WARP: u32 = 0x8c;

const INTEL: u32 = 0x8086;

impl Gpu {
    /// Whether it is the processor. Without a display, Windows lists WARP a second time, as if it were
    /// a GPU: its numbers tell it.
    pub(super) fn software(&self) -> bool {
        self.said_software || (self.vendor, self.device) == (MICROSOFT, WARP)
    }

    /// Whether it is an integrated GPU of Intel's fourth generation, of 2013, from which Intel took
    /// Direct3D 12 away for a fault of security (Intel's support, article 000057520). The drivers from
    /// before still open a device, and were seen to lose it later: Windows' renderer draws instead.
    pub(super) fn lost_direct3d_12(&self) -> bool {
        let (family, tier, model) = (self.device >> 8, self.device >> 4 & 0xf, self.device & 0xf);
        self.vendor == INTEL
            && matches!(family, 0x04 | 0x0a | 0x0c | 0x0d)
            && tier <= 2
            && matches!(model, 0x2 | 0x6 | 0xa | 0xb | 0xe)
    }

    /// The GPU, its driver and Direct3D, as a crash report tells them. `driver` is the driver's
    /// version, of four numbers of 16 bits, if DXGI knows it.
    pub(super) fn described(&self, driver: Option<i64>) -> String {
        let driver = driver.map_or("unknown".to_owned(), |version| {
            [48, 32, 16, 0]
                .map(|place| (version >> place & 0xffff).to_string())
                .join(".")
        });
        format!("{}, driver {driver}, Direct3D 12", self.name)
    }
}

/// The sRGB encoding of `linear`, from 0 to 1: how the canvas writes a color into the window's images,
/// and how DXGI takes the one around them.
///
/// The formula of `slime_color::linear_to_srgb`, a crate that this one does not name.
pub(super) fn encoded(linear: f32) -> f32 {
    let linear = linear.clamp(0.0, 1.0);
    if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gpu(vendor: u32, device: u32) -> Gpu {
        Gpu {
            name: "A GPU".to_owned(),
            vendor,
            device,
            said_software: false,
        }
    }

    #[test]
    fn the_variable_names_two_preferences_alone() {
        assert_eq!(Preference::named("low"), Some(Preference::LowPower));
        assert_eq!(Preference::named("high"), Some(Preference::HighPerformance));
        for other in ["", "Low", "none", "1"] {
            assert_eq!(Preference::named(other), None, "{other:?}");
        }
    }

    #[test]
    fn windows_renderer_is_the_processor_even_where_it_passes_for_a_gpu() {
        assert!(gpu(MICROSOFT, WARP).software());
        let said = Gpu {
            said_software: true,
            ..gpu(0x1234, 0x5678)
        };
        assert!(said.software());
        assert!(!gpu(0x1002, WARP).software());
    }

    #[test]
    fn intels_fourth_generation_alone_draws_nothing() {
        // HD Graphics 4600 of a desktop, 4400 of a laptop, Iris Pro 5200.
        for device in [0x0412, 0x0a16, 0x0d22] {
            assert!(gpu(INTEL, device).lost_direct3d_12(), "{device:#x}");
            assert!(!gpu(0x10de, device).lost_direct3d_12(), "{device:#x}");
        }
        // Those before and after: Ivy Bridge, Bay Trail, Broadwell, Skylake, Broxton, Tiger Lake.
        for device in [0x0162, 0x0f31, 0x1616, 0x1912, 0x0a84, 0x9a49] {
            assert!(!gpu(INTEL, device).lost_direct3d_12(), "{device:#x}");
        }
    }

    #[test]
    fn a_gpu_is_told_with_its_drivers_version() {
        let gpu = gpu(INTEL, 0x9a49);
        assert_eq!(
            gpu.described(Some(31 << 48 | 101 << 16 | 5382)),
            "A GPU, driver 31.0.101.5382, Direct3D 12"
        );
        assert_eq!(gpu.described(None), "A GPU, driver unknown, Direct3D 12");
    }

    #[test]
    fn a_color_is_encoded_as_srgb() {
        assert_eq!([0.0, 1.0].map(encoded), [0.0, 1.0]);
        // Half the light is sRGB's 188 of 255.
        assert!((encoded(0.5) * 255.0 - 187.5).abs() < 0.1);
        // DXGI refuses what is not from 0 to 1, as a color out of the display's may be.
        assert_eq!([-0.2, 1.7].map(encoded), [0.0, 1.0]);
    }
}
