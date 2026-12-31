//! What the crate remembers of bind group layouts and bind groups, and the checks of its own that
//! rest on it: of a layout, of a group against its layout, and of the group as a pass binds it.

use std::sync::Arc;

use crate::bind_group::{
    BindGroupEntry, BindGroupLayoutEntry, BindingResource, BindingType, ShaderStages,
};
use crate::pass_use::{ImageId, PassUse};

/// The bindings of a [`BindGroupLayout`](crate::BindGroupLayout).
#[derive(Debug)]
pub(crate) struct LayoutFacts {
    pub(crate) label: String,
    /// In the order of their binding numbers, each of which is there once.
    entries: Vec<BindGroupLayoutEntry>,
}

impl LayoutFacts {
    /// The facts of the layout `label`, whose bindings are `entries`.
    ///
    /// # Panics
    ///
    /// If they make no layout: a binding number twice or beyond the device's, a buffer of no size,
    /// or more bindings than the device's `limits` allow.
    #[track_caller]
    pub(crate) fn new(
        label: &str,
        entries: &[BindGroupLayoutEntry],
        limits: &wgpu::Limits,
    ) -> Self {
        let mut entries = entries.to_vec();
        entries.sort_by_key(|entry| entry.binding);
        for entry in &entries {
            let binding = entry.binding;
            assert!(
                binding < limits.max_bindings_per_bind_group,
                "the bind group layout `{label}` has a binding {binding}, where the device numbers \
                 them below {}",
                limits.max_bindings_per_bind_group
            );
            if let BindingType::UniformBuffer { size, .. } | BindingType::StorageBuffer { size } =
                entry.ty
            {
                assert!(
                    size > 0,
                    "the bind group layout `{label}` gives a size of zero to the buffer of its \
                     binding {binding}"
                );
            }
        }
        for pair in entries.windows(2) {
            assert!(
                pair[0].binding != pair[1].binding,
                "the bind group layout `{label}` has two entries for the binding {}",
                pair[0].binding
            );
        }
        let facts = Self {
            label: label.to_owned(),
            entries,
        };
        if let Err(excess) = few_enough([&facts], 0, limits) {
            panic!("the bind group layout `{label}` holds {excess}");
        }
        facts
    }

    /// Whether it has no binding.
    pub(crate) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry of the binding number `binding`, if there is one.
    pub(crate) fn entry(&self, binding: u32) -> Option<&BindGroupLayoutEntry> {
        let index = self
            .entries
            .binary_search_by_key(&binding, |entry| entry.binding)
            .ok()?;
        self.entries.get(index)
    }

    /// Whether a group of the layout `other` can be bound where a pipeline takes this one: the same
    /// layout, or one of the same bindings.
    pub(crate) fn takes(self: &Arc<Self>, other: &Arc<Self>) -> bool {
        Arc::ptr_eq(self, other) || self.entries == other.entries
    }
}

