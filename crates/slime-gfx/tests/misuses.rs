//! Every misuse that `slime-gfx` refuses with its own words, before anything reaches the driver.
//!
//! The list was made on 2026-12-31 from all that wgpu 30 refuses at a draw, in a pass, in a copy
//! and at a creation, so that nothing is lost once the engine's own backends take wgpu's place
//! (`docs/rules/engine/gpu-backends.md`). What misuses panics, at the call that is wrong; a shader
//! or a pipeline refused is an error. Where no file is named, the test is in this one.
//!
//! | At | What is refused | Tests |
//! |---|---|---|
//! | every call | an object of another device | `device.rs`, `restore.rs`, `door.rs` |
//! | a draw | no pipeline, group, vertex buffer or index buffer set; a group of other bindings; a range that ends before it starts, or beyond the vertices or the indices | [`draws`] |
//! | a call of a pass | a pipeline of other attachments | [`pipelines_of_other_attachments`], `passes.rs`, `multisampling.rs` |
//! | | a group beyond the device's, or that holds an undeclared image; dynamic offsets in another number, out of line or beyond the buffer | [`calls_of_a_pass`], `passes.rs` |
//! | | an empty viewport, or beyond the targets; a vertex buffer beside slot 0 | [`calls_of_a_pass`] |
//! | a pass | no color target, or two; a depth target of another size or number of samples; a resolution from one sample, into several, of another size or format | [`passes`], `passes.rs`, `drawing.rs`, `multisampling.rs` |
//! | | its own targets declared as sampled | [`passes`], `passes.rs` |
//! | | a window's image that the window took back, or declared as sampled | `src/queue.rs`, `window_frames.rs` of `slime-app` |
//! | a copy | a target of several samples read back, or read as another format | `multisampling.rs`, `errors.rs` |
//! | | a window's image read back once the window took it back, or where the window's system does not let it be copied (an error) | `src/queue.rs`, `src/bind_group.rs` |
//! | | a write that is empty, out of line or beyond its buffer | `src/storage_buffer.rs`, `errors.rs` |
//! | a buffer | empty, not a multiple of 4 bytes, larger than the device's | [`sizes`], `errors.rs`, `src/gpu.rs` |
//! | an image | a side of zero, or longer than the device's; a format that it does not take; levels that are too many or of another size | [`sizes`], [`formats`], `errors.rs`, `levels.rs`, `blocks.rs`, `src/texture.rs` |
//! | a layout | a binding twice, or numbered beyond the device's; a buffer of no size; too many bindings | [`layouts`], `src/bindings.rs` |
//! | a bind group | a binding missing, twice or unknown; a resource of another kind; a buffer or a range too small, too large or beyond its buffer; a window's image | [`groups`], `src/bindings.rs`, `src/bind_group.rs` |
//! | a pipeline | nothing to draw into; a format that is no target's, integers blended or multisampled; a depth bias that is not finite; a vertex layout out of line, beyond its vertex, twice at a location; too many groups or bindings | [`pipelines`], `src/pipeline_facts.rs` |
//! | | an entry point that is not there; a resource that no layout holds, shows or holds alike, or holds too small; an input not given, or given as another type; a value left before one that is read; an output that the target does not take; a depth written without a depth test; too many values from one shader to the next | [`pipelines`], `errors.rs`, `src/shader_interface.rs` |
//! | a shader | WGSL that does not compile, with the compiler's words; an optional feature of GPUs; a group beyond the engine's; an `override` without a value, read or not; an entry point of no stage of the engine's, or that reads a resource that no binding holds | `errors.rs`, `reading.rs` of `slime-shader-compiler`, which refuses it before |
//! | a window | an image acquired, or the surface made again, while a frame is held | `window_frames.rs` of `slime-app` |
//! | a timer | no pass, or more than its queries hold | [`timers`] |
//!
//! What wgpu refuses besides, the crate's types leave no way to ask for: a buffer used as another
//! kind, a pass inside another, a copy between buffers, a group left open, a pipeline of several targets,
//! more groups and vertex buffers than a device takes together, more attributes than locations, a
//! filter on a texture that takes none, and what belongs to a feature of the GPU that the engine
//! does not turn on. What is recorded through the door, [`Gpu::with_wgpu`], stays wgpu's to check.
//!
//! [`Gpu::with_wgpu`]: ../slime_gfx/struct.Gpu.html

use std::panic::{AssertUnwindSafe, catch_unwind};

use slime_color::LinearColor;
use slime_gfx::{
    BindGroup, BindGroupEntry, BindGroupLayout, BindGroupLayoutEntry, BindingResource, BindingType,
    Blend, ColorTarget, CullMode, DepthBias, DepthCompare, DepthPassDescriptor, DepthState,
    DepthTarget, Filter, FragmentState, GfxError, Gpu, PassUse, RenderPass, RenderPassDescriptor,
    RenderPipeline, RenderPipelineDescriptor, RenderTarget, SamplerDescriptor, ShaderStages,
    TextureFormat, UniformBuffer, VertexAttribute, VertexFormat, VertexLayout,
};
use slime_shader_compiler::package;

fn gpu() -> Gpu {
    Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers")
}

/// Checks that `misuse` panics with a message that holds `words`, and that the message is not
/// wgpu's.
#[track_caller]
fn refuses(words: &str, misuse: impl FnOnce()) {
    let Err(panic) = catch_unwind(AssertUnwindSafe(misuse)) else {
        panic!("not refused, where it should be with: {words}");
    };
    let message = panic
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| {
            panic
                .downcast_ref::<&str>()
                .map(|&message| message.to_owned())
        })
        .expect("a message");
    assert!(message.contains(words), "{message}\nshould hold: {words}");
    assert!(!message.contains("wgpu error"), "{message}");
}

/// A shader that reads a position at `@location(0)` and two uniforms, each in a group of its own.
const SHADER: &str = "
@group(0) @binding(0) var<uniform> moved: vec4<f32>;
@group(1) @binding(2) var<uniform> color: vec4<f32>;

