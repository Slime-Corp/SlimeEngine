//! The host's events and outputs on the interface
//! (`docs/adr/0253-input-as-the-hosts-events-each-targets-outputs-m6d5c-cut-in-three.md`):
//! [`Ui::event`] hands each event to the input's handlers, and [`Ui::outputs`] tells what the
//! host shows of the interface, the cursor and the input method, and what it asks of the
//! clipboard, as it changed; [`Ui::resumed`] tells the program that the system resumed.

use crate::input::CursorShape;
#[cfg(feature = "test-input")]
use crate::input::{ButtonState, Ime, KeyEvent, Modifiers, MouseButton, Pointer, ScrollDelta};

use super::interact::Follows;
use super::{ElementId, Ui};
use crate::Rect;
use crate::action::ActionKind;
#[cfg(feature = "test-input")]
use crate::host::Person;
use crate::host::{Answer, Event, Input, InputMethod, Outputs, TargetId, TextInput};
#[cfg(feature = "test-input")]
use crate::time::EventTime;

/// What the host was last told of a target's outputs ([`Ui::outputs`]), against which the next
/// reading tells what changed.
#[derive(Debug, Default)]
pub(super) struct Told {
    cursor: CursorShape,
    /// The field whose input the host was last told started, while it takes text.
    field: Option<ElementId>,
    /// What that field's input was told as.
    input: TextInput,
    /// Whether that field's input ended since: it lost the focus, or took a text that the input
    /// method did not compose while it composed.
    ended: bool,
    /// The box last told, while a field takes text.
    area: Option<Rect>,
}

impl Told {
    /// The input of the field that holds the focus, or held it, ends, and starts again if it takes
    /// text as the host reads the outputs.
    pub(super) fn input_ended(&mut self) {
        self.ended = true;
    }

    /// Whether the input that the host was last told ended since: what the input method still
    /// gives was for it.
    pub(super) fn ends(&self) -> bool {
        self.ended && self.field.is_some()
    }
}

impl Ui {
    /// Tells the program that the system resumed after a suspend, `suspended` long: an
    /// [`ActionKind::Resumed`] in its queue ([`Ui::take_actions`]). A host gives it once for each
    /// resume, as soon as it learns it, before the input events that it gives with it, so that the
    /// program reads that what it holds may be old before it acts on any of them. The interface
    /// itself changes nothing: what it waits for counts on the host's clock, which counts the time
    /// suspended
    /// (`docs/adr/0315-a-resume-told-by-the-kernels-own-notice-and-given-to-the-program-as-an-action.md`).
    pub fn resumed(&mut self, suspended: std::time::Duration) {
        self.queue(None, ActionKind::Resumed { suspended });
    }

    /// Gives the interface an input event that came to `event.target` at `event.time`, and answers
    /// at once whether it took it, which a game then leaves ([`Input`] says what each does). The
    /// interface's time moves to the event's, never back, so that what it starts, the pointer's
    /// rest before a tooltip shows or a submenu opens, starts then. A key, a button or the window's
    /// focus given makes its target the active one ([`Ui::active_target`]).
    ///
    /// An event reaches the roots of its own target alone. The interface knows a target from its
    /// first root, [`TargetId::MAIN`] from the start: an event for a target that it does not know
    /// is not taken and changes nothing but the time. A known target whose roots are gone keeps
    /// its input: its events reach no element, a release whose press it took is taken, and a key
    /// reaches the shortcuts that need no focus. An answer of the clipboard, which names its read,
    /// is taken on any target
    /// (`docs/adr/0257-targets-known-from-their-first-root-a-moved-root-below-its-new-targets-modal-root.md`).
    pub fn event(&mut self, event: Event<'_>) -> Answer {
        self.now = self.now.max(event.time.at);
        let t = event.target;
        if let Input::ClipboardText { read, text } = event.input {
            return Answer::of(self.clipboard_answer(read, text));
        }
        if !self.interaction.knows(t) {
            return Answer::NotTaken;
        }
        let follows = match event.input {
            Input::PointerMoved { pointer, x, y } => {
                self.interaction
                    .of_mut(t)
                    .follows(pointer, Some([x, y]), false)
            }
            Input::PointerButton { pointer, .. } => {
                self.interaction.of_mut(t).follows(pointer, None, false)
            }
            Input::PointerLeft { pointer } => {
                self.interaction.of_mut(t).follows(pointer, None, true)
            }
            _ => Follows::Yes,
        };
        if follows == Follows::No {
            return Answer::NotTaken;
        }
        if follows == Follows::Leaving {
            self.pointer_left_input(t);
            self.press_given_up(t);
            if let Some([x, y]) = self.interaction.of_mut(t).take_mouse_at() {
                let _ = self.pointer_moved_input(t, x, y);
            }
            return Answer::NotTaken;
        }
        if matches!(event.input, Input::Key(_) | Input::PointerButton { .. }) {
            self.interaction.activate(t);
        }
        let taken = match event.input {
            Input::PointerMoved { x, y, .. } => self.pointer_moved_input(t, x, y),
            Input::PointerLeft { .. } => {
                self.pointer_left_input(t);
                false
            }
            Input::PointerButton {
                pointer,
                button,
                state,
            } => self.pointer_button_input(t, pointer, button, state),
            Input::Wheel(delta) => self.wheel_input(t, delta),
            Input::Modifiers(modifiers) => {
                self.interaction.of_mut(t).modifiers = modifiers;
                false
            }
            Input::Focus(true) => {
                self.interaction.activate(t);
                self.person_roots_focused(t);
                self.guards_wait_again(t, &[]);
                false
            }
            Input::Focus(false) => {
                self.focus_lost_input(t);
                false
            }
            Input::Key(key) => {
                self.clipboard.left_to_platform = false;
                let taken = self.key_input(t, key);
                if std::mem::take(&mut self.clipboard.left_to_platform) {
                    return Answer::TakenLeftToPlatform;
                }
                taken
            }
            Input::InputMethod(ime) => self.ime_input(t, ime),
            Input::EditAround {
                before,
                after,
                selection,
                write_after,
                unit,
            } => self.edit_around(t, [before, after], selection, write_after, unit),
            Input::Copy => self.copy_input(t, false),
            Input::Cut => self.copy_input(t, true),
            Input::Paste(text) => self.paste_input(t, text),
            Input::ClipboardText { .. } => unreachable!("answered above"),
        };
        Answer::of(taken)
    }

