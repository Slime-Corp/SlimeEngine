//! The station and its electric circuit: the fuse to find, the panel it goes in, the power that it
//! brings back, and what the power feeds, the lamps and the hoist; the time of day, which decides
//! whether lamps burn; the doors.
//!
//! The state is in one place, [`Station`]. What depends on it is said on the entities of the place,
//! by data: which show when ([`ShownWhen`]), which can be used, and what for ([`Use`]). A lamp or
//! another hoist is so a matter of the place's scene file.

use slime_math::{DVec2, DVec3, Quat};
use slime_reflect::Reflect;
use slime_world::{Component, Entity, Hidden, Transform, World};

use crate::ground::{obstacles_below, obstacles_near_but};
use crate::person::{overlaps, person};

/// The state of the station. One entity of the place holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "open_world::Station", check = Station::check)]
pub struct Station {
    /// The time of day.
    pub time: Time,
    /// Whether the main switch of the panel is on: only with the fuse in.
    pub power: bool,
    /// Where the fuse is.
    pub fuse: Fuse,
}

impl Component for Station {}

/// The time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "open_world::Time")]
pub enum Time {
    /// At night, when the lamps burn, given power.
    Night,
    /// By day.
    Day,
}

/// Where the fuse is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "open_world::Fuse")]
pub enum Fuse {
    /// Where it was lost, to be found.
    Lost,
    /// In the person's hand.
    Carried,
    /// In the panel.
    InPanel,
}

impl Station {
    /// Refuses power without a fuse.
    fn check(&self) -> Result<(), String> {
        if self.power && self.fuse != Fuse::InPanel {
            return Err("it has power and no fuse in its panel".to_owned());
        }
        Ok(())
    }
}

/// When its entity shows, with all below it: it is hidden otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "open_world::ShownWhen")]
pub enum ShownWhen {
    /// By day.
    Day,
    /// At night.
    Night,
    /// The station has power.
    PowerOn,
    /// The station has no power.
    PowerOff,
    /// The lamps burn: at night, with power.
    LampsOn,
    /// The lamps are out.
    LampsOff,
    /// The fuse lies where it was lost.
    FuseLost,
    /// The fuse is in the panel.
    FuseInPanel,
}

impl Component for ShownWhen {}

impl ShownWhen {
    /// Whether what holds it shows in the state `station`.
    fn shows(self, station: &Station) -> bool {
        let lamps = station.power && station.time == Time::Night;
        match self {
            Self::Day => station.time == Time::Day,
            Self::Night => station.time == Time::Night,
            Self::PowerOn => station.power,
            Self::PowerOff => !station.power,
            Self::LampsOn => lamps,
            Self::LampsOff => !lamps,
            Self::FuseLost => station.fuse == Fuse::Lost,
            Self::FuseInPanel => station.fuse == Fuse::InPanel,
        }
    }
}

/// What its entity is used for, by a person within reach of its origin, with nothing in between.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "open_world::Use")]
pub enum Use {
    /// The fuse, which is taken.
    Fuse,
    /// The panel, which takes the fuse, then switches the power off and on.
    Panel,
    /// The control of the [`Hoist`] that has the same parent.
    Hoist,
    /// A place to rest until the day, or the night.
    Rest,
    /// The leaf of a door, whose parent is the [`Door`].
    Door,
}

impl Component for Use {}

/// A hoist's hook, which goes up and down with power and stays where it is without. Its height is
/// the hook's own `translation.y`, which each step computes: the scene file marks its `Transform`
/// driven (`slime_world::Driven`).
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "open_world::Hoist", check = Hoist::check)]
pub struct Hoist {
    /// Whether it was told to go up, rather than down.
    pub raised: bool,
    /// How high the hook is, in metres above the hoist's foot.
    #[reflect(unit = "m")]
    pub height: f32,
    /// How low the hook goes, in metres.
    #[reflect(unit = "m")]
    pub lowest: f32,
    /// How high the hook goes, in metres.
    #[reflect(unit = "m")]
    pub highest: f32,
    /// How fast it goes, in metres a second.
    #[reflect(range(min = 0.0), unit = "m/s")]
    pub speed: f32,
}

impl Component for Hoist {}

