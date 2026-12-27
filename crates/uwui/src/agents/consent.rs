//! The prompt that asks the person whether an agent may drive the program, and the mark that names
//! the agents attached
//! (`docs/adr/0321-m6d9a3a2-cut-in-five-agents-attach-through-sockets-and-pipes-asked-each-time-or-granted-marked-and-named-the-windowed-checks-in-yuna.md`).
//!
//! Both are roots of the person's alone
//! ([`RootSettings::person`](crate::tree::RootSettings::person)): above the program's roots, out
//! of every agent's reach, their elements taking no action in the half second after their first
//! frame or their window's focus, a prompt's buttons disabled meanwhile. The host shows them, takes
//! the person's actions on them, which the program never sees ([`Ui::take_person_actions`]), and
//! gives each to [`Prompt::answer`] and [`Mark::answer`], which read a person's press alone. What
//! an agent names itself is shown as text cut and cleaned ([`shown_name`]): it may say anything.
//!
//! [`Person`] is what a host holds of both: it shows them, and gives the person's decisions, which
//! the host's channel does.
//!
//! Their own styles alone lay them out and draw them: a rule of the program's gives them the fonts
//! of their texts and nothing else, and a font that the rules forget is taken from those that the
//! program registered. Their colors are the look's, by the tokens of this module, which the core
//! declares with the feature `agents` ([`AGENTS_PANEL`], [`AGENTS_BORDER`], [`AGENTS_TEXT`],
//! [`AGENTS_MUTED`], [`AGENTS_BUTTON`], [`AGENTS_BUTTON_HOVER`], [`AGENTS_FOCUS`], [`AGENTS_ASKED`],
//! [`AGENTS_BACKDROP`]). Themes that lack one of them, as an application's own, leave them all to
//! their fallbacks, light text on a dark opaque panel, legible over anything
//! (`docs/adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md`).

use icu_properties::CodePointSetData;
use icu_properties::props::DefaultIgnorableCodePoint;
use uwui_agent::{Agent, Attached, Decision, Level, Named};

use slime_color::LinearColor;

use crate::action::{Action, ActionKind, FieldValue, Origin};
use crate::host::TargetId;
use crate::style::{Align, Dimension, FlexDirection, Justify, Sides, StyleBuilder};
use crate::text::Alignment;
use crate::theme::{Color, Fallback, Token, Tokens};
use crate::tree::{Children, Element, ElementId, Role, Ui};

/// The most characters of a name that the prompt and the mark show; a longer one is cut, and
/// marked so.
pub const SHOWN_NAME: usize = 64;

/// The size of their texts, in logical pixels, which the user's size of text scales.
const TEXT_SIZE: f32 = 13.0;

/// The panel that the prompt and the mark are drawn on: the look's panel; a near black when the
/// themes lack it.
pub const AGENTS_PANEL: Token<Color> = Token::new("agents_panel", Fallback::Srgb(0x1E_1F_24));

/// The border of the prompt's and the mark's panels and of their buttons; a grey when the themes
/// lack it.
pub const AGENTS_BORDER: Token<Color> = Token::new("agents_border", Fallback::Srgb(0x5A_5F_6B));

/// The text of the prompt and of the mark; near white when the themes lack it.
pub const AGENTS_TEXT: Token<Color> = Token::new("agents_text", Fallback::Srgb(0xE6_E7_EB));

/// The text of the prompt's buttons while they take no action yet, and of what it explains; a grey
/// when the themes lack it.
pub const AGENTS_MUTED: Token<Color> = Token::new("agents_muted", Fallback::Srgb(0x9A_9E_A8));

/// What the prompt's and the mark's buttons are drawn on; a dark grey when the themes lack it.
pub const AGENTS_BUTTON: Token<Color> = Token::new("agents_button", Fallback::Srgb(0x2F_32_39));

/// What a button of the prompt or of the mark is drawn on under the pointer; a grey when the themes
/// lack it.
pub const AGENTS_BUTTON_HOVER: Token<Color> =
    Token::new("agents_button_hover", Fallback::Srgb(0x40_44_4D));

/// The border of the button that holds the keyboard's focus; a light blue when the themes lack it.
pub const AGENTS_FOCUS: Token<Color> = Token::new("agents_focus", Fallback::Srgb(0x8A_B4_F8));