@vertex
fn vs_main(@location(0) position: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(position + moved.xy, 0.5, 1.0);
}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return color;
}
";

const POSITION: VertexAttribute = VertexAttribute {
    location: 0,
    offset: 0,
    format: VertexFormat::Float32x2,
};

const POSITIONS: VertexLayout<'static> = VertexLayout {
    stride: 8,
    attributes: &[POSITION],
};

const DEPTH: DepthState = DepthState {
    compare: DepthCompare::Greater,
    write: true,
    bias: DepthBias {
        constant: 0,
        slope_scale: 0.0,
    },
};

fn uniform(binding: u32, dynamic_offset: bool) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding,
        visible_to: ShaderStages::VertexAndFragment,
        ty: BindingType::UniformBuffer {
            dynamic_offset,
            size: 16,
        },
    }
}

fn layout(gpu: &Gpu, label: &str, entries: &[BindGroupLayoutEntry]) -> BindGroupLayout {
    gpu.create_bind_group_layout(label, entries)
        .expect("the GPU has memory for it")
}

fn target(gpu: &Gpu, label: &str, format: TextureFormat) -> RenderTarget {
    gpu.create_render_target(label, 8, 8, format)
        .expect("the GPU has memory for it")
}

fn depth_target(gpu: &Gpu, label: &str) -> DepthTarget {
    gpu.create_depth_target(label, 8, 8)
        .expect("the GPU has memory for it")
}

/// What the draws of [`SHADER`] need: its first group has a dynamic offset, its second none.
struct Drawing {
    gpu: Gpu,
    target: RenderTarget,
    pipeline: RenderPipeline,
    /// Three slots of the size that a dynamic offset moves by.
    slots: UniformBuffer,
    moved: BindGroup,
    color: BindGroup,
    slot: u32,
}

impl Drawing {
    fn new() -> Self {
        let gpu = gpu();
        let slot = gpu.uniform_offset_alignment();
        let slots = gpu
            .create_uniform_buffer("slots", &vec![0; slot * 3])
            .expect("the GPU has memory for it");
        let moved_layout = layout(&gpu, "moved", &[uniform(0, true)]);
        let color_layout = layout(&gpu, "color", &[uniform(2, false)]);
        let group = |label: &str, layout: &BindGroupLayout, binding| {
            gpu.create_bind_group(
                label,
                layout,
                &[BindGroupEntry {
                    binding,
                    resource: BindingResource::UniformBufferRange {
                        buffer: &slots,
                        size: 16,
                    },
                }],
            )
            .expect("the GPU has memory for it")
        };
        let shader = gpu
            .create_shader_module("drawing", &package(SHADER).expect("it compiles"))
            .expect("the shader compiles");
        let pipeline = gpu
            .create_render_pipeline(&RenderPipelineDescriptor {
                label: "triangles",
                shader: &shader,
                vertex_entry_point: "vs_main",
                vertex_layout: Some(POSITIONS),
                fragment: Some(FragmentState {
                    entry_point: "fs_main",
                    target_format: Some(TextureFormat::Rgba8Unorm),
                    blend: None,
                }),
                bind_group_layouts: &[&moved_layout, &color_layout],
                depth: None,
                cull: CullMode::None,
                multisampled: false,
            })
            .expect("the pipeline is valid");
        Self {
            target: target(&gpu, "drawn", TextureFormat::Rgba8Unorm),
            moved: group("moved group", &moved_layout, 0),
            color: group("color group", &color_layout, 2),
            slot: slot as u32,
            pipeline,
            slots,
            gpu,
        }
    }

    /// Runs a pass into the target, whose commands `record` gives.
    #[track_caller]
    fn pass(&self, record: impl FnOnce(&mut RenderPass<'_>)) {
        let targets = [ColorTarget::cleared(&self.target, LinearColor::BLACK)];
        self.gpu
            .render(&RenderPassDescriptor::new(&targets), record);
    }

    /// Sets the pipeline and its two groups.
    fn set(&self, pass: &mut RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.moved, &[self.slot]);
        pass.set_bind_group(1, &self.color, &[]);
    }
}

#[test]
fn draws() {
    let drawing = Drawing::new();
    let gpu = &drawing.gpu;
    let vertices = gpu
        .create_vertex_buffer("four vertices", &[0; 32])
        .expect("the GPU has memory for it");
    let indices = gpu
        .create_index_buffer("six indices", &[0, 1, 2, 2, 1, 3])
        .expect("the GPU has memory for it");
    // Set in another order each time: what is missing is found at the draw, whatever came before.
    refuses("the pass `drawn` draws without a pipeline set", || {
        drawing.pass(|pass| {
            pass.set_vertex_buffer(0, &vertices);
            pass.draw(0..3);
        });
    });
    refuses(
        "draws with the pipeline `triangles` without the group that it reads at @group(1), of the \
         layout `color`",
        || {
            drawing.pass(|pass| {
                pass.set_vertex_buffer(0, &vertices);
                pass.set_pipeline(&drawing.pipeline);
                pass.set_bind_group(0, &drawing.moved, &[0]);
                pass.draw(0..3);
            });
        },
    );
    refuses(
        "reads at @group(0) a group of the layout `moved`, but binds the group `color group` \
         there, of the layout `color`",
        || {
            drawing.pass(|pass| {
                drawing.set(pass);
                pass.set_vertex_buffer(0, &vertices);
                pass.draw(0..3);
                // After a draw that went well.
                pass.set_bind_group(0, &drawing.color, &[]);
                pass.draw(0..3);
            });
        },
    );
    refuses("which reads vertices, without a vertex buffer set", || {
        drawing.pass(|pass| {
            drawing.set(pass);
            pass.draw(0..3);
        });
    });
    refuses("draws indices without an index buffer set", || {
        drawing.pass(|pass| {
            drawing.set(pass);
            pass.set_vertex_buffer(0, &vertices);
            pass.draw_indexed(0..3, 0, 0..1);
        });
    });
    let ready = |record: &dyn Fn(&mut RenderPass<'_>)| {
        drawing.pass(|pass| {
            drawing.set(pass);
            pass.set_vertex_buffer(0, &vertices);
            pass.set_index_buffer(&indices);
            record(pass);
        });
    };
    refuses(
        "draws the vertices 2 to 5 of the vertex buffer `four vertices`, which holds 4",
        || ready(&|pass| pass.draw(2..5)),
    );
    refuses(
        "draws the indices 3 to 7 of the index buffer `six indices`, which holds 6",
        || ready(&|pass| pass.draw_indexed(3..7, 0, 0..1)),
    );
    #[expect(clippy::reversed_empty_ranges, reason = "what is tested")]
    for (what, misuse) in [
        (
            "vertices",
            &(|pass: &mut RenderPass<'_>| pass.draw(3..0)) as &dyn Fn(&mut RenderPass<'_>),
        ),
        ("indices", &|pass| pass.draw_indexed(3..0, 0, 0..1)),
        ("instances", &|pass| pass.draw_indexed(0..3, 0, 3..0)),
    ] {
        refuses(
            &format!("draws the {what} 3 to 0, a range that ends before it starts"),
            || ready(misuse),
        );
    }
    // What is just within: the last vertex and index, an empty range at the end.
    ready(&|pass| {
        pass.draw(1..4);
        pass.draw(4..4);
        pass.draw_indexed(3..6, 0, 7..9);
        pass.draw_indexed(6..6, 0, 0..0);
    });
}

