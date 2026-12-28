//! The clipboard on Wayland, through the core protocol's data device, which every compositor gives
//! (`docs/adr/0379-the-clipboard-always-read-through-the-system-its-text-carried-within-the-loop.md`).
//!
//! - *A copy* names the serial of the person's last press, or of the keyboard's focus given
//!   (`Told::serial`): a compositor refuses one that names none, or an old one, without a word,
//!   and Mutter a second one that names the same press while the first lives: the first is let go
//!   of before. The program stays the text's holder, and writes it to each program that asks:
//!   always the text last copied. While another program has the keyboard, Mutter and Smithay's
//!   compositors refuse any copy: the one before stays, and gives the new text if it is still held.
//! - *A read* asks the program that the compositor offers, the program itself included: what a
//!   compositor refused to copy is never pasted as if it had been. It first waits for the
//!   compositor to have handled the requests sent before it, so that a read after a copy reads it.
//! - *A drag* over the windows is refused: its offer is let go of as the drag leaves.
//!
//! The primary selection, which the middle button pastes, waits for the desktop's preferences,
//! which say whether the person wants it.

use std::os::fd::AsFd;
use std::sync::Arc;

use rustix::pipe::{PipeFlags, pipe_with};
use uwui_types::time::Instant;
use wayland_client::protocol::{
    wl_callback, wl_data_device, wl_data_device_manager, wl_data_offer, wl_data_source, wl_seat,
};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, delegate_noop, event_created_child,
};

use super::protocol::Told;
use crate::ClipboardRead;
use crate::clock;
use crate::transfer::{MOST_AT_ONCE, Transfers, end_waits};

/// The types that name a text, given and read as UTF-8, the best first: the web's, then X11's names,
/// which the programs of its days still ask, and the compositors' bridges to it. `STRING` was Latin-1
/// in X11: most give UTF-8 there now, and the accents of one that does not are read as replaced.
const TYPES: [&str; 5] = [
    "text/plain;charset=utf-8",
    "UTF8_STRING",
    "text/plain",
    "STRING",
    "TEXT",
];

/// The sources kept, each of a copy made with the keyboard, until the compositor says that another
/// replaced them. It says nothing of one that it refused, and an earlier one may still hold the
/// clipboard then: past this many, the oldest goes.
const MOST_SOURCES: usize = 4;

/// The place in [`TYPES`] of the type `mime`, if it is one: some programs write the charset in
/// capitals.
fn rank(mime: &str) -> Option<usize> {
    TYPES
        .iter()
        .position(|each| each.eq_ignore_ascii_case(mime))
}

/// What another program, or this one, offers.
struct Offer {
    proxy: wl_data_offer::WlDataOffer,
    /// The best of its types that name a text, as it wrote it, with its rank.
    text: Option<(usize, String)>,
}

impl Offer {
    fn of(proxy: wl_data_offer::WlDataOffer) -> Self {
        Self { proxy, text: None }
    }
}

impl Drop for Offer {
    fn drop(&mut self) {
        self.proxy.destroy();
    }
}

/// The clipboard of the one seat read, and its transfers.
#[derive(Default)]
pub(super) struct Clipboard {
    /// The compositor's manager of the seats' data, if it gives one.
    pub(super) manager: Option<wl_data_device_manager::WlDataDeviceManager>,
    device: Option<wl_data_device::WlDataDevice>,
    /// An offer whose types come, before the compositor says what it is.
    introduced: Option<Offer>,
    /// What the clipboard holds, as the compositor last told the program, which it does while a
    /// window of its has the keyboard.
    selection: Option<Offer>,
    /// What a drag over the windows offers.
    dragged: Option<Offer>,
    /// The sources of the program's copies, the last last, and the text that each gives, the last
    /// copied; none once every source was replaced.
    sources: Vec<wl_data_source::WlDataSource>,
    /// The source of the last copy made while no window had the keyboard, which the compositor may
    /// have refused without a word.
    behind: Option<wl_data_source::WlDataSource>,
    text: Option<Arc<str>>,
    /// The serial that the last copy named.
    named: Option<u32>,
    /// When the program last copied.
    copied: Option<Instant>,
    /// The number of the last read, and how many wait for the compositor.
    last_read: u64,
    waiting: usize,
    pub(super) transfers: Transfers,
}

