//! The windows' input method, through `text-input-v3`
//! (`docs/adr/0387-text-input-one-contract-for-every-platform-a-composition-kept-as-its-field-is-left.md`):
//! the field that the host tells of each window, given to the compositor while the window has its
//! input method, and the method's edits given to the window, whole, at each `done`.
//!
//! One text input serves the seat. What the compositor is asked goes through [`Asks`], so that the
//! rules are tested without one:
//!
//! - *An input starts in two steps.* Whatever ends an input, another field, a window left, is told
//!   by `disable`, then waits for `wl_display.sync` before the next `enable`: Mutter commits what
//!   its method composed once disabled, and names in its `done` the last commit that it saw, so
//!   that the text would reach the next field if its input were already on. What comes meanwhile
//!   goes nowhere, and so does a `done` older than the commit that turned the input on, until one
//!   answers it: niri and COSMIC then name an older one for an edit that crossed a commit, which
//!   the protocol asks to apply.
//! - *A window left turns its input off, and on again once entered*: sway gives a method back to no
//!   other client.
//! - *Every state sent is answered*, by a `done` that says again what is composed: one that changes
//!   nothing is told to no one, and nothing is sent that the compositor has, else the two would
//!   answer each other for ever.
//! - *What changed goes at once*, by the method's own edit too, where the protocol would have it wait
//!   for a `done` that counts every commit: Yuna sends none until its method's next edit, and what
//!   is told is always the field as it is.

use std::ops::Range;

