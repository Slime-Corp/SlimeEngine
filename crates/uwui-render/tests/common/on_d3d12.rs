//! A bare Direct3D 12 device for `uwui-render`'s tests, as a host that is not the engine opens one,
//! with `windows`: the host of `uwui_render::d3d12`'s contract. It opens the device, submits,
//! waits, and puts resources in the states that the renderer asks for. It gives the shared tests
//! what every host of theirs does, by the same names.
//!
//! Direct3D's debug layer checks every call, and what the shaders read as they run (its GPU-based
//! validation). A device cannot be opened without it, and one that heard a message from it, a warning
//! too, fails its test as it closes. The crate's README says how Windows installs it.
//!
//! Direct3D gives a program one device for each adapter, whoever asks: the tests take it in turn,
//! or one would hear the other's messages, and lose the device that the other removes.

#![expect(unsafe_code, reason = "a host calls Direct3D, through windows")]

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::mem::ManuallyDrop;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, Once, PoisonError};

use slime_color::linear_to_srgb;
pub use uwui_render::Error;
use uwui_render::canvas::{Canvas, CanvasStats, MAX_CANVAS_ITEMS};
use uwui_render::d3d12::{
    CanvasRenderer, DrawContext, ImageView, LentDevice, Target, TargetFormat,
};
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, DXGI_PRESENT, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIAdapter1, IDXGIFactory6,
    IDXGIOutput, IDXGISwapChain1,
};
use windows::core::Interface;

use crate::images::{FloatImage, Image, f16s};
use crate::scene::{GREY, SIZE};

/// A format of the tests' images.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat {
    R8Unorm,
    Rgba8Unorm,
    Rgba8UnormSrgb,
    Bgra8Unorm,
    Bgra8UnormSrgb,
    Rgba16Float,
}

impl TextureFormat {
    /// The format of its views.
    fn viewed(self) -> DXGI_FORMAT {
        match self {
            Self::R8Unorm => DXGI_FORMAT_R8_UNORM,
            Self::Rgba8Unorm => DXGI_FORMAT_R8G8B8A8_UNORM,
            Self::Rgba8UnormSrgb => DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
            Self::Bgra8Unorm => DXGI_FORMAT_B8G8R8A8_UNORM,
            Self::Bgra8UnormSrgb => DXGI_FORMAT_B8G8R8A8_UNORM_SRGB,
            Self::Rgba16Float => DXGI_FORMAT_R16G16B16A16_FLOAT,
        }
    }

    /// The format that a texture of it is made in: an sRGB one is made typeless, as the renderer
    /// asks of its targets.
    fn made(self) -> DXGI_FORMAT {
        match self {
            Self::Rgba8UnormSrgb => DXGI_FORMAT_R8G8B8A8_TYPELESS,
            Self::Bgra8UnormSrgb => DXGI_FORMAT_B8G8R8A8_TYPELESS,
            _ => self.viewed(),
        }
    }

    /// The format in which the renderer draws into it.
    fn drawn(self) -> DXGI_FORMAT {
        match self {
            Self::Rgba8UnormSrgb => DXGI_FORMAT_R8G8B8A8_UNORM,
            Self::Bgra8UnormSrgb => DXGI_FORMAT_B8G8R8A8_UNORM,
            _ => self.viewed(),
        }
    }

    /// The renderer's name for it.
    pub fn target(self) -> TargetFormat {
        match self {
            Self::R8Unorm => panic!("the canvas draws into no target of one channel"),
            Self::Rgba8Unorm => TargetFormat::Rgba8Unorm,
            Self::Rgba8UnormSrgb => TargetFormat::Rgba8UnormSrgb,
            Self::Bgra8Unorm => TargetFormat::Bgra8Unorm,
            Self::Bgra8UnormSrgb => TargetFormat::Bgra8UnormSrgb,
            Self::Rgba16Float => TargetFormat::Rgba16Float,
        }
    }

    /// The bytes of a texel.
    fn size(self) -> u32 {
        match self {
            Self::R8Unorm => 1,
            Self::Rgba8Unorm | Self::Rgba8UnormSrgb | Self::Bgra8Unorm | Self::Bgra8UnormSrgb => 4,
            Self::Rgba16Float => 8,
        }
    }

