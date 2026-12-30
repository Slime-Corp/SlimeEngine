//! What the window asks of the core.

use std::collections::VecDeque;

use crate::shared::{Asked, Request};

/// What the window asks of the core, which takes it at its next update, and whether the person is
/// typing meanwhile: the window alone fills it.
#[derive(Debug, Default)]
pub(crate) struct Requests {
    waiting: VecDeque<Asked>,
    typing: bool,
}

impl Requests {
    /// Asks `asked` too.
    pub(super) fn push_back(&mut self, asked: Asked) {
        self.waiting.push_back(asked);
    }

    /// Asks each of `asked` too, in their order.
    pub(super) fn extend(&mut self, asked: impl IntoIterator<Item = Asked>) {
        self.waiting.extend(asked);
    }

    /// Says whether the person is typing ([`Requests::typing`]).
    pub(super) fn set_typing(&mut self, typing: bool) {
        self.typing = typing;
    }

    /// Takes them all, the first asked first, for the core to answer.
    pub(crate) fn take(&mut self) -> VecDeque<Asked> {
        std::mem::take(&mut self.waiting)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    /// Whether one of them is a gesture of the person's, which the core has not begun yet.
    pub(crate) fn has_gesture(&self) -> bool {
        let mut waiting = self.waiting.iter();
        waiting.any(|asked| matches!(asked.request, Request::Gesture(_)))
    }

    /// Whether the person is typing in a field that what is selected, or the level, fills or may
    /// take away: a name in the hierarchy, a value of the components panel; not a search. The core
    /// keeps the agents from changing either meanwhile.
    pub(crate) fn typing(&self) -> bool {
        self.typing
    }
}
