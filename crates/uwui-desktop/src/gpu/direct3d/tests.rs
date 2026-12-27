//! Direct3D's half on windows of Windows' own, small and never activated, under Direct3D's debug layer
//! and DXGI's where they are installed: a message that the test did not mean fails it. One test at a time
//! has a device: Direct3D has one for each GPU in a program.

use std::num::NonZeroIsize;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use raw_window_handle::{Win32WindowHandle, WindowsDisplayHandle};
use uwui::host::{TargetId, WindowFrame};
use uwui::tree::Ui;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_FENCE_FLAG_NONE, ID3D12CommandQueue, ID3D12Fence, ID3D12Resource,
};
use windows_sys::Win32::Graphics::Dwm::DwmFlush;
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SetWindowPos,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};
use windows_sys::w;

use super::super::tests::{one_over_the_other, words};
use super::super::{Configured, FRAMES, LAST_PATIENCE, Taken};
use super::debug_layer::TOLD;
use super::*;

const SIZE: [u32; 2] = [192, 128];

/// Where a window is on the desktop, above the others: one test looks at what shows there.
const PLACE: [i32; 2] = [40, 40];

/// How many images a window has.
const IMAGES: u32 = 3;

/// How long a slow machine is waited for, where the host would put a frame off after a second.
const SLOW: Duration = Duration::from_secs(10);

/// The desktop, for one test at a time, and what is drawn on it. Dropped last, it fails its test if a
/// debug layer said something.
struct Desk {
    /// An interface that laid out `list`, with its fonts.
    ui: Ui,
    /// A few words.
    list: DisplayList,
    /// The same in a window that the list draws first.
    framed: DisplayList,
    instance: Instance,
    _alone: MutexGuard<'static, ()>,
}

/// A window of a class that Windows has, which reads no message.
struct Window(windows_sys::Win32::Foundation::HWND);

impl Window {
    fn new() -> Self {
        Self::at(PLACE)
    }

    /// Several, side by side: Windows may be late to show the images of one that another covers.
    fn beside<const COUNT: usize>() -> [Self; COUNT] {
        std::array::from_fn(|nth| Self::at([PLACE[0] + nth as i32 * SIZE[0] as i32, PLACE[1]]))
    }

    fn at([left, top]: [i32; 2]) -> Self {
        let [width, height] = SIZE.map(|side| side as i32);
        // SAFETY: the class is Windows' own, and the window has no parent, no menu and no parameter.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                w!("STATIC"),
                std::ptr::null(),
                WS_POPUP | WS_VISIBLE,
                left,
                top,
                width,
                height,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!window.is_null(), "a window opens");
        Self(window)
    }

    /// Gives the window another size, its images left as they are.
    fn resize(&self, size: [u32; 2]) {
        let [width, height] = size.map(|side| side as i32);
        let kept = SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE;
        // SAFETY: the window is this thread's, open, and no other is named.
        let resized =
            unsafe { SetWindowPos(self.0, std::ptr::null_mut(), 0, 0, width, height, kept) };
        assert_ne!(resized, 0, "the window takes a size");
    }

    fn handles(&self) -> Handles {
        let window = NonZeroIsize::new(self.0 as isize).expect("not null");
        (
            RawDisplayHandle::Windows(WindowsDisplayHandle::new()),
            RawWindowHandle::Win32(Win32WindowHandle::new(window)),
        )
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // SAFETY: the window is this thread's, closed once.
        unsafe { DestroyWindow(self.0) };
    }
}

impl Desk {
    fn new() -> Self {
        static ALONE: Mutex<()> = Mutex::new(());
        let alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
        TOLD.store(0, Ordering::Relaxed);
        let (mut ui, list) = words(SIZE);
        let mut frame = WindowFrame::new("a window");
        frame.platform_frame = true;
        ui.set_window_frame(TargetId::MAIN, Some(frame));
        let (framed, _) = ui.frame(TargetId::MAIN);
        let display = RawDisplayHandle::Windows(WindowsDisplayHandle::new());
        Self {
            ui,
            list,
            framed,
            instance: instance(display).expect("DXGI starts"),
            _alone: alone,
        }
    }

    fn open(&self) -> Device {
        Device::new(self.instance.clone(), Preference::LowPower, false).expect("a GPU draws")
    }

    /// Draws `image` whole, the person's list over the program's.
    fn draw(&self, device: &mut Device, image: &mut Image) {
        device
            .draw(image, self.ui.fonts(), &self.list, Some(&self.list), false)
            .expect("drawn whole");
        assert!(!device.lost());
    }