/// An empty layout keeps the number of the groups after it: nothing is bound there.
#[test]
fn a_group_of_an_empty_layout_need_not_be_bound() {
    let drawing = Drawing::new();
    let gpu = &drawing.gpu;
    let (empty, color) = (
        layout(gpu, "empty", &[]),
        layout(gpu, "color", &[uniform(2, false)]),
    );
    let shader = gpu
        .create_shader_module(
            "second group alone",
            &package(&SHADER.replace("moved.xy", "color.xy")).expect("it compiles"),
        )
        .expect("the shader compiles");
    let pipeline = gpu
        .create_render_pipeline(&RenderPipelineDescriptor {
            label: "second group alone",
            shader: &shader,
            vertex_entry_point: "vs_main",
            vertex_layout: Some(POSITIONS),
            fragment: Some(FragmentState {
                entry_point: "fs_main",
                target_format: Some(TextureFormat::Rgba8Unorm),
                blend: None,
            }),
            bind_group_layouts: &[&empty, &color],
            depth: None,
            cull: CullMode::None,
            multisampled: false,
        })
        .expect("the pipeline is valid");
    let vertices = gpu
        .create_vertex_buffer("vertices", &[0; 24])
        .expect("the GPU has memory for it");
    drawing.pass(|pass| {
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(1, &drawing.color, &[]);
        pass.set_vertex_buffer(0, &vertices);
        pass.draw(0..3);
    });
}

/// wgpu lets a group of another layout in when the bindings are the same, as a pipeline built again
/// after a shader changed needs.
#[test]
fn a_group_of_a_layout_of_the_same_bindings_is_drawn_with() {
    let drawing = Drawing::new();
    let vertices = drawing
        .gpu
        .create_vertex_buffer("vertices", &[0; 24])
        .expect("the GPU has memory for it");
    let same = layout(&drawing.gpu, "the same bindings", &[uniform(2, false)]);
    let group = drawing
        .gpu
        .create_bind_group(
            "of another layout",
            &same,
            &[BindGroupEntry {
                binding: 2,
                resource: BindingResource::UniformBufferRange {
                    buffer: &drawing.slots,
                    size: 16,
                },
            }],
        )
        .expect("the GPU has memory for it");
    drawing.pass(|pass| {
        drawing.set(pass);
        pass.set_bind_group(1, &group, &[]);
        pass.set_vertex_buffer(0, &vertices);
        pass.draw(0..3);
    });
}

#[test]
fn calls_of_a_pass() {
    let drawing = Drawing::new();
    let vertices = drawing
        .gpu
        .create_vertex_buffer("vertices", &[0; 24])
        .expect("the GPU has memory for it");
    refuses(
        "binds the group `color group` at @group(100), where the device numbers them below",
        || drawing.pass(|pass| pass.set_bind_group(100, &drawing.color, &[])),
    );
    refuses(
        "binds the group `moved group` with 0 offsets, where its layout `moved` has 1 bindings \
         with a dynamic offset",
        || drawing.pass(|pass| pass.set_bind_group(0, &drawing.moved, &[])),
    );
    refuses(
        "with the offset 4 for its binding 0, which is not a multiple of",
        || drawing.pass(|pass| pass.set_bind_group(0, &drawing.moved, &[4])),
    );
    refuses(
        "a range of 16 bytes from there reaches beyond the uniform buffer `slots`",
        || drawing.pass(|pass| pass.set_bind_group(0, &drawing.moved, &[drawing.slot * 3])),
    );
    refuses(
        "sets the vertex buffer `vertices` at the slot 1, where a pipeline reads one vertex buffer",
        || drawing.pass(|pass| pass.set_vertex_buffer(1, &vertices)),
    );
    for (x, y, width, height) in [
        (0, 0, 0, 8),
        (0, 0, 8, 0),
        (1, 0, 8, 8),
        (0, 1, 8, 8),
        (u32::MAX, 0, 8, 8),
    ] {
        refuses(
            &format!(
                "the pass `drawn` draws into {width}x{height} pixels from ({x}, {y}), which is \
                 empty or beyond its targets, of 8x8"
            ),
            || drawing.pass(|pass| pass.set_viewport(x, y, width, height)),
        );
    }
    // What is just within.
    drawing.pass(|pass| {
        pass.set_bind_group(0, &drawing.moved, &[drawing.slot * 2]);
        pass.set_viewport(7, 7, 1, 1);
        pass.set_viewport(0, 0, 8, 8);
    });
}