use wayland_client::protocol::{wl_callback, wl_seat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::wp::text_input::zv3::client::{
    zwp_text_input_manager_v3, zwp_text_input_v3,
};

use super::protocol::{Told, window_of};
use super::without_nul;
use crate::WindowId;
use crate::clock;
use crate::text::{self, TextCause, TextEdit, TextField, TextPurpose, TextStart};

/// The most bytes of the text around the caret that the protocol carries.
const MOST: usize = 4000;

/// What the compositor's text input is asked.
trait Asks {
    fn enable(&mut self);
    fn disable(&mut self);
    /// The kind of input, told as it starts.
    fn kind(&mut self, purpose: TextPurpose, multiline: bool);
    /// The text around the caret, its caret and its selection's other end, in bytes.
    fn around(&mut self, text: &str, focus: usize, anchor: usize);
    /// The text told was changed by something else than the input method.
    fn changed_by_another(&mut self);
    /// The box beside which the input method places its window, in the surface's logical pixels.
    fn area(&mut self, area: [i32; 4]);
    /// Applies what was asked since the last.
    fn commit(&mut self);
    /// Asks the on-screen keyboard, which version 1 shows by itself, from version 2 on: whether it
    /// was asked, by a request that the next commit applies.
    fn panel(&mut self) -> bool;
    /// Asks a notice once the compositor did all that was asked before.
    fn sync(&mut self);
}

/// Where the text input stands.
#[derive(Debug, Default, PartialEq)]
enum State {
    /// Off, and the compositor knows it.
    #[default]
    Off,
    /// Turned off: the compositor's notice is awaited before it is turned on again.
    Ending,
    /// On since the commit of the number `since`, which a `done` `answered` or not yet, the
    /// compositor told `sent`.
    On {
        since: u32,
        answered: bool,
        sent: Sent,
    },
}

/// What the compositor was last told of the field.
#[derive(Clone, Debug, PartialEq)]
struct Sent {
    /// The text around the caret, the focus and the anchor; none for a secret, whose text is never
    /// told.
    around: Option<(String, usize, usize)>,
    area: [i32; 4],
}

impl Sent {
    /// What the compositor is told of `field`, in a window drawn at `scale`.
    fn of(field: &TextField, scale: f64) -> Self {
        let around = (field.purpose != TextPurpose::Secret)
            .then(|| text::excerpt(&field.text, field.focus, field.anchor, MOST));
        let [x, y, width, height] = field.area.map(f64::from);
        let (left, top) = ((x / scale).floor(), (y / scale).floor());
        let (right, bottom) = (((x + width) / scale).ceil(), ((y + height) / scale).ceil());
        let around = around.map(|(text, focus, anchor)| (without_nul(text), focus, anchor));
        Self {
            around,
            // A box of no width marks nothing for some methods.
            area: [
                left as i32,
                top as i32,
                ((right - left) as i32).max(1),
                ((bottom - top) as i32).max(1),
            ],
        }
    }
}

/// A window's field, as its host last told it.
struct Taking {
    window: WindowId,
    start: TextStart,
    field: TextField,
    scale: f64,
    /// Who changed it since the compositor was last told; none while nothing waits.
    changed: Option<TextCause>,
}

/// What the method composes: its text, and the part that it marks.
type Composing = (String, Option<Range<usize>>);

/// The rules of the text input, which know no compositor.
#[derive(Default)]
struct Core {
    /// The fields that take text, one a window at most: a few.
    fields: Vec<Taking>,
    last_start: TextStart,
    /// The window that the compositor's input method writes in.
    entered: Option<WindowId>,
    state: State,
    /// The commits sent: the serial that a `done` of the last state names.
    commits: u32,
    /// What the method shows being composed in the window.
    composing: Composing,
    /// What it asked since its last `done`.
    pending: Pending,
    /// What it composed as the compositor gave it: its cursor, and its hint of the clause.
    given: (Option<Range<usize>>, Option<Range<usize>>),
    /// The commit that the last `done` named.
    named: u32,
}

/// What the method asks until its `done`.
#[derive(Default)]
struct Pending {
    composing: Composing,
    /// The part converted, as version 2's hints mark it.
    hinted: Option<Range<usize>>,
    commit: String,
    delete: [usize; 2],
}

impl Core {
    fn field(&mut self, window: WindowId) -> Option<&mut Taking> {
        self.fields.iter_mut().find(|each| each.window == window)
    }

    /// `window`'s field starts to take text.
    fn start(
        &mut self,
        window: WindowId,
        field: TextField,
        scale: f64,
        asks: &mut impl Asks,
    ) -> TextStart {
        let start = self.last_start.next();
        self.last_start = start;
        self.fields.retain(|each| each.window != window);
        self.fields.push(Taking {
            window,
            start,
            field,
            scale,
            changed: None,
        });
        if self.entered == Some(window) {
            self.end(asks);
            self.begin(asks);
        }
        start
    }

    /// `window`'s field changed, by `cause`: sent at the next [`Core::flush`].
    fn update(&mut self, window: WindowId, field: TextField, scale: f64, cause: TextCause) {
        if let Some(told) = self.field(window) {
            told.field = field;
            told.scale = scale;
            if told.changed != Some(TextCause::Other) {
                told.changed = Some(cause);
            }
        }
    }

    /// `window` takes no more text.
    fn stop(&mut self, window: WindowId, asks: &mut impl Asks) {
        self.fields.retain(|each| each.window != window);
        if self.entered == Some(window) {
            self.end(asks);
        }
    }

    /// The input method came to `window`: gives it if an input starts there.
    fn enter(&mut self, window: Option<WindowId>, asks: &mut impl Asks) -> Option<WindowId> {
        self.end(asks);
        self.entered = window;
        self.begin(asks);
        self.on()
    }

    /// The window where the input is on.
    fn on(&self) -> Option<WindowId> {
        let on = matches!(self.state, State::On { .. });
        self.entered.filter(|_| on)
    }

    /// The input method left the window that it was in: gives the edit that writes what it
    /// composed there, as [`Core::done`].
    fn leave(&mut self, asks: &mut impl Asks) -> Option<(WindowId, (TextStart, TextEdit))> {
        let left = self.left();
        self.end(asks);
        self.entered = None;
        left
    }

    /// The edit that writes what the input method composes; none where it composes nothing.
    fn left(&mut self) -> Option<(WindowId, (TextStart, TextEdit))> {
        let (commit, _) = std::mem::take(&mut self.composing);
        let window = self.entered?;
        let start = self.field(window)?.start;
        let edit = TextEdit {
            commit,
            ..TextEdit::default()
        };
        (!edit.commit.is_empty()).then_some((window, (start, edit)))
    }

    /// Turns the input off, if it is on: what the method composed is over.
    fn end(&mut self, asks: &mut impl Asks) {
        self.composing = Composing::default();
        self.pending = Pending::default();
        if matches!(self.state, State::On { .. }) {
            asks.disable();
            self.commit(asks);
            asks.sync();
            self.state = State::Ending;
        }
    }

    /// The compositor did all that ended the last input: the next may start. Gives the window
    /// where it does.
    fn synced(&mut self, asks: &mut impl Asks) -> Option<WindowId> {
        if self.state != State::Ending {
            return None;
        }
        self.state = State::Off;
        self.begin(asks);
        self.on()
    }

    /// Turns the input on, if it is off and the window that has the input method takes text.
    fn begin(&mut self, asks: &mut impl Asks) {
        if self.state != State::Off {
            return;
        }
        let Some(told) = self.entered.and_then(|window| self.field(window)) else {
            return;
        };
        told.changed = None;
        let sent = Sent::of(&told.field, told.scale);
        asks.enable();
        asks.kind(told.field.purpose, told.field.multiline);
        if let Some((text, focus, anchor)) = &sent.around {
            asks.around(text, *focus, *anchor);
        }
        asks.area(sent.area);
        self.commit(asks);
        self.state = State::On {
            since: self.commits,
            answered: false,
            sent,
        };
        // To an input that is on already: KWin shows nothing for another.
        if asks.panel() {
            self.commit(asks);
        }
    }

    /// Tells the compositor what changed of the field since it was last told, if anything did.
    fn flush(&mut self, asks: &mut impl Asks) {
        let State::On { sent, .. } = &mut self.state else {
            return;
        };
        let told = self
            .fields
            .iter_mut()
            .find(|each| Some(each.window) == self.entered);
        let Some(told) = told else { return };
        let Some(cause) = told.changed else { return };
        told.changed = None;
        let now = Sent::of(&told.field, told.scale);
        if now == *sent {
            return;
        }
        if now.around != sent.around
            && let Some((text, focus, anchor)) = &now.around
        {
            asks.around(text, *focus, *anchor);
            if cause == TextCause::Other {
                asks.changed_by_another();
            }
        }
        if now.area != sent.area {
            asks.area(now.area);
        }
        *sent = now;
        self.commit(asks);
    }

    fn commit(&mut self, asks: &mut impl Asks) {
        asks.commit();
        self.commits = self.commits.wrapping_add(1);
    }

    /// The compositor's `done`, which counts `serial` commits: gives the edit that the method
    /// makes, the window that takes it and its field's start.
    fn done(&mut self, serial: u32) -> Option<(WindowId, (TextStart, TextEdit))> {
        let pending = std::mem::take(&mut self.pending);
        let State::On {
            since, answered, ..
        } = &mut self.state
        else {
            return None;
        };
        // Older than the commit that turned the input on, whatever the count's wrap: for the input
        // before.
        if !*answered && (serial.wrapping_sub(*since) as i32) < 0 {
            return None;
        }
        *answered = true;
        let window = self.entered?;
        let start = self.field(window)?.start;
        let (text, marked) = pending.composing;
        // KWin answers each commit by what is composed again, without its hints: a newer commit
        // named, the same text and cursor keep the clause marked.
        let answers = std::mem::replace(&mut self.named, serial) != serial;
        let again = answers && text == self.composing.0 && marked == self.given.0;
        let hinted = pending
            .hinted
            .or_else(|| self.given.1.clone().filter(|_| again));
        self.given = (marked.clone(), hinted.clone());
        let within = |range: Range<usize>| {
            (range.start <= range.end && text.is_char_boundary(range.start) && {
                text.is_char_boundary(range.end)
            })
            .then_some(range)
        };
        // The clause that version 2 marks, else the cursor's; one inside a character places it at
        // the text's end.
        let marked = hinted
            .filter(|_| marked.as_ref().is_some_and(Range::is_empty))
            .and_then(within)
            .or_else(|| marked.map(|range| within(range).unwrap_or(text.len()..text.len())));
        let composing = (text, marked);
        let [delete_before, delete_after] = pending.delete;
        if pending.commit.is_empty()
            && pending.delete == [0, 0]
            && (composing == self.composing
                || composing.0.is_empty() && self.composing.0.is_empty())
        {
            return None;
        }
        self.composing.clone_from(&composing);
        let edit = TextEdit {
            delete_before,
            delete_after,
            // The protocol deletes around the selection alone, and writes before the caret.
            delete_selection: false,
            write_after: String::new(),
            commit: pending.commit,
            composing: composing.0,
            marked: composing.1,
        };
        Some((window, (start, edit)))
    }
}

/// The compositor's text input and what serves it, for the seat that the layer reads.
#[derive(Default)]
pub(super) struct TextInputs {
    /// The compositor's manager, if it gives one.
    pub(super) manager: Option<zwp_text_input_manager_v3::ZwpTextInputManagerV3>,
    input: Option<zwp_text_input_v3::ZwpTextInputV3>,
    core: Core,
    /// The window where an input just started without an image to follow, whose box the compositor
    /// takes, from version 2 on, with the window's next one.
    pub(super) unplaced: Option<WindowId>,
}

/// The notice of [`Asks::sync`].
struct Synced;

/// The compositor's text input, asked; where the seat has none, no input ever turns on, and
/// nothing is asked.
struct Asked<'a> {
    input: Option<&'a zwp_text_input_v3::ZwpTextInputV3>,
    connection: &'a Connection,
    queue: &'a QueueHandle<Told>,
}