impl Hoist {
    /// Refuses a height out of its course.
    fn check(&self) -> Result<(), String> {
        if self.lowest <= self.height && self.height <= self.highest {
            return Ok(());
        }
        Err(format!(
            "its height {} is not between {} and {}",
            self.height, self.lowest, self.highest
        ))
    }
}

/// A cable of a hoist, whose entity stands where the cable is fixed, above the hook of the
/// [`Hoist`] that has the same parent. Its mesh hangs a metre down from its origin, and each step
/// stretches it to the hook: the scene file marks its `Transform` driven.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "open_world::Cable")]
pub struct Cable;

impl Component for Cable {}

/// A door that turns about its hinge, which is its entity's origin: its leaf hangs from the entity.
/// Its angle is the entity's own rotation, which each step computes: the scene file marks its
/// `Transform` driven.
#[derive(Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(name = "open_world::Door")]
pub struct Door {
    /// Whether it was told to open, rather than to close.
    pub open: bool,
    /// How far it is turned, in radians about the vertical: 0 when it is closed.
    #[reflect(unit = "rad")]
    pub turned: f32,
    /// How far it turns to open, in radians. Its sign is set as it opens, by `opens`.
    #[reflect(unit = "rad")]
    pub swing: f32,
    /// To which side it opens.
    pub opens: Opens,
}

/// To which side a [`Door`] opens. A save keeps the angle of a door, never this, which is the
/// place's to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(name = "open_world::Opens")]
pub enum Opens {
    /// Away from whoever opens it.
    Away,
    /// By a positive angle alone: on the other side, its leaf would bar the way. Whoever stands
    /// where it opens makes room for it.
    Positive,
    /// By a negative angle alone.
    Negative,
}

impl Component for Door {}

/// How fast a door turns, in radians a second.
const DOOR_TURN: f32 = 2.8;
/// How much higher or lower than the person's feet a thing within reach may stand, in metres: less
/// than a storey.
const REACH_HEIGHT: f64 = 1.6;
/// The height at which nothing may stand between a person and what they use, in metres above their
/// feet: over a counter, not through a wall.
const HAND: f64 = 1.3;

/// What using a thing does now, or why it does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Takes the fuse.
    TakeFuse,
    /// The panel has no fuse, nor has the person: nothing.
    FuseMissing,
    /// Puts the fuse in the panel, and the power on.
    PutFuse,
    /// Switches the power on.
    SwitchOn,
    /// Switches the power off.
    SwitchOff,
    /// Sends the hook up.
    Raise,
    /// Sends the hook down.
    Lower,
    /// The hoist has no power: nothing.
    HoistDead,
    /// Rests until the morning.
    RestUntilDay,
    /// Rests until the night.
    RestUntilNight,
    /// Opens the door.
    OpenDoor,
    /// Closes the door.
    CloseDoor,
}

/// The station of `world`, and the entity that holds it.
pub fn station(world: &World) -> Option<(Entity, Station)> {
    let (entity, station) = world.query::<&Station>().next()?;
    Some((entity, *station))
}

/// What the person of `world` uses if the player asks now, and what that does: the nearest thing
/// within their reach, measured on the ground, on their storey and with nothing in between.
pub fn within_reach(world: &World) -> Option<(Entity, Act)> {
    let (body, person) = person(world)?;
    let (_, station) = station(world)?;
    let from = world.global_transform(body)?.translation;
    let mut near: Vec<(f64, Entity, Act)> = world
        .query::<&Use>()
        .filter_map(|(entity, usable)| {
            let away = world.global_transform(entity)?.translation - from;
            let distance = DVec2::new(away.x, away.z).length();
            let within = distance <= f64::from(person.reach) && away.y.abs() <= REACH_HEIGHT;
            if !within || world.is_hidden(entity) {
                return None;
            }
            Some((distance, entity, act(world, &station, entity, *usable)?))
        })
        .collect();
    // The same distance twice: the first identity, whatever order the world gives them in.
    near.sort_by(|(a, first, _), (b, second, _)| {
        a.total_cmp(b).then_with(|| {
            world
                .persistent_id(*first)
                .cmp(&world.persistent_id(*second))
        })
    });
    near.into_iter()
        .find(|&(_, entity, _)| in_sight(world, from, entity))
        .map(|(_, entity, act)| (entity, act))
}

