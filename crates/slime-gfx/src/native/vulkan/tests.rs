//! The engine's own Vulkan on a driver, with the layers that check each call when
//! `SLIME_GPU_VALIDATION=1` turns them on, as `scripts/check.sh` does: a fault then fails the test that
//! makes it.

pub(super) mod failures;
#[cfg(feature = "uwui")]
mod interface;
mod textures;
mod windows;

use std::panic::{AssertUnwindSafe, catch_unwind};

use slime_color::LinearColor;
use slime_shader_compiler::package;

use super::*;
use crate::buffer::BufferKind;
use crate::native::memory::{Limits, Memory};
use crate::{
    AddressMode, BindGroup, BindGroupEntry, BindGroupLayout, BindGroupLayoutEntry, BindingResource,
    BindingType, Blend, ColorTarget, CullMode, DepthBias, DepthCompare, DepthPassDescriptor,
    DepthState, DepthTarget, Filter, FragmentState, GfxError, Gpu, GpuBackend, IndexBuffer,
    PassUse, RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor, RenderTarget,
    SamplerDescriptor, ShaderModule, ShaderStages, StorageBuffer, TextureFormat, UniformBuffer,
    VertexAttribute, VertexBuffer, VertexFormat, VertexLayout,
};

fn own() -> Gpu {
    Gpu::new_by(GpuBackend::Own)
        .expect("a driver of Vulkan 1.3 must be there; CONTRIBUTING.md lists the drivers")
}

fn by_wgpu() -> Gpu {
    Gpu::new_by(GpuBackend::Wgpu)
        .expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers")
}

fn device(gpu: &Gpu) -> &Arc<Device> {
    gpu.way.own()
}

fn shader(gpu: &Gpu, label: &str, wgsl: &str) -> ShaderModule {
    let package = package(wgsl).expect("the shader compiles");
    gpu.create_shader_module(label, &package)
        .expect("the shader is taken")
}

fn target(gpu: &Gpu, label: &str, size: (u32, u32), format: TextureFormat) -> RenderTarget {
    gpu.create_render_target(label, size.0, size.1, format)
        .expect("the GPU has memory for it")
}

/// The texels of `target`, once the GPU has drawn them.
fn texels(gpu: &Gpu, target: &RenderTarget) -> Vec<u8> {
    let reading = gpu
        .read_render_target_later(target)
        .expect("the GPU has memory for them");
    gpu.wait_idle().expect("the GPU finishes");
    let read = reading.try_read(gpu).expect("the wait is over");
    read.expect("the device is not lost")
}

fn storage(gpu: &Gpu, label: &str, values: &[f32]) -> StorageBuffer {
    let bytes = bytes(values);
    let buffer = gpu
        .create_storage_buffer(label, bytes.len() as u64)
        .expect("the GPU has memory for it");
    gpu.write_storage_buffer(&buffer, 0, &bytes);
    buffer
}

