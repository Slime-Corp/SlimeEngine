//! A presentation's interface connected to its window: the window's events given to the
//! interface first, as the host's events of uwui, and what it asks the window to show, the
//! pointer's shape and the input method, and the system's clipboard to write and read
//! (`docs/adr/0145-text-edited.md`, `docs/adr/0249-the-hosts-api-its-items-and-their-table.md`).

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use slime_platform::{Clipboard, CursorShape, Event, Pointer, Window};
use uwui::host::{self, Input, InputMethod, ReadId, TargetId};
use uwui::time::EventTime;
use uwui::tree::Ui;

/// What a presentation's interface is given of the window's events: each as the host's event of
/// uwui on the window's target, but the pointer's moves, of which it holds the last until another
/// of the interface's events comes or the next frame starts, so that the moves of a frame reach
/// the interface as one
/// (`docs/adr/0249-the-hosts-api-its-items-and-their-table.md`): a fast mouse's four moves for
/// each frame at 240 Hz cost the interface one hit test, not four.
#[derive(Debug, Default)]
pub(crate) struct WindowInput {
    /// The pointer's last move not yet given, and when it came.
    moved: Option<(f32, f32, EventTime)>,
}

impl WindowInput {
    /// Gives `event`, which came at `time`, to `ui`, and gives whether the interface took it,
    /// which the presentation's [`on_event`](crate::Presentation::on_event) and the game's input
    /// then do not see: a press over what the interface draws, and its release, a key that a
    /// field, a shortcut or the focus takes, a wheel over a box that scrolls or a list, or over
    /// what the interface draws, every press, key and wheel while a modal root is open, what an
    /// input method composes for a field. The pointer's moves, the modifiers, the window's focus
    /// and the releases of keys reach the game too; a move is held, and given before the
    /// interface's next event or the next frame, so that the game sees it first. The window's
    /// other events, raw motion and the rest, are not the interface's, and leave a held move held.
    pub(crate) fn give(&mut self, ui: &mut Ui, event: &Event, time: EventTime) -> bool {
        let input = match event {
            Event::CursorMoved { x, y } => {
                self.moved = Some((*x as f32, *y as f32, time));
                return false;
            }
            Event::CursorLeft => Input::PointerLeft {
                pointer: Pointer::MOUSE,
            },
            Event::MouseButton { button, state } => Input::PointerButton {
                pointer: Pointer::MOUSE,
                button: *button,
                state: *state,
            },
            Event::MouseWheel(delta) => Input::Wheel(*delta),
            Event::ModifiersChanged(modifiers) => Input::Modifiers(*modifiers),
            Event::Key(key) => Input::Key(key),
            Event::Ime(ime) => Input::InputMethod(ime),
            Event::Focused(focused) => Input::Focus(*focused),
            _ => return false,
        };
        self.give_moved(ui);
        ui.event(host::Event::new(TargetId::MAIN, time, input))
            .taken()
    }

    /// Gives `ui` the pointer's last move, if one is held, at the time that it came: before a
    /// frame starts, so that the frame shows what it hovers.
    pub(crate) fn give_moved(&mut self, ui: &mut Ui) {
        if let Some((x, y, time)) = self.moved.take() {
            let moved = Input::PointerMoved {
                pointer: Pointer::MOUSE,
                x,
                y,
            };
            let _ = ui.event(host::Event::new(TargetId::MAIN, time, moved));
        }
    }
}

/// What the window shows of the interface's outputs, rather than its own arrow and no input
/// method, and the system's clipboard that it serves them.
#[derive(Debug, Default)]
pub(crate) struct Shown {
    /// Whether an interface's outputs reached the window since it last showed its own.
    by_interface: bool,
    /// Whether the window allows the input method, which is forbidden only while it is allowed.
    ime_allowed: bool,
    /// The system's clipboard, opened as an interface's outputs are first shown, as before uwui's
    /// clipboard went through them, so that the compositors' series reads whether the engine has
    /// one in each: none where the system gives none, which the log tells once.
    clipboard: Option<Option<Clipboard>>,
    pastes: Pastes,
}

