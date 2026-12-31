//! What uwui asks of its host (`uwui_render::vulkan`), point by point: the numbers of its frames, those told
//! finished, one that is never sent, what lives as long as the GPU uses it, the barriers, which the layers
//! check, and what follows a loss. `slime-app` compares what is drawn with what wgpu draws.

use std::collections::HashMap;
use std::sync::OnceLock;

use uwui::Rect;
use uwui::color::Color;
use uwui::display::{
    BoxPrimitive, DisplayList, ImageKey, ImageKind, ImagePrimitive, TextPrimitive,
};
use uwui::text::{Fonts, TextBounds, TextStyle};
use uwui_render::UiStats;
use uwui_render::canvas::{Canvas, ImageId, ImagePart, ImageQuad, PixelRect};
use uwui_render::vulkan::MAX_DRAWS_IN_FLIGHT;

use super::failures::{
    Fault, Long, calls, fail_waits, inject, lose_as_it_is_given_work, made, on_the_processor,
    tried_again,
};
use super::windows::{acquire, clear, refusal};
use super::*;
use crate::{InterfaceImage, InterfacePainter};

const FORMAT: TextureFormat = TextureFormat::Rgba8UnormSrgb;
const SIZE: (u32, u32) = (96, 32);

const BLUE: [u8; 4] = [0, 0, 255, 255];

/// An interface: a blue ground, a white text, whose glyphs its first draw copies into the atlas, and on the
/// right the images 1 then 2, of 16 pixels each.
pub(super) struct Ui {
    fonts: Fonts,
    list: DisplayList,
}

impl Ui {
    fn new(color: Color) -> Self {
        static FONT: &[u8] = include_bytes!("../../../../../../examples/fonts/NotoSans.ttf");
        let mut fonts = Fonts::new();
        fonts.register(FONT.to_vec()).expect("a font");
        let style = TextStyle {
            fonts: vec!["Noto Sans".to_owned()],
            size: 16.0,
            ..TextStyle::default()
        };
        let layout = fonts.lay_out("Glyphs", &style, 1.0, TextBounds::width(64.0));
        let mut list = DisplayList::new();
        let ground = BoxPrimitive {
            rect: Rect::new(0.0, 0.0, 96.0, 32.0),
            radii: [0.0; 4],
            fill: Color::linear(0.0, 0.0, 1.0),
            border_width: 0.0,
            border: Color::BLACK,
        };
        list.push(ground, None);
        let text = TextPrimitive {
            origin: [2.0, 4.0],
            layout: Arc::new(layout),
            color,
        };
        list.push(text, None);
        for (x, key) in [(64.0, 1), (80.0, 2)] {
            let image = ImagePrimitive {
                rect: Rect::new(x, 0.0, 16.0, 32.0),
                image: ImageKey(key),
                part: Rect::new(0.0, 0.0, 1.0, 1.0),
                kind: ImageKind::Color,
                color: Color::WHITE,
            };
            list.push(image, None);
        }
        Self { fonts, list }
    }

    /// Draws it without its images.
    pub(super) fn draw(
        &self,
        gpu: &Gpu,
        painter: &mut InterfacePainter,
        into: &RenderTarget,
    ) -> Result<UiStats, GfxError> {
        self.draw_with(gpu, painter, &[], into)
    }