/// What the mark says of an agent that asked to act, *asked to act*, which calls the eye beside its
/// other texts; a light blue when the themes lack it.
pub const AGENTS_ASKED: Token<Color> = Token::new("agents_asked", Fallback::Srgb(0x8A_B4_F8));

/// What dims the program below the prompt, which takes no input while it asks; a translucent black
/// when the themes lack it.
pub const AGENTS_BACKDROP: Token<Color> = Token::new(
    "agents_backdrop",
    Fallback::Value(LinearColor::rgba(0.0, 0.0, 0.0, 0.6)),
);

/// The tokens of the prompt and the mark, which every interface declares with the feature
/// `agents`, as it does the roles.
pub(crate) const AGENTS_TOKENS: Tokens = Tokens::new(&[
    &AGENTS_PANEL,
    &AGENTS_BORDER,
    &AGENTS_TEXT,
    &AGENTS_MUTED,
    &AGENTS_BUTTON,
    &AGENTS_BUTTON_HOVER,
    &AGENTS_FOCUS,
    &AGENTS_ASKED,
    &AGENTS_BACKDROP,
]);

/// The person's answer to the prompt ([`Prompt::answer`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Consent {
    /// *Allow this time*: welcomed for this session, at the level that the person chose.
    Once(Level),
    /// *Always allow this agent*: welcomed at the level that the person chose, and given a grant
    /// that lets it in again at that level in a later run without a prompt.
    Always(Level),
    /// *Refuse*: refused, and refused without asking for the rest of the run.
    Refused,
}

/// What the person chooses that an agent may do, in the order of the segments that show it:
/// *Look*, then *Act*.
const LEVELS: [Level; 2] = [Level::Look, Level::Act];

/// The place in [`LEVELS`] of what an agent of `level` may do: *Act* for all that is wider.
fn place_of(level: Level) -> usize {
    usize::from(level > Level::Look)
}

/// The level that `action` chooses in `bar`, a control of [`LEVELS`]; none for an action that
/// commits no choice of its own.
fn chosen_level(action: &Action, bar: ElementId) -> Option<Level> {
    match action.kind {
        ActionKind::Committed(FieldValue::Chosen(place)) if action.element == Some(bar) => {
            LEVELS.get(place).copied()
        }
        _ => None,
    }
}

/// Adds the control of segments that shows `level` and that the person changes it by, read as
/// `name` by screen readers: the control, and its segment *Look*.
fn level_choice(children: &mut Children<'_>, level: Level, name: String) -> (ElementId, ElementId) {
    let bar = Element::segments(place_of(level))
        .named(name)
        .style(drawn_choice);
    let mut look = None;
    let choice = children.add("level", bar, |children| {
        let mut segment =
            |key, title| children.add(key, Element::segment(title).style(drawn_segment), |_| {});
        look = Some(segment("look", "Look"));
        segment("act", "Act");
    });
    (choice, look.unwrap_or(choice))
}

/// The prompt that asks the person whether an agent may drive the program: a person's root,
/// modal on its target, that names the agent and its client as they name themselves and the
/// executable that the system names, with the choice of what the agent may do, *Look*, chosen
/// beforehand, or *Act*, then *Refuse*, *Allow this time* and *Always allow this
/// agent*, in that order, the last only where the system names the executable, which a grant is
/// bound to. No button holds the focus as it opens; Tab gives it to *Refuse* first, though the
/// choice is read before it. None acts, nor does the choice change, in the half second
/// after its first frame, nor after its window takes the focus: each is disabled meanwhile. In a
/// window too small for it, its buttons go on lines of their own, *Refuse* first and last to be
/// cut, and its texts scroll in the height that they leave, one line at least.
#[derive(Debug)]
pub struct Prompt {
    root: ElementId,
    /// The choice of what the agent may do.
    choice: ElementId,
    /// What the person chose that it may do.
    level: Level,
    once: ElementId,
    /// None where the system names no executable, which a grant is bound to.
    always: Option<ElementId>,
    refuse: ElementId,
}