/// Checks that the bindings of `layouts`, those of one pipeline, are within `limits`, together
/// with the pipeline's `vertex_buffers`.
///
/// # Errors
///
/// What there is too many of.
pub(crate) fn few_enough<'a>(
    layouts: impl IntoIterator<Item = &'a LayoutFacts>,
    vertex_buffers: u32,
    limits: &wgpu::Limits,
) -> Result<(), String> {
    /// The bindings that one shader stage reads.
    #[derive(Default)]
    struct Read {
        textures: u32,
        samplers: u32,
        uniforms: u32,
        storages: u32,
    }
    let (mut vertex, mut fragment, mut dynamic) = (Read::default(), Read::default(), 0);
    for entry in layouts.into_iter().flat_map(|layout| &layout.entries) {
        let stages = match entry.visible_to {
            ShaderStages::Vertex => [Some(&mut vertex), None],
            ShaderStages::Fragment => [Some(&mut fragment), None],
            ShaderStages::VertexAndFragment => [Some(&mut vertex), Some(&mut fragment)],
        };
        for read in stages.into_iter().flatten() {
            match entry.ty {
                BindingType::UniformBuffer { .. } => read.uniforms += 1,
                BindingType::StorageBuffer { .. } => read.storages += 1,
                BindingType::Sampler | BindingType::ComparisonSampler => read.samplers += 1,
                BindingType::Texture
                | BindingType::CubeTexture
                | BindingType::MultisampledTexture
                | BindingType::DepthTexture
                | BindingType::MultisampledDepthTexture => read.textures += 1,
            }
        }
        if let BindingType::UniformBuffer {
            dynamic_offset: true,
            ..
        } = entry.ty
        {
            dynamic += 1;
        }
    }
    let within = |count: u32, limit: u32, what: &str, stage: &str| {
        if count <= limit {
            return Ok(());
        }
        Err(format!(
            "{count} {what}{stage}, where the device allows {limit}"
        ))
    };
    within(
        dynamic,
        limits.max_dynamic_uniform_buffers_per_pipeline_layout,
        "uniform buffers with a dynamic offset",
        "",
    )?;
    for (read, vertex_buffers, stage) in [
        (vertex, vertex_buffers, " for the vertex shader"),
        (fragment, 0, " for the fragment shader"),
    ] {
        let buffers = read.uniforms + read.storages + vertex_buffers;
        for (count, limit, what) in [
            (
                read.textures,
                limits.max_sampled_textures_per_shader_stage,
                "textures",
            ),
            (
                read.samplers,
                limits.max_samplers_per_shader_stage,
                "samplers",
            ),
            (
                read.uniforms,
                limits.max_uniform_buffers_per_shader_stage,
                "uniform buffers",
            ),
            (
                read.storages,
                limits.max_storage_buffers_per_shader_stage,
                "storage buffers",
            ),
            (
                buffers,
                limits.max_buffers_and_acceleration_structures_per_shader_stage,
                "buffers of every kind",
            ),
        ] {
            within(count, limit, what, stage)?;
        }
    }
    Ok(())
}

/// What a [`BindGroup`](crate::BindGroup) holds, as far as a pass that binds it is concerned.
#[derive(Debug)]
pub(crate) struct GroupFacts {
    pub(crate) label: String,
    pub(crate) layout: Arc<LayoutFacts>,
    /// The ranges whose start is given as the group is bound, in the order of their bindings.
    moved: Vec<MovedRange>,
    /// The images that passes draw into, each with its label: what a pass that binds the group
    /// declares.
    images: Vec<(ImageId, String)>,
}

/// The range of a uniform buffer that a binding with a dynamic offset takes.
#[derive(Debug)]
struct MovedRange {
    binding: u32,
    /// The label of the buffer, and its size in bytes.
    buffer: String,
    held: u64,
    /// The size of the range, in bytes.
    size: u64,
}

