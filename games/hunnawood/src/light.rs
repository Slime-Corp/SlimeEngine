//! How the game lights its zone, on an overcast day and at night: the skies, the exposures, and what
//! moves at each image on game time. The campfire flickers, its flames, its embers and its light
//! together, and the key glows in pulses at night: their materials' values change
//! ([`Glow::at`]), and the fire's light in the frame that is drawn ([`flicker_the_fire`]), never in
//! the world.

use std::f64::consts::TAU;

use slime_assets::{AssetId, AssetKind, CookedAssets};
use slime_color::LinearColor;
use slime_math::Vec3;
use slime_presentation::Drawing;
use slime_render::{MaterialValues, RenderError, Sky};
use slime_world::{Entity, Light, Transform, World};

use crate::zone::{Flickers, TimeOfDay};

/// An overcast sky, in nits: grey, brighter overhead than at the horizon, which lights the ground
/// with about 5 000 lux; the sun shows no disc through the clouds. The ground below the horizon is
/// dark soil of albedo about 0.12, lit by the sun and the sky: 0.12 × (9 000 + 5 000) / π ≈ 530.
pub const OVERCAST: Sky = Sky {
    zenith: LinearColor::rgb(2000.0, 2100.0, 2300.0),
    horizon: LinearColor::rgb(1500.0, 1550.0, 1600.0),
    ground: LinearColor::rgb(540.0, 530.0, 500.0),
    sun: None,
};
/// What the scene's light is multiplied by by day: a white matte surface facing the sun, which
/// receives about 17 000 lux from it and the sky, shows at about 0.7, the light of a grey day.
pub const DAY_EXPOSURE: f32 = std::f32::consts::PI / 25_000.0;
/// The night sky, in nits: a dark blue, lighter towards the horizon, around the moon's disc, which
/// the zone's moon gives; the ground below the horizon nearly black.
pub(crate) const NIGHT_SKY: Sky = Sky {
    zenith: LinearColor::rgb(0.03, 0.045, 0.1),
    horizon: LinearColor::rgb(0.06, 0.075, 0.12),
    ground: LinearColor::rgb(0.006, 0.006, 0.007),
    sun: None,
};
/// What the scene's light is multiplied by at night: a white matte surface 2 m below a lantern,
/// which receives about 35 lux, shows at about 3, bright under its light, while what the moon's
/// 0.8 lux alone light stays dim but readable.
pub(crate) const NIGHT_EXPOSURE: f32 = 0.3;
/// The bloom's strength, as in the engine's samples.
pub const BLOOM: f32 = 0.04;
/// The names of the zone's materials that change: the campfire's flames and embers, which
/// flicker, and the key's brass, which pulses at night (`games/hunnawood/zone/props.py`).
const FLAMES: &str = "flames";
const EMBERS: &str = "embers";
const KEY: &str = "brass";
/// The waves whose sum makes the fire flicker: each a frequency in hertz, an amplitude and a phase
/// in turns. In thousandths of a hertz, their frequencies have no common divisor but 1, so that
/// the flicker repeats only every 1 000 seconds; their amplitudes add to at most a quarter of the
/// fire's light.
const FLICKER: [(f64, f64, f64); 4] = [
    (1.303, 0.10, 0.0),
    (2.917, 0.07, 0.17),
    (6.131, 0.05, 0.42),
    (11.719, 0.03, 0.71),
];
/// The seconds between two pulses of the key's glow, and how many times its glow its brightest
/// pulse reaches.
const KEY_PULSE_PERIOD: f64 = 2.0;
const KEY_PULSE_PEAK: f64 = 5.0;

/// What the fire's light and glow are multiplied by `seconds` after the start: from 0.75 to 1.25.
fn flicker(seconds: f64) -> f32 {
    // The part of a turn first, so that a run of hours keeps the waves smooth in f64's precision.
    let waves: f64 = FLICKER
        .iter()
        .map(|&(frequency, amplitude, phase)| {
            amplitude * (TAU * (seconds * frequency + phase).fract()).sin()
        })
        .sum();
    (1.0 + waves) as f32
}