impl Prompt {
    /// Asks the person on `target` whether `agent` may drive `program`.
    ///
    /// # Panics
    ///
    /// If `target` was removed ([`Ui::remove_target`]), as [`Ui::add_root`] does.
    #[must_use = "the prompt reads the person's answer, and closes"]
    pub fn open(ui: &mut Ui, target: TargetId, program: &str, agent: &Agent) -> Self {
        if ui.fonts().is_empty() {
            tracing::warn!(
                "the prompt about an agent shows no words: the program registered no font"
            );
        }
        // What lies below the prompt takes no input: dimmed, as below a modal layer.
        let element = Element::container().style(|s| {
            s.direction(FlexDirection::Column)
                .justify(Justify::Center)
                .align_items(Align::Center)
                .backdrop(AGENTS_BACKDROP)
        });
        let root = ui.add_person_root("agents-prompt", true, target, element);
        let executable = agent
            .executable
            .as_deref()
            .map_or_else(|| "unknown to the system".to_owned(), shown_path);
        let lines = [
            format!("An agent asks to drive {}", shown_name(program)),
            format!("Agent: “{}”", named(&agent.agent)),
            format!("Through: “{}”", named(&agent.client)),
            format!("Program that connected: {executable}"),
            "The agent names itself: only the program that connected is the system's.".to_owned(),
        ];
        let explained = [
            "Look: it reads all that the program shows, and changes nothing.",
            "Act: it does what you could do in this window.",
        ];
        // Each control's id, once built: the root's until then.
        let [mut choice, mut once, mut refuse] = [root; 3];
        let mut always = None;
        let grantable = agent.executable.is_some();
        ui.build(root, 0, |children| {
            // No larger than the window: its texts give way, then what overflows is below its
            // buttons' first line.
            let panel = Element::container().style(|s| {
                drawn_panel(s)
                    .direction(FlexDirection::Column)
                    .padding(16.0)
                    .gap(8.0)
                    .max_width(Dimension::Share(1.0))
                    .min_height(Dimension::Pixels(0.0))
            });
            // A dialog to screen readers, though it focuses nothing. They need not read a dialog as
            // it shows: its first line is an alert, which they say at once.
            let panel = panel
                .role(Role::Dialog)
                .named("An agent asks to drive the program");
            children.add("panel", panel, |children| {
                let texts = Element::scroll().style(|s| {
                    drawn_bars(s)
                        .direction(FlexDirection::Column)
                        .gap(8.0)
                        .max_width(Dimension::Pixels(528.0))
                        // The question's first line stays, whatever its buttons take.
                        .min_height(Dimension::Pixels(20.0))
                });
                children.add("texts", texts, |children| {
                    let keys = ["title", "agent", "client", "executable", "note"];
                    for (key, line) in keys.into_iter().zip(lines) {
                        let mut line = Element::label(line).style(drawn_text);
                        if key == "title" {
                            line = line.role(Role::Alert);
                        }
                        children.add(key, line, |_| {});
                    }
                    children.add("may", Element::container().style(drawn_row), |children| {
                        let may = Element::label("The agent may:").style(drawn_text);
                        children.add("name", may, |_| {});
                        let name = "What the agent may do".to_owned();
                        (choice, _) = level_choice(children, Level::Look, name);
                    });
                    for (key, line) in ["look", "act"].into_iter().zip(explained) {
                        let line = Element::label(line).style(drawn_muted);
                        children.add(key, line, |_| {});
                    }
                });
                let row = Element::container().style(|s| {
                    s.direction(FlexDirection::Row)
                        .wrap(true)
                        .justify(Justify::End)
                        .gap(8.0)
                        .shrink(0.0)
                });
                children.add("buttons", row, |children| {
                    let mut button = |key: &str, label: &str| {
                        children.add(key, Element::button(label).style(drawn_button), |_| {})
                    };
                    // *Refuse* first, on screen and to Tab: a key pressed by habit refuses
                    // (`docs/adr/0333-m6d9a3a2c2-cut-in-two-grants-hashed-by-blake3-in-kdl-refuse-first-the-persons-actions-the-hosts.md`).
                    refuse = button("refuse", "Refuse");
                    once = button("allow-once", "Allow this time");
                    // A grant is bound to the executable that the system names: none without it.
                    always = grantable.then(|| button("allow-always", "Always allow this agent"));
                });
            });
        });
        Self {
            root,
            choice,
            level: Level::Look,
            once,
            always,
            refuse,
        }
    }

