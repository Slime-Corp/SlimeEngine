//! The clipboard on X11: the selection `CLIPBOARD`, which one program owns and gives, piece by
//! piece if long, to each that asks. The rules are the Inter-Client Communication Conventions
//! Manual's (ICCCM), section 2, and freedesktop's specification of the clipboard's managers; the
//! limits of time and number, Wayland's (`crate::transfer`)
//! (`docs/adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md`,
//! `docs/adr/0384-x11s-clipboard-a-copy-at-the-persons-time-a-read-at-the-servers.md`).
//!
//! - *A copy* takes the selection for a window of the layer's that never shows, at the server's
//!   time of the person's last key, button or touch. The server refuses, without a word, a time
//!   older than another program's copy: the layer asks who owns the selection, and holds the text
//!   only if it does. It gives it to each program that asks: the text last copied.
//! - *A read* asks the selection's owner, the program itself included, for each name of a text in
//!   turn until it gives one. It asks at the server's own time, told by a property written on the
//!   read's window: an owner refuses a request older than its copy, and a program may read
//!   without a person's input. Each read has a window of its own, destroyed with it, so that what
//!   an owner writes after its read was given up reaches no other.
//! - *A long text* goes in pieces (`INCR`), each written once the reader deleted the one before.
//!   The other program's window is watched while the transfer lasts: its end ends the transfer.
//! - *As the run ends*, the text is handed over to the desktop's clipboard manager, if one runs.
//!
//! All of it goes within the loop, event by event, never waiting for another program: the layer
//! waits for the server's replies alone.

use std::sync::Arc;
use std::time::Duration;

use uwui_types::time::Instant;
use x11rb::connection::{Connection, RequestConnection};
use x11rb::errors::ReplyError;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    self, Atom, AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, CreateWindowAux,
    EventMask, PropMode, Property, SelectionNotifyEvent, SelectionRequestEvent, Timestamp,
    WindowClass,
};
use x11rb::wrapper::ConnectionExt as _;
use x11rb::xcb_ffi::XCBConnection;

use super::Atoms;
use crate::ClipboardRead;
use crate::clipboard::{MOST_READ, latin1_of, text_of, text_of_latin1};
use crate::clock;
use crate::transfer::{MOST_AT_ONCE, end_waits, read_due, write_due};

/// The most bytes that one piece of a long text holds. The server holds a piece for each transfer,
/// and the interface waits for one at a time. Tk refuses a property past 400,000 bytes.
const PIECE: usize = 390 << 10;
/// What GTK 4 reads at a time, up to 4.24.1 at least: a piece no longer than it, come while it waits,
/// makes it forget its next read, and the text is never pasted (ADR-0384).
const SHORT: usize = 256 << 10;
/// The longest text given whole, on one property: cut in two, one of its pieces would be [`SHORT`].
/// Tk does not paste the longest of these.
const WHOLE: usize = 2 * SHORT + 1;
/// What a request that writes a property holds beside its bytes, at most.
const REQUEST: usize = 64;
/// The most conversions that one request asks at once (`MULTIPLE`): more than the forms that
/// the layer gives.
const MOST_PAIRS: u32 = 16;

/// Within how long two of the server's times are told apart: half of the 49 days after which it
/// counts again from zero.
const COMPARABLE: Duration = Duration::from_millis((Timestamp::MAX / 2) as u64);

/// The text that the program owns the selection with.
#[derive(Clone)]
struct Held {
    text: Arc<str>,
    /// The server's time of the last copy, and when it was made.
    acquired: Timestamp,
    copied: Instant,
    /// The same of the first copy since which the program owns the selection without a break.
    since: (Timestamp, Instant),
}

/// Another program's text, or the program's own, being read.
struct Reading {
    read: ClipboardRead,
    /// Its own window, where the owner writes the text.
    window: xproto::Window,
    /// The owner's window, once asked, if it is another program's: the layer's never goes midway.
    owner: xproto::Window,
    stage: Stage,
    /// When it started, and when the owner last answered.
    started: Instant,
    last: Instant,
}

enum Stage {
    /// Waits for the server to tell its time.
    Time,
    /// Waits for the text under the name at this place of [`names`], asked at this time.
    Asked(usize, Timestamp),
    /// Waits for the next piece: the bytes read, and their type, which the first piece gives.
    Pieces(Option<Atom>, Vec<u8>),
}

