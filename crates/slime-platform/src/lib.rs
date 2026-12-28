#![doc = include_str!("../README.md")]

#[cfg(feature = "accessibility")]
mod accessibility;
mod clipboard;
mod dialog;
mod error;
mod event;
mod event_loop;
mod input;
mod window;

#[cfg(feature = "accessibility")]
pub use accessibility::Accessibility;
pub use clipboard::Clipboard;
pub use dialog::{DialogId, FileChoice};
pub use error::PlatformError;
pub use event::Event;
pub use event_loop::{EventHandler, LoopControl, Waker, run_event_loop};
pub use uwui_types::input::{
    ButtonState, CursorShape, Ime, Key, KeyCode, KeyEvent, Modifiers, MouseButton, NamedKey,
    Pointer, ScrollDelta,
};
pub use window::{ColorScheme, PhysicalSize, Window, WindowConfig};

/// Which types may cross threads (`docs/rules/engine/threads.md`): checked when the tests are
/// compiled.
#[cfg(test)]
mod threads {
    use super::*;

    fn send_and_sync<T: Send + Sync>() {}

    fn send<T: Send>() {}

    #[test]
    fn windows_and_events_can_be_shared_between_threads() {
        send_and_sync::<Window>();
        send_and_sync::<Event>();
        send_and_sync::<PlatformError>();
        // The clipboard goes with the run that serves the interface's outputs.
        send::<Clipboard>();
    }
}
