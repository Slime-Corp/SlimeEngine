//! A *blank window*: the host's platform layer, `uwui-windowing`, and the host's own half that
//! reaches the GPU, `src/gpu/mod.rs`, which draws an empty list, a black window, and again at each
//! input of the person; nothing else, and nothing at rest. `scripts/host-cost.py` measures it beside
//! the `application` example: what that one costs above it is the interface's and the application's
//! own, its text and its shapes among it
//! (`docs/adr/0279-one-windowing-layer-a-seam-in-uwuis-host-now-the-engine-moved-onto-it-at-a-port.md`,
//! `docs/adr/0307-m6d7a2c-cut-in-two-the-host-measured-first-the-blank-window-on-winit-in-a-package-of-its-own.md`).
//!
//! ```sh
//! cargo run -p uwui-desktop --example blank
//! cargo run -p uwui-desktop --example blank -- --fullscreen  # filling its display, without borders
//! ```
//!
//! Its device and its window's images are the host's, by the host's own code: Vulkan on Linux,
//! Direct3D 12 on Windows, Metal on macOS, on the GPU that `UWUI_POWER_PREFERENCE` asks for. Its
//! frames follow the host's main
//! rule (`docs/adr/0271-frames-on-the-platforms-signal-drawn-just-in-time-none-at-rest.md`): the
//! first after a rest at once, then each on the platform's signal of the image before; it has not
//! the host's frame for a signal that never comes, and draws nothing just in time: it is the plain
//! program that the host's pacing is measured against. It answers the pointer, its buttons, the wheel
//! and the keys, not the focus nor the modifiers. A lost device, or a surface that the host's half
//! gives up, ends its run, where the host opens them again. Where `UWUI_TRACE` names a file, it
//! writes the host's trace there, with the host's own writer (`uwui_desktop::TRACE_ENV_VAR`).
//! Closing the window, or a termination signal, ends it with status 0.

use std::time::Duration;

use uwui::display::DisplayList;
use uwui::text::Fonts;
use uwui_windowing::{
    Control, Drawn, Handler, Happened, Input, Layer, Opening, Stopped, WindowHappened, WindowId,
};

// The host's own files, the same, which its crate keeps to itself: the GPU, with the images' times
// that it reads, and the trace's writer.
#[expect(
    dead_code,
    reason = "the blank window makes nothing again after a loss, and shows nothing of what lies behind it"
)]
#[path = "../src/gpu/mod.rs"]
mod gpu;
#[expect(
    dead_code,
    reason = "the blank window tells only the images' times that its platform layer gives"
)]
#[path = "../src/statistics.rs"]
mod statistics;
#[expect(
    dead_code,
    reason = "the blank window answers every input it takes, and predicts no time that it could miss"
)]
#[path = "../src/trace.rs"]
mod trace;

use gpu::{Acquired, Device, Loss, Surface};
use trace::Trace;

/// How long a frame that found no image waits before it tries again: the host's wait for a late
/// signal.
const SIGNAL_WAIT: Duration = Duration::from_millis(100);

/// The window's surface, and the device that draws into it.
struct Gpu {
    // Dropped before the device, which made it.
    surface: Surface,
    device: Device,
}

/// The program: its device, what it draws, and when.
struct Blank {
    gpu: Option<Gpu>,
    trace: Option<Trace>,
    /// What each image shows: nothing.
    list: DisplayList,
    /// The list's fonts: none.
    fonts: Fonts,
    /// Whether a new image is wanted.
    wanted: bool,
    /// Whether the last image waits for the platform's signal.
    awaiting: bool,
    /// Why the run failed, if it did.
    failure: Option<String>,
}

impl Handler for Blank {
    fn opened(&mut self, window: &mut Layer<'_>, _: WindowId, drawn: Drawn) -> Result<(), Stopped> {
        self.trace = match Trace::from_env(window.now()) {
            Some(Ok(trace)) => Some(trace),
            Some(Err(error)) => {
                eprintln!("the blank window: the trace cannot be written: {error}");
                None
            }
            None => None,
        };
        let Some(handles) = window.raw_handles(WindowId::FIRST) else {
            return Err(Stopped);
        };
        #[expect(unsafe_code, reason = "the device draws on the window's raw handles")]
        // SAFETY: the layer keeps the handles live until `closing` returns, and drops the program
        // before them otherwise; `closing` drops the surface.
        let gpu = unsafe { Device::new(handles, drawn.pixels) };
        match gpu {
            Ok((device, surface)) => self.gpu = Some(Gpu { surface, device }),
            Err(error) => {
                self.failure = Some(format!("the window's device cannot be opened: {error}"));
                return Err(Stopped);
            }
        }
        self.wanted = true;
        Ok(())
    }

