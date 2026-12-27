//! Vulkan's half on surfaces without a window (`VK_EXT_headless_surface`, which Mesa's drivers have),
//! under the validation layer where it is installed: a message from it fails the test. Each test runs
//! with `VK_EXT_swapchain_maintenance1` and without it, since a driver may not have it. What no driver
//! of CI's does, `stand_in` imitates.

mod stand_in;

use std::ptr::NonNull;
use std::sync::atomic::Ordering;
use std::time::Duration;

use raw_window_handle::{RawWindowHandle, WaylandDisplayHandle, WaylandWindowHandle};
use uwui::tree::Ui;

use super::super::tests::{one_over_the_other, words};
use super::super::upkeep::Upkeep;
use super::super::{self as gpu, Acquired, Configured, LAST_PATIENCE, PATIENCE, Taken};
use crate::statistics::Statistics;

use super::validation::Heard;
use super::*;
use stand_in::{
    COPIED, FLOATS, FORGETS, IDLE_WAITS, IN_VAIN, LOST, MADE, REFUSES, SILENT, UNSHOWN, UNTESTED,
    WINDOW,
};

const SIZE: [u32; 2] = [96, 64];

/// Vulkan opened for windows that are nowhere, and what is drawn into them. Dropped last, it fails its
/// test if the validation layer said something.
struct Nowhere {
    /// An interface that laid out `list`, with its fonts.
    ui: Ui,
    /// A few words.
    list: DisplayList,
    /// None once it is dropped.
    instance: Option<Instance>,
    heard: Heard,
    /// Whether something is to be left undestroyed, that a GPU which never answered may still use.
    keeps: bool,
}

impl Nowhere {
    /// Vulkan, with what `VK_EXT_swapchain_maintenance1` needs where `maintenance`.
    fn new(maintenance: bool) -> Self {
        Self::on(library(), maintenance)
    }

    /// As [`new`](Self::new), on the machine that `stand_in` imitates, as it is told to.
    fn imitated(maintenance: bool) -> Self {
        Self::on(stand_in::stand_in(), maintenance)
    }

    fn on(library: ash::Entry, maintenance: bool) -> Self {
        let heard = Heard::default();
        let platform = ext::headless_surface::NAME;
        let instance =
            instance::Instance::with(library, platform, maintenance, Heard::clone(&heard))
                .expect("Vulkan starts; CONTRIBUTING.md lists the drivers");
        let (ui, list) = words(SIZE);
        Self {
            ui,
            list,
            instance: Some(Rc::new(instance)),
            heard,
            keeps: false,
        }
    }

    fn window(&self) -> Window {
        window(self.instance.as_ref().expect("not dropped"))
    }

    fn open(&self) -> (Device, Chain) {
        Device::on(self.window(), Preference::LowPower, false).expect("a GPU draws")
    }

    /// Draws `image` whole, the person's list over the program's.
    fn draw(&self, device: &mut Device, image: &mut Image) {
        device
            .draw(image, self.ui.fonts(), &self.list, Some(&self.list), false)
            .expect("drawn whole");
        assert!(!device.lost());
    }

    /// A frame of `chain`, shown: its number.
    fn show(&self, device: &mut Device, chain: &mut Chain) -> u64 {
        let mut image = take(device, chain);
        self.draw(device, &mut image);
        let frame = image.frame;
        chain.present(device, image);
        assert!(!device.lost());
        frame
    }
}

impl Drop for Nowhere {
    fn drop(&mut self) {
        let instance = self.instance.take().and_then(Rc::into_inner);
        if std::thread::panicking() {
            return;
        }
        assert_eq!(
            instance.is_none(),
            self.keeps,
            "all that Vulkan made is destroyed first, unless it is to be kept"
        );
        drop(instance);
        let heard = self.heard.load(Ordering::Relaxed);
        assert_eq!(heard, 0, "the validation layer said something, above");
    }
}

/// Vulkan's library, as the driver is.
fn library() -> ash::Entry {
    // SAFETY: the library is the system's loader of Vulkan, whose start and end do as Vulkan says.
    unsafe { ash::Entry::load() }.expect("Vulkan's loader; CONTRIBUTING.md lists the drivers")
}