impl Shown {
    /// Does on `window` what `ui`'s outputs ask since they were last read, at `time`: the
    /// pointer's shape; the input method forbidden, or forbidden then allowed as a field's input
    /// starts, which is meant to end what it composed for the field before, though no input
    /// method was checked with it yet; the caret's box, beside which it places its window; the
    /// text written on the system's clipboard, then each read of it answered, at once but for one
    /// that a slow program holds up ([`Pastes`]), with none
    /// where the system gives no clipboard. Without an interface, the arrow and the input method
    /// forbidden. The run shows them after each frame, an image drawn or not, and right after
    /// each event that the interface took, so that a paste lands in the step of its key, which
    /// macOS is expected to let a program read without asking the person, not yet checked. Gives
    /// whether it answered a read, whose paste the next frame shows. The input method is told when
    /// the field is a secret.
    pub(crate) fn show(&mut self, window: &Window, ui: Option<&mut Ui>, time: EventTime) -> bool {
        let Some(ui) = ui else {
            if std::mem::take(&mut self.by_interface) {
                window.set_cursor(CursorShape::Default);
                self.allow_ime(window, false);
            }
            return false;
        };
        self.by_interface = true;
        let _ = self.clipboard();
        let outputs = ui.outputs(TargetId::MAIN);
        if let Some(cursor) = outputs.cursor {
            window.set_cursor(cursor);
        }
        if let Some(input_method) = outputs.input_method {
            self.allow_ime(window, false);
            if let InputMethod::On(input) = input_method {
                window.set_ime_secret(input.secret);
                self.allow_ime(window, true);
            }
        }
        if let Some(area) = outputs.input_area {
            window.set_ime_area(area.x, area.y, area.width.max(1.0), area.height);
        }
        self.serve_clipboard(ui, outputs.clipboard_write, &outputs.clipboard_reads, time)
    }

    /// Writes `write` on the system's clipboard, then answers `reads` at `time`, so that
    /// a read asked after a write reads it, and those asked before whose text came; gives whether it
    /// answered any.
    fn serve_clipboard(
        &mut self,
        ui: &mut Ui,
        write: Option<String>,
        reads: &[ReadId],
        time: EventTime,
    ) -> bool {
        if let (Some(text), Some(clipboard)) = (write, self.clipboard()) {
            clipboard.set_text(&text);
        }
        if reads.is_empty() {
            return self.pastes.answer(ui, Duration::ZERO, time);
        }
        let there = self.clipboard().is_some();
        // Another than the window's own, which a read held up would keep from being written.
        let read = move || there.then(Clipboard::open)?.ok()?.text();
        let given_up = self.pastes.ask(ui, reads, read, time);
        self.pastes.answer(ui, Pastes::AT_ONCE, time) || given_up
    }

    /// The system's clipboard, opened the first time; none where the system gives none.
    fn clipboard(&mut self) -> Option<&mut Clipboard> {
        self.clipboard
            .get_or_insert_with(|| match Clipboard::open() {
                Ok(clipboard) => Some(clipboard),
                Err(error) => {
                    tracing::warn!(%error, "fields will copy and paste nothing");
                    None
                }
            })
            .as_mut()
    }

    /// Allows the input method, or forbids it, unless the window already does.
    fn allow_ime(&mut self, window: &Window, allowed: bool) {
        if self.ime_allowed != allowed {
            window.set_ime_allowed(allowed);
            self.ime_allowed = allowed;
        }
    }
}

/// The reads of the system's clipboard under way. The program that copied gives its text itself, and
/// may be hung or stopped: each read runs on a thread of its own, so that the window never waits for
/// that program but for a moment, in which nearly every paste lands in the step of its key.
#[derive(Debug, Default)]
struct Pastes {
    /// The last ones asked.
    waiting: Option<Waiting>,
    /// Held by each thread that reads.
    readers: Arc<()>,
}

