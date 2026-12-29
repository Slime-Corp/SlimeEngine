//! Lights: what lights the surfaces of a scene, in the units of glTF's `KHR_lights_punctual`
//! (ADR-0037).

use std::f32::consts::FRAC_PI_4;

use slime_assets::{LightKind, SceneLight};
use slime_color::LinearColor;
use slime_math::{DVec3, Vec3};

use crate::bytes::{push_f32s, push_u32s};

/// The most lights [`Renderer::render`](crate::Renderer::render) draws: it draws the first ones of
/// a [`Scene`](crate::Scene) that has more and leaves the others out, logging a warning the first
/// time a renderer meets such a scene. Every fragment of the scene pass evaluates every light it
/// draws (ADR-0037).
pub const MAX_LIGHTS: usize = 16;

/// The size of one light's values, as `Light` in `shader.wgsl` lays them out: four 16-byte rows.
pub(crate) const LIGHT_VALUES_SIZE: usize = 64;
/// The tile index of a light that has no tile of the spot lights' shadow atlas (`NO_TILE` in
/// `shader.wgsl`).
pub(crate) const NO_TILE: u32 = u32::MAX;

/// The most light that one light, or the sun's disc, gives a point, before the surface reflects it
/// and the exposure: 10³⁰, far beyond any light in physical units, the sun's 10⁵ lux or its disc's
/// 1.5 × 10⁹ nits, and low enough that the light of every light a scene draws, reflected and
/// exposed, stays a finite 32-bit float, never infinity times zero (`LARGEST_LIGHT` in
/// `shader.wgsl`, which a unit test compares).
pub(crate) const LARGEST_LIGHT: f32 = 1e30;

/// The farthest from the camera that a point or spot light is drawn, along each axis, in metres:
/// 10¹⁸, so that its position, which the shader reads relative to the camera in 32-bit floats, and
/// the square of its distance to what the camera sees within as far, stay finite numbers there,
/// which WGSL lets a driver assume. A light farther away gives such points no light that counts.
pub(crate) const FARTHEST_LIGHT: f64 = 1e18;

/// The kinds of light as the scene shader numbers them (`Light::kind` in `shader.wgsl`).
const DIRECTIONAL: u32 = 0;
const POINT: u32 = 1;
const SPOT: u32 = 2;

/// A light of a scene: one of glTF's punctual lights (`KHR_lights_punctual`), each in its
/// physical unit.
///
/// Surfaces reflect each light with glTF's metallic-roughness model (ADR-0035): the light that
/// reaches a surface facing it, its illuminance, times the BRDF and the cosine of incidence. A
/// white matte surface facing a light and the camera reflects 0.97 / π of the illuminance it
/// receives, in nits (candelas per square metre) for an illuminance in lux. Distances are in
/// metres, as in glTF. [`Renderer::render`](crate::Renderer::render) leaves out, with a warning, a
/// light with a value outside the range its documentation gives ([`Light::check`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Light {
    /// A light from one direction everywhere, like the sun.
    Directional(DirectionalLight),
    /// A light from a point, in every direction.
    Point(PointLight),
    /// A light from a point, in a cone.
    Spot(SpotLight),
}