fn window(instance: &Instance) -> Window {
    let surfaces = ext::headless_surface::Instance::new(&instance.library, &instance.functions);
    // SAFETY: the instance is live, with this extension.
    let surface = unsafe { surfaces.create_headless_surface(&Default::default(), None) };
    Window {
        surface: surface.expect("made"),
        instance: Rc::clone(instance),
    }
}

/// Runs `test` as the driver is, then as on one without `VK_EXT_swapchain_maintenance1`.
fn with_and_without_maintenance(test: impl Fn(&Nowhere)) {
    for maintenance in [true, false] {
        eprintln!("with the maintenance's extension: {maintenance}");
        test(&Nowhere::new(maintenance));
    }
}

/// Takes the next image of `chain`, which gives one.
fn take(device: &Device, chain: &mut Chain) -> Image {
    match chain.take(device) {
        Taken::Image(image) | Taken::Suboptimal(image) => image,
        other => panic!("an image was to be given, not {other:?}"),
    }
}

fn configure(device: &Device, chain: &mut Chain, size: [u32; 2], translucent: bool) {
    match chain.configure(device, size, translucent) {
        Configured::Done => {}
        Configured::Late => panic!("the GPU is late"),
        Configured::Refused(refused) => panic!("{refused}"),
    }
}

/// Without this, a layer that is not heard would pass for one that has nothing to say.
#[test]
fn the_validation_layer_hears_what_is_never_destroyed() {
    let nowhere = Nowhere::new(true);
    let (device, chain) = nowhere.open();
    let info = vk::SemaphoreCreateInfo::default();
    // SAFETY: the device is live. The semaphore is left to the device's end, against Vulkan's rules,
    // which no driver minds.
    unsafe { device.open.functions.create_semaphore(&info, None) }.expect("made");
    drop((chain, device));
    let heard = nowhere.heard.swap(0, Ordering::Relaxed);
    if heard == 0 {
        assert!(
            std::env::var_os("VK_ADD_LAYER_PATH").is_none() || !cfg!(debug_assertions),
            "VK_ADD_LAYER_PATH names a folder that holds no validation layer"
        );
        eprintln!("skipped: no validation layer is installed, and none checks these tests");
    }
}

#[test]
fn at_most_two_frames_are_in_flight_and_each_present_gives_its_fence_back() {
    with_and_without_maintenance(|nowhere| {
        let (mut device, mut chain) = nowhere.open();
        assert!(matches!(chain.take(&device), Taken::Outdated));
        configure(&device, &mut chain, SIZE, false);
        let mut finished = 0;
        for expected in 1..=40 {
            let mut image = take(&device, &mut chain);
            assert_eq!(image.frame, expected);
            let open = &device.open;
            assert!(open.finished() >= finished, "a frame finished stays so");
            finished = open.finished();
            assert!(image.frame <= finished + 2, "{expected} beside {finished}");
            nowhere.draw(&mut device, &mut image);
            chain.present(&device, image);
        }
        let (images, presents) = chain.held().expect("configured");
        assert!(presents <= images + 1, "{presents} for {images} images");
        assert_eq!(presents == 0, device.open.maintenance.is_none());
    });
}

#[test]
fn an_image_drawn_and_not_shown_is_given_back() {
    with_and_without_maintenance(|nowhere| {
        let (mut device, mut chain) = nowhere.open();
        configure(&device, &mut chain, SIZE, false);
        nowhere.show(&mut device, &mut chain);
        let (images, _) = chain.held().expect("configured");
        let mut configured_again = 0;
        // More than the swap chain has: each that was not given back would lack to the next ones.
        for discarded in 0..2 * images {
            let mut image = take(&device, &mut chain);
            nowhere.draw(&mut device, &mut image);
            if chain.discard(image) {
                configure(&device, &mut chain, SIZE, false);
                configured_again += 1;
            }
            if discarded % 3 == 0 {
                nowhere.show(&mut device, &mut chain);
            }
        }
        // Not by the swap chain's handle, which a new one may take from one destroyed.
        let given_back = configured_again == 0;
        assert_eq!(given_back, device.open.maintenance.is_some());
        nowhere.show(&mut device, &mut chain);
    });
}

