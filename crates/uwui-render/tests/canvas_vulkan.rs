//! The canvas drawn with Vulkan itself: the tests of `canvas/mod.rs`, which run on every graphics
//! interface, and what the contract of `uwui_render::vulkan` says beside them: frames recorded
//! before the GPU has read the one before each keep their own content; a steady frame makes nothing
//! but the names of its target; the draws in flight are bounded; a frame never submitted gives back
//! what it held; each call that Vulkan can refuse, refused in turn, comes out as an error, leaks
//! nothing, and leaves a renderer that draws. What depends on where a draw's items lie runs twice, on
//! the GPU as it is, then told for a card, whose memory is its own (`common/card.rs`).
//! Runs on a bare Vulkan device of whatever GPU the machine offers (`common/on_vulkan.rs`), under
//! the validation layer where it is installed.

mod canvas;
#[path = "common/card.rs"]
mod card;
#[path = "common/images.rs"]
mod images;
#[path = "common/on_vulkan.rs"]
mod interface;
#[path = "common/refusals.rs"]
mod refusals;
#[path = "common/scene.rs"]
mod scene;

use ash::vk;
use canvas::{FORMAT, Setup, drawn_bytes, pixel, shape};
use card::{Memory, Through};
use images::now;
use interface::{Bare, Renderer, TextureFormat, TextureView, view};
use scene::{BLUE, GREY, RED, SIZE, every_kind};
use slime_color::LinearColor;
use uwui_render::Error;
use uwui_render::canvas::{
    Canvas, CanvasBox, CanvasWindow, ImageId, ImageKind, ImagePart, ImageQuad, PixelRect,
};
use uwui_render::vulkan::MAX_DRAWS_IN_FLIGHT;

const WHOLE: PixelRect = PixelRect::new(0.0, 0.0, SIZE as f32, SIZE as f32);

/// The machine's GPU as it is, then told for a card.
const EITHER: [Through; 2] = [|own| own, card::stand_in];
/// As [`EITHER`], its calls [counted and refused](refusals).
const EITHER_REFUSED: [Through; 2] = [refusals::stand_in, |own| {
    refusals::stand_in(card::stand_in(own))
}];

/// How many times the call `name` is among `calls`.
fn count(calls: &[&str], name: &str) -> usize {
    calls.iter().filter(|call| **call == name).count()
}

/// A canvas that fills the targets with `color`.
fn filled(color: LinearColor) -> Canvas {
    let mut canvas = Canvas::new();
    canvas.draw_box(&CanvasBox {
        fill: color,
        ..shape(WHOLE)
    });
    canvas
}

/// The validation layer hears what these tests must not do: without this, a layer that is not heard
/// would pass for one that has nothing to say.
#[test]
fn the_validation_layer_hears_two_writes_that_nothing_orders() {
    let gpu = Bare::new();
    let target = gpu.target("raced", SIZE, SIZE, FORMAT);
    gpu.race(&target);
    gpu.wait_idle();
    let Some(messages) = gpu.heard() else {
        assert!(
            std::env::var_os("VK_ADD_LAYER_PATH").is_none(),
            "VK_ADD_LAYER_PATH names a folder that holds no validation layer"
        );
        eprintln!("skipped: no validation layer is installed, and none checks this file's tests");
        return;
    };
    assert!(
        messages
            .iter()
            .any(|message| message.starts_with("SYNC-HAZARD-WRITE-AFTER-WRITE")),
        "{messages:?}"
    );
}

#[test]
fn frames_recorded_before_the_gpu_reads_the_first_keep_their_own_content() {
    for through in EITHER {
        frames_keep_their_own_content(through);
    }
}

