//! What the person copied, which the window puts on the system's clipboard
//! (`docs/adr/0162-creating-copying-and-arranging.md`).

/// What the person copied last: the core alone changes it. What an agent copies is its own
/// ([`Agents`](crate::seen::Agents)).
#[derive(Debug, Default)]
pub(crate) struct Clipboard {
    text: Option<String>,
    copies: u64,
}

impl Clipboard {
    /// What the person copied last ([`Editor::copy`](crate::Editor::copy)), which they paste
    /// without a window, and which the window puts on the system's clipboard.
    pub(crate) fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// How many copies the person made, counted up at each, so that the window puts each on the
    /// system's clipboard once.
    pub(crate) fn copies(&self) -> u64 {
        self.copies
    }

    /// The person copied `text`.
    pub(super) fn copy(&mut self, text: String) {
        self.text = Some(text);
        self.copies += 1;
    }
}