    /// A texel of a target of it that is black and opaque.
    fn black(self) -> &'static [u8] {
        match self {
            Self::R8Unorm => &[0],
            Self::Rgba16Float => &[0, 0, 0, 0, 0, 0, 0x00, 0x3c],
            _ => &[0, 0, 0, 255],
        }
    }

    /// What a target of it is made to be cleared with: the color of the tests' windows, as the canvas
    /// mixes it. The debug layer warns of a window of another color, which is cleared more slowly.
    fn cleared_with(self) -> D3D12_CLEAR_VALUE {
        let [r, g, b] = [GREY.r, GREY.g, GREY.b].map(|value| match self {
            Self::Rgba16Float => value,
            _ => linear_to_srgb(value),
        });
        D3D12_CLEAR_VALUE {
            Format: self.drawn(),
            Anonymous: D3D12_CLEAR_VALUE_0 {
                Color: [r, g, b, GREY.a],
            },
        }
    }
}

/// The one device of the program, that a test holds while it has one open.
static DEVICE: Mutex<()> = Mutex::new(());

thread_local! {
    /// Whether this thread's test has one open: another would wait for it forever.
    static OPENED: Cell<bool> = const { Cell::new(false) };
}

/// The right to open the device, for one test at a time, whatever opens it: another library too,
/// which would share it.
pub struct Alone {
    _guard: MutexGuard<'static, ()>,
}

impl Alone {
    pub fn new() -> Self {
        assert!(!OPENED.replace(true), "a test opens one device at a time");
        let guard = DEVICE.lock().unwrap_or_else(PoisonError::into_inner);
        check_everything();
        Self { _guard: guard }
    }
}

impl Drop for Alone {
    fn drop(&mut self) {
        OPENED.set(false);
    }
}

/// An open device, its queue, and the frames submitted to it. All that is made with it holds it, so
/// that it closes last.
struct Open {
    device: ID3D12Device,
    /// The device that renderers are lent.
    lent: ID3D12Device,
    /// Where the debug layer speaks.
    messages: ID3D12InfoQueue,
    queue: ID3D12CommandQueue,
    /// The number of the last frame that the GPU has finished.
    done: ID3D12Fence,
    timestamp_frequency: u64,
    frames: RefCell<Frames>,
    /// Whether a window of any color is drawn ([`Bare::take_windows_of_any_color`]).
    any_color: Cell<bool>,
    // Last: the device is gone when another test opens it.
    _alone: Alone,
}

/// The frames of a device, numbered from 1.
#[derive(Default)]
struct Frames {
    /// The last one begun.
    last: u64,
    in_flight: VecDeque<Flight>,
}

/// A frame submitted, that the GPU was not seen to finish.
struct Flight {
    frame: u64,
    _commands: Commands,
}

/// A command list, and the memory of its commands.
struct Commands {
    list: ID3D12GraphicsCommandList,
    _memory: ID3D12CommandAllocator,
}

/// Turns on the debug layer for every device opened from now on, once for the program: a device open
/// meanwhile would be removed.
fn check_everything() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let mut debug: Option<ID3D12Debug1> = None;
        // SAFETY: the result is written for the call, and no device is open: `Alone` has just been
        // given, for the first time.
        unsafe {
            D3D12GetDebugInterface(&mut debug).expect(
                "Direct3D's debug layer must be installed, by Windows' optional feature \"Graphics \
                 Tools\"",
            );
            let debug = debug.expect("given");
            debug.EnableDebugLayer();
            debug.SetEnableGPUBasedValidation(true);
        }
    });
}