impl Clipboard {
    /// Reads the data of `seat`, where the compositor gives a manager.
    pub(super) fn take_seat(&mut self, seat: &wl_seat::WlSeat, queue: &QueueHandle<Told>) {
        self.device = self
            .manager
            .as_ref()
            .map(|manager| manager.get_data_device(seat, queue, ()));
    }

    /// The seat went, with what its clipboard held.
    pub(super) fn seat_gone(&mut self) {
        self.introduced = None;
        self.selection = None;
        self.dragged = None;
        for source in self.sources.drain(..).chain(self.behind.take()) {
            source.destroy();
        }
        self.text = None;
        self.named = None;
        if let Some(device) = self.device.take()
            && device.version() >= 2
        {
            device.release();
        }
    }

    /// Puts `text` on the clipboard, naming the person's last `serial`: nothing without one, which
    /// every compositor would refuse; `focused` while a window of the program has the keyboard.
    pub(super) fn copy(
        &mut self,
        text: String,
        serial: Option<u32>,
        focused: bool,
        queue: &QueueHandle<Told>,
    ) {
        let (Some(manager), Some(device), Some(serial)) = (&self.manager, &self.device, serial)
        else {
            tracing::info!("nothing is copied: no seat, or no press of the person's before");
            return;
        };
        // A second copy after the same press takes the first's place, which Mutter refuses it while
        // the first lives. Not without the keyboard: the second may be refused, and the first is
        // then all that holds the text.
        if self.named.replace(serial) == Some(serial) && focused {
            for source in self.sources.drain(..) {
                source.destroy();
            }
        }
        self.text = Some(text.into());
        let source = manager.create_data_source(queue, ());
        for mime in TYPES {
            source.offer(mime.to_owned());
        }
        device.set_selection(Some(&source), serial);
        self.copied = Some(clock::now());
        if !focused {
            // After the new one is set: where compositors take a copy from behind, the last one held
            // the clipboard until then.
            if let Some(before) = self.behind.replace(source) {
                before.destroy();
            }
            return;
        }
        self.sources.push(source);
        if self.sources.len() > MOST_SOURCES {
            self.sources.remove(0).destroy();
        }
    }

    /// Asks a read, answered once the compositor handled every request before it; none where the
    /// clipboard cannot be read, or too many reads wait.
    pub(super) fn read(
        &mut self,
        connection: &Connection,
        queue: &QueueHandle<Told>,
    ) -> Option<ClipboardRead> {
        self.device.as_ref()?;
        if self.waiting + self.transfers.readings() >= MOST_AT_ONCE {
            return None;
        }
        self.last_read += 1;
        self.waiting += 1;
        let read = ClipboardRead(self.last_read);
        connection.display().sync(queue, read);
        Some(read)
    }

    /// The compositor handled what came before `read`: its text is asked of the program that holds
    /// the clipboard, through a pipe; none where no program offers one.
    fn start(&mut self, read: ClipboardRead) {
        self.waiting = self.waiting.saturating_sub(1);
        let offered = self
            .selection
            .as_ref()
            .and_then(|offer| Some((&offer.proxy, &offer.text.as_ref()?.1)));
        let Some((offer, mime)) = offered else {
            return self.transfers.answer(read, None);
        };
        match pipe_with(PipeFlags::CLOEXEC) {
            Ok((ours, theirs)) => {
                // libwayland keeps a copy of the end until it is sent; ours closes here, so that
                // the other program's end is the last.
                offer.receive(mime.clone(), theirs.as_fd());
                self.transfers.read(read, ours, clock::now());
            }
            Err(error) => {
                tracing::warn!(%error, "no pipe for the clipboard's text");
                self.transfers.answer(read, None);
            }
        }
    }

    /// Whether a copy of the program's may still be the clipboard's.
    fn holds(&self) -> bool {
        self.behind.is_some() || !self.sources.is_empty()
    }