/// A panic caught inside a pass, as the editor's drawings may be, leaves the pass whole.
#[test]
fn a_debug_group_whose_closure_panics_is_closed() {
    let drawing = Drawing::new();
    drawing.pass(|pass| {
        let caught = catch_unwind(AssertUnwindSafe(|| {
            pass.debug_group("panics", |_pass| panic!("inside the group"));
        }));
        assert!(caught.is_err());
        pass.debug_group("goes on", |pass| pass.set_viewport(0, 0, 4, 4));
    });
}

#[test]
fn pipelines_of_other_attachments() {
    let drawing = Drawing::new();
    let gpu = &drawing.gpu;
    let depth = depth_target(gpu, "depth");
    let hdr = target(gpu, "hdr", TextureFormat::Rgba16Float);
    refuses(
        "the pass `hdr` sets the pipeline `triangles`, which draws into a render target of \
         Rgba8Unorm, no depth target, one sample per pixel, where the pass has a render target of \
         Rgba16Float, no depth target, one sample per pixel",
        || {
            let targets = [ColorTarget::kept(&hdr)];
            gpu.render(&RenderPassDescriptor::new(&targets), |pass| {
                pass.set_pipeline(&drawing.pipeline);
            });
        },
    );
    refuses(
        "where the pass has a render target of Rgba8Unorm, a depth",
        || {
            let targets = [ColorTarget::kept(&drawing.target)];
            let pass = RenderPassDescriptor::new(&targets).with_depth(&depth);
            gpu.render(&pass, |pass| pass.set_pipeline(&drawing.pipeline));
        },
    );
    refuses(
        "where the pass has no render target, a depth target",
        || {
            gpu.render_depth(&DepthPassDescriptor::new(&depth), |pass| {
                pass.set_pipeline(&drawing.pipeline);
            });
        },
    );
}

#[test]
fn passes() {
    let gpu = gpu();
    let format = TextureFormat::Rgba16Float;
    let color = target(&gpu, "color", format);
    let samples = gpu
        .create_multisampled_render_target("samples", 8, 8, format)
        .expect("the GPU has memory for it");
    let more_samples = gpu
        .create_multisampled_render_target("more samples", 8, 8, format)
        .expect("the GPU has memory for it");
    let sampled_depth = gpu
        .create_multisampled_depth_target("depth of samples", 8, 8)
        .expect("the GPU has memory for it");
    let small = gpu
        .create_render_target("small", 4, 8, format)
        .expect("the GPU has memory for it");
    let bytes = target(&gpu, "bytes", TextureFormat::Rgba8Unorm);
    let run = |targets: &[ColorTarget<'_>], depth, uses: &[PassUse<'_>]| {
        let mut pass = RenderPassDescriptor::new(targets).with_uses(uses);
        pass.depth = depth;
        gpu.render(&pass, |_pass| {});
    };
    let resolved = |into| [ColorTarget::kept(&samples).resolved_into(into)];
    refuses("a render pass draws into one render target, not 0", || {
        run(&[], None, &[]);
    });
    refuses(
        "depth target `depth of samples` and render target `color` differ in their samples",
        || run(&[ColorTarget::kept(&color)], Some(&sampled_depth), &[]),
    );
    refuses(
        "render target `samples` is resolved into `more samples`, which is multisampled too",
        || run(&resolved(&more_samples), None, &[]),
    );
    refuses(
        "render target `samples` is 8x8 of Rgba16Float, but it is resolved into `small`, 4x8 of \
         Rgba16Float",
        || run(&resolved(&small), None, &[]),
    );
    refuses("but it is resolved into `bytes`, 8x8 of Rgba8Unorm", || {
        run(&resolved(&bytes), None, &[]);
    });
    refuses(
        "the pass `samples` declares that it samples `color`, which it draws into",
        || run(&resolved(&color), None, &[PassUse::SampledTarget(&color)]),
    );
    run(&resolved(&color), Some(&sampled_depth), &[]);
}

#[test]
fn sizes() {
    let gpu = gpu();
    let side = gpu.max_texture_dimension();
    let bytes = gpu.max_buffer_size();
    let format = TextureFormat::Rgba8Unorm;
    let too_long = |what: &str| {
        format!(
            "{what} is {}x1, where the device allows {side} pixels a side",
            side + 1
        )
    };
    refuses(&too_long("render target `long`"), || {
        let _ = gpu.create_render_target("long", side + 1, 1, format);
    });
    refuses(&too_long("render target `long`"), || {
        let _ = gpu.create_multisampled_render_target("long", side + 1, 1, format);
    });
    refuses(&too_long("depth target `long`"), || {
        let _ = gpu.create_depth_target("long", side + 1, 1);
    });
    refuses(&too_long("texture `long`"), || {
        let _ = gpu.create_texture("long", side + 1, 1, format, &[]);
    });
    // The size of its levels would pass a number of 64 bits, let alone of 32.
    refuses("texture `endless` is 4294967295x4294967295", || {
        let _ = gpu.create_texture("endless", u32::MAX, u32::MAX, format, &[]);
    });
    refuses("texture `endless` is 4294967295x4294967295", || {
        let _ = gpu.create_cube_texture("endless", u32::MAX, format, &[&[]]);
    });
    refuses(
        "render target `empty` is 0x8: a render target has at least one pixel",
        || {
            let _ = gpu.create_render_target("empty", 0, 8, format);
        },
    );
    refuses(
        "depth target `empty` is 8x0: a depth target has at least one pixel",
        || {
            let _ = gpu.create_depth_target("empty", 8, 0);
        },
    );
    let size = bytes.next_multiple_of(4) + 4;
    refuses(
        &format!("vertex buffer `large` holds {size} bytes, where the device allows {bytes}"),
        || {
            let _ = gpu.create_zeroed_vertex_buffer("large", size);
        },
    );
    let size = gpu.max_storage_buffer_size().next_multiple_of(4) + 4;
    refuses(
        &format!("storage buffer `large` holds {size} bytes, more than the"),
        || {
            let _ = gpu.create_storage_buffer("large", size);
        },
    );
    for size in [0, 6] {
        refuses(&format!("`odd` holds {size} bytes"), || {
            let _ = gpu.create_storage_buffer("odd", size);
        });
        refuses(&format!("`odd` holds {size} bytes"), || {
            let _ = gpu.create_zeroed_vertex_buffer("odd", size);
        });
        refuses(&format!("`odd` holds {size} bytes"), || {
            let _ = gpu.create_uniform_buffer("odd", &vec![0; size as usize]);
        });
    }
}