impl GroupFacts {
    /// The facts of the group `label`, which holds `entries` in `layout`.
    ///
    /// # Panics
    ///
    /// If they do not fit the layout, as [`Gpu::create_bind_group`](crate::Gpu::create_bind_group)
    /// says.
    #[track_caller]
    pub(crate) fn new(
        label: &str,
        layout: &Arc<LayoutFacts>,
        entries: &[BindGroupEntry<'_>],
        limits: &wgpu::Limits,
    ) -> Self {
        for (index, entry) in entries.iter().enumerate() {
            let binding = entry.binding;
            assert!(
                entries[..index]
                    .iter()
                    .all(|other| other.binding != binding),
                "the bind group `{label}` has two entries for the binding {binding}"
            );
            let Some(expected) = layout.entry(binding) else {
                panic!(
                    "the bind group `{label}` has a binding {binding}, which its layout `{}` does \
                     not have",
                    layout.label
                );
            };
            if let Err(reason) = fits(&entry.resource, expected.ty, limits) {
                panic!(
                    "the bind group `{label}`, at the binding {binding} of its layout `{}`, {reason}",
                    layout.label
                );
            }
        }
        let given = |binding| entries.iter().find(|entry| entry.binding == binding);
        let mut moved = Vec::new();
        for expected in &layout.entries {
            let binding = expected.binding;
            let Some(entry) = given(binding) else {
                panic!(
                    "the bind group `{label}` holds nothing at the binding {binding} of its layout \
                     `{}`",
                    layout.label
                );
            };
            if let (
                BindingType::UniformBuffer {
                    dynamic_offset: true,
                    ..
                },
                BindingResource::UniformBuffer(buffer)
                | BindingResource::UniformBufferRange { buffer, .. },
            ) = (expected.ty, entry.resource)
            {
                let held = buffer.size() as u64;
                moved.push(MovedRange {
                    binding,
                    buffer: buffer.label.clone(),
                    held,
                    size: match entry.resource {
                        BindingResource::UniformBufferRange { size, .. } => size as u64,
                        _ => held,
                    },
                });
            }
        }
        let images = entries
            .iter()
            .filter_map(|entry| match entry.resource {
                BindingResource::RenderTarget(target) => {
                    Some((target.id, target.label().to_owned()))
                }
                BindingResource::DepthTarget(depth) => Some((depth.id, depth.label.clone())),
                _ => None,
            })
            .collect();
        Self {
            label: label.to_owned(),
            layout: Arc::clone(layout),
            moved,
            images,
        }
    }

    /// Checks that `uses`, what the pass named `pass` declares, has each of the images that the
    /// group holds.
    ///
    /// # Panics
    ///
    /// If one is missing: a bug of the caller, which could read an image still being drawn.
    #[track_caller]
    pub(crate) fn declared_in(&self, uses: &[PassUse<'_>], pass: &str) {
        for (image, label) in &self.images {
            assert!(
                uses.iter().any(|declared| declared.image() == *image),
                "the pass `{pass}` binds the group `{}`, which holds `{label}`, but does not declare \
                 that it uses `{label}`",
                self.label
            );
        }
    }

    /// Checks `offsets`, with which the pass named `pass` binds the group: one for each range that
    /// they move, a multiple of `alignment`, which leaves the range inside its buffer.
    ///
    /// # Panics
    ///
    /// If they are not: a bug of the caller.
    #[track_caller]
    pub(crate) fn takes_offsets(&self, offsets: &[u32], alignment: u32, pass: &str) {
        assert!(
            offsets.len() == self.moved.len(),
            "the pass `{pass}` binds the group `{}` with {} offsets, where its layout `{}` has {} \
             bindings with a dynamic offset",
            self.label,
            offsets.len(),
            self.layout.label,
            self.moved.len()
        );
        for (range, &offset) in self.moved.iter().zip(offsets) {
            assert!(
                offset.is_multiple_of(alignment),
                "the pass `{pass}` binds the group `{}` with the offset {offset} for its binding \
                 {}, which is not a multiple of {alignment}",
                self.label,
                range.binding
            );
            assert!(
                u64::from(offset) + range.size <= range.held,
                "the pass `{pass}` binds the group `{}` with the offset {offset} for its binding \
                 {}: a range of {} bytes from there reaches beyond the uniform buffer `{}`, of {} \
                 bytes",
                self.label,
                range.binding,
                range.size,
                range.buffer,
                range.held
            );
        }
    }
}

/// Checks that `resource` can be bound where a layout takes `expected`.
///
/// # Errors
///
/// Why it cannot, to follow the name of the group and of its binding.
fn fits(
    resource: &BindingResource<'_>,
    expected: BindingType,
    limits: &wgpu::Limits,
) -> Result<(), String> {
    use BindingResource as Given;
    // The bytes that the group binds of a buffer, those that the layout asks for, and the most that
    // a binding takes: a storage buffer larger than that is not made.
    let (bound, asked, most) = match (resource, expected) {
        (Given::UniformBuffer(buffer), BindingType::UniformBuffer { size, .. }) => (
            buffer.size() as u64,
            size,
            limits.max_uniform_buffer_binding_size,
        ),
        (
            &Given::UniformBufferRange {
                buffer,
                size: bound,
            },
            BindingType::UniformBuffer { size, .. },
        ) => {
            if bound == 0 || bound > buffer.size() {
                return Err(format!(
                    "binds {bound} bytes of the uniform buffer `{}`, which holds {}",
                    buffer.label,
                    buffer.size()
                ));
            }
            (bound as u64, size, limits.max_uniform_buffer_binding_size)
        }
        (Given::StorageBuffer(buffer), BindingType::StorageBuffer { size }) => {
            (buffer.size, size, u64::MAX)
        }
        (Given::RenderTarget(target), _) if !target.sampled() => {
            return Err(format!(
                "holds `{}`, the image of a window, which no shader reads",
                target.label()
            ));
        }
        (Given::Texture(texture), BindingType::Texture) if !texture.cube => return Ok(()),
        (Given::Texture(texture), BindingType::CubeTexture) if texture.cube => return Ok(()),
        (Given::RenderTarget(target), BindingType::Texture)
            if !target.is_multisampled() && !target.format().is_integer() =>
        {
            return Ok(());
        }
        (Given::RenderTarget(target), BindingType::MultisampledTexture)
            if target.is_multisampled() =>
        {
            return Ok(());
        }
        (Given::DepthTarget(depth), BindingType::DepthTexture) if !depth.multisampled => {
            return Ok(());
        }
        (Given::DepthTarget(depth), BindingType::MultisampledDepthTexture)
            if depth.multisampled =>
        {
            return Ok(());
        }
        (Given::Sampler(_), BindingType::Sampler)
        | (Given::ComparisonSampler(_), BindingType::ComparisonSampler) => return Ok(()),
        _ => {
            return Err(format!(
                "holds {}, where the layout takes {}",
                described(resource),
                expected.described()
            ));
        }
    };
    if bound < asked {
        return Err(format!(
            "binds {bound} bytes, where the layout takes at least {asked}"
        ));
    }
    if bound > most {
        return Err(format!(
            "binds {bound} bytes, where a uniform binding of the device takes {most} at most"
        ));
    }
    Ok(())
}

/// What `resource` is, in the words of a message.
fn described(resource: &BindingResource<'_>) -> String {
    let samples = |multisampled| {
        if multisampled {
            "of several samples per pixel"
        } else {
            "of one sample per pixel"
        }
    };
    match resource {
        BindingResource::UniformBuffer(buffer)
        | BindingResource::UniformBufferRange { buffer, .. } => {
            format!("the uniform buffer `{}`", buffer.label)
        }
        BindingResource::StorageBuffer(buffer) => format!("the storage buffer `{}`", buffer.label),
        BindingResource::Texture(texture) if texture.cube => "a cube texture".to_owned(),
        BindingResource::Texture(_) => "a two-dimensional texture".to_owned(),
        BindingResource::Sampler(_) => "a sampler that compares nothing".to_owned(),
        BindingResource::ComparisonSampler(_) => "a comparison sampler".to_owned(),
        BindingResource::RenderTarget(target) if target.format().is_integer() => {
            format!("the render target `{}`, of integers", target.label())
        }
        BindingResource::RenderTarget(target) => format!(
            "the render target `{}`, {}",
            target.label(),
            samples(target.is_multisampled())
        ),
        BindingResource::DepthTarget(depth) => format!(
            "the depth target `{}`, {}",
            depth.label,
            samples(depth.multisampled)
        ),
    }
}

impl BindingType {
    /// What the binding takes, in the words of a message.
    pub(crate) fn described(self) -> &'static str {
        match self {
            Self::UniformBuffer { .. } => "a uniform buffer",
            Self::StorageBuffer { .. } => "a storage buffer",
            Self::Texture => "a two-dimensional texture of colors, of one sample per pixel",
            Self::CubeTexture => "a cube texture",
            Self::MultisampledTexture => "a render target of several samples per pixel",
            Self::Sampler => "a sampler that compares nothing",
            Self::DepthTexture => "a depth target of one sample per pixel",
            Self::MultisampledDepthTexture => "a depth target of several samples per pixel",
            Self::ComparisonSampler => "a comparison sampler",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Gpu;

    /// A layout of `count` bindings of `ty`, for the vertex shader, on a device of these `limits`.
    fn layout(ty: BindingType, count: u32, limits: &wgpu::Limits) -> LayoutFacts {
        let entries: Vec<_> = (0..count)
            .map(|binding| BindGroupLayoutEntry {
                binding,
                visible_to: ShaderStages::Vertex,
                ty,
            })
            .collect();
        LayoutFacts::new("many", &entries, limits)
    }

    /// Every limit is one of its own, so that a message tells which was reached.
    fn narrow() -> wgpu::Limits {
        wgpu::Limits {
            max_dynamic_uniform_buffers_per_pipeline_layout: 1,
            max_sampled_textures_per_shader_stage: 2,
            max_samplers_per_shader_stage: 3,
            max_uniform_buffers_per_shader_stage: 4,
            max_storage_buffers_per_shader_stage: 5,
            max_buffers_and_acceleration_structures_per_shader_stage: 6,
            ..wgpu::Limits::default()
        }
    }

    const UNIFORM: BindingType = BindingType::UniformBuffer {
        dynamic_offset: false,
        size: 16,
    };
    const STORAGE: BindingType = BindingType::StorageBuffer { size: 16 };

    #[test]
    fn a_layout_holds_as_many_bindings_of_a_kind_as_the_device_allows_and_no_more() {
        let limits = narrow();
        let moved = BindingType::UniformBuffer {
            dynamic_offset: true,
            size: 16,
        };
        for (ty, most, what) in [
            (moved, 1, "uniform buffers with a dynamic offset"),
            (BindingType::Texture, 2, "textures for the vertex shader"),
            (BindingType::DepthTexture, 2, "textures for the vertex"),
            (BindingType::Sampler, 3, "samplers for the vertex shader"),
            (UNIFORM, 4, "uniform buffers for the vertex shader"),
            (STORAGE, 5, "storage buffers for the vertex shader"),
        ] {
            layout(ty, most, &limits);
            let refused = std::panic::catch_unwind(|| layout(ty, most + 1, &limits));
            let message = refused.expect_err("one too many");
            let message = message.downcast_ref::<String>().expect("a message");
            let words = format!("the bind group layout `many` holds {} {what}", most + 1);
            assert!(message.contains(&words), "{message}\nshould hold: {words}");
        }
    }

    /// Two layouts that the device takes alone, and the vertex buffer, share its limits.
    #[test]
    fn the_layouts_of_a_pipeline_are_counted_together() {
        let limits = narrow();
        let (uniforms, storages) = (layout(UNIFORM, 3, &limits), layout(STORAGE, 3, &limits));
        assert_eq!(few_enough([&uniforms, &storages], 0, &limits), Ok(()));
        assert_eq!(
            few_enough([&uniforms, &storages], 1, &limits),
            Err(
                "7 buffers of every kind for the vertex shader, where the device allows 6"
                    .to_owned()
            )
        );
        assert_eq!(
            few_enough([&uniforms, &uniforms], 0, &limits),
            Err("6 uniform buffers for the vertex shader, where the device allows 4".to_owned())
        );
    }

    #[test]
    #[should_panic(
        expected = "binds 48 bytes, where a uniform binding of the device takes 32 at most"
    )]
    fn a_uniform_binding_larger_than_the_device_s_is_refused() {
        let limits = wgpu::Limits {
            max_uniform_buffer_binding_size: 32,
            ..wgpu::Limits::default()
        };
        let gpu =
            Gpu::new().expect("a GPU adapter must be available; CONTRIBUTING.md lists the drivers");
        let buffer = gpu
            .create_uniform_buffer("values", &[0; 48])
            .expect("the GPU has memory for it");
        let layout = Arc::new(layout(UNIFORM, 1, &limits));
        let bind = |resource| {
            GroupFacts::new(
                "group",
                &layout,
                &[BindGroupEntry {
                    binding: 0,
                    resource,
                }],
                &limits,
            );
        };
        bind(BindingResource::UniformBufferRange {
            buffer: &buffer,
            size: 32,
        });
        bind(BindingResource::UniformBuffer(&buffer));
    }
}
