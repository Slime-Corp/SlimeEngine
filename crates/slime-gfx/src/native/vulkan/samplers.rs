//! Samplers: how shaders read an image between its texels, or compare its depths.

use std::collections::HashMap;

use ash::vk;

use super::device::{Device, lock};
use super::pipeline::compare;
use crate::native::Failure;
use crate::pipeline::DepthCompare;
use crate::sampler::{AddressMode, Filter, SamplerDescriptor};

/// A sampler, which lives as long as its device.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sampler(pub(super) vk::Sampler);

/// All that tells a sampler from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Sampling {
    /// Reads texels, of the level that fits.
    Plain(SamplerDescriptor),
    /// Compares a depth with those read, the nearest edge's outside of the image, through this filter.
    Compared(DepthCompare, Filter),
}

/// The samplers of a device, one for each [`Sampling`] asked. There are a few tens of these in all, where a
/// driver may allow 4,000 samplers: none is destroyed before the device.
#[derive(Debug, Default)]
pub(super) struct Samplers(HashMap<Sampling, vk::Sampler>);

impl Samplers {
    /// Destroys them all, with the device, whose groups are gone.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(super) fn destroy(&mut self, device: &Device) {
        for (_, sampler) in self.0.drain() {
            // SAFETY: the GPU works no more.
            unsafe { device.raw.destroy_sampler(sampler, None) };
        }
    }
}

impl Device {
    /// The sampler of `sampling`, made if nobody asked for it before.
    ///
    /// # Errors
    ///
    /// [`Failure`]: nothing is made.
    #[expect(unsafe_code, reason = "a call of Vulkan's")]
    pub(crate) fn sampler(&self, sampling: Sampling) -> Result<Sampler, Failure> {
        let mut samplers = lock(&self.samplers);
        if let Some(&made) = samplers.0.get(&sampling) {
            return Ok(Sampler(made));
        }
        // SAFETY: nothing is asked of the caller but filters and modes that every device has.
        let made = unsafe { self.raw.create_sampler(&described(sampling), None) }
            .map_err(|error| self.refused("creating a sampler", error))?;
        // By what it is, since those who ask for it alike share it.
        self.name(made, &format!("{sampling:?}"));
        samplers.0.insert(sampling, made);
        Ok(Sampler(made))
    }
}

/// `sampling`, in Vulkan's words.
fn described(sampling: Sampling) -> vk::SamplerCreateInfo<'static> {
    let filter = |filter| match filter {
        Filter::Nearest => vk::Filter::NEAREST,
        Filter::Linear => vk::Filter::LINEAR,
    };
    let address = |mode| match mode {
        AddressMode::Repeat => vk::SamplerAddressMode::REPEAT,
        AddressMode::MirrorRepeat => vk::SamplerAddressMode::MIRRORED_REPEAT,
        AddressMode::ClampToEdge => vk::SamplerAddressMode::CLAMP_TO_EDGE,
    };
    let edge = vk::SamplerAddressMode::CLAMP_TO_EDGE;
    // Every level that the image has.
    let info = vk::SamplerCreateInfo::default()
        .address_mode_w(edge)
        .max_lod(vk::LOD_CLAMP_NONE);
    match sampling {
        Sampling::Plain(plain) => info
            .mag_filter(filter(plain.mag_filter))
            .min_filter(filter(plain.min_filter))
            .mipmap_mode(match plain.min_filter {
                Filter::Nearest => vk::SamplerMipmapMode::NEAREST,
                Filter::Linear => vk::SamplerMipmapMode::LINEAR,
            })
            .address_mode_u(address(plain.address_u))
            .address_mode_v(address(plain.address_v)),
        Sampling::Compared(with, through) => info
            .mag_filter(filter(through))
            .min_filter(filter(through))
            .mipmap_mode(vk::SamplerMipmapMode::NEAREST)
            .address_mode_u(edge)
            .address_mode_v(edge)
            .compare_enable(true)
            .compare_op(compare(with)),
    }
}
