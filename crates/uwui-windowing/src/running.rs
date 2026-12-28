//! The run of a platform's layer, which every layer shares: the handler called back on the
//! platform's windows, and the order in which they are let go of. Part of the core, which knows no
//! platform: tested here on a fake one.
//!
//! Around each turn, the handler is told each window that the platform sized since, then turned,
//! then told closing each window that it closed in those calls, which the platform then destroys:
//! what it made on a window's raw handles, a GPU's surface, goes before the window
//! (`docs/adr/0324-several-windows-the-run-ends-with-the-last-a-signal-asked-once-targets-removed-m6d7e-cut-in-three.md`).
//! As the run ends, each window still open is told closing, and the handler is dropped before the
//! platform, a panic's unwinding included; [`Handler::closing`] is called once for each window
//! told opened, however the run ends but by a panic or by the session's end that ends the process.
//!
//! A platform whose system holds the thread in a loop of its own, as Win32 does while the person
//! moves or resizes a window, turns the host from within its wait, through [`Turn`], in the same
//! order
//! (`docs/adr/0302-m6d7a2b-cut-in-three-the-platform-layer-runs-the-loop-waylands-mouse-and-touch.md`);
//! one whose system ends the process as its session ends, as Windows does once the window answers
//! `WM_ENDSESSION`, gives the host its last call from there too, [`Turn::session_ends`], and the
//! run then never reaches [`Handler::closing`]
//! (`docs/adr/0320-m6d7c3-cut-in-three-a-windows-window-held-while-hidden-its-resume-told-at-once-its-sessions-end-never-held-back.md`).

use std::task::Waker;

use accesskit::{Affine, TreeUpdate};
use raw_window_handle::{RawDisplayHandle, RawWindowHandle};
use uwui_types::input::{CursorShape, Pointer};
use uwui_types::time::Instant;

use crate::{
    Activation, ClipboardRead, Control, Drawn, Edge, Error, Handler, Happened, Layer, Opening,
    Region, Shape, Stopped, TextCause, TextField, TextStart, WindowId,
};

/// A platform's layer, its first window asked open: what the loop reads and waits for, and the
/// requests that [`Layer`] carries to it.
pub(crate) trait Platform {
    /// What came since the last turn.
    fn happened(&mut self) -> Result<Happened, Error>;

    /// Waits for the platform, a wake, or `deadline`, then reads what came. A platform whose system
    /// runs a loop of its own during the wait turns `host` from there, as often as something comes;
    /// whether one of those turns ended the run.
    fn wait(&mut self, deadline: Option<Instant>, host: &mut dyn Turn) -> Result<Waited, Error>;

    /// The windows that the platform sized since it was last asked, each once, in the order that
    /// they opened, with how each draws: the first at the first call.
    fn sized(&mut self) -> Vec<(WindowId, Drawn)>;

    /// Opens a window: its name, the platform telling it sized later ([`Platform::sized`]).
    fn open(&mut self, opening: Opening) -> Result<WindowId, Error>;

    /// Whether `window` is open.
    fn has(&self, window: WindowId) -> bool;

    /// Destroys `window`, whose host let go of its handles.
    fn destroy(&mut self, window: WindowId);

    /// `window`'s raw handles, live until it is destroyed and as long as the platform.
    fn raw_handles(&self, window: WindowId) -> Option<(RawDisplayHandle, RawWindowHandle)>;

    /// The host's clock now.
    fn now(&self) -> Instant;

    /// A waker that turns the loop from any thread.
    fn waker(&self) -> Waker;

    fn set_title(&mut self, window: WindowId, title: &str);

    /// Whether an image must follow to apply it.
    fn set_min_size(&mut self, window: WindowId, size: Option<[u32; 2]>) -> bool;

    fn set_fullscreen(&mut self, window: WindowId, fullscreen: bool);

    fn activate(&mut self, window: WindowId, activation: Activation);

    fn set_cursor(&mut self, window: WindowId, shape: CursorShape);
    /// [`Layer::start_move`].
    fn start_move(&mut self, window: WindowId, pointer: Pointer);
    /// [`Layer::start_resize`].
    fn start_resize(&mut self, window: WindowId, pointer: Pointer, edge: Edge);
    /// [`Layer::show_menu`].
    fn show_menu(&mut self, window: WindowId, pointer: Pointer, at: [f32; 2]);
    /// [`Layer::set_maximized`].
    fn set_maximized(&mut self, window: WindowId, maximized: bool);
    /// [`Layer::minimize`].
    fn minimize(&mut self, window: WindowId);