    fn turn(&mut self, window: &mut Layer<'_>, mut happened: Happened) -> Control {
        // A frame's work counts from its turn's start, as the host's.
        let start = window.now();
        // Its one window's.
        let told = happened
            .windows
            .iter()
            .position(|(each, _)| *each == WindowId::FIRST)
            .map(|at| happened.windows.swap_remove(at).1)
            .unwrap_or_default();
        if told.close_asked || happened.terminated {
            return Control::Exit;
        }
        if told.signal.is_some() {
            self.awaiting = false;
        }
        if let Some(trace) = &mut self.trace {
            for presentation in &told.presentations {
                if let Some(shown) = presentation.shown
                    && let Err(error) = trace.shown(0, presentation.image, shown)
                {
                    eprintln!("the blank window: the trace stops: {error}");
                    self.trace = None;
                    break;
                }
            }
        }
        let WindowHappened {
            configured, drawn, ..
        } = told;
        if let Some(drawn) = drawn
            && let Some(gpu) = &mut self.gpu
        {
            gpu.surface.resize(drawn.pixels);
        }
        self.wanted |= configured.is_some() || drawn.is_some();
        // The person's input that it answers.
        let answered = happened.inputs.iter().filter(|(_, _, input)| {
            matches!(
                input,
                Input::PointerMoved { .. }
                    | Input::PointerButton { .. }
                    | Input::Wheel(_)
                    | Input::Key(_)
            )
        });
        if let Some(oldest) = answered.clone().map(|(time, _, _)| time.at).min() {
            self.wanted = true;
            if let Some(trace) = &mut self.trace {
                let wheel = answered
                    .filter(|(_, _, input)| matches!(input, Input::Wheel(_)))
                    .count();
                trace.input(0, oldest, u32::try_from(wheel).unwrap_or(u32::MAX));
            }
        }
        if self.wanted && !self.awaiting {
            let Some(gpu) = &mut self.gpu else {
                return Control::Exit;
            };
            match gpu.draw(&self.list, &self.fonts, || {
                window.ask_signal(WindowId::FIRST)
            }) {
                Ok(Some(image)) => {
                    self.wanted = false;
                    self.awaiting = true;
                    if let Some(trace) = &mut self.trace
                        && let Err(error) = trace.presented(0, start, window.now(), image)
                    {
                        eprintln!("the blank window: the trace stops: {error}");
                        self.trace = None;
                    }
                }
                // No image now: tried again a signal's wait later, as the host does.
                Ok(None) => return Control::Wait(Some(window.now() + SIGNAL_WAIT)),
                Err(error) => {
                    self.failure = Some(error);
                    return Control::Exit;
                }
            }
        }
        Control::Wait(None)
    }

    fn closing(&mut self, _: WindowId) {
        self.gpu = None;
    }

    /// Nothing to keep: the process ends with success.
    fn session_ends(&mut self) -> i32 {
        0
    }
}

impl Gpu {
    /// Draws `list` into the window's next image and presents it, `ask_signal` called just before,
    /// which gives the image's number: the number, if an image was presented.
    fn draw(
        &mut self,
        list: &DisplayList,
        fonts: &Fonts,
        ask_signal: impl FnOnce() -> Option<u64>,
    ) -> Result<Option<u64>, String> {
        let image = match self.surface.acquire(&self.device, false) {
            Ok(Acquired::Image(image)) => image,
            Ok(Acquired::Late | Acquired::Hidden) => return Ok(None),
            Err(Loss::Device) => return Err("the GPU's device is lost".to_owned()),
            Err(Loss::Surface) => return Err("the window's surface is lost".to_owned()),
        };
        let (drawn, result) = self.device.draw(image, fonts, list, None);
        let ready = if self.device.lost() {
            Err("the GPU's device is lost".to_owned())
        } else {
            result.map_err(|error| format!("an image cannot be drawn: {error}"))
        };
        if let Err(error) = ready {
            self.surface.discard(drawn, &self.device);
            return Err(error);
        }
        // Asked before the present, whose commit carries it.
        let Some(number) = ask_signal() else {
            self.surface.discard(drawn, &self.device);
            return Ok(None);
        };
        self.surface.present(drawn, &self.device);
        Ok(Some(number))
    }
}

fn main() {
    // `--fullscreen` opens it filling its display, without borders, as the tests ask.
    let fullscreen = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("--fullscreen") => true,
        Some(_) => {
            eprintln!("usage: blank [--fullscreen]");
            std::process::exit(2);
        }
    };
    let opening = Opening {
        title: "uwui blank window".to_owned(),
        app_id: "dev.uwui.Blank".to_owned(),
        size: [720, 480],
        min_size: None,
        fullscreen,
        bar: 0,
    };
    let blank = Blank {
        gpu: None,
        trace: None,
        list: DisplayList::new(),
        fonts: Fonts::new(),
        wanted: false,
        awaiting: false,
        failure: None,
    };
    let (blank, ran) = uwui_windowing::run(opening, blank);
    let failure = blank
        .failure
        .or_else(|| ran.err().map(|error| error.to_string()));
    if let Some(failure) = failure {
        eprintln!("the blank window stopped: {failure}");
        std::process::exit(1);
    }
}