    /// The root of the prompt.
    pub fn root(&self) -> ElementId {
        self.root
    }

    /// The person's answer that `action` gives, a press of one of the prompt's buttons by the
    /// person, at the level that they chose by the actions given before it, *Look* without one;
    /// none for any other action, an agent's above all. The host gives it each of the person's
    /// actions, in their order.
    pub fn answer(&mut self, action: &Action) -> Option<Consent> {
        if action.origin != Origin::Person {
            return None;
        }
        if let Some(level) = chosen_level(action, self.choice) {
            self.level = level;
        }
        if action.kind != ActionKind::Press {
            return None;
        }
        let element = action.element?;
        [
            (Some(self.once), Consent::Once(self.level)),
            (self.always, Consent::Always(self.level)),
            (Some(self.refuse), Consent::Refused),
        ]
        .into_iter()
        .find_map(|(button, consent)| (button == Some(element)).then_some(consent))
    }

    /// Takes the prompt away, once answered, or once the agent that it asks about left.
    pub fn close(self, ui: &mut Ui) {
        ui.remove(self.root);
    }
}

/// What the person asks of the mark ([`Mark::answer`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkChoice {
    /// *Detach*: the agent of the session numbered so is let go.
    Detach(u64),
    /// *Forget this agent*: the agent of the session numbered so is let go, and its grant
    /// forgotten.
    Forget(u64),
    /// *Look*, for one that could act: the agent of the session numbered so changes nothing more.
    LookOnly(u64),
    /// *Act*, for one that looked alone: the agent of the session numbered so acts.
    LetAct(u64),
}

/// The mark that names each agent attached while one is, with what it may do, *Look* or *Act*,
/// which the person changes there at once, *Detach*, and *Forget this agent* for one that the
/// person granted always. It says *asked to act* of an agent that was refused what it asked for its
/// level, and opens nothing for it. A person's root at the top end of its target, which lets the
/// pointer through where it shows nothing. *Act* acts nothing in the half second after the rows
/// change or its window takes the focus, as a click may be meant for what stood there before; the
/// others, which take a right away, act at the click that brings the window forward, and nothing in
/// the half second after a change moved them. *Look*, chosen already, says no to an agent that
/// asked to act. It takes half of the height at most, past which its agents scroll. Still: it moves
/// under no preference.
#[derive(Debug, Default)]
pub struct Mark {
    root: Option<ElementId>,
    /// Each agent's row.
    rows: Vec<Row>,
    /// What the mark shows, so that the same agents build nothing again.
    shown: Vec<Attached>,
    /// The revision of its build, raised as it shows other agents.
    revision: u64,
}

/// What the mark shows of one agent that the person acts on.
#[derive(Clone, Copy, Debug)]
struct Row {
    /// The agent's session.
    session: u64,
    /// The choice of what it may do.
    choice: ElementId,
    /// *Look* in it.
    look: ElementId,
    detach: ElementId,
    /// *Forget this agent*, for one that has a grant.
    forget: Option<ElementId>,
}