impl Open {
    /// Opens the most capable adapter, at the lowest feature level that the renderer draws with;
    /// `through` gives the device that renderers are lent, from the device's own.
    fn new(through: fn(&ID3D12Device) -> ID3D12Device) -> Self {
        let alone = Alone::new();
        // SAFETY: these calls make objects from descriptions that live for them, each with the device
        // just opened, and give them to their one owner.
        unsafe {
            let factory: IDXGIFactory6 = CreateDXGIFactory1().expect("DXGI starts");
            let adapter: IDXGIAdapter1 = factory
                .EnumAdapterByGpuPreference(0, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)
                .expect("Windows has an adapter, that of its own renderer at least");
            let mut device: Option<ID3D12Device> = None;
            D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_11_0, &mut device)
                .expect("the device opens");
            let device = device.expect("given");
            static SAID: Once = Once::new();
            SAID.call_once(|| {
                let name = adapter.GetDesc1().expect("described").Description;
                let end = name.iter().position(|&unit| unit == 0);
                let name = String::from_utf16_lossy(&name[..end.unwrap_or(name.len())]);
                println!("the tests draw on {name}");
            });
            let messages: ID3D12InfoQueue = device.cast().expect("the debug layer is on");
            messages.SetMessageCountLimit(u64::MAX).expect("unlimited");
            let queue: ID3D12CommandQueue = device
                .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC::default())
                .expect("a direct queue");
            Self {
                lent: through(&device),
                done: device.CreateFence(0, D3D12_FENCE_FLAG_NONE).expect("made"),
                timestamp_frequency: queue.GetTimestampFrequency().unwrap_or(0),
                messages,
                queue,
                frames: RefCell::default(),
                any_color: Cell::new(false),
                device,
                _alone: alone,
            }
        }
    }

    /// Sees which frames the GPU has finished, once it has finished all if `all`; gives the last one,
    /// or `u64::MAX` for a device removed.
    fn look(&self, all: bool) -> u64 {
        let mut frames = self.frames.borrow_mut();
        // SAFETY: the fence is live; without an event, the call returns once it has that value.
        let finished = unsafe {
            if let Some(last) = frames.in_flight.back()
                && all
                && self.done.GetCompletedValue() < last.frame
            {
                self.done
                    .SetEventOnCompletion(last.frame, HANDLE::default())
                    .expect("the GPU answers");
            }
            self.done.GetCompletedValue()
        };
        while frames
            .in_flight
            .pop_front_if(|flight| flight.frame <= finished)
            .is_some()
        {}
        finished
    }

    /// The errors and the warnings that the debug layer said since the last call.
    fn heard(&self) -> Vec<String> {
        // SAFETY: the queue of messages is live, of this thread alone while its device is; each
        // message is written in a buffer as long as it says, aligned for its structure, and its text
        // lies in that buffer, a nul at its end.
        unsafe {
            let count = self.messages.GetNumStoredMessages();
            let heard = (0..count).filter_map(|index| {
                let mut length = 0;
                self.messages
                    .GetMessage(index, None, &mut length)
                    .expect("measured");
                let mut buffer = vec![0_u64; length.div_ceil(size_of::<u64>())];
                let message = buffer.as_mut_ptr().cast::<D3D12_MESSAGE>();
                self.messages
                    .GetMessage(index, Some(message), &mut length)
                    .expect("read");
                let message = &*message;
                let text = std::slice::from_raw_parts(
                    message.pDescription,
                    message.DescriptionByteLength.saturating_sub(1),
                );
                // The severities go from the gravest on; what is below a warning tells of objects
                // made and destroyed.
                (message.Severity.0 <= D3D12_MESSAGE_SEVERITY_WARNING.0).then(|| {
                    let text = String::from_utf8_lossy(text);
                    format!("#{}: {text}", message.ID.0)
                })
            });
            let mut heard: Vec<_> = heard.collect();
            self.messages.ClearStoredMessages();
            if self.any_color.get() {
                heard.retain(|message| !message.starts_with("#820:"));
            }
            heard
        }
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        // All that was made with the device holds it, and is gone.
        self.look(true);
        let heard = self.heard();
        if !std::thread::panicking() {
            assert!(
                heard.is_empty(),
                "the debug layer said:\n{}",
                heard.join("\n")
            );
        } else if !heard.is_empty() {
            println!("the debug layer said:\n{}", heard.join("\n"));
        }
    }
}

/// A device of the machine's most capable adapter, and its queue.
#[derive(Clone)]
pub struct Bare {
    open: Rc<Open>,
    /// Gives the command list that renderers are lent, from the device's own.
    commands: fn(&ID3D12GraphicsCommandList) -> ID3D12GraphicsCommandList,
}

/// A frame being recorded.
pub struct Recording {
    /// What a renderer draws with.
    pub context: DrawContext,
    /// The command list that renderers are lent.
    _lent: ID3D12GraphicsCommandList,
    commands: Commands,
}

impl Bare {
    pub fn new() -> Self {
        Self::through(ID3D12Device::clone)
    }

    /// A device whose renderers are lent what `through` gives, from the device's own.
    pub fn through(through: fn(&ID3D12Device) -> ID3D12Device) -> Self {
        Self {
            open: Rc::new(Open::new(through)),
            commands: ID3D12GraphicsCommandList::clone,
        }
    }

    /// The same device, whose renderers record through what `commands` gives, from a command list of
    /// its own.
    pub fn recorded_through(
        self,
        commands: fn(&ID3D12GraphicsCommandList) -> ID3D12GraphicsCommandList,
    ) -> Self {
        Self { commands, ..self }
    }