/// Reads of the clipboard that wait for its text.
#[derive(Debug)]
struct Waiting {
    reads: Vec<ReadId>,
    text: Receiver<Option<String>>,
    asked: Instant,
}

impl Pastes {
    /// How long the window waits for the text.
    const AT_ONCE: Duration = Duration::from_millis(50);

    /// How long after it was asked a text is still pasted: later, the person does something else.
    const LATEST: Duration = Duration::from_secs(5);

    /// The most threads that read at once, each held up by a program: past them, a paste gives nothing.
    const READERS: usize = 4;

    /// Has `read` read the clipboard for all of `reads`, which asked it in the same step, in place of
    /// those that wait still, which are answered with none; whether there were any.
    fn ask(
        &mut self,
        ui: &mut Ui,
        reads: &[ReadId],
        read: impl FnOnce() -> Option<String> + Send + 'static,
        time: EventTime,
    ) -> bool {
        let before = self.waiting.take();
        for &read in before.iter().flat_map(|before| &before.reads) {
            give(ui, read, None, time);
        }
        // Dropped without a thread, it is answered with none.
        let (sender, text) = mpsc::channel();
        if Arc::strong_count(&self.readers) <= Self::READERS {
            let (reader, waker) = (Arc::clone(&self.readers), ui.waker().clone());
            let (read_text, text_read) = mpsc::channel();
            let started = thread::Builder::new()
                .name("clipboard".to_owned())
                .spawn(move || {
                    let _ = read_text.send(read());
                    drop(reader);
                })
                .and_then(|_| {
                    // Another waits for that one, which may be held for good: a window at rest is
                    // woken for the answer all the same.
                    thread::Builder::new()
                        .name("clipboard wait".to_owned())
                        .spawn(move || {
                            let _ =
                                sender.send(text_read.recv_timeout(Self::LATEST).ok().flatten());
                            waker.wake();
                        })
                });
            if let Err(error) = started {
                tracing::warn!(%error, "nothing is pasted: no thread can read the clipboard");
            }
        } else {
            tracing::warn!("nothing is pasted: the programs that copied do not answer");
        }
        self.waiting = Some(Waiting {
            reads: reads.to_vec(),
            text,
            asked: Instant::now(),
        });
        before.is_some()
    }

    /// Answers the reads that wait, at `time`, once their text comes within `wait`, or none after
    /// [`Self::LATEST`]; whether it did.
    fn answer(&mut self, ui: &mut Ui, wait: Duration, time: EventTime) -> bool {
        let Some(waiting) = &self.waiting else {
            return false;
        };
        let text = match waiting.text.recv_timeout(wait) {
            Ok(text) => text.filter(|_| waiting.asked.elapsed() < Self::LATEST),
            Err(RecvTimeoutError::Timeout) => return false,
            Err(RecvTimeoutError::Disconnected) => None,
        };
        for read in self
            .waiting
            .take()
            .into_iter()
            .flat_map(|waiting| waiting.reads)
        {
            give(ui, read, text.as_deref(), time);
        }
        true
    }
}