#[test]
fn an_image_drawn_in_part_is_given_back_and_no_present_waits_for_it() {
    with_and_without_maintenance(|nowhere| {
        let (mut device, mut chain) = nowhere.open();
        configure(&device, &mut chain, SIZE, false);
        for _ in 0..8 {
            // What `Device::draw` does where the renderer refuses the list.
            let image = take(&device, &mut chain);
            let open = &device.open;
            let slot = open.slot(image.frame);
            slot.record(&open.functions).expect("begun");
            turn(&open.functions, slot.commands, image.handle, ARRIVED, SHOWN);
            // SAFETY: the command buffer is being recorded.
            unsafe { open.functions.end_command_buffer(slot.commands) }.expect("ended");
            open.submit(image.frame, None, false).expect("submitted");
            if chain.discard(image) {
                configure(&device, &mut chain, SIZE, false);
            }
            nowhere.show(&mut device, &mut chain);
        }
    });
}

#[test]
fn a_window_resized_and_made_translucent_at_each_frame_keeps_drawing() {
    with_and_without_maintenance(|nowhere| {
        let (mut device, mut chain) = nowhere.open();
        for step in 0..24 {
            let size = [SIZE[0] + 7 * step, SIZE[1] + 160 - 5 * step];
            configure(&device, &mut chain, size, step % 2 == 0);
            let mut image = take(&device, &mut chain);
            assert_eq!([image.extent.width, image.extent.height], size);
            nowhere.draw(&mut device, &mut image);
            // Sometimes the next size comes before the image is shown.
            if step % 3 == 0 {
                chain.discard(image);
            } else {
                chain.present(&device, image);
            }
        }
        // A window whose size its images decide holds one pixel at least.
        configure(&device, &mut chain, [0, 0], false);
        nowhere.show(&mut device, &mut chain);
    });
}

#[test]
fn several_windows_share_the_device_and_close_with_their_frames_in_flight() {
    with_and_without_maintenance(|nowhere| {
        let (mut device, first) = nowhere.open();
        let mut chains = vec![first];
        for _ in 0..3 {
            chains.push(device.chain_of(nowhere.window()).expect("made"));
        }
        for chain in &mut chains {
            configure(&device, chain, SIZE, false);
        }
        let mut last = 0;
        while let Some(mut closing) = chains.pop() {
            for chain in &mut chains {
                let frame = nowhere.show(&mut device, chain);
                assert_eq!(
                    frame,
                    last + 1,
                    "every window's frames are numbered together"
                );
                last = nowhere.show(&mut device, chain);
            }
            // One closes just after its frame, another with an image that it did not show.
            let mut image = take(&device, &mut closing);
            nowhere.draw(&mut device, &mut image);
            last = image.frame;
            if chains.len().is_multiple_of(2) {
                closing.present(&device, image);
            } else {
                closing.discard(image);
            }
        }
    });
}

#[test]
fn a_windows_surface_is_made_again_while_its_frames_are_in_flight() {
    with_and_without_maintenance(|nowhere| {
        let (mut device, mut chain) = nowhere.open();
        for _ in 0..4 {
            configure(&device, &mut chain, SIZE, false);
            nowhere.show(&mut device, &mut chain);
            nowhere.show(&mut device, &mut chain);
            chain.replace(nowhere.window()).expect("made again");
            assert!(matches!(chain.take(&device), Taken::Outdated));
        }
    });
}