impl Mark {
    /// A mark that shows nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows `attached` on `target`, each numbered where two give one name, in their order; takes
    /// the mark away when none is. The mark's root stays while an agent is attached, so that its
    /// half second without actions is counted once.
    pub fn show(&mut self, ui: &mut Ui, target: TargetId, attached: &[Attached]) {
        if attached.is_empty() {
            if let Some(root) = self.root.take() {
                ui.remove(root);
            }
            self.rows.clear();
            self.shown.clear();
            return;
        }
        let on_target = self
            .root
            .and_then(|root| ui.root_settings(root))
            .is_some_and(|root| root.target == target);
        if on_target && self.shown == attached {
            self.show_levels(ui);
            return;
        }
        let root = match self.root {
            Some(root) if on_target => root,
            _ => {
                if let Some(root) = self.root.take() {
                    ui.remove(root);
                }
                let element = Element::container().style(|s| {
                    s.direction(FlexDirection::Column)
                        .align_items(Align::End)
                        .justify(Justify::Start)
                        .padding(8.0)
                });
                let root = ui.add_person_root("agents-mark", false, target, element);
                self.root = Some(root);
                root
            }
        };
        let names = numbered(attached);
        let mut rows = Vec::new();
        self.revision += 1;
        ui.build(root, self.revision, |children| {
            let panel = Element::scroll().style(|s| {
                drawn_bars(drawn_panel(s))
                    .direction(FlexDirection::Column)
                    .padding(8.0)
                    .gap(4.0)
                    .max_width(Dimension::Share(1.0))
                    .max_height(Dimension::Share(0.5))
            });
            // Read politely by screen readers as an agent attaches.
            let panel = panel.role(Role::Status).named("Agents attached");
            children.add("panel", panel, |children| {
                for (each, name) in attached.iter().zip(&names) {
                    let row = Element::container().style(|s| drawn_row(s).justify(Justify::End));
                    let session = each.agent.session;
                    children.add(session, row, |children| {
                        children.add(
                            "name",
                            Element::label(format!("Agent attached: {name}"))
                                .style(|s| drawn_text(s).max_width(Dimension::Share(1.0))),
                            |_| {},
                        );
                        if each.asked_to_act {
                            let asked = Element::label("asked to act").style(drawn_asked);
                            children.add("asked", asked, |_| {});
                        }
                        let name_of_choice = format!("What {name} may do");
                        let (choice, look) = level_choice(children, each.level, name_of_choice);
                        let detach = children.add(
                            "detach",
                            Element::button("Detach")
                                .named(format!("Detach {name}"))
                                .style(drawn_button),
                            |_| {},
                        );
                        let forget = each.granted.then(|| {
                            children.add(
                                "forget",
                                Element::button("Forget this agent")
                                    .named(format!("Forget {name}"))
                                    .style(drawn_button),
                                |_| {},
                            )
                        });
                        rows.push(Row {
                            session,
                            choice,
                            look,
                            detach,
                            forget,
                        });
                    });
                }
            });
        });
        self.rows = rows;
        // What changes the place of a control: *asked to act* too, which may wrap its row.
        let rows_of = |attached: &[Attached]| -> Vec<(u64, bool, bool)> {
            let row = |each: &Attached| (each.agent.session, each.granted, each.asked_to_act);
            attached.iter().map(row).collect()
        };
        if !on_target || rows_of(&self.shown) != rows_of(attached) {
            let takes_away = |row: &Row| {
                [Some(row.look), Some(row.detach), row.forget]
                    .into_iter()
                    .flatten()
            };
            let takes_away = self.rows.iter().flat_map(takes_away).collect();
            ui.person_root_changed(root, takes_away);
        }
        self.shown = attached.to_vec();
        self.show_levels(ui);
    }

    /// Shows each agent's level as the host gave it last: a choice of the person's that the host
    /// did not follow, or that another window's mark undid, stays on no mark.
    fn show_levels(&self, ui: &mut Ui) {
        for (row, each) in self.rows.iter().zip(&self.shown) {
            ui.set_chosen(row.choice, place_of(each.level));
        }
    }

    /// The root of the mark, while it shows.
    pub fn root(&self) -> Option<ElementId> {
        self.root
    }

    /// What the person asks by `action`, a press of one of the mark's buttons or a choice of an
    /// agent's level by the person; none for any other action, an agent's above all.
    pub fn answer(&self, action: &Action) -> Option<MarkChoice> {
        if action.origin != Origin::Person {
            return None;
        }
        self.rows.iter().find_map(|row| {
            let session = row.session;
            if let Some(level) = chosen_level(action, row.choice) {
                return Some(if level == Level::Look {
                    MarkChoice::LookOnly(session)
                } else {
                    MarkChoice::LetAct(session)
                });
            }
            let pressed = action
                .element
                .filter(|_| action.kind == ActionKind::Press)?;
            if pressed == row.look {
                Some(MarkChoice::LookOnly(session))
            } else if pressed == row.detach {
                Some(MarkChoice::Detach(session))
            } else if Some(pressed) == row.forget {
                Some(MarkChoice::Forget(session))
            } else {
                None
            }
        })
    }
}