    /// Draws it with `images`, numbered from 1.
    fn draw_with(
        &self,
        gpu: &Gpu,
        painter: &mut InterfacePainter,
        images: &[InterfaceImage<'_>],
        into: &RenderTarget,
    ) -> Result<UiStats, GfxError> {
        let keys = (1..).map(ImageKey);
        let images: HashMap<_, _> = keys.zip(images.iter().copied()).collect();
        painter.draw(gpu, &self.fonts, &self.list, &images, into)
    }

    /// What it is without its images, by a painter that draws nothing else.
    fn alone(&self, gpu: &Gpu) -> Vec<u8> {
        let into = target(gpu, "alone", SIZE, FORMAT);
        self.draw(gpu, &mut painter(gpu), &into).expect("drawn");
        texels(gpu, &into)
    }
}

fn painter(gpu: &Gpu) -> InterfacePainter {
    InterfacePainter::new(gpu, FORMAT).expect("the GPU has memory for it")
}

/// An interface and its painter, which drew it into a target of the format of `like`.
pub(super) fn drawn(gpu: &Gpu, like: &RenderTarget) -> (Ui, InterfacePainter) {
    let ui = Ui::new(Color::WHITE);
    let mut painter = InterfacePainter::new(gpu, like.format()).expect("the GPU has memory for it");
    ui.draw(gpu, &mut painter, like).expect("drawn");
    (ui, painter)
}

/// The texels of an interface whose text is white, drawn by a painter of its own. What the painter is asked
/// is asked again when memory lacks, after a first time that may have rasterized its glyphs.
pub(super) fn written(gpu: &Gpu) -> Result<Vec<u8>, GfxError> {
    let ui = Ui::new(Color::WHITE);
    let mut painter = tried_again(|| InterfacePainter::new(gpu, FORMAT))?;
    let into = gpu.create_render_target("interface", SIZE.0, SIZE.1, FORMAT)?;
    let stats = tried_again(|| ui.draw(gpu, &mut painter, &into))?;
    assert_eq!(stats.left_out_glyphs, 0, "{stats:?}");
    let reading = gpu.read_render_target_later(&into)?;
    gpu.wait_idle()?;
    reading.try_read(gpu).expect("the wait is over")
}

/// What [`written`] gives when nothing fails.
pub(super) fn as_written() -> &'static [u8] {
    static TEXELS: OnceLock<Vec<u8>> = OnceLock::new();
    TEXELS.get_or_init(|| {
        // On a thread of its own, whose calls none makes fail nor counts.
        let drawn = std::thread::spawn(|| written(&own()));
        let texels = drawn.join().expect("drawn").expect("nothing fails");
        let white = texels.chunks(4).filter(|texel| *texel == [255; 4]);
        assert!(white.count() > 10, "a text over the blue");
        texels
    })
}

/// A device whose driver's calls are counted, and fail as they are told to.
fn open() -> Gpu {
    inject(None);
    super::failures::open().expect("nothing fails")
}

/// The texel of `texels`, of an image of [`SIZE`], at `x` and `y`.
fn at(texels: &[u8], x: usize, y: usize) -> [u8; 4] {
    let start = (y * SIZE.0 as usize + x) * 4;
    texels[start..start + 4].try_into().expect("four")
}

/// Frame after frame: what a pass just drew is shown, with a texture, and what the interface drew is read by
/// the next. Once it has what it needs, a frame asks for no memory: the renderer hears of those that ended.
#[test]
fn an_interface_is_drawn_frame_after_frame() {
    let gpu = open();
    let ui = Ui::new(Color::WHITE);
    let alone = ui.alone(&gpu);
    assert_eq!(at(&alone, 0, 0), BLUE);
    let is_white = |texel: &[u8]| texel == [255; 4];
    assert!(alone.chunks(4).any(is_white), "the text is there");
    let mut painter = painter(&gpu);
    let (view, into) = (
        target(&gpu, "view", (8, 8), TextureFormat::Rgba16Float),
        target(&gpu, "into", SIZE, FORMAT),
    );
    let again = target(&gpu, "again", SIZE, FORMAT);
    let green = [0, 255, 0, 255];
    let texture = gpu.create_texture("green", 1, 1, FORMAT, &green);
    let texture = texture.expect("the GPU has memory for it");
    for frame in 0..6 {
        let red = (frame % 2) as f32;
        clear(&gpu, &view, LinearColor::rgb(red, 1.0, 0.0));
        let images = [
            InterfaceImage::Target(&view),
            InterfaceImage::Texture(&texture),
        ];
        let stats = ui.draw_with(&gpu, &mut painter, &images, &into);
        assert_eq!(stats.expect("drawn").rasterized > 0, frame == 0);
        let images = [InterfaceImage::Target(&into)];
        let stats = ui.draw_with(&gpu, &mut painter, &images, &again);
        stats.expect("drawn");
        let drawn = texels(&gpu, &into);
        let left = |texels: &[u8]| -> Vec<u8> {
            let rows = texels.chunks(SIZE.0 as usize * 4);
            rows.flat_map(|row| row[..64 * 4].to_vec()).collect()
        };
        assert!(left(&drawn) == left(&alone), "the frame {frame} differs");
        assert_eq!(at(&drawn, 70, 9), [255 * (frame % 2), 255, 0, 255]);
        assert_eq!(at(&drawn, 90, 9), green);
        // Its left, squeezed: the ground.
        assert_eq!(at(&texels(&gpu, &again), 64, 0), BLUE);
    }
    inject(None);
    for _ in 0..20 {
        clear(&gpu, &view, LinearColor::WHITE);
        let images = [InterfaceImage::Target(&view)];
        let stats = ui.draw_with(&gpu, &mut painter, &images, &into);
        let time = stats.expect("drawn").canvas.gpu_time;
        assert!(
            time.is_some(),
            "a frame before has ended, and lavapipe times"
        );
        gpu.wait_idle().expect("the GPU finishes");
    }
    for asked in [
        "vkAllocateMemory",
        "vkCreateBuffer",
        "vkCreateDescriptorPool",
    ] {
        assert_eq!(calls(asked), 0, "a frame at rest asks {asked}");
    }
    assert!(calls("vkCreateFramebuffer") > 0, "{:?}", made());
}