fn bytes(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

fn layout(gpu: &Gpu, label: &str, visible_to: ShaderStages, ty: BindingType) -> BindGroupLayout {
    let entry = BindGroupLayoutEntry {
        binding: 0,
        visible_to,
        ty,
    };
    gpu.create_bind_group_layout(label, &[entry])
        .expect("the GPU has memory for it")
}

fn group(gpu: &Gpu, label: &str, layout: &BindGroupLayout, held: BindingResource<'_>) -> BindGroup {
    let entry = BindGroupEntry {
        binding: 0,
        resource: held,
    };
    gpu.create_bind_group(label, layout, &[entry])
        .expect("the GPU has memory for it")
}

/// Two boxes seen twice, side by side: their depths alone first, then their colors over them, then the
/// depths read back as colors.
struct Scene {
    gpu: Gpu,
    vertices: VertexBuffer,
    indices: IndexBuffer,
    /// Where each view lies, in slots that a dynamic offset reaches.
    views: BindGroup,
    slot: u32,
    /// The place and the size of each box.
    boxes: BindGroup,
    depths: RenderPipeline,
    colors: RenderPipeline,
    all_over: RenderPipeline,
    depth: DepthTarget,
    depth_read: BindGroup,
    color: RenderTarget,
    read: RenderTarget,
}

const SCENE: &str = "
struct Box { place: vec4<f32>, size: vec4<f32> }
@group(0) @binding(0) var<uniform> view: mat4x4<f32>;
@group(1) @binding(0) var<storage, read> boxes: array<Box>;

struct Seen {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec3<f32>,
}

@vertex
fn vs_box(@location(0) corner: vec3<f32>, @location(1) uv: vec2<f32>, @builtin(instance_index) index: u32) -> Seen {
    let one = boxes[index];
    var seen: Seen;
    seen.position = view * vec4(one.place.xyz + corner * one.size.xyz, 1.0);
    seen.color = vec3(uv, f32(index));
    return seen;
}

@fragment
fn fs_box(seen: Seen) -> @location(0) vec4<f32> {
    return vec4(seen.color, 1.0);
}
";

const DEPTHS_AS_COLORS: &str = "
@group(0) @binding(0) var depths: texture_depth_2d;

@vertex
fn vs_all(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return vec4(vec2(f32(index & 1u), f32(index >> 1u)) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_all(@builtin(position) at: vec4<f32>) -> @location(0) vec2<u32> {
    return vec2(bitcast<u32>(textureLoad(depths, vec2<i32>(at.xy), 0)), u32(at.y));
}
";

/// The width and the height of each of the two views.
const VIEW: u32 = 64;
const SIZE: (u32, u32) = (2 * VIEW, VIEW);

impl Scene {
    fn new(gpu: Gpu) -> Self {
        let (both, vertex) = (ShaderStages::VertexAndFragment, ShaderStages::Vertex);
        let views_layout = layout(
            &gpu,
            "views",
            both,
            BindingType::UniformBuffer {
                size: 64,
                dynamic_offset: true,
            },
        );
        let boxes_layout = layout(
            &gpu,
            "boxes",
            vertex,
            BindingType::StorageBuffer { size: 32 },
        );
        let depths_layout = layout(
            &gpu,
            "depths",
            ShaderStages::Fragment,
            BindingType::DepthTexture,
        );
        let scene = shader(&gpu, "scene", SCENE);
        let depths_as_colors = shader(&gpu, "depths as colors", DEPTHS_AS_COLORS);
        let boxes = |label, fragment, depth, cull| {
            let descriptor = RenderPipelineDescriptor {
                label,
                shader: &scene,
                vertex_entry_point: "vs_box",
                vertex_layout: Some(VertexLayout {
                    stride: 20,
                    attributes: &[
                        VertexAttribute {
                            location: 1,
                            offset: 12,
                            format: VertexFormat::Float32x2,
                        },
                        VertexAttribute {
                            location: 0,
                            offset: 0,
                            format: VertexFormat::Float32x3,
                        },
                    ],
                }),
                fragment,
                bind_group_layouts: &[&views_layout, &boxes_layout],
                depth: Some(depth),
                cull,
                multisampled: false,
            };
            gpu.create_render_pipeline(&descriptor)
                .expect("the pipeline is valid")
        };
        let written = DepthState {
            write: true,
            compare: DepthCompare::Greater,
            bias: DepthBias {
                constant: -32,
                slope_scale: -1.5,
            },
        };
        let depths = boxes("depths", None, written, CullMode::Front);
        let over = DepthState {
            write: false,
            compare: DepthCompare::GreaterEqual,
            bias: DepthBias::default(),
        };
        let colored = FragmentState {
            entry_point: "fs_box",
            target_format: Some(TextureFormat::Rgba8UnormSrgb),
            blend: None,
        };
        let colors = boxes("colors", Some(colored), over, CullMode::Back);
        let all_over = gpu
            .create_render_pipeline(&RenderPipelineDescriptor {
                label: "depths as colors",
                shader: &depths_as_colors,
                vertex_entry_point: "vs_all",
                vertex_layout: None,
                fragment: Some(FragmentState {
                    entry_point: "fs_all",
                    target_format: Some(TextureFormat::Rg32Uint),
                    blend: None,
                }),
                bind_group_layouts: &[&depths_layout],
                depth: None,
                cull: CullMode::None,
                multisampled: false,
            })
            .expect("the pipeline is valid");
        let depth = gpu
            .create_depth_target("depths", SIZE.0, SIZE.1)
            .expect("the GPU has memory for it");
        let (vertices, indices) = cube(&gpu);
        let (views, slot) = views(&gpu);
        let views = group(
            &gpu,
            "views",
            &views_layout,
            BindingResource::UniformBufferRange {
                buffer: &views,
                size: 64,
            },
        );
        // The first is not drawn: the instances start at the second.
        let boxes = storage(
            &gpu,
            "boxes",
            &[
                [9.0, 9.0, 9.0, 0.0, 9.0, 9.0, 9.0, 0.0],
                [-0.2, 0.1, 0.5, 0.0, 0.8, 0.7, 0.4, 0.0],
                [0.3, -0.2, 0.4, 0.0, 0.6, 1.1, 0.5, 0.0],
            ]
            .concat(),
        );
        let boxes = group(
            &gpu,
            "boxes",
            &boxes_layout,
            BindingResource::StorageBuffer(&boxes),
        );
        Self {
            depth_read: group(
                &gpu,
                "depths",
                &depths_layout,
                BindingResource::DepthTarget(&depth),
            ),
            color: target(&gpu, "colors", SIZE, TextureFormat::Rgba8UnormSrgb),
            read: target(&gpu, "depths as colors", SIZE, TextureFormat::Rg32Uint),
            vertices,
            indices,
            views,
            slot,
            boxes,
            depths,
            colors,
            all_over,
            depth,
            gpu,
        }
    }

    /// Draws it all, in one submission, and gives the colors, then the depths.
    fn draw(&self) -> (Vec<u8>, Vec<u8>) {
        self.gpu.submit("scene", |commands| {
            commands.render_depth(&DepthPassDescriptor::new(&self.depth), |pass| {
                pass.set_pipeline(&self.depths);
                self.boxes(pass);
            });
            // Cleared first, by a pass that draws nothing, since a pass that clears colors clears depths.
            let cleared = [ColorTarget::cleared(
                &self.color,
                LinearColor::rgb(0.1, 0.2, 0.3),
            )];
            commands.render(&RenderPassDescriptor::new(&cleared), |_| {});
            let kept = [ColorTarget::kept(&self.color)];
            let over = RenderPassDescriptor::new(&kept).with_depth(&self.depth);
            commands.render(&over, |pass| {
                pass.debug_group("boxes", |pass| {
                    pass.set_pipeline(&self.colors);
                    self.boxes(pass);
                });
            });
            let read = [ColorTarget::cleared(&self.read, LinearColor::BLACK)];
            let uses = [PassUse::SampledDepth(&self.depth)];
            let read = RenderPassDescriptor::new(&read).with_uses(&uses);
            commands.render(&read, |pass| {
                pass.set_pipeline(&self.all_over);
                pass.set_bind_group(0, &self.depth_read, &[]);
                pass.draw(0..3);
            });
        });
        (
            texels(&self.gpu, &self.color),
            texels(&self.gpu, &self.read),
        )
    }

    /// Draws the boxes in each view.
    fn boxes(&self, pass: &mut crate::RenderPass<'_>) {
        pass.set_vertex_buffer(0, &self.vertices);
        pass.set_index_buffer(&self.indices);
        pass.set_bind_group(1, &self.boxes, &[]);
        for view in 0..2 {
            pass.set_viewport(view * VIEW, 0, VIEW, VIEW);
            pass.set_bind_group(0, &self.views, &[view * self.slot]);
            // The vertices start at the second eight.
            pass.draw_indexed(0..36, 8, 1..3);
        }
    }
}

/// A cube of side 1, its corners after eight others that are far away.
fn cube(gpu: &Gpu) -> (VertexBuffer, IndexBuffer) {
    let mut corners = vec![50.0_f32; 40];
    for corner in 0..8_u8 {
        let side = |bit: u8| f32::from((corner >> bit) & 1);
        corners.extend([side(0) - 0.5, side(1) - 0.5, side(2) - 0.5]);
        corners.extend([side(0), side(1)]);
    }
    let faces = [
        [0, 2, 1, 1, 2, 3],
        [4, 5, 6, 6, 5, 7],
        [0, 1, 4, 4, 1, 5],
        [2, 6, 3, 3, 6, 7],
        [0, 4, 2, 2, 4, 6],
        [1, 3, 5, 5, 3, 7],
    ];
    let vertices = gpu.create_vertex_buffer("cube", &bytes(&corners));
    let indices = gpu.create_index_buffer("cube", &faces.concat());
    (
        vertices.expect("the GPU has memory for it"),
        indices.expect("the GPU has memory for it"),
    )
}

/// Two views, one of them turned, each in a slot as long as what the second gives.
fn views(gpu: &Gpu) -> (UniformBuffer, u32) {
    let (sin, cos) = 0.6_f32.sin_cos();
    let straight = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.1, 0.1, 0.5, 0.0],
        [0.0, 0.0, 0.2, 1.0],
    ];
    let turned = [
        [cos, sin, 0.1, 0.0],
        [-sin, cos, 0.2, 0.1],
        [0.0, 0.3, 0.5, 0.0],
        [0.0, 0.0, 0.2, 1.1],
    ];
    let slot = 64_usize.next_multiple_of(gpu.uniform_offset_alignment());
    let mut contents = bytes(&straight.concat());
    contents.resize(slot, 0);
    contents.extend(bytes(&turned.concat()));
    let views = gpu.create_uniform_buffer("views", &contents);
    (views.expect("the GPU has memory for it"), slot as u32)
}

/// Vertices, indices, instances, dynamic offsets, viewports, depths tested, biased and read, faces culled,
/// colors cleared and kept: bit for bit what wgpu draws on the same driver.
#[test]
fn a_scene_is_drawn_as_by_wgpu() {
    let (ours, theirs) = (Scene::new(own()), Scene::new(by_wgpu()));
    let ((color, depth), (wanted_color, wanted_depth)) = (ours.draw(), theirs.draw());
    let differ = |ours: &[u8], theirs: &[u8]| {
        assert_eq!(ours.len(), theirs.len());
        ours.iter().zip(theirs).filter(|(a, b)| a != b).count()
    };
    assert_eq!(differ(&depth, &wanted_depth), 0, "bytes of depths differ");
    assert_eq!(differ(&color, &wanted_color), 0, "bytes of colors differ");
    // It is no empty image: both boxes are there, and what is behind them.
    let first = |texel: &&[u8]| texel[..4] != color[..4];
    let drawn = color.chunks(4).filter(first).count();
    assert!((1000..6000).contains(&drawn), "{drawn} pixels are drawn");
    let far = depth.chunks(8).filter(|texel| texel[..4] == [0; 4]).count();
    assert!((1000..7192).contains(&far), "{far} pixels are far");
}

/// A pass that adds nothing to what it finds, so that what it finds shows.
#[test]
fn what_nothing_wrote_is_zeros() {
    let gpu = own();
    // Memory used before, so that it is not the driver's own zeros that show.
    let size = (64, 64);
    let format = TextureFormat::Rgba8Unorm;
    for _ in 0..2 {
        let filled = target(&gpu, "filled", size, format);
        let targets = [ColorTarget::cleared(&filled, LinearColor::WHITE)];
        gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
        assert!(texels(&gpu, &filled).iter().all(|&byte| byte == 255));
    }
    let untouched = target(&gpu, "untouched", size, format);
    assert!(texels(&gpu, &untouched).iter().all(|&byte| byte == 0));
    let kept = target(&gpu, "kept", size, format);
    let targets = [ColorTarget::kept(&kept)];
    gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
    assert!(texels(&gpu, &kept).iter().all(|&byte| byte == 0));
}

/// Fills a target with what a storage buffer holds at its start.
const FILL: &str = "
struct Values { color: vec4<f32>, rest: array<vec4<f32>> }
@group(0) @binding(0) var<storage, read> values: Values;

@vertex
fn vs_all(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return vec4(vec2(f32(index & 1u), f32(index >> 1u)) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_color() -> @location(0) vec4<f32> {
    return values.color;
}

@fragment
fn fs_last() -> @location(0) vec4<f32> {
    return values.rest[arrayLength(&values.rest) - 1u];
}

@fragment
fn fs_beyond() -> @location(0) vec4<f32> {
    return values.color + values.rest[arrayLength(&values.rest) + 3u];
}
";

/// What fills targets of a pixel or more from storage buffers.
struct Fill {
    layout: BindGroupLayout,
    color: RenderPipeline,
    last: RenderPipeline,
    beyond: RenderPipeline,
}

impl Fill {
    fn new(gpu: &Gpu) -> Self {
        let ty = BindingType::StorageBuffer { size: 32 };
        let layout = layout(gpu, "values", ShaderStages::Fragment, ty);
        let shader = shader(gpu, "fill", FILL);
        let pipeline = |entry_point| {
            gpu.create_render_pipeline(&RenderPipelineDescriptor {
                label: entry_point,
                shader: &shader,
                vertex_entry_point: "vs_all",
                vertex_layout: None,
                fragment: Some(FragmentState {
                    entry_point,
                    target_format: Some(TextureFormat::Rgba8Unorm),
                    blend: None,
                }),
                bind_group_layouts: &[&layout],
                depth: None,
                cull: CullMode::None,
                multisampled: false,
            })
            .expect("the pipeline is valid")
        };
        let (color, last) = (pipeline("fs_color"), pipeline("fs_last"));
        let beyond = pipeline("fs_beyond");
        Self {
            layout,
            color,
            last,
            beyond,
        }
    }

    fn group(&self, gpu: &Gpu, values: &StorageBuffer) -> BindGroup {
        group(
            gpu,
            "values",
            &self.layout,
            BindingResource::StorageBuffer(values),
        )
    }

    /// Draws `values` over `into` by `pipeline`.
    fn draw(gpu: &Gpu, pipeline: &RenderPipeline, values: &BindGroup, into: &RenderTarget) {
        let targets = [ColorTarget::kept(into)];
        gpu.render(&RenderPassDescriptor::new(&targets), |pass| {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, values, &[]);
            pass.draw(0..3);
        });
    }
}

fn pixel(gpu: &Gpu) -> RenderTarget {
    target(gpu, "pixel", (1, 1), TextureFormat::Rgba8Unorm)
}

/// A write reaches the passes submitted after it, and none before, whether it waits or not.
#[test]
fn writes_take_their_place_among_the_submissions() {
    let gpu = own();
    let fill = Fill::new(&gpu);
    let values = gpu
        .create_storage_buffer("values", 32)
        .expect("the GPU has memory for it");
    let held = fill.group(&gpu, &values);
    let targets: Vec<_> = (0..40).map(|_| pixel(&gpu)).collect();
    for (index, target) in targets.iter().enumerate() {
        if index > 0 {
            // The second write of the two is the one that counts.
            gpu.write_storage_buffer(&values, 0, &bytes(&[1.0; 4]));
            let red = index as f32 / 255.0;
            gpu.write_storage_buffer(&values, 0, &bytes(&[red, 0.0, 1.0]));
        }
        Fill::draw(&gpu, &fill.color, &held, target);
    }
    // Nothing was written yet at the first.
    assert_eq!(texels(&gpu, &targets[0]), [0; 4]);
    for (index, target) in targets.iter().enumerate().skip(1) {
        assert_eq!(texels(&gpu, target), [index as u8, 0, 255, 255], "{index}");
    }
}

/// The GPU keeps to a buffer, as `robustBufferAccess2` promises: beyond it are zeros, though the memory there
/// holds something else.
#[test]
fn what_lies_beyond_a_buffer_is_zeros() {
    let gpu = own();
    let fill = Fill::new(&gpu);
    let red = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let values = storage(&gpu, "values", &red);
    let _after = storage(&gpu, "after", &[1.0; 1024]);
    let into = pixel(&gpu);
    Fill::draw(&gpu, &fill.beyond, &fill.group(&gpu, &values), &into);
    assert_eq!(texels(&gpu, &into), [255, 0, 0, 255]);
}

/// Contents larger than what the writes share, to their last bytes, at a creation and after.
#[test]
fn large_contents_arrive_whole() {
    let gpu = own();
    let fill = Fill::new(&gpu);
    let into = pixel(&gpu);
    let last_of = |values: &StorageBuffer| {
        Fill::draw(&gpu, &fill.last, &fill.group(&gpu, values), &into);
        texels(&gpu, &into)
    };
    let mut contents = vec![0.0; 3 << 18];
    let end = contents.len() - 4;
    contents[end..].copy_from_slice(&[0.0, 1.0, 0.0, 1.0]);
    let values = storage(&gpu, "large", &contents);
    assert_eq!(last_of(&values), [0, 255, 0, 255]);
    gpu.write_storage_buffer(&values, 4 * end as u64, &bytes(&[1.0, 0.0]));
    assert_eq!(last_of(&values), [255, 0, 0, 255]);

    // As a creation fills it, by a way of its own past a megabyte: seen by what it draws.
    let mut corners = vec![9.0_f32; 3 << 18];
    let start = corners.len() / 3 - 3;
    let last = [-1.0, -1.0, 0.0, 3.0, -1.0, 0.0, -1.0, 3.0, 0.0];
    corners[3 * start..].copy_from_slice(&last);
    let corners = gpu
        .create_vertex_buffer("large", &bytes(&corners))
        .expect("the GPU has memory for it");
    let first = start as u32;
    assert_eq!(drawn_white(&gpu, &corners, first..first + 3), [255; 4]);
}

/// A pixel over which the vertices `drawn` of `corners`, three floats each, are drawn in white.
fn drawn_white(gpu: &Gpu, corners: &VertexBuffer, drawn: std::ops::Range<u32>) -> Vec<u8> {
    let white = "
        @vertex fn vs(@location(0) at: vec3<f32>) -> @builtin(position) vec4<f32> { return vec4(at, 1.0); }
        @fragment fn fs() -> @location(0) vec4<f32> { return vec4(1.0); }";
    let pipeline = gpu
        .create_render_pipeline(&RenderPipelineDescriptor {
            label: "white",
            shader: &shader(gpu, "white", white),
            vertex_entry_point: "vs",
            vertex_layout: Some(VertexLayout {
                stride: 12,
                attributes: &[VertexAttribute {
                    location: 0,
                    offset: 0,
                    format: VertexFormat::Float32x3,
                }],
            }),
            fragment: Some(FragmentState {
                entry_point: "fs",
                target_format: Some(TextureFormat::Rgba8Unorm),
                blend: None,
            }),
            bind_group_layouts: &[],
            depth: None,
            cull: CullMode::None,
            multisampled: false,
        })
        .expect("the pipeline is valid");
    let into = pixel(gpu);
    let targets = [ColorTarget::cleared(&into, LinearColor::BLACK)];
    gpu.render(&RenderPassDescriptor::new(&targets), |pass| {
        pass.set_pipeline(&pipeline);
        pass.set_vertex_buffer(0, corners);
        pass.draw(drawn);
    });
    texels(gpu, &into)
}

/// A pipeline of `shader` that draws whole pixels by `vs` and `entry_point`, from groups of `layouts`.
fn reading(
    gpu: &Gpu,
    shader: &ShaderModule,
    entry_point: &str,
    layouts: &[&BindGroupLayout],
) -> RenderPipeline {
    gpu.create_render_pipeline(&RenderPipelineDescriptor {
        label: entry_point,
        shader,
        vertex_entry_point: "vs",
        vertex_layout: None,
        fragment: Some(FragmentState {
            entry_point,
            target_format: Some(TextureFormat::Rgba8Unorm),
            blend: None,
        }),
        bind_group_layouts: layouts,
        depth: None,
        cull: CullMode::None,
        multisampled: false,
    })
    .expect("the pipeline is valid")
}

/// A group stays set as pipelines change, and one set before any pipeline serves the first: the engine
/// binds it again where Vulkan lets it go.
#[test]
fn groups_stay_set_across_pipelines() {
    let gpu = own();
    let entry = |binding| BindGroupLayoutEntry {
        binding,
        visible_to: ShaderStages::Fragment,
        ty: BindingType::StorageBuffer { size: 16 },
    };
    let one = gpu.create_bind_group_layout("one", &[entry(0)]);
    let two = gpu.create_bind_group_layout("two", &[entry(0), entry(1)]);
    let (one, two) = (one.expect("it is made"), two.expect("it is made"));
    let wgsl = "
        @group(0) @binding(0) var<storage, read> a: array<vec4<f32>>;
        @group(1) @binding(0) var<storage, read> b: array<vec4<f32>>;
        @group(0) @binding(1) var<storage, read> c: array<vec4<f32>>;
        @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
            return vec4(vec2(f32(i & 1u), f32(i >> 1u)) * 4.0 - 1.0, 0.0, 1.0);
        }
        @fragment fn fs_sum() -> @location(0) vec4<f32> { return a[0] + b[0]; }
        @fragment fn fs_other() -> @location(0) vec4<f32> { return c[0] + b[0]; }";
    let shader = shader(&gpu, "groups", wgsl);
    let pipeline =
        |entry_point, layouts: &[&BindGroupLayout]| reading(&gpu, &shader, entry_point, layouts);
    let sum = pipeline("fs_sum", &[&one, &one]);
    let other = pipeline("fs_other", &[&two, &one]);
    let red = storage(&gpu, "red", &[1.0, 0.0, 0.0, 0.0]);
    let green = storage(&gpu, "green", &[0.0, 1.0, 0.0, 0.0]);
    let blue = storage(&gpu, "blue", &[0.0, 0.0, 1.0, 0.0]);
    let (red_group, blue_group) = (
        group(&gpu, "red", &one, BindingResource::StorageBuffer(&red)),
        group(&gpu, "blue", &one, BindingResource::StorageBuffer(&blue)),
    );
    let both = [(0, &red), (1, &green)].map(|(binding, buffer)| BindGroupEntry {
        binding,
        resource: BindingResource::StorageBuffer(buffer),
    });
    let green_group = gpu
        .create_bind_group("green", &two, &both)
        .expect("the GPU has memory for it");

    let into = target(&gpu, "three pixels", (3, 1), TextureFormat::Rgba8Unorm);
    let targets = [ColorTarget::cleared(&into, LinearColor::BLACK)];
    gpu.render(&RenderPassDescriptor::new(&targets), |pass| {
        pass.set_bind_group(1, &blue_group, &[]);
        pass.set_bind_group(0, &red_group, &[]);
        pass.set_pipeline(&sum);
        pass.set_viewport(0, 0, 1, 1);
        pass.draw(0..3);
        // The group 1 is not set again, though the layout of the group 0 changes.
        pass.set_pipeline(&other);
        pass.set_bind_group(0, &green_group, &[]);
        pass.set_viewport(1, 0, 1, 1);
        pass.draw(0..3);
        pass.set_bind_group(0, &red_group, &[]);
        pass.set_pipeline(&sum);
        pass.set_viewport(2, 0, 1, 1);
        pass.draw(0..3);
    });
    let (magenta, cyan) = ([255, 0, 255, 0], [0, 255, 255, 0]);
    assert_eq!(texels(&gpu, &into), [magenta, cyan, magenta].concat());
}

/// A layout without bindings keeps the numbers of the groups after it: what is set there is not the
/// pipeline's, and stays for the next.
#[test]
fn a_group_set_where_a_pipeline_reads_nothing_waits_for_another() {
    let gpu = own();
    let ty = BindingType::StorageBuffer { size: 16 };
    let one = layout(&gpu, "one", ShaderStages::Fragment, ty);
    let nothing = gpu.create_bind_group_layout("nothing", &[]);
    let nothing = nothing.expect("it is made");
    let wgsl = "
        @group(0) @binding(0) var<storage, read> a: array<vec4<f32>>;
        @group(1) @binding(0) var<storage, read> b: array<vec4<f32>>;
        @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
            return vec4(vec2(f32(i & 1u), f32(i >> 1u)) * 4.0 - 1.0, 0.0, 1.0);
        }
        @fragment fn fs_sum() -> @location(0) vec4<f32> { return a[0] + b[0]; }
        @fragment fn fs_second() -> @location(0) vec4<f32> { return b[0]; }";
    let shader = shader(&gpu, "groups", wgsl);
    let sum = reading(&gpu, &shader, "fs_sum", &[&one, &one]);
    let second = reading(&gpu, &shader, "fs_second", &[&nothing, &one]);
    let [red, green, blue] = [
        ("red", [1.0, 0.0, 0.0, 0.0]),
        ("green", [0.0, 1.0, 0.0, 0.0]),
        ("blue", [0.0, 0.0, 1.0, 0.0]),
    ]
    .map(|(label, color)| {
        let values = storage(&gpu, label, &color);
        group(&gpu, label, &one, BindingResource::StorageBuffer(&values))
    });

    let into = target(&gpu, "four pixels", (4, 1), TextureFormat::Rgba8Unorm);
    let targets = [ColorTarget::cleared(&into, LinearColor::BLACK)];
    gpu.render(&RenderPassDescriptor::new(&targets), |pass| {
        pass.set_bind_group(0, &red, &[]);
        pass.set_bind_group(1, &blue, &[]);
        for (x, pipeline) in [(0, &sum), (1, &second), (2, &sum)] {
            pass.set_pipeline(pipeline);
            pass.set_viewport(x, 0, 1, 1);
            pass.draw(0..3);
        }
        // Set while the pipeline reads nothing there, and drawn by the next.
        pass.set_pipeline(&second);
        pass.set_bind_group(0, &green, &[]);
        pass.set_viewport(1, 0, 1, 1);
        pass.draw(0..3);
        pass.set_pipeline(&sum);
        pass.set_viewport(3, 0, 1, 1);
        pass.draw(0..3);
    });
    let (magenta, blue, cyan) = ([255, 0, 255, 0], [0, 0, 255, 0], [0, 255, 255, 0]);
    assert_eq!(texels(&gpu, &into), [magenta, blue, magenta, cyan].concat());
}

