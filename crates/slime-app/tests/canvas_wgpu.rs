//! uwui's canvas drawn by the engine's bridge with wgpu (`src/drawing/canvas.rs`): the tests that
//! `uwui-render` runs on every graphics interface (its `tests/canvas/mod.rs`), and what wgpu alone
//! has: a broken shader is refused, since the program holds wgpu's compiler of WGSL; on a device lost
//! without a word it draws nothing without a panic, and a new renderer draws it again; its items are
//! read from a texture where the device gives no storage buffer, which Vulkan always does; and it
//! draws on wgpu's GL backend.
//! Runs on a bare wgpu device of whatever adapter the machine offers (`common/bare_wgpu.rs`).

#[path = "common/bare_wgpu.rs"]
mod bare;
#[path = "../../uwui-render/tests/canvas/mod.rs"]
mod canvas;
#[path = "../../uwui-render/tests/common/images.rs"]
mod images;
#[path = "../../uwui-render/tests/common/scene.rs"]
mod scene;

/// The bridge's drawing, which `slime-app` keeps to itself.
#[path = "../src/drawing"]
mod half {
    pub mod canvas;
    pub mod gpu;
}

/// What `canvas/mod.rs` asks of the host of an interface.
mod interface {
    pub use slime_gfx::GfxError as Error;
    pub use slime_gfx::wgpu::{Texture, TextureFormat, TextureView};

    pub use crate::bare::{Bare, view};
    pub use crate::half::canvas::CanvasRenderer as Renderer;
}

use bare::{Bare, Limits, platform, view};
use canvas::{FORMAT, Setup, pixel, shape};
use half::canvas::{CanvasRenderer, ItemStore};
use images::now;
use slime_color::LinearColor;
use slime_gfx::{GfxError, wgpu};
use uwui_render::canvas::{
    Canvas, ImageId, ImageKind, ImagePart, ImageQuad, MAX_CANVAS_ITEMS, PixelRect,
};
use uwui_render::parts::SHADER;

#[test]
fn the_canvas_s_shader_is_replaced_and_a_broken_one_refused() {
    let mut setup = Setup::new();
    let mut canvas = Canvas::new();
    canvas.draw_box(&shape(PixelRect::new(0.0, 0.0, 64.0, 64.0)));
    let output = "return color * clipped;";
    assert!(SHADER.contains(output));
    let swapped = SHADER.replace(output, "return color.bgra * clipped;");
    setup
        .renderer
        .set_shader(&setup.gpu.device, &swapped)
        .expect("compiled");
    assert_eq!(
        pixel(&now(setup.draw(&canvas, &[])), (32, 32))[..3],
        [1.0, 0.0, 0.0]
    );
    let broken = format!("fn broken() {{ let x = ; }}\n{SHADER}");
    let error = setup
        .renderer
        .set_shader(&setup.gpu.device, &broken)
        .expect_err("refused");
    let GfxError::Shader { label, .. } = &error else {
        panic!("{error:?}");
    };
    assert_eq!(label, "canvas.wgsl");
    // The shader before, kept.
    assert_eq!(
        pixel(&now(setup.draw(&canvas, &[])), (32, 32))[..3],
        [1.0, 0.0, 0.0]
    );
}

/// A bare device gives no word of its loss. A canvas's renderer that drew before it records on,
/// its buffers written, its image bound, its pass timed and its shader replaced, with an encoder
/// made after the loss; one made after it, whose buffers are invalid, draws nothing. Neither panics,
/// nor raises an error of wgpu: the GPU draws nothing.
#[test]
fn on_a_lost_device_the_canvas_draws_nothing_without_a_panic_and_a_new_renderer_draws_again() {
    let mut setup = Setup::new();
    let mut canvas = Canvas::new();
    canvas.draw_box(&shape(PixelRect::new(0.0, 0.0, 64.0, 64.0)));
    let texture = setup
        .gpu
        .texture("lost", 1, 1, wgpu::TextureFormat::R8Unorm, &[255]);
    canvas.draw_image(&ImageQuad {
        rect: PixelRect::new(0.0, 0.0, 8.0, 8.0),
        image: ImageId(0),
        part: ImagePart::WHOLE,
        kind: ImageKind::Coverage,
        color: LinearColor::WHITE,
        clip: None,
    });
    let images = [&view(&texture)];
    let target = setup.target("lost");
    setup
        .draw_into(&canvas, &images, &target)
        .expect("drawn before the loss");
    setup.gpu.lose();
    let stats = setup
        .draw_into(&canvas, &images, &target)
        .expect("nothing is known of the loss");
    assert_eq!((stats.items, stats.draws), (2, 1), "recorded as before");
    setup
        .renderer
        .set_shader(&setup.gpu.device, SHADER)
        .expect("nothing is known of the loss");
    let mut made_after =
        CanvasRenderer::new(&setup.gpu.device, &setup.gpu.queue, FORMAT).expect("made");
    let stats = setup
        .gpu
        .record(|context| made_after.draw(context, &canvas, &images, &target))
        .expect("nothing is known of the loss");
    assert_eq!(
        (stats.items, stats.passes),
        (0, 0),
        "its store refused, nothing drawn"
    );
    assert_eq!(setup.gpu.errors_after_loss(), 0);
    let mut again = Setup::new();
    let texture = again
        .gpu
        .texture("again", 1, 1, wgpu::TextureFormat::R8Unorm, &[255]);
    assert_eq!(
        pixel(&now(again.draw(&canvas, &[&view(&texture)])), (32, 32))[..3],
        [0.0, 0.0, 1.0]
    );
}

