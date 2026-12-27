//! Functions that stand in for Vulkan's own, between a renderer and the driver, and tell the machine's
//! GPU for a discrete card. Where all its memory is one, as that of CI's driver, which draws on the
//! processor, it is told for the machine's, and the card's own is another. The driver then draws as a
//! card does, what each draw reads copied before its pass.
//!
//! What they keep is a thread's own: a test and its renderers run on one.

#![expect(
    unsafe_code,
    non_snake_case,
    reason = "the functions are Vulkan's, by its names, called through its pointers"
)]

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_void};

use ash::vk;
use uwui_render::vulkan::GetInstanceProcAddr;

/// What gives a renderer the functions that it finds, from the library's own.
pub type Through = fn(GetInstanceProcAddr) -> GetInstanceProcAddr;

/// Whose memory a renderer allocated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Memory {
    Card,
    Machine,
}

thread_local! {
    static STATE: State = const { State {
        instance: Cell::new(None),
        device: Cell::new(None),
        properties: Cell::new(None),
        memory: Cell::new(None),
        of_buffer: Cell::new(None),
        of_image: Cell::new(None),
        allocate: Cell::new(None),
        own: Cell::new(0),
        added: Cell::new(u32::MAX),
        allocated: RefCell::new(Vec::new()),
    } };
}

/// The functions behind those that stand in, and what these kept.
struct State {
    instance: Cell<Option<GetInstanceProcAddr>>,
    device: Cell<Option<vk::PFN_vkGetDeviceProcAddr>>,
    properties: Cell<Option<vk::PFN_vkGetPhysicalDeviceProperties>>,
    memory: Cell<Option<vk::PFN_vkGetPhysicalDeviceMemoryProperties>>,
    of_buffer: Cell<Option<vk::PFN_vkGetBufferMemoryRequirements>>,
    of_image: Cell<Option<vk::PFN_vkGetImageMemoryRequirements>>,
    allocate: Cell<Option<vk::PFN_vkAllocateMemory>>,
    /// The types of memory told for the card's own, a bit each.
    own: Cell<u32>,
    /// The first type that the driver does not have: from it, each is the driver's first.
    added: Cell<u32>,
    allocated: RefCell<Vec<Memory>>,
}

/// What finds the functions that stand in, before `own`, the library's.
pub fn stand_in(own: GetInstanceProcAddr) -> GetInstanceProcAddr {
    STATE.with(|state| {
        state.instance.set(Some(own));
        state.allocated.take();
    });
    find
}

/// Whose memory was allocated, in order, since the last time it was taken.
pub fn take_allocated() -> Vec<Memory> {
    STATE.with(|state| state.allocated.take())
}

type Any = unsafe extern "system" fn();

/// `vkGetInstanceProcAddr`, which finds this file's functions, and the library's others.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn find(instance: *mut c_void, name: *const c_char) -> Option<Any> {
    let own = STATE.with(|state| state.instance.get())?;
    // SAFETY: the caller's word, which is the same. The function found by a name is of the type that
    // Vulkan gives that name, and so is the one that stands in for it, which goes back to who asked for
    // it by that name.
    unsafe {
        let found = own(instance, name)?;
        STATE.with(|state| {
            Some(match CStr::from_ptr(name).to_bytes() {
                b"vkGetDeviceProcAddr" => {
                    let own = std::mem::transmute::<Any, vk::PFN_vkGetDeviceProcAddr>(found);
                    state.device.set(Some(own));
                    std::mem::transmute::<vk::PFN_vkGetDeviceProcAddr, Any>(find_of_device)
                }
                b"vkGetPhysicalDeviceProperties" => {
                    let own =
                        std::mem::transmute::<Any, vk::PFN_vkGetPhysicalDeviceProperties>(found);
                    state.properties.set(Some(own));
                    std::mem::transmute::<vk::PFN_vkGetPhysicalDeviceProperties, Any>(
                        vkGetPhysicalDeviceProperties,
                    )
                }
                b"vkGetPhysicalDeviceMemoryProperties" => {
                    let own = std::mem::transmute::<Any, vk::PFN_vkGetPhysicalDeviceMemoryProperties>(
                        found,
                    );
                    state.memory.set(Some(own));
                    std::mem::transmute::<vk::PFN_vkGetPhysicalDeviceMemoryProperties, Any>(
                        vkGetPhysicalDeviceMemoryProperties,
                    )
                }
                _ => found,
            })
        })
    }
}