#[test]
fn timers() {
    let gpu = gpu();
    for passes in [0, 513] {
        refuses(
            &format!("for {passes} passes per submission; a timer times 1 to 512"),
            || {
                let _ = gpu.create_timer("timer", passes);
            },
        );
    }
}

#[test]
fn formats() {
    let gpu = gpu();
    refuses(
        "render target `blocks`: Bc7RgbaUnorm stores blocks of texels, which only textures take",
        || {
            let _ = gpu.create_render_target("blocks", 8, 8, TextureFormat::Bc7RgbaUnorm);
        },
    );
    refuses(
        "render target `coverage`: R8Unorm holds the coverage of an atlas, which only textures",
        || {
            let _ = gpu.create_render_target("coverage", 8, 8, TextureFormat::R8Unorm);
        },
    );
    let integers = TextureFormat::Rg32Uint;
    for refused in [
        &(|| {
            gpu.create_texture("numbers", 1, 1, integers, &[0; 8])
                .map(|_| ())
        }) as &dyn Fn() -> Result<(), GfxError>,
        &|| {
            gpu.create_texture_with_levels("numbers", 1, 1, integers, &[&[0; 8]])
                .map(|_| ())
        },
        &|| {
            gpu.create_multisampled_render_target("numbers", 1, 1, integers)
                .map(|_| ())
        },
    ] {
        refuses("`numbers`: Rg32Uint holds integers, which", || {
            let _ = refused();
        });
    }
}

#[test]
fn layouts() {
    let gpu = gpu();
    refuses(
        "the bind group layout `twice` has two entries for the binding 3",
        || {
            let entries = [uniform(3, false), uniform(1, false), uniform(3, true)];
            let _ = gpu.create_bind_group_layout("twice", &entries);
        },
    );
    refuses(
        "the bind group layout `far` has a binding 4294967295, where the device numbers them below",
        || {
            let _ = gpu.create_bind_group_layout("far", &[uniform(u32::MAX, false)]);
        },
    );
    for ty in [
        BindingType::UniformBuffer {
            dynamic_offset: false,
            size: 0,
        },
        BindingType::StorageBuffer { size: 0 },
    ] {
        refuses(
            "the bind group layout `empty` gives a size of zero to the buffer of its binding 7",
            || {
                let _ = gpu.create_bind_group_layout(
                    "empty",
                    &[BindGroupLayoutEntry {
                        binding: 7,
                        visible_to: ShaderStages::Vertex,
                        ty,
                    }],
                );
            },
        );
    }
}

/// Binds `resource` alone, at the binding 0 of a layout that takes `ty` there.
fn bind_alone(gpu: &Gpu, ty: BindingType, resource: BindingResource<'_>) {
    let entry = BindGroupLayoutEntry {
        binding: 0,
        visible_to: ShaderStages::Fragment,
        ty,
    };
    gpu.create_bind_group(
        "group",
        &layout(gpu, "layout", &[entry]),
        &[BindGroupEntry {
            binding: 0,
            resource,
        }],
    )
    .expect("the GPU has memory for it");
}

#[test]
fn groups() {
    let gpu = gpu();
    let uniforms = gpu
        .create_uniform_buffer("uniforms", &[0; 32])
        .expect("the GPU has memory for it");
    let storage = gpu
        .create_storage_buffer("storage", 32)
        .expect("the GPU has memory for it");
    let whole = |binding| BindGroupEntry {
        binding,
        resource: BindingResource::UniformBuffer(&uniforms),
    };
    let pair = layout(&gpu, "pair", &[uniform(0, false), uniform(1, false)]);
    let bind = |entries: &[BindGroupEntry<'_>]| {
        let _ = gpu.create_bind_group("group", &pair, entries);
    };
    refuses(
        "the bind group `group` holds nothing at the binding 1 of its layout `pair`",
        || bind(&[whole(0)]),
    );
    refuses(
        "the bind group `group` has two entries for the binding 0",
        || bind(&[whole(0), whole(1), whole(0)]),
    );
    refuses(
        "the bind group `group` has a binding 2, which its layout `pair` does not have",
        || bind(&[whole(0), whole(1), whole(2)]),
    );

    let uniform_of = |size| BindingType::UniformBuffer {
        dynamic_offset: false,
        size,
    };
    let range = |size| BindingResource::UniformBufferRange {
        buffer: &uniforms,
        size,
    };
    refuses(
        "the bind group `group`, at the binding 0 of its layout `layout`, binds 32 bytes, where \
         the layout takes at least 48",
        || {
            let resource = BindingResource::UniformBuffer(&uniforms);
            bind_alone(&gpu, uniform_of(48), resource);
        },
    );
    refuses("binds 16 bytes, where the layout takes at least 32", || {
        bind_alone(&gpu, uniform_of(32), range(16));
    });
    refuses("binds 32 bytes, where the layout takes at least 64", || {
        let resource = BindingResource::StorageBuffer(&storage);
        bind_alone(&gpu, BindingType::StorageBuffer { size: 64 }, resource);
    });
    for size in [0, 48] {
        refuses(
            &format!("binds {size} bytes of the uniform buffer `uniforms`, which holds 32"),
            || bind_alone(&gpu, uniform_of(16), range(size)),
        );
    }
}