/// A light that comes from one direction everywhere, like the sun, without falloff
/// (`KHR_lights_punctual`'s `directional`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirectionalLight {
    /// The direction the light travels in, in world space: down and to the side for a sun. Its
    /// length does not matter, but it is finite and not zero.
    pub direction: Vec3,
    /// What `illuminance` is multiplied by in each of red, green and blue: finite and not negative.
    /// glTF keeps each within 0 and 1, so that `illuminance` alone sets the strength. Alpha is
    /// ignored.
    pub color: LinearColor,
    /// The illuminance the light gives a surface facing it, in lux (lumens per square metre):
    /// about 100 000 for the sun on a clear day, 400 at sunrise. Finite and not negative.
    pub illuminance: f32,
    /// Whether the light casts shadows. The renderer draws the shadows of one directional light
    /// (ADR-0038): the first of the scene that casts shadows casts them, and the others light
    /// everything they face, as point lights do. A scene whose directional lights all set it to
    /// `false` draws no shadow of theirs, and skips the shadow pass.
    pub casts_shadows: bool,
    /// How far from the camera the light casts shadows, in metres, when it is the one that casts
    /// them (ADR-0050, ADR-0064). What the camera sees from its near plane to that distance is
    /// split along its axis into four cascades, slices each twice as deep as the one before, which
    /// end at 1, 3, 7 and 15 fifteenths of the distance; each covers the sphere around its slice
    /// with 2 048 texels across, on a grid fixed in the world, so that shadows do not shimmer as
    /// the camera moves. At the default 50 m, with a 60° field of view and a 16:9 output, a texel
    /// covers 4 mm in the first cascade and 6 cm in the last. A point is shadowed by the finest
    /// cascade whose square holds it, a shadow's edge fading over about six of its texels
    /// (ADR-0065); shadows fade out across the edges of the last cascade's square, which reaches
    /// beyond the distance, and nothing outside it is shadowed. A shorter distance gives sharper
    /// shadows over less ground. Positive and finite.
    pub shadow_distance: f32,
}

impl Default for DirectionalLight {
    /// A white light of 1 lux, glTF's default, from above and in front of the default camera,
    /// casting shadows up to 50 m from the camera.
    fn default() -> Self {
        Self {
            direction: Vec3::new(-0.5, -1.0, -0.4),
            color: LinearColor::WHITE,
            illuminance: 1.0,
            casts_shadows: true,
            shadow_distance: 50.0,
        }
    }
}

/// A light that comes from a point, the same in every direction, like a bare bulb
/// (`KHR_lights_punctual`'s `point`).
///
/// A surface at distance d receives `intensity` / d² lux, brought smoothly to 0 at `range`: the
/// falloff that `KHR_lights_punctual` recommends, `intensity` × clamp(1 − (d / range)⁴, 0, 1) /
/// d². A surface nearer than 1 cm receives what it would 1 cm away, so that one through the light
/// is not lit infinitely; within a micrometre of the light, it has no direction to the light and
/// receives nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLight {
    /// Where the light is, in world space, in metres. Finite.
    pub position: DVec3,
    /// What `intensity` is multiplied by in each of red, green and blue: finite and not negative.
    /// glTF keeps each within 0 and 1, so that `intensity` alone sets the strength. Alpha is
    /// ignored.
    pub color: LinearColor,
    /// The luminous intensity, in candelas (lumens per steradian): the illuminance, in lux, of a
    /// surface facing the light 1 metre away. About 1 for a candle, 64 for a household bulb of
    /// 800 lumens. Finite and not negative.
    pub intensity: f32,
    /// The distance, in metres, at and beyond which the light reaches nothing; `None` for a light
    /// that reaches every distance. Positive and finite.
    pub range: Option<f32>,
}

impl Default for PointLight {
    /// A white light of 1 candela, glTF's default, at the origin, without range.
    fn default() -> Self {
        Self {
            position: DVec3::ZERO,
            color: LinearColor::WHITE,
            intensity: 1.0,
            range: None,
        }
    }
}

/// A light that comes from a point, in a cone, like a torch or a stage light
/// (`KHR_lights_punctual`'s `spot`).
///
/// It falls off with distance as a [`PointLight`] does. Within `inner_cone_angle` of its
/// direction it lights fully, beyond `outer_cone_angle` not at all, and in between the light is
/// multiplied by t², where t goes from 1 to 0 linearly with the cosine of the angle
/// (`KHR_lights_punctual`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpotLight {
    /// Where the light is, in world space, in metres. Finite.
    pub position: DVec3,
    /// The direction the light travels in along the cone's axis, in world space. Its length does
    /// not matter, but it is finite and not zero, as for [`DirectionalLight::direction`].
    pub direction: Vec3,
    /// As [`PointLight::color`].
    pub color: LinearColor,
    /// The luminous intensity inside the inner cone, in candelas. Finite and not negative.
    pub intensity: f32,
    /// As [`PointLight::range`].
    pub range: Option<f32>,
    /// The angle from the axis, in radians, within which the light is full: from 0 to below
    /// `outer_cone_angle`.
    pub inner_cone_angle: f32,
    /// The angle from the axis, in radians, beyond which there is no light: at most π / 2.
    pub outer_cone_angle: f32,
    /// Whether the light casts shadows (ADR-0058): every spot light drawn that does gets a tile of
    /// the renderer's shadow atlas, in the order of the scene's lights, 2048 × 2048 texels for up
    /// to four such lights, 1024 × 1024 from five on. The tile sees what lies 5 cm or more from the
    /// light, within 80° of its axis at most: a wider cone is not shadowed beyond. Each light that
    /// casts shadows costs a draw of every instance that casts shadows inside its cone and range.
    pub casts_shadows: bool,
}