/// Whether nothing stands between the hand of a person whose feet are at `feet` and `thing`, which
/// is not in its own way.
fn in_sight(world: &World, feet: DVec3, thing: Entity) -> bool {
    /// The steps at which the line is asked, in metres.
    const SAMPLE: f64 = 0.05;
    let Some(to) = world.global_transform(thing).map(|at| at.translation) else {
        return false;
    };
    let hand = feet + DVec3::Y * HAND;
    let away = DVec3::new(to.x - hand.x, 0.0, to.z - hand.z);
    let samples = (away.length() / SAMPLE) as u32;
    let obstacles = obstacles_near_but(world, DVec2::new(feet.x, feet.z), away.length(), thing);
    // The last stops short of the thing, which may be fixed to a wall.
    (1..samples).all(|sample| {
        let at = hand + away * (f64::from(sample) / f64::from(samples));
        !obstacles.iter().any(|obstacle| obstacle.holds(at, 0.0))
    })
}

/// What using `entity`, for what `usable` says, does in the state `station`.
fn act(world: &World, station: &Station, entity: Entity, usable: Use) -> Option<Act> {
    Some(match usable {
        Use::Fuse if station.fuse == Fuse::Lost => Act::TakeFuse,
        Use::Fuse => return None,
        Use::Panel => match (station.fuse, station.power) {
            (Fuse::Lost, _) => Act::FuseMissing,
            (Fuse::Carried, _) => Act::PutFuse,
            (Fuse::InPanel, false) => Act::SwitchOn,
            (Fuse::InPanel, true) => Act::SwitchOff,
        },
        Use::Hoist => {
            let hoist = beside::<Hoist>(world, entity)?;
            match (station.power, world.get::<Hoist>(hoist)?.raised) {
                (false, _) => Act::HoistDead,
                (true, false) => Act::Raise,
                (true, true) => Act::Lower,
            }
        }
        Use::Rest => match station.time {
            Time::Night => Act::RestUntilDay,
            Time::Day => Act::RestUntilNight,
        },
        Use::Door => match world.get::<Door>(world.parent(entity)?)?.open {
            true => Act::CloseDoor,
            false => Act::OpenDoor,
        },
    })
}

/// The entity that holds a `T` under the same parent as `entity`, which has one.
fn beside<T: Component>(world: &World, entity: Entity) -> Option<Entity> {
    let parent = world.parent(entity)?;
    world
        .children(parent)
        .find(|&child| world.get::<T>(child).is_some())
}

/// Does what the person of `world` can do within their reach, and gives it.
pub(crate) fn use_within_reach(world: &mut World) -> Option<Act> {
    let (entity, act) = within_reach(world)?;
    let (holder, mut after) = station(world)?;
    match act {
        Act::FuseMissing | Act::HoistDead => {}
        Act::TakeFuse => after.fuse = Fuse::Carried,
        Act::PutFuse => (after.fuse, after.power) = (Fuse::InPanel, true),
        Act::SwitchOn => after.power = true,
        Act::SwitchOff => after.power = false,
        Act::RestUntilDay => after.time = Time::Day,
        Act::RestUntilNight => after.time = Time::Night,
        Act::Raise | Act::Lower => {
            if let Some(hoist) = beside::<Hoist>(world, entity)
                && let Some(mut hoist) = world.get_mut::<Hoist>(hoist)
            {
                hoist.raised = act == Act::Raise;
            }
        }
        Act::OpenDoor | Act::CloseDoor => {
            let away = world
                .parent(entity)
                .and_then(|door| Some((door, side_of_person(world, door)?)));
            if let Some((door, side)) = away
                && let Some(mut door) = world.get_mut::<Door>(door)
            {
                door.open = act == Act::OpenDoor;
                // From closed only: one stopped half-way opens again as it did.
                if door.open && door.turned == 0.0 {
                    let to = match door.opens {
                        Opens::Away => -side,
                        Opens::Positive => 1.0,
                        Opens::Negative => -1.0,
                    };
                    door.swing = door.swing.abs() * to;
                }
            }
        }
    }
    set(world, holder, after);
    Some(act)
}

/// Sets the time of day of the station of `world`.
pub(crate) fn set_time(world: &mut World, time: Time) {
    if let Some((entity, station)) = station(world) {
        set(world, entity, Station { time, ..station });
    }
}

