//! A pass of the scene drawn by the engine's own Vulkan beside wgpu: the shadows of the sun, four
//! cascades of real shapes by the renderer's own shader, then their depths read back bit by bit.
//!
//! The [`Renderer`](crate::Renderer) cannot open on the engine's own backend yet, which has neither
//! textures nor samplers: this makes the objects of that pass alone, as it does. It goes once the renderer
//! runs on both (`docs/plan/n.md`).

use std::ops::Range;
use std::time::{Duration, Instant};

use slime_color::LinearColor;
use slime_gfx::{
    BindGroup, BindGroupEntry, BindGroupLayout, BindGroupLayoutEntry, BindingResource, BindingType,
    ColorTarget, CullMode, DepthCompare, DepthPassDescriptor, DepthState, DepthTarget,
    FragmentState, GfxError, Gpu, IndexBuffer, PassUse, RenderPassDescriptor, RenderPipeline,
    RenderPipelineDescriptor, RenderTarget, ShaderStages, TextureFormat, VertexBuffer,
};
use slime_math::{DVec3, Mat3, Mat4, Quat, Vec3};
use slime_shader_compiler::Shader;

use crate::bytes::{push_f32s, push_mat3, push_mat4, push_u32s};
use crate::camera::Camera;
use crate::mesh::{MeshData, VERTEX_LAYOUT};
use crate::shaders::Shaders;
use crate::shadow::{
    CASCADE_SIZE, CASCADES, CascadeView, SHADOW_BIAS, cascade_slice, cascade_tile,
};

/// Gives each depth as it is, in the bits of an integer.
const DEPTHS_AS_COLORS: &str = "
@group(0) @binding(0) var depths: texture_depth_2d;