fn frames_keep_their_own_content(through: Through) {
    let gpu = Bare::through(through);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let colors = [RED, BLUE, GREY];
    let targets = colors.map(|_| gpu.target("own", SIZE, SIZE, FORMAT));
    // All recorded, then all submitted: a store written again too soon would show in the first.
    let mut frames = Vec::new();
    for (color, target) in colors.iter().zip(&targets) {
        let mut frame = gpu.begin();
        renderer
            .draw(&mut frame, &filled(*color), &[], target)
            .expect("drawn");
        frames.push(frame);
    }
    for frame in frames {
        gpu.submit(frame);
    }
    for (color, target) in colors.iter().zip(&targets) {
        let image = gpu.read_floats(target);
        assert_eq!(pixel(&image, (32, 32))[..3], [color.r, color.g, color.b]);
    }
}

/// Two draws in one command buffer, the second over the first, which it waits for by itself.
#[test]
fn a_frame_holds_several_draws_into_one_target() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("twice", SIZE, SIZE, FORMAT);
    gpu.record(|frame| {
        renderer
            .draw(frame, &filled(RED), &[], &target)
            .expect("drawn");
        let mut over = Canvas::new();
        over.draw_box(&shape(PixelRect::new(0.0, 0.0, 32.0, 64.0)));
        renderer.draw(frame, &over, &[], &target).expect("drawn");
    });
    let image = gpu.read_floats(&target);
    assert_eq!(pixel(&image, (16, 32))[..3], [0.0, 0.0, 1.0]);
    assert_eq!(pixel(&image, (48, 32))[..3], [1.0, 0.0, 0.0]);
}

/// What a target holds goes where its host says that it holds nothing to keep, under a canvas that
/// fills a half of it, and under one that draws nothing; a window's color stands in for the black.
#[test]
fn a_fresh_target_is_cleared_by_the_pass_that_draws() {
    let Setup { gpu, mut renderer } = Setup::new();
    let mut half = Canvas::new();
    half.draw_box(&CanvasBox {
        fill: BLUE,
        ..shape(PixelRect::new(0.0, 0.0, 32.0, 64.0))
    });
    let mut window = Canvas::new();
    window.draw_window(&CanvasWindow {
        rect: WHOLE,
        radii: [0.0; 4],
        background: GREY,
        shadows: &[],
        bounds: WHOLE,
    });
    let black = [0.0, 0.0, 0.0, 1.0];
    let grey = [GREY.r, GREY.g, GREY.b, 1.0];
    for (canvas, left, right) in [
        (&half, [BLUE.r, BLUE.g, BLUE.b, 1.0], black),
        (&Canvas::new(), black, black),
        (&window, grey, grey),
    ] {
        let target = gpu.target("fresh", SIZE, SIZE, FORMAT);
        gpu.record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
            .expect("drawn");
        target.renew();
        let stats = gpu
            .record(|frame| renderer.draw(frame, canvas, &[], &target))
            .expect("drawn");
        assert_eq!(stats.passes, 1);
        let image = gpu.read_floats(&target);
        assert_eq!(pixel(&image, (16, 32)), left);
        assert_eq!(pixel(&image, (48, 32)), right);
    }
}

/// Neither the validation layer nor an image drawn on the processor hears that this is missing: a
/// pass that would not wait for the colors that the one before wrote into the same target.
#[test]
fn a_pass_waits_for_the_colors_written_before_it() {
    let gpu = Bare::through(refusals::stand_in);
    let _renderer = gpu.renderer(FORMAT).expect("made");
    let output = vk::PipelineStageFlags::COLOR_ATTACHMENT_OUTPUT;
    let written = vk::AccessFlags::COLOR_ATTACHMENT_WRITE;
    let dependencies = refusals::take_dependencies();
    assert_eq!(dependencies.len(), 2, "one for each pass");
    for dependency in dependencies {
        assert_eq!(dependency.src_subpass, vk::SUBPASS_EXTERNAL);
        assert!(dependency.src_stage_mask == output);
        assert!(dependency.src_access_mask == written);
        assert!(dependency.dst_stage_mask == output);
        let both = written | vk::AccessFlags::COLOR_ATTACHMENT_READ;
        assert!(dependency.dst_access_mask == both);
    }
}