/// What a host shows the person of its channel for agents: one prompt at a time, for the agent that
/// has waited longest, and a mark on each window while an agent is attached. The host shows them
/// at each of its turns ([`Person::show`]) and gives its channel what the person decided
/// ([`Person::decisions`]).
#[derive(Debug)]
pub struct Person {
    /// The program's name, as the prompt shows it.
    program: String,
    /// The prompt that shows, its target, and the session of the agent that it asks about.
    prompt: Option<(u64, TargetId, Prompt)>,
    /// The mark of each target that shows one.
    marks: Vec<(TargetId, Mark)>,
}

impl Person {
    /// Shows the person nothing yet, for the program named `program`.
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            prompt: None,
            marks: Vec::new(),
        }
    }

    /// What the person decided since the last call, in order: `ui`'s actions on the person's roots,
    /// taken ([`Ui::take_person_actions`]), read by the prompt and the marks. An answer takes the
    /// prompt away. The host gives each to its channel, whose listener does it.
    #[must_use = "the person's decisions are the host's to do"]
    pub fn decisions(&mut self, ui: &mut Ui) -> Vec<Decision> {
        let mut decisions = Vec::new();
        for action in ui.take_person_actions() {
            let answered = self
                .prompt
                .as_mut()
                .and_then(|(session, _, prompt)| Some((*session, prompt.answer(&action)?)));
            if let Some((session, consent)) = answered {
                decisions.push(match consent {
                    Consent::Once(level) => Decision::AllowOnce(session, level),
                    Consent::Always(level) => Decision::AllowAlways(session, level),
                    Consent::Refused => Decision::Refuse(session),
                });
                self.close(ui);
                continue;
            }
            decisions.extend(
                self.marks
                    .iter()
                    .find_map(|(_, mark)| mark.answer(&action))
                    .map(|choice| match choice {
                        MarkChoice::Detach(session) => Decision::Detach(session),
                        MarkChoice::Forget(session) => Decision::Forget(session),
                        MarkChoice::LookOnly(session) => Decision::LookOnly(session),
                        MarkChoice::LetAct(session) => Decision::LetAct(session),
                    }),
            );
        }
        decisions
    }

    /// Shows the person on `targets`, the host's windows, the one that the person looks at first:
    /// the prompt for `asked`, the agent that has waited longest, on the first of them, or takes it
    /// away once its agent left; it stays on its window while that one is among them, and opens
    /// again on another once it is not, its half second counted again. And on each a mark that
    /// names `attached`, while an agent is. The target that a prompt opened on, if one did: the
    /// host asks the system for the person's attention there. Shows nothing without a target,
    /// where the agents wait.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        targets: &[TargetId],
        asked: Option<&Agent>,
        attached: &[Attached],
    ) -> Option<TargetId> {
        if let Some((session, target, _)) = &self.prompt
            && (asked.is_none_or(|agent| agent.session != *session) || !targets.contains(target))
        {
            self.close(ui);
        }
        let mut opened = None;
        if self.prompt.is_none()
            && let (Some(agent), Some(&target)) = (asked, targets.first())
        {
            tracing::info!(
                session = agent.session,
                "the program asks the person whether an agent may drive it"
            );
            let prompt = Prompt::open(ui, target, &self.program, agent);
            self.prompt = Some((agent.session, target, prompt));
            opened = Some(target);
        }
        self.marks.retain_mut(|(target, mark)| {
            let shows = targets.contains(target) && !attached.is_empty();
            if !shows {
                mark.show(ui, *target, &[]);
            }
            shows
        });
        if !attached.is_empty() {
            for &target in targets {
                let at = match self.marks.iter().position(|(on, _)| *on == target) {
                    Some(at) => at,
                    None => {
                        self.marks.push((target, Mark::new()));
                        self.marks.len() - 1
                    }
                };
                self.marks[at].1.show(ui, target, attached);
            }
        }
        opened
    }

    /// Whether the prompt shows on one of the targets: while it does, the host does nothing that an
    /// agent asks and that would drive, capture or hide the window that asks.
    pub fn asks(&self) -> bool {
        self.prompt.is_some()
    }

    /// Takes the prompt away.
    fn close(&mut self, ui: &mut Ui) {
        if let Some((.., prompt)) = self.prompt.take() {
            prompt.close(ui);
        }
    }
}

/// How the prompt's and the mark's panels are drawn, in the look's colors.
fn drawn_panel(s: StyleBuilder) -> StyleBuilder {
    s.background(AGENTS_PANEL)
        .border_width(1.0)
        .border_color(AGENTS_BORDER)
        .radius(8.0)
}

