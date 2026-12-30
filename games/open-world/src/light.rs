//! How the place is lit by day and at night: its skies and its exposures. Its sun, its moon and its
//! lamps are in its scene files.

use open_world_rules::{ShownWhen, Time};
use slime_color::LinearColor;
use slime_render::Sky;
use slime_world::{Light, Transform, World};

/// The sky of a clear day, in nits.
pub const DAY_SKY: Sky = Sky {
    zenith: LinearColor::rgb(1700.0, 2900.0, 5600.0),
    horizon: LinearColor::rgb(5200.0, 5900.0, 6800.0),
    ground: LinearColor::rgb(2400.0, 2000.0, 1500.0),
    sun: None,
};
/// What the light is multiplied by by day: a white surface facing the sun, which receives about 70 000
/// lux, shows just under white.
pub const DAY_EXPOSURE: f32 = std::f32::consts::PI / 75_000.0;
/// The night sky, in nits: a dark blue, lighter towards the horizon.
pub(crate) const NIGHT_SKY: Sky = Sky {
    zenith: LinearColor::rgb(0.03, 0.045, 0.1),
    horizon: LinearColor::rgb(0.06, 0.075, 0.12),
    ground: LinearColor::rgb(0.006, 0.006, 0.007),
    sun: None,
};
/// What the light is multiplied by at night: what the moon alone lights stays dim and readable, and what
/// is under a lamp is bright.
pub(crate) const NIGHT_EXPOSURE: f32 = 1.0;
/// The bloom's strength.
pub const BLOOM: f32 = 0.04;

/// The sky at `time`, and what the light is multiplied by.
pub(crate) fn sky(time: Time) -> (Sky, f32) {
    match time {
        Time::Night => (NIGHT_SKY, NIGHT_EXPOSURE),
        Time::Day => (DAY_SKY, DAY_EXPOSURE),
    }
}

/// The light of `world` that is in its sky at `time`, the sun or the moon, in a world of its own: what
/// its sky is made ready from before that time comes.
pub(crate) fn sky_light(world: &World, time: Time) -> World {
    let shown = match time {
        Time::Night => ShownWhen::Night,
        Time::Day => ShownWhen::Day,
    };
    let mut alone = World::new();
    for (entity, light) in world.query::<&Light>() {
        if world.get::<ShownWhen>(entity) == Some(&shown)
            && let Some(transform) = world.get::<Transform>(entity)
        {
            let made = alone.spawn();
            alone.insert(made, *transform);
            alone.insert(made, *light);
        }
    }
    alone.update_transforms();
    alone
}