/// As many images as the first sets of a slot name, the blank one counted, then one more.
#[test]
fn a_canvas_reads_the_last_of_its_images_whatever_their_number() {
    let gpu = Bare::new();
    let scene = Scene::new(&gpu);
    let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
    let last = |count: u32| {
        let mut canvas = Canvas::new();
        canvas.draw_image(&ImageQuad {
            rect: WHOLE,
            image: ImageId(count - 1),
            part: ImagePart::WHOLE,
            kind: ImageKind::Color,
            color: LinearColor::WHITE,
            clip: None,
        });
        canvas
    };
    // The images go by twos: an even count ends with the one of colors.
    let two = scene.draw(&mut renderer, &last(2), 2).expect("drawn");
    assert_ne!(two[..4], [0, 0, 0, 255], "the image shows");
    for count in [4, 8] {
        let drawn = scene
            .draw(&mut renderer, &last(count), count as usize)
            .expect("drawn");
        assert!(drawn == two, "{count} images");
    }
}

#[test]
fn a_target_larger_than_the_device_draws_into_is_refused() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("small", SIZE, SIZE, FORMAT);
    target.claim([1 << 30, SIZE]);
    let error = gpu
        .record(|frame| renderer.draw(frame, &filled(RED), &[], &target))
        .expect_err("too large");
    assert!(matches!(error, Error::Refused { .. }), "{error:?}");
}

/// The images that canvases read, and the device that draws them over targets of their own.
struct Scene {
    images: [TextureView; 2],
    gpu: Bare,
}

impl Scene {
    fn new(gpu: &Bare) -> Self {
        let coverage = gpu.texture("coverage", 2, 1, TextureFormat::R8Unorm, &[0, 255]);
        let colors = gpu.texture(
            "colors",
            1,
            1,
            TextureFormat::Rgba8UnormSrgb,
            &[90, 160, 30, 200],
        );
        Self {
            images: [view(&coverage), view(&colors)],
            gpu: gpu.clone(),
        }
    }

    /// A small canvas, that a window opens if `window`, whose pipeline is made at its first draw.
    fn small(window: bool) -> Canvas {
        let mut canvas = Canvas::new();
        if window {
            canvas.draw_window(&CanvasWindow {
                rect: PixelRect::new(8.0, 8.0, 48.0, 48.0),
                radii: [6.0; 4],
                background: GREY,
                shadows: &[],
                bounds: WHOLE,
            });
        }
        canvas.draw_box(&shape(PixelRect::new(16.0, 16.0, 20.0, 20.0)));
        canvas
    }

    /// `canvas` drawn with `images` images over a black target, read back.
    fn draw(
        &self,
        renderer: &mut Renderer,
        canvas: &Canvas,
        images: usize,
    ) -> Result<Vec<u8>, Error> {
        let target = self
            .gpu
            .target("scene", SIZE, SIZE, TextureFormat::Rgba8Unorm);
        let given: Vec<_> = self.images.iter().cycle().take(images).collect();
        self.gpu
            .record(|frame| renderer.draw(frame, canvas, &given, &target))?;
        Ok(self.gpu.read_bytes_of(&target))
    }
}

/// With two frames in flight, as a host that waits for the frame before the last: once each slot
/// has grown, a draw makes the view and the framebuffer of its target, and reads a time back.
#[test]
fn a_steady_frame_allocates_no_memory_of_the_gpu_s() {
    let [_, on_a_card] = EITHER_REFUSED.map(copies_of_steady_frames);
    assert_eq!(on_a_card, 12, "one copy of what each draw reads");
}

