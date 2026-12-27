//! Vulkan's half on surfaces without a window (`VK_EXT_headless_surface`, which Mesa's drivers have),
//! under the validation layer where it is installed: a message from it fails the test. Each test runs
//! with `VK_EXT_swapchain_maintenance1` and without it, since a driver may not have it.

use std::sync::atomic::Ordering;

use uwui::host::{TargetId, TargetSize};
use uwui::tree::{Element, RootSettings, Ui};

use super::super::{Configured, Taken};
use super::validation::Heard;
use super::*;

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
}

impl Nowhere {
    /// Vulkan, with what `VK_EXT_swapchain_maintenance1` needs where `maintenance`.
    fn new(maintenance: bool) -> Self {
        let heard = Heard::default();
        let platform = ext::headless_surface::NAME;
        let instance = instance::Instance::with(platform, maintenance, Heard::clone(&heard))
            .expect("Vulkan starts; CONTRIBUTING.md lists the drivers");
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new(SIZE, 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let root = ui.add_root("main", RootSettings::on(TargetId::MAIN), |s| s);
        ui.build(root, 0, |children| {
            children.add("words", Element::label("A few words"), |_| {});
        });
        let (list, _) = ui.frame(TargetId::MAIN);
        assert!(!list.is_empty(), "the words are drawn");
        Self {
            ui,
            list,
            instance: Some(Rc::new(instance)),
            heard,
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
        assert!(
            instance.is_some(),
            "all that Vulkan made is destroyed first"
        );
        drop(instance);
        let heard = self.heard.load(Ordering::Relaxed);
        assert_eq!(heard, 0, "the validation layer said something, above");
    }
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
    let opened = instance::Instance::with(c"VK_KHR_nowhere_surface", true, Heard::default());
    let refused = opened.err().expect("refused").to_string();
    assert!(refused.contains("VK_KHR_nowhere_surface"), "{refused}");
}