/// The program's text, being given in pieces to the window `requestor`, on its `property`.
struct Writing {
    requestor: xproto::Window,
    property: Atom,
    kind: Atom,
    bytes: Arc<[u8]>,
    written: usize,
    /// When a piece was last taken.
    last: Instant,
}

/// A property's value.
struct Value {
    kind: Atom,
    format: u8,
    bytes: Vec<u8>,
}

/// The clipboard, and its transfers.
#[derive(Default)]
pub(super) struct Clipboard {
    /// The window that owns the selection, made at the first copy.
    window: Option<xproto::Window>,
    held: Option<Held>,
    readings: Vec<Reading>,
    writings: Vec<Writing>,
    /// Whether the run ends, and whether the desktop's manager then takes the text over.
    ending: bool,
    handed: bool,
    last_read: u64,
    answers: Vec<(ClipboardRead, Option<String>)>,
}

/// The names of a text, those that the layer gives it by and reads it by, the surest first.
fn names(atoms: &Atoms) -> [Atom; 5] {
    [
        atoms.UTF8_STRING,
        atoms.TEXT_PLAIN_UTF8,
        atoms.TEXT_PLAIN,
        AtomEnum::STRING.into(),
        atoms.TEXT,
    ]
}

/// `text` as the property that gives it by `name`: its type and its bytes; none for no name of a
/// text. `STRING` is Latin-1 by X11's conventions; `TEXT` leaves the encoding to the owner, which
/// the type tells.
fn encoded(text: &Arc<str>, name: Atom, atoms: &Atoms) -> Option<(Atom, Arc<[u8]>)> {
    if name == Atom::from(AtomEnum::STRING) {
        return Some((name, latin1_of(text).into()));
    }
    let kind = if name == atoms.TEXT {
        atoms.UTF8_STRING
    } else {
        name
    };
    names(atoms)
        .contains(&name)
        .then(|| (kind, Arc::from(Arc::clone(text))))
}

/// The text of a property's `bytes` of type `kind`, none where they hold none; `Err` for a type
/// that is no text's. An old program gives `STRING` in Latin-1, as X11's conventions ask, but a
/// few write UTF-8 there: what reads as UTF-8 is.
fn decoded(kind: Atom, bytes: Vec<u8>, atoms: &Atoms) -> Result<Option<String>, ()> {
    if kind == Atom::from(AtomEnum::STRING) || kind == atoms.TEXT_PLAIN {
        return Ok(if std::str::from_utf8(&bytes).is_ok() {
            text_of(bytes)
        } else {
            text_of_latin1(&bytes)
        });
    }
    if kind == atoms.UTF8_STRING || kind == atoms.TEXT_PLAIN_UTF8 {
        return Ok(text_of(bytes));
    }
    Err(())
}

/// Whether the server's time `a` comes before `b`: it counts milliseconds, and starts again from
/// zero every 49 days.
fn before(a: Timestamp, b: Timestamp) -> bool {
    a.wrapping_sub(b) > Timestamp::MAX / 2
}

/// Whether `window` is one that this connection made.
fn own(connection: &XCBConnection, window: xproto::Window) -> bool {
    let setup = connection.setup();
    window & !setup.resource_id_mask == setup.resource_id_base
}

/// `most` bytes, or as many as one request writes on a property where that is fewer.
fn fitting(connection: &XCBConnection, most: usize) -> usize {
    most.min(connection.maximum_request_bytes().saturating_sub(REQUEST))
}

/// How many of a text's `left` bytes its next piece holds, `most` at most: as many in each, so that
/// none is [`SHORT`], the last included.
fn cut(left: usize, most: usize) -> usize {
    left / left.div_ceil(most).max(1)
}

/// Writes `value` of type `kind` on `property` of `window`, and waits for the server to have
/// taken it: a window gone, or a server without room, refuses it.
fn put(
    connection: &XCBConnection,
    window: xproto::Window,
    property: Atom,
    kind: Atom,
    value: &[u8],
) -> Result<(), ReplyError> {
    connection
        .change_property8(PropMode::REPLACE, window, property, kind, value)?
        .check()
}

/// [`put`], of numbers and atoms.
fn put32(
    connection: &XCBConnection,
    window: xproto::Window,
    property: Atom,
    kind: impl Into<Atom>,
    value: &[u32],
) -> Result<(), ReplyError> {
    connection
        .change_property32(PropMode::REPLACE, window, property, kind, value)?
        .check()
}