    /// A frame of `chain`, shown.
    fn show(&self, device: &mut Device, chain: &mut Chain) {
        let mut image = take(device, chain);
        self.draw(device, &mut image);
        chain.present(device, image);
        assert!(!device.lost());
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            let told = TOLD.load(Ordering::Relaxed);
            assert_eq!(told, 0, "a debug layer said something, above");
        }
    }
}

/// The chain of `window`, which outlives it.
fn chain(device: &Device, window: &Window) -> Chain {
    // SAFETY: each test drops its windows after what draws into them, declared before.
    unsafe { device.chain(window.handles()) }.expect("made")
}

/// What `ask` gives, asked again while the GPU is late.
fn in_time<T>(device: &Device, mut ask: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(given) = ask() {
            return given;
        }
        assert!(!device.lost());
        assert!(start.elapsed() < SLOW, "the GPU does not answer");
    }
}

/// Takes the next image of `chain`, which gives one.
fn take(device: &Device, chain: &mut Chain) -> Image {
    in_time(device, || match chain.take(device) {
        Taken::Image(image) => Some(image),
        Taken::Late => None,
        other => panic!("an image was to be given, not {other:?}"),
    })
}

/// Configures `chain` for images of `size`: why DXGI refused, if it did.
fn refusal(device: &Device, chain: &mut Chain, size: [u32; 2]) -> Option<String> {
    in_time(device, || match chain.configure(device, size, false) {
        Configured::Done => Some(None),
        Configured::Late => None,
        Configured::Refused(refused) => Some(Some(refused)),
    })
}

fn configure(device: &Device, chain: &mut Chain, size: [u32; 2]) {
    assert_eq!(refusal(device, chain, size), None);
}

fn size_of_image(buffer: &ID3D12Resource) -> [u32; 2] {
    // SAFETY: the image is live, and this call only reads what it is.
    let made = unsafe { buffer.GetDesc() };
    [made.Width as u32, made.Height]
}

/// The test did wrong on purpose: a debug layer said so, where they are installed. Without this, a layer
/// that is not heard would pass for one that has nothing to say.
fn told_of_a_mistake() {
    if TOLD.swap(0, Ordering::Relaxed) > 0 {
        return;
    }
    let system = std::env::var("SystemRoot").expect("Windows' folder");
    let layer = std::path::Path::new(&system).join("System32/d3d12SDKLayers.dll");
    assert!(
        !layer.exists() || !cfg!(debug_assertions),
        "the debug layers are installed, and are not heard"
    );
    eprintln!("skipped: no debug layer is installed, and none checks these tests");
}

#[test]
fn the_debug_layer_hears_an_image_shown_as_it_was_drawn() {
    let desk = Desk::new();
    let window = Window::new();
    let device = desk.open();
    let mut chain = chain(&device, &window);
    configure(&device, &mut chain, SIZE);
    let image = take(&device, &mut chain);
    let open = &device.open;
    let frame = open.begin().expect("begun").expect("in time");
    let (shown, drawn) = (
        D3D12_RESOURCE_STATE_PRESENT,
        D3D12_RESOURCE_STATE_RENDER_TARGET,
    );
    // SAFETY: the frame was just begun, and the image is the device's. It is said to be in a state in
    // which it is not, against Direct3D's rules, which no driver minds here: nothing draws.
    unsafe { open.turn(&image.buffer, drawn, shown) };
    open.submit(frame, false).expect("submitted");
    chain.discard(image);
    drop((chain, device));
    told_of_a_mistake();
}

/// As it refuses to resize images of which one is held, which the host never asks: the surface is then
/// given up, and made again.
#[test]
fn what_dxgi_refuses_loses_no_device_and_the_window_is_made_again() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    configure(&device, &mut chain, SIZE);
    desk.show(&mut device, &mut chain);
    let image = take(&device, &mut chain);
    let wider = [2 * SIZE[0], SIZE[1]];
    assert!(refusal(&device, &mut chain, wider).is_some());
    assert!(!device.lost());
    told_of_a_mistake();
    chain.discard(image);
    // SAFETY: the window is the chain's, still open.
    unsafe { chain.remake(&device, window.handles()) }.expect("made again");
    configure(&device, &mut chain, wider);
    desk.show(&mut device, &mut chain);
}