    /// Takes a window of any color for no fault from now on. A target is made for the one color of the
    /// canvas's tests ([`TextureFormat::cleared_with`]): the debug layer warns (#820) that another one
    /// clears it more slowly, to the same bytes.
    pub fn take_windows_of_any_color(&self) {
        self.open.any_color.set(true);
    }

    /// What the debug layer said since the last call, which a test takes on itself.
    pub fn heard(&self) -> Vec<String> {
        self.open.heard()
    }

    /// The device as a renderer takes it.
    pub fn lent(&self) -> LentDevice {
        LentDevice {
            device: self.open.lent.as_raw(),
            timestamp_frequency: self.open.timestamp_frequency,
        }
    }

    /// A renderer of canvases into targets of `format`.
    pub fn renderer(&self, format: TextureFormat) -> Result<Renderer, Error> {
        // SAFETY: the device is live, and `Renderer` keeps it open; it waits for the GPU before it
        // drops the renderer, and what follows keeps the contract.
        let own = unsafe { CanvasRenderer::new(&self.lent(), format.target())? };
        Ok(Renderer {
            own,
            gpu: self.clone(),
        })
    }

    /// A format of 8 bits a channel into which the canvas writes colors encoded as sRGB.
    pub fn encoded(&self) -> TextureFormat {
        TextureFormat::Rgba8UnormSrgb
    }

    /// Whether the device views an sRGB target without its encoding, as every one does.
    pub fn views_without_srgb(&self) -> bool {
        true
    }

    /// Whether lavapipe draws, which drew the images of `references.rs`: it is a driver of Vulkan's.
    pub fn is_lavapipe(&self) -> bool {
        false
    }

    /// Whether the queue counts time.
    pub fn can_time(&self) -> bool {
        self.open.timestamp_frequency > 0
    }

    /// A target of `width` × `height` pixels of `format`, which can be viewed without its sRGB
    /// encoding, sampled and read back, opaque black everywhere.
    pub fn target(&self, label: &str, width: u32, height: u32, format: TextureFormat) -> Texture {
        self.target_of(label, width, height, format, 1)
    }

    /// A target as [`Bare::target`], of `samples` samples a pixel; one of several, into which nothing
    /// is copied, holds nothing yet.
    pub fn target_of(
        &self,
        _label: &str,
        width: u32,
        height: u32,
        format: TextureFormat,
        samples: u32,
    ) -> Texture {
        let clear = Some(format.cleared_with());
        let target = self.image([width, height], format, samples, clear);
        if samples == 1 {
            // Copied, not cleared: a clear by another color than the target's is warned of.
            let black = format.black().repeat((width * height) as usize);
            self.write(&target, &black);
        }
        target
    }

    /// A texture of `width` × `height` texels of `format`, holding `texels`, row after row.
    pub fn texture(
        &self,
        _label: &str,
        width: u32,
        height: u32,
        format: TextureFormat,
        texels: &[u8],
    ) -> Texture {
        let texture = self.image([width, height], format, 1, None);
        self.write(&texture, texels);
        texture
    }