impl Asks for Asked<'_> {
    fn enable(&mut self) {
        if let Some(input) = self.input {
            input.enable();
        }
    }

    fn disable(&mut self) {
        if let Some(input) = self.input {
            input.disable();
        }
    }

    fn kind(&mut self, purpose: TextPurpose, multiline: bool) {
        use zwp_text_input_v3::{ContentHint as Hint, ContentPurpose as Purpose};
        let Some(input) = self.input else { return };
        let (mut hint, purpose) = match purpose {
            TextPurpose::Text => (Hint::None, Purpose::Normal),
            TextPurpose::Secret => (Hint::HiddenText | Hint::SensitiveData, Purpose::Password),
        };
        if multiline {
            hint |= Hint::Multiline;
        }
        // From version 2 on, what the method composes is given to a client that says it shows it.
        if input.version() >= 2 {
            hint |= Hint::PreeditShown;
        }
        input.set_content_type(hint, purpose);
    }

    fn around(&mut self, text: &str, focus: usize, anchor: usize) {
        if let Some(input) = self.input {
            // Within `MOST`.
            input.set_surrounding_text(text.to_owned(), focus as i32, anchor as i32);
        }
    }

    fn changed_by_another(&mut self) {
        if let Some(input) = self.input {
            input.set_text_change_cause(zwp_text_input_v3::ChangeCause::Other);
        }
    }

    fn area(&mut self, [x, y, width, height]: [i32; 4]) {
        if let Some(input) = self.input {
            input.set_cursor_rectangle(x, y, width, height);
        }
    }

    fn commit(&mut self) {
        if let Some(input) = self.input {
            input.commit();
        }
    }

    fn panel(&mut self) -> bool {
        let input = self.input.filter(|input| input.version() >= 2);
        if let Some(input) = input {
            input.show_input_panel();
        }
        input.is_some()
    }

    fn sync(&mut self) {
        self.connection.display().sync(self.queue, Synced);
    }
}