#[test]
fn a_device_lost_in_a_draw_gives_nothing_more_and_another_takes_its_place() {
    with_and_without_maintenance(|nowhere| {
        for lost_after in 0..4 {
            let (mut device, mut chain) = nowhere.open();
            let mut other = device.chain_of(nowhere.window()).expect("made");
            configure(&device, &mut chain, SIZE, false);
            configure(&device, &mut other, SIZE, false);
            for _ in 0..lost_after {
                nowhere.show(&mut device, &mut other);
                nowhere.show(&mut device, &mut chain);
            }
            let mut image = take(&device, &mut chain);
            device
                .draw(&mut image, nowhere.ui.fonts(), &nowhere.list, None, true)
                .expect("a loss is told by `lost` alone");
            assert!(device.lost());
            assert!(matches!(chain.take(&device), Taken::Late));
            assert!(matches!(other.take(&device), Taken::Late));
            drop((chain, other));
            let instance = device.close();
            assert!(Rc::ptr_eq(
                &instance,
                nowhere.instance.as_ref().expect("held")
            ));
        }
    });
}

#[test]
fn a_gpu_is_told_by_its_name_its_driver_and_vulkan() {
    let nowhere = Nowhere::new(true);
    let (device, chain) = nowhere.open();
    let described = device.described().to_owned();
    assert!(described.contains(", driver ") && described.ends_with(", Vulkan"));
    assert_eq!(device.software(), described.starts_with("llvmpipe"));
    drop((chain, device));
    // A GPU on the processor takes the place of none that was not.
    let again = Device::on(nowhere.window(), Preference::LowPower, true);
    let refused = again.err().map(|refused| refused.to_string());
    let on_the_processor = described.starts_with("llvmpipe");
    assert_eq!(refused.is_some(), on_the_processor, "{refused:?}");
    if let Some(refused) = refused {
        assert!(refused.contains("draws on the processor"), "{refused}");
    }
}

#[test]
fn a_platform_that_no_driver_draws_on_is_an_error() {
    let platform = c"VK_KHR_nowhere_surface";
    let opened = instance::Instance::with(library(), platform, true, Heard::default());
    let refused = opened.err().expect("refused").to_string();
    assert!(refused.contains("VK_KHR_nowhere_surface"), "{refused}");
}

/// A window opened after the device, or a surface made again, is asked whether the device draws into it:
/// where it does not, the window that has a surface keeps it.
#[test]
fn a_surface_that_the_device_cannot_draw_into_is_refused() {
    let nowhere = Nowhere::imitated(true);
    let (mut device, mut chain) = nowhere.open();
    configure(&device, &mut chain, SIZE, false);
    for (unfit, said) in [(&UNSHOWN, "cannot draw into"), (&FLOATS, "device's format")] {
        unfit.set(true);
        let opened = device.chain_of(nowhere.window()).err().expect("refused");
        let replaced = chain.replace(nowhere.window()).expect_err("refused");
        for refused in [opened, replaced] {
            assert!(refused.to_string().contains(said), "{refused}");
        }
        let first = Device::on(nowhere.window(), Preference::LowPower, false);
        let refused = first.err().expect("no GPU draws there").to_string();
        assert!(refused.contains("no GPU can draw"), "{refused}");
        unfit.set(false);
        nowhere.show(&mut device, &mut chain);
    }
}

/// On X11 a window has a size of its own, which its surface tells: the images take it whatever the
/// host asks, each time that they are made, and none is made while the window holds no pixel.
#[test]
fn the_images_take_the_size_of_an_x11_window_as_it_changes() {
    let nowhere = Nowhere::imitated(true);
    WINDOW.set(Some([200, 120]));
    let (mut device, mut chain) = nowhere.open();
    for size in [[200, 120], [320, 90], [31, 400]] {
        WINDOW.set(Some(size));
        configure(&device, &mut chain, SIZE, false);
        let mut image = take(&device, &mut chain);
        assert_eq!([image.extent.width, image.extent.height], size);
        nowhere.draw(&mut device, &mut image);
        chain.present(&device, image);
    }
    WINDOW.set(Some([0, 0]));
    let minimized = chain.configure(&device, SIZE, false);
    assert!(matches!(minimized, Configured::Late));
    WINDOW.set(Some([64, 48]));
    configure(&device, &mut chain, SIZE, false);
    nowhere.show(&mut device, &mut chain);
}