/// The layouts by the names that uwui asks for, which the layers take for others, and what a barrier throws
/// away, which lavapipe keeps: seen in what the driver is asked.
#[test]
fn the_barriers_name_the_layouts_that_uwui_asks_for() {
    use crate::native::states::{Access, Barrier};
    let gpu = own();
    let into = target(&gpu, "into", SIZE, FORMAT);
    let layouts = |before, after, keeps| {
        let barrier = Barrier {
            image: into.image.own().image,
            before,
            after,
            keeps,
        };
        let asked = super::super::barriers::of_image(&barrier);
        (asked.old_layout, asked.new_layout)
    };
    let (drawn, read) = (
        vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
    );
    let nothing = vk::ImageLayout::UNDEFINED;
    let (a_draw, a_reading) = (Access::Drawn, Access::Read);
    assert_eq!(layouts(None, a_draw, false), (nothing, drawn));
    assert_eq!(layouts(Some(a_draw), a_reading, true), (drawn, read));
    assert_eq!(layouts(Some(a_reading), a_draw, true), (read, drawn));
    assert_eq!(layouts(Some(a_reading), a_draw, false), (nothing, drawn));
}

/// An interface keeps what its target held where it draws nothing.
#[test]
fn an_interface_lies_over_what_its_target_holds() {
    let gpu = open();
    let ui = Ui::new(Color::WHITE);
    let mut small = DisplayList::new();
    let ground = BoxPrimitive {
        rect: Rect::new(0.0, 0.0, 48.0, 32.0),
        radii: [0.0; 4],
        fill: Color::linear(0.0, 0.0, 1.0),
        border_width: 0.0,
        border: Color::BLACK,
    };
    small.push(ground, None);
    let into = target(&gpu, "into", SIZE, FORMAT);
    clear(&gpu, &into, LinearColor::rgb(1.0, 0.0, 0.0));
    let drawn = painter(&gpu).draw(&gpu, &ui.fonts, &small, &HashMap::new(), &into);
    drawn.expect("drawn");
    let texels = texels(&gpu, &into);
    assert_eq!(at(&texels, 0, 0), BLUE);
    assert_eq!(at(&texels, 90, 9), [255, 0, 0, 255]);
}

/// Every format of target that uwui draws into, through its own view: without the encoding of an sRGB one,
/// whose texels are then the same.
#[test]
fn an_interface_is_drawn_into_each_format() {
    let gpu = open();
    let ui = Ui::new(Color::WHITE);
    let mut drawn = Vec::new();
    for format in [
        TextureFormat::Rgba8UnormSrgb,
        TextureFormat::Rgba8Unorm,
        TextureFormat::Bgra8UnormSrgb,
        TextureFormat::Bgra8Unorm,
        TextureFormat::Rgba16Float,
    ] {
        let into = target(&gpu, "into", SIZE, format);
        let made = InterfacePainter::new(&gpu, format);
        let mut painter = made.expect("the GPU has memory for it");
        ui.draw(&gpu, &mut painter, &into).expect("drawn");
        drawn.push(texels(&gpu, &into));
    }
    let [encoded, plain, turned, turned_plain, floats] = &drawn[..] else {
        unreachable!("one for each format")
    };
    assert_eq!(at(encoded, 0, 0), BLUE);
    assert_eq!(at(plain, 0, 0), BLUE);
    assert_eq!(at(turned, 0, 0), [255, 0, 0, 255]);
    assert!(
        turned == turned_plain,
        "the encoding changed what is stored"
    );
    let one = 0x3c00_u16.to_le_bytes();
    assert_eq!(floats[..8], [[0; 2], [0; 2], one, one].concat());
}