/// Every kind of resource at every kind of binding: each fits its own alone, and wgpu, which sees
/// those that fit, agrees.
#[test]
fn a_resource_fits_the_bindings_of_its_kind_alone() {
    let gpu = gpu();
    let made = "the GPU has memory for it";
    let format = TextureFormat::Rgba8Unorm;
    let uniforms = gpu.create_uniform_buffer("uniforms", &[0; 16]).expect(made);
    let storage = gpu.create_storage_buffer("storage", 16).expect(made);
    let image = gpu
        .create_texture("image", 1, 1, format, &[0; 4])
        .expect(made);
    let cube = gpu
        .create_cube_texture("cube", 1, format, &[&[0; 24]])
        .expect(made);
    let sampler = gpu
        .create_sampler("filters", &SamplerDescriptor::default())
        .expect(made);
    let comparison = gpu
        .create_comparison_sampler("compares", DepthCompare::GreaterEqual, Filter::Linear)
        .expect(made);
    let color = target(&gpu, "color", format);
    let numbers = target(&gpu, "numbers", TextureFormat::Rg32Uint);
    let samples = gpu
        .create_multisampled_render_target("samples", 8, 8, format)
        .expect(made);
    let depth = depth_target(&gpu, "depth");
    let depth_samples = gpu
        .create_multisampled_depth_target("depth of samples", 8, 8)
        .expect(made);

    let uniform_binding = BindingType::UniformBuffer {
        dynamic_offset: false,
        size: 16,
    };
    let storage_binding = BindingType::StorageBuffer { size: 16 };
    let bindings = [
        uniform_binding,
        storage_binding,
        BindingType::Texture,
        BindingType::CubeTexture,
        BindingType::MultisampledTexture,
        BindingType::Sampler,
        BindingType::DepthTexture,
        BindingType::MultisampledDepthTexture,
        BindingType::ComparisonSampler,
    ];
    // Each resource, the one binding that takes it, and what a refusal calls it.
    let resources = [
        (
            BindingResource::UniformBuffer(&uniforms),
            Some(uniform_binding),
            "the uniform buffer `uniforms`",
        ),
        (
            BindingResource::StorageBuffer(&storage),
            Some(storage_binding),
            "the storage buffer `storage`",
        ),
        (
            BindingResource::Texture(&image),
            Some(BindingType::Texture),
            "a two-dimensional texture",
        ),
        (
            BindingResource::Texture(&cube),
            Some(BindingType::CubeTexture),
            "a cube texture",
        ),
        (
            BindingResource::Sampler(&sampler),
            Some(BindingType::Sampler),
            "a sampler that compares nothing",
        ),
        (
            BindingResource::ComparisonSampler(&comparison),
            Some(BindingType::ComparisonSampler),
            "a comparison sampler",
        ),
        (
            BindingResource::RenderTarget(&color),
            Some(BindingType::Texture),
            "the render target `color`, of one sample per pixel",
        ),
        (
            BindingResource::RenderTarget(&numbers),
            None,
            "the render target `numbers`, of integers",
        ),
        (
            BindingResource::RenderTarget(&samples),
            Some(BindingType::MultisampledTexture),
            "the render target `samples`, of several samples per pixel",
        ),
        (
            BindingResource::DepthTarget(&depth),
            Some(BindingType::DepthTexture),
            "the depth target `depth`, of one sample per pixel",
        ),
        (
            BindingResource::DepthTarget(&depth_samples),
            Some(BindingType::MultisampledDepthTexture),
            "the depth target `depth of samples`, of several samples per pixel",
        ),
    ];
    for (resource, taken_by, name) in resources {
        for binding in bindings {
            if taken_by == Some(binding) {
                bind_alone(&gpu, binding, resource);
            } else {
                refuses(&format!("holds {name}, where the layout takes"), || {
                    bind_alone(&gpu, binding, resource);
                });
            }
        }
    }
}

/// The shader of the pipelines that are refused, whose entry points each ask for something.
const PIPELINES: &str = "
struct Passed {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) id: u32,
}

@vertex
fn vs_passes(@location(0) position: vec2<f32>) -> Passed {
    return Passed(vec4<f32>(position, 0.5, 1.0), position, 7u);
}

@vertex
fn vs_reads_integers(@location(0) id: vec2<u32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(id.x), 0.0, 0.0, 1.0);
}

@vertex
fn vs_reads_another(@location(5) position: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(position, 0.0, 1.0);
}

@fragment
fn fs_white() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}

@fragment
fn fs_takes(@location(0) uv: vec2<f32>, @location(1) @interpolate(flat) id: u32)
    -> @location(0) vec4<f32> {
    return vec4<f32>(uv, f32(id), 1.0);
}

@fragment
fn fs_takes_another(@location(4) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(uv, 0.0, 1.0);
}

@fragment
fn fs_takes_more(@location(0) uv: vec3<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(uv, 1.0);
}

@fragment
fn fs_takes_flat(@location(0) @interpolate(flat) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(uv, 0.0, 1.0);
}

@fragment
fn fs_takes_first(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(uv, 0.0, 1.0);
}

@fragment
fn fs_takes_first_and_position(
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
) -> @location(0) vec4<f32> {
    return vec4<f32>(uv, position.xy);
}

@fragment
fn fs_takes_first_and_side(
    @location(0) uv: vec2<f32>,
    @builtin(front_facing) front: bool,
) -> @location(0) vec4<f32> {
    return vec4<f32>(uv, f32(front), 1.0);
}

@fragment
fn fs_takes_all_and_side(
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) id: u32,
    @builtin(front_facing) front: bool,
) -> @location(0) vec4<f32> {
    return vec4<f32>(uv, f32(id), f32(front));
}

@fragment
fn fs_takes_all_position_and_side(
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) id: u32,
    @builtin(front_facing) front: bool,
) -> @location(0) vec4<f32> {
    return vec4<f32>(uv, f32(id), f32(front)) + position;
}