#[test]
fn a_swap_chain_takes_the_place_of_the_one_before_with_the_alpha_that_the_window_asks() {
    let nowhere = Nowhere::imitated(true);
    let (mut device, mut chain) = nowhere.open();
    assert!(chain.offers_translucency());
    for (at, translucent) in [false, true, true, false].into_iter().enumerate() {
        configure(&device, &mut chain, SIZE, translucent);
        let made = MADE.take();
        let [made] = &made[..] else {
            panic!("{} swap chains made for one", made.len());
        };
        assert_eq!(made.replaces, at > 0);
        let premultiplied = made.alpha == vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED;
        assert_eq!(premultiplied, translucent);
        nowhere.show(&mut device, &mut chain);
    }
}

/// The pixels of `image`, drawn by `device` and not shown yet, row after row: red, green and blue.
fn pixels(device: &Device, image: &Image) -> Vec<[u8; 3]> {
    let open = &device.open;
    let (functions, instance) = (&open.functions, &open.instance.functions);
    let vk::Extent2D { width, height } = image.extent;
    let length = u64::from(width * height * 4);
    let copied = Use {
        layout: vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
        access: vk::AccessFlags::TRANSFER_READ,
        stage: vk::PipelineStageFlags::TRANSFER,
    };
    // SAFETY: all is made here on the live device, used while it lives, and destroyed once the queue is
    // idle, which this thread alone uses. The image was made to be copied, its frame was submitted before,
    // and it goes back to the layout that its frame left it in. The buffer holds four bytes for each of its
    // pixels, in memory that the program sees, bound whole, mapped for the copy alone.
    let read = unsafe {
        let info = vk::BufferCreateInfo::default()
            .size(length)
            .usage(vk::BufferUsageFlags::TRANSFER_DST);
        let buffer = functions.create_buffer(&info, None).expect("made");
        let needs = functions.get_buffer_memory_requirements(buffer);
        let seen = vk::MemoryPropertyFlags::HOST_VISIBLE | vk::MemoryPropertyFlags::HOST_COHERENT;
        let kinds = instance.get_physical_device_memory_properties(open.physical);
        let kind = (0..kinds.memory_type_count)
            .find(|&kind| {
                needs.memory_type_bits >> kind & 1 == 1
                    && kinds.memory_types[kind as usize]
                        .property_flags
                        .contains(seen)
            })
            .expect("Vulkan promises one");
        let info = vk::MemoryAllocateInfo::default()
            .allocation_size(needs.size)
            .memory_type_index(kind);
        let memory = functions.allocate_memory(&info, None).expect("given");
        functions
            .bind_buffer_memory(buffer, memory, 0)
            .expect("bound");
        let info = vk::CommandPoolCreateInfo::default().queue_family_index(open.family);
        let pool = functions.create_command_pool(&info, None).expect("made");
        let info = vk::CommandBufferAllocateInfo::default()
            .command_pool(pool)
            .command_buffer_count(1);
        let recorded = functions.allocate_command_buffers(&info).expect("given");
        let commands = recorded[0];
        functions
            .begin_command_buffer(commands, &vk::CommandBufferBeginInfo::default())
            .expect("begun");
        turn(functions, commands, image.handle, SHOWN, copied);
        let whole = vk::BufferImageCopy::default()
            .image_subresource(vk::ImageSubresourceLayers {
                aspect_mask: vk::ImageAspectFlags::COLOR,
                layer_count: 1,
                ..Default::default()
            })
            .image_extent(image.extent.into());
        functions.cmd_copy_image_to_buffer(commands, image.handle, copied.layout, buffer, &[whole]);
        turn(functions, commands, image.handle, copied, SHOWN);
        functions.end_command_buffer(commands).expect("ended");
        let submission = [vk::SubmitInfo::default().command_buffers(&recorded)];
        functions
            .queue_submit(open.queue, &submission, vk::Fence::null())
            .and_then(|()| functions.queue_wait_idle(open.queue))
            .expect("copied");
        let mapped = functions
            .map_memory(memory, 0, length, vk::MemoryMapFlags::empty())
            .expect("mapped");
        let read = std::slice::from_raw_parts(mapped.cast::<[u8; 4]>(), length as usize / 4);
        let read = read.to_vec();
        functions.destroy_command_pool(pool, None);
        functions.destroy_buffer(buffer, None);
        functions.free_memory(memory, None);
        read
    };
    let first_is_red = device.format.0 == vk::Format::R8G8B8A8_UNORM;
    let in_order = |[first, green, last, _]: [u8; 4]| match first_is_red {
        true => [first, green, last],
        false => [last, green, first],
    };
    read.into_iter().map(in_order).collect()
}