/// What the key's glow is multiplied by `seconds` after the start, at night: a smooth pulse every
/// [`KEY_PULSE_PERIOD`], from 1 between pulses to [`KEY_PULSE_PEAK`] at their height.
fn key_pulse(seconds: f64) -> f32 {
    let rise = 0.5 - 0.5 * (TAU * (seconds / KEY_PULSE_PERIOD).fract()).cos();
    // Cubed, so that the glow rises late and falls early: the key rests dim between pulses.
    (1.0 + (KEY_PULSE_PEAK - 1.0) * rise.powi(3)) as f32
}

/// Makes the lights of a frame of `world` whose entities flicker ([`Flickers`]) shine as they do
/// `seconds` of game time after the start: around the intensity the zone gave them, by the fire's
/// flicker. The world's lights stay as the zone gave them.
pub(crate) fn flicker_the_fire(
    world: &World,
    lights: &mut [(Entity, slime_render::Light)],
    seconds: f64,
) {
    let times = flicker(seconds);
    for (entity, light) in lights {
        if let (Some(flickers), slime_render::Light::Point(point)) =
            (world.get::<Flickers>(*entity), light)
        {
            point.intensity = flickers.intensity * times;
        }
    }
}

/// A material that changes at each frame: its asset ID, and the strength of its emission
/// as it was cooked.
struct Glowing {
    id: AssetId,
    emissive_strength: f32,
}

impl Glowing {
    /// The material of `assets` named `name`, the first by ID when several are; a warning when none
    /// is, since the zone then looks as it was made.
    fn find(assets: &CookedAssets, name: &str) -> Option<Self> {
        let found = assets
            .manifest()
            .iter()
            .filter(|(_, entry)| entry.kind == AssetKind::MATERIAL)
            .find_map(|(id, _)| {
                let material = assets.material(id).ok()?;
                (material.name == name).then_some(Self {
                    id,
                    emissive_strength: material.emissive_strength,
                })
            });
        if found.is_none() {
            tracing::warn!("the cooked data has no material `{name}`: it does not change");
        }
        found
    }

    /// Draws it from now on with its emission's strength `times` as strong as it was cooked, once
    /// it is loaded.
    fn glow(&self, drawing: &Drawing, times: f32) -> Result<(), RenderError> {
        let Some(material) = drawing.cache().material(self.id) else {
            return Ok(());
        };
        material.set_values(
            drawing.gpu(),
            MaterialValues {
                emissive_strength: self.emissive_strength * times,
                ..material.values()
            },
        )
    }
}

/// The materials that glow: the campfire's flames and embers, and the key's brass.
#[derive(Default)]
pub(crate) struct Glow {
    flames: Option<Glowing>,
    embers: Option<Glowing>,
    key: Option<Glowing>,
}

impl Glow {
    /// The materials of `assets` that glow, by their names.
    pub(crate) fn find(assets: &CookedAssets) -> Self {
        Self {
            flames: Glowing::find(assets, FLAMES),
            embers: Glowing::find(assets, EMBERS),
            key: Glowing::find(assets, KEY),
        }
    }

    /// Makes them glow from now on as they do `seconds` of game time after the start, by day or at
    /// `night`: the flames flicker with the fire's light, and the key pulses at night.
    ///
    /// # Errors
    ///
    /// As [`Material::set_values`](slime_render::Material::set_values).
    pub(crate) fn at(
        &self,
        drawing: &Drawing,
        night: bool,
        seconds: f64,
    ) -> Result<(), RenderError> {
        let flicker = flicker(seconds);
        // The embers glow steadier than the flames, with the same flicker.
        let embers = 1.0 + (flicker - 1.0) / 2.0;
        let key = if night { key_pulse(seconds) } else { 1.0 };
        for (glowing, times) in [
            (&self.flames, flicker),
            (&self.embers, embers),
            (&self.key, key),
        ] {
            if let Some(glowing) = glowing {
                glowing.glow(drawing, times)?;
            }
        }
        Ok(())
    }
}