/// Takes `property` of `window`, which goes: its value, none if it is not there; an error past
/// `most` bytes.
fn take(
    connection: &XCBConnection,
    window: xproto::Window,
    property: Atom,
    most: usize,
) -> Result<Option<Value>, String> {
    let mut bytes = Vec::new();
    // In pieces, so that the server serves the others between two; the last deletes it.
    let length = (PIECE / 4) as u32;
    let mut offset = 0;
    loop {
        let reply = connection
            .get_property(true, window, property, AtomEnum::ANY, offset, length)
            .map_err(ReplyError::from)
            .and_then(|cookie| cookie.reply())
            .map_err(|error| error.to_string())?;
        if reply.type_ == x11rb::NONE {
            return Ok(None);
        }
        bytes.extend_from_slice(&reply.value);
        if bytes.len() + reply.bytes_after as usize > most {
            return Err(format!("it is of more than {MOST_READ} bytes"));
        }
        if reply.bytes_after == 0 {
            return Ok(Some(Value {
                kind: reply.type_,
                format: reply.format,
                bytes,
            }));
        }
        offset += length;
    }
}

/// A window that never shows, of which the layer reads `events`.
fn hidden(connection: &XCBConnection, events: EventMask) -> Option<xproto::Window> {
    let made = || -> Result<xproto::Window, x11rb::errors::ReplyOrIdError> {
        let window = connection.generate_id()?;
        connection.create_window(
            0,
            window,
            connection.setup().roots[0].root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new()
                .override_redirect(1)
                .event_mask(events),
        )?;
        Ok(window)
    };
    match made() {
        Ok(window) => Some(window),
        Err(error) => {
            tracing::warn!(%error, "no window for the clipboard");
            None
        }
    }
}

impl Clipboard {
    /// Puts `text` on the clipboard, at the server's `time` of the person's last input: nothing
    /// without one, X11's conventions refusing a copy that names none.
    pub(super) fn copy(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        text: String,
        time: Option<Timestamp>,
    ) {
        let Some(time) = time else {
            tracing::info!("nothing is copied: no press of the person's before");
            return;
        };
        let Some(window) = self
            .window
            .or_else(|| hidden(connection, EventMask::NO_EVENT))
        else {
            return;
        };
        self.window = Some(window);
        let owner = connection
            .set_selection_owner(window, atoms.CLIPBOARD, time)
            .map_err(ReplyError::from)
            .and_then(|_| owner(connection, atoms.CLIPBOARD));
        if !matches!(owner, Ok(owner) if owner == window) {
            tracing::info!("nothing is copied: another program copied since the last press");
            self.held = None;
            return;
        }
        let now = clock::now();
        self.held = Some(Held {
            text: text.into(),
            acquired: time,
            copied: now,
            since: self.held.as_ref().map_or((time, now), |held| held.since),
        });
    }

    /// Asks a read, whose owner is asked once the server told its time; none while too many wait.
    pub(super) fn read(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
    ) -> Option<ClipboardRead> {
        if self.readings.len() >= MOST_AT_ONCE {
            return None;
        }
        let window = hidden(
            connection,
            EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY,
        )?;
        // ICCCM's way to learn the time: nothing appended to a property, whose event tells it.
        connection
            .change_property8(
                PropMode::APPEND,
                window,
                atoms.TIMESTAMP,
                AtomEnum::STRING,
                &[],
            )
            .ok()?;
        self.last_read += 1;
        let read = ClipboardRead(self.last_read);
        let now = clock::now();
        self.readings.push(Reading {
            read,
            window,
            owner: x11rb::NONE,
            stage: Stage::Time,
            started: now,
            last: now,
        });
        Some(read)
    }

    /// Follows `event`, received at `now`, if it is the clipboard's: whether it was.
    pub(super) fn event(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        event: &Event,
        now: Instant,
    ) -> bool {
        match event {
            Event::SelectionRequest(request) => self.asked(connection, atoms, request, now),
            Event::SelectionNotify(told) => self.told(connection, atoms, told, now),
            // Told late, once the program may have copied again: only who owns it now counts.
            Event::SelectionClear(_) => {
                if owner(connection, atoms.CLIPBOARD).ok() != self.window {
                    self.held = None;
                }
            }
            Event::PropertyNotify(property) if self.follows(property.window) => {
                if property.state == Property::DELETE {
                    self.taken(connection, property.window, property.atom, now);
                } else {
                    self.written(connection, atoms, property, now);
                }
            }
            Event::DestroyNotify(gone) if self.follows(gone.window) => {
                self.gone(connection, gone.window);
            }
            // What else a window watched for its end tells.
            Event::ConfigureNotify(each) => return self.follows(each.event),
            Event::MapNotify(each) => return self.follows(each.event),
            Event::UnmapNotify(each) => return self.follows(each.event),
            _ => return false,
        }
        true
    }

