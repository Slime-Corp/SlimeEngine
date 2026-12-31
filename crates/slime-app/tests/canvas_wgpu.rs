//! uwui's canvas drawn by the engine's bridge with wgpu (`src/drawing/canvas.rs`): the tests that
//! `uwui-render` runs on every graphics interface (a copy of its `tests/canvas/mod.rs`), and what wgpu alone
//! has: a broken shader is refused, since the program holds wgpu's compiler of WGSL; on a device lost
//! without a word it draws nothing without a panic, and a new renderer draws it again.
//! Runs on a bare wgpu device of whatever adapter the machine offers (`common/bare_wgpu.rs`).

#[path = "common/bare_wgpu.rs"]
mod bare;
#[path = "uwui-fb76b552/canvas/mod.rs"]
mod canvas;
#[path = "uwui-fb76b552/common/images.rs"]
mod images;
#[path = "uwui-fb76b552/common/scene.rs"]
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

use bare::{Bare, view};
use canvas::{FORMAT, Setup, pixel, shape};
use half::canvas::CanvasRenderer;
use images::now;
use slime_gfx::{GfxError, wgpu};
use uwui::color::Color;
use uwui_render::canvas::{Canvas, ImageId, ImageKind, ImagePart, ImageQuad, PixelRect};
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
        color: Color::WHITE,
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

#[test]
fn every_kind_of_item_shows_as_in_the_references() {
    now(canvas::every_kind_of_item_shows_as_in_its_references(
        Bare::new(),
    ));
}
