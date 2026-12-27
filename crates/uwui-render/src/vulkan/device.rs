//! The device that a host lends: its functions, its memory, and the objects that the renderer makes
//! with it, each destroyed when it is dropped.

use std::sync::Arc;

use ash::prelude::VkResult;
use ash::vk::{self, Handle};

use super::{GetInstanceProcAddr, LentDevice};
use crate::error::Error;

/// The flags of the types of memory that any device may be asked for; a type that has another one,
/// protected or a vendor's own, asks for a feature that the host may not have turned on.
const PLAIN_MEMORY: vk::MemoryPropertyFlags = vk::MemoryPropertyFlags::from_raw(
    vk::MemoryPropertyFlags::DEVICE_LOCAL.as_raw()
        | vk::MemoryPropertyFlags::HOST_VISIBLE.as_raw()
        | vk::MemoryPropertyFlags::HOST_COHERENT.as_raw()
        | vk::MemoryPropertyFlags::HOST_CACHED.as_raw(),
);

/// The flags of a memory that the processor writes in place, without a flush: every device has such a
/// type for a buffer.
pub(super) const WRITTEN_IN_PLACE: vk::MemoryPropertyFlags = vk::MemoryPropertyFlags::from_raw(
    vk::MemoryPropertyFlags::HOST_VISIBLE.as_raw()
        | vk::MemoryPropertyFlags::HOST_COHERENT.as_raw(),
);

/// A lent device, and what the renderer asks of it once.
pub(super) struct Device {
    functions: ash::Device,
    memory: vk::PhysicalDeviceMemoryProperties,
    /// Whether the GPU has a memory [of its own](apart), which the processor writes slowly or not at
    /// all: what a draw reads is then written in the machine's, and copied.
    pub(super) apart: bool,
    /// The largest target it draws into, in pixels a side.
    pub(super) largest_target: u32,
    /// The most bytes that a shader reads of one storage buffer.
    pub(super) largest_store: u64,
    /// How its queue counts time; none where it does not.
    pub(super) clock: Option<Clock>,
}

/// Whose memory an object is put in, where there is room.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Near {
    /// The GPU's own, for what it reads or draws into.
    Gpu,
    /// The machine's, for what the processor writes.
    Processor,
}

/// How a queue's timestamps count time.
#[derive(Clone, Copy)]
pub(super) struct Clock {
    /// Nanoseconds per tick.
    period: f64,
    /// The bits of a timestamp that count; the others are to be left out.
    counted: u64,
}

impl Clock {
    /// The nanoseconds from the timestamp `start` to `end`, whose count may have started again from
    /// zero between them.
    pub(super) fn nanoseconds(self, start: u64, end: u64) -> f64 {
        (end.wrapping_sub(start) & self.counted) as f64 * self.period
    }
}

impl Device {
    /// The device `lent`, its functions loaded and its limits read.
    ///
    /// # Safety
    ///
    /// `lent` is as [`LentDevice`] asks, and stays so until what is made with the device is dropped.
    ///
    /// # Panics
    ///
    /// If it has no queue family `lent.queue_family`.
    pub(super) unsafe fn load(lent: &LentDevice) -> Result<Arc<Self>, Error> {
        // SAFETY: the two types are one function pointer under two names: `vk::Instance` is a
        // transparent wrapper of a pointer, as `*mut c_void` is one, and the rest is the same.
        let get_instance_proc_addr = unsafe {
            std::mem::transmute::<GetInstanceProcAddr, vk::PFN_vkGetInstanceProcAddr>(
                lent.get_instance_proc_addr,
            )
        };
        let library = ash::StaticFn {
            get_instance_proc_addr,
        };
        let physical = vk::PhysicalDevice::from_raw(lent.physical_device);
        // SAFETY: the caller's word: the function is Vulkan's, and the instance live and its own.
        let instance =
            unsafe { ash::Instance::load(&library, vk::Instance::from_raw(lent.instance)) };
        // SAFETY: the caller's word: the physical device is that instance's, which is live. These
        // three calls only read what it is.
        let (properties, families, memory) = unsafe {
            (
                instance.get_physical_device_properties(physical),
                instance.get_physical_device_queue_family_properties(physical),
                instance.get_physical_device_memory_properties(physical),
            )
        };
        if properties.api_version < vk::API_VERSION_1_1 {
            return Err(Error::Refused {
                label: "canvas".to_owned(),
                message: "the device is of Vulkan 1.0, and the canvas needs 1.1".to_owned(),
            });
        }
        let family = families
            .get(lent.queue_family as usize)
            .expect("the queue family lent is one of the device's");
        let limits = &properties.limits;
        let period = f64::from(limits.timestamp_period);
        let clock = match family.timestamp_valid_bits {
            bits @ 1..=64 if period > 0.0 => Some(Clock {
                period,
                counted: u64::MAX >> (64 - bits),
            }),
            _ => None,
        };
        Ok(Arc::new(Self {
            // SAFETY: the caller's word: the device is live and made from that instance.
            functions: unsafe {
                ash::Device::load(instance.fp_v1_0(), vk::Device::from_raw(lent.device))
            },
            apart: apart(properties.device_type, &memory),
            memory,
            largest_target: limits
                .max_framebuffer_width
                .min(limits.max_framebuffer_height),
            largest_store: u64::from(limits.max_storage_buffer_range),
            clock,
        }))
    }