/// The images of a window: several interfaces over one, each a submission of its own, then the window shows
/// it, frame after frame.
#[test]
fn an_interface_is_drawn_into_a_window() {
    inject(None);
    let (gpu, mut surface) = super::windows::open();
    let ui = Ui::new(Color::WHITE);
    let made = InterfacePainter::new(&gpu, surface.format());
    let mut painter = made.expect("the GPU has memory for it");
    let mut first = None;
    for frame in 0..8 {
        let shown = acquire(&mut surface);
        for _ in 0..=frame % 3 {
            let drawn = ui.draw(&gpu, &mut painter, shown.target());
            assert!(drawn.expect("drawn").canvas.items > 0);
        }
        let read = texels(&gpu, shown.target());
        shown.present();
        let first = first.get_or_insert_with(|| read.clone());
        assert!(read == *first, "the frame {frame} differs");
    }
    let first = first.expect("eight frames");
    assert!(
        first.as_chunks::<4>().0.contains(&[255; 4]),
        "the text is there"
    );
    assert_eq!(calls("vkQueuePresentKHR"), 8, "each is shown");
}

/// Memory that lacks once is asked for again, once the engine gave back what it kept. If it still lacks, the
/// draw says so and leaves nothing: the next, whole, copies the glyphs that this one was to copy.
#[test]
fn a_draw_that_lacks_memory_is_no_loss() {
    if !on_the_processor() {
        return;
    }
    let gpu = open();
    let ui = Ui::new(Color::WHITE);
    let alone = ui.alone(&gpu);
    let into = target(&gpu, "into", SIZE, FORMAT);
    let lacks = vk::Result::ERROR_OUT_OF_DEVICE_MEMORY;
    // The atlas's page, the glyphs on their way there, then what is made last, all being ready.
    for call in ["vkCreateImage", "vkCreateBuffer", "vkCreateFramebuffer"] {
        let mut painter = painter(&gpu);
        clear(&gpu, &into, LinearColor::BLACK);
        inject(Some(Fault::Each(call, lacks)));
        let drawn = ui.draw(&gpu, &mut painter, &into);
        inject(None);
        assert!(
            matches!(&drawn, Err(GfxError::OutOfMemory { .. })),
            "{call}: {drawn:?}"
        );
        let black = |texels: Vec<u8>| {
            texels
                .as_chunks()
                .0
                .iter()
                .all(|&texel| texel == [0, 0, 0, 255])
        };
        assert!(black(texels(&gpu, &into)), "{call}: something was drawn");
        ui.draw(&gpu, &mut painter, &into).expect("drawn");
        assert!(texels(&gpu, &into) == alone, "{call}: the next one differs");

        let mut painter = self::painter(&gpu);
        clear(&gpu, &into, LinearColor::BLACK);
        inject(Some(Fault::Next(call, lacks)));
        ui.draw(&gpu, &mut painter, &into).expect("asked again");
        inject(None);
        assert!(
            texels(&gpu, &into) == alone,
            "{call}: asked again, it differs"
        );
    }
    inject(Some(Fault::Next("vkCreateGraphicsPipelines", lacks)));
    painter(&gpu);
    inject(Some(Fault::Each("vkCreateGraphicsPipelines", lacks)));
    let made = InterfacePainter::new(&gpu, FORMAT);
    inject(None);
    assert!(
        matches!(
            &made,
            Err(GfxError::OutOfMemory { .. } | GfxError::Pipeline { .. })
        ),
        "{made:?}"
    );
    gpu.check().expect("nothing is lost");
}