    /// [`Layer::write_clipboard`]: nothing on a platform whose clipboard the layer has not yet.
    fn write_clipboard(&mut self, text: String) {
        drop(text);
    }
    /// [`Layer::read_clipboard`].
    fn read_clipboard(&mut self) -> Option<ClipboardRead> {
        None
    }

    /// [`Layer::start_text`]: none on a platform whose input methods the layer has not yet.
    fn start_text(&mut self, window: WindowId, field: TextField) -> Option<TextStart> {
        let _ = (window, field);
        None
    }

    /// [`Layer::update_text`].
    fn update_text(&mut self, window: WindowId, field: TextField, cause: TextCause) {
        let _ = (window, field, cause);
    }

    /// [`Layer::stop_text`].
    fn stop_text(&mut self, window: WindowId) {
        let _ = window;
    }

    /// [`Layer::update_reader`]: nothing on a platform whose screen readers the layer does not serve
    /// yet.
    fn update_reader(&mut self, window: WindowId, update: TreeUpdate) {
        let _ = (window, update);
    }

    /// [`Layer::reader_space`].
    fn reader_space(&self, window: WindowId) -> Affine {
        let _ = window;
        Affine::IDENTITY
    }

    /// The run ended by the host's own will, every window told closing: the platform's last wait,
    /// for the programs that read what this one copied, its windows destroyed first.
    fn end(&mut self) {}

    /// Asks the signal for `window`'s image presented next: its number.
    fn ask_signal(&mut self, window: WindowId) -> u64;
    /// [`Layer::set_shape`]: none on a platform that draws the windows' frames itself.
    fn set_shape(&mut self, window: WindowId, shape: Shape) -> Option<Drawn> {
        let _ = (window, shape);
        None
    }
}

/// The host, turned by a platform from within its wait: its windows sized since told, the turn,
/// then the windows that it closed let go of, as the loop does
/// ([`Handler`]).
pub(crate) trait Turn {
    #[cfg_attr(
        target_os = "linux",
        allow(
            dead_code,
            reason = "Win32's modal loop and AppKit's run alone turn the host from within a wait"
        )
    )]
    fn turn(&mut self, platform: &mut dyn Platform, happened: Happened) -> Control;

    /// [`Handler::session_ends`].
    #[cfg_attr(
        target_os = "linux",
        allow(
            dead_code,
            reason = "Windows and macOS alone end the process as their session ends"
        )
    )]
    fn session_ends(&mut self) -> i32;

    /// [`Handler::point`].
    #[cfg_attr(
        not(windows),
        allow(
            dead_code,
            reason = "only Windows asks the host what a point of its bar is"
        )
    )]
    fn point(&mut self, window: WindowId, at: [f32; 2]) -> Region;
}

/// A handler, and the windows that it was told opened and not yet closing.
pub(crate) struct Host<H> {
    handler: H,
    opened: Vec<WindowId>,
}

impl<H: Handler> Turn for Host<H> {
    fn turn(&mut self, platform: &mut dyn Platform, happened: Happened) -> Control {
        let mut closes = Vec::new();
        for (window, drawn) in platform.sized() {
            if !platform.has(window) {
                continue;
            }
            let opened = self.handler.opened(
                &mut Layer {
                    platform,
                    closes: &mut closes,
                },
                window,
                drawn,
            );
            self.opened.push(window);
            if opened == Err(Stopped) {
                self.close(platform, closes);
                return Control::Exit;
            }
        }
        let control = self.handler.turn(
            &mut Layer {
                platform,
                closes: &mut closes,
            },
            happened,
        );
        self.close(platform, closes);
        control
    }

    fn session_ends(&mut self) -> i32 {
        self.handler.session_ends()
    }

    fn point(&mut self, window: WindowId, at: [f32; 2]) -> Region {
        // A window that the handler was not told opened is none of its own yet.
        if self.opened.contains(&window) {
            self.handler.point(window, at)
        } else {
            Region::Client
        }
    }
}

impl<H: Handler> Host<H> {
    /// Closes `windows`, each told to the handler first if it was told opened.
    fn close(&mut self, platform: &mut dyn Platform, windows: Vec<WindowId>) {
        for window in windows {
            if let Some(at) = self.opened.iter().position(|&each| each == window) {
                self.opened.remove(at);
                self.handler.closing(window);
            }
            platform.destroy(window);
        }
    }

    /// The run ends: each window told opened is told closing, in the order that they opened.
    fn closing_all(&mut self) {
        for window in std::mem::take(&mut self.opened) {
            self.handler.closing(window);
        }
    }
}