    /// A texture of `size` texels, holding nothing yet, in the state that a copy writes in; one that
    /// is drawn into and cleared, as `clear` says, if there is one.
    fn image(
        &self,
        [width, height]: [u32; 2],
        format: TextureFormat,
        samples: u32,
        clear: Option<D3D12_CLEAR_VALUE>,
    ) -> Texture {
        let description = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: u64::from(width),
            Height: height,
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format.made(),
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: samples,
                Quality: 0,
            },
            Flags: match clear {
                Some(_) => D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET,
                None => D3D12_RESOURCE_FLAG_NONE,
            },
            ..D3D12_RESOURCE_DESC::default()
        };
        let state = D3D12_RESOURCE_STATE_COPY_DEST;
        let kind = D3D12_HEAP_TYPE_DEFAULT;
        Texture(Rc::new(Allocated {
            resource: self.made(kind, &description, state, clear.as_ref()),
            open: Rc::clone(&self.open),
            size: [width, height],
            fresh: Cell::new(false),
            format,
            state: Cell::new(state),
        }))
    }

    /// The resource that `description` says, in memory of the kind `kind`, in the state `state`.
    fn made(
        &self,
        kind: D3D12_HEAP_TYPE,
        description: &D3D12_RESOURCE_DESC,
        state: D3D12_RESOURCE_STATES,
        clear: Option<&D3D12_CLEAR_VALUE>,
    ) -> ID3D12Resource {
        let memory = D3D12_HEAP_PROPERTIES {
            Type: kind,
            ..D3D12_HEAP_PROPERTIES::default()
        };
        let mut resource = None;
        // SAFETY: the device is live, the descriptions live for the call, and the resource goes to
        // its one owner.
        unsafe {
            self.open.device.CreateCommittedResource(
                &memory,
                D3D12_HEAP_FLAG_NONE,
                description,
                state,
                clear.map(std::ptr::from_ref),
                &mut resource,
            )
        }
        .expect("made");
        resource.expect("given")
    }

    /// Begins a frame: its number is above that of every frame begun before.
    pub fn begin(&self) -> Recording {
        let finished = self.open.look(false);
        let device = &self.open.device;
        let kind = D3D12_COMMAND_LIST_TYPE_DIRECT;
        // SAFETY: the device is live; the list records in memory of its own, which lives as long.
        let commands = unsafe {
            let memory: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).expect("made");
            Commands {
                list: device
                    .CreateCommandList(0, kind, &memory, None::<&ID3D12PipelineState>)
                    .expect("made"),
                _memory: memory,
            }
        };
        let lent = (self.commands)(&commands.list);
        let mut frames = self.open.frames.borrow_mut();
        frames.last += 1;
        Recording {
            context: DrawContext {
                commands: lent.as_raw(),
                frame: frames.last,
                finished,
            },
            _lent: lent,
            commands,
        }
    }

    /// Submits a frame, after those begun before it.
    pub fn submit(&self, recording: Recording) {
        let Recording {
            context, commands, ..
        } = recording;
        let list: ID3D12CommandList = commands.list.cast().expect("a list is one of commands");
        // SAFETY: the list was begun by `begin`, and what it reads and writes lives until the GPU has
        // finished it, as `Allocated` waits; the fence's values grow with the frames.
        unsafe {
            commands.list.Close().expect("recorded whole");
            self.open.queue.ExecuteCommandLists(&[Some(list)]);
            self.open
                .queue
                .Signal(&self.open.done, context.frame)
                .expect("submitted");
        }
        let mut frames = self.open.frames.borrow_mut();
        assert!(
            frames
                .in_flight
                .back()
                .is_none_or(|last| last.frame < context.frame),
            "frames are submitted in the order in which they were begun"
        );
        frames.in_flight.push_back(Flight {
            frame: context.frame,
            _commands: commands,
        });
    }

    /// Records what `record` draws in a frame, then submits it, without waiting for the GPU.
    pub fn record<T>(&self, record: impl FnOnce(&mut Recording) -> T) -> T {
        let mut recording = self.begin();
        let drawn = record(&mut recording);
        self.submit(recording);
        drawn
    }

    /// Waits until the GPU has finished what was submitted.
    pub fn wait_idle(&self) {
        self.open.look(true);
    }

    /// Removes the device, as a driver that fails or a card pulled out does.
    pub fn lose(&self) {
        let device: ID3D12Device5 = self.open.device.cast().expect("Windows 10 1809 or later");
        // SAFETY: the device is live, and the call is made to try this.
        unsafe { device.RemoveDevice() };
    }

    /// The first buffer of a window's images, as DXGI makes it, for a window that is never shown.
    pub fn back_buffer(&self, format: TextureFormat) -> (IDXGISwapChain1, Texture) {
        let size = [SIZE; 2];
        let description = DXGI_SWAP_CHAIN_DESC1 {
            Width: size[0],
            Height: size[1],
            Format: format.viewed(),
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
            ..DXGI_SWAP_CHAIN_DESC1::default()
        };
        // SAFETY: the queue is live, and the description lives for the call.
        let (chain, resource) = unsafe {
            let factory: IDXGIFactory6 = CreateDXGIFactory1().expect("DXGI starts");
            let chain = factory
                .CreateSwapChainForComposition(&self.open.queue, &description, None::<&IDXGIOutput>)
                .expect("made");
            let resource: ID3D12Resource = chain.GetBuffer(0).expect("the first buffer");
            println!("a window's buffer: {:?}", resource.GetDesc());
            (chain, resource)
        };
        let buffer = Texture(Rc::new(Allocated {
            resource,
            open: Rc::clone(&self.open),
            size,
            fresh: Cell::new(false),
            format,
            state: Cell::new(D3D12_RESOURCE_STATE_PRESENT),
        }));
        (chain, buffer)
    }

    /// Shows what `buffer`, the first of `chain`, holds, then waits until the GPU has.
    pub fn present(&self, chain: &IDXGISwapChain1, buffer: &Texture) {
        self.record(|frame| buffer.0.turn(frame, D3D12_RESOURCE_STATE_PRESENT));
        // SAFETY: the chain is live, and its buffer in the state that DXGI asks for.
        unsafe { chain.Present(0, DXGI_PRESENT(0)) }
            .ok()
            .expect("shown");
        // What `Present` gives the queue is finished once a frame after it is.
        self.submit(self.begin());
        self.wait_idle();
    }

    /// Clears `target` in the state that a copy writes in: what the debug layer must hear.
    pub fn clear_in_another_state(&self, target: &Texture) {
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_RTV;
        let (_heap, place) = descriptor(&self.open.device, kind);
        self.record(|recording| {
            target.0.turn(recording, D3D12_RESOURCE_STATE_COPY_DEST);
            // SAFETY: the target and the list are live, and the view is copied as it is recorded. The
            // state alone is wrong: a clear of a texture that nothing else uses meanwhile.
            unsafe {
                let clear = target.0.format.cleared_with().Anonymous.Color;
                self.open
                    .device
                    .CreateRenderTargetView(&target.0.resource, None, place);
                recording
                    .commands
                    .list
                    .ClearRenderTargetView(place, &clear, None);
            }
        });
    }

    /// Writes `texels`, row after row, in `texture`, then waits until the GPU has.
    fn write(&self, texture: &Texture, texels: &[u8]) {
        let [width, height] = texture.0.size;
        let row = (width * texture.0.format.size()) as usize;
        assert_eq!(texels.len(), row * height as usize);
        let given = Rows::new(self, texture, D3D12_HEAP_TYPE_UPLOAD);
        let rows = given.footprint.Footprint.RowPitch as usize;
        for (index, texels) in texels.chunks(row).enumerate() {
            // SAFETY: the buffer is mapped and holds the texture's rows, `rows` bytes apart; the GPU
            // reads nothing of it yet.
            unsafe {
                given
                    .mapped
                    .add(index * rows)
                    .copy_from_nonoverlapping(texels.as_ptr(), row);
            }
        }
        self.copy(texture, D3D12_RESOURCE_STATE_COPY_DEST, |image| {
            [image, given.location()]
        });
    }

    /// Copies between `texture`, in the state `state`, and what `ends` gives, the destination first;
    /// then waits until the GPU has.
    fn copy(
        &self,
        texture: &Texture,
        state: D3D12_RESOURCE_STATES,
        ends: impl FnOnce(D3D12_TEXTURE_COPY_LOCATION) -> [D3D12_TEXTURE_COPY_LOCATION; 2],
    ) {
        let image = D3D12_TEXTURE_COPY_LOCATION {
            pResource: ManuallyDrop::new(Some(texture.0.resource.clone())),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: 0,
            },
        };
        let ends = ends(image);
        self.record(|recording| {
            texture.0.turn(recording, state);
            // SAFETY: the list is being recorded, and both ends live until the GPU has finished,
            // which is waited for below: a texture in the state named, and a buffer that holds its
            // rows as the footprint says.
            unsafe {
                recording
                    .commands
                    .list
                    .CopyTextureRegion(&ends[0], 0, 0, 0, &ends[1], None);
            }
        });
        for end in ends {
            drop(ManuallyDrop::into_inner(end.pResource));
        }
        self.wait_idle();
    }

    /// The pixels of `target`, `Rgba16Float`, as floats.
    pub fn read_floats(&self, target: &Texture) -> FloatImage {
        assert_eq!(target.0.format, TextureFormat::Rgba16Float);
        FloatImage {
            width: target.0.size[0],
            pixels: f16s(&self.read_bytes_of(target)),
        }
    }

    /// The pixels of `target`, of 4 bytes a pixel.
    pub fn read_bytes(&self, target: &Texture) -> Image {
        assert_eq!(target.0.format.size(), 4);
        Image {
            pixels: self.read_bytes_of(target),
        }
    }

    /// The bytes of `target`'s pixels, row after row.
    pub fn read_bytes_of(&self, target: &Texture) -> Vec<u8> {
        let [width, height] = target.0.size;
        let row = (width * target.0.format.size()) as usize;
        let read = Rows::new(self, target, D3D12_HEAP_TYPE_READBACK);
        self.copy(target, D3D12_RESOURCE_STATE_COPY_SOURCE, |image| {
            [read.location(), image]
        });
        let rows = read.footprint.Footprint.RowPitch as usize;
        let mut bytes = Vec::with_capacity(row * height as usize);
        for index in 0..height as usize {
            // SAFETY: the buffer is mapped and holds the texture's rows, `rows` bytes apart, which
            // the GPU has written and writes no more.
            bytes.extend_from_slice(unsafe {
                std::slice::from_raw_parts(read.mapped.add(index * rows), row)
            });
        }
        bytes
    }
}

