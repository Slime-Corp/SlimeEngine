//! The family `play`: the run, its time, its keys, its images, its reports, its log and its saves.

use std::sync::{Arc, PoisonError};
use std::time::Duration;

use slime_channel::page::Page;
use slime_channel::{
    AgentLimit, EntitySummary, Event, GameState, GameTime, Incoming, Named, Reply, Request,
    ViewSummary, interface,
};
use slime_gfx::{Gpu, Image, RenderTarget};
use slime_platform::KeyCode;
use slime_reflect::Path;
use slime_serialize::Composer;
use slime_sim::Control;
use slime_world::{Entity, Identities, World};
use uwui::host::TargetId;
use uwui::tree::Ui;

use super::interface::shown_element;
use super::world::{read_value, summary};
use super::{ASKS_PERSON, DevChannel, Reach, asks_person, failed};
use crate::context::AppHost;
use crate::game::{PickAnswer, PickSlot, Presentation, Reflected, ShownView};
use crate::log_lines;

impl DevChannel {
    /// Answers the steps asked for that have all run, `run` being the count of those run, and the
    /// others too once game time ran again, `dropped`, which dropped them.
    pub(super) fn tell_steps(&mut self, run: u64, dropped: bool) {
        for (incoming, until) in std::mem::take(&mut self.steps) {
            if run >= until {
                incoming.answer(Reply::Done);
            } else if dropped {
                incoming.answer(failed(
                    "game time runs again: the steps not run yet were dropped",
                ));
            } else {
                self.steps.push((incoming, until));
            }
        }
    }

    /// Lets game time go on, and answers the steps that this drops.
    pub(super) fn resume(&mut self, control: &mut Control) -> Reply {
        control.resume();
        // Told at once: paused again in this frame, game time counts the steps asked next
        // from where it stands, before those that wait here.
        let run = control.time().game().steps();
        self.tell_steps(run, true);
        Reply::Done
    }

    /// Takes away from the agent named `agent`, whose client is named `client`, what `to` says, for
    /// the editor that plays the game, which made `incoming`.
    pub(super) fn limit_agent(
        &self,
        incoming: &Incoming,
        agent: &str,
        client: &str,
        to: AgentLimit,
    ) -> Reply {
        // The editor's alone, which plays the game: an agent would limit another.
        if !incoming.for_the_person() {
            return failed("what an agent may do is the person's to say, at the game's mark");
        }
        let (agent, client) = (Named::new(agent, ""), Named::new(client, ""));
        match to {
            AgentLimit::LookOnly => self.listener.look_only(&agent, &client),
            AgentLimit::Detached => self.listener.detach_agent(&agent, &client),
        }
        Reply::Done
    }

    /// Presses the key named `key` for the agent of the session numbered `session`, unless the
    /// prompt asks the person.
    pub(super) fn press(&mut self, reach: &mut Reach<'_, '_>, session: u64, key: &str) -> Reply {
        if asks_person(reach.presentation) {
            return failed(ASKS_PERSON);
        }
        self.put_key(reach.host, session, key, true)
    }

    /// Lets go of the key named `key` for the agent of the session numbered `session`.
    pub(super) fn release(&mut self, host: &mut AppHost, session: u64, key: &str) -> Reply {
        self.put_key(host, session, key, false)
    }

    /// Puts the key named `key` down, or up, for the agent of the session numbered `session`.
    fn put_key(&mut self, host: &mut AppHost, session: u64, key: &str, down: bool) -> Reply {
        let Some(code) = KeyCode::from_name(key) else {
            return failed(format!(
                "no key `{key}`: keys are named by their position, `KeyW`, `Escape`"
            ));
        };
        self.hold_key(host, session, code, down);
        Reply::Done
    }

    /// Holds the key `code` down for the agent of the session numbered `session`, or lets go of it:
    /// it stays down while another session holds it.
    fn hold_key(&mut self, host: &mut AppHost, session: u64, code: KeyCode, down: bool) {
        self.keys.retain(|key| *key != (session, code));
        if down {
            self.keys.push((session, code));
        }
        if down || !self.keys.iter().any(|(_, key)| *key == code) {
            host.hold(code, down);
        }
    }

    /// Loads into the world the save `file`, for `incoming`.
    pub(super) fn load(&self, reach: &mut Reach<'_, '_>, incoming: &Incoming, file: &str) -> Reply {
        let file = std::path::Path::new(file);
        match reach.host.sim.load(reach.rules.simulation(), file) {
            Ok(()) => {
                self.log(incoming, format_args!("loaded a save into the world"));
                Reply::Done
            }
            Err(error) => failed(crate::error_chain(&*error)),
        }
    }