    /// Whether `window` is another program's in a transfer, or a read's own.
    fn follows(&self, window: xproto::Window) -> bool {
        self.readings
            .iter()
            .any(|each| each.window == window || each.owner == window)
            || self.writings.iter().any(|each| each.requestor == window)
    }

    /// Reads of the other program's `window` what its transfers need, and nothing once none is
    /// left. The layer's own windows already tell all of it.
    fn watch(&self, connection: &XCBConnection, window: xproto::Window) {
        if window == x11rb::NONE || own(connection, window) {
            return;
        }
        let mut events = EventMask::NO_EVENT;
        if self.readings.iter().any(|each| each.owner == window) {
            events |= EventMask::STRUCTURE_NOTIFY;
        }
        if self.writings.iter().any(|each| each.requestor == window) {
            events |= EventMask::STRUCTURE_NOTIFY | EventMask::PROPERTY_CHANGE;
        }
        // A window gone already refuses it: what follows finds that out.
        if let Ok(asked) = connection
            .change_window_attributes(window, &ChangeWindowAttributesAux::new().event_mask(events))
        {
            asked.ignore_error();
        }
    }

    /// Another program, or this one, asks for the text: gives it as `request` says, or refuses.
    fn asked(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        request: &SelectionRequestEvent,
        now: Instant,
    ) {
        let requestor = request.requestor;
        // The layer's own windows ask by the reads alone: a request that names another, forged, would
        // have the layer watch that one in place of its host.
        if own(connection, requestor) && !self.readings.iter().any(|each| each.window == requestor)
        {
            return;
        }
        // A request from before the copy asks for what another program held then.
        let held = self
            .held
            .clone()
            .filter(|_| request.selection == atoms.CLIPBOARD)
            .filter(|held| request.time == x11rb::CURRENT_TIME || held.holds_at(request.time, now));
        // An old program that names no property is answered on its target's.
        let property = if request.property == x11rb::NONE {
            request.target
        } else {
            request.property
        };
        let given = match held {
            None => false,
            Some(held) if request.target == atoms.MULTIPLE => {
                request.property != x11rb::NONE
                    && self.give_several(connection, atoms, &held, requestor, property, now)
            }
            Some(held) => self.give(
                connection,
                atoms,
                &held,
                (requestor, request.target, property),
                now,
            ),
        };
        let told = SelectionNotifyEvent {
            response_type: xproto::SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: request.time,
            requestor,
            selection: request.selection,
            target: request.target,
            property: if given { property } else { x11rb::NONE },
        };
        if let Ok(sent) = connection.send_event(false, requestor, EventMask::NO_EVENT, told) {
            sent.ignore_error();
        }
    }

    /// Writes what `held` gives for `target` on `property` of `requestor`, or begins to: whether it
    /// could.
    fn give(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        held: &Held,
        (requestor, target, property): (xproto::Window, Atom, Atom),
        now: Instant,
    ) -> bool {
        let done = if target == atoms.TARGETS {
            let mut targets = vec![
                atoms.TARGETS,
                atoms.TIMESTAMP,
                atoms.MULTIPLE,
                atoms.SAVE_TARGETS,
            ];
            targets.extend(names(atoms));
            put32(connection, requestor, property, AtomEnum::ATOM, &targets)
        } else if target == atoms.TIMESTAMP {
            put32(
                connection,
                requestor,
                property,
                AtomEnum::INTEGER,
                &[held.acquired],
            )
        } else if target == atoms.SAVE_TARGETS {
            // A mark for the managers, which asks nothing of the owner.
            put32(connection, requestor, property, atoms.NULL, &[])
        } else if let Some((kind, bytes)) = encoded(&held.text, target, atoms) {
            if bytes.len() <= fitting(connection, WHOLE) {
                put(connection, requestor, property, kind, &bytes)
            } else {
                let writing = Writing {
                    requestor,
                    property,
                    kind,
                    bytes,
                    written: 0,
                    last: now,
                };
                return self.give_in_pieces(connection, atoms, writing);
            }
        } else {
            return false;
        };
        if let Err(error) = &done {
            tracing::debug!(%error, "a program that asked for the clipboard's text is gone");
        }
        done.is_ok()
    }

