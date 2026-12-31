//! The triangle that the samples draw, shared by the `window` and `offscreen` examples and the
//! reference image test `tests/offscreen.rs`: its shader, `triangle.wgsl`, its vertices and the
//! commands that draw it.

use slime_color::LinearColor;
use slime_gfx::{
    CullMode, FragmentState, GfxError, Gpu, RenderPass, RenderPipeline, RenderPipelineDescriptor,
    ShaderPackage, TextureFormat, VertexAttribute, VertexBuffer, VertexFormat, VertexLayout,
    compiled_shader,
};

/// The color behind the triangle.
pub const BACKGROUND: LinearColor = LinearColor::rgb(0.02, 0.06, 0.04);

/// For each corner: position in clip space (x, y), then color (red, green, blue).
const VERTICES: [[f32; 5]; 3] = [
    [0.0, 0.6, 1.0, 0.2, 0.2],
    [-0.6, -0.5, 0.2, 1.0, 0.2],
    [0.6, -0.5, 0.2, 0.3, 1.0],
];

/// The GPU objects that draw the triangle into targets of one format.
pub struct Triangle {
    pipeline: RenderPipeline,
    vertices: VertexBuffer,
}

impl Triangle {
    /// Makes the shader's module and uploads the vertices, for targets of `format`.
    pub fn new(gpu: &Gpu, format: TextureFormat) -> Result<Self, GfxError> {
        let shader = ShaderPackage::read(compiled_shader!("triangle"))
            .expect("a package of the repository, which the test `offscreen` reads");
        let shader = gpu.create_shader_module("triangle", &shader)?;
        let pipeline = gpu.create_render_pipeline(&RenderPipelineDescriptor {
            label: "triangle",
            shader: &shader,
            vertex_entry_point: "vs_main",
            vertex_layout: Some(VertexLayout {
                stride: 5 * 4,
                attributes: &[
                    VertexAttribute {
                        location: 0,
                        offset: 0,
                        format: VertexFormat::Float32x2,
                    },
                    VertexAttribute {
                        location: 1,
                        offset: 2 * 4,
                        format: VertexFormat::Float32x3,
                    },
                ],
            }),
            fragment: Some(FragmentState {
                entry_point: "fs_main",
                target_format: Some(format),
                blend: None,
            }),
            bind_group_layouts: &[],
            depth: None,
            cull: CullMode::None,
            multisampled: false,
        })?;
        let bytes: Vec<u8> = VERTICES
            .iter()
            .flatten()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        let vertices = gpu.create_vertex_buffer("triangle vertices", &bytes)?;
        Ok(Self { pipeline, vertices })
    }

    /// Records the commands that draw the triangle, grouped under `triangle` for capture tools.
    pub fn draw(&self, pass: &mut RenderPass<'_>) {
        pass.debug_group("triangle", |pass| {
            pass.set_pipeline(&self.pipeline);
            pass.set_vertex_buffer(0, &self.vertices);
            pass.draw(0..3);
        });
    }
}