/// What the person's roots draw comes over what the program draws, which shows around it.
#[test]
fn the_persons_list_is_drawn_over_the_programs() {
    let nowhere = Nowhere::imitated(true);
    COPIED.set(true);
    let (mut device, mut chain) = nowhere.open();
    configure(&device, &mut chain, SIZE, false);
    let ([program, person], expected) = one_over_the_other(SIZE);
    let mut image = take(&device, &mut chain);
    device
        .draw(
            &mut image,
            nowhere.ui.fonts(),
            &program,
            Some(&person),
            false,
        )
        .expect("drawn whole");
    let read = pixels(&device, &image);
    let middle = SIZE[1] / 2 * SIZE[0];
    let [first, last] = [SIZE[0] / 4, SIZE[0] * 3 / 4].map(|at| read[(middle + at) as usize]);
    assert_eq!([first, last], expected);
    chain.discard(image);
}

/// The program records a frame while the GPU draws the one before: the third alone waits.
#[test]
fn a_second_frame_is_begun_while_the_gpu_draws_the_first() {
    let nowhere = Nowhere::imitated(true);
    let (mut device, mut chain) = nowhere.open();
    configure(&device, &mut chain, SIZE, false);
    SILENT.set(true);
    nowhere.show(&mut device, &mut chain);
    nowhere.show(&mut device, &mut chain);
    let third = chain.take(&device);
    SILENT.set(false);
    assert!(matches!(third, Taken::Late), "{third:?}");
    assert!(!device.lost());
    nowhere.show(&mut device, &mut chain);
}

/// The host's own surface of a window that is nowhere, of images of [`SIZE`], and its device.
fn hosted(nowhere: &Nowhere) -> (gpu::Device, gpu::Surface) {
    use raw_window_handle::{WebDisplayHandle, WebWindowHandle};
    let (device, chain) = nowhere.open();
    let surface = gpu::Surface {
        chain,
        statistics: Statistics::default(),
        // Those of none: a test that makes the surface again would need its window's.
        handles: (
            RawDisplayHandle::Web(WebDisplayHandle::new()),
            raw_window_handle::RawWindowHandle::Web(WebWindowHandle::new(1)),
        ),
        upkeep: Upkeep::new(SIZE),
    };
    (hosted_on(device), surface)
}

fn hosted_on(interface: Device) -> gpu::Device {
    gpu::Device {
        interface,
        lose_at_draw: false,
        refusals: 0,
    }
}

/// What the rules of a surface ask reaches its chain: its size, its alpha, and an image that a driver
/// takes back or not, however many are not shown.
#[test]
fn a_windows_surface_gives_images_as_its_host_asks_them_however_many_are_not_shown() {
    for maintenance in [true, false] {
        let nowhere = Nowhere::imitated(maintenance);
        let (mut device, mut surface) = hosted(&nowhere);
        for step in 0..12 {
            let (size, translucent) = ([SIZE[0] + step / 6, SIZE[1]], step / 3 % 2 == 1);
            surface.resize(size);
            MADE.take();
            let image = match surface.acquire(&device, translucent) {
                Ok(Acquired::Image(image)) => image,
                other => panic!("an image was to be given, not {other:?}"),
            };
            assert_eq!([image.extent.width, image.extent.height], size);
            let made = MADE.take().pop().map(|made| made.alpha);
            // A swap chain is made where something changed, or without the driver's help each time.
            assert_eq!(made.is_some(), step % 3 == 0 || !maintenance, "at {step}");
            if let Some(alpha) = made {
                let premultiplied = alpha == vk::CompositeAlphaFlagsKHR::PRE_MULTIPLIED;
                assert_eq!(premultiplied, translucent);
            }
            let (drawn, result) = device.draw(image, nowhere.ui.fonts(), &nowhere.list, None);
            result.expect("drawn whole");
            surface.discard(drawn, &device);
        }
        drop((surface, device));
    }
}