@fragment
fn fs_takes_last(@location(1) @interpolate(flat) id: u32) -> @location(0) vec4<f32> {
    return vec4<f32>(f32(id));
}

@fragment
fn fs_gray() -> @location(0) f32 {
    return 0.5;
}

@fragment
fn fs_number() -> @location(0) vec2<u32> {
    return vec2<u32>(1u, 2u);
}

@fragment
fn fs_depth() -> @builtin(frag_depth) f32 {
    return 0.5;
}

@group(0) @binding(0) var<uniform> values: array<vec4<f32>, 2>;
@group(0) @binding(1) var<storage, read> many: array<vec4<f32>>;

@fragment
fn fs_uniform() -> @location(0) vec4<f32> {
    return values[1];
}

@fragment
fn fs_storage() -> @location(0) vec4<f32> {
    return many[1];
}

";

/// The message with which the pipeline that `change` makes of a valid one is refused.
#[track_caller]
fn refused_pipeline(
    gpu: &Gpu,
    layouts: &[&BindGroupLayout],
    change: impl FnOnce(&mut RenderPipelineDescriptor<'_>, &mut FragmentState<'_>),
) -> String {
    let shader = gpu
        .create_shader_module("pipelines", &package(PIPELINES).expect("it compiles"))
        .expect("the shader compiles");
    let mut descriptor = RenderPipelineDescriptor {
        label: "refused",
        shader: &shader,
        vertex_entry_point: "vs_passes",
        vertex_layout: Some(POSITIONS),
        fragment: None,
        bind_group_layouts: layouts,
        depth: None,
        cull: CullMode::None,
        multisampled: false,
    };
    let mut fragment = FragmentState {
        entry_point: "fs_white",
        target_format: Some(TextureFormat::Rgba8Unorm),
        blend: None,
    };
    descriptor.fragment = Some(fragment);
    gpu.create_render_pipeline(&descriptor)
        .expect("valid before the change");
    change(&mut descriptor, &mut fragment);
    descriptor.fragment = descriptor.fragment.map(|_| fragment);
    let error = gpu
        .create_render_pipeline(&descriptor)
        .expect_err("refused once changed");
    let GfxError::Pipeline { label, message } = error else {
        panic!("another error: {error:?}");
    };
    assert_eq!(label, "refused");
    message
}

#[test]
fn pipelines() {
    let gpu = gpu();
    const fn at(location: u32, offset: u64) -> VertexAttribute {
        VertexAttribute {
            location,
            offset,
            format: VertexFormat::Float32x2,
        }
    }
    fn vertices(
        stride: u64,
        attributes: &'static [VertexAttribute],
    ) -> Option<VertexLayout<'static>> {
        Some(VertexLayout { stride, attributes })
    }
    let check =
        |words: &str,
         change: &dyn Fn(&mut RenderPipelineDescriptor<'_>, &mut FragmentState<'_>)| {
            let message = refused_pipeline(&gpu, &[], change);
            assert!(message.contains(words), "{message}\nshould hold: {words}");
        };

    check(
        "it has no render target and no depth test",
        &|_, fragment| {
            fragment.target_format = None;
        },
    );
    check(
        "it draws into Bc7RgbaUnorm, which stores blocks of texels, which only textures take",
        &|_, fragment| fragment.target_format = Some(TextureFormat::Bc7RgbaUnorm),
    );
    check(
        "it blends its colors into Rg32Uint, which holds integers",
        &|_, fragment| {
            fragment.entry_point = "fs_number";
            fragment.target_format = Some(TextureFormat::Rg32Uint);
            fragment.blend = Some(Blend::Alpha);
        },
    );
    check(
        "it draws several samples per pixel into Rg32Uint, which holds integers",
        &|descriptor, fragment| {
            fragment.entry_point = "fs_number";
            fragment.target_format = Some(TextureFormat::Rg32Uint);
            descriptor.multisampled = true;
        },
    );

    check(
        "its depth bias has a slope scale of NaN, which is not finite",
        &|descriptor, _| {
            let bias = DepthBias {
                constant: 0,
                slope_scale: f32::NAN,
            };
            descriptor.depth = Some(DepthState { bias, ..DEPTH });
        },
    );

    check("its vertices are 10 bytes apart", &|descriptor, _| {
        descriptor.vertex_layout = vertices(10, &[POSITION]);
    });
    check("its vertices are 1048576 bytes apart", &|descriptor, _| {
        descriptor.vertex_layout = vertices(1 << 20, &[POSITION]);
    });
    check(
        "puts the 8 bytes of @location(0) at the byte 4, beyond a vertex of 8 bytes",
        &|descriptor, _| descriptor.vertex_layout = vertices(8, const { &[at(0, 4)] }),
    );
    check(
        "puts @location(0) at the byte 2, which is not a multiple of 4",
        &|descriptor, _| descriptor.vertex_layout = vertices(16, const { &[at(0, 2)] }),
    );
    check(
        "its vertex layout gives @location(0) twice",
        &|descriptor, _| descriptor.vertex_layout = vertices(16, const { &[at(0, 0), at(0, 8)] }),
    );
    check(
        "its vertex layout gives @location(1000), where the device numbers them below",
        &|descriptor, _| {
            descriptor.vertex_layout = vertices(16, const { &[at(0, 0), at(1000, 8)] })
        },
    );

    check(
        "its module has no vertex shader `fs_white`",
        &|descriptor, _| descriptor.vertex_entry_point = "fs_white",
    );
    check(
        "its module has no fragment shader `vs_passes`",
        &|_, fragment| fragment.entry_point = "vs_passes",
    );
    check(
        "its vertex shader `vs_reads_another` reads @location(5), a vec2<f32>, which its vertex \
         layout does not give",
        &|descriptor, _| descriptor.vertex_entry_point = "vs_reads_another",
    );
    check(
        "its vertex shader `vs_reads_integers` reads @location(0) as a vec2<u32>, where its vertex \
         layout gives Float32x2",
        &|descriptor, _| descriptor.vertex_entry_point = "vs_reads_integers",
    );
    check(
        "its fragment shader `fs_takes_another` reads @location(4), a vec2<f32>, which its vertex \
         shader `vs_passes` does not give",
        &|_, fragment| fragment.entry_point = "fs_takes_another",
    );
    check(
        "its fragment shader `fs_takes_more` reads @location(0) as a vec3<f32>, where its vertex \
         shader `vs_passes` gives a vec2<f32>",
        &|_, fragment| fragment.entry_point = "fs_takes_more",
    );
    check(
        "reads @location(0) with another @interpolate than its vertex shader `vs_passes` gives it",
        &|_, fragment| fragment.entry_point = "fs_takes_flat",
    );
    check(
        "its fragment shader `fs_takes_last` reads @location(1) but not @location(0), which its \
         vertex shader `vs_passes` gives before it: it may leave only the last ones",
        &|_, fragment| fragment.entry_point = "fs_takes_last",
    );
    check(
        "its fragment shader `fs_takes_first_and_position` reads @builtin(position) but not \
         @location(1), which its vertex shader `vs_passes` gives before it",
        &|_, fragment| fragment.entry_point = "fs_takes_first_and_position",
    );
    check(
        "its fragment shader `fs_takes_first_and_side` reads a value that the GPU gives but not \
         @location(1), which its vertex shader `vs_passes` gives before it",
        &|_, fragment| fragment.entry_point = "fs_takes_first_and_side",
    );
    check(
        "its fragment shader `fs_takes_all_and_side` reads a value that the GPU gives but not \
         @builtin(position), which its vertex shader `vs_passes` gives before it",
        &|_, fragment| fragment.entry_point = "fs_takes_all_and_side",
    );
    check(
        "its fragment shader `fs_gray` writes a f32 into the render target, where Rgba8Unorm takes \
         a vec4<f32>",
        &|_, fragment| fragment.entry_point = "fs_gray",
    );
    check(
        "writes a vec4<f32> into the render target, where Rg32Uint takes a vec2<u32>",
        &|_, fragment| fragment.target_format = Some(TextureFormat::Rg32Uint),
    );
    check(
        "its fragment shader `fs_depth` writes @builtin(frag_depth), but the pipeline has no depth \
         test",
        &|_, fragment| fragment.entry_point = "fs_depth",
    );
}