impl TextInputs {
    /// The rules, and the compositor's text input that they ask.
    fn with<'a>(
        &'a mut self,
        connection: &'a Connection,
        queue: &'a QueueHandle<Told>,
    ) -> (&'a mut Core, Asked<'a>) {
        let asked = Asked {
            input: self.input.as_ref(),
            connection,
            queue,
        };
        (&mut self.core, asked)
    }

    /// Follows the input method of `seat`, the one that the layer reads.
    pub(super) fn take_seat(&mut self, seat: &wl_seat::WlSeat, queue: &QueueHandle<Told>) {
        self.input = self
            .manager
            .as_ref()
            .map(|manager| manager.get_text_input(seat, queue, ()));
    }

    /// The seat went, and its input method with it: gives the edit that writes what it composed,
    /// as [`Core::leave`].
    pub(super) fn seat_gone(&mut self) -> Option<(WindowId, (TextStart, TextEdit))> {
        self.input.take()?.destroy();
        let left = self.core.left();
        // The next seat's text input counts from nothing; the fields told stay.
        self.core = Core {
            fields: std::mem::take(&mut self.core.fields),
            last_start: self.core.last_start,
            ..Core::default()
        };
        left
    }

    /// `window`'s field starts to take text ([`crate::Layer::start_text`]), its window drawn at
    /// `scale`; none where the compositor gives no input method.
    pub(super) fn start(
        &mut self,
        (connection, queue): (&Connection, &QueueHandle<Told>),
        window: WindowId,
        field: TextField,
        scale: f64,
    ) -> Option<TextStart> {
        self.manager.as_ref()?;
        let (core, mut asked) = self.with(connection, queue);
        Some(core.start(window, field, scale, &mut asked))
    }

    /// [`crate::Layer::update_text`].
    pub(super) fn update(
        &mut self,
        window: WindowId,
        field: TextField,
        scale: f64,
        cause: TextCause,
    ) {
        self.core.update(window, field, scale, cause);
    }

    /// [`crate::Layer::stop_text`], and a window that closes.
    pub(super) fn stop(
        &mut self,
        (connection, queue): (&Connection, &QueueHandle<Told>),
        window: WindowId,
    ) {
        let (core, mut asked) = self.with(connection, queue);
        core.stop(window, &mut asked);
    }

    /// Tells the compositor what changed of the field: before the commit of an image, which
    /// carries the box from version 2 on, and before a wait.
    pub(super) fn flush(&mut self, connection: &Connection, queue: &QueueHandle<Told>) {
        let (core, mut asked) = self.with(connection, queue);
        core.flush(&mut asked);
    }

    /// The input method came to `window`, one of the layer's.
    fn entered(
        &mut self,
        window: Option<WindowId>,
        (connection, queue): (&Connection, &QueueHandle<Told>),
    ) {
        let (core, mut asked) = self.with(connection, queue);
        let started = core.enter(window, &mut asked);
        self.started(started);
    }

    /// The input method left ([`Core::leave`]).
    fn left(
        &mut self,
        (connection, queue): (&Connection, &QueueHandle<Told>),
    ) -> Option<(WindowId, (TextStart, TextEdit))> {
        let (core, mut asked) = self.with(connection, queue);
        core.leave(&mut asked)
    }

    /// The compositor did all that ended the last input.
    fn synced(&mut self, (connection, queue): (&Connection, &QueueHandle<Told>)) {
        let (core, mut asked) = self.with(connection, queue);
        let started = core.synced(&mut asked);
        self.started(started);
    }

    /// An input started in `window`, if in any, between two turns of the host.
    fn started(&mut self, window: Option<WindowId>) {
        if window.is_some()
            && self
                .input
                .as_ref()
                .is_some_and(|input| input.version() >= 2)
        {
            self.unplaced = window;
        }
    }
}