/// Checks twelve steady frames, and gives the copies that they recorded.
fn copies_of_steady_frames(through: Through) -> usize {
    let gpu = Bare::through(through);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let scene = Scene::new(&gpu);
    let images = [&scene.images[0], &scene.images[1]];
    let target = gpu.target("steady", SIZE, SIZE, FORMAT);
    let mut earlier = None;
    let (mut calls, mut barriers, mut copies) = (Vec::new(), 0, 0);
    for frame in 0..24 {
        // Frames of 300 to 700 items, in no order, as an interface's are.
        let canvas = every_kind(300 + frame * 170 % 400, [ImageId(0), ImageId(1)]);
        let mut now = gpu.begin();
        renderer
            .draw(&mut now, &canvas, &images, &target)
            .expect("drawn");
        // The frame before is submitted once this one is recorded: two are always in flight.
        if let Some(earlier) = earlier.replace(now) {
            gpu.submit(earlier);
        }
        gpu.wait_idle();
        let called = refusals::take_calls();
        let (turned, copied) = (refusals::take_barriers(), refusals::take_copies());
        if frame >= 12 {
            calls.extend(called);
            barriers += turned;
            copies += copied;
        }
    }
    gpu.submit(earlier.expect("the last frame"));
    assert_eq!(count(&calls, "vkCreateFramebuffer"), 12);
    // The blank image is put in its layout by the first frames alone, before one is seen finished.
    assert_eq!(barriers, copies, "recorded by a steady frame");
    calls.retain(|call| {
        ![
            "vkCreateImageView",
            "vkCreateFramebuffer",
            "vkGetQueryPoolResults",
        ]
        .contains(call)
    });
    assert_eq!(calls, [""; 0], "called by a steady frame");
    copies
}

/// A store grown for one large canvas is made again, once, for the small ones that follow; so is its
/// copy, on a card.
#[test]
fn what_one_large_canvas_took_is_given_back_by_the_next_small_one() {
    for through in EITHER_REFUSED {
        a_large_canvas_is_given_back(through);
    }
}

fn a_large_canvas_is_given_back(through: Through) {
    let gpu = Bare::through(through);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let scene = Scene::new(&gpu);
    let images = [&scene.images[0], &scene.images[1]];
    let target = gpu.target("burst", SIZE, SIZE, FORMAT);
    let made = [20_000, 200, 100].map(|items| {
        let canvas = every_kind(items, [ImageId(0), ImageId(1)]);
        gpu.record(|now| renderer.draw(now, &canvas, &images, &target))
            .expect("drawn");
        gpu.wait_idle();
        let copied = refusals::take_copies();
        let allocated = count(&refusals::take_calls(), "vkAllocateMemory");
        (allocated, copied)
    });
    // The first one's allocations are the renderer's too, and the slot's.
    let [_, (again, copied), (steady, _)] = made;
    assert_eq!((again, steady), (1 + copied, 0));
}

/// The processor writes in the machine's memory alone, never across the bus, and the shader reads the
/// card's alone.
#[test]
fn a_card_is_written_in_the_machine_s_memory_and_reads_its_own() {
    let gpu = Bare::through(card::stand_in);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    assert_eq!(card::take_allocated(), [Memory::Card], "the blank image");
    let target = gpu.target("own", SIZE, SIZE, FORMAT);
    gpu.record(|now| renderer.draw(now, &filled(RED), &[], &target))
        .expect("drawn");
    assert_eq!(card::take_allocated(), [Memory::Machine, Memory::Card]);
}

/// A card draws from the copy of what the processor wrote: the bytes of every canvas are the same, as
/// a slot grows, is given back, and holds other items.
#[test]
fn a_card_draws_the_same_bytes_from_its_copy() {
    let counts = [30, 3000, 200, 700, 40_000, 5];
    let [shared, copied] = EITHER.map(|through| {
        let gpu = Bare::through(through);
        let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
        let scene = Scene::new(&gpu);
        counts.map(|items| {
            let canvas = every_kind(items, [ImageId(0), ImageId(1)]);
            scene.draw(&mut renderer, &canvas, 2).expect("drawn")
        })
    });
    for ((items, shared), copied) in counts.iter().zip(&shared).zip(&copied) {
        assert!(shared == copied, "{items} items are drawn otherwise");
    }
}