    /// The game's state between two steps, as `reach` holds it.
    pub(super) fn state(&self, reach: &Reach<'_, '_>) -> GameState {
        let control = reach.host.sim.control();
        let (real, game) = (control.time().real(), control.time().game());
        let milliseconds = |time: Duration| time.as_secs_f64() * 1000.0;
        let measured = self.frames.len().max(1) as f64;
        GameState {
            frame: reach.frames,
            paused: control.paused(),
            held: control.held(),
            speed: control.speed(),
            steps: game.steps(),
            game_seconds: game.elapsed().as_secs_f64(),
            real_seconds: real.elapsed().as_secs_f64(),
            frame_ms: self.frames.iter().copied().map(milliseconds).sum::<f64>() / measured,
            longest_frame_ms: self
                .frames
                .iter()
                .copied()
                .map(milliseconds)
                .fold(0.0, f64::max),
            entities: reach.host.sim.world().len() as u64,
            views: reach
                .views
                .iter()
                .map(|shown| ViewSummary {
                    name: shown.name.clone(),
                    settings: reach
                        .presentation
                        .view_settings(&shown.name)
                        .map(|settings| reflected_text(&settings))
                        .unwrap_or_default(),
                })
                .collect(),
            reports: reach
                .presentation
                .reports()
                .into_iter()
                .map(|(name, _)| name)
                .collect(),
        }
    }

    /// Answers the pickings that the presentation answered or dropped, by the entities of `world`, and
    /// holds the others.
    pub(super) fn answer_picks(&mut self, world: &World) {
        let mut waiting = Vec::new();
        for (incoming, slot) in self.picks.drain(..) {
            // Counted before the answer is looked for: once the presentation let go of it, no
            // answer can come after.
            let alone = Arc::strong_count(&slot) == 1;
            let answer = slot.lock().unwrap_or_else(PoisonError::into_inner).take();
            match answer {
                Some(entity) => incoming.answer(picked(world, entity)),
                // The presentation dropped it: no answer comes.
                None if alone => incoming.answer(failed(
                    "the game gave no answer: its GPU, the view or the world went away, or its log says why",
                )),
                None => waiting.push((incoming, slot)),
            }
        }
        self.picks = waiting;
    }

    /// Answers the captures that wait with `target`, the frame's image, drawn and not yet shown, or
    /// with the part of it that one of `views` draws, or that an element of `ui` shows in; refuses
    /// them while the prompt asks the person. The image holds neither the prompt nor the mark,
    /// drawn over it afterwards (`crate::app::Frames::draw_person`).
    pub(crate) fn capture(
        &mut self,
        gpu: &Gpu,
        target: &RenderTarget,
        views: &[ShownView],
        ui: Option<&Ui>,
    ) {
        if ui.is_some_and(|ui| ui.asks_person(TargetId::MAIN)) {
            for incoming in self.captures.drain(..) {
                incoming.answer(failed(ASKS_PERSON));
            }
            return;
        }
        let image = gpu.read_render_target(target);
        // The whole image, shared by every capture of it.
        let mut whole: Option<Arc<Vec<u8>>> = None;
        for incoming in self.captures.drain(..) {
            let image = match &image {
                Ok(image) => image,
                Err(error) => {
                    incoming.answer(failed(error));
                    continue;
                }
            };
            let part = match incoming.request() {
                Request::Capture { view } if view.is_empty() => {
                    let reply = Reply::Image {
                        width: image.width,
                        height: image.height,
                    };
                    let pixels = whole.get_or_insert_with(|| Arc::new(image.pixels.clone()));
                    incoming.answer_with(reply, Arc::clone(pixels));
                    continue;
                }
                Request::Capture { view } => views
                    .iter()
                    .find(|shown| shown.name == *view)
                    .cloned()
                    .ok_or_else(|| no_view(view, views)),
                Request::Interface {
                    request: interface::Request::CaptureElement { element },
                } => shown_element(ui, element),
                _ => unreachable!("only captures wait for the frame's image"),
            };
            let reply = part.and_then(|part| {
                cropped(image, &part).ok_or_else(|| {
                    format!(
                        "`{}` lies outside the image, of {} × {} pixels",
                        part.name, image.width, image.height
                    )
                })
            });
            match reply {
                Ok((width, height, pixels)) => {
                    let reply = match incoming.request() {
                        Request::Interface { .. } => Reply::Interface {
                            reply: interface::Reply::Image { width, height },
                        },
                        _ => Reply::Image { width, height },
                    };
                    incoming.answer_with(reply, Arc::new(pixels));
                }
                Err(message) => incoming.answer(failed(message)),
            }
        }
    }