    /// Its functions.
    pub(super) fn functions(&self) -> &ash::Device {
        &self.functions
    }

    /// The object `label` that the device has just `made`, or why it was refused; destroyed with
    /// `destroy` when it is dropped.
    ///
    /// # Safety
    ///
    /// `made` comes from this device and has no other owner, and `destroy` is the function of
    /// Vulkan's that destroys an object of its type.
    pub(super) unsafe fn own<T: Copy>(
        self: &Arc<Self>,
        label: &str,
        made: VkResult<T>,
        destroy: Destroy<T>,
    ) -> Result<Owned<T>, Error> {
        match made {
            Ok(object) => Ok(Owned {
                device: Arc::clone(self),
                object,
                destroy,
            }),
            Err(result) => Err(refused(label, result)),
        }
    }

    /// Memory for the object `label`, as it `needs`, of a type that has the flags `kind`: `near` the
    /// one that is named where there is one, else another, the next one tried where the one before is
    /// full.
    pub(super) fn allocate(
        self: &Arc<Self>,
        label: &str,
        needs: vk::MemoryRequirements,
        kind: vk::MemoryPropertyFlags,
        near: Near,
    ) -> Result<Owned<vk::DeviceMemory>, Error> {
        let mut result = vk::Result::ERROR_OUT_OF_DEVICE_MEMORY;
        for index in memory_types(&self.memory, needs, kind, near) {
            let info = vk::MemoryAllocateInfo::default()
                .allocation_size(needs.size)
                .memory_type_index(index);
            // SAFETY: the device is live, the type is one of its own, whose heap can hold the size,
            // and needs no feature turned on (`PLAIN_MEMORY`).
            match unsafe { self.functions.allocate_memory(&info, None) } {
                Ok(memory) => {
                    // SAFETY: the memory was just allocated from this device, for this owner alone.
                    return unsafe { self.own(label, Ok(memory), ash::Device::free_memory) };
                }
                Err(refusal) => result = refusal,
            }
        }
        Err(refused(label, result))
    }
}

/// Whether a GPU of the kind `gpu`, of the types `memory`, has a memory of its own, apart from the
/// machine's: whether what the processor writes there crosses the bus between them.
///
/// A discrete card's does, though it may let the processor write it in place: such writes wait for the
/// card (`docs/measurements.md`, "G2, uwui's windows drawn by Vulkan itself on Linux"). An integrated
/// GPU and one on the processor share the machine's memory, where a copy would only cost. Vulkan does
/// not say where a virtual GPU's lies, nor one's of another kind: it is taken for a card's, since a copy
/// costs little. Where all that the processor reaches is the GPU's own, there is no other memory to
/// write in.
fn apart(gpu: vk::PhysicalDeviceType, memory: &vk::PhysicalDeviceMemoryProperties) -> bool {
    let shared = matches!(
        gpu,
        vk::PhysicalDeviceType::INTEGRATED_GPU | vk::PhysicalDeviceType::CPU
    );
    !shared
        && memory.memory_types_as_slice().iter().any(|kind| {
            let flags = kind.property_flags;
            flags.contains(WRITTEN_IN_PLACE)
                && PLAIN_MEMORY.contains(flags)
                && !flags.contains(vk::MemoryPropertyFlags::DEVICE_LOCAL)
        })
}