fn set(world: &mut World, entity: Entity, after: Station) {
    if let Some(mut station) = world.get_mut::<Station>(entity) {
        station.set_if_differs(after);
    }
}

/// Moves the hoists of `world` for a step of `seconds`, while the station has power. What hangs
/// does not come down on the person: it waits above them.
pub(crate) fn hoist(world: &mut World, seconds: f32) {
    if !station(world).is_some_and(|(_, station)| station.power) {
        return;
    }
    let hoists: Vec<(Entity, Hoist)> = world
        .query::<&Hoist>()
        .map(|(entity, hoist)| (entity, *hoist))
        .collect();
    for (entity, hoist) in hoists {
        let to = if hoist.raised {
            hoist.highest
        } else {
            hoist.lowest
        };
        let most = hoist.speed * seconds;
        let height = hoist.height + (to - hoist.height).clamp(-most, most);
        if height == hoist.height || height < hoist.height && lands_on_person(world, entity, most) {
            continue;
        }
        if let Some(mut held) = world.get_mut::<Hoist>(entity) {
            held.height = height;
        }
    }
}

/// Which way `door` turns to come to the person: 1 when its angle grows, −1 when it shrinks.
fn side_of_person(world: &World, door: Entity) -> Option<f32> {
    let (body, _) = person(world)?;
    let hinge = world.global_transform(door)?;
    let leaf = world
        .children(door)
        .find_map(|leaf| world.global_transform(leaf))?;
    let leaf = leaf.translation - hinge.translation;
    let away = world.global_transform(body)?.translation - hinge.translation;
    // The way the leaf goes when its angle grows, about the vertical.
    let grows = leaf.z * away.x - leaf.x * away.z;
    Some(if grows >= 0.0 { 1.0 } else { -1.0 })
}

/// Turns the doors of `world` for a step of `seconds`. A door does not push the person: it waits
/// for them to leave its way.
pub(crate) fn turn_doors(world: &mut World, seconds: f32) {
    let doors: Vec<(Entity, Door)> = world
        .query::<&Door>()
        .map(|(entity, door)| (entity, *door))
        .collect();
    for (entity, door) in doors {
        let to = if door.open { door.swing } else { 0.0 };
        let most = DOOR_TURN * seconds;
        let turned = door.turned + (to - door.turned).clamp(-most, most);
        if turned == door.turned || reaches_person(world, entity, turned - door.turned) {
            continue;
        }
        if let Some(mut held) = world.get_mut::<Door>(entity) {
            held.turned = turned;
        }
    }
}

/// Whether the leaf of `door` meets the person once turned by `by` radians more.
fn reaches_person(world: &World, door: Entity, by: f32) -> bool {
    let (Some((body, person)), Some(hinge)) = (person(world), world.global_transform(door)) else {
        return false;
    };
    let Some(at) = world.global_transform(body).map(|at| at.translation) else {
        return false;
    };
    if side_of_person(world, door).is_some_and(|side| side * by <= 0.0) {
        return false;
    }
    // The leaf turned is the person turned the other way about the hinge.
    let away = Quat::from_rotation_y(-by).as_dquat() * (at - hinge.translation);
    let at = hinge.translation + away;
    let leaf = obstacles_below(world, door);
    overlaps(&person, DVec2::new(at.x, at.z), at.y, &leaf).is_some()
}

/// Whether what hangs from `hoist` meets the person once it is `down` metres lower.
fn lands_on_person(world: &World, hoist: Entity, down: f32) -> bool {
    let Some((body, person)) = person(world) else {
        return false;
    };
    let Some(at) = world.global_transform(body).map(|at| at.translation) else {
        return false;
    };
    let hanging = obstacles_below(world, hoist);
    overlaps(
        &person,
        DVec2::new(at.x, at.z),
        at.y + f64::from(down),
        &hanging,
    )
    .is_some()
}