    /// At the end of a frame, after its presentation: tells each connection subscribed to
    /// `play/time` how game time stands in `control`, when it changed since the last frame, or when a
    /// subscription started since, whose first value it is; builds nothing while no connection
    /// subscribed. At the end, so that what changed it in the frame, a request, the game's input,
    /// its presentation that lets go of game time, is told without a frame more
    /// (`docs/adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md`).
    pub(crate) fn publish(&mut self, control: &slime_sim::Control) {
        // The count of subscriptions read before whether one wants the event: a subscription
        // counted in it is counted in what `wants` reads.
        let subscriptions = self.listener.subscriptions();
        if !self.listener.wants(Event::TIME) {
            self.published = None;
            return;
        }
        let time = GameTime {
            paused: control.paused(),
            speed: control.speed(),
            held: control.held(),
        };
        if self.published != Some(time) || self.subscriptions != subscriptions {
            self.listener.publish(&Event::Time(time));
            self.published = Some(time);
            self.subscriptions = subscriptions;
        }
    }
}

/// Pauses game time.
pub(super) fn pause(control: &mut Control) -> Reply {
    control.pause();
    Reply::Done
}

/// Ends the run.
pub(super) fn stop(control: &mut Control) -> Reply {
    control.request_exit();
    Reply::Done
}

/// Asks `control` for `steps` steps more, while game time is paused.
pub(super) fn step(control: &mut Control, steps: u32) -> Reply {
    if !control.paused() {
        return failed("game time runs: pause it first");
    }
    if control.steps_asked().checked_add(steps).is_none() {
        return failed("more steps than game time counts are asked already");
    }
    control.ask_steps(steps);
    Reply::Done
}

/// Sets the speed of game time.
pub(super) fn set_speed(control: &mut Control, speed: f64) -> Reply {
    let speeds = Control::SPEEDS;
    if !speeds.contains(&speed) {
        return failed(format!(
            "{speed} is no speed: a number from {} to {} is",
            speeds.start(),
            speeds.end()
        ));
    }
    control.set_speed(speed);
    Reply::Done
}

/// Minimizes the game's window, unless the prompt asks the person, whose question it would hide.
pub(super) fn minimize(reach: &mut Reach<'_, '_>) -> Reply {
    if asks_person(reach.presentation) {
        return failed(ASKS_PERSON);
    }
    match reach.host.shell.window() {
        Some(window) => {
            window.minimize();
            Reply::Done
        }
        None => failed("the game runs without a window"),
    }
}

/// Refuses a capture in a run without a window, the only one where it does not wait for its image.
pub(super) fn no_image(windowed: bool) -> Reply {
    debug_assert!(!windowed, "a windowed run's capture waits for its image");
    failed("a run without a window shows no image")
}

/// The log's lines after the one numbered `after`, within `page`.
pub(super) fn logs(after: u64, page: Page) -> Reply {
    let (lines, partial) = log_lines::page(after, page);
    Reply::Logs { lines, partial }
}

/// Saves the world into `file`, as the game saves for its player.
pub(super) fn save(reach: &mut Reach<'_, '_>, file: &str) -> Reply {
    let file = std::path::Path::new(file);
    match reach.rules.save(reach.host.sim.world(), file) {
        Ok(()) => Reply::Done,
        Err(error) => failed(crate::error_chain(&*error)),
    }
}

/// Why a request that names `view` fails when the frame drew `views`, none of which is named so.
fn no_view(view: &str, views: &[ShownView]) -> String {
    format!(
        "the frame draws no view `{view}`: it draws {}",
        named(views)
    )
}

/// The names of `views`, as a message gives them.
fn named(views: &[ShownView]) -> String {
    let names: Vec<&str> = views.iter().map(|shown| shown.name.as_str()).collect();
    if names.is_empty() {
        "none by name".to_owned()
    } else {
        format!("`{}`", names.join("`, `"))
    }
}

/// `reflected` as a document in the engine's notation.
pub(super) fn reflected_text(reflected: &Reflected) -> String {
    let mut composer = Composer::new(&reflected.registry);
    composer
        .put(&[], &reflected.ty, &reflected.value)
        .and_then(|()| composer.finish())
        .unwrap_or_else(|error| format!("# cannot be written: {error}"))
}