/// How the bars of what scrolls in them are drawn, where it does.
fn drawn_bars(s: StyleBuilder) -> StyleBuilder {
    s.control_size(8.0)
        .control_radius(4.0)
        .track_color(AGENTS_BUTTON)
        .mark_color(AGENTS_MUTED)
}

/// How their texts are drawn.
fn drawn_text(s: StyleBuilder) -> StyleBuilder {
    s.text_color(AGENTS_TEXT).font_size(TEXT_SIZE).shrink(0.0)
}

/// How the words that explain are drawn.
fn drawn_muted(s: StyleBuilder) -> StyleBuilder {
    drawn_text(s).text_color(AGENTS_MUTED)
}

/// How the mark's words of an agent that waits for the person to let it act are drawn: they call the
/// eye by their color alone, and nothing moves.
fn drawn_asked(s: StyleBuilder) -> StyleBuilder {
    drawn_text(s).text_color(AGENTS_ASKED)
}

/// How a line of texts and controls is laid out, on several where the width asks it.
fn drawn_row(s: StyleBuilder) -> StyleBuilder {
    s.direction(FlexDirection::Row)
        .wrap(true)
        .gap(8.0)
        .align_items(Align::Center)
        .shrink(0.0)
}

/// How the choice of an agent's level is laid out and drawn, around its segments: as high as a
/// button.
fn drawn_choice(s: StyleBuilder) -> StyleBuilder {
    s.direction(FlexDirection::Row)
        .shrink(0.0)
        .background(AGENTS_PANEL)
        .border_width(1.0)
        .border_color(AGENTS_BORDER)
        .radius(5.0)
        .padding(2.0)
        .gap(2.0)
}

/// How each of its segments is: the chosen one in the text's color, its title in the panel's, so
/// that it stands out in every look without its hue; faded while it takes no action.
fn drawn_segment(s: StyleBuilder) -> StyleBuilder {
    colored(s, AGENTS_PANEL, AGENTS_PANEL, AGENTS_TEXT)
        .font_size(TEXT_SIZE)
        .font_weight(500.0)
        .text_align(Alignment::Center)
        .shrink(0.0)
        .min_width(Dimension::Pixels(56.0))
        .min_height(Dimension::Pixels(26.0))
        .padding(Sides {
            start: 10.0,
            end: 10.0,
            top: 2.0,
            bottom: 2.0,
        })
        .border_width(1.0)
        .radius(3.0)
        .hover(|s| colored(s, AGENTS_BUTTON_HOVER, AGENTS_BORDER, AGENTS_TEXT))
        .focus_visible(|s| s.border_color(AGENTS_FOCUS))
        .press(|s| colored(s, AGENTS_PANEL, AGENTS_TEXT, AGENTS_TEXT))
        .selected(|s| s.background(AGENTS_TEXT).text_color(AGENTS_PANEL))
        .disabled(|s| s.opacity(0.8))
}

/// How their buttons are laid out and drawn; at least 32 logical pixels high, whatever the label: a
/// target that a pointer or a finger reaches at once, as large as the platforms' guides ask.
fn drawn_button(s: StyleBuilder) -> StyleBuilder {
    colored(s, AGENTS_BUTTON, AGENTS_BORDER, AGENTS_TEXT)
        .font_size(TEXT_SIZE)
        .font_weight(500.0)
        .text_align(Alignment::Center)
        .shrink(0.0)
        .min_width(Dimension::Pixels(96.0))
        .min_height(Dimension::Pixels(32.0))
        .padding(Sides {
            start: 10.0,
            end: 10.0,
            top: 4.0,
            bottom: 4.0,
        })
        .border_width(1.0)
        .radius(5.0)
        .hover(|s| colored(s, AGENTS_BUTTON_HOVER, AGENTS_BORDER, AGENTS_TEXT))
        .focus_visible(|s| colored(s, AGENTS_BUTTON_HOVER, AGENTS_FOCUS, AGENTS_TEXT))
        .press(|s| colored(s, AGENTS_PANEL, AGENTS_TEXT, AGENTS_TEXT))
        .disabled(|s| colored(s, AGENTS_PANEL, AGENTS_BORDER, AGENTS_MUTED))
}