/// A renderer that keeps its device open, and that the GPU has finished with when it is dropped.
pub struct Renderer {
    pub own: CanvasRenderer,
    gpu: Bare,
}

impl Renderer {
    /// The most items that one canvas draws with it: every device of Direct3D's reads buffers that
    /// hold them.
    pub fn max_items(&self) -> usize {
        MAX_CANVAS_ITEMS
    }

    /// Draws `canvas` over `target`, once it and `images` are in the states that the renderer asks
    /// for.
    pub fn draw(
        &mut self,
        recording: &mut Recording,
        canvas: &Canvas,
        images: &[&TextureView],
        target: &Texture,
    ) -> Result<CanvasStats, Error> {
        for image in images {
            image.read_in(recording);
        }
        self.draw_as_they_are(recording, canvas, images, target)
    }

    /// Draws as [`Renderer::draw`], `images` in the states that they are in, right or wrong.
    pub fn draw_as_they_are(
        &mut self,
        recording: &mut Recording,
        canvas: &Canvas,
        images: &[&TextureView],
        target: &Texture,
    ) -> Result<CanvasStats, Error> {
        let target = target.drawn_in(recording);
        let images: Vec<_> = images
            .iter()
            .map(|image| ImageView(image.place.ptr))
            .collect();
        // SAFETY: the frame is the host's, being recorded; the images and the target are the
        // device's, put in their states above but where a test asks to hear of it, and are destroyed
        // once the GPU is idle (`Allocated`); `begin` read the frames finished, and `submit` keeps
        // their order. A test that does not submit a frame abandons it, or has lost the device.
        unsafe { self.own.draw(&recording.context, canvas, &images, &target) }
    }