    /// Tells the reader that the text comes in pieces, the first once it deletes the property.
    fn give_in_pieces(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        writing: Writing,
    ) -> bool {
        let (requestor, property) = (writing.requestor, writing.property);
        // Asked again on the same property: the reader gave the first up.
        self.writings
            .retain(|each| (each.requestor, each.property) != (requestor, property));
        if self.writings.len() >= MOST_AT_ONCE {
            tracing::warn!("too many programs read the clipboard at once: one is given nothing");
            return false;
        }
        let length = u32::try_from(writing.bytes.len()).unwrap_or(u32::MAX);
        self.writings.push(writing);
        // Before the property is there to be deleted.
        self.watch(connection, requestor);
        if let Err(error) = put32(connection, requestor, property, atoms.INCR, &[length]) {
            tracing::debug!(%error, "a program that asked for the clipboard's text is gone");
            self.writings.pop();
            self.watch(connection, requestor);
            return false;
        }
        true
    }

    /// Gives each conversion of the list that `requestor` wrote on `property`, in order: pairs of a
    /// target and its property, a target that cannot be given replaced with none.
    fn give_several(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        held: &Held,
        requestor: xproto::Window,
        property: Atom,
        now: Instant,
    ) -> bool {
        let list = connection
            .get_property(false, requestor, property, AtomEnum::ANY, 0, MOST_PAIRS * 2)
            .map_err(ReplyError::from)
            .and_then(|cookie| cookie.reply());
        let Some((mut pairs, kind)) = list
            .ok()
            .filter(|list| list.bytes_after == 0)
            .and_then(|list| Some((list.value32()?.collect::<Vec<_>>(), list.type_)))
        else {
            return false;
        };
        let mut refused = false;
        for pair in pairs.as_chunks_mut::<2>().0 {
            let [target, on] = *pair;
            let given = target != atoms.MULTIPLE
                && on != x11rb::NONE
                && self.give(connection, atoms, held, (requestor, target, on), now);
            if !given {
                pair[0] = x11rb::NONE;
                refused = true;
            }
        }
        !refused || put32(connection, requestor, property, kind, &pairs).is_ok()
    }

    /// `property` of `window` was deleted: the reader took the piece there, and is given the next,
    /// an empty one after the last.
    fn taken(
        &mut self,
        connection: &XCBConnection,
        window: xproto::Window,
        property: Atom,
        now: Instant,
    ) {
        let Some(at) = self
            .writings
            .iter()
            .position(|each| (each.requestor, each.property) == (window, property))
        else {
            return;
        };
        let writing = &mut self.writings[at];
        let left = writing.bytes.len() - writing.written;
        let end = writing.written + cut(left, fitting(connection, PIECE));
        let next = &writing.bytes[writing.written..end];
        let put = put(connection, window, property, writing.kind, next);
        if let Err(error) = &put {
            tracing::debug!(%error, "a program left the clipboard's text unread");
        }
        if put.is_err() || next.is_empty() {
            self.writings.remove(at);
            self.watch(connection, window);
            return;
        }
        writing.written = end;
        writing.last = now;
    }

    /// The property that `event` names was written on a read's window: the server's time, or a
    /// piece of the text.
    fn written(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        event: &xproto::PropertyNotifyEvent,
        now: Instant,
    ) {
        let Some(at) = self
            .readings
            .iter()
            .position(|each| each.window == event.window)
        else {
            return;
        };
        let reading = &mut self.readings[at];
        match &mut reading.stage {
            Stage::Time if event.atom == atoms.TIMESTAMP => {
                match owner(connection, atoms.CLIPBOARD) {
                    Ok(owner) if owner != x11rb::NONE => {
                        // Another program may name any window as the owner, the host's too, whose
                        // events are the host's.
                        if !own(connection, owner) {
                            reading.owner = owner;
                            self.watch(connection, owner);
                        }
                        self.ask(connection, atoms, at, 0, event.time);
                    }
                    _ => self.answer(connection, at, None),
                }
            }
            Stage::Pieces(kind, bytes) if event.atom == atoms._UWUI_CLIPBOARD => {
                let most = MOST_READ - bytes.len();
                match take(connection, event.window, event.atom, most) {
                    // Read already, with the piece before.
                    Ok(None) => {}
                    Ok(Some(piece)) if piece.bytes.is_empty() => {
                        let (kind, bytes) = (kind.unwrap_or(piece.kind), std::mem::take(bytes));
                        let text = decoded(kind, bytes, atoms).ok().flatten();
                        self.answer(connection, at, text);
                    }
                    Ok(Some(piece)) if piece.format == 8 => {
                        kind.get_or_insert(piece.kind);
                        bytes.extend_from_slice(&piece.bytes);
                        reading.last = now;
                    }
                    Ok(Some(_)) => self.answer(connection, at, None),
                    Err(error) => {
                        tracing::warn!(error, "the clipboard's text cannot be read");
                        self.answer(connection, at, None);
                    }
                }
            }
            _ => {}
        }
    }