/// [`canvas::drawn_bytes`], and where the renderer keeps its items.
fn drawn_bytes(
    gpu: &Bare,
    format: wgpu::TextureFormat,
    counts: &[usize],
) -> (ItemStore, Vec<u8>, Vec<usize>) {
    let (renderer, bytes, items) = now(canvas::drawn_bytes(gpu, format, counts));
    (renderer.item_store(), bytes, items)
}

/// The boxes of each draw of [`drawn_bytes`], some left out by their clip.
const COUNTS: [usize; 6] = [200, 300, 600, 600, 1060, 5000];

/// The items that [`COUNTS`] draw, in the store's texture of rows of 2048 words, 9 an item, 2 of
/// transforms after them: 179 within a row's start; 261 over a row and the next's start, growing;
/// 516 over three rows, growing; the same written again; 910 filling four rows whole, written
/// again; 4259 over nineteen rows, growing.
const ITEMS: [usize; 6] = [179, 261, 516, 516, 910, 4259];

/// A store of items in a texture, which a device without storage buffers takes, draws the same
/// bytes as a storage buffer: every kind of item, clips, and items over the texture's rows as
/// [`ITEMS`] says, the store growing between draws and written again into the texture it had. On
/// the engine's graphics API, whatever `WGPU_BACKEND` asks.
#[test]
fn items_read_from_a_texture_draw_the_same_bytes_as_from_a_buffer() {
    let buffer = Bare::on(platform(), Limits::Adapter);
    let texture = Bare::on(platform(), Limits::WebGl2);
    for format in [
        wgpu::TextureFormat::Rgba16Float,
        wgpu::TextureFormat::Rgba8Unorm,
    ] {
        let (store, from_buffer, items) = drawn_bytes(&buffer, format, &COUNTS);
        assert_eq!(store, ItemStore::Buffer, "the adapter's limits");
        assert_eq!(items, ITEMS);
        let (store, from_texture, items) = drawn_bytes(&texture, format, &COUNTS);
        assert_eq!(store, ItemStore::Texture, "WebGL2's limits");
        assert_eq!(items, ITEMS);
        assert!(from_buffer == from_texture, "{format:?}: the images differ");
    }
}

/// On wgpu's GL backend, Mesa's OpenGL ES 3.0 on the CPU at WebGL2's limits, which reads the items
/// from a texture through shaders of GLSL ES, the canvas draws what Vulkan or Direct3D 12 draw
/// from a storage buffer, within 1/255 a channel: 106 channels of 65,536 differ so on llvmpipe,
/// where ADR-0243's prototype allowed 2/255
/// (`docs/adr/0243-the-canvas-reads-its-items-by-index-from-a-buffer-or-a-texture.md`).
#[cfg(feature = "gles")]
#[test]
fn on_opengl_es_the_canvas_draws_what_a_storage_buffer_draws() {
    let reference = Bare::on(platform(), Limits::Adapter);
    let gl = Bare::on(wgpu::Backends::GL, Limits::WebGl2);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (store, expected, _) = drawn_bytes(&reference, format, &COUNTS);
    assert_eq!(store, ItemStore::Buffer);
    let (store, drawn, _) = drawn_bytes(&gl, format, &COUNTS);
    assert_eq!(store, ItemStore::Texture, "OpenGL ES has no storage buffer");
    let differences: Vec<u8> = expected
        .iter()
        .zip(&drawn)
        .map(|(a, b)| a.abs_diff(*b))
        .collect();
    let largest = differences.iter().copied().max().unwrap_or(0);
    let off = differences
        .iter()
        .filter(|&&difference| difference > 0)
        .count();
    assert!(largest <= 1, "{off} channels differ, by up to {largest}");
}

/// A storage buffer holds `MAX_CANVAS_ITEMS` items; a texture as many as its rows of 2048 words
/// hold, 9 an item after the 2 of the transforms, at most as many: 466,033 in WebGL2's 2048 rows.
#[test]
fn a_store_holds_as_many_items_as_its_device_allows() {
    let buffer = Bare::on(platform(), Limits::Adapter);
    let made = CanvasRenderer::new(&buffer.device, &buffer.queue, FORMAT).expect("made");
    assert_eq!(made.max_items(), MAX_CANVAS_ITEMS);
    let texture = Bare::on(platform(), Limits::WebGl2);
    let made = CanvasRenderer::new(&texture.device, &texture.queue, FORMAT).expect("made");
    assert_eq!(made.max_items(), 466_033);
}

#[test]
fn every_kind_of_item_shows_as_in_the_references() {
    now(canvas::every_kind_of_item_shows_as_in_its_references(
        Bare::new(),
    ));
}