impl Default for SpotLight {
    /// A white light of 1 candela at the origin, pointing down −Z, without range, with glTF's
    /// cone: full on its axis only, nothing beyond π / 4; it casts shadows.
    fn default() -> Self {
        Self {
            position: DVec3::ZERO,
            direction: Vec3::NEG_Z,
            color: LinearColor::WHITE,
            intensity: 1.0,
            range: None,
            inner_cone_angle: 0.0,
            outer_cone_angle: FRAC_PI_4,
            casts_shadows: true,
        }
    }
}

impl Light {
    /// Accepts the light if the renderer can draw it; refuses it otherwise, with the reason: its
    /// color, strength, range and cones by the rule of `slime_assets::SceneLight::check`, the one
    /// rule of a light; and a position that is not finite, a direction that is zero or not finite,
    /// or a shadow distance that is not positive and finite.
    /// [`Renderer::render`](crate::Renderer::render) leaves out a light that it refuses.
    ///
    /// # Errors
    ///
    /// The reason, a phrase that starts with `its`: `its position [inf, 0, 0] is not finite`.
    pub fn check(&self) -> Result<(), String> {
        let position = |position: DVec3| {
            if position.is_finite() {
                Ok(())
            } else {
                Err(format!("its position {position} is not finite"))
            }
        };
        let direction = |direction: Vec3| {
            if direction.is_finite() && direction != Vec3::ZERO {
                Ok(())
            } else {
                Err(format!("its direction {direction} is zero or not finite"))
            }
        };
        let values = |color: LinearColor, intensity: f32, range: Option<f32>, kind: LightKind| {
            SceneLight {
                kind,
                color: rgb(color).to_array(),
                intensity,
                range,
            }
            .check()
        };
        match *self {
            Self::Directional(light) => {
                values(light.color, light.illuminance, None, LightKind::Directional)?;
                direction(light.direction)?;
                let distance = light.shadow_distance;
                if distance.is_finite() && distance > 0.0 {
                    Ok(())
                } else {
                    Err(format!(
                        "its shadow distance {distance} is not positive and finite"
                    ))
                }
            }
            Self::Point(light) => {
                values(light.color, light.intensity, light.range, LightKind::Point)?;
                position(light.position)
            }
            Self::Spot(light) => {
                let kind = LightKind::Spot {
                    inner_cone_angle: light.inner_cone_angle,
                    outer_cone_angle: light.outer_cone_angle,
                };
                values(light.color, light.intensity, light.range, kind)?;
                position(light.position)?;
                direction(light.direction)
            }
        }
    }

    /// As [`Light::check`], and refuses a point or spot light farther than [`FARTHEST_LIGHT`] from
    /// `eye`, the camera's position, along an axis.
    pub(crate) fn check_from(&self, eye: DVec3) -> Result<(), String> {
        self.check()?;
        let position = match *self {
            Self::Directional(_) => return Ok(()),
            Self::Point(light) => light.position,
            Self::Spot(light) => light.position,
        };
        if (position - eye).abs().max_element() > FARTHEST_LIGHT {
            return Err(format!(
                "its position {position} is more than 10¹⁸ m from the camera, at {eye}"
            ));
        }
        Ok(())
    }