delegate_noop!(Told: zwp_text_input_manager_v3::ZwpTextInputManagerV3);

impl Dispatch<zwp_text_input_v3::ZwpTextInputV3, ()> for Told {
    fn event(
        told: &mut Self,
        input: &zwp_text_input_v3::ZwpTextInputV3,
        event: zwp_text_input_v3::Event,
        _: &(),
        connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        use zwp_text_input_v3::Event;
        // What a seat gone still sends is no one's.
        if told.text.input.as_ref() != Some(input) {
            return;
        }
        let pending = &mut told.text.core.pending;
        match event {
            Event::Enter { surface } => {
                told.text.entered(window_of(&surface), (connection, queue));
            }
            Event::Leave { .. } => {
                if let Some((window, edit)) = told.text.left((connection, queue)) {
                    told.text_edited(window, edit, clock::now());
                }
            }
            Event::PreeditString {
                text,
                cursor_begin,
                cursor_end,
            } => {
                // Negative places hide the caret.
                let place = |byte: i32| usize::try_from(byte).ok();
                let marked = place(cursor_begin).zip(place(cursor_end));
                pending.composing = (text.unwrap_or_default(), marked.map(|(from, to)| from..to));
            }
            Event::PreeditHint { start, end, hint } => {
                if hint == WEnum::Value(zwp_text_input_v3::PreeditHint::Selection) {
                    pending.hinted = Some(start as usize..end as usize);
                }
            }
            Event::CommitString { text } => pending.commit = text.unwrap_or_default(),
            Event::DeleteSurroundingText {
                before_length,
                after_length,
            } => pending.delete = [before_length as usize, after_length as usize],
            Event::Done { serial } => {
                if let Some((window, edit)) = told.text.core.done(serial) {
                    told.text_edited(window, edit, clock::now());
                }
            }
            // A button of the on-screen keyboard's and the method's language, which nothing of the
            // interface reads.
            _ => {}
        }
    }
}