/// Puts everything of `world` where its state says: what shows and what is hidden, the hooks at
/// their height and their cables down to them, the doors at their angle. Each step ends with it, and
/// so does what changes the world between two steps.
pub(crate) fn settle(world: &mut World) {
    let Some((_, station)) = station(world) else {
        return;
    };
    let changed: Vec<(Entity, bool)> = world
        .query::<&ShownWhen>()
        .map(|(entity, when)| (entity, when.shows(&station)))
        .filter(|&(entity, shows)| shows == world.get::<Hidden>(entity).is_some())
        .collect();
    for (entity, shows) in changed {
        if shows {
            world.remove::<Hidden>(entity);
        } else {
            world.insert(entity, Hidden);
        }
    }
    let hooks: Vec<(Entity, f64)> = world
        .query::<&Hoist>()
        .map(|(entity, hoist)| (entity, f64::from(hoist.height)))
        .collect();
    for (hook, height) in hooks {
        place(world, hook, |transform| transform.translation.y = height);
        if let Some(cable) = beside::<Cable>(world, hook) {
            place(world, cable, |transform| {
                transform.stretch.y = (transform.translation.y - height).max(0.0) as f32;
            });
        }
    }
    let doors: Vec<(Entity, f32)> = world
        .query::<&Door>()
        .map(|(entity, door)| (entity, door.turned))
        .collect();
    for (door, turned) in doors {
        place(world, door, |transform| {
            transform.rotation = Quat::from_rotation_y(turned);
        });
    }
}

/// Changes the transform of `entity` with `change`, written only if that changed it.
fn place(world: &mut World, entity: Entity, change: impl FnOnce(&mut Transform)) {
    if let Some(mut held) = world.get_mut::<Transform>(entity) {
        let mut after = *held;
        change(&mut after);
        held.set_if_differs(after);
    }
}

#[cfg(test)]
mod tests {
    use slime_math::DVec3;
    use slime_world::Name;

    use super::*;
    use crate::ground::Collider;
    use crate::person::Person;

    const WALKER: Person = Person {
        speed: 3.0,
        radius: 0.3,
        height: 1.8,
        reach: 1.0,
    };

    /// A station in the state given, a person at the origin, and a thing used for `usable` beside them,
    /// under a parent of its own.
    fn at(usable: Use, time: Time, fuse: Fuse, power: bool) -> (World, Entity) {
        let mut world = World::new();
        crate::place::register(&mut world);
        let station = world.spawn();
        world.insert(station, Station { time, power, fuse });
        let person = world.spawn();
        world.insert(person, Transform::IDENTITY);
        world.insert(person, WALKER);
        let parent = world.spawn();
        world.insert(parent, Transform::IDENTITY);
        let thing = below(&mut world, parent, DVec3::new(0.8, 0.0, 0.0));
        world.insert(thing, usable);
        world.update_transforms();
        (world, parent)
    }

    fn below(world: &mut World, parent: Entity, at: DVec3) -> Entity {
        let entity = world.spawn();
        world.insert(entity, Transform::from_translation(at));
        world.set_parent(entity, Some(parent)).expect("a parent");
        entity
    }

    #[test]
    fn each_thing_does_what_the_state_of_the_station_allows() {
        use Fuse::{Carried, InPanel, Lost};
        use Time::{Day, Night};
        for (usable, time, fuse, power, act, after) in [
            (
                Use::Fuse,
                Night,
                Lost,
                false,
                Some(Act::TakeFuse),
                (Night, Carried, false),
            ),
            (
                Use::Fuse,
                Night,
                InPanel,
                true,
                None,
                (Night, InPanel, true),
            ),
            (
                Use::Panel,
                Night,
                Lost,
                false,
                Some(Act::FuseMissing),
                (Night, Lost, false),
            ),
            (
                Use::Panel,
                Night,
                Carried,
                false,
                Some(Act::PutFuse),
                (Night, InPanel, true),
            ),
            (
                Use::Panel,
                Day,
                InPanel,
                true,
                Some(Act::SwitchOff),
                (Day, InPanel, false),
            ),
            (
                Use::Panel,
                Day,
                InPanel,
                false,
                Some(Act::SwitchOn),
                (Day, InPanel, true),
            ),
            (
                Use::Rest,
                Night,
                Lost,
                false,
                Some(Act::RestUntilDay),
                (Day, Lost, false),
            ),
            (
                Use::Rest,
                Day,
                Lost,
                false,
                Some(Act::RestUntilNight),
                (Night, Lost, false),
            ),
        ] {
            let (mut world, _) = at(usable, time, fuse, power);
            assert_eq!(
                use_within_reach(&mut world),
                act,
                "{usable:?} {fuse:?} {power}"
            );
            let (_, station) = station(&world).expect("a station");
            assert_eq!(
                (station.time, station.fuse, station.power),
                after,
                "{usable:?} {fuse:?}"
            );
        }
    }

