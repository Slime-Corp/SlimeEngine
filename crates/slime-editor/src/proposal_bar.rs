//! The bar at the foot of the viewports through which the person answers what an agent proposes
//! (`docs/adr/0377-an-agent-proposes-a-step-shown-on-a-copy-of-the-world-kept-whole-by-the-person-alone.md`):
//! who proposes, what the editor counts of it, then what the agent says of it, and, once the person
//! looks at it, what its first commands do; *Refuse* and *Show in the view*, which the two sides to
//! look at take the place of; and *Keep*, once the view showed what it does. No agent acts on it,
//! and none of its buttons takes a click in the half second after what it answers changed
//! ([`Element::guarded`]).

use slime_math::DVec3;
use slime_world::{Entity, World};
use uwui::Rect;
use uwui::action::{Action, ActionKind, FieldValue};
use uwui::style::{Dimension, FlexDirection};
use uwui::tree::{Element, ElementId, Role, Ui};

use crate::pane::Pane;
use crate::proposal::{Draft, Side};
use crate::session::ShownProposal;
use crate::shared::Request;

/// The bar's largest width, in logical pixels: a line of text that reads at a glance.
pub(crate) const WIDTH: f32 = 640.0;

/// How many of the values that moved since the proposal was made the bar names, the others
/// counted.
const MOVED: usize = 3;

/// The height of the bar around its text, its buttons and its padding, in logical pixels.
const ANSWERS_HEIGHT: f32 = 60.0;

/// The least height that the bar's text has, a line or two, whatever the viewports' height.
const LEAST_TEXT: f32 = 36.0;

/// The longest word that stays whole, in characters: a longer one may break, so that no text of an
/// agent's leaves the bar.
const WORD: usize = 32;

/// How the viewports show a proposal, as the window found it for the bar.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Shown {
    /// Whether they drew the proposed side of the look that is open, with every mesh.
    pub(crate) drawn: bool,
    /// How many of the entities that the proposal touches none of them shows.
    pub(crate) unseen: usize,
    /// The height of the tallest, in logical pixels.
    pub(crate) view_height: u32,
}

/// The bar, as the window last built it.
#[derive(Debug, Default)]
pub(crate) struct ProposalBar {
    /// What it shows, and a count of its changes, which it is built for.
    shown: Option<(ShownProposal, Shown)>,
    built: u64,
    /// The buttons, each with what it answers; and the two sides to look at, with the proposal's
    /// number.
    buttons: Vec<(ElementId, Answer)>,
    sides: Option<(ElementId, u64)>,
}

/// What a button of the bar answers of the proposal of this number.
#[derive(Clone, Copy, Debug)]
enum Answer {
    Refuse(u64),
    Show(u64),
    /// Keeps it as the look of the second number showed it.
    Keep(u64, u64),
}

