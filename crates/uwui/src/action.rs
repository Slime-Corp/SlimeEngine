//! What a person or an agent does to an interface: *actions*, which the program reads from a queue
//! and turns into what it changes, a command of the editor's or a game's
//! (`docs/adr/0142-input-and-focus.md`).
//!
//! A person's input becomes actions ([`Ui::event`](crate::tree::Ui::event)); an agent sends the
//! same ([`Ui::act`](crate::tree::Ui::act)). Each action carries its origin, the person or an
//! agent, so that the program knows who did it, and the interface keeps an agent out of what is the
//! person's alone
//! (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
//! The interface handles some itself, the intents that move the focus; the others wait in its
//! queue until the program takes them ([`Ui::take_actions`](crate::tree::Ui::take_actions)).

use crate::input::{Modifiers, MouseButton, ScrollDelta};
use slime_color::LinearColor;

use crate::declaration::Call;
use crate::tree::ElementId;

/// An action: what was done, the element it was done to, if any, and who did it.
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    /// The element: the button pressed, the element that held the focus when a key was pressed;
    /// none when nothing held it.
    pub element: Option<ElementId>,
    /// What was done.
    pub kind: ActionKind,
    /// Who did it: what an action does queues the actions that follow from it with its origin, a
    /// field's commit after an agent's `Accept` an agent's.
    pub origin: Origin,
}

/// Who did an action: the person, through the host's input or the program, or an agent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Origin {
    /// The person: the host's input, and what the program does in its name.
    #[default]
    Person,
    /// An agent, by the number of its session, which its carrier gives
    /// (`uwui_agent::Author::Agent`): it never reaches what is the person's alone
    /// ([`RootSettings::person`](crate::tree::RootSettings::person)).
    Agent(u64),
}

impl Origin {
    /// Whether an agent did it.
    pub fn is_agent(self) -> bool {
        matches!(self, Self::Agent(_))
    }
}

/// What an action does.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ActionKind {
    /// A button pressed: by the pointer, pressed and let go over it, by the keyboard, accepted
    /// while it held the focus, or by an agent.
    Press,
    /// A navigation intent.
    Intent(Intent),
    /// An action that the program declares, to run: a shortcut's, one chosen in the palette of
    /// commands, that of an element or of a notification's button that names it, or one that an
    /// agent runs by its name ([`Actions`](crate::declaration::Actions)). The program runs it, told by
    /// the action's origin who asks. One that the interface's set does not declare, or that asks
    /// the person and an agent runs, never reaches the queue.
    Run(Call),
    /// What a field holds changed, as the user edits it: at each edit, the composition of an
    /// input method once committed, and each step of a drag of a field of numbers or of a slider;
    /// a check box or a button that toggles turned, a list to choose from or a control of segments
    /// given another choice. A field of numbers whose text reads as no number gives none.
    Changed(FieldValue),
    /// What a field holds, given by the user: by Enter in a field of one line, Primary and Enter,
    /// Ctrl or ⌘, in a field of several, the focus leaving the field, the release of a drag of a field of numbers,
    /// an agent's `Accept` while it holds the focus, or the program removing the field, or making
    /// it another kind under its key, the action's element then one that no longer exists, once the user changed it since it took the
    /// focus or since its last commit; a check box or a button that toggles turned, and a list to
    /// choose from or a control of segments given another choice, after their change; the release
    /// of a slider's drag, and each step of its keys, after its change. A field that the user did not
    /// change gives none, so that a value that the program holds is written only when the user
    /// wrote it. A field of numbers whose text reads as no number gives none, and shows again the
    /// number that the program gave or that it last committed, the later of the two. A layer that
    /// closes, the person leaving it, commits its fields before its
    /// [`ActionKind::Dismissed`]: a program that gives up what a dismissed dialog held drops
    /// them. A field that no longer exists is known by the id that its build gave, never by its
    /// path, which names nothing once it is gone.
    Committed(FieldValue),
    /// A context menu asked for at `at`, in logical pixels of the surface of the action's element's
    /// root: a press of the pointer's second button on what the interface draws, the element under
    /// it the action's; or the key that opens a context menu, or Shift+F10, while an element holds
    /// the focus, at that element's bottom start corner. The program opens its menu there
    /// (`docs/adr/0150-layers.md`).
    ContextMenu {
        /// Where the menu goes.
        at: [f32; 2],
    },
    /// A layer that the program opened closed without the program: a press outside it and outside
    /// the element that it stands beside, or Escape, for one that closes as the user leaves it; a
    /// press on an item of a menu, for the menus that led to it; the element that it stands beside
    /// or over removed, for any layer. The action's element is the layer's root, which no longer
    /// exists (`docs/adr/0150-layers.md`).
    Dismissed,
    /// A floating layer that the pointer moved by its panel's bar or sized by its corner, let go:
    /// where it stands now, which [`Ui::layer_place`](crate::tree::Ui::layer_place) gives too. The
    /// action's element is the layer's root (`docs/adr/0150-layers.md`,
    /// `docs/adr/0174-layouts-kept-floating-panels-and-closed-panels.md`). An agent's places the
    /// layer there, unless a number is not finite or a side not above 0, which is left out.
    Placed {
        /// Where its top left corner stands, in logical pixels of its surface.
        origin: [f32; 2],
        /// Its width and height, in logical pixels.
        size: [f32; 2],
    },
    /// What the pointer did on a surface, the action's element
    /// ([`Kind::Surface`](crate::tree::Kind::Surface)).
    Surface(SurfaceInput),
    /// An element dragged, `source`, dropped on the action's element, a target of drops, `at` its
    /// height from its top, 0, to its bottom, 1: released over it, or dropped by an agent
    /// ([`Ui::drop`](crate::tree::Ui::drop), `docs/adr/0168-rearranging-the-hierarchy.md`).
    Dropped {
        /// The element dragged.
        source: crate::tree::ElementId,
        /// Where in the target, from its top, 0, to its bottom, 1.
        at: f32,
    },
    /// The clipboard's text that the program asked for
    /// ([`Ui::read_clipboard`](crate::tree::Ui::read_clipboard)), as its host answered it; none
    /// when the clipboard held no text, could not be read, the host has none, or the read was
    /// dropped, past the reads that wait at most. No element.
    ClipboardText {
        /// The read that it answers, as `Ui::read_clipboard` gave it.
        read: crate::host::ReadId,
        /// The clipboard's text.
        text: Option<String>,
    },
    /// The system resumed after a suspend, `suspended` long, as its host learned it
    /// ([`Ui::resumed`](crate::tree::Ui::resumed)): what the program holds of the world may be
    /// old, a connection, a file another program changed, the time of day shown. The interface's
    /// own waits count the time suspended already. No element.
    Resumed {
        /// How long the system was suspended.
        suspended: std::time::Duration,
    },
}