/// `vkGetDeviceProcAddr`, which finds this file's functions, and the others behind them.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn find_of_device(
    device: vk::Device,
    name: *const c_char,
) -> vk::PFN_vkVoidFunction {
    let own = STATE.with(|state| state.device.get())?;
    // SAFETY: as in `find`.
    unsafe {
        let found = own(device, name)?;
        STATE.with(|state| {
            Some(match CStr::from_ptr(name).to_bytes() {
                b"vkGetBufferMemoryRequirements" => {
                    let own =
                        std::mem::transmute::<Any, vk::PFN_vkGetBufferMemoryRequirements>(found);
                    state.of_buffer.set(Some(own));
                    std::mem::transmute::<vk::PFN_vkGetBufferMemoryRequirements, Any>(
                        vkGetBufferMemoryRequirements,
                    )
                }
                b"vkGetImageMemoryRequirements" => {
                    let own =
                        std::mem::transmute::<Any, vk::PFN_vkGetImageMemoryRequirements>(found);
                    state.of_image.set(Some(own));
                    std::mem::transmute::<vk::PFN_vkGetImageMemoryRequirements, Any>(
                        vkGetImageMemoryRequirements,
                    )
                }
                b"vkAllocateMemory" => {
                    let own = std::mem::transmute::<Any, vk::PFN_vkAllocateMemory>(found);
                    state.allocate.set(Some(own));
                    std::mem::transmute::<vk::PFN_vkAllocateMemory, Any>(vkAllocateMemory)
                }
                _ => found,
            })
        })
    }
}

/// Tells a discrete card.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkGetPhysicalDeviceProperties(
    gpu: vk::PhysicalDevice,
    properties: *mut vk::PhysicalDeviceProperties,
) {
    let own = STATE.with(|state| state.properties.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same: `properties` is theirs to be written.
    unsafe {
        own(gpu, properties);
        (*properties).device_type = vk::PhysicalDeviceType::DISCRETE_GPU;
    }
}

/// Tells the types of a card: the driver's if there is one that the processor does not reach; else the
/// driver's for the machine's memory, and two more for the card's own, of which the processor reaches
/// one, as a card's driver tells.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkGetPhysicalDeviceMemoryProperties(
    gpu: vk::PhysicalDevice,
    memory: *mut vk::PhysicalDeviceMemoryProperties,
) {
    let own = STATE.with(|state| state.memory.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same: `memory` is theirs to be written, and to be read
    // once it is.
    let memory = unsafe {
        own(gpu, memory);
        &mut *memory
    };
    let own = vk::MemoryPropertyFlags::DEVICE_LOCAL;
    let reached = vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
    let count = memory.memory_type_count as usize;
    let mut added = u32::MAX;
    if memory.memory_types[..count]
        .iter()
        .all(|kind| kind.property_flags.contains(reached))
    {
        for kind in &mut memory.memory_types[..count] {
            kind.property_flags &= !own;
        }
        for (at, property_flags) in [(count, own), (count + 1, own | reached)] {
            memory.memory_types[at] = vk::MemoryType {
                property_flags,
                heap_index: memory.memory_types[0].heap_index,
            };
        }
        added = memory.memory_type_count;
        memory.memory_type_count += 2;
    }
    let types = memory.memory_types_as_slice().iter().enumerate();
    let owned = types.filter(|(_, kind)| kind.property_flags.contains(own));
    STATE.with(|state| {
        state.own.set(owned.fold(0, |bits, (at, _)| bits | 1 << at));
        state.added.set(added);
    });
}

/// Lets what the driver's first type holds be of the two added too, which are that type.
///
/// # Safety
///
/// `needs` is live, and no other reference to it is.
unsafe fn or_of_the_card(needs: *mut vk::MemoryRequirements) {
    // SAFETY: the caller's word.
    let bits = unsafe { &mut (*needs).memory_type_bits };
    let added = STATE.with(|state| state.added.get());
    if added != u32::MAX && *bits & 1 != 0 {
        *bits |= 0b11 << added;
    }
}

/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkGetBufferMemoryRequirements(
    device: vk::Device,
    buffer: vk::Buffer,
    needs: *mut vk::MemoryRequirements,
) {
    let own = STATE.with(|state| state.of_buffer.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same: `needs` is theirs to be written.
    unsafe {
        own(device, buffer, needs);
        or_of_the_card(needs);
    }
}

/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkGetImageMemoryRequirements(
    device: vk::Device,
    image: vk::Image,
    needs: *mut vk::MemoryRequirements,
) {
    let own = STATE.with(|state| state.of_image.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word, which is the same: `needs` is theirs to be written.
    unsafe {
        own(device, image, needs);
        or_of_the_card(needs);
    }
}

/// Keeps whose memory it allocates, of the driver's first type in place of one that was added.
///
/// # Safety
///
/// As Vulkan's.
unsafe extern "system" fn vkAllocateMemory(
    device: vk::Device,
    info: *const vk::MemoryAllocateInfo<'_>,
    allocator: *const vk::AllocationCallbacks<'_>,
    memory: *mut vk::DeviceMemory,
) -> vk::Result {
    let own = STATE.with(|state| state.allocate.get());
    let own = own.expect("found before it is called");
    // SAFETY: the caller's word: `info` is live.
    let mut info = unsafe { *info };
    STATE.with(|state| {
        let whose = match state.own.get() & 1 << info.memory_type_index {
            0 => Memory::Machine,
            _ => Memory::Card,
        };
        state.allocated.borrow_mut().push(whose);
        if info.memory_type_index >= state.added.get() {
            info.memory_type_index = 0;
        }
    });
    // SAFETY: the caller's word, which is the same but for a type of memory that this file alone told,
    // in place of which goes the one that it stands for.
    unsafe { own(device, &raw const info, allocator, memory) }
}