@vertex
fn vs_all(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return vec4(vec2(f32(index & 1u), f32(index >> 1u)) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_all(@builtin(position) at: vec4<f32>) -> @location(0) vec2<u32> {
    return vec2(bitcast<u32>(textureLoad(depths, vec2<i32>(at.xy), 0)), 0u);
}
";

/// The indices, the first vertex and the instances of a draw.
type Draw = (Range<u32>, i32, Range<u32>);

/// What casts shadows, on the processor.
struct Casters {
    vertices: Vec<u8>,
    indices: Vec<u32>,
    /// The values of each instance, as `shader.wgsl` reads them.
    values: Vec<u8>,
    /// The instances that each draw draws, by where their values are.
    list: Vec<u8>,
    views: [Mat4; CASCADES],
    draws: [Vec<Draw>; CASCADES],
}

/// How many instances of a shape a draw draws at most, so that there are many draws, as of a scene of many
/// materials.
const PER_DRAW: usize = 8;

impl Casters {
    /// A ground, then `count` cubes and balls about it, always the same, seen by a camera that the sun
    /// lights from the side.
    fn new(count: usize) -> Self {
        let shapes = [MeshData::cube(), MeshData::sphere(16, 32)];
        let (mut vertices, mut indices, mut places) = (Vec::new(), Vec::new(), Vec::new());
        for shape in &shapes {
            let base = i32::try_from(vertices.len() / 48).expect("a few vertices");
            let first = u32::try_from(indices.len()).expect("a few indices");
            for (index, position) in shape.positions.iter().enumerate() {
                push_f32s(&mut vertices, position);
                push_f32s(&mut vertices, &shape.normals[index]);
                push_f32s(&mut vertices, &shape.uvs[index]);
                push_f32s(&mut vertices, &shape.tangents[index]);
            }
            indices.extend(&shape.indices);
            places.push((first..first + shape.indices.len() as u32, base));
        }

        let camera = Camera {
            eye: DVec3::new(0.0, 6.0, 25.0),
            ..Camera::default()
        };
        let eye = camera.eye.as_vec3();
        let mut random = 1_u32;
        let mut next = || {
            // xorshift32.
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            random as f32 / u32::MAX as f32
        };
        let ground =
            Mat4::from_translation(-eye - Vec3::Y) * Mat4::from_scale(Vec3::new(200.0, 0.5, 200.0));
        let mut models = vec![(0, ground)];
        for index in 0..count {
            let place = Vec3::new(next() * 80.0 - 40.0, next() * 8.0, next() * 80.0 - 40.0);
            let turned = Quat::from_rotation_y(next() * 6.0) * Quat::from_rotation_x(next() * 6.0);
            let size = Vec3::new(0.3 + next(), 0.3 + next() * 2.0, 0.3 + next());
            let model = Mat4::from_scale_rotation_translation(size, turned, place - eye);
            models.push((index % shapes.len(), model));
        }
        let mut values = Vec::new();
        for (_, model) in &models {
            push_mat4(&mut values, *model);
            push_mat3(&mut values, Mat3::from_mat4(*model).inverse().transpose());
            push_f32s(&mut values, &[1.0, 0.0]);
            push_u32s(&mut values, &[0, 0]);
        }

        // Both shapes reach half a unit to a unit around their centers.
        let boxed = |model: Mat4| (model, Vec3::ZERO, Vec3::ONE);
        let boxes: Vec<_> = models.iter().map(|&(_, model)| boxed(model)).collect();
        let (mut list, mut listed) = (Vec::new(), 0);
        let mut draws = [const { Vec::new() }; CASCADES];
        let views = std::array::from_fn(|cascade| {
            let (near, far) = cascade_slice(&camera, 60.0, cascade);
            let sun = Vec3::new(0.5, -1.0, -0.3);
            let view = CascadeView::new(sun, &camera, 16.0 / 9.0, near, far);
            let view = view.expect("the camera sees something");
            for (shape, (range, base)) in places.iter().enumerate() {
                let reaching: Vec<u32> = (0..models.len())
                    .filter(|&index| models[index].0 == shape && view.reaches(boxes[index]))
                    .map(|index| index as u32)
                    .collect();
                for drawn in reaching.chunks(PER_DRAW) {
                    push_u32s(&mut list, drawn);
                    let instances = listed..listed + drawn.len() as u32;
                    listed = instances.end;
                    draws[cascade].push((range.clone(), *base, instances));
                }
            }
            view.view_projection(boxes.iter().copied())
        });
        Self {
            vertices,
            indices,
            values,
            list,
            views,
            draws,
        }
    }
}

/// The pass and what it draws, on a device.
struct Shadows {
    gpu: Gpu,
    draws: [Vec<Draw>; CASCADES],
    vertices: VertexBuffer,
    indices: IndexBuffer,
    instances: BindGroup,
    views: BindGroup,
    /// The bytes from a view to the next.
    slot: u32,
    pipeline: RenderPipeline,
    atlas: DepthTarget,
    /// The side of a cascade's tile, in texels.
    tile: u32,
}

/// The layout of a group of the bindings `entries`, which one stage reads.
fn layout(
    gpu: &Gpu,
    label: &str,
    visible_to: ShaderStages,
    entries: &[(u32, BindingType)],
) -> Result<BindGroupLayout, GfxError> {
    let entries: Vec<_> = (entries.iter())
        .map(|&(binding, ty)| BindGroupLayoutEntry {
            binding,
            visible_to,
            ty,
        })
        .collect();
    gpu.create_bind_group_layout(label, &entries)
}

impl Shadows {
    fn new(gpu: Gpu, casters: &Casters, tile: u32) -> Result<Self, GfxError> {
        let vertex = ShaderStages::Vertex;
        let storage = |size| BindingType::StorageBuffer { size };
        let nothing = layout(&gpu, "nothing", vertex, &[])?;
        let instances_layout = layout(
            &gpu,
            "instances",
            vertex,
            &[(0, storage(128)), (1, storage(4))],
        )?;
        let view = BindingType::UniformBuffer {
            dynamic_offset: true,
            size: 64,
        };
        let views_layout = layout(&gpu, "shadow views", vertex, &[(3, view)])?;
        let pipeline = gpu.create_render_pipeline(&RenderPipelineDescriptor {
            label: "shadow",
            shader: &gpu.create_shader_module("scene", &Shaders::embedded().scene)?,
            vertex_entry_point: "vs_shadow",
            vertex_layout: Some(VERTEX_LAYOUT),
            fragment: None,
            bind_group_layouts: &[&nothing, &nothing, &instances_layout, &views_layout],
            depth: Some(DepthState {
                compare: DepthCompare::Greater,
                write: true,
                bias: SHADOW_BIAS,
            }),
            cull: CullMode::None,
            multisampled: false,
        })?;

        let filled = |label: &str, contents: &[u8]| {
            let buffer = gpu.create_storage_buffer(label, contents.len() as u64)?;
            gpu.write_storage_buffer(&buffer, 0, contents);
            Ok::<_, GfxError>(buffer)
        };
        let values = filled("instances", &casters.values)?;
        let list = filled("instances drawn", &casters.list)?;
        let entries = [(0, &values), (1, &list)].map(|(binding, buffer)| BindGroupEntry {
            binding,
            resource: BindingResource::StorageBuffer(buffer),
        });
        let instances = gpu.create_bind_group("instances", &instances_layout, &entries)?;

        let slot = 64_usize.next_multiple_of(gpu.uniform_offset_alignment());
        let mut views = Vec::new();
        for view in casters.views {
            push_mat4(&mut views, view);
            views.resize(views.len().next_multiple_of(slot), 0);
        }
        let entry = BindGroupEntry {
            binding: 3,
            resource: BindingResource::UniformBufferRange {
                buffer: &gpu.create_uniform_buffer("shadow views", &views)?,
                size: 64,
            },
        };
        Ok(Self {
            draws: casters.draws.clone(),
            vertices: gpu.create_vertex_buffer("shapes", &casters.vertices)?,
            indices: gpu.create_index_buffer("shapes", &casters.indices)?,
            instances,
            views: gpu.create_bind_group("shadow views", &views_layout, &[entry])?,
            slot: slot as u32,
            pipeline,
            atlas: gpu.create_depth_target("cascades' atlas", 2 * tile, 2 * tile)?,
            tile,
            gpu,
        })
    }

    /// The pass, as [`Renderer`](crate::Renderer) records it.
    fn draw(&self, pass: &DepthPassDescriptor<'_>) {
        self.gpu.render_depth(pass, |pass| {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(2, &self.instances, &[]);
            pass.set_vertex_buffer(0, &self.vertices);
            pass.set_index_buffer(&self.indices);
            for (cascade, draws) in self.draws.iter().enumerate() {
                let place = cascade_tile(cascade);
                let at = |texels| texels / CASCADE_SIZE * self.tile;
                pass.set_viewport(at(place.x), at(place.y), self.tile, self.tile);
                pass.set_bind_group(3, &self.views, &[cascade as u32 * self.slot]);
                for (indices, base, instances) in draws {
                    pass.draw_indexed(indices.clone(), *base, instances.clone());
                }
            }
        });
    }

    /// The bits of each depth of the atlas, in two bytes by two of which the last are zeros.
    fn depths(&self) -> Result<Vec<u8>, GfxError> {
        let gpu = &self.gpu;
        let read = Shader::read(DEPTHS_AS_COLORS).expect("it compiles");
        let package = read.for_vulkan().expect("it compiles for Vulkan");
        let depth = [(0, BindingType::DepthTexture)];
        let depths_layout = layout(gpu, "depths", ShaderStages::Fragment, &depth)?;
        let pipeline = gpu.create_render_pipeline(&RenderPipelineDescriptor {
            label: "depths as colors",
            shader: &gpu.create_shader_module("depths as colors", &package)?,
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
        })?;
        let entry = BindGroupEntry {
            binding: 0,
            resource: BindingResource::DepthTarget(&self.atlas),
        };
        let group = gpu.create_bind_group("depths", &depths_layout, &[entry])?;
        let (side, format) = (2 * self.tile, TextureFormat::Rg32Uint);
        let target: RenderTarget = gpu.create_render_target("depths", side, side, format)?;
        let targets = [ColorTarget::cleared(&target, LinearColor::BLACK)];
        let uses = [PassUse::SampledDepth(&self.atlas)];
        let pass = RenderPassDescriptor::new(&targets).with_uses(&uses);
        gpu.render(&pass, |pass| {
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3);
        });
        let reading = gpu.read_render_target_later(&target)?;
        gpu.wait_idle()?;
        reading.try_read(gpu).expect("the GPU has finished")
    }
}

/// A device of today's way, wgpu's, then one of the engine's own.
fn both_ways() -> [Gpu; 2] {
    let opened = [Gpu::new(), Gpu::new_with_own_backend()];
    opened.map(|gpu| gpu.expect("Vulkan 1.3 must be there; CONTRIBUTING.md lists the drivers"))
}

#[test]
fn the_shadows_of_the_sun_are_those_that_wgpu_draws() {
    let casters = Casters::new(400);
    let depths = both_ways().map(|gpu| {
        let shadows = Shadows::new(gpu, &casters, 512).expect("the GPU has memory for them");
        shadows.draw(&DepthPassDescriptor::new(&shadows.atlas));
        shadows.depths().expect("the device is not lost")
    });
    let [theirs, ours] = &depths;
    assert_eq!(ours.len(), 1024 * 1024 * 8);
    let differ = ours.chunks(8).zip(theirs.chunks(8)).filter(|(a, b)| a != b);
    assert_eq!(differ.count(), 0, "depths differ, of {}", 1024 * 1024);
    // Each cascade sees the ground and what stands above it.
    for cascade in 0..CASCADES {
        let (x, y) = (cascade % 2 * 512, cascade / 2 * 512);
        let rows = (y..y + 512).map(|row| &ours[(row * 1024 + x) * 8..][..512 * 8]);
        let mut seen: Vec<_> = rows.flat_map(|row| row.chunks(8)).collect();
        seen.sort_unstable();
        seen.dedup();
        assert!(
            seen.len() > 1000,
            "cascade {cascade}: {} depths",
            seen.len()
        );
    }
}

/// How long the pass takes each way, on the GPU and on the processor: run by hand, as `CONTRIBUTING.md`
/// says, on a card.
#[test]
#[ignore = "a measure, of a card that does nothing else"]
fn the_time_of_the_shadows_of_the_sun() {
    /// The passes timed each way, after as many that are not.
    const PASSES: usize = 200;
    let casters = Casters::new(4000);
    let draws: usize = casters.draws.iter().map(Vec::len).sum();
    eprintln!("{draws} draws into {CASCADES} cascades of {CASCADE_SIZE} texels a side");
    let ways = both_ways().map(|gpu| {
        let timer = gpu
            .create_timer("shadows", 1)
            .expect("the GPU has memory for it");
        let timer = timer.expect("a card times its work");
        let shadows =
            Shadows::new(gpu, &casters, CASCADE_SIZE).expect("the GPU has memory for them");
        (shadows, timer)
    });
    let mut times = [(); 2].map(|()| (Vec::new(), Vec::new()));
    // In turns, so that the clocks and the heat of the card are the same for both.
    for pass in 0..2 * PASSES {
        for ((shadows, timer), (on_gpu, on_cpu)) in ways.iter().zip(&mut times) {
            let begun = Instant::now();
            shadows.draw(&DepthPassDescriptor::new(&shadows.atlas).with_timer(timer));
            let recorded = begun.elapsed();
            shadows.gpu.wait_idle().expect("the device is not lost");
            if pass >= PASSES {
                on_gpu.push(timer.latest(0).expect("the pass has ended"));
                on_cpu.push(recorded);
            }
        }
    }
    let at = |times: &mut Vec<Duration>, share: usize| {
        times.sort_unstable();
        times[(times.len() - 1) * share / 100]
    };
    for (name, (on_gpu, on_cpu)) in ["today's way", "the engine's own"]
        .into_iter()
        .zip(&mut times)
    {
        eprintln!(
            "{name}: GPU {:?} (99 %: {:?}), recording and submitting {:?} (99 %: {:?})",
            at(on_gpu, 50),
            at(on_gpu, 99),
            at(on_cpu, 50),
            at(on_cpu, 99)
        );
    }
}