    #[test]
    fn the_nearest_thing_in_sight_and_within_reach_is_used() {
        let (mut world, parent) = at(Use::Rest, Time::Night, Fuse::Lost, false);
        let act = |world: &World| within_reach(world).map(|(_, act)| act);
        let nearer = below(&mut world, parent, DVec3::new(0.0, 0.0, 0.5));
        world.insert(nearer, Use::Panel);
        world.update_transforms();
        assert_eq!(act(&world), Some(Act::FuseMissing));
        world.insert(nearer, Hidden);
        assert_eq!(act(&world), Some(Act::RestUntilDay));
        let mut person = world.get_mut::<Transform>(person(&world).expect("a person").0);
        person.as_mut().expect("a place").translation.x = -1.0;
        world.update_transforms();
        assert_eq!(act(&world), None, "out of reach");
    }

    #[test]
    fn a_thing_behind_a_wall_or_on_another_storey_is_out_of_reach() {
        let (mut world, parent) = at(Use::Panel, Time::Night, Fuse::Lost, false);
        assert!(within_reach(&world).is_some());
        let wall = below(&mut world, parent, DVec3::new(0.5, 0.0, 0.0));
        let is_high = |height| Collider::Box {
            half_x: 0.05,
            half_z: 2.0,
            height,
        };
        world.insert(wall, is_high(3.0));
        world.update_transforms();
        assert_eq!(within_reach(&world), None, "through a wall");
        world.insert(wall, is_high(1.0));
        assert!(within_reach(&world).is_some(), "over a counter");
        let mut feet = world.get_mut::<Transform>(person(&world).expect("a person").0);
        feet.as_mut().expect("a place").translation.y = 2.8;
        world.update_transforms();
        assert_eq!(within_reach(&world), None, "from the storey above");
    }

    /// A closed door ahead of the person, its hinge half a metre to their left, along x.
    fn door_ahead() -> (World, Entity) {
        let (mut world, _) = at(Use::Rest, Time::Day, Fuse::Lost, false);
        let frame = world.spawn();
        world.insert(frame, Transform::IDENTITY);
        let door = below(&mut world, frame, DVec3::new(-0.5, 0.0, -0.6));
        let closed = Door {
            open: false,
            turned: 0.0,
            swing: 1.6,
            opens: Opens::Away,
        };
        world.insert(door, closed);
        let leaf = below(&mut world, door, DVec3::new(0.5, 0.0, 0.0));
        world.insert(leaf, Use::Door);
        let leaf_is = Collider::Box {
            half_x: 0.5,
            half_z: 0.03,
            height: 2.1,
        };
        world.insert(leaf, leaf_is);
        world.update_transforms();
        (world, door)
    }

    fn turn(world: &mut World, steps: u32) {
        for _ in 0..steps {
            turn_doors(world, 1.0 / 60.0);
            settle(world);
            world.update_transforms();
        }
    }

    fn stand(world: &mut World, x: f64, z: f64) {
        let person = person(world).expect("a person").0;
        world.insert(person, Transform::from_translation(DVec3::new(x, 0.0, z)));
        world.update_transforms();
    }

    #[test]
    fn a_door_opens_away_from_the_person_and_closes_once_they_left_its_way() {
        for (side, swing) in [(1.0, 1.6), (-1.0, -1.6)] {
            let (mut world, door) = door_ahead();
            stand(&mut world, 0.0, -0.6 + 0.6 * side);
            let turned = |world: &World| world.get::<Door>(door).expect("a door").turned;
            assert_eq!(use_within_reach(&mut world), Some(Act::OpenDoor));
            turn(&mut world, 60);
            assert_eq!(turned(&world), swing);
            // In the doorway, they hold it open.
            stand(&mut world, 0.0, -0.6);
            assert_eq!(use_within_reach(&mut world), Some(Act::CloseDoor));
            turn(&mut world, 60);
            let held = turned(&world);
            assert!(held.abs() > 0.3 && held.abs() < 1.6, "{held}");
            stand(&mut world, 0.0, -0.6 + 0.7 * side);
            turn(&mut world, 60);
            assert_eq!(turned(&world), 0.0);
        }
    }