/// The types of `memory` that can hold what `needs` it with the flags `kind`: those `near` the one
/// named first, then the others, each in the device's order, which puts the fittest first.
fn memory_types(
    memory: &vk::PhysicalDeviceMemoryProperties,
    needs: vk::MemoryRequirements,
    kind: vk::MemoryPropertyFlags,
    near: Near,
) -> impl Iterator<Item = u32> {
    let flags = |index: u32| memory.memory_types[index as usize].property_flags;
    let first = move |&index: &u32| {
        flags(index).contains(vk::MemoryPropertyFlags::DEVICE_LOCAL) == (near == Near::Gpu)
    };
    let fits = move |&index: &u32| {
        let heap = memory.memory_types[index as usize].heap_index;
        needs.memory_type_bits & (1 << index) != 0
            && flags(index).contains(kind)
            && PLAIN_MEMORY.contains(flags(index))
            && memory.memory_heaps[heap as usize].size >= needs.size
    };
    let types = 0..memory.memory_type_count;
    let others = types.clone().filter(move |index| !first(index));
    types.filter(first).chain(others).filter(fits)
}

/// The function of Vulkan's that destroys an object of the type `T`.
type Destroy<T> = unsafe fn(&ash::Device, T, Option<&vk::AllocationCallbacks<'_>>);

/// An object of a lent device, destroyed when it is dropped.
pub(super) struct Owned<T: Copy> {
    device: Arc<Device>,
    object: T,
    destroy: Destroy<T>,
}

impl<T: Copy> Owned<T> {
    /// The object, live as long as its owner.
    pub(super) fn get(&self) -> T {
        self.object
    }
}

impl<T: Copy> Drop for Owned<T> {
    fn drop(&mut self) {
        // SAFETY: the object is this device's and this owner's alone, and the function destroys its
        // type (`Device::own`). The device is live and no longer uses the object: the host drops the
        // renderer only once the GPU has finished what it recorded, and before the device
        // (`CanvasRenderer::new`), and the renderer drops earlier only what no frame in flight
        // reads (`slots.rs`; `display_list.rs`, the atlas's pages), or what no frame has read.
        unsafe { (self.destroy)(&self.device.functions, self.object, None) };
    }
}

/// Why the device refused the object `label`, by the `result` that it answered.
pub(super) fn refused(label: &str, result: vk::Result) -> Error {
    let label = label.to_owned();
    match result {
        vk::Result::ERROR_DEVICE_LOST => Error::DeviceLost,
        vk::Result::ERROR_OUT_OF_HOST_MEMORY
        | vk::Result::ERROR_OUT_OF_DEVICE_MEMORY
        | vk::Result::ERROR_OUT_OF_POOL_MEMORY
        | vk::Result::ERROR_FRAGMENTED_POOL
        | vk::Result::ERROR_MEMORY_MAP_FAILED
        | vk::Result::ERROR_TOO_MANY_OBJECTS => Error::OutOfMemory { label },
        other => Error::Refused {
            label,
            message: other.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_result_of_vulkan_s_is_the_crate_s_error() {
        for result in [
            vk::Result::ERROR_OUT_OF_HOST_MEMORY,
            vk::Result::ERROR_OUT_OF_DEVICE_MEMORY,
            vk::Result::ERROR_TOO_MANY_OBJECTS,
        ] {
            assert!(matches!(
                refused("canvas", result),
                Error::OutOfMemory { label } if label == "canvas"
            ));
        }
        assert_eq!(
            refused("canvas", vk::Result::ERROR_DEVICE_LOST),
            Error::DeviceLost
        );
        assert!(matches!(
            refused("canvas", vk::Result::ERROR_UNKNOWN),
            Error::Refused { label, .. } if label == "canvas"
        ));
    }

    const OWN: vk::MemoryPropertyFlags = vk::MemoryPropertyFlags::DEVICE_LOCAL;
    const REACHED: vk::MemoryPropertyFlags = WRITTEN_IN_PLACE;
    const ASKED_FOR: vk::MemoryPropertyFlags = vk::MemoryPropertyFlags::DEVICE_COHERENT_AMD;

    /// The memory of a device of these types, each of a heap, of three heaps: the last one small.
    fn memory_of(types: &[(u32, vk::MemoryPropertyFlags)]) -> vk::PhysicalDeviceMemoryProperties {
        let mut memory = vk::PhysicalDeviceMemoryProperties {
            memory_type_count: types.len() as u32,
            memory_heap_count: 3,
            ..Default::default()
        };
        for (held, &(heap_index, property_flags)) in memory.memory_types.iter_mut().zip(types) {
            *held = vk::MemoryType {
                property_flags,
                heap_index,
            };
        }
        for (heap, size) in [(0, 1 << 34), (1, 1 << 34), (2, 1 << 28)] {
            memory.memory_heaps[heap].size = size;
        }
        memory
    }

    /// A card as those of AMD's are: its own memory, the machine's, a part of its own that the
    /// processor reaches, and the first two again, of a kind that a feature must turn on.
    fn card() -> vk::PhysicalDeviceMemoryProperties {
        memory_of(&[
            (0, OWN),
            (1, REACHED),
            (2, OWN | REACHED),
            (0, OWN | ASKED_FOR),
            (1, REACHED | ASKED_FOR),
        ])
    }

    #[test]
    fn a_gpu_is_apart_but_for_one_that_shares_the_machine_s_memory() {
        for (gpu, expected) in [
            (vk::PhysicalDeviceType::DISCRETE_GPU, true),
            (vk::PhysicalDeviceType::VIRTUAL_GPU, true),
            (vk::PhysicalDeviceType::OTHER, true),
            // Its driver tells the same types as a card's, though they are one memory.
            (vk::PhysicalDeviceType::INTEGRATED_GPU, false),
            (vk::PhysicalDeviceType::CPU, false),
        ] {
            assert_eq!(apart(gpu, &card()), expected, "{}", gpu.as_raw());
        }
        // No memory of the machine's that the renderer may write in: the GPU's own alone.
        let discrete = vk::PhysicalDeviceType::DISCRETE_GPU;
        for types in [
            &[(0, OWN), (0, OWN | REACHED)][..],
            &[(0, OWN | REACHED), (1, REACHED | ASKED_FOR)],
            &[
                (0, OWN | REACHED),
                (1, vk::MemoryPropertyFlags::HOST_VISIBLE),
            ],
        ] {
            assert!(!apart(discrete, &memory_of(types)));
        }
    }

    #[test]
    fn memory_is_of_the_one_asked_first_then_of_the_other_and_never_of_a_kind_to_turn_on() {
        let memory = card();
        let types = |size, memory_type_bits, kind, near| {
            let needs = vk::MemoryRequirements {
                size,
                alignment: 256,
                memory_type_bits,
            };
            memory_types(&memory, needs, kind, near).collect::<Vec<_>>()
        };
        let all = u32::MAX;
        let any = vk::MemoryPropertyFlags::empty();
        assert_eq!(types(1 << 20, all, REACHED, Near::Gpu), [2, 1]);
        assert_eq!(types(1 << 20, all, REACHED, Near::Processor), [1, 2]);
        assert_eq!(types(1 << 20, all, any, Near::Gpu), [0, 2, 1]);
        let too_small = types(1 << 29, all, REACHED, Near::Gpu);
        assert_eq!(too_small, [1], "a heap too small");
        let not_allowed = types(1 << 20, 0b1011, REACHED, Near::Gpu);
        assert_eq!(not_allowed, [1], "a type not allowed");
    }

    #[test]
    fn a_time_is_read_across_the_count_s_return_to_zero() {
        let clock = Clock {
            period: 10.0,
            counted: 0xff,
        };
        assert_eq!(clock.nanoseconds(3, 8), 50.0);
        // The bits beyond the eight counted are left out.
        assert_eq!(clock.nanoseconds(0x1fe, 0x03), 50.0);
    }
}