/// Each format of a target holds the same bytes both ways, those of integers included.
#[test]
fn each_format_is_cleared_as_by_wgpu() {
    let ways = [by_wgpu(), own()];
    for format in [
        TextureFormat::Rgba8UnormSrgb,
        TextureFormat::Bgra8UnormSrgb,
        TextureFormat::Bgra8Unorm,
        TextureFormat::Rgba8Unorm,
        TextureFormat::Rgba16Float,
        TextureFormat::Rg32Uint,
    ] {
        let clear = if format.is_integer() {
            LinearColor::rgb(3.0, 70_000.0, 0.0)
        } else {
            LinearColor::rgb(1.0, 0.25, 0.0)
        };
        let [by_wgpu, own] = ways.each_ref().map(|gpu| {
            let into = target(gpu, "cleared", (1, 1), format);
            let targets = [ColorTarget::cleared(&into, clear)];
            gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
            texels(gpu, &into)
        });
        assert_eq!(own, by_wgpu, "{format:?}");
    }
}

/// A game asks for the same few samplers again and again, where a driver may allow 4,000.
#[test]
fn a_sampler_is_made_once_for_each_description() {
    let gpu = own();
    let made = |label, descriptor: SamplerDescriptor| {
        let sampler = gpu.create_sampler(label, &descriptor);
        sampler.expect("the GPU has memory for it").sampler.own().0
    };
    let compared = |compare, filter| {
        let sampler = gpu.create_comparison_sampler("compared", compare, filter);
        sampler.expect("the GPU has memory for it").sampler.own().0
    };
    let plain = SamplerDescriptor::default();
    let repeated = SamplerDescriptor {
        address_v: AddressMode::MirrorRepeat,
        ..plain
    };
    assert_ne!(plain, repeated);
    let first = made("first", plain);
    assert_eq!(made("another name", plain), first);
    let others = [
        first,
        made("repeated", repeated),
        compared(DepthCompare::Greater, Filter::Linear),
        compared(DepthCompare::Greater, Filter::Nearest),
        compared(DepthCompare::Always, Filter::Linear),
    ];
    for (index, sampler) in others.iter().enumerate() {
        assert!(!others[..index].contains(sampler), "{index}: shared");
    }
}