#[test]
fn at_most_two_frames_are_in_flight_and_each_present_has_its_number() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    assert!(matches!(chain.take(&device), Taken::Outdated));
    assert_eq!(chain.last_present(), None);
    configure(&device, &mut chain, SIZE);
    let first = chain.last_present().expect("numbered");
    let mut passed = 0;
    for shown in 1..=40 {
        let mut image = take(&device, &mut chain);
        assert!(device.open.passed() >= passed, "a frame finished stays so");
        passed = device.open.passed();
        assert!(
            u64::from(shown) <= passed + FRAMES as u64,
            "{shown} beside {passed}"
        );
        desk.draw(&mut device, &mut image);
        chain.present(&device, image);
        assert_eq!(chain.last_present(), Some(first + shown));
    }
    // What a display tells of its refreshes is its own, or nothing: the call alone is tried.
    assert!(chain.reading().is_some());
}

#[test]
fn an_image_drawn_and_not_shown_is_given_again() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    configure(&device, &mut chain, SIZE);
    desk.show(&mut device, &mut chain);
    // More than the window has images, and than its queue has room: each that was not given back would
    // lack to the next ones.
    for discarded in 0..4 * IMAGES {
        let mut image = take(&device, &mut chain);
        let given = image.buffer.clone();
        desk.draw(&mut device, &mut image);
        assert!(!chain.discard(image), "the window keeps its images");
        let mut image = take(&device, &mut chain);
        assert_eq!(image.buffer, given);
        drop(given);
        if discarded % 3 == 0 {
            desk.draw(&mut device, &mut image);
            chain.present(&device, image);
        } else {
            chain.discard(image);
        }
    }
    configure(&device, &mut chain, SIZE);
    desk.show(&mut device, &mut chain);
}

#[test]
fn an_image_drawn_in_part_is_not_shown_and_the_next_frame_is_whole() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    configure(&device, &mut chain, SIZE);
    for _ in 0..8 {
        // What `Device::draw` does where the renderer refuses the list.
        let image = take(&device, &mut chain);
        let open = &device.open;
        let frame = open.begin().expect("begun").expect("in time");
        let (shown, drawn) = (
            D3D12_RESOURCE_STATE_PRESENT,
            D3D12_RESOURCE_STATE_RENDER_TARGET,
        );
        // SAFETY: the frame was just begun, and the image is the device's, in the state of an image
        // shown or never used, which its swap chain keeps.
        unsafe {
            open.turn(&image.buffer, shown, drawn);
            open.turn(&image.buffer, drawn, shown);
        }
        open.submit(frame, false).expect("submitted");
        chain.discard(image);
        desk.show(&mut device, &mut chain);
    }
}

#[test]
fn a_window_resized_at_each_frame_keeps_drawing() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    let mut first = None;
    for step in 0..24 {
        let size = [SIZE[0] + 7 * step, SIZE[1] + 160 - 5 * step];
        configure(&device, &mut chain, size);
        let made = chain.held().expect("made").clone();
        assert_eq!(*first.get_or_insert(made.clone()), made, "resized in place");
        let mut image = take(&device, &mut chain);
        assert_eq!(size_of_image(&image.buffer), size);
        desk.draw(&mut device, &mut image);
        // Sometimes the next size comes before the image is shown.
        if step % 3 == 0 {
            chain.discard(image);
        } else {
            chain.present(&device, image);
        }
    }
    drop(first);
    // One pixel at least.
    configure(&device, &mut chain, [0, 0]);
    let image = take(&device, &mut chain);
    assert_eq!(size_of_image(&image.buffer), [1, 1]);
    chain.discard(image);
    desk.show(&mut device, &mut chain);
}

/// While its images wait to be resized, a window that grew shows its own color past their edges.
#[test]
fn a_window_is_shown_with_its_color_around_its_images() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    configure(&device, &mut chain, SIZE);
    let around = |chain: &Chain| {
        // SAFETY: the swap chain is live, and this call only reads its color.
        let color = unsafe { chain.held().expect("made").GetBackgroundColor() }.expect("told");
        [color.r, color.g, color.b]
    };
    desk.show(&mut device, &mut chain);
    assert_eq!(around(&chain), [0.0; 3], "the list draws no window");
    let mut image = take(&device, &mut chain);
    device
        .draw(&mut image, desk.ui.fonts(), &desk.framed, None, false)
        .expect("drawn");
    chain.present(&device, image);
    let color = desk.framed.window().expect("drawn").background;
    let expected = [color.r, color.g, color.b].map(choice::encoded);
    assert_ne!(expected, [0.0; 3]);
    assert_eq!(around(&chain), expected);
}