    /// Asks the text of the reading at `at` by the name at `name`, at the server's `time`; answers
    /// no text once every name was refused.
    fn ask(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        at: usize,
        name: usize,
        time: Timestamp,
    ) {
        let Some(&target) = names(atoms).get(name) else {
            return self.answer(connection, at, None);
        };
        let reading = &mut self.readings[at];
        reading.stage = Stage::Asked(name, time);
        // A connection that broke ends the run at its next read.
        let _ = connection.convert_selection(
            reading.window,
            atoms.CLIPBOARD,
            target,
            atoms._UWUI_CLIPBOARD,
            time,
        );
    }

    /// The owner answered a read, or the desktop's manager the hand-over.
    fn told(
        &mut self,
        connection: &XCBConnection,
        atoms: &Atoms,
        told: &SelectionNotifyEvent,
        now: Instant,
    ) {
        if told.selection == atoms.CLIPBOARD_MANAGER {
            self.handed = false;
            return;
        }
        let found = self.readings.iter().enumerate().find_map(|(at, each)| {
            let Stage::Asked(name, time) = each.stage else {
                return None;
            };
            (each.window == told.requestor && names(atoms)[name] == told.target)
                .then_some((at, name, time))
        });
        let Some((at, name, time)) = found else {
            return;
        };
        self.readings[at].last = now;
        if told.property == x11rb::NONE {
            return self.ask(connection, atoms, at, name + 1, time);
        }
        match take(connection, told.requestor, told.property, MOST_READ) {
            Ok(Some(value)) if value.kind == atoms.INCR => {
                self.readings[at].stage = Stage::Pieces(None, Vec::new());
            }
            Ok(Some(value)) if value.format == 8 => match decoded(value.kind, value.bytes, atoms) {
                Ok(text) => self.answer(connection, at, text),
                Err(()) => self.ask(connection, atoms, at, name + 1, time),
            },
            Ok(_) => self.ask(connection, atoms, at, name + 1, time),
            Err(error) => {
                tracing::warn!(error, "the clipboard's text cannot be read");
                self.answer(connection, at, None);
            }
        }
    }

    /// Another program's `window` was destroyed: its transfers end, a text cut short not pasted.
    fn gone(&mut self, connection: &XCBConnection, window: xproto::Window) {
        self.writings.retain(|each| each.requestor != window);
        while let Some(at) = self.readings.iter().position(|each| each.owner == window) {
            tracing::debug!("the program that held the clipboard is gone");
            self.answer(connection, at, None);
        }
    }

    /// Ends the reading at `at` with `text`.
    fn answer(&mut self, connection: &XCBConnection, at: usize, text: Option<String>) {
        let reading = self.readings.remove(at);
        // A write of the program's own to it goes at once, its window's end told to nobody.
        self.writings
            .retain(|each| each.requestor != reading.window);
        let _ = connection.destroy_window(reading.window);
        self.watch(connection, reading.owner);
        self.answers.push((reading.read, text));
    }

    /// Gives up the transfers past their time at `now`.
    pub(super) fn advance(&mut self, connection: &XCBConnection, now: Instant) {
        while let Some(at) = self.readings.iter().position(|each| now >= each.due()) {
            tracing::warn!("the program that holds the clipboard does not give its text");
            self.answer(connection, at, None);
        }
        while let Some(at) = self
            .writings
            .iter()
            .position(|each| now >= write_due(each.last))
        {
            let forgotten = self.writings.remove(at);
            self.watch(connection, forgotten.requestor);
        }
    }