/// A world that holds only the lights of `world` that shine at night, or by day, as `night` says,
/// where they stand: a frame of it computes the sky of that time of day, around the moon at night,
/// as a frame of `world` at that time would.
pub(crate) fn lights_at(world: &World, night: bool) -> World {
    let time = if night {
        TimeOfDay::Night
    } else {
        TimeOfDay::Day
    };
    let mut lights = World::new();
    for (entity, light) in world.query::<&Light>() {
        if world
            .get::<TimeOfDay>(entity)
            .is_some_and(|shines| *shines != time)
        {
            continue;
        }
        let Some(at) = world.global_transform(entity) else {
            continue;
        };
        let copy = lights.spawn();
        lights.insert(
            copy,
            Transform {
                translation: at.translation,
                rotation: at.rotation,
                scale: at.scale,
                stretch: Vec3::ONE,
            },
        );
        lights.insert(copy, *light);
    }
    lights
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::TimeOfDay;
    use crate::zone::cooked::{game, zone};

    /// The values of `wave` over two minutes, at 600 frames a second.
    fn sampled(wave: fn(f64) -> f32) -> Vec<f32> {
        (0..72_000)
            .map(|frame| wave(frame as f64 / 600.0))
            .collect()
    }

    #[test]
    fn the_fire_flickers_around_its_light_without_going_out() {
        let values = sampled(flicker);
        let (low, high) = values.iter().fold((f32::MAX, f32::MIN), |(low, high), &v| {
            (low.min(v), high.max(v))
        });
        assert!((0.75..0.85).contains(&low), "{low}");
        assert!((1.15..=1.25).contains(&high), "{high}");
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        assert!((mean - 1.0).abs() < 0.01, "{mean}");
        // Without jumps: at 600 frames a second, its waves change it by less than 0.011 a frame.
        let steepest = values
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f32::max);
        assert!(steepest < 0.011, "{steepest}");
        // As smooth after a day of play.
        let day = 86_400.0;
        assert!((flicker(day + 1.0 / 600.0) - flicker(day)).abs() < 0.011);
    }

    #[test]
    fn the_key_pulses_once_a_period_and_rests_dim_between_pulses() {
        assert_eq!(key_pulse(0.0), 1.0);
        let peak = key_pulse(KEY_PULSE_PERIOD / 2.0);
        assert!((peak - KEY_PULSE_PEAK as f32).abs() < 1e-5, "{peak}");
        assert_eq!(key_pulse(KEY_PULSE_PERIOD * 3.5), peak);
        // Dim, within a tenth of the peak's rise, for nearly half of each period.
        let values = sampled(key_pulse);
        let dim = values
            .iter()
            .filter(|&&v| v < 1.0 + 0.1 * (KEY_PULSE_PEAK as f32 - 1.0))
            .count() as f32
            / values.len() as f32;
        assert!((0.45..0.5).contains(&dim), "{dim}");
    }

    #[test]
    fn only_the_lights_that_flicker_change_with_the_fire() {
        let mut world = World::new();
        let steady = world.spawn();
        let fire = world.spawn();
        let point = Light::Point {
            color: LinearColor::WHITE,
            intensity: 10.0,
            range: None,
        };
        world.insert(steady, point);
        world.insert(fire, point);
        world.insert(fire, Flickers { intensity: 20.0 });
        let drawn = |intensity| {
            slime_render::Light::Point(slime_render::PointLight {
                position: slime_math::DVec3::ZERO,
                color: LinearColor::WHITE,
                intensity,
                range: None,
            })
        };
        let mut lights = [(steady, drawn(10.0)), (fire, drawn(10.0))];
        let seconds = 0.4;
        flicker_the_fire(&world, &mut lights, seconds);
        assert_eq!(
            lights,
            [
                (steady, drawn(10.0)),
                (fire, drawn(20.0 * flicker(seconds)))
            ]
        );
        assert_eq!(
            world.get::<Light>(fire),
            Some(&point),
            "the world's light stays"
        );
    }

    #[test]
    #[ignore = "needs the cooked zone (scripts/check.sh runs it)"]
    fn the_cooked_zone_has_the_fires_light_and_the_materials_that_glow() {
        let (assets, _) = zone();
        let (world, _) = game();
        let fires: Vec<_> = world.query::<(&Flickers, &Light, &TimeOfDay)>().collect();
        let [(_, (flickers, light, time))] = fires[..] else {
            panic!(
                "{} lights flicker, where the campfire's should",
                fires.len()
            );
        };
        assert_eq!(*time, TimeOfDay::Night);
        assert!(
            matches!(light, Light::Point { intensity, .. } if *intensity == flickers.intensity),
            "{light:?}"
        );
        let glow = Glow::find(&assets);
        for (name, glowing) in [
            (FLAMES, glow.flames),
            (EMBERS, glow.embers),
            (KEY, glow.key),
        ] {
            assert!(glowing.is_some(), "no material `{name}`");
        }
    }
}