#[test]
fn the_draws_in_flight_are_bounded_and_go_on_once_a_frame_is_finished() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("many", SIZE, SIZE, FORMAT);
    let canvas = filled(RED);
    gpu.record(|frame| {
        for _ in 0..MAX_DRAWS_IN_FLIGHT {
            renderer.draw(frame, &canvas, &[], &target).expect("drawn");
        }
        let error = renderer
            .draw(frame, &canvas, &[], &target)
            .expect_err("too many");
        assert!(matches!(error, Error::OutOfMemory { .. }), "{error:?}");
    });
    gpu.wait_idle();
    gpu.record(|frame| renderer.draw(frame, &filled(BLUE), &[], &target))
        .expect("drawn again");
    let image = gpu.read_floats(&target);
    assert_eq!(pixel(&image, (32, 32))[..3], [0.0, 0.0, 1.0]);
}

/// The first frame of a renderer, which puts its blank image in its layout, never submitted: the
/// next one does it, and takes the memory that the first held.
#[test]
fn a_frame_never_submitted_gives_back_what_it_held() {
    let gpu = Bare::through(refusals::stand_in);
    let mut renderer = gpu.renderer(FORMAT).expect("made");
    let draw = |renderer: &mut Renderer, color| {
        let target = gpu.target("abandoned", SIZE, SIZE, FORMAT);
        // The target's own frame, after the one abandoned, is finished: the renderer hears of it.
        gpu.wait_idle();
        let mut frame = gpu.begin();
        renderer
            .draw(&mut frame, &filled(color), &[], &target)
            .expect("drawn");
        (frame, target)
    };
    let (frame, _target) = draw(&mut renderer, RED);
    let held = refusals::live();
    renderer.abandon(frame);
    // The view and the framebuffer of its target went with it.
    assert_eq!(refusals::live(), held - 2);
    refusals::take_calls();
    let (frame, target) = draw(&mut renderer, BLUE);
    gpu.submit(frame);
    let image = gpu.read_floats(&target);
    assert_eq!(pixel(&image, (32, 32))[..3], [0.0, 0.0, 1.0]);
    assert_eq!(refusals::live(), held, "the memory held before, used again");
    assert_eq!(
        refusals::take_calls(),
        ["vkCreateImageView", "vkCreateFramebuffer"]
    );
}

/// Two frames recorded, then the first dropped: the second draws whole without it, though the first
/// was to put the renderer's blank image in its layout.
#[test]
fn a_frame_recorded_after_one_never_submitted_draws_without_it() {
    let Setup { gpu, mut renderer } = Setup::new();
    let targets = [(); 3].map(|()| gpu.target("either", SIZE, SIZE, FORMAT));
    let draw = |renderer: &mut Renderer, color, target| {
        let mut frame = gpu.begin();
        renderer
            .draw(&mut frame, &filled(color), &[], target)
            .expect("drawn");
        frame
    };
    let first = draw(&mut renderer, RED, &targets[0]);
    let second = draw(&mut renderer, BLUE, &targets[1]);
    renderer.abandon(first);
    gpu.submit(second);
    let third = draw(&mut renderer, GREY, &targets[2]);
    gpu.submit(third);
    for (target, color) in targets[1..].iter().zip([BLUE, GREY]) {
        let image = gpu.read_floats(target);
        assert_eq!(pixel(&image, (32, 32))[..3], [color.r, color.g, color.b]);
    }
}

#[test]
fn each_call_refused_as_a_renderer_is_made_comes_out_as_an_error_and_leaks_nothing() {
    let gpu = Bare::through(refusals::stand_in);
    drop(gpu.renderer(FORMAT).expect("made"));
    assert_eq!(refusals::live(), 0, "all is destroyed with the renderer");
    let calls = refusals::take_calls();
    assert!(calls.contains(&"vkAllocateMemory"), "{calls:?}");
    for result in refusals::RESULTS {
        for (through, name) in calls.iter().enumerate() {
            refusals::refuse_after(through, result);
            let made = gpu.renderer(FORMAT);
            refusals::refuse_none();
            let Err(error) = made else {
                panic!("{name}, call {through}, refused with {result}, and a renderer made");
            };
            assert!(
                refusals::says(&error, name, result),
                "{name}, {result}: {error:?}"
            );
            assert_eq!(refusals::live(), 0, "{name}, {result}: left behind");
        }
    }
}