impl ProposalBar {
    /// Builds it into `slot`, empty without a proposal, which the viewports show as `views` says.
    pub(crate) fn build(
        &mut self,
        ui: &mut Ui,
        slot: ElementId,
        proposal: Option<&ShownProposal>,
        views: Shown,
    ) {
        let same = match (&self.shown, proposal) {
            (Some((shown, before)), Some(proposal)) => shown == proposal && *before == views,
            (None, None) => true,
            _ => false,
        };
        if !same {
            self.shown = proposal.map(|proposal| (proposal.clone(), views));
            self.built += 1;
        }
        let focused = self.shows_focus(ui);
        let (shown, buttons, sides) = (&self.shown, &mut self.buttons, &mut self.sides);
        ui.build(slot, self.built, |slot| {
            buttons.clear();
            *sides = None;
            let Some((proposal, views)) = shown else {
                return;
            };
            let bar = Element::container()
                .style(|s| {
                    s.direction(FlexDirection::Column)
                        .padding(10.0)
                        .row_gap(6.0)
                        .min_height(Dimension::Pixels(0.0))
                })
                .class("panel")
                // Read out as it comes and as it changes.
                .role(Role::Status)
                .named(heading(proposal))
                // Each group of its buttons counts its own half second.
                .guarded(0);
            // The bar of another agent is another bar, whose buttons take no click meant for the
            // one before.
            slot.add(format!("agent {}", proposal.session), bar, |bar| {
                // A third of the view at most, which it lies over: past that, its text scrolls.
                let height = (views.view_height as f32 / 3.0 - ANSWERS_HEIGHT).max(LEAST_TEXT);
                let text = Element::scroll().style(|s| {
                    s.direction(FlexDirection::Column)
                        .row_gap(6.0)
                        .max_height(Dimension::Pixels(height))
                });
                bar.add("text", text, |text| {
                    for (place, line) in lines(proposal, *views).into_iter().enumerate() {
                        let label = Element::label(breakable(&line.text))
                            .style(|s| s.min_width(Dimension::Pixels(0.0)));
                        let label = if line.said_by_agent {
                            label.class("muted")
                        } else {
                            label
                        };
                        text.add(format!("line {place}"), label, |_| {});
                    }
                });
                // The last row, at the foot of the view: the text above it grows upward, and no
                // button moves. Each has its own place, whichever show.
                let row = Element::container().style(|s| s.column_gap(8.0).shrink(0.0));
                bar.add("answers", row, |row| {
                    let id = proposal.id;
                    // The same answer whatever the agent proposes now, or how the level changes:
                    // an agent that proposes again and again never keeps the person from it.
                    let refuse = Element::button("Refuse").guarded(0);
                    let refuse = row.add("refuse", refuse, |_| {});
                    buttons.push((refuse, Answer::Refuse(id)));
                    let rest = Element::container()
                        .style(|s| s.column_gap(8.0))
                        .guarded(asked(proposal, *views));
                    row.add("views", rest, |row| {
                        let Some(look) = &proposal.look else {
                            let show = row.add("show", Element::button("Show in the view"), |_| {});
                            buttons.push((show, Answer::Show(id)));
                            return;
                        };
                        if look.refused.is_some() {
                            return;
                        }
                        let chosen = usize::from(look.side == Side::Proposed);
                        let segments = Element::segments(chosen).named("what the view shows");
                        let segments = row.add("sides", segments, |segments| {
                            segments.add("now", Element::segment("Now"), |_| {});
                            segments.add("proposed", Element::segment("Proposed"), |_| {});
                        });
                        *sides = Some((segments, id));
                        if offers_keep(proposal, *views) {
                            let keep = Element::button("Keep");
                            let keep = row.add("keep", keep, |_| {});
                            buttons.push((keep, Answer::Keep(id, look.answer)));
                        }
                    });
                });
            });
        });
        if focused && !self.shows_focus(ui) {
            // What the keyboard was on went, *Show in the view* pressed or *Keep* no longer
            // offered: the focus stays in the bar, on what keeps nothing.
            let side = self.sides.and_then(|(sides, _)| {
                let chosen = self.shown.as_ref()?.0.look.as_ref()?.side == Side::Proposed;
                ui.children(sides).get(usize::from(chosen)).copied()
            });
            let refuse = self.buttons.first().map(|&(refuse, _)| refuse);
            if let Some(next) = side.or(refuse) {
                ui.set_focus(Some(next));
            }
        }
    }

    /// Whether one of its buttons or its sides holds a focus that shows, the keyboard's.
    fn shows_focus(&self, ui: &Ui) -> bool {
        let sides = self.sides.iter().flat_map(|&(sides, _)| ui.children(sides));
        self.buttons
            .iter()
            .map(|(button, _)| button)
            .chain(sides)
            .any(|&id| ui.state(id).is_some_and(|state| state.focus_visible))
    }

    /// What `action` asks, if it is on one of the bar's elements.
    pub(crate) fn request(&self, action: &Action) -> Option<Request> {
        match (&action.kind, action.element) {
            (ActionKind::Press, Some(id)) => self
                .buttons
                .iter()
                .find(|(button, _)| *button == id)
                .map(|&(_, answer)| match answer {
                    Answer::Refuse(proposal) => Request::Refuse(proposal),
                    Answer::Show(proposal) => Request::Look {
                        proposal,
                        side: Side::Proposed,
                    },
                    Answer::Keep(proposal, answer) => Request::Keep { proposal, answer },
                }),
            (ActionKind::Committed(FieldValue::Chosen(place)), Some(id)) => self
                .sides
                .filter(|&(sides, _)| sides == id)
                .map(|(_, proposal)| Request::Look {
                    proposal,
                    side: if *place == 0 {
                        Side::Now
                    } else {
                        Side::Proposed
                    },
                }),
            _ => None,
        }
    }
}

/// Whether the bar offers to keep `proposal`: the person chose its proposed side, and the viewports
/// drew it whole, as `views` says.
fn offers_keep(proposal: &ShownProposal, views: Shown) -> bool {
    let look = proposal.look.as_ref();
    views.drawn && look.is_some_and(|look| look.seen && look.refused.is_none())
}

/// What the buttons beside *Refuse* answer, a number that differs whenever it does: the proposal
/// before a look, then the look, *Keep* offered or not.
fn asked(proposal: &ShownProposal, views: Shown) -> u64 {
    let (number, kind) = match &proposal.look {
        None => (proposal.id, 0),
        Some(look) => (look.answer, 1 + u64::from(offers_keep(proposal, views))),
    };
    number.wrapping_mul(3).wrapping_add(kind)
}