    /// Appends the values the scene shader reads for this light, laid out as `Light` in
    /// `shader.wgsl`: [`LIGHT_VALUES_SIZE`] bytes. What a kind of light does not use is zero, but
    /// for the cone, a scale of 0 and an offset of 1, which leave a point light's light whole, and
    /// for `tile`, the index of the light's tile of the spot lights' shadow atlas, [`NO_TILE`] for
    /// none. The position is relative to `origin`, the camera's eye (ADR-0048), computed in `f64`.
    pub(crate) fn push_values(&self, bytes: &mut Vec<u8>, origin: DVec3, tile: u32) {
        let start = bytes.len();
        let (kind, color, intensity, position, range, direction, cone) = match *self {
            Self::Directional(light) => (
                DIRECTIONAL,
                light.color,
                light.illuminance,
                origin,
                None,
                unit(light.direction),
                (0.0, 1.0),
            ),
            Self::Point(light) => (
                POINT,
                light.color,
                light.intensity,
                light.position,
                light.range,
                Vec3::ZERO,
                (0.0, 1.0),
            ),
            Self::Spot(light) => (
                SPOT,
                light.color,
                light.intensity,
                light.position,
                light.range,
                unit(light.direction),
                cone_scale_and_offset(light.inner_cone_angle, light.outer_cone_angle),
            ),
        };
        let strength = rgb(color) * intensity;
        push_f32s(bytes, &strength.to_array());
        push_u32s(bytes, &[kind]);
        // 1 / range², so that the shader's (d / range)⁴ is (d² / range²)², and 0 for no range; the
        // largest float for a range so short that its square is 0, which reaches nothing.
        let inverse_range_squared =
            range.map_or(0.0, |range| (1.0 / (range * range)).min(f32::MAX));
        let position = (position - origin).as_vec3();
        push_f32s(bytes, &position.to_array());
        push_f32s(bytes, &[inverse_range_squared]);
        push_f32s(bytes, &direction.to_array());
        push_f32s(bytes, &[cone.0, cone.1]);
        push_u32s(bytes, &[tile, 0, 0]);
        debug_assert_eq!(bytes.len() - start, LIGHT_VALUES_SIZE);
    }
}

/// The scale and offset that turn the cosine of the angle from a spot light's axis into its
/// cone's attenuation before it is squared, clamped to 0 to 1: 1 at the inner angle and 0 at the
/// outer one (`KHR_lights_punctual`'s reference code, whose floor of 0.001 keeps a cone whose two
/// angles are equal finite).
fn cone_scale_and_offset(inner: f32, outer: f32) -> (f32, f32) {
    let (cos_inner, cos_outer) = (inner.cos(), outer.cos());
    let scale = 1.0 / (cos_inner - cos_outer).max(0.001);
    (scale, -cos_outer * scale)
}

/// `direction` scaled to a length of one, computed in `f64`: in `f32`, the square of a direction
/// shorter than about 4 × 10⁻²³ rounds to zero, and that of one longer than about 2 × 10¹⁹
/// overflows, though both are finite and not zero, as the lights' directions must be.
pub(crate) fn unit(direction: Vec3) -> Vec3 {
    direction.as_dvec3().normalize().as_vec3()
}