/// A frame that uwui recorded whole, its glyphs' copies too, and that is never sent: a panic ends it, or its
/// window took the image back meanwhile. The next draws, whole, copy the glyphs themselves.
#[test]
#[expect(
    unsafe_code,
    reason = "a call of uwui's, which cannot check what it asks"
)]
fn a_frame_that_is_never_sent_is_abandoned() {
    inject(None);
    let (gpu, mut surface) = super::windows::open();
    let format = surface.format();
    let ui = Ui::new(Color::WHITE);
    let whole = |painter: &mut Painter| {
        let into = target(&gpu, "into", SIZE, format);
        let mut again = || {
            let drawn = painter.draw(&ui.fonts, &ui.list, &HashMap::new(), into.image.own());
            assert_eq!(drawn.expect("drawn").rasterized, 0, "they are in the atlas");
            texels(&gpu, &into)
        };
        let drawn = again();
        // Told now that the first of these has ended, thus every frame before it: uwui would read what the
        // one never sent measured, had it not been abandoned.
        assert!(again() == drawn, "the second differs");
        drawn
    };
    let drawn = target_format(format).expect("a window's");
    let new = || Painter::new(device(&gpu), drawn).expect("the GPU has memory for it");
    let alone = {
        let mut painter = new();
        let into = target(&gpu, "into", SIZE, format);
        let drawn = painter.draw(&ui.fonts, &ui.list, &HashMap::new(), into.image.own());
        assert!(drawn.expect("drawn").rasterized > 0);
        texels(&gpu, &into)
    };
    // Whatever ends it, once uwui has recorded into the image of a window.
    let mut end = |painter: &mut Painter, ending: &dyn Fn(crate::SurfaceFrame)| {
        let frame = acquire(&mut surface);
        let into = Arc::clone(frame.target().image.own());
        let mut frame = Some(frame);
        refusal(|| {
            let _ = painter.paint(&into, [].iter(), |renderer, context, into| {
                // SAFETY: the test keeps the contract as `Painter::draw` does.
                let drawn = unsafe { renderer.draw(context, &ui.fonts, &ui.list, |_| None, into) };
                assert!(drawn.as_ref().expect("recorded").rasterized > 0);
                ending(frame.take().expect("called once"));
                drawn
            });
        })
    };
    let mut painter = new();
    let message = end(&mut painter, &|_| panic!("in the middle"));
    assert_eq!(message, "in the middle");
    assert!(
        whole(&mut painter) == alone,
        "the one after a panic differs"
    );
    let mut painter = new();
    let message = end(&mut painter, &crate::SurfaceFrame::present);
    assert!(
        message.contains("after the window took it back"),
        "{message}"
    );
    assert!(
        whole(&mut painter) == alone,
        "the one after a frame refused differs"
    );
    gpu.check().expect("nothing is lost");
}

/// uwui's own panic: an image that the canvas names and that is not given.
#[test]
fn a_canvas_that_names_an_image_not_given_is_refused_and_the_next_is_drawn() {
    let gpu = open();
    let into = target(&gpu, "into", SIZE, FORMAT);
    let view = target(&gpu, "view", (4, 4), FORMAT);
    clear(&gpu, &view, LinearColor::WHITE);
    let mut canvas = Canvas::new();
    canvas.draw_image(&ImageQuad {
        rect: PixelRect::new(0.0, 0.0, 96.0, 32.0),
        image: ImageId(0),
        part: ImagePart::WHOLE,
        kind: uwui_render::canvas::ImageKind::Color,
        color: Color::WHITE,
        clip: None,
    });
    let mut painter = painter(&gpu);
    refusal(|| {
        let _ = painter.draw_canvas(&gpu, &canvas, &[], &into);
    });
    let images = [InterfaceImage::Target(&view)];
    let stats = painter.draw_canvas(&gpu, &canvas, &images, &into);
    assert_eq!(stats.expect("drawn").items, 1);
    assert!(texels(&gpu, &into).iter().all(|&byte| byte == 255));
}

