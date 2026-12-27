//! A window's screen readers on Windows: AccessKit's adapter, which serves UI Automation.
//!
//! - A client asks for the window's object by `WM_GETOBJECT`, at any time: within the layer's own
//!   calls of Win32, within a loop that is not the layer's, before the host drew a frame. The
//!   layer answers alone, by the adapter's own tree until the host gives one, and turns the host
//!   by the message that every wake posts, never from within that one, which the client waits on.
//! - The adapter is made before the window shows, since it may not be made within `WM_GETOBJECT`,
//!   and goes before the window is destroyed: an event raised as the thread ends can abort the
//!   process (<https://github.com/AccessKit/accesskit/issues/930>).
//! - An answer made, or an event raised, may send messages to the window: neither is while the
//!   adapter is borrowed.
//! - UI Automation tells no client that goes: a window read once is given its updates until it
//!   closes.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Once;
use std::task::Waker;

use accesskit::TreeUpdate;
use accesskit_windows::{Adapter, HWND, LPARAM, LRESULT, QueuedEvents, WPARAM};

use super::window::Window;
use crate::ReaderAsked;
use crate::readers::Asked;

/// What screen readers read of a window, and ask of it.
pub(super) struct Reader {
    asked: Asked,
    adapter: Adapter,
}

impl Reader {
    fn new(hwnd: windows_sys::Win32::Foundation::HWND, waker: Waker) -> Self {
        let asked = Asked::new(waker);
        Self {
            // The window has not the keyboard yet: Windows tells it as it does.
            adapter: Adapter::new(HWND(hwnd), false, asked.clone()),
            asked,
        }
    }
}

impl Window {
    /// The window is made, and has not shown: screen readers may read it from now on; `waker`
    /// turns the loop as one asks something.
    pub(super) fn reader_opens(&self, waker: Waker) {
        let reader = Reader::new(self.hwnd(), waker);
        *self.reader.borrow_mut() = Some(reader);
    }

    /// The window is about to be destroyed, or another whose end gives it the keyboard: no screen
    /// reader hears anything more of it.
    pub(super) fn reader_closes(&self) {
        let reader = self.reader.borrow_mut().take();
        drop(reader);
    }

    /// What screen readers asked since the last call, if anything.
    pub(super) fn reader_asked(&self) -> Option<ReaderAsked> {
        self.reader.borrow().as_ref()?.asked.take()
    }

    /// The answer to `WM_GETOBJECT`; none where it asks for what Windows answers.
    pub(super) fn reader_object(&self, wparam: usize, lparam: isize) -> Option<isize> {
        let object = {
            let mut reader = self.reader.borrow_mut();
            let Reader { asked, adapter } = reader.as_mut()?;
            adapter.handle_wm_getobject(WPARAM(wparam), LPARAM(lparam), asked)?
        };
        let answer: LRESULT = object.into();
        Some(answer.0)
    }

    /// Gives `update` to the clients that read.
    pub(super) fn update_reader(&self, update: TreeUpdate) {
        let events = self
            .reader
            .borrow_mut()
            .as_mut()
            .and_then(|Reader { asked, adapter }| adapter.update_if_active(|| asked.due(update)));
        raise(events);
    }

    /// The window has the keyboard, or lost it, to a loop of Windows' own among others.
    pub(super) fn reader_focus(&self, focused: bool) {
        let events = self
            .reader
            .borrow_mut()
            .as_mut()
            .and_then(|reader| reader.adapter.update_window_focus_state(focused));
        raise(events);
    }
}

/// Raises `events`, no borrow of the layer's held. AccessKit panics where Windows refuses one, as
/// some do a description that changes (<https://github.com/AccessKit/accesskit/issues/912>): the
/// tree holds the change already, and what is lost is that it is announced, with the events after
/// it.
fn raise(events: Option<QueuedEvents>) {
    static REFUSED: Once = Once::new();
    let Some(events) = events else {
        return;
    };
    if catch_unwind(AssertUnwindSafe(|| events.raise())).is_err() {
        REFUSED.call_once(|| {
            tracing::warn!("Windows refused to announce a change to screen readers");
        });
    }
}