/// The agent's `text` between quotes, which it holds none of.
fn quoted(text: &str) -> String {
    format!("“{}”", crate::proposal::isolated(text.to_owned()))
}

/// `text`, whose words longer than [`WORD`] characters may break.
fn breakable(text: &str) -> String {
    let mut broken = String::with_capacity(text.len());
    let mut whole = 0;
    for character in text.chars() {
        whole = if character.is_whitespace() {
            0
        } else {
            whole + 1
        };
        if whole > WORD {
            broken.push('\u{200b}');
            whole = 1;
        }
        broken.push(character);
    }
    broken
}

/// Who proposes, and what the editor counts of `proposal`: the bar's first line.
fn heading(proposal: &ShownProposal) -> String {
    format!("{} proposes: {}", proposal.by, proposal.effects)
}

/// A line of the bar's text.
struct Line {
    text: String,
    /// Whether it is the agent's words, which show apart from the editor's own.
    said_by_agent: bool,
}

/// What the bar says of `proposal`, which the viewports show as `views` says: the editor's own
/// words first, what the person must know before the details, the agent's after them.
fn lines(proposal: &ShownProposal, views: Shown) -> Vec<Line> {
    let editor = |text: String| Line {
        text,
        said_by_agent: false,
    };
    let agent = |text: String| Line {
        text,
        said_by_agent: true,
    };
    let mut lines = vec![editor(heading(proposal))];
    if let Some(look) = &proposal.look {
        if let Some(why) = &look.refused {
            lines.push(editor(format!("It can no longer be applied: {why}")));
        } else {
            match views.unseen {
                0 => {}
                1 => lines.push(editor("1 of these entities shows in no view".to_owned())),
                count => lines.push(editor(format!("{count} of these entities show in no view"))),
            }
            lines.extend(proposal.moved.iter().take(MOVED).cloned().map(editor));
            match proposal.moved.len().saturating_sub(MOVED) {
                0 => {}
                1 => lines.push(editor("1 other changed since it was proposed".to_owned())),
                count => lines.push(editor(format!(
                    "{count} others changed since it was proposed"
                ))),
            }
            lines.extend(proposal.first.iter().cloned().map(editor));
            match proposal.more {
                0 => {}
                1 => lines.push(editor("and 1 more change".to_owned())),
                count => lines.push(editor(format!("and {count} more changes"))),
            }
        }
    }
    if !proposal.title.is_empty() {
        lines.push(agent(quoted(&proposal.title)));
    }
    if proposal.look.is_some() && !proposal.words.is_empty() {
        lines.push(agent(quoted(&proposal.words)));
    }
    match proposal.after {
        0 => {}
        1 => lines.push(editor("1 other proposal waits after it".to_owned())),
        count => lines.push(editor(format!("{count} other proposals wait after it"))),
    }
    lines
}

/// How many of the entities that `draft` changes, makes or deletes of `world` no view shows: each
/// of `views`, a pane with where its image shows, in pixels, has where the entity stands outside of
/// its image, or under the bar, which lies at `covered`; or it is one of those that the user hid, as
/// `hidden` says, or stands nowhere.
pub(crate) fn unseen(
    world: &World,
    draft: &Draft,
    views: &[(&Pane, Rect)],
    covered: Rect,
    hidden: &dyn Fn(Entity) -> bool,
) -> usize {
    let matrices: Vec<_> = views
        .iter()
        .map(|(pane, rect)| {
            let aspect = rect.width / rect.height.max(1.0);
            (pane.navigation.camera().view_projection(aspect), rect)
        })
        .collect();
    let seen = |world: &World, entity: Entity| {
        let Some(at) = world.interpolated_transform(entity, 1.0) else {
            return false;
        };
        let at: DVec3 = at.translation;
        !hidden(entity)
            && matrices.iter().any(|(matrix, rect)| {
                let clip = *matrix * at.extend(1.0);
                if !(clip.w > 0.0 && clip.x.abs() <= clip.w && clip.y.abs() <= clip.w) {
                    return false;
                }
                let x = rect.x + (clip.x / clip.w + 1.0) as f32 / 2.0 * rect.width;
                let y = rect.y + (1.0 - clip.y / clip.w) as f32 / 2.0 * rect.height;
                !(covered.x..covered.x + covered.width).contains(&x)
                    || !(covered.y..covered.y + covered.height).contains(&y)
            })
    };
    let touched = draft.touched.iter();
    let touched = touched.filter(|&&entity| !seen(&draft.world, entity));
    // What it deletes stands in the level alone.
    let deleted = draft.deleted.iter();
    let deleted = deleted.filter(|&&entity| world.contains(entity) && !seen(world, entity));
    touched.count() + deleted.count()
}