    /// When the first of the transfers is given up, if nothing moves until then.
    pub(super) fn deadline(&self) -> Option<Instant> {
        let readings = self.readings.iter().map(Reading::due);
        let writings = self.writings.iter().map(|each| write_due(each.last));
        readings.chain(writings).min()
    }

    /// The answers since they were last taken.
    pub(super) fn take_answers(&mut self) -> Vec<(ClipboardRead, Option<String>)> {
        std::mem::take(&mut self.answers)
    }

    /// Whether the loop's wait ends, once `moved` events of the clipboard's were read: for a read
    /// answered; as the run ends, for each event, which may be the last that it waits for.
    pub(super) fn ends_wait(&self, moved: usize) -> bool {
        !self.answers.is_empty() || (self.ending && moved > 0)
    }

    /// The run ends: asks the desktop's clipboard manager, if one runs, to take over the text that
    /// the program still holds, in every form that it gives.
    pub(super) fn hand_over(&mut self, connection: &XCBConnection, atoms: &Atoms) {
        self.ending = true;
        let (Some(held), Some(window)) = (&self.held, self.window) else {
            return;
        };
        if !matches!(owner(connection, atoms.CLIPBOARD_MANAGER), Ok(manager) if manager != x11rb::NONE)
        {
            return;
        }
        // The property, which would list the forms to save, is not there: the manager asks them.
        self.handed = connection
            .convert_selection(
                window,
                atoms.CLIPBOARD_MANAGER,
                atoms.SAVE_TARGETS,
                atoms._UWUI_CLIPBOARD,
                held.acquired,
            )
            .is_ok();
    }

    /// Until when the program, which ends at `ending`, lets others read what it copied, as asked
    /// at each step of its wait ([`end_waits`]); none once nothing is left to wait for.
    pub(super) fn end_waits(&self, ending: Instant, now: Instant) -> Option<Instant> {
        let copied = self.held.as_ref().map(|held| held.copied);
        end_waits(
            ending,
            now,
            copied,
            self.handed || !self.writings.is_empty(),
        )
    }
}

impl Held {
    /// Whether the program held the selection at the server's `time`, as a request received at
    /// `now` names it. Held for longer than the server's times can be compared, any is.
    fn holds_at(&self, time: Timestamp, now: Instant) -> bool {
        let (since, at) = self.since;
        !before(time, since) || now.saturating_duration_since(at) >= COMPARABLE
    }
}

impl Reading {
    fn due(&self) -> Instant {
        read_due(self.started, self.last)
    }
}

/// The window that owns `selection`, `NONE` for none.
fn owner(connection: &XCBConnection, selection: Atom) -> Result<xproto::Window, ReplyError> {
    Ok(connection.get_selection_owner(selection)?.reply()?.owner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_is_older_than_the_copy_only_while_the_times_can_be_told_apart() {
        let copied = Instant::from_nanos(1_000_000_000);
        let held = Held {
            text: "a".into(),
            acquired: 1000,
            copied,
            since: (1000, copied),
        };
        assert!(!held.holds_at(999, copied));
        assert!(held.holds_at(1000, copied));
        // Held for a month: the server's time then seems to come before the copy.
        let month = Duration::from_secs(30 * 24 * 60 * 60);
        let time = 1000 + u32::try_from(month.as_millis()).expect("under 49 days");
        assert!(before(time, 1000));
        assert!(held.holds_at(time, copied + month));
    }

    #[test]
    fn no_piece_of_a_text_is_short() {
        let lengths = (WHOLE + 1..5 * PIECE).step_by(997);
        for length in lengths.chain([2 * PIECE, 2 * PIECE + 1, MOST_READ]) {
            let (mut left, mut pieces) = (length, Vec::new());
            while left > 0 {
                pieces.push(cut(left, PIECE));
                left -= pieces.last().expect("just pushed");
            }
            assert!(
                pieces
                    .iter()
                    .all(|piece| (SHORT + 1..=PIECE).contains(piece)),
                "{length}: {pieces:?}"
            );
        }
        // The empty piece that ends a text.
        assert_eq!(cut(0, PIECE), 0);
    }

    #[test]
    fn the_servers_times_are_told_apart_past_their_return_to_zero() {
        assert!(before(1, 2));
        assert!(!before(2, 2));
        assert!(!before(3, 2));
        assert!(before(u32::MAX - 5, 3));
        assert!(!before(3, u32::MAX - 5));
    }
}
