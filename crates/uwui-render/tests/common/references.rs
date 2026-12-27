//! The images kept in `tests/reference/`, as lavapipe draws them, with which each graphics interface
//! compares its own: the canvas's scenes (`scene.rs`) and those of the display lists
//! (`every_text.rs`), each in floats and in 8 bits a channel. No path holds two interfaces: this is
//! what says that they draw the same.
//!
//! Each is a PNG file of the pixels as the target holds them: in 8 bits, encoded as sRGB, which an
//! sRGB target and another one hold alike; in floats, its samples of 16 bits are the bits of the
//! half floats, and a viewer shows them brighter than they are.
//!
//! lavapipe draws them again to the byte, whether Vulkan is called by uwui itself or by the engine's
//! drawing: there, a byte that differs is a change of what is drawn. Seen with lavapipe free to use all
//! of a Ryzen 7 7800X3D, and held to AVX; held to SSE 4.1, as on a processor without AVX, it comes to
//! 0.12 step in floats, and the tests fail there. Another driver rounds its own way, and is held within
//! [`FLOATS`] and [`BYTES`].
//!
//! This writes them again, on Linux, once a change alters on purpose what is drawn; it refuses any
//! other driver than lavapipe:
//!
//! ```sh
//! SLIME_UPDATE_REFERENCE_IMAGES=1 VK_DRIVER_FILES="$SLIME_LAVAPIPE_ICD" \
//!     cargo test -p uwui-render --features vulkan --test canvas_vulkan --test drawing_vulkan \
//!     as_in_the_references
//! ```

use png::{BitDepth, ColorType, Compression, Filter};

use crate::images::f16s;
use crate::interface::Bare;

/// An image kept in the repository, a file of the name that it has here.
pub struct Reference {
    pub name: &'static str,
    pub file: &'static [u8],
}

/// The [`Reference`] of this name, for a file of a folder of `tests/`. The tests hold it, for one that
/// runs in a browser reads no file.
macro_rules! reference {
    ($name:literal) => {
        Reference {
            name: $name,
            file: include_bytes!(concat!("../reference/", $name, ".png")),
        }
    };
}

/// The furthest that a channel is from its reference's on another driver than lavapipe, in steps of 8
/// bits, in floats, where no item laid over another rounds them: below 1 on AMD's cards under RADV,
/// and on the virtual Macs of GitHub's, those with Apple's processor and the one with Intel's; on
/// WARP, Windows' renderer on the processor, 0.87 for the canvas's scene and 1.37 for the texts. The
/// gap is the driver's, not the interface's: on WARP, `uwui_render::d3d12` and the engine's drawing
/// differ from lavapipe by the same bytes.
const FLOATS: f32 = 2.0;

/// The furthest in 8 bits. A driver rounds at each item laid over a pixel, in its own way, whatever
/// draws with it: 3 steps from lavapipe under RADV, on those Macs, on WARP and on SwiftShader.
const BYTES: f32 = 3.0;

impl Reference {
    /// Fails unless `drawn`, the bytes of an image of `width` pixels a row that `gpu` drew, in floats
    /// or in 8 bits a channel, is this one: to the byte on lavapipe, within [`FLOATS`] or [`BYTES`]
    /// steps a channel elsewhere. Says how many bytes differ. Writes the file again instead if
    /// `SLIME_UPDATE_REFERENCE_IMAGES` is set, on lavapipe alone.
    pub fn hold(&self, gpu: &Bare, floats: bool, width: u32, drawn: &[u8]) {
        let name = self.name;
        let depth = if floats {
            BitDepth::Sixteen
        } else {
            BitDepth::Eight
        };
        if std::env::var_os("SLIME_UPDATE_REFERENCE_IMAGES").is_some() {
            assert!(
                gpu.is_lavapipe(),
                "{name}: only lavapipe draws the references; VK_DRIVER_FILES names it"
            );
            write(name, depth, width, drawn);
            return;
        }
        let expected = read(self.file, depth, width);
        assert_eq!(expected.len(), drawn.len(), "{name}");
        let channels = |bytes: &[u8]| -> Vec<f32> {
            if floats {
                f16s(bytes)
            } else {
                bytes.iter().map(|&byte| f32::from(byte) / 255.0).collect()
            }
        };
        let differing = expected.iter().zip(drawn).filter(|(a, b)| a != b).count();
        let gap = channels(&expected)
            .iter()
            .zip(channels(drawn))
            .map(|(a, b)| (a - b).abs())
            .map(|gap| if gap.is_nan() { f32::INFINITY } else { gap })
            .fold(0.0, f32::max);
        println!(
            "{name}: {differing} bytes of {} differ, the largest gap {} steps of 8 bits",
            drawn.len(),
            gap * 255.0
        );
        if gpu.is_lavapipe() {
            assert_eq!(differing, 0, "{name}: lavapipe draws it to the byte");
            return;
        }
        let steps = if floats { FLOATS } else { BYTES };
        assert!(gap <= steps / 255.0 + 1e-6, "{name}: {gap}");
    }
}

/// The pixels of the PNG file `kept`, of samples of `depth`, as a target holds them.
fn read(kept: &[u8], depth: BitDepth, width: u32) -> Vec<u8> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(kept))
        .read_info()
        .expect("the reference is a PNG file");
    let mut pixels = vec![0; reader.output_buffer_size().expect("its size is known")];
    let info = reader
        .next_frame(&mut pixels)
        .expect("the reference decodes");
    assert_eq!(
        (info.color_type, info.bit_depth, info.width),
        (ColorType::Rgba, depth, width)
    );
    turned(pixels, depth)
}

/// Writes the reference of this name.
fn write(name: &str, depth: BitDepth, width: u32, drawn: &[u8]) {
    let pixel = match depth {
        BitDepth::Sixteen => 8,
        _ => 4,
    };
    let height = drawn.len() as u32 / (width * pixel);
    let pixels = turned(drawn.to_vec(), depth);
    let encoded = |filter| {
        let mut file = Vec::new();
        let mut encoder = png::Encoder::new(&mut file, width, height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(depth);
        encoder.set_compression(Compression::High);
        encoder.set_filter(filter);
        let mut writer = encoder.write_header().expect("the header is written");
        writer
            .write_image_data(&pixels)
            .expect("the pixels are written");
        writer.finish().expect("the file ends");
        file
    };
    // A text compresses better as it is, a gradient by the difference between its pixels.
    let (as_it_is, filtered) = (encoded(Filter::NoFilter), encoded(Filter::Adaptive));
    let file = if as_it_is.len() < filtered.len() {
        as_it_is
    } else {
        filtered
    };
    // From whichever crate holds these tests.
    let path = format!(
        "{}/../uwui-render/tests/reference/{name}.png",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::write(&path, file).expect("the reference is written");
}

/// The samples of `pixels` with their bytes in the other order: a target holds the least significant
/// first, a PNG file the most.
fn turned(mut pixels: Vec<u8>, depth: BitDepth) -> Vec<u8> {
    if depth == BitDepth::Sixteen {
        for sample in pixels.as_chunks_mut::<2>().0 {
            sample.reverse();
        }
    }
    pixels
}