#[test]
fn pipelines_whose_layouts_do_not_hold_what_the_shaders_read() {
    let gpu = gpu();
    let holding = |visible_to, uniform: u64, storage: u64| {
        let entry = |binding, ty| BindGroupLayoutEntry {
            binding,
            visible_to,
            ty,
        };
        layout(
            &gpu,
            "held",
            &[
                entry(
                    0,
                    BindingType::UniformBuffer {
                        dynamic_offset: false,
                        size: uniform,
                    },
                ),
                entry(1, BindingType::StorageBuffer { size: storage }),
            ],
        )
    };
    let fragment = ShaderStages::Fragment;
    let check = |layouts: &[&BindGroupLayout], entry_point: &'static str, words: &str| {
        let message = refused_pipeline(&gpu, layouts, |_, fragment| {
            fragment.entry_point = entry_point;
        });
        assert!(message.contains(words), "{message}\nshould hold: {words}");
    };
    check(
        &[],
        "fs_uniform",
        "its fragment shader `fs_uniform` reads `values`, at @group(0) @binding(0), a binding that \
         none of its bind group layouts holds",
    );
    check(
        &[&holding(ShaderStages::Vertex, 32, 16)],
        "fs_uniform",
        "a binding that the layout `held` does not show to it",
    );
    check(
        &[&holding(fragment, 16, 16)],
        "fs_uniform",
        "reads 32 bytes of `values`, at @group(0) @binding(0), a binding where the layout `held` \
         holds 16",
    );
    check(
        &[&holding(fragment, 32, 8)],
        "fs_storage",
        "reads 16 bytes of `many`, at @group(0) @binding(1), a binding where the layout `held` \
         holds 8",
    );
}

/// What the checks must let through: a fragment shader that reads all that it is given, or the first
/// values alone, one that writes depth beside its color, one that writes none, a vertex that is the same for all.
#[test]
fn pipelines_that_fit_are_made() {
    let gpu = gpu();
    let shader = gpu
        .create_shader_module("pipelines", &package(PIPELINES).expect("it compiles"))
        .expect("the shader compiles");
    let make = |entry_point, target_format, depth, stride| {
        gpu.create_render_pipeline(&RenderPipelineDescriptor {
            label: "fits",
            shader: &shader,
            vertex_entry_point: "vs_passes",
            vertex_layout: Some(VertexLayout {
                stride,
                attributes: &[POSITION],
            }),
            fragment: Some(FragmentState {
                entry_point,
                target_format,
                blend: None,
            }),
            bind_group_layouts: &[],
            depth,
            cull: CullMode::None,
            multisampled: false,
        })
        .expect("the pipeline is valid")
    };
    let color = Some(TextureFormat::Rgba8Unorm);
    make("fs_takes", color, None, 8);
    make("fs_takes_first", color, None, 8);
    make("fs_takes_all_position_and_side", color, None, 8);
    make("fs_number", Some(TextureFormat::Rg32Uint), None, 8);
    make("fs_depth", None, Some(DEPTH), 8);
    let same_for_all = make("fs_white", color, None, 0);
    let vertex = gpu
        .create_vertex_buffer("one vertex", &[0; 8])
        .expect("the GPU has memory for it");
    let drawn = target(&gpu, "drawn", TextureFormat::Rgba8Unorm);
    let targets = [ColorTarget::kept(&drawn)];
    gpu.render(&RenderPassDescriptor::new(&targets), |pass| {
        pass.set_pipeline(&same_for_all);
        pass.set_vertex_buffer(0, &vertex);
        pass.draw(0..300);
    });
}