/// The red, green and blue of `color`, its alpha dropped: for the colors whose alpha is ignored,
/// the lights' and the sky's, in the vector math that light goes through.
pub(crate) fn rgb(color: LinearColor) -> Vec3 {
    Vec3::new(color.r, color.g, color.b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_outside_their_documented_ranges_are_named() {
        let directional = DirectionalLight::default();
        let point = PointLight::default();
        let spot = SpotLight::default();
        for light in [
            Light::Directional(directional),
            Light::Point(point),
            Light::Spot(spot),
        ] {
            assert_eq!(light.check(), Ok(()), "{light:?}");
        }
        let cases = [
            (
                Light::Directional(DirectionalLight {
                    color: LinearColor::rgb(1.0, -0.1, 1.0),
                    ..directional
                }),
                "its color [1, -0.1, 1] is negative or not finite",
            ),
            (
                Light::Directional(DirectionalLight {
                    illuminance: f32::NAN,
                    ..directional
                }),
                "its illuminance NaN is negative or not finite",
            ),
            (
                Light::Directional(DirectionalLight {
                    direction: Vec3::ZERO,
                    ..directional
                }),
                "its direction [0, 0, 0] is zero or not finite",
            ),
            (
                Light::Directional(DirectionalLight {
                    shadow_distance: 0.0,
                    ..directional
                }),
                "its shadow distance 0 is not positive and finite",
            ),
            (
                Light::Point(PointLight {
                    intensity: -1.0,
                    ..point
                }),
                "its intensity -1 is negative or not finite",
            ),
            (
                Light::Point(PointLight {
                    position: DVec3::new(f64::INFINITY, 0.0, 0.0),
                    ..point
                }),
                "its position [inf, 0, 0] is not finite",
            ),
            (
                Light::Point(PointLight {
                    range: Some(0.0),
                    ..point
                }),
                "its range 0 is not positive and finite",
            ),
            (
                Light::Spot(SpotLight {
                    direction: Vec3::new(0.0, f32::NAN, 0.0),
                    ..spot
                }),
                "its direction [0, NaN, 0] is zero or not finite",
            ),
            (
                Light::Spot(SpotLight {
                    inner_cone_angle: 0.5,
                    outer_cone_angle: 0.5,
                    casts_shadows: true,
                    ..spot
                }),
                "its cones of 0.5 and 0.5 radians are not 0 ≤ inner < outer ≤ π / 2",
            ),
            (
                Light::Spot(SpotLight {
                    outer_cone_angle: 2.0,
                    casts_shadows: true,
                    ..spot
                }),
                "its cones of 0 and 2 radians are not 0 ≤ inner < outer ≤ π / 2",
            ),
            (
                Light::Point(PointLight {
                    color: LinearColor::rgb(1e30, 1.0, 1.0),
                    intensity: 1e30,
                    ..point
                }),
                "its color times its intensity, [1000000000000000000000000000000, 1, 1] × \
                 1000000000000000000000000000000, is not finite",
            ),
        ];
        for (light, reason) in cases {
            assert_eq!(light.check().err().as_deref(), Some(reason), "{light:?}");
        }
    }

    #[test]
    fn a_light_drawn_from_the_camera_gives_the_shader_finite_numbers() {
        let eye = DVec3::new(-1e18, 0.0, 0.0);
        for (x, drawn) in [(0.0, true), (-2e18, true), (1e18, false), (1e39, false)] {
            let light = Light::Point(PointLight {
                position: DVec3::new(x, 0.0, 0.0),
                intensity: f32::MAX,
                range: Some(1e-30),
                ..PointLight::default()
            });
            assert_eq!(light.check_from(eye).is_ok(), drawn, "{x}");
            if drawn {
                let mut bytes = Vec::new();
                light.push_values(&mut bytes, eye, NO_TILE);
                // The floats: all words but the kind, the tile and the padding.
                let words = words(&bytes);
                let floats = (0..13)
                    .filter(|&index| index != 3)
                    .map(|index| float(words[index]));
                assert!(floats.into_iter().all(f32::is_finite), "{x}");
            }
        }
    }

    fn words(bytes: &[u8]) -> Vec<[u8; 4]> {
        bytes
            .chunks(4)
            .map(|word| word.try_into().unwrap())
            .collect()
    }

    fn float(word: [u8; 4]) -> f32 {
        f32::from_le_bytes(word)
    }

    #[test]
    fn each_kind_of_light_is_packed_as_the_shader_reads_it() {
        // A light 10 km from the world's origin, near the camera: packed relative to the camera.
        let mut bytes = Vec::new();
        Light::Spot(SpotLight {
            position: DVec3::new(10_001.0, 2.0, 3.0),
            direction: Vec3::new(0.0, -2.0, 0.0),
            color: LinearColor::rgb(1.0, 0.5, 0.25),
            intensity: 8.0,
            range: Some(4.0),
            inner_cone_angle: 0.0,
            outer_cone_angle: std::f32::consts::FRAC_PI_2,
            casts_shadows: true,
        })
        .push_values(&mut bytes, DVec3::new(10_000.0, 0.0, 0.0), 3);
        assert_eq!(bytes.len(), LIGHT_VALUES_SIZE);
        let packed = words(&bytes);
        let floats: Vec<f32> = packed.iter().map(|&word| float(word)).collect();
        assert_eq!(
            &floats[..3],
            &[8.0, 4.0, 2.0],
            "the color times the intensity"
        );
        assert_eq!(u32::from_le_bytes(packed[3]), SPOT);
        assert_eq!(&floats[4..8], &[1.0, 2.0, 3.0, 1.0 / 16.0]);
        assert_eq!(
            &floats[8..11],
            &[0.0, -1.0, 0.0],
            "the direction, normalized"
        );
        // cos 0 = 1 and cos π/2 ≈ 0: the cone's attenuation is the cosine itself.
        assert!((floats[11] - 1.0).abs() < 1e-6 && floats[12].abs() < 1e-6);
        assert_eq!(u32::from_le_bytes(packed[13]), 3, "the tile");
        assert_eq!(&floats[14..], &[0.0; 2]);

        let mut bytes = Vec::new();
        Light::Point(PointLight::default()).push_values(&mut bytes, DVec3::ZERO, NO_TILE);
        let packed = words(&bytes);
        assert_eq!(u32::from_le_bytes(packed[3]), POINT);
        assert_eq!(u32::from_le_bytes(packed[13]), NO_TILE, "no tile");
        assert_eq!(float(packed[7]), 0.0, "no range");
        assert_eq!(
            (float(packed[11]), float(packed[12])),
            (0.0, 1.0),
            "no cone"
        );

        let mut bytes = Vec::new();
        Light::Directional(DirectionalLight {
            direction: Vec3::new(0.0, 0.0, -5.0),
            ..DirectionalLight::default()
        })
        .push_values(&mut bytes, DVec3::ZERO, NO_TILE);
        let packed = words(&bytes);
        assert_eq!(u32::from_le_bytes(packed[3]), DIRECTIONAL);
        assert_eq!(
            [8, 9, 10].map(|index| float(packed[index])),
            [0.0, 0.0, -1.0]
        );
    }

    #[test]
    fn a_cone_is_full_at_its_inner_angle_and_empty_at_its_outer_one() {
        let (inner, outer) = (0.3_f32, 0.7_f32);
        let (scale, offset) = cone_scale_and_offset(inner, outer);
        assert!((inner.cos() * scale + offset - 1.0).abs() < 1e-5);
        assert!((outer.cos() * scale + offset).abs() < 1e-5);
        // Equal angles keep a finite, steep edge.
        let (scale, offset) = cone_scale_and_offset(0.5, 0.5);
        assert!(
            (scale - 1000.0).abs() < 0.01 && offset.is_finite(),
            "{scale} {offset}"
        );
    }

    #[test]
    fn a_direction_of_any_finite_length_is_packed_of_length_one() {
        // In `f32`, the square of the first length rounds to zero and that of the second overflows.
        for length in [1e-30, 1e20] {
            let direction = Vec3::new(0.0, -length, 0.0);
            assert_eq!(
                Light::Directional(DirectionalLight {
                    direction,
                    ..DirectionalLight::default()
                })
                .check(),
                Ok(()),
                "{direction} is a valid direction"
            );
            for light in [
                Light::Directional(DirectionalLight {
                    direction,
                    ..DirectionalLight::default()
                }),
                Light::Spot(SpotLight {
                    direction,
                    ..SpotLight::default()
                }),
            ] {
                let mut bytes = Vec::new();
                light.push_values(&mut bytes, DVec3::ZERO, NO_TILE);
                let floats: Vec<f32> = words(&bytes).into_iter().map(float).collect();
                assert_eq!(&floats[8..11], &[0.0, -1.0, 0.0], "{light:?}");
            }
        }
    }
}