/// The images, the target and the renderer itself are dropped as soon as they are drawn, while the GPU is
/// still at work on what came before: the layers would tell what is destroyed too soon, or never.
#[test]
fn what_a_draw_uses_outlives_it() {
    let gpu = open();
    let long = Long::new(&gpu);
    let ui = Ui::new(Color::WHITE);
    let into = target(&gpu, "into", SIZE, FORMAT);
    for _ in 0..3 {
        long.draw(&gpu);
        let view = target(&gpu, "view", (8, 8), FORMAT);
        let mut painter = painter(&gpu);
        for _ in 0..3 {
            let images = [InterfaceImage::Target(&view)];
            let drawn = ui.draw_with(&gpu, &mut painter, &images, &into);
            drawn.expect("drawn");
            let gone = target(&gpu, "gone", SIZE, FORMAT);
            ui.draw(&gpu, &mut painter, &gone).expect("drawn");
        }
    }
    assert_eq!(at(&texels(&gpu, &into), 0, 0), BLUE);
}

/// A GPU that is far behind: more draws are waiting than uwui keeps in flight. The draw waits for them.
#[test]
fn more_draws_than_uwui_keeps_in_flight_wait_for_the_gpu() {
    let gpu = open();
    let long = Long::new(&gpu);
    let ui = Ui::new(Color::WHITE);
    let into = target(&gpu, "into", SIZE, FORMAT);
    let mut painter = painter(&gpu);
    inject(None);
    for draw in 0..MAX_DRAWS_IN_FLIGHT + 40 {
        if draw % 32 == 0 {
            long.draw(&gpu);
        }
        ui.draw(&gpu, &mut painter, &into).expect("drawn");
    }
    assert!(calls("vkWaitSemaphores") > 0, "the GPU was never behind");
    assert_eq!(at(&texels(&gpu, &into), 0, 0), BLUE);
}

/// Each thread its renderer, on one device.
#[test]
fn threads_draw_interfaces_beside_one_another() {
    let gpu = own();
    let alone = Ui::new(Color::WHITE).alone(&gpu);
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                let ui = Ui::new(Color::WHITE);
                let into = target(&gpu, "into", SIZE, FORMAT);
                for _ in 0..4 {
                    let mut painter = painter(&gpu);
                    for _ in 0..4 {
                        clear(&gpu, &into, LinearColor::BLACK);
                        ui.draw(&gpu, &mut painter, &into).expect("drawn");
                        assert!(texels(&gpu, &into) == alone, "it differs");
                    }
                }
            });
        }
    });
}

#[test]
fn an_interface_on_a_lost_device_says_so() {
    let gpu = own();
    let into = target(&gpu, "into", SIZE, FORMAT);
    let (ui, mut painter) = drawn(&gpu, &into);
    gpu.lose();
    let drawn = ui.draw(&gpu, &mut painter, &into);
    assert!(
        matches!(drawn, Err(GfxError::DeviceLost { .. })),
        "{drawn:?}"
    );
    let made = InterfacePainter::new(&gpu, FORMAT);
    assert!(matches!(made, Err(GfxError::DeviceLost { .. })), "{made:?}");
}

/// An error that a call which is right never gives: the device is given up, as by the engine's own calls.
#[test]
fn a_refusal_of_the_driver_loses_the_device() {
    let gpu = open();
    let into = target(&gpu, "into", SIZE, FORMAT);
    let ui = Ui::new(Color::WHITE);
    let mut painter = painter(&gpu);
    inject(Some(Fault::Each(
        "vkCreateBuffer",
        vk::Result::ERROR_UNKNOWN,
    )));
    let drawn = ui.draw(&gpu, &mut painter, &into);
    inject(None);
    let Err(GfxError::DeviceLost { message, .. }) = &drawn else {
        panic!("{drawn:?}");
    };
    assert!(message.contains("drawing an interface failed"), "{message}");
}

/// Lost at work, with a renderer whose draws the GPU has not finished: this is destroyed once the work is
/// over, or stays with the device if nothing says when that is.
#[test]
fn a_renderer_goes_with_the_work_of_a_lost_device() {
    if !on_the_processor() {
        return;
    }
    for waits in [5, usize::MAX] {
        let gpu = open();
        let instance = Arc::clone(&device(&gpu).instance);
        let long = Long::new(&gpu);
        long.draw(&gpu);
        let into = target(&gpu, "into", SIZE, FORMAT);
        let (_, painter) = drawn(&gpu, &into);
        lose_as_it_is_given_work(&gpu, &long, waits);
        drop((painter, into, long));
        drop(gpu);
        fail_waits(0);
        instance.expect_no_fault();
        if waits == usize::MAX {
            // The device is left open, and what it was made from with it.
            std::mem::forget(instance);
        }
    }
}