/// What the desktop shows of `size` pixels from a window's place, each of the red, the green and the
/// blue, once Windows has put together all that it was given.
fn on_the_desktop([width, height]: [u32; 2]) -> Vec<[u8; 3]> {
    let (across, down) = (width as i32, height as i32);
    let mut read = vec![[0_u8; 4]; (width * height) as usize];
    let mut layout = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: across,
            // From the top down.
            biHeight: -down,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..BITMAPINFOHEADER::default()
        },
        ..BITMAPINFO::default()
    };
    // SAFETY: each object is made here, used while it lives and let go once. The bitmap is taken out of
    // the memory's context before it is read, into as many pixels of four bytes as it has.
    let lines = unsafe {
        DwmFlush();
        let desktop = GetDC(std::ptr::null_mut());
        let memory = CreateCompatibleDC(desktop);
        let bitmap = CreateCompatibleBitmap(desktop, across, down);
        let before = SelectObject(memory, bitmap);
        let copied = BitBlt(
            memory, 0, 0, across, down, desktop, PLACE[0], PLACE[1], SRCCOPY,
        );
        SelectObject(memory, before);
        let lines = GetDIBits(
            memory,
            bitmap,
            0,
            height,
            read.as_mut_ptr().cast(),
            &mut layout,
            DIB_RGB_COLORS,
        );
        DeleteObject(bitmap);
        DeleteDC(memory);
        ReleaseDC(std::ptr::null_mut(), desktop);
        if copied == 0 { 0 } else { lines }
    };
    assert_eq!(lines, down, "the desktop is read");
    read.into_iter().map(|[b, g, r, _]| [r, g, b]).collect()
}

/// As a person drags a window's border: until the next image, the last one stays as it is, neither
/// stretched nor moved, and the window's color fills what the window gained.
#[test]
fn a_window_that_grew_shows_its_image_as_it_was() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    configure(&device, &mut chain, SIZE);
    let mut image = take(&device, &mut chain);
    device
        .draw(&mut image, desk.ui.fonts(), &desk.framed, None, false)
        .expect("drawn");
    chain.present(&device, image);
    let color = desk.framed.window().expect("drawn").background;
    let color = [color.r, color.g, color.b].map(|linear| choice::encoded(linear) * 255.0);
    let plain = |pixel: &[u8; 3]| {
        std::iter::zip(pixel, color).all(|(&is, was)| (f32::from(is) - was).abs() < 1.5)
    };
    // What shows of `size` pixels, once the words do and the pixel at `place` has the window's color.
    let shown = |size: [u32; 2], place: [u32; 2]| {
        let start = Instant::now();
        loop {
            let read = on_the_desktop(size);
            let pixel = read[(place[1] * size[0] + place[0]) as usize];
            let words = read.iter().filter(|pixel| !plain(pixel)).count();
            if plain(&pixel) && words > 50 {
                return read;
            }
            assert!(
                start.elapsed() < SLOW,
                "{pixel:?} shows, not {color:?}, and {words} pixels of the words"
            );
        }
    };
    // Near the image's last corner, where the list draws the window alone.
    let before = shown(SIZE, SIZE.map(|side| side - 6));
    let larger = [SIZE[0] + 100, SIZE[1] + 60];
    window.resize(larger);
    let after = shown(larger, larger.map(|side| side - 6));
    let kept = after
        .chunks(larger[0] as usize)
        .take(SIZE[1] as usize)
        .flat_map(|line| &line[..SIZE[0] as usize]);
    assert!(kept.eq(&before), "the image is not as it was");
}

/// What the person's roots draw comes over what the program draws, which shows around it.
#[test]
fn the_persons_list_is_drawn_over_the_programs() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    configure(&device, &mut chain, SIZE);
    let ([program, person], expected) = one_over_the_other(SIZE);
    let mut image = take(&device, &mut chain);
    device
        .draw(&mut image, desk.ui.fonts(), &program, Some(&person), false)
        .expect("drawn whole");
    chain.present(&device, image);
    let start = Instant::now();
    loop {
        let read = on_the_desktop(SIZE);
        let middle = SIZE[1] / 2 * SIZE[0];
        let [first, last] = [SIZE[0] / 4, SIZE[0] * 3 / 4].map(|at| read[(middle + at) as usize]);
        if [first, last] == expected {
            break;
        }
        assert!(
            start.elapsed() < SLOW,
            "{first:?} and {last:?} show, not {expected:?}"
        );
    }
}