impl Dispatch<wl_callback::WlCallback, Synced> for Told {
    fn event(
        told: &mut Self,
        _: &wl_callback::WlCallback,
        _: wl_callback::Event,
        _: &Synced,
        connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        told.text.synced((connection, queue));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the compositor was asked, in order, in words, and whether it is of version 2.
    #[derive(Default)]
    struct Asked(Vec<String>, bool);

    impl Asks for Asked {
        fn enable(&mut self) {
            self.0.push("enable".to_owned());
        }
        fn disable(&mut self) {
            self.0.push("disable".to_owned());
        }
        fn kind(&mut self, purpose: TextPurpose, multiline: bool) {
            self.0.push(format!("{purpose:?} {multiline}"));
        }
        fn around(&mut self, text: &str, focus: usize, anchor: usize) {
            self.0.push(format!("{text} {focus} {anchor}"));
        }
        fn changed_by_another(&mut self) {
            self.0.push("another".to_owned());
        }
        fn area(&mut self, area: [i32; 4]) {
            self.0.push(format!("{area:?}"));
        }
        fn commit(&mut self) {
            self.0.push("commit".to_owned());
        }
        fn panel(&mut self) -> bool {
            if self.1 {
                self.0.push("panel".to_owned());
            }
            self.1
        }
        fn sync(&mut self) {
            self.0.push("sync".to_owned());
        }
    }

    impl Asked {
        fn take(&mut self) -> Vec<String> {
            std::mem::take(&mut self.0)
        }
    }

    const A: WindowId = WindowId(1);
    const B: WindowId = WindowId(2);

    /// A field that holds `text`, its caret at its end.
    fn field(text: &str) -> TextField {
        TextField {
            text: text.to_owned(),
            anchor: text.len(),
            focus: text.len(),
            area: [10.0, 20.0, 1.0, 16.0],
            ..TextField::default()
        }
    }

    /// The rules with `A` entered and a field that holds `text` on there, and what is asked.
    fn on(text: &str) -> (Core, Asked) {
        let (mut core, mut asked) = (Core::default(), Asked::default());
        core.start(A, field(text), 1.0, &mut asked);
        core.enter(Some(A), &mut asked);
        asked.take();
        assert_eq!(core.done(core.commits), None);
        (core, asked)
    }

    fn composes(core: &mut Core, text: &str) -> Option<(WindowId, (TextStart, TextEdit))> {
        core.pending.composing = (text.to_owned(), Some(text.len()..text.len()));
        core.done(core.commits)
    }

    fn composing(text: &str, marked: Range<usize>) -> TextEdit {
        TextEdit {
            composing: text.to_owned(),
            marked: Some(marked),
            ..TextEdit::default()
        }
    }

    #[test]
    fn an_input_starts_once_the_window_is_entered_with_all_that_the_field_is() {
        let (mut core, mut asked) = (Core::default(), Asked::default());
        core.start(A, field("ab"), 1.0, &mut asked);
        assert!(asked.take().is_empty(), "sway's method never comes back");
        core.enter(Some(A), &mut asked);
        let all = [
            "enable",
            "Text false",
            "ab 2 2",
            "[10, 20, 1, 16]",
            "commit",
        ];
        assert_eq!(asked.take(), all);
        // Nothing changed: nothing is sent, however often the host tells it.
        core.update(A, field("ab"), 1.0, TextCause::Other);
        core.flush(&mut asked);
        assert!(asked.take().is_empty());
        // Another window's field waits for its own window.
        core.start(B, field("b"), 1.0, &mut asked);
        assert!(asked.take().is_empty());
    }

    #[test]
    fn a_window_that_takes_no_text_turns_nothing_on() {
        let (mut core, mut asked) = (Core::default(), Asked::default());
        core.enter(Some(A), &mut asked);
        assert_eq!(core.leave(&mut asked), None);
        core.enter(None, &mut asked);
        core.flush(&mut asked);
        assert!(asked.take().is_empty());
    }

    #[test]
    fn a_field_after_another_waits_until_the_compositor_ended_the_first() {
        let (mut core, mut asked) = on("ab");
        assert!(composes(&mut core, "한").is_some());
        let old = core.commits;
        let next = core.start(A, field(""), 1.0, &mut asked);
        assert_ne!(next, TextStart(1), "an edit on its way names the first");
        assert_eq!(asked.take(), ["disable", "commit", "sync"]);
        // What the method composed comes after all, before the notice then after it, and reaches
        // no field.
        core.pending.commit = "한".to_owned();
        assert_eq!(core.done(old), None);
        core.pending.commit = "한".to_owned();
        core.synced(&mut asked);
        assert_eq!(asked.take()[0], "enable");
        assert_eq!(core.done(old + 1), None);
        // The new field's own does, the same text among them, and what was half asked before is
        // not in it.
        assert_eq!(
            composes(&mut core, "한"),
            Some((A, (next, composing("한", 3..3))))
        );
        core.pending.delete = [1, 0];
        core.start(A, field(""), 1.0, &mut asked);
        core.synced(&mut asked);
        assert_eq!(core.done(core.commits), None);
    }

    #[test]
    fn a_field_stopped_turns_its_input_off() {
        let (mut core, mut asked) = on("");
        core.start(B, field(""), 1.0, &mut asked);
        core.stop(B, &mut asked);
        assert!(asked.take().is_empty(), "another window's");
        core.stop(A, &mut asked);
        assert_eq!(asked.take(), ["disable", "commit", "sync"]);
    }

    #[test]
    fn a_long_text_is_told_within_what_the_protocol_carries() {
        let sent = Sent::of(&field(&"é".repeat(MOST)), 1.0);
        let (text, focus, _) = sent.around.expect("no secret");
        assert_eq!((text.len(), focus), (MOST, MOST));
    }

    #[test]
    fn a_field_stopped_while_the_compositor_ends_it_stays_off() {
        let (mut core, mut asked) = on("");
        core.start(A, field(""), 1.0, &mut asked);
        core.stop(A, &mut asked);
        assert_eq!(core.synced(&mut asked), None);
        assert_eq!(asked.take(), ["disable", "commit", "sync"]);
        assert_eq!(core.state, State::Off);
    }

    #[test]
    fn a_window_left_turns_its_input_off_and_on_again_once_entered() {
        let (mut core, mut asked) = on("ab");
        assert!(composes(&mut core, "x").is_some());
        let written = TextEdit {
            commit: "x".to_owned(),
            ..TextEdit::default()
        };
        let left = Some((A, (TextStart(1), written)));
        assert_eq!(core.leave(&mut asked), left, "what it composed there");
        assert_eq!(asked.take(), ["disable", "commit", "sync"]);
        assert_eq!(core.synced(&mut asked), None, "the window is still left");
        core.start(A, field("ab"), 1.0, &mut asked);
        assert!(asked.take().is_empty(), "nor for a field that starts there");
        core.enter(Some(A), &mut asked);
        assert_eq!(asked.take()[0], "enable");
        assert_eq!(core.leave(&mut asked), None);
        asked.take();
        core.enter(Some(A), &mut asked);
        assert!(asked.take().is_empty(), "the notice first");
        assert_eq!(core.synced(&mut asked), Some(A));
        assert_eq!(asked.take()[0], "enable");
        // What was composed there before is not composed any more.
        assert_eq!(core.leave(&mut asked), None);
    }

    #[test]
    fn what_changes_nothing_is_told_to_no_one() {
        let (mut core, _) = on("");
        assert_eq!(composes(&mut core, ""), None);
        assert!(composes(&mut core, "に").is_some());
        assert_eq!(composes(&mut core, "に"), None, "said again");
        assert_eq!(
            composes(&mut core, ""),
            Some((A, (TextStart(1), composing("", 0..0))))
        );
        // The same text written twice is two edits.
        for _ in 0..2 {
            core.pending.commit = "a".to_owned();
            assert!(core.done(core.commits).is_some());
        }
        core.pending.delete = [1, 0];
        assert!(core.done(core.commits).is_some());
    }

    #[test]
    fn an_edit_is_given_whole_and_its_parts_on_characters_edges() {
        let (mut core, _) = on("");
        core.pending = Pending {
            composing: ("にほん".to_owned(), Some(0..3)),
            hinted: None,
            commit: "é".to_owned(),
            delete: [2, 3],
        };
        let whole = TextEdit {
            delete_before: 2,
            delete_after: 3,
            commit: "é".to_owned(),
            composing: "にほん".to_owned(),
            marked: Some(0..3),
            ..TextEdit::default()
        };
        assert_eq!(core.done(core.commits), Some((A, (TextStart(1), whole))));
        // Version 2's hint marks the clause, where the cursor alone says none; places inside a
        // character, or past the text, mark nothing.
        for (cursor, hinted, marked) in [
            (Some(9..9), Some(3..6), Some(3..6)),
            (Some(0..3), Some(3..6), Some(0..3)),
            (Some(9..9), Some(3..7), Some(9..9)),
            (Some(0..0), Some(Range { start: 6, end: 3 }), Some(0..0)),
            (Some(1..1), None, Some(9..9)),
            (Some(0..99), None, Some(9..9)),
            (None, Some(3..6), None),
        ] {
            core.composing = Composing::default();
            core.pending.composing = ("にほん".to_owned(), cursor);
            core.pending.hinted = hinted;
            let (_, (_, edit)) = core.done(core.commits).expect("a composition");
            assert_eq!(edit.marked, marked);
        }
    }

    #[test]
    fn a_clause_stays_marked_as_the_compositor_says_again_what_is_composed() {
        // KWin answers each commit of the program's so, without the hint.
        let (mut core, mut asked) = on("");
        let given = |core: &mut Core, hinted| {
            core.pending.composing = ("にほん".to_owned(), Some(9..9));
            core.pending.hinted = hinted;
            core.done(core.commits)
        };
        let (_, (_, edit)) = given(&mut core, Some(0..3)).expect("a composition");
        assert_eq!(edit.marked, Some(0..3));
        let mut moved = field("");
        moved.area[0] = 30.0;
        core.update(A, moved, 1.0, TextCause::InputMethod);
        core.flush(&mut asked);
        assert_eq!(given(&mut core, None), None, "said again");
        // The method itself takes the mark away.
        let (_, (_, edit)) = given(&mut core, None).expect("no clause any more");
        assert_eq!(edit.marked, Some(9..9));
    }

    #[test]
    fn what_changed_is_told_at_once_with_who_changed_it() {
        let (mut core, mut asked) = on("");
        core.update(A, field("a"), 1.0, TextCause::Other);
        core.flush(&mut asked);
        assert_eq!(asked.take(), ["a 1 1", "another", "commit"]);
        // A `done` that has not seen it is applied, and what it changed waits for no other, which
        // may never come.
        core.pending.commit = "b".to_owned();
        assert!(core.done(core.commits - 1).is_some());
        core.update(A, field("ab"), 1.0, TextCause::InputMethod);
        core.flush(&mut asked);
        assert_eq!(asked.take(), ["ab 2 2", "commit"]);
        // The method's change and a key's before they are told: the key's.
        core.update(A, field("abcd"), 1.0, TextCause::Other);
        core.update(A, field("abcde"), 1.0, TextCause::InputMethod);
        core.flush(&mut asked);
        assert_eq!(asked.take(), ["abcde 5 5", "another", "commit"]);
    }

    #[test]
    fn an_edit_that_crossed_a_commit_is_applied_whatever_commit_it_names() {
        // Smithay, under niri and COSMIC, names the commit 0 then.
        let (mut core, mut asked) = on("");
        assert!(composes(&mut core, "한").is_some());
        let mut moved = field("");
        moved.area[0] = 30.0;
        core.update(A, moved, 1.0, TextCause::InputMethod);
        core.flush(&mut asked);
        core.pending.commit = "한".to_owned();
        let edit =
            |given: Option<(WindowId, (TextStart, TextEdit))>| given.map(|(_, (_, e))| e.commit);
        assert_eq!(edit(core.done(0)).as_deref(), Some("한"));
        // For the next field, what the method answered to the one before still goes nowhere.
        core.start(A, field(""), 1.0, &mut asked);
        core.synced(&mut asked);
        core.pending.commit = "old".to_owned();
        assert_eq!(core.done(0), None);
        assert_eq!(core.done(core.commits), None);
        core.pending.commit = "new".to_owned();
        assert_eq!(edit(core.done(0)).as_deref(), Some("new"));
    }

    #[test]
    fn an_on_screen_keyboard_is_asked_once_the_input_is_on() {
        let (mut core, mut asked) = (Core::default(), Asked(Vec::new(), true));
        core.start(A, field("ab"), 1.0, &mut asked);
        assert_eq!(core.enter(Some(A), &mut asked), Some(A));
        assert_eq!(asked.take()[4..], ["commit", "panel", "commit"]);
        assert_eq!(core.commits, 2);
        // The first commit's `done` answers the input.
        core.pending.commit = "a".to_owned();
        assert!(core.done(1).is_some());
    }

    #[test]
    fn a_nul_is_told_as_a_space() {
        let sent = Sent::of(&field("a\0é\0"), 1.0);
        assert_eq!(sent.around, Some(("a é ".to_owned(), 5, 5)));
    }

    #[test]
    fn the_count_of_commits_wraps() {
        let (mut core, mut asked) = on("");
        core.commits = u32::MAX;
        core.start(A, field(""), 1.0, &mut asked);
        core.synced(&mut asked);
        assert_eq!(core.commits, 1);
        core.pending.commit = "old".to_owned();
        assert_eq!(core.done(u32::MAX), None);
        assert!(composes(&mut core, "new").is_some());
    }

    #[test]
    fn the_box_is_in_logical_pixels_and_covers_the_physical_one() {
        let (mut core, mut asked) = on("");
        let mut moved = field("");
        moved.area = [100.0, 33.0, 1.0, 20.0];
        core.update(A, moved.clone(), 1.5, TextCause::InputMethod);
        core.flush(&mut asked);
        assert_eq!(asked.take(), ["[66, 22, 2, 14]", "commit"]);
        // A caret of no width still marks a place.
        moved.area = [90.0, 30.0, 0.0, 30.0];
        core.update(A, moved, 1.5, TextCause::InputMethod);
        core.flush(&mut asked);
        assert_eq!(asked.take(), ["[60, 20, 1, 20]", "commit"]);
    }

    #[test]
    fn a_secrets_text_is_told_to_no_one() {
        let (mut core, mut asked) = (Core::default(), Asked::default());
        let mut secret = field("my words");
        secret.purpose = TextPurpose::Secret;
        core.enter(Some(A), &mut asked);
        core.start(A, secret.clone(), 1.0, &mut asked);
        secret.text.push('!');
        core.update(A, secret, 1.0, TextCause::Other);
        core.flush(&mut asked);
        let all = ["enable", "Secret false", "[10, 20, 1, 16]", "commit"];
        assert_eq!(asked.take(), all);
    }
}