/// The colors of a button, or of one of its states.
fn colored<S>(
    s: StyleBuilder<S>,
    background: Token<Color>,
    border: Token<Color>,
    text: Token<Color>,
) -> StyleBuilder<S> {
    s.background(background)
        .border_color(border)
        .text_color(text)
}

/// `named` as the prompt shows it: its name, then its version where it gives one, each cleaned
/// ([`shown_name`]).
fn named(named: &Named) -> String {
    if named.version.is_empty() {
        shown_name(&named.name)
    } else {
        format!("{} {}", shown_name(&named.name), shown_name(&named.version))
    }
}

/// The names of `attached` as the mark shows them, cleaned ([`shown_name`]), each followed by its
/// number among those of one name, `(2)`, where two or more give it.
fn numbered(attached: &[Attached]) -> Vec<String> {
    let names: Vec<String> = attached
        .iter()
        .map(|each| shown_name(&each.agent.agent.name))
        .collect();
    names
        .iter()
        .enumerate()
        .map(|(at, name)| {
            if names.iter().filter(|other| *other == name).count() < 2 {
                return name.clone();
            }
            let number = names[..=at].iter().filter(|other| *other == name).count();
            format!("{name} ({number})")
        })
        .collect()
}

/// `text`, a name that an agent or the system gives, as the prompt and the mark show it: without
/// the characters that control a line or the direction of text, or that show nothing, which could
/// make it pass for another or reorder what stands around it, cut to [`SHOWN_NAME`] characters and
/// marked `…` at its end when cut; `(no name)` when nothing is left.
pub fn shown_name(text: &str) -> String {
    let kept = cleaned(text);
    if kept.len() <= SHOWN_NAME {
        return named_or_none(kept.into_iter().collect());
    }
    named_or_none(kept[..SHOWN_NAME - 1].iter().chain(['…'].iter()).collect())
}

/// `text`, what an agent says to the person, without the characters that control a line or the
/// direction of text, or that show nothing, as [`shown_name`] leaves them out; not cut, which is
/// the program's to do.
pub fn shown_text(text: &str) -> String {
    cleaned(text).into_iter().collect()
}

/// `path`, an executable's that the system gives, cleaned as [`shown_name`] cleans a name, and cut
/// in its middle when longer than [`SHOWN_NAME`] characters, so that its file's name stays whole
/// where it fits: `/nix/store/…/bin/claude`.
pub fn shown_path(path: &str) -> String {
    let kept = cleaned(path);
    if kept.len() <= SHOWN_NAME {
        return named_or_none(kept.into_iter().collect());
    }
    // A short head, for where it lies, and the rest for its end.
    let head = SHOWN_NAME / 4;
    let tail = SHOWN_NAME - head - 1;
    named_or_none(
        kept[..head]
            .iter()
            .chain(['…'].iter())
            .chain(&kept[kept.len() - tail..])
            .collect(),
    )
}

/// The characters of `text` that a name shows: none that controls a line or the direction of
/// text, or that shows nothing.
fn cleaned(text: &str) -> Vec<char> {
    text.chars()
        .filter(|&c| !c.is_control() && !hidden(c))
        .collect()
}

/// `text` trimmed, or `(no name)` when nothing is left.
fn named_or_none(text: String) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        "(no name)".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Whether `c` shows nothing or changes what stands around it, which a name could hide behind:
/// Unicode's characters that a renderer may ignore (`Default_Ignorable_Code_Point`: the marks and
/// controls of direction, what joins or parts others, the soft hyphen, the selectors of variants,
/// the tags), the separators of lines and paragraphs, the formats that number or close what
/// follows them, and the signs that are drawn blank: Braille's, the music's empty note and the
/// hieroglyphs' blanks.
fn hidden(c: char) -> bool {
    CodePointSetData::new::<DefaultIgnorableCodePoint>().contains(c)
        || matches!(
            c,
            '\u{2028}'
                | '\u{2029}'
                | '\u{0600}'..='\u{0605}'
                | '\u{06DD}'
                | '\u{070F}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{2800}'
                | '\u{1D159}'
                | '\u{13441}'
                | '\u{13442}'
        )
}