#[test]
fn several_windows_share_the_device_and_close_with_their_frames_in_flight() {
    let desk = Desk::new();
    let windows = Window::beside::<4>();
    let mut device = desk.open();
    let mut chains: Vec<_> = windows
        .iter()
        .map(|window| chain(&device, window))
        .collect();
    for chain in &mut chains {
        configure(&device, chain, SIZE);
    }
    while let Some(mut closing) = chains.pop() {
        for chain in &mut chains {
            desk.show(&mut device, chain);
            desk.show(&mut device, chain);
        }
        // One closes just after its frame, another with an image that it did not show.
        let mut image = take(&device, &mut closing);
        desk.draw(&mut device, &mut image);
        if chains.len().is_multiple_of(2) {
            closing.present(&device, image);
        } else {
            closing.discard(image);
        }
    }
}

#[test]
fn a_windows_swap_chain_is_made_again_while_its_frames_are_in_flight() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    for _ in 0..4 {
        configure(&device, &mut chain, SIZE);
        desk.show(&mut device, &mut chain);
        desk.show(&mut device, &mut chain);
        // SAFETY: the window is the chain's, still open.
        unsafe { chain.remake(&device, window.handles()) }.expect("made again");
        assert!(matches!(chain.take(&device), Taken::Outdated));
    }
}

/// Direct3D opens a GPU again only once every object of its lost device is let go: one that is not would
/// fail the next device.
#[test]
fn a_device_lost_in_a_draw_gives_nothing_more_and_another_takes_its_place() {
    let desk = Desk::new();
    let windows = Window::beside::<2>();
    for lost_after in 0..4 {
        let mut device = desk.open();
        let [mut first, mut second] = windows.each_ref().map(|window| chain(&device, window));
        configure(&device, &mut first, SIZE);
        configure(&device, &mut second, SIZE);
        for _ in 0..lost_after {
            desk.show(&mut device, &mut second);
            desk.show(&mut device, &mut first);
        }
        let mut image = take(&device, &mut first);
        device
            .draw(&mut image, desk.ui.fonts(), &desk.list, None, true)
            .expect("a loss is told by `lost` alone");
        assert!(device.lost());
        drop(image);
        assert!(matches!(first.take(&device), Taken::Late));
        assert!(matches!(second.take(&device), Taken::Late));
        let software = device.software();
        drop((first, second));
        let instance = device.close();
        // Never on the processor after a GPU: refused where the lost device was not on it alone.
        let again = Device::new(instance, Preference::LowPower, !software).expect("another opens");
        assert!(!again.lost());
    }
}

#[test]
fn a_gpu_is_told_by_its_name_its_driver_and_direct3d() {
    let desk = Desk::new();
    let device = desk.open();
    let described = device.described().to_owned();
    assert!(described.contains(", driver ") && described.ends_with(", Direct3D 12"));
    let on_the_processor = described.starts_with("Microsoft Basic Render Driver");
    assert_eq!(device.software(), on_the_processor, "{described}");
    drop(device);
    // The processor takes the place of no GPU.
    let again = Device::new(desk.instance.clone(), Preference::LowPower, true);
    let refused = again.err().map(|refused| refused.to_string());
    assert_eq!(refused.is_some(), on_the_processor, "{refused:?}");
    if let Some(refused) = refused {
        assert!(refused.contains("draws on the processor"), "{refused}");
    }
}

#[test]
fn a_wait_for_the_gpu_ends_at_its_limit_and_the_next_one_is_not_misled() {
    let desk = Desk::new();
    let device = desk.open();
    let open = &device.open;
    // A mark that nothing gives the queue yet.
    let start = Instant::now();
    let limit = Duration::from_millis(5);
    assert_eq!(open.reached(1, limit), Ok(false));
    assert!(start.elapsed() >= limit);
    // Its event, signaled late by the first of these, ends the wait of another: what the GPU has passed
    // is looked at again.
    for _ in 0..8 {
        assert_eq!(open.drained(SLOW), Ok(true));
    }
    assert_eq!(open.passed(), 8);
}

/// A GPU that answers nothing more: its queue waits for a mark, which it is given as this is dropped.
struct Silence {
    queue: ID3D12CommandQueue,
    mark: ID3D12Fence,
}