    #[test]
    fn a_door_that_opens_to_one_side_does_from_both_and_waits_for_the_person_in_its_way() {
        for side in [1.0, -1.0] {
            for (opens, to) in [(Opens::Positive, 1.0), (Opens::Negative, -1.0)] {
                let (mut world, door) = door_ahead();
                // A save may hold the other side, from before the door opened to one alone.
                let mut hinge = world.get_mut::<Door>(door).expect("a door");
                (hinge.opens, hinge.swing) = (opens, -1.6 * to);
                stand(&mut world, 0.0, -0.6 + 0.6 * side);
                let turned = |world: &World| world.get::<Door>(door).expect("a door").turned;
                assert_eq!(use_within_reach(&mut world), Some(Act::OpenDoor));
                turn(&mut world, 60);
                let whole = turned(&world) == 1.6 * to;
                assert_eq!(whole, side as f32 == to, "{}", turned(&world));
                stand(&mut world, 0.0, -0.6 + 1.5 * side);
                turn(&mut world, 60);
                assert_eq!(turned(&world), 1.6 * to);
            }
        }
    }

    /// A hoist whose load is a metre above the person's feet, told to go down.
    fn hoist_above_the_person(power: bool) -> (World, Entity) {
        let fuse = Fuse::InPanel;
        let (mut world, parent) = at(Use::Hoist, Time::Day, fuse, power);
        let hook = below(&mut world, parent, DVec3::ZERO);
        let hoist = Hoist {
            raised: true,
            height: 3.0,
            lowest: 0.0,
            highest: 4.0,
            speed: 6.0,
        };
        world.insert(hook, hoist);
        let load = below(&mut world, hook, DVec3::ZERO);
        let load_is = Collider::Box {
            half_x: 0.5,
            half_z: 0.5,
            height: 1.0,
        };
        world.insert(load, load_is);
        world.insert(load, Name("load".to_owned()));
        let cable = below(&mut world, parent, DVec3::new(0.0, 5.0, 0.0));
        world.insert(cable, Cable);
        world.update_transforms();
        settle(&mut world);
        (world, hook)
    }

    fn run(world: &mut World, steps: u32) {
        for _ in 0..steps {
            hoist(world, 1.0 / 60.0);
            settle(world);
            world.update_transforms();
        }
    }

    #[test]
    fn the_hoist_goes_up_and_down_with_power_and_its_load_waits_above_a_person() {
        let (mut world, hook) = hoist_above_the_person(true);
        let height = |world: &World| world.get::<Hoist>(hook).expect("a hoist").height;
        run(&mut world, 60);
        assert_eq!(height(&world), 4.0);
        assert_eq!(use_within_reach(&mut world), Some(Act::Lower));
        run(&mut world, 60);
        let waits = height(&world);
        assert!(
            (WALKER.height..WALKER.height + 0.2).contains(&waits),
            "{waits}"
        );
        let cable = world.query::<&Cable>().next().expect("a cable").0;
        let cable = world.get::<Transform>(cable).expect("a place");
        assert!((5.0 - cable.stretch.y - waits).abs() < 1e-5);
        // The person gone, it comes down.
        let person = person(&world).expect("a person").0;
        let mut place = world.get_mut::<Transform>(person).expect("a place");
        place.translation.x = 5.0;
        world.update_transforms();
        run(&mut world, 60);
        assert_eq!(height(&world), 0.0);
    }

    #[test]
    fn a_hoist_without_power_stays_where_it_is() {
        let (mut world, hook) = hoist_above_the_person(false);
        assert_eq!(use_within_reach(&mut world), Some(Act::HoistDead));
        run(&mut world, 60);
        assert_eq!(world.get::<Hoist>(hook).expect("a hoist").height, 3.0);
    }

    #[test]
    fn power_without_a_fuse_is_refused() {
        let (mut world, _) = at(Use::Panel, Time::Night, Fuse::Lost, false);
        let (entity, _) = station(&world).expect("a station");
        let power = "power".parse().expect("a path");
        let value = slime_reflect::Value::Bool(true);
        assert!(
            world
                .set_property(entity, &Station::type_name(), &power, value)
                .is_err()
        );
    }
}