/// What the pointer did on a surface ([`ActionKind::Surface`]), where it was in logical pixels from
/// the surface's top left corner, which may lie outside it while a button holds the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum SurfaceInput {
    /// A button went down over the surface, with the modifier keys held then: it holds the pointer
    /// until it is let go.
    Pressed {
        /// The button.
        button: MouseButton,
        /// Where the pointer was.
        at: [f32; 2],
        /// The modifier keys held.
        modifiers: Modifiers,
    },
    /// The pointer moved while a button that went down over the surface is held.
    Moved {
        /// Where it is.
        at: [f32; 2],
    },
    /// A button that went down over the surface went up, wherever the pointer was, or after it
    /// left the window, where it last was on the surface: the platform lets the window's buttons
    /// go as it loses the focus.
    Released {
        /// The button.
        button: MouseButton,
        /// Where the pointer was.
        at: [f32; 2],
    },
    /// The wheel turned over the surface.
    Wheel {
        /// How far, as the platform reports it.
        delta: ScrollDelta,
        /// Where the pointer was.
        at: [f32; 2],
    },
}

/// What an element that the user gives a value holds: a field's text or number, a check box's or a
/// button that toggles' state, a slider's number, the choice of a list or of segments, a color
/// well's color.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FieldValue {
    /// A field of text's text.
    Text(String),
    /// A field of numbers' number, a slider's.
    Number(f64),
    /// Whether a check box is checked, or a button that toggles on.
    Checked(bool),
    /// The place of a list to choose from's chosen option among its options, or of a control of
    /// segments' chosen segment among its segments.
    Chosen(usize),
    /// A color well's color.
    Color(LinearColor),
}

/// A navigation intent: what a key, and later a gamepad, means to the interface whatever the
/// program. The interface moves the focus itself for the first six; `Accept` presses the button
/// that holds the focus, and reaches the program as an intent where none does; `Cancel` reaches the
/// program, which closes what it opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Intent {
    /// The focus to the next element, in the order of the tree: Tab.
    Next,
    /// The focus to the element before: Shift+Tab.
    Previous,
    /// The focus to the nearest element above, on screen.
    Up,
    /// The focus to the nearest element below.
    Down,
    /// The focus to the nearest element on the left.
    Left,
    /// The focus to the nearest element on the right.
    Right,
    /// What holds the focus done: Enter or Space.
    Accept,
    /// What is open closed, or what is under way given up: Escape.
    Cancel,
}