    /// What `target` shows of the interface and changed since the host last read it: the
    /// pointer's shape where its pointer is; the input method, on as a field's input starts, off
    /// once no field holds its focus; the caret's box of its field that takes text, and whether the
    /// text around it changed; the text to write on the clipboard and the reads asked of it, a
    /// field's on its own target and the program's on the active one. The host reads them after each
    /// frame, and after an event whose effect it shows at once, a key of paste, whose read a
    /// platform that asks the person before a program reads lets through only in answer to the key; a
    /// target that the interface does not know has none. They are the host's alone: what another
    /// reader takes, the host is not told.
    pub fn outputs(&mut self, target: TargetId) -> Outputs {
        if !self.interaction.knows(target) {
            return Outputs::default();
        }
        let cursor = self.cursor(target);
        let field = self.focused_field(target);
        let node = field.and_then(|field| self.node_mut(field));
        let (input, area, text_changed) = match node {
            Some(node) => {
                let mut input = super::field::input_of(&node.element.kind);
                match node.field.as_mut() {
                    Some(field) => {
                        input.secret = field.was_secret;
                        (input, Some(field.area()), field.changed_by.take())
                    }
                    None => (input, None, None),
                }
            }
            None => (TextInput::default(), None, None),
        };
        let told = &mut self.interaction.of_mut(target).told;
        let input_method = match field {
            Some(_) if field != told.field || told.ended || input != told.input => {
                Some(InputMethod::On(input))
            }
            None if told.field.is_some() => Some(InputMethod::Off),
            _ => None,
        };
        let starts = matches!(input_method, Some(InputMethod::On(_)));
        let input_area = if starts || area != told.area {
            area
        } else {
            None
        };
        told.field = field;
        told.input = input;
        told.ended = false;
        told.area = area;
        let cursor = (cursor != told.cursor).then(|| {
            told.cursor = cursor;
            cursor
        });
        let (clipboard_write, clipboard_reads) = self.clipboard.take(target);
        Outputs {
            cursor,
            input_method,
            input_area,
            text_changed: text_changed.filter(|_| !starts),
            clipboard_write,
            clipboard_reads,
            window: self.take_frame_requests(target),
        }
    }
}

#[cfg(feature = "test-input")]
impl Person for Ui {
    fn pointer_moved(&mut self, x: f32, y: f32) {
        let _ = self.person(Input::PointerMoved {
            pointer: Pointer::MOUSE,
            x,
            y,
        });
    }

    fn pointer_left(&mut self) {
        let _ = self.person(Input::PointerLeft {
            pointer: Pointer::MOUSE,
        });
    }

    fn pointer_button(&mut self, button: MouseButton, state: ButtonState) -> bool {
        self.person(Input::PointerButton {
            pointer: Pointer::MOUSE,
            button,
            state,
        })
        .taken()
    }

    fn wheel(&mut self, delta: ScrollDelta) -> bool {
        self.person(Input::Wheel(delta)).taken()
    }

    fn modifiers(&mut self, modifiers: Modifiers) {
        let _ = self.person(Input::Modifiers(modifiers));
    }

    fn key(&mut self, key: &KeyEvent) -> bool {
        self.person(Input::Key(key)).taken()
    }

    fn ime(&mut self, ime: &Ime) -> bool {
        self.person(Input::InputMethod(ime)).taken()
    }

    fn serve_clipboard(&mut self, board: &mut Option<String>) -> Outputs {
        let outputs = self.outputs(TargetId::MAIN);
        if let Some(text) = &outputs.clipboard_write {
            *board = Some(text.clone());
        }
        for &read in &outputs.clipboard_reads {
            let text = board.as_deref();
            let _ = self.person(Input::ClipboardText { read, text });
        }
        outputs
    }
}

#[cfg(feature = "test-input")]
impl Ui {
    /// `input` given on the main target at the interface's latest time ([`Person`]).
    fn person(&mut self, input: Input<'_>) -> Answer {
        let time = EventTime::simulated(self.now);
        self.event(Event::new(TargetId::MAIN, time, input))
    }
}
