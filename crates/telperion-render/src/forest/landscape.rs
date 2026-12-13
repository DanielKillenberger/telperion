//! A deterministic valley for a forest to stand in (fn-392): the ground and
//! its cover, where every tree stands and which stand it belongs to, the
//! golden-hour sky it is lit under, and a 26-second flight through it. The
//! native fly-through capture and the browser's landscape page build the
//! same valley from these functions.
//!
//! Nothing here names a family. Each tree carries the `Stand` it grows in -
//! the open valley knoll, the pale-barked glade, the shade-tolerant mid
//! slope, the evergreen ridge - and the caller binds each stand to the
//! family it grows there.
#[path = "mood.rs"]
mod mood;
pub(super) use mood::deciduous;
pub use mood::ForestMood;
mod flight;
mod floor;
mod ground;
mod stand;

use telperion_core::math::Vec3;

use crate::{device::RenderError, device::Result, SceneRow};

pub use flight::{landscape_camera_at, FLIGHT_SECONDS};
pub use floor::landscape_undergrowth;
pub use ground::{creek_x, landscape_terrain, terrain_height, trail_x, WATER_LEVEL};
pub use stand::{landscape_competition_neighbors, landscape_specs, ROOT_SINK};

/// The ground's edge in metres; it is centred on the origin.
pub const EXTENT_M: f64 = 560.0;
/// Vertices along each side of the ground's mesh, about 1.46 m apart.
pub const RESOLUTION: usize = 384;

/// The four stands the valley grows, by where they stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stand {
    /// Open-grown valley trees on the floor and the meadow's knolls.
    Knoll,
    /// Pale-barked, light-demanding trees in sunlit glades.
    Glade,
    /// Shade-tolerant trees of the lower and middle slopes.
    Shade,
    /// Dark evergreen stands on the high ridges.
    Ridge,
}

impl Stand {
    pub const ALL: [Stand; 4] = [Stand::Knoll, Stand::Glade, Stand::Shade, Stand::Ridge];
}

/// One tree of the valley: its stand, its own seed and whole age, and where
/// it is planted, base seated below the downhill root flare, turned by `yaw`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandscapeTree {
    pub stand: Stand,
    pub seed: u32,
    pub age: f64,
    pub position: Vec3,
    pub yaw: f64,
    /// One of the eight curated showcase trees beside the flight's low stretch.
    pub hero: bool,
}

/// Upper bound on canopy reach for the valley's spatial queries.
pub(super) const MAX_CROWN_RADIUS_M: f64 = 12.5;

impl LandscapeTree {
    /// Architectural radius for competition and ground shade, in metres.
    /// The mature envelopes follow the stand clearances in the flight tests.
    pub(super) fn crown_radius_m(&self) -> f64 {
        let mature = match self.stand {
            Stand::Knoll | Stand::Shade => 8.0,
            Stand::Glade => 5.0,
            Stand::Ridge => 5.5,
        };
        let growth = (self.age / 68.0).clamp(0.0, 1.0);
        (mature * growth * (1.5 - 0.5 * growth)).min(MAX_CROWN_RADIUS_M)
    }

    /// Conservative horizontal trunk and root flare exclusion, in metres.
    pub(super) fn root_radius_m(&self) -> f64 {
        0.18 + 0.10 * self.crown_radius_m()
    }

    /// Fraction of light intercepted near the centre of the canopy.
    pub(super) fn canopy_density(&self) -> f64 {
        let closure = match self.stand {
            Stand::Glade => 0.58,
            Stand::Knoll => 0.76,
            Stand::Shade => 0.94,
            Stand::Ridge => 0.88,
        };
        closure * (0.35 + 0.65 * ground::smoothstep(10.0, 50.0, self.age))
    }

    /// Safe horizontal root reach in metres on the valley terrain mesh so no
    /// surface root floats more than 3 cm above sloped ground.
    pub fn safe_root_reach_m(&self) -> f64 {
        stand::safe_root_reach_m(self)
    }

    /// Smoothly retracts `family.traits.roots` on sloped valley sites so no
    /// surface root floats more than 3 cm above the terrain mesh.
    pub fn apply_slope_root_retraction(&self, family: &mut telperion_core::Family) {
        stand::apply_slope_root_retraction(self, family);
    }
}

/// The valley's golden hour: a low rich golden sun raking down the gorge, a
/// deep sapphire zenith over a warm gold horizon with a bright halo round
/// the sun, golden haze filling the far valley, and a light breeze.
pub fn landscape_scene_row() -> SceneRow {
    SceneRow {
        sun_azimuth: 110.0,
        sun_elevation: 18.5,
        sun_red: 4.3,
        sun_green: 3.05,
        sun_blue: 1.85,
        sky_zenith_red: 0.035,
        sky_zenith_green: 0.13,
        sky_zenith_blue: 0.52,
        sky_horizon_red: 0.86,
        sky_horizon_green: 0.74,
        sky_horizon_blue: 0.58,
        sky_glow: 2.1,
        haze_distance: 680.0,
        wind_strength: 0.40,
        wind_direction: 62.0,
        wind_gust: 0.36,
        ..SceneRow::default()
    }
}