/// An image destroyed is forgotten: its name may come back for another.
#[test]
fn images_destroyed_are_no_longer_followed() {
    let gpu = own();
    let before = device(&gpu).submissions.followed();
    for _ in 0..3 {
        let into = pixel(&gpu);
        let targets = [ColorTarget::cleared(&into, LinearColor::WHITE)];
        gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
    }
    gpu.wait_idle().expect("the GPU finishes");
    assert_eq!(device(&gpu).submissions.followed(), before);
}

/// Many writes are submitted before the program submits anything: their memory would otherwise have no
/// bound.
#[test]
fn many_writes_do_not_wait_for_a_submission() {
    let gpu = own();
    let contents = vec![0; 1 << 20];
    let buffer = gpu
        .create_storage_buffer("written", contents.len() as u64)
        .expect("the GPU has memory for it");
    let before = device(&gpu).submissions.last();
    for _ in 0..16 {
        gpu.write_storage_buffer(&buffer, 0, &contents);
    }
    assert!(device(&gpu).submissions.last() > before);
}

/// A buffer beyond the device's largest is refused as memory that lacks, as a chunk rounded up may be.
#[test]
fn no_buffer_is_larger_than_the_device_makes() {
    let gpu = own();
    let device = device(&gpu);
    let kind = BufferKind::Storage;
    let made = device.create_buffer("too large", device.largest_buffer + 1, kind);
    assert!(matches!(made, Err(crate::native::Failure::OutOfMemory)));
    gpu.check().expect("a creation refused loses nothing");
}