    /// Takes back what the draws of `recording` hold, then drops that frame.
    pub fn abandon(&mut self, recording: Recording) {
        let frame = recording.context.frame;
        drop(recording);
        // SAFETY: the frame's one command list is gone, and was not executed.
        unsafe { self.own.abandon(frame) };
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        self.gpu.wait_idle();
    }
}

/// A texture.
pub struct Texture(Rc<Allocated>);

struct Allocated {
    resource: ID3D12Resource,
    open: Rc<Open>,
    size: [u32; 2],
    /// Whether a renderer is told that it holds nothing to keep.
    fresh: Cell<bool>,
    format: TextureFormat,
    /// The state that the last command recorded leaves it in.
    state: Cell<D3D12_RESOURCE_STATES>,
}

impl Texture {
    /// The texture as a target that a renderer draws into in the frame `recording`, put in the state
    /// that it asks for. One that is no target is given as it is, and the renderer refuses it.
    pub fn drawn_in(&self, recording: &Recording) -> Target {
        if self.0.draws() {
            self.0.turn(recording, D3D12_RESOURCE_STATE_RENDER_TARGET);
        }
        Target {
            resource: self.0.resource.as_raw(),
            format: self.0.format.target(),
            fresh: self.0.fresh.get(),
        }
    }

    /// Has renderers told that the texture holds nothing to keep.
    pub fn renew(&self) {
        self.0.fresh.set(true);
    }
}

impl TextureView {
    /// The view as an image that a renderer reads in the frame `recording`, put in the state that it
    /// asks for.
    pub fn read_in(&self, recording: &Recording) -> ImageView {
        self.of
            .turn(recording, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE);
        ImageView(self.place.ptr)
    }
}

impl Allocated {
    /// Whether it was made to be drawn into.
    fn draws(&self) -> bool {
        // SAFETY: the resource is live, and this call only reads what it is.
        let made = unsafe { self.resource.GetDesc() };
        made.Flags.contains(D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET)
    }