/// Lighting and wind for a valley preset. Use ForestMood for seasonal cover too.
pub fn landscape_mood_row(mood: &str) -> Result<SceneRow> {
    let golden = landscape_scene_row();
    let row = match mood {
        "golden" | "summer" => golden,
        "spring" => SceneRow {
            sun_azimuth: 118.0, sun_elevation: 24.0,
            sun_red: 3.45, sun_green: 3.04, sun_blue: 2.48,
            sky_zenith_red: 0.105, sky_zenith_green: 0.265, sky_zenith_blue: 0.54,
            sky_horizon_red: 0.84, sky_horizon_green: 0.82, sky_horizon_blue: 0.80,
            sky_glow: 1.35, haze_distance: 345.0, wind_strength: 0.11,
            ..golden
        },
        "autumn" => SceneRow {
            sun_azimuth: 126.0, sun_elevation: 14.0,
            sun_red: 4.65, sun_green: 2.62, sun_blue: 1.26,
            sky_zenith_red: 0.085, sky_zenith_green: 0.155, sky_zenith_blue: 0.30,
            sky_horizon_red: 0.94, sky_horizon_green: 0.63, sky_horizon_blue: 0.41,
            sky_glow: 1.85, haze_distance: 565.0, wind_strength: 0.25,
            ..golden
        },
        "winter" => SceneRow {
            sun_azimuth: 112.0, sun_elevation: 13.0,
            sun_red: 2.75, sun_green: 2.68, sun_blue: 2.57,
            sky_zenith_red: 0.16, sky_zenith_green: 0.26, sky_zenith_blue: 0.44,
            sky_horizon_red: 0.74, sky_horizon_green: 0.84, sky_horizon_blue: 1.0,
            sky_glow: 0.85, haze_distance: 1140.0, wind_strength: 0.08,
            ..golden
        },
        "storm" => SceneRow {
            sun_elevation: 32.0,
            sun_red: 0.61, sun_green: 0.72, sun_blue: 0.88,
            sky_zenith_red: 0.085, sky_zenith_green: 0.125, sky_zenith_blue: 0.185,
            sky_horizon_red: 0.48, sky_horizon_green: 0.58, sky_horizon_blue: 0.71,
            sky_glow: 0.18, haze_distance: 300.0, wind_strength: 0.96, wind_gust: 0.93,
            ..golden
        },
        "mist" => SceneRow {
            sun_elevation: 11.0,
            sun_red: 2.1,
            sun_green: 1.95,
            sun_blue: 1.7,
            sky_zenith_red: 0.30,
            sky_zenith_green: 0.36,
            sky_zenith_blue: 0.44,
            sky_horizon_red: 0.70,
            sky_horizon_green: 0.72,
            sky_horizon_blue: 0.74,
            sky_glow: 0.9,
            haze_distance: 190.0,
            wind_strength: 0.18,
            ..golden
        },
        "noon" => SceneRow {
            sun_azimuth: 150.0,
            sun_elevation: 58.0,
            sun_red: 3.064,
            sun_green: 2.854,
            sun_blue: 2.374,
            sky_zenith_red: 0.11,
            sky_zenith_green: 0.22,
            sky_zenith_blue: 0.56,
            sky_horizon_red: 0.60,
            sky_horizon_green: 0.70,
            sky_horizon_blue: 0.84,
            sky_glow: 0.6,
            haze_distance: 1400.0,
            ..golden
        },
        other => {
            return Err(RenderError::Scene(format!(
                "there is no landscape mood \"{other}\"; one of spring, summer, autumn, winter, storm, golden, mist, noon"
            )))
        }
    };
    row.validate()?;
    Ok(row)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mood_is_a_row_the_renderer_will_have() {
        for mood in ["golden", "mist", "noon"] {
            landscape_mood_row(mood).unwrap().validate().unwrap();
        }
        assert_eq!(landscape_mood_row("golden").unwrap(), landscape_scene_row());
        let golden = landscape_scene_row();
        assert_eq!((golden.sun_azimuth, golden.sun_elevation), (110.0, 18.5));
        assert!(golden.sun_red > golden.sun_green && golden.sun_green > golden.sun_blue);
        let refused = landscape_mood_row("dusk").unwrap_err().to_string();
        assert!(
            refused.contains("dusk") && refused.contains("mist"),
            "{refused}"
        );
    }

    #[test]
    fn the_valley_is_the_same_valley_every_time() {
        assert_eq!(landscape_specs(96), landscape_specs(96));
        let a = landscape_terrain(&landscape_specs(32));
        let b = landscape_terrain(&landscape_specs(32));
        assert_eq!(a, b);
    }
}