/// What the painter refuses in the engine's words, before anything reaches uwui or the driver.
#[test]
fn misuses_of_a_painter_are_refused() {
    let (gpu, other) = (own(), own());
    let ui = Ui::new(Color::WHITE);
    let into = target(&gpu, "into", SIZE, FORMAT);
    let mut painter = painter(&gpu);
    let mut refuses =
        |words: &str, gpu: &Gpu, image: Option<InterfaceImage<'_>>, into: &RenderTarget| {
            let images: Vec<_> = image.into_iter().collect();
            let message = refusal(|| {
                let _ = ui.draw_with(gpu, &mut painter, &images, into);
            });
            assert!(message.contains(words), "{message}");
            let message = refusal(|| {
                let _ = painter.draw_canvas(gpu, &Canvas::new(), &images, into);
            });
            assert!(message.contains(words), "{message}");
        };
    let theirs = target(&other, "theirs", SIZE, FORMAT);
    refuses(
        "an interface renderer of another GPU device",
        &other,
        None,
        &theirs,
    );
    refuses("a render target of another GPU device", &gpu, None, &theirs);
    let shown = InterfaceImage::Target(&theirs);
    refuses(
        "a render target of another GPU device",
        &gpu,
        Some(shown),
        &into,
    );
    let texture = other.create_texture("theirs", 1, 1, FORMAT, &[0; 4]);
    let texture = texture.expect("the GPU has memory for it");
    let shown = InterfaceImage::Texture(&texture);
    refuses("a texture of another GPU device", &gpu, Some(shown), &into);
    let plain = target(&gpu, "plain", SIZE, TextureFormat::Rgba8Unorm);
    refuses("is drawn into `plain`, of Rgba8Unorm", &gpu, None, &plain);
    let samples = gpu.create_multisampled_render_target("samples", 8, 8, FORMAT);
    let samples = samples.expect("the GPU has memory for it");
    refuses(
        "is drawn into `samples`, multisampled",
        &gpu,
        None,
        &samples,
    );
    let shown = InterfaceImage::Target(&samples);
    refuses("colors of one sample per pixel", &gpu, Some(shown), &into);
    let numbers = target(&gpu, "numbers", SIZE, TextureFormat::Rg32Uint);
    let shown = InterfaceImage::Target(&numbers);
    refuses("colors of one sample per pixel", &gpu, Some(shown), &into);
    let shown = InterfaceImage::Target(&into);
    refuses(
        "`into` is shown by the interface that is drawn into it",
        &gpu,
        Some(shown),
        &into,
    );
    let cube = gpu.create_cube_texture("cube", 1, FORMAT, &[&[0; 24]]);
    let cube = cube.expect("the GPU has memory for it");
    refuses(
        "shows a cube",
        &gpu,
        Some(InterfaceImage::Texture(&cube)),
        &into,
    );
    let message = refusal(|| {
        let _ = InterfacePainter::new(&gpu, TextureFormat::Rg32Uint);
    });
    assert!(
        message.contains("no interface is drawn into Rg32Uint targets"),
        "{message}"
    );

    // The calls of what is opened from here on are counted.
    inject(None);
    let (gpu, mut surface) = super::windows::open();
    let painter = InterfacePainter::new(&gpu, surface.format());
    let mut painter = painter.expect("the GPU has memory for it");
    let frame = acquire(&mut surface);
    let window = frame.target().clone();
    let into = target(&gpu, "into", SIZE, surface.format());
    let message = refusal(|| {
        let images = [InterfaceImage::Target(&window)];
        let _ = ui.draw_with(&gpu, &mut painter, &images, &into);
    });
    assert!(
        message.contains("is declared as sampled, but no shader reads it"),
        "{message}"
    );
    frame.present();
    inject(None);
    let message = refusal(|| {
        let _ = ui.draw(&gpu, &mut painter, &window);
    });
    assert!(made().is_empty(), "the driver was asked {:?}", made());
    assert!(
        message.contains("was used after the window took it back"),
        "{message}"
    );
    ui.draw(&gpu, &mut painter, &into).expect("drawn");
    assert!(!made().is_empty(), "a draw asks the driver");
}