    /// Records what puts the texture in the state `next`, after its last use.
    fn turn(&self, recording: &Recording, next: D3D12_RESOURCE_STATES) {
        let last = self.state.replace(next);
        if last == next {
            return;
        }
        let transition = D3D12_RESOURCE_TRANSITION_BARRIER {
            pResource: ManuallyDrop::new(Some(self.resource.clone())),
            Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
            StateBefore: last,
            StateAfter: next,
        };
        let barrier = [D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                Transition: ManuallyDrop::new(transition),
            },
        }];
        // SAFETY: the list is being recorded, the texture is live and in the state that its last use
        // left it in; the barrier holds a transition, whose reference is released once.
        unsafe {
            recording.commands.list.ResourceBarrier(&barrier);
            let [barrier] = barrier;
            let transition = ManuallyDrop::into_inner(barrier.Anonymous.Transition);
            drop(ManuallyDrop::into_inner(transition.pResource));
        }
    }
}

impl Drop for Allocated {
    fn drop(&mut self) {
        // A command list holds no reference of what it reads.
        self.open.look(true);
    }
}

/// The view of the whole of a texture, in its format.
pub struct TextureView {
    /// Holds the descriptor.
    _heap: ID3D12DescriptorHeap,
    place: D3D12_CPU_DESCRIPTOR_HANDLE,
    of: Rc<Allocated>,
}

/// The view of the whole of `texture`, in its format.
pub fn view(texture: &Texture) -> TextureView {
    let of = Rc::clone(&texture.0);
    let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
    let (heap, place) = descriptor(&of.open.device, kind);
    let description = D3D12_SHADER_RESOURCE_VIEW_DESC {
        Format: of.format.viewed(),
        ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
        Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
        Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
            Texture2D: D3D12_TEX2D_SRV {
                MipLevels: 1,
                ..D3D12_TEX2D_SRV::default()
            },
        },
    };
    // SAFETY: the device, the texture and the heap are live, and the place is that heap's.
    unsafe {
        of.open
            .device
            .CreateShaderResourceView(&of.resource, Some(&description), place);
    }
    TextureView {
        _heap: heap,
        place,
        of,
    }
}

/// A place for one descriptor of `kind`, that shaders do not read, and the heap that holds it.
fn descriptor(
    device: &ID3D12Device,
    kind: D3D12_DESCRIPTOR_HEAP_TYPE,
) -> (ID3D12DescriptorHeap, D3D12_CPU_DESCRIPTOR_HANDLE) {
    let description = D3D12_DESCRIPTOR_HEAP_DESC {
        Type: kind,
        NumDescriptors: 1,
        ..D3D12_DESCRIPTOR_HEAP_DESC::default()
    };
    // SAFETY: the device is live, and the description lives for the call.
    unsafe {
        let heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&description).expect("made");
        let place = heap.GetCPUDescriptorHandleForHeapStart();
        (heap, place)
    }
}

/// A buffer that the program reaches, which holds the rows of a texture as Direct3D copies them:
/// each starts at a multiple of 256 bytes.
struct Rows {
    buffer: ID3D12Resource,
    mapped: *mut u8,
    footprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
}

impl Rows {
    /// A buffer for `texture`, of the kind `kind`, whose bytes are zeros.
    fn new(gpu: &Bare, texture: &Texture, kind: D3D12_HEAP_TYPE) -> Self {
        let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
        let mut length = 0;
        // SAFETY: the device and the texture are live, and the two results are written for the call.
        unsafe {
            gpu.open.device.GetCopyableFootprints(
                &texture.0.resource.GetDesc(),
                0,
                1,
                0,
                Some(&mut footprint),
                None,
                None,
                Some(&mut length),
            );
        }
        let description = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: length,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..D3D12_RESOURCE_DESC::default()
        };
        let state = if kind == D3D12_HEAP_TYPE_UPLOAD {
            D3D12_RESOURCE_STATE_GENERIC_READ
        } else {
            D3D12_RESOURCE_STATE_COPY_DEST
        };
        let buffer = gpu.made(kind, &description, state, None);
        let mut mapped: *mut c_void = std::ptr::null_mut();
        // SAFETY: the buffer is of memory that the program reaches, of that length, and stays mapped
        // as long as it lives; the GPU does not know of it yet.
        unsafe {
            buffer.Map(0, None, Some(&mut mapped)).expect("mapped");
            mapped.write_bytes(0, length as usize);
        }
        Self {
            buffer,
            mapped: mapped.cast(),
            footprint,
        }
    }

    /// The buffer as an end of a copy, whose reference its user releases.
    fn location(&self) -> D3D12_TEXTURE_COPY_LOCATION {
        D3D12_TEXTURE_COPY_LOCATION {
            pResource: ManuallyDrop::new(Some(self.buffer.clone())),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: self.footprint,
            },
        }
    }
}