/// Answers `read` of `ui` with `text`.
fn give(ui: &mut Ui, read: ReadId, text: Option<&str>, time: EventTime) {
    let answer = Input::ClipboardText { read, text };
    let _ = ui.event(host::Event::new(TargetId::MAIN, time, answer));
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use slime_platform::{ButtonState, Key, KeyCode, KeyEvent, MouseButton};
    use uwui::host::TargetSize;
    use uwui::style::Dimension;
    use uwui::text::Fonts;
    use uwui::time::Instant;
    use uwui::tree::{Element, ElementId, RootSettings};

    use super::*;

    /// Tells its test of each wake.
    struct Woken(mpsc::Sender<()>);

    impl std::task::Wake for Woken {
        fn wake(self: Arc<Self>) {
            let _ = self.0.send(());
        }
    }

    /// At the clock's zero.
    const ZERO: EventTime = EventTime::received(Instant::ZERO);

    /// A press of a key that types `text`.
    fn typed(text: &str) -> Event {
        Event::Key(KeyEvent {
            physical: KeyCode::KeyW,
            logical: Key::Character(text.to_owned()),
            text: Some(text.to_owned()),
            state: ButtonState::Pressed,
            repeat: false,
        })
    }

    /// A press or a release of the primary button.
    fn press(state: ButtonState) -> Event {
        Event::MouseButton {
            button: MouseButton::Left,
            state,
        }
    }

    /// An interface of 400 by 300 pixels holding a field of 200 by 30 at its top left corner,
    /// then a button as wide below it, laid out: the interface, the field and the button.
    fn interface() -> (Ui, ElementId, ElementId) {
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new([400, 300], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let settings = RootSettings::on(TargetId::MAIN);
        let root = ui.add_root("main", settings, |s| {
            s.direction(uwui::style::FlexDirection::Column)
        });
        let size = |s: uwui::style::StyleBuilder| {
            s.width(Dimension::Pixels(200.0))
                .height(Dimension::Pixels(30.0))
        };
        let (mut field, mut button) = (None, None);
        ui.build(root, 0, |children| {
            field = Some(children.add("field", Element::text_field("").style(size), |_| {}));
            button = Some(children.add("button", Element::button("go").style(size), |_| {}));
        });
        ui.frame(TargetId::MAIN);
        (ui, field.expect("built"), button.expect("built"))
    }

    /// The window's events reach the interface first; it takes a press on a field, the keys that
    /// the field types while it holds the focus, and leaves the game the rest.
    #[test]
    fn the_interface_takes_what_reaches_its_elements_and_leaves_the_game_the_rest() {
        let (mut ui, _, _) = interface();
        let mut input = WindowInput::default();
        // Over nothing: the game's.
        assert!(!input.give(&mut ui, &Event::CursorMoved { x: 300.0, y: 200.0 }, ZERO));
        assert!(!input.give(&mut ui, &press(ButtonState::Pressed), ZERO));
        assert!(!input.give(&mut ui, &press(ButtonState::Released), ZERO));
        assert!(
            !input.give(&mut ui, &typed("w"), ZERO),
            "no element holds the focus"
        );
        // On the field: the interface's, and the keys it types.
        input.give(&mut ui, &Event::CursorMoved { x: 10.0, y: 10.0 }, ZERO);
        assert!(input.give(&mut ui, &press(ButtonState::Pressed), ZERO));
        assert!(input.give(&mut ui, &press(ButtonState::Released), ZERO));
        assert!(input.give(&mut ui, &typed("w"), ZERO));
        assert!(!input.give(&mut ui, &Event::Focused(true), ZERO));
    }

    /// The program that copied may be hung, or stopped in a terminal: the window goes on, a later
    /// paste is that of what is copied then, and what comes too late is not pasted.
    #[test]
    fn a_paste_that_a_program_holds_up_never_holds_the_window() {
        let (mut ui, field, _) = interface();
        let mut input = WindowInput::default();
        input.give(&mut ui, &Event::CursorMoved { x: 10.0, y: 10.0 }, ZERO);
        input.give(&mut ui, &press(ButtonState::Pressed), ZERO);
        input.give(&mut ui, &press(ButtonState::Released), ZERO);
        let mut asked = |ui: &mut Ui| {
            let modifiers = |control| {
                let mut modifiers = slime_platform::Modifiers::default();
                modifiers.control = control;
                Event::ModifiersChanged(modifiers)
            };
            input.give(ui, &modifiers(true), ZERO);
            let mut paste = typed("v");
            if let Event::Key(key) = &mut paste {
                key.physical = KeyCode::KeyV;
                key.text = None;
            }
            input.give(ui, &paste, ZERO);
            input.give(ui, &modifiers(false), ZERO);
            ui.outputs(TargetId::MAIN).clipboard_reads
        };
        let text = |ui: &Ui| ui.field_text(field).map(str::to_owned);
        let long = Duration::from_secs(20);
        let mut pastes = Pastes::default();
        let reads = asked(&mut ui);
        assert_eq!(reads.len(), 1);
        // Held until the end of the test.
        let (_hung, never) = mpsc::channel::<Option<String>>();
        assert!(!pastes.ask(&mut ui, &reads, move || never.recv().ok()?, ZERO));
        assert!(!pastes.answer(&mut ui, Duration::from_millis(1), ZERO));
        // Another program's copy, pasted meanwhile.
        let reads = asked(&mut ui);
        assert!(pastes.ask(&mut ui, &reads, || Some("b".to_owned()), ZERO));
        assert!(pastes.answer(&mut ui, long, ZERO));
        assert_eq!(text(&ui).as_deref(), Some("b"));
        // One that answers late, but not too late, then too late.
        for (late, pasted) in [(Duration::ZERO, "bc"), (Pastes::LATEST, "bc")] {
            let reads = asked(&mut ui);
            pastes.ask(&mut ui, &reads, || Some("c".to_owned()), ZERO);
            let waiting = pastes.waiting.as_mut().expect("asked");
            waiting.asked = waiting.asked.checked_sub(late).expect("a time");
            assert!(pastes.answer(&mut ui, long, ZERO));
            assert_eq!(text(&ui).as_deref(), Some(pasted));
        }
        // One that never answers: the window, at rest, is woken and it is answered with none.
        let (wake, woken) = mpsc::channel();
        ui.set_waker(Arc::new(Woken(wake)).into());
        let reads = asked(&mut ui);
        let (_never_sent, never) = mpsc::channel::<Option<String>>();
        pastes.ask(&mut ui, &reads, move || never.recv().ok()?, ZERO);
        assert!(!pastes.answer(&mut ui, Duration::ZERO, ZERO));
        woken.recv_timeout(long).expect("woken");
        assert!(pastes.answer(&mut ui, Duration::ZERO, ZERO));
        assert_eq!(text(&ui).as_deref(), Some("bc"));
        // No more threads than some wait for programs that never answer.
        let hung: Vec<_> = (0..Pastes::READERS)
            .map(|_| {
                let (hung, never) = mpsc::channel::<Option<String>>();
                let reads = asked(&mut ui);
                pastes.ask(&mut ui, &reads, move || never.recv().ok()?, ZERO);
                hung
            })
            .collect();
        let reads = asked(&mut ui);
        pastes.ask(&mut ui, &reads, || Some("d".to_owned()), ZERO);
        assert!(pastes.answer(&mut ui, long, ZERO), "answered, with none");
        assert_eq!(text(&ui).as_deref(), Some("bc"));
        drop(hung);
    }

    /// The window's focus reaches the interface before the releases that the platform makes as it
    /// leaves: Alt pressed, then the focus lost as Alt and Tab leave the window, gives the bar of
    /// menus nothing at Alt's release
    /// (`docs/adr/0264-the-lifecycle-before-each-targets-size-a-lost-surface-made-again-within-a-budget-m6d5e-cut-in-two.md`).
    #[test]
    fn the_windows_focus_reaches_the_interface() {
        use slime_platform::NamedKey;
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new([400, 300], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let settings = RootSettings::on(TargetId::MAIN);
        let root = ui.add_root("main", settings, |s| s);
        ui.build(root, 0, |children| {
            children.add("bar", Element::menu_bar(), |bar| {
                let item = Element::menu_item("File", "", uwui::tree::ItemMark::Submenu);
                bar.add("file", item, |_| {});
            });
        });
        ui.frame(TargetId::MAIN);
        let alt = |state| {
            Event::Key(KeyEvent {
                physical: KeyCode::AltLeft,
                logical: Key::Named(NamedKey::Alt),
                text: None,
                state,
                repeat: false,
            })
        };
        let mut input = WindowInput::default();
        input.give(&mut ui, &alt(ButtonState::Pressed), ZERO);
        assert!(!input.give(&mut ui, &Event::Focused(false), ZERO));
        input.give(&mut ui, &alt(ButtonState::Released), ZERO);
        assert_eq!(ui.focus(), None, "the bar took no focus");
    }

    /// The pointer's moves reach the interface as one, the last, at the time it came: when another
    /// of the interface's events comes, or the frame starts.
    #[test]
    fn the_pointers_moves_reach_the_interface_as_one_before_the_next_event_or_frame() {
        let (mut ui, field, button) = interface();
        let mut input = WindowInput::default();
        let hovered = |ui: &Ui, id| ui.state(id).is_some_and(|state| state.hovered);
        let at = |millis| EventTime::received(Instant::ZERO + Duration::from_millis(millis));
        input.give(&mut ui, &Event::CursorMoved { x: 10.0, y: 10.0 }, at(1));
        input.give(&mut ui, &Event::CursorMoved { x: 10.0, y: 40.0 }, at(2));
        assert!(!hovered(&ui, field) && !hovered(&ui, button), "held");
        // The window's own events leave it held.
        let raw = Event::RawMotion { delta: [1.0, 0.0] };
        assert!(!input.give(&mut ui, &raw, at(3)));
        assert!(!hovered(&ui, button), "still held");
        // A press reaches the button that the last move came over, after that move.
        assert!(input.give(&mut ui, &press(ButtonState::Pressed), at(4)));
        assert!(hovered(&ui, button) && !hovered(&ui, field));
        assert!(input.give(&mut ui, &press(ButtonState::Released), at(5)));
        // A move held until the frame, then given once: the pointer moved away since stays away.
        input.give(&mut ui, &Event::CursorMoved { x: 10.0, y: 10.0 }, at(6));
        assert!(hovered(&ui, button));
        input.give_moved(&mut ui);
        assert!(hovered(&ui, field) && !hovered(&ui, button));
        let away = host::Input::PointerMoved {
            pointer: Pointer::MOUSE,
            x: 300.0,
            y: 280.0,
        };
        let _ = ui.event(host::Event::new(TargetId::MAIN, at(7), away));
        input.give_moved(&mut ui);
        assert!(!hovered(&ui, field), "given once");
    }

    /// A held move reaches the interface at the time it came, not the frame's: the pointer's rest
    /// over a button with a tooltip starts then.
    #[test]
    fn a_held_move_reaches_the_interface_at_the_time_it_came() {
        let mut ui = Ui::new(Fonts::new());
        let size = TargetSize::new([400, 300], 1.0).expect("a size");
        ui.set_target_size(TargetId::MAIN, size);
        let settings = RootSettings::on(TargetId::MAIN);
        let root = ui.add_root("main", settings, |s| s);
        ui.build(root, 0, |children| {
            let button = Element::button("go").tooltip("Go").style(|s| {
                s.width(Dimension::Pixels(200.0))
                    .height(Dimension::Pixels(30.0))
            });
            children.add("button", button, |_| {});
        });
        ui.frame(TargetId::MAIN);
        let moved_at = Instant::ZERO + Duration::from_secs(1);
        let mut input = WindowInput::default();
        let moved = Event::CursorMoved { x: 10.0, y: 10.0 };
        input.give(&mut ui, &moved, EventTime::received(moved_at));
        // The frame starts later, and takes the move first.
        input.give_moved(&mut ui);
        ui.set_frame_shown(
            TargetId::MAIN,
            uwui::time::FrameShown::simulated(moved_at + Duration::from_millis(100)),
        );
        ui.frame(TargetId::MAIN);
        // A tooltip shows after half a second of rest, from the move, not from the frame.
        assert_eq!(
            ui.next_frame_due(TargetId::MAIN),
            Some(moved_at + Duration::from_millis(500))
        );
    }
}