/// What a pass uses may be dropped as soon as the pass has it.
#[test]
fn objects_dropped_while_they_are_recorded_are_drawn() {
    let gpu = own();
    let into = pixel(&gpu);
    gpu.submit("dropped", |commands| {
        let targets = [ColorTarget::cleared(&into, LinearColor::BLACK)];
        commands.render(&RenderPassDescriptor::new(&targets), |pass| {
            let fill = Fill::new(&gpu);
            let values = storage(&gpu, "values", &[1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
            let held = fill.group(&gpu, &values);
            pass.set_pipeline(&fill.color);
            pass.set_bind_group(0, &held, &[]);
            pass.draw(0..3);
            drop((fill, values, held));
            // Work of its own, and a wait for it, while the pass is recorded.
            let other = pixel(&gpu);
            assert_eq!(texels(&gpu, &other), [0; 4]);
        });
    });
    assert_eq!(texels(&gpu, &into), [255, 255, 0, 255]);
}

/// A group keeps what it holds, whose handles may all go.
#[test]
fn a_group_keeps_what_it_holds() {
    let gpu = own();
    let fill = Fill::new(&gpu);
    let values = storage(&gpu, "values", &[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
    let held = fill.group(&gpu, &values);
    drop(values);
    gpu.wait_idle().expect("the GPU finishes");
    // Would take its memory.
    let _other = storage(&gpu, "other", &[1.0; 8]);
    let into = pixel(&gpu);
    Fill::draw(&gpu, &fill.color, &held, &into);
    assert_eq!(texels(&gpu, &into), [0, 0, 255, 255]);
}

/// Threads that share a device create, write, draw, read and drop at once.
#[test]
fn threads_share_a_device() {
    let gpu = own();
    std::thread::scope(|scope| {
        for thread in 0..4_u8 {
            let gpu = gpu.clone();
            scope.spawn(move || {
                let fill = Fill::new(&gpu);
                for round in 0..25_u8 {
                    let color = [thread, round, 200, 255];
                    let mut values = color.map(|byte| f32::from(byte) / 255.0).to_vec();
                    values.resize(if round % 8 == 0 { 1 << 19 } else { 8 }, 0.0);
                    let values = storage(&gpu, "values", &values);
                    let into = pixel(&gpu);
                    Fill::draw(&gpu, &fill.color, &fill.group(&gpu, &values), &into);
                    drop(values);
                    assert_eq!(texels(&gpu, &into), color);
                }
            });
        }
    });
}

/// The memory of what was dropped is waited for before a creation fails for lack of it.
#[test]
fn memory_that_lacks_is_waited_for() {
    let gpu = own();
    let device = device(&gpu);
    // The blocks of one target and of one readback, or of a second target.
    *lock_memory(device) = Memory::new(Limits::of_device(1 << 30, 2));
    let size = (256, 256);
    let format = TextureFormat::Rgba8Unorm;
    for _ in 0..4 {
        let drawn = target(&gpu, "drawn", size, format);
        let targets = [ColorTarget::cleared(&drawn, LinearColor::WHITE)];
        gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
        let read = texels(&gpu, &drawn);
        assert!(read.iter().all(|&byte| byte == 255));
    }
    let held = [
        target(&gpu, "held", size, format),
        target(&gpu, "held", size, format),
    ];
    let refused = gpu.create_render_target("one too many", size.0, size.1, format);
    assert!(
        matches!(refused, Err(GfxError::OutOfMemory { .. })),
        "{refused:?}"
    );
    gpu.check().expect("a creation refused loses nothing");
    drop(held);
    let _ = target(&gpu, "again", size, format);
}

fn lock_memory(device: &Device) -> std::sync::MutexGuard<'_, Memory<memory::Block>> {
    device.memory.lock().expect("no test failed under it")
}

/// Each use of a lost device says so, and all that it made is still given back: the layers find what is
/// left as the device closes.
#[test]
fn a_lost_device_says_so_and_gives_all_back() {
    let scene = Scene::new(own());
    let gpu = scene.gpu.clone();
    let _ = scene.draw();
    let reading = gpu
        .read_render_target_later(&scene.color)
        .expect("the device is not lost yet");
    gpu.lose();
    let is_lost = |result: Result<(), GfxError>| {
        assert!(
            matches!(result, Err(GfxError::DeviceLost { .. })),
            "{result:?}"
        );
    };
    is_lost(gpu.check());
    is_lost(gpu.wait_idle());
    is_lost(reading.try_read(&gpu).expect("it is over").map(|_| ()));
    is_lost(gpu.read_render_target_later(&scene.color).map(|_| ()));
    is_lost(gpu.create_storage_buffer("late", 16).map(|_| ()));
    is_lost(
        gpu.create_render_target("late", 1, 1, TextureFormat::Rgba8Unorm)
            .map(|_| ()),
    );
    is_lost(gpu.create_vertex_buffer("late", &[0; 16]).map(|_| ()));
    gpu.submit("late", |_| panic!("nothing can be recorded"));
}

/// Names of 0 to 200 characters, with a zero or none, are taken, and so are more groups than a pool holds.
#[test]
fn many_groups_of_any_name() {
    let gpu = own();
    let fill = Fill::new(&gpu);
    let into = pixel(&gpu);
    let mut held = Vec::new();
    for index in 0..200_u8 {
        let red = f32::from(index) / 255.0;
        let values = storage(
            &gpu,
            "values\0hidden",
            &[red, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        );
        let label = "é".repeat(index.into());
        held.push(group(
            &gpu,
            &label,
            &fill.layout,
            BindingResource::StorageBuffer(&values),
        ));
        if index % 3 == 0 {
            held.swap_remove(0);
        }
    }
    Fill::draw(&gpu, &fill.color, held.last().expect("it is kept"), &into);
    assert_eq!(texels(&gpu, &into), [199, 0, 0, 255]);

    // Given back, their places serve again, and the pools left empty go.
    drop(held);
    gpu.wait_idle().expect("the GPU finishes");
    let pools = || device::lock(&device(&gpu).descriptors).pools();
    assert_eq!(pools(), 1);
    let values = storage(&gpu, "values", &[0.0; 8]);
    for _ in 0..200 {
        let _ = fill.group(&gpu, &values);
        gpu.wait_idle().expect("the GPU finishes");
    }
    assert_eq!(pools(), 1);
}

/// Asked again and again without a wait, the texels come once the GPU has copied them, never before.
#[test]
fn texels_come_once_they_are_copied() {
    let gpu = own();
    let large = target(&gpu, "large", (2048, 2048), TextureFormat::Rgba8Unorm);
    for color in [LinearColor::WHITE, LinearColor::BLACK] {
        let targets = [ColorTarget::cleared(&large, color)];
        gpu.render(&RenderPassDescriptor::new(&targets), |_| {});
        let reading = gpu
            .read_render_target_later(&large)
            .expect("the GPU has memory for them");
        let read = loop {
            match reading.try_read(&gpu) {
                Some(read) => break read.expect("the device is not lost"),
                None => std::thread::yield_now(),
            }
        };
        let expected = [color.r, color.g, color.b, 1.0].map(|value| (value * 255.0) as u8);
        assert!(read.as_chunks().0.iter().all(|texel| *texel == expected));
    }
}

/// The proof that the other tests of this file would see a fault: two writes of the same bytes with no
/// barrier between them, which the engine's own ways never leave out.
#[test]
#[expect(unsafe_code, reason = "a fault made on purpose")]
fn a_barrier_left_out_is_seen() {
    if std::env::var(instance::VALIDATION_ENV_VAR).as_deref() != Ok("1") {
        eprintln!("not run: SLIME_GPU_VALIDATION=1 turns on the layers that see it");
        return;
    }
    let gpu = own();
    let device = device(&gpu);
    let usage = vk::BufferUsageFlags::TRANSFER_DST;
    let buffer = device
        .create_buffer_for("raced", 64, usage, memory::Purpose::Gpu)
        .expect("the GPU has memory for it");
    let mut commands = Commands::begin(device, "a race").expect("the device is not lost");
    let into = commands.uses(&[]);
    for value in 0..2 {
        // SAFETY: the race is between two writes of a buffer that nothing reads.
        unsafe {
            device
                .raw
                .cmd_fill_buffer(into, buffer.raw, 0, vk::WHOLE_SIZE, value);
        }
    }
    commands.finish().expect("the driver takes it all the same");
    // Told each time: a thread that goes on after a panic does not keep it from the test.
    for _ in 0..2 {
        let panic = catch_unwind(AssertUnwindSafe(|| device.collect()));
        let panic = panic.expect_err("the layers see it");
        let message = panic.downcast_ref::<String>().expect("a message");
        assert!(
            message.contains("SYNC-HAZARD-WRITE-AFTER-WRITE"),
            "{message}"
        );
    }
    device.instance.forget_faults();
}