/// The report of `presentation`'s named `name`, as a document in the engine's notation.
pub(super) fn report(presentation: &dyn Presentation, name: &str) -> Result<String, String> {
    let reports = presentation.reports();
    match reports.iter().find(|(named, _)| named == name) {
        Some((_, report)) => Ok(reflected_text(report)),
        None => {
            let names: Vec<&str> = reports.iter().map(|(named, _)| named.as_str()).collect();
            Err(format!(
                "the game gives no report `{name}`: it gives {}",
                if names.is_empty() {
                    "none".to_owned()
                } else {
                    format!("`{}`", names.join("`, `"))
                }
            ))
        }
    }
}

/// Sets the part at `path` of the settings of `presentation`'s view `view`, one of `views`, to
/// `text`, a value in the engine's notation, which the settings' reflection checks; `world` names
/// the entities that a value may refer to.
pub(super) fn set_view_settings(
    world: &World,
    presentation: &mut dyn Presentation,
    views: &[ShownView],
    view: &str,
    path: &str,
    text: &str,
) -> Result<(), String> {
    if !views.iter().any(|shown| shown.name == view) {
        return Err(no_view(view, views));
    }
    let mut settings = presentation
        .view_settings(view)
        .ok_or_else(|| format!("the game does not give the settings of its view `{view}`"))?;
    let path: Path = path
        .parse()
        .map_err(|error| format!("`{path}` is no property path: {error}"))?;
    let ty = settings
        .registry
        .type_at(&settings.ty, &settings.value, &path)
        .map_err(|error| error.to_string())?;
    let value = read_value(&settings.registry, &ty, text, &Identities(world))?;
    settings
        .registry
        .set(&settings.ty, &mut settings.value, &path, value)
        .map_err(|error| error.to_string())?;
    presentation.set_view_settings(view, &settings)
}

/// The part of `image` that `view` covers, cut at the image's edges, as a presentation's views of
/// an earlier frame may pass them: its width, its height and its pixels, rows from top to bottom,
/// four bytes each; `None` when the view covers none of the image.
pub(super) fn cropped(image: &Image, view: &ShownView) -> Option<(u32, u32, Vec<u8>)> {
    let right = view.x.saturating_add(view.width).min(image.width);
    let bottom = view.y.saturating_add(view.height).min(image.height);
    if view.x >= right || view.y >= bottom {
        return None;
    }
    let row_bytes = (right - view.x) as usize * 4;
    let pixels = (view.y..bottom)
        .flat_map(|row| {
            let start = (row as usize * image.width as usize + view.x as usize) * 4;
            &image.pixels[start..start + row_bytes]
        })
        .copied()
        .collect();
    Some((right - view.x, bottom - view.y, pixels))
}

/// Asks `presentation` to pick at `(x, y)` of the view named `view` among `views`, or of the whole
/// image when `view` is empty, where the last view drawn there is picked; returns where its answer
/// comes, or why it cannot pick there.
pub(super) fn pick(
    presentation: &mut dyn Presentation,
    views: &[ShownView],
    view: &str,
    (x, y): (u32, u32),
    windowed: bool,
) -> Result<PickSlot, String> {
    if !windowed {
        return Err("a run without a window shows no image to pick in".to_owned());
    }
    let inside = |shown: &&ShownView| {
        (shown.x..shown.x + shown.width).contains(&x)
            && (shown.y..shown.y + shown.height).contains(&y)
    };
    let (name, at) = if view.is_empty() {
        let shown = views.iter().rev().find(inside).ok_or_else(|| {
            format!(
                "no view of the game is drawn at ({x}, {y}): it draws {}",
                named(views)
            )
        })?;
        (&shown.name, (x - shown.x, y - shown.y))
    } else {
        let shown = views
            .iter()
            .find(|shown| shown.name == view)
            .ok_or_else(|| no_view(view, views))?;
        if x >= shown.width || y >= shown.height {
            return Err(format!(
                "({x}, {y}) lies outside the view `{view}`, of {} × {} pixels",
                shown.width, shown.height
            ));
        }
        (&shown.name, (x, y))
    };
    let (answer, slot) = PickAnswer::new();
    presentation.pick(name, at, answer)?;
    Ok(slot)
}

/// The reply that names `entity` of `world`, found by a picking, or nothing: an entity destroyed
/// since it was drawn is nothing.
pub(super) fn picked(world: &World, entity: Option<Entity>) -> Reply {
    match entity.filter(|&entity| world.contains(entity)) {
        Some(entity) => Reply::Picked {
            entity: summary(world, entity),
            found: true,
        },
        None => Reply::Picked {
            entity: EntitySummary {
                identity: String::new(),
                name: String::new(),
                cut: Vec::new(),
            },
            found: false,
        },
    }
}