impl Silence {
    /// Silences the GPU of `open`, once it is done with what it was given.
    fn of(open: &Open) -> Self {
        assert_eq!(open.drained(SLOW), Ok(true));
        let queue = open.queue.clone();
        // SAFETY: the device and its queue are live, and the queue is done with the fence before this lets
        // it go.
        let mark: ID3D12Fence = unsafe {
            let mark = open.device.CreateFence(0, D3D12_FENCE_FLAG_NONE);
            let mark = mark.expect("a fence is made");
            queue.Wait(&mark, 1).expect("the queue waits");
            mark
        };
        Self { queue, mark }
    }
}

impl Drop for Silence {
    fn drop(&mut self) {
        let start = Instant::now();
        // SAFETY: the queue and the fence are live. The queue is waited for, to have passed all that it
        // was given meanwhile.
        unsafe {
            let given = self
                .mark
                .Signal(1)
                .and_then(|()| self.queue.Signal(&self.mark, 2));
            while given.is_ok() && self.mark.GetCompletedValue() < 2 && start.elapsed() < SLOW {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

/// The fence of a device taken away reads its greatest number, which it may do before the device says
/// why. All that was made with it is to be let go: Direct3D would not open its GPU again.
#[test]
fn a_loss_that_the_fence_alone_tells_is_no_silence() {
    let desk = Desk::new();
    let window = Window::new();
    let mut device = desk.open();
    let mut chain = chain(&device, &window);
    configure(&device, &mut chain, SIZE);
    desk.show(&mut device, &mut chain);
    // The marks given from here on wait: the fence keeps the number that the test gives it.
    let silence = Silence::of(&device.open);
    // SAFETY: the fence is live.
    unsafe { device.open.fence().Signal(u64::MAX) }.expect("signaled");
    assert!(device.open.done(), "nothing is kept");
    assert!(device.lost());
    drop(silence);
}

/// What such a GPU may still use is kept until the process ends, its device too, without which the test
/// that loses a device could open no other: this one runs itself again, in a process of its own.
#[test]
fn a_gpu_that_never_answers_is_waited_for_once() {
    const ALONE: &str = "UWUI_TEST_ALONE";
    let desk = Desk::new();
    if std::env::var_os(ALONE).is_none() {
        let name = "gpu::direct3d::tests::a_gpu_that_never_answers_is_waited_for_once";
        let output = std::process::Command::new(std::env::current_exe().expect("this program"))
            .args(["--exact", name, "--nocapture"])
            .env(ALONE, "1")
            .output()
            .expect("it runs again");
        let said = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && said.contains("1 passed"),
            "{}\n{said}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    let windows = Window::beside::<4>();
    let mut device = desk.open();
    let mut chains = windows.each_ref().map(|window| chain(&device, window));
    for chain in &mut chains {
        configure(&device, chain, SIZE);
        desk.show(&mut device, chain);
    }
    let silence = Silence::of(&device.open);
    // Frames are put off, none lost. Those drawn meanwhile are not shown: DXGI may wait there.
    let mut drawn = 0;
    while let Taken::Image(mut image) = chains[0].take(&device) {
        desk.draw(&mut device, &mut image);
        chains[0].discard(image);
        drawn += 1;
        assert!(drawn <= FRAMES, "a third frame is in flight");
    }
    let late = chains[0].configure(&device, SIZE, false);
    assert!(matches!(late, Configured::Late));
    assert!(!device.lost());
    // The last wait is one for all that is let go, the windows and the device.
    let open = Rc::downgrade(&device.open);
    let start = Instant::now();
    drop((chains, device));
    let waited = start.elapsed();
    assert!(
        waited >= LAST_PATIENCE && waited < 2 * LAST_PATIENCE,
        "{waited:?}"
    );
    assert_eq!(open.strong_count(), windows.len() + 1, "all is kept");
    drop(silence);
    let open = open.upgrade().expect("kept");
    open.messages.tell();
}

#[test]
fn a_window_of_another_system_is_an_error() {
    let desk = Desk::new();
    let device = desk.open();
    let (display, _) = Window::new().handles();
    let elsewhere = RawWindowHandle::Web(raw_window_handle::WebWindowHandle::new(1));
    // SAFETY: a window that is not Windows' is refused before anything is asked of it.
    let refused = unsafe { device.chain((display, elsewhere)) }.err();
    let refused = refused.expect("refused").to_string();
    assert!(refused.contains("windows of Windows' alone"), "{refused}");
}
