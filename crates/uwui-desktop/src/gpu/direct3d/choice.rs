//! What Direct3D's half chooses: the GPU, and the color around an image smaller than its window. Plain
//! values in, plain values out: nothing here calls Direct3D nor DXGI.

use uwui::color::Color;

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

/// `color` without its opacity, encoded as sRGB: how the canvas writes it into the window's images,
/// and how DXGI takes the one around them. DXGI refuses what is not from 0 to 1.
pub(super) fn encoded(color: Color) -> [f32; 3] {
    let [r, g, b, _] = color.to_srgb();
    [r, g, b].map(|channel| channel.clamp(0.0, 1.0))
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
        // Half the light is sRGB's 188 of 255.
        let [black, half, white] = encoded(Color::linear(0.0, 0.5, 1.0));
        assert_eq!(black, 0.0);
        // White is a last bit below 1, which no image of 8, 10 or 16 bits tells from it.
        assert!((1.0 - white).abs() < 1e-6, "{white}");
        assert!((half * 255.0 - 187.5).abs() < 0.1);
        // A color out of the display's may lie outside 0 to 1.
        let [below, above, _] = encoded(Color::linear(-0.2, 1.7, 0.0));
        assert_eq!([below, above], [0.0, 1.0]);
    }
}