#[test]
fn each_call_refused_as_a_canvas_is_drawn_comes_out_as_an_error_and_the_next_draw_is_whole() {
    for through in EITHER_REFUSED {
        refused_canvases_are_errors(through);
    }
}

fn refused_canvases_are_errors(through: Through) {
    let gpu = Bare::through(through);
    let scene = Scene::new(&gpu);
    // A renderer's first draw, then one that makes the pipeline of windows, and a slot grown to hold
    // more items and more images.
    let first = Scene::small(false);
    let mut second = Scene::small(true);
    scene::draw_every_kind(&mut second, 1000, [ImageId(0), ImageId(8)]);
    let draws = [(&first, 0), (&second, 9)];
    let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
    refusals::take_calls();
    let reference = draws.map(|(canvas, images)| {
        let bytes = scene.draw(&mut renderer, canvas, images).expect("drawn");
        (bytes, refusals::take_calls())
    });
    drop(renderer);
    assert!(reference[1].1.contains(&"vkCreateGraphicsPipelines"));
    for (_, calls) in &reference {
        assert!(calls.contains(&"vkAllocateMemory"), "{calls:?}");
        assert!(calls.contains(&"vkAllocateDescriptorSets"), "{calls:?}");
    }
    for result in refusals::RESULTS {
        for (draw, (_, calls)) in reference.iter().enumerate() {
            for through in 0..calls.len() {
                let mut renderer = gpu.renderer(TextureFormat::Rgba8Unorm).expect("made");
                for (canvas, images) in &draws[..draw] {
                    scene.draw(&mut renderer, canvas, *images).expect("drawn");
                }
                let (canvas, images) = draws[draw];
                refusals::refuse_after(through, result);
                let drawn = scene.draw(&mut renderer, canvas, images);
                refusals::refuse_none();
                let name = calls[through];
                let Err(error) = drawn else {
                    panic!("{name}, call {through}, refused with {result}, and a canvas drawn");
                };
                // A time that cannot be read, but for a lost device, is left out: what answers is
                // the call after it, refused too.
                let name = match name {
                    "vkGetQueryPoolResults" => calls[through + 1],
                    name => name,
                };
                assert!(
                    refusals::says(&error, name, result),
                    "{name}, {result}: {error:?}"
                );
                let again = scene.draw(&mut renderer, canvas, images).expect("drawn");
                assert!(
                    again == reference[draw].0,
                    "{name}, {result}: drawn otherwise"
                );
                drop(renderer);
                assert_eq!(refusals::live(), 0, "{name}, {result}: left behind");
            }
        }
    }
}

#[test]
fn a_target_whose_bytes_go_from_blue_to_red_holds_the_same_colors() {
    let gpu = Bare::new();
    for (blue, red) in [
        (TextureFormat::Bgra8UnormSrgb, TextureFormat::Rgba8UnormSrgb),
        (TextureFormat::Bgra8Unorm, TextureFormat::Rgba8Unorm),
    ] {
        let (_, mut blue_first, _) = now(drawn_bytes(&gpu, blue, &[600]));
        for pixel in blue_first.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        let (_, red_first, _) = now(drawn_bytes(&gpu, red, &[600]));
        assert!(
            blue_first == red_first,
            "the images of {blue:?} and {red:?} differ"
        );
    }
}

#[test]
#[should_panic(expected = "a canvas is drawn in the frame 1, which the GPU has finished")]
fn a_frame_that_the_gpu_has_finished_is_refused() {
    let Setup { gpu, mut renderer } = Setup::new();
    let target = gpu.target("finished", SIZE, SIZE, FORMAT);
    gpu.record(|frame| {
        frame.context.frame = 1;
        frame.context.finished = 1;
        renderer.draw(frame, &filled(RED), &[], &target)
    })
    .expect("refused before");
}

#[test]
fn every_kind_of_item_shows_as_in_the_references() {
    now(canvas::every_kind_of_item_shows_as_in_its_references(
        Bare::new(),
    ));
}