/// A card's device lost, the processor does not take its place; its own, it does. Where a card draws
/// these tests, it replaces either.
#[test]
fn the_processor_replaces_no_card() {
    for software in [true, false] {
        let nowhere = Nowhere::imitated(true);
        let (mut device, chain) = nowhere.open();
        let processor = device.software;
        device.software = software;
        drop(chain);
        let mut lost = hosted_on(device).let_go();
        assert_eq!(lost.hardware, !software);
        assert!(
            lost.instance.is_some(),
            "the first attempt opens through it"
        );
        let window = gpu::Remade {
            handles: (
                RawDisplayHandle::Wayland(WaylandDisplayHandle::new(NonNull::dangling())),
                RawWindowHandle::Wayland(WaylandWindowHandle::new(NonNull::dangling())),
            ),
            size: SIZE,
        };
        // SAFETY: nothing reads the two handles: the first attempt opens through the lost device's
        // instance, whose stand-in makes a surface without a window.
        match unsafe { lost.replace(&[window]) } {
            Ok((device, surfaces)) => {
                assert!(software || !processor, "the processor replaces a card");
                drop((surfaces, device));
            }
            Err(refused) => {
                assert!(processor && !software, "{refused}");
                let refused = refused.to_string();
                assert!(refused.contains("draws on the processor"), "{refused}");
            }
        }
    }
}

/// A present that says that its swap chain or its surface is over: no image is asked of it after, which
/// Vulkan might give or not.
#[test]
fn a_present_refused_is_told_as_the_next_image_is_asked_for() {
    for (maintenance, refusal) in [
        (true, vk::Result::ERROR_OUT_OF_DATE_KHR),
        (true, vk::Result::ERROR_SURFACE_LOST_KHR),
        (false, vk::Result::ERROR_OUT_OF_DATE_KHR),
        (false, vk::Result::ERROR_SURFACE_LOST_KHR),
    ] {
        let nowhere = Nowhere::imitated(maintenance);
        let (mut device, mut chain) = nowhere.open();
        configure(&device, &mut chain, SIZE, false);
        nowhere.show(&mut device, &mut chain);
        REFUSES.set(Some(refusal));
        nowhere.show(&mut device, &mut chain);
        for _ in 0..2 {
            let told = match chain.take(&device) {
                Taken::Outdated => vk::Result::ERROR_OUT_OF_DATE_KHR,
                Taken::Lost => vk::Result::ERROR_SURFACE_LOST_KHR,
                other => panic!("{other:?} after a present refused"),
            };
            assert_eq!(told, refusal);
        }
        configure(&device, &mut chain, SIZE, false);
        nowhere.show(&mut device, &mut chain);
    }
}

#[test]
fn a_window_is_not_configured_while_the_gpu_is_late() {
    let nowhere = Nowhere::imitated(true);
    let (mut device, mut chain) = nowhere.open();
    configure(&device, &mut chain, SIZE, false);
    nowhere.show(&mut device, &mut chain);
    MADE.take();
    SILENT.set(true);
    let late = chain.configure(&device, SIZE, false);
    SILENT.set(false);
    assert!(matches!(late, Configured::Late));
    assert!(MADE.take().is_empty(), "made over images still in use");
    configure(&device, &mut chain, SIZE, false);
    nowhere.show(&mut device, &mut chain);
}