/// How a wait ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Waited {
    /// Something came, or the deadline passed: the loop turns.
    Ready,
    /// A turn from within the wait ended the run.
    Ended,
}

/// Runs `handler` on the platform that `opened` gives, until a turn ends the run or the platform
/// fails; hands `handler` back with how the run ended.
pub(crate) fn run<P: Platform, H: Handler>(
    opened: Result<P, Error>,
    handler: H,
) -> (H, Result<(), Error>) {
    let platform = match opened {
        Ok(platform) => platform,
        Err(error) => return (handler, Err(error)),
    };
    let mut running = Running {
        host: Host {
            handler,
            opened: Vec::new(),
        },
        platform,
    };
    let ran = running.run();
    let Running { host, platform } = running;
    drop(platform);
    (host.handler, ran)
}

/// The host and the windows that it draws into, in the order that they are dropped.
struct Running<H, P> {
    host: Host<H>,
    platform: P,
}

impl<H: Handler, P: Platform> Running<H, P> {
    /// The loop, from the first window's opening until a turn ends it or the platform fails; the
    /// handler told that each window that it was told opened closes, in both cases.
    fn run(&mut self) -> Result<(), Error> {
        let ran = self.turns();
        self.host.closing_all();
        if ran.is_ok() {
            self.platform.end();
        }
        ran
    }