    /// Until when the program, which ends at `ending`, lets others read what it copied, as asked
    /// at each step of its wait; none once nothing is left to wait for. The compositor forgets the
    /// copy of a program that went: a desktop whose clipboard manager reads it as it is made keeps
    /// it.
    pub(super) fn end_waits(&self, ending: Instant, now: Instant) -> Option<Instant> {
        end_waits(
            ending,
            now,
            self.copied.filter(|_| self.holds()),
            self.transfers.writes(),
        )
    }
}

delegate_noop!(Told: ignore wl_data_device_manager::WlDataDeviceManager);

impl Dispatch<wl_data_device::WlDataDevice, ()> for Told {
    fn event(
        told: &mut Self,
        _: &wl_data_device::WlDataDevice,
        event: wl_data_device::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let clipboard = &mut told.clipboard;
        let mut named = |id: Option<wl_data_offer::WlDataOffer>| {
            let id = id?;
            clipboard
                .introduced
                .take_if(|offer| offer.proxy == id)
                .or_else(|| Some(Offer::of(id)))
        };
        match event {
            wl_data_device::Event::DataOffer { id } => {
                clipboard.introduced = Some(Offer::of(id));
            }
            wl_data_device::Event::Selection { id } => clipboard.selection = named(id),
            wl_data_device::Event::Enter { id, .. } => clipboard.dragged = named(id),
            wl_data_device::Event::Leave | wl_data_device::Event::Drop => {
                clipboard.dragged = None;
            }
            _ => {}
        }
    }

    event_created_child!(Told, wl_data_device::WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (wl_data_offer::WlDataOffer, ()),
    ]);
}

impl Dispatch<wl_data_offer::WlDataOffer, ()> for Told {
    fn event(
        told: &mut Self,
        proxy: &wl_data_offer::WlDataOffer,
        event: wl_data_offer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_data_offer::Event::Offer { mime_type } = event
            && let Some(offer) = &mut told.clipboard.introduced
            && offer.proxy == *proxy
            && let Some(rank) = rank(&mime_type)
            && offer.text.as_ref().is_none_or(|&(best, _)| rank < best)
        {
            offer.text = Some((rank, mime_type));
        }
    }
}

impl Dispatch<wl_data_source::WlDataSource, ()> for Told {
    fn event(
        told: &mut Self,
        source: &wl_data_source::WlDataSource,
        event: wl_data_source::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let clipboard = &mut told.clipboard;
        match event {
            // Every type offered is the same UTF-8.
            wl_data_source::Event::Send { fd, .. } => {
                if let Some(text) = &clipboard.text {
                    clipboard
                        .transfers
                        .write(Arc::clone(text), fd, clock::now());
                }
            }
            // Another copy replaced it: a write under way keeps its text.
            wl_data_source::Event::Cancelled => {
                clipboard.sources.retain(|each| each != source);
                clipboard.behind.take_if(|each| each == source);
                source.destroy();
                if !clipboard.holds() {
                    clipboard.text = None;
                }
            }
            _ => {}
        }
    }
}

/// Each read's data: its name.
impl Dispatch<wl_callback::WlCallback, ClipboardRead> for Told {
    fn event(
        told: &mut Self,
        _: &wl_callback::WlCallback,
        event: wl_callback::Event,
        &read: &ClipboardRead,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_callback::Event::Done { .. } = event {
            told.clipboard.start(read);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_types_of_a_text_are_told_from_the_others_the_surest_first() {
        assert_eq!(rank("text/plain;charset=UTF-8"), Some(0));
        assert!(rank("UTF8_STRING") < rank("text/plain"));
        assert_eq!(rank("text/html"), None);
        assert_eq!(rank("image/png"), None);
    }

    #[test]
    fn the_programs_end_waits_for_the_program_that_reads_its_copy() {
        let now = clock::now();
        let mut clipboard = Clipboard::default();
        assert_eq!(clipboard.end_waits(now, now), None);
        let (_theirs, ours) = pipe_with(PipeFlags::CLOEXEC).expect("a pipe");
        clipboard.transfers.write("a text".into(), ours, now);
        assert!(clipboard.end_waits(now, now).is_some());
    }
}