/// A device that Vulkan says is lost does nothing more: all that it used is destroyed, though no wait
/// says that it finished.
#[test]
fn what_a_lost_device_used_is_destroyed_with_it() {
    for maintenance in [true, false] {
        let nowhere = Nowhere::imitated(maintenance);
        let (mut device, mut chain) = nowhere.open();
        let mut other = device.chain_of(nowhere.window()).expect("made");
        for chain in [&mut chain, &mut other] {
            configure(&device, chain, SIZE, false);
            nowhere.show(&mut device, chain);
        }
        LOST.set(true);
        let refused = chain.configure(&device, SIZE, false);
        assert!(matches!(refused, Configured::Refused(_)));
        assert!(device.lost());
    }
}

/// A driver that leaves the fences of the presents unsignaled is waited for once, then asked no more.
#[test]
fn a_driver_that_tells_no_present_s_end_is_waited_for_once() {
    let nowhere = Nowhere::imitated(true);
    FORGETS.set(true);
    let (mut device, mut chain) = nowhere.open();
    if device.open.maintenance.is_none() {
        eprintln!("skipped: no driver here tells the end of a present");
        return;
    }
    let mut other = device.chain_of(nowhere.window()).expect("made");
    for chain in [&mut chain, &mut other] {
        configure(&device, chain, SIZE, false);
        nowhere.show(&mut device, chain);
        nowhere.show(&mut device, chain);
    }
    assert_eq!(IN_VAIN.get(), Duration::ZERO);
    for _ in 0..3 {
        configure(&device, &mut chain, SIZE, false);
        for _ in 0..10 {
            nowhere.show(&mut device, &mut chain);
        }
        let (_, presents) = chain.held().expect("configured");
        assert_eq!(presents, 0, "asked again");
    }
    drop((chain, other, device));
    let waited = IN_VAIN.get();
    assert!(waited > PATIENCE / 2 && waited <= PATIENCE, "{waited:?}");
}

/// Such a driver is known by the presents that pile up, before any wait.
#[test]
fn the_fences_that_a_driver_never_signals_are_bounded() {
    let nowhere = Nowhere::imitated(true);
    FORGETS.set(true);
    let (mut device, mut chain) = nowhere.open();
    configure(&device, &mut chain, SIZE, false);
    for _ in 0..100 {
        nowhere.show(&mut device, &mut chain);
        let (images, presents) = chain.held().expect("configured");
        assert!(presents <= 2 * images, "{presents} for {images} images");
    }
    configure(&device, &mut chain, SIZE, false);
    nowhere.show(&mut device, &mut chain);
    drop((chain, device));
    assert_eq!(IN_VAIN.get(), Duration::ZERO);
}

/// What it was given is kept until the process ends, and the program ends within one wait, however many
/// windows it has.
#[test]
fn a_gpu_that_never_answers_is_waited_for_once() {
    for maintenance in [true, false] {
        let mut nowhere = Nowhere::imitated(maintenance);
        nowhere.keeps = true;
        let (mut device, first) = nowhere.open();
        let mut chains = vec![first];
        for _ in 0..2 {
            chains.push(device.chain_of(nowhere.window()).expect("made"));
        }
        for chain in &mut chains {
            configure(&device, chain, SIZE, false);
            nowhere.show(&mut device, chain);
        }
        IDLE_WAITS.set(0);
        SILENT.set(true);
        drop(chains);
        assert!(device.lost());
        drop(device);
        let waited = IN_VAIN.get();
        assert!(
            waited > LAST_PATIENCE / 2 && waited <= LAST_PATIENCE,
            "{waited:?}"
        );
        assert_eq!(IDLE_WAITS.get(), 0, "a wait without a limit");
    }
}

#[test]
fn a_gpu_says_whether_its_driver_passed_vulkan_s_tests() {
    let nowhere = Nowhere::imitated(true);
    let instance = nowhere.instance.as_ref().expect("not dropped");
    // SAFETY: the instance is live, and the call only reads what its GPUs are.
    let found = unsafe { instance.functions.enumerate_physical_devices() }.expect("listed");
    let passed = |&physical| Gpu::read(instance, physical).is_some_and(|gpu| gpu.conformant);
    assert!(found.iter().any(passed));
    UNTESTED.set(true);
    assert!(!found.iter().any(passed));
}