    fn turns(&mut self) -> Result<(), Error> {
        loop {
            let happened = self.platform.happened()?;
            match self.host.turn(&mut self.platform, happened) {
                Control::Exit => return Ok(()),
                Control::Wait(deadline) => {
                    if self.platform.wait(deadline, &mut self.host)? == Waited::Ended {
                        return Ok(());
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::rc::Rc;

    use raw_window_handle::{WaylandDisplayHandle, WaylandWindowHandle};

    use super::*;

    /// What happened, in order, to the handler and the platform.
    type Told = Rc<RefCell<Vec<String>>>;

    fn tell(told: &Told, what: impl Into<String>) {
        told.borrow_mut().push(what.into());
    }

    /// A platform whose loop fails after `turns` turns: a run that should have ended before
    /// fails rather than turning without end, each turn's record growing. Each window it opens is
    /// sized at once, told at the next turn.
    struct Fake {
        told: Told,
        turns: usize,
        /// How many times each wait turns the host from within, as a modal loop does.
        within: usize,
        /// The windows open, and those sized and not yet told.
        open: Vec<WindowId>,
        sized: Vec<WindowId>,
        next: u64,
    }

    impl Fake {
        fn new(told: &Told, turns: usize, within: usize) -> Self {
            Self {
                told: Rc::clone(told),
                turns,
                within,
                open: vec![WindowId::FIRST],
                sized: vec![WindowId::FIRST],
                next: 1,
            }
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            tell(&self.told, "platform dropped");
        }
    }

    impl Platform for Fake {
        fn happened(&mut self) -> Result<Happened, Error> {
            if self.turns == 0 {
                return Err(Error("the connection broke".to_owned()));
            }
            self.turns -= 1;
            Ok(Happened::default())
        }
        fn wait(&mut self, _: Option<Instant>, host: &mut dyn Turn) -> Result<Waited, Error> {
            for _ in 0..self.within {
                tell(&self.told, "within");
                if host.turn(self, Happened::default()) == Control::Exit {
                    return Ok(Waited::Ended);
                }
            }
            Ok(Waited::Ready)
        }
        fn sized(&mut self) -> Vec<(WindowId, Drawn)> {
            let drawn = Drawn {
                pixels: [1, 1],
                scale: 1.0,
            };
            self.sized.drain(..).map(|window| (window, drawn)).collect()
        }
        fn open(&mut self, _: Opening) -> Result<WindowId, Error> {
            let window = WindowId(self.next);
            self.next += 1;
            self.open.push(window);
            self.sized.push(window);
            Ok(window)
        }
        fn has(&self, window: WindowId) -> bool {
            self.open.contains(&window)
        }
        fn destroy(&mut self, window: WindowId) {
            self.open.retain(|&each| each != window);
            self.sized.retain(|&each| each != window);
            tell(&self.told, format!("destroyed {}", window.0));
        }
        fn raw_handles(&self, _: WindowId) -> Option<(RawDisplayHandle, RawWindowHandle)> {
            let pointer = std::ptr::NonNull::<std::ffi::c_void>::dangling();
            Some((
                RawDisplayHandle::Wayland(WaylandDisplayHandle::new(pointer)),
                RawWindowHandle::Wayland(WaylandWindowHandle::new(pointer)),
            ))
        }
        fn now(&self) -> Instant {
            Instant::from_nanos(0)
        }
        fn waker(&self) -> Waker {
            Waker::noop().clone()
        }
        fn set_title(&mut self, _: WindowId, _: &str) {}
        fn set_min_size(&mut self, _: WindowId, _: Option<[u32; 2]>) -> bool {
            false
        }
        fn set_fullscreen(&mut self, _: WindowId, _: bool) {}
        fn activate(&mut self, _: WindowId, _: Activation) {}
        fn set_cursor(&mut self, _: WindowId, _: CursorShape) {}
        fn start_move(&mut self, _: WindowId, _: Pointer) {}
        fn start_resize(&mut self, _: WindowId, _: Pointer, _: Edge) {}
        fn show_menu(&mut self, _: WindowId, _: Pointer, _: [f32; 2]) {}
        fn set_maximized(&mut self, _: WindowId, _: bool) {}
        fn minimize(&mut self, _: WindowId) {}
        fn ask_signal(&mut self, _: WindowId) -> u64 {
            0
        }
        fn end(&mut self) {
            tell(&self.told, "platform ends");
        }
    }

    /// What the handler does at each of its turns, counted from 1, and as a window opens.
    #[derive(Clone, Copy, PartialEq)]
    enum Does {
        /// Refuses each window to open.
        Refuse,
        /// Ends at its second turn.
        End,
        /// Panics in its second turn.
        Panic,
        /// Turns until the platform fails.
        Run,
        /// Opens a window at its first turn, closes the first at its second, opens another at its
        /// third and closes it at once, and ends at its fourth.
        Several,
        /// Opens a window at its first turn, and refuses it to open.
        RefuseSecond,
    }

    struct Fakes {
        told: Told,
        does: Does,
        turns: usize,
    }

    impl Drop for Fakes {
        fn drop(&mut self) {
            tell(&self.told, "handler dropped");
        }
    }

    impl Handler for Fakes {
        fn opened(&mut self, _: &mut Layer<'_>, window: WindowId, _: Drawn) -> Result<(), Stopped> {
            tell(&self.told, format!("opened {}", window.0));
            match self.does {
                Does::Refuse => Err(Stopped),
                Does::RefuseSecond if window != WindowId::FIRST => Err(Stopped),
                _ => Ok(()),
            }
        }
        fn turn(&mut self, layer: &mut Layer<'_>, _: Happened) -> Control {
            self.turns += 1;
            tell(&self.told, "turn");
            let opening = || Opening {
                title: "another".to_owned(),
                app_id: "org.example.Test".to_owned(),
                size: [1, 1],
                min_size: None,
                fullscreen: false,
                bar: 0,
            };
            match (self.does, self.turns) {
                (Does::End, 2) | (Does::Several, 4) => Control::Exit,
                (Does::Panic, 2) => panic!("the handler panics"),
                (Does::Several | Does::RefuseSecond, 1) => {
                    let window = layer.open(opening()).expect("opened");
                    tell(&self.told, format!("asked {}", window.0));
                    Control::Wait(None)
                }
                (Does::Several, 2) => {
                    layer.close(WindowId::FIRST);
                    assert!(
                        layer.raw_handles(WindowId::FIRST).is_none(),
                        "a window asked closed has no handles"
                    );
                    Control::Wait(None)
                }
                (Does::Several, 3) => {
                    let window = layer.open(opening()).expect("opened");
                    layer.close(window);
                    Control::Wait(None)
                }
                _ => Control::Wait(None),
            }
        }
        fn closing(&mut self, window: WindowId) {
            tell(&self.told, format!("closing {}", window.0));
        }
        fn session_ends(&mut self) -> i32 {
            tell(&self.told, "session ends");
            0
        }
    }

    /// Runs a handler that does `does` on a platform that fails after `turns` turns: what each
    /// told, in order, and the run's end, none for a panic.
    fn ran(does: Does, turns: usize) -> (Vec<String>, Option<Result<(), String>>) {
        ran_within(does, turns, 0)
    }

    /// [`ran`], each wait turning the host `within` times from within.
    fn ran_within(
        does: Does,
        turns: usize,
        within: usize,
    ) -> (Vec<String>, Option<Result<(), String>>) {
        let told = Told::default();
        let platform = Fake::new(&told, turns, within);
        let handler = Fakes {
            told: Rc::clone(&told),
            does,
            turns: 0,
        };
        let ended = catch_unwind(AssertUnwindSafe(|| {
            let (handler, ran) = run(Ok(platform), handler);
            tell(&told, "handed back");
            drop(handler);
            ran.map_err(|error| error.to_string())
        }));
        let order = told.borrow().clone();
        (order, ended.ok())
    }

    #[test]
    fn the_handler_is_told_the_window_closes_before_the_platform_goes() {
        let (order, ended) = ran(Does::End, 100);
        assert_eq!(
            order,
            [
                "opened 0",
                "turn",
                "turn",
                "closing 0",
                "platform ends",
                "platform dropped",
                "handed back",
                "handler dropped"
            ]
        );
        assert_eq!(ended, Some(Ok(())));
    }

    #[test]
    fn a_window_opens_at_a_later_turn_and_one_closed_goes_after_the_call_that_closed_it() {
        let (order, ended) = ran(Does::Several, 100);
        assert_eq!(
            order,
            [
                "opened 0",
                "turn",
                "asked 1",
                // Told at the next turn, before it.
                "opened 1",
                "turn",
                // Closed by that turn: told, then destroyed, before anything else.
                "closing 0",
                "destroyed 0",
                // Opened and closed in one call: never told, destroyed.
                "turn",
                "destroyed 2",
                "turn",
                // The run's end: the windows still open.
                "closing 1",
                "platform ends",
                "platform dropped",
                "handed back",
                "handler dropped"
            ]
        );
        assert_eq!(ended, Some(Ok(())));
    }

    #[test]
    fn a_turn_from_within_a_wait_opens_and_closes_windows_in_the_same_order() {
        let (order, ended) = ran_within(Does::Several, 100, 3);
        assert_eq!(
            order,
            [
                "opened 0",
                "turn",
                "asked 1",
                "within",
                "opened 1",
                "turn",
                "closing 0",
                "destroyed 0",
                "within",
                "turn",
                "destroyed 2",
                "within",
                "turn",
                "closing 1",
                "platform ends",
                "platform dropped",
                "handed back",
                "handler dropped"
            ]
        );
        assert_eq!(ended, Some(Ok(())));
    }

    #[test]
    fn a_later_window_refused_ends_the_run_each_window_told_closing() {
        let (order, ended) = ran(Does::RefuseSecond, 100);
        assert_eq!(
            order,
            [
                "opened 0",
                "turn",
                "asked 1",
                "opened 1",
                "closing 0",
                "closing 1",
                "platform ends",
                "platform dropped",
                "handed back",
                "handler dropped"
            ]
        );
        assert_eq!(ended, Some(Ok(())));
    }

    #[test]
    fn a_turn_from_within_a_wait_that_ends_the_run_ends_it_in_order() {
        // The host's second turn comes from within the first wait, as Win32's modal loop of a move
        // gives it, and ends the run: no turn after, the window closed once.
        let (order, ended) = ran_within(Does::End, 100, 3);
        assert_eq!(
            order,
            [
                "opened 0",
                "turn",
                "within",
                "turn",
                "closing 0",
                "platform ends",
                "platform dropped",
                "handed back",
                "handler dropped"
            ]
        );
        assert_eq!(ended, Some(Ok(())));
    }

    #[test]
    fn a_platform_that_fails_closes_the_handler_first_and_says_why() {
        let (order, ended) = ran(Does::Run, 1);
        assert_eq!(
            order,
            [
                "opened 0",
                "turn",
                "closing 0",
                "platform dropped",
                "handed back",
                "handler dropped"
            ]
        );
        assert_eq!(ended, Some(Err("the connection broke".to_owned())));
    }

    #[test]
    fn a_handler_that_refuses_to_open_is_closed_without_a_turn() {
        let (order, ended) = ran(Does::Refuse, 100);
        assert_eq!(
            order,
            [
                "opened 0",
                "closing 0",
                "platform ends",
                "platform dropped",
                "handed back",
                "handler dropped"
            ]
        );
        assert_eq!(ended, Some(Ok(())));
    }

    #[test]
    fn a_panic_drops_the_handler_before_the_platform() {
        let (order, ended) = ran(Does::Panic, 100);
        assert_eq!(
            order,
            [
                "opened 0",
                "turn",
                "turn",
                "handler dropped",
                "platform dropped"
            ]
        );
        assert_eq!(ended, None);
    }

    #[test]
    fn a_platform_that_cannot_open_hands_the_handler_back_untouched() {
        let told = Told::default();
        let handler = Fakes {
            told: Rc::clone(&told),
            does: Does::Run,
            turns: 0,
        };
        let (handler, ran) = run::<Fake, _>(Err(Error("no display".to_owned())), handler);
        assert_eq!(
            ran.map_err(|error| error.to_string()),
            Err("no display".to_owned())
        );
        assert!(told.borrow().is_empty());
        drop(handler);
    }
}
