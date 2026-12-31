//! Groups of bindings: Vulkan's descriptor sets, their layouts, and the pools that hold them.

use std::sync::Arc;

use ash::vk;

use super::device::{Device, lock};
use super::{Buffer, Held, Image, KEPT_BY_THE_DRIVER, Object, Sampler, Target, Texture};
use crate::bind_group::{BindGroupLayoutEntry, BindingType, ShaderStages};
use crate::native::Failure;
use crate::native::states::Access;

/// The groups of a pool.
const GROUPS: u32 = 64;

/// The bindings of each kind in a pool: enough for four of a kind in each group, and more where a single
/// group asks it.
const BINDINGS: u32 = 4 * GROUPS;

/// The layout of a group.
#[derive(Debug)]
pub(crate) struct GroupLayout {
    pub(super) raw: vk::DescriptorSetLayout,
    /// The kind of each binding, by their numbers.
    kinds: Vec<(u32, vk::DescriptorType)>,
    _held: Held,
}

impl GroupLayout {
    pub(super) fn is_empty(&self) -> bool {
        self.kinds.is_empty()
    }
}

/// A group.
#[derive(Debug)]
pub(crate) struct Group {
    raw: vk::DescriptorSet,
    _held: Held,
    /// What it holds lives as long as it, as Vulkan does not see to.
    _resources: Vec<Resource>,
}

/// Where a group lies, to give its place back.
#[derive(Debug)]
pub(crate) struct Place {
    raw: vk::DescriptorSet,
    pool: vk::DescriptorPool,
}

/// What a binding of a group holds.
#[derive(Clone, Debug)]
pub(crate) enum Resource {
    /// The first bytes of a buffer, so many.
    Buffer(Arc<Buffer>, u64),
    /// An image that passes draw into, read by shaders.
    Target(Arc<Target>),
    Texture(Arc<Texture>),
    /// It lives as long as the device.
    Sampler(Sampler),
}

/// The pools of the groups, a new one made when none has room.
#[derive(Debug, Default)]
pub(super) struct Descriptors {
    pools: Vec<Pool>,
}

#[derive(Debug)]
struct Pool {
    raw: vk::DescriptorPool,
    /// The groups that it holds.
    groups: u32,
}

/// A group set in a pass, and whether it is still to be bound.
#[derive(Debug, Default)]
pub(crate) struct Bound {
    pub(super) group: Option<vk::DescriptorSet>,
    pub(super) offsets: Vec<u32>,
    pub(super) waits: bool,
}

impl Bound {
    pub(super) fn set(&mut self, group: &Group, offsets: &[u32]) {
        self.group = Some(group.raw);
        self.offsets.clear();
        self.offsets.extend_from_slice(offsets);
        self.waits = true;
    }
}

/// The kind of descriptor of a binding.
fn kind(ty: BindingType) -> vk::DescriptorType {
    match ty {
        BindingType::UniformBuffer {
            dynamic_offset: true,
            ..
        } => vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC,
        BindingType::UniformBuffer { .. } => vk::DescriptorType::UNIFORM_BUFFER,
        BindingType::StorageBuffer { .. } => vk::DescriptorType::STORAGE_BUFFER,
        BindingType::Texture
        | BindingType::CubeTexture
        | BindingType::MultisampledTexture
        | BindingType::DepthTexture
        | BindingType::MultisampledDepthTexture => vk::DescriptorType::SAMPLED_IMAGE,
        BindingType::Sampler | BindingType::ComparisonSampler => vk::DescriptorType::SAMPLER,
    }
}

fn stages(visible_to: ShaderStages) -> vk::ShaderStageFlags {
    match visible_to {
        ShaderStages::Vertex => vk::ShaderStageFlags::VERTEX,
        ShaderStages::Fragment => vk::ShaderStageFlags::FRAGMENT,
        ShaderStages::VertexAndFragment => {
            vk::ShaderStageFlags::VERTEX | vk::ShaderStageFlags::FRAGMENT
        }
    }
}

impl Device {
    /// Makes the layout of the bindings `entries`, which the caller checked.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(crate) fn create_group_layout(
        self: &Arc<Self>,
        label: &str,
        entries: &[BindGroupLayoutEntry],
    ) -> Result<GroupLayout, Failure> {
        let bindings: Vec<_> = (entries.iter())
            .map(|entry| {
                vk::DescriptorSetLayoutBinding::default()
                    .binding(entry.binding)
                    .descriptor_type(kind(entry.ty))
                    .descriptor_count(1)
                    .stage_flags(stages(entry.visible_to))
            })
            .collect();
        let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
        // SAFETY: the bindings have numbers of their own, and are as many as the device takes.
        let raw = unsafe { self.raw.create_descriptor_set_layout(&info, None) }
            .map_err(|error| self.refused("creating a bind group layout", error))?;
        self.name(raw, label);
        let kinds = entries.iter().map(|entry| (entry.binding, kind(entry.ty)));
        Ok(GroupLayout {
            raw,
            kinds: kinds.collect(),
            _held: Held::new(self, Object::GroupLayout(raw), KEPT_BY_THE_DRIVER, None),
        })
    }

    /// Makes a group of `layout` that holds `resources`, each at its binding: one for each, of its kind, as
    /// the caller checked.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(crate) fn create_group(
        self: &Arc<Self>,
        label: &str,
        layout: &GroupLayout,
        resources: Vec<(u32, Resource)>,
    ) -> Result<Group, Failure> {
        self.collect();
        let place = lock(&self.descriptors)
            .take(self, layout)
            .map_err(|error| self.refused("creating a bind group", error))?;
        let raw = place.raw;
        self.name(raw, label);
        /// What a write points to.
        enum Info {
            Buffer([vk::DescriptorBufferInfo; 1]),
            Image([vk::DescriptorImageInfo; 1]),
        }
        let read = |image: &Image| {
            Info::Image([vk::DescriptorImageInfo {
                sampler: vk::Sampler::null(),
                image_view: image.view,
                image_layout: image.layout(Access::Read),
            }])
        };
        let infos: Vec<_> = (resources.iter())
            .map(|(_, resource)| match resource {
                Resource::Buffer(buffer, size) => Info::Buffer([vk::DescriptorBufferInfo {
                    buffer: buffer.raw,
                    offset: 0,
                    range: *size,
                }]),
                Resource::Target(target) => read(&target.image),
                Resource::Texture(texture) => read(&texture.image),
                Resource::Sampler(sampler) => Info::Image([vk::DescriptorImageInfo {
                    sampler: sampler.0,
                    ..Default::default()
                }]),
            })
            .collect();
        let writes: Vec<_> = (resources.iter().zip(&infos))
            .map(|((binding, _), info)| {
                let kind = layout.kinds.iter().find(|(number, _)| number == binding);
                let (_, kind) = kind.expect("the layout has the binding");
                let write = vk::WriteDescriptorSet::default()
                    .dst_set(raw)
                    .dst_binding(*binding)
                    .descriptor_type(*kind);
                match info {
                    Info::Buffer(buffer) => write.buffer_info(buffer),
                    Info::Image(image) => write.image_info(image),
                }
            })
            .collect();
        // SAFETY: the group was just made, so that nothing uses it; the resources are the device's, of the
        // kinds of the layout, and live as long as the group.
        unsafe { self.raw.update_descriptor_sets(&writes, &[]) };
        Ok(Group {
            raw,
            _held: Held::new(self, Object::Group(place), KEPT_BY_THE_DRIVER, None),
            _resources: resources
                .into_iter()
                .map(|(_, resource)| resource)
                .collect(),
        })
    }
}

impl Descriptors {
    #[cfg(all(test, not(windows)))]
    pub(super) fn pools(&self) -> usize {
        self.pools.len()
    }

    /// Takes the place of a group of `layout`.
    fn take(&mut self, device: &Device, layout: &GroupLayout) -> Result<Place, vk::Result> {
        // The last made has the most room.
        for pool in self.pools.iter_mut().rev() {
            match pool.take(device, layout) {
                Err(vk::Result::ERROR_OUT_OF_POOL_MEMORY | vk::Result::ERROR_FRAGMENTED_POOL) => {}
                taken => return taken,
            }
        }
        let mut pool = Pool::new(device, layout)?;
        let taken = pool.take(device, layout);
        self.pools.push(pool);
        taken
    }

    /// Gives back the place of a group that nothing uses any more. A pool left empty goes, but the last.
    #[expect(unsafe_code, reason = "calls of Vulkan's")]
    pub(super) fn free(&mut self, device: &Device, Place { raw, pool }: Place) {
        // SAFETY: no work under way names the group, whose pool this lock guards. Vulkan says that this
        // call does not fail.
        let _ = unsafe { device.raw.free_descriptor_sets(pool, &[raw]) };
        let of = self.pools.iter().position(|known| known.raw == pool);
        let of = of.expect("a pool lives as long as its groups");
        self.pools[of].groups -= 1;
        if self.pools[of].groups == 0 && self.pools.len() > 1 {
            let pool = self.pools.swap_remove(of);
            // SAFETY: it holds no group.
            unsafe { device.raw.destroy_descriptor_pool(pool.raw, None) };
        }
    }

    /// Destroys the pools, with the device, whose groups are gone.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn destroy(&mut self, device: &Device) {
        for pool in self.pools.drain(..) {
            // SAFETY: the GPU works no more.
            unsafe { device.raw.destroy_descriptor_pool(pool.raw, None) };
        }
    }
}

impl Pool {
    /// A pool with room for a group of `layout` at least.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn new(device: &Device, layout: &GroupLayout) -> Result<Self, vk::Result> {
        let sizes = [
            vk::DescriptorType::UNIFORM_BUFFER,
            vk::DescriptorType::UNIFORM_BUFFER_DYNAMIC,
            vk::DescriptorType::STORAGE_BUFFER,
            vk::DescriptorType::SAMPLED_IMAGE,
            vk::DescriptorType::SAMPLER,
        ]
        .map(|kind| {
            let asked = layout.kinds.iter().filter(|(_, other)| *other == kind);
            let asked = u32::try_from(asked.count()).expect("within the device's limits");
            vk::DescriptorPoolSize {
                ty: kind,
                descriptor_count: asked.max(BINDINGS),
            }
        });
        let info = vk::DescriptorPoolCreateInfo::default()
            .flags(vk::DescriptorPoolCreateFlags::FREE_DESCRIPTOR_SET)
            .max_sets(GROUPS)
            .pool_sizes(&sizes);
        // SAFETY: nothing is asked of the caller but a device that lives.
        let raw = unsafe { device.raw.create_descriptor_pool(&info, None) }?;
        Ok(Self { raw, groups: 0 })
    }

    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    fn take(&mut self, device: &Device, layout: &GroupLayout) -> Result<Place, vk::Result> {
        if self.groups == GROUPS {
            return Err(vk::Result::ERROR_OUT_OF_POOL_MEMORY);
        }
        let layouts = [layout.raw];
        let info = vk::DescriptorSetAllocateInfo::default()
            .descriptor_pool(self.raw)
            .set_layouts(&layouts);
        // SAFETY: the pool is under the lock of all of them, and the layout lives.
        let sets = unsafe { device.raw.allocate_descriptor_sets(&info) }?;
        self.groups += 1;
        Ok(Place {
            raw: sets[0],
            pool: self.raw,
        })
    }
}
