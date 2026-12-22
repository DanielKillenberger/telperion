//! What one spot of ground offers beyond its climate: how deep the soil is,
//! how much sun the slope gets and whether water gathers there.
use super::{
    climate::Place,
    ground::{length, Ground, Surface},
    mote::{self, smoothstep, Spot},
    nutrients,
    water::Soil,
};

/// How far below its surroundings a hollow lies when all that drains there
/// passes through it, metres. Chosen, not measured.
const HOLLOW: f64 = 2.0;

/// A spot on the ground with all that mote says of it.
pub struct Found {
    pub place: Place,
    pub surface: Surface,
    pub spot: Spot,
}

/// Unit vector for a latitude and longitude in degrees; the axis is y. mote's
/// camera has its right at ahead x up, which puts the east of x at -z.
pub fn direction(latitude: f64, longitude: f64) -> [f64; 3] {
    let (la, lo) = (latitude.to_radians(), longitude.to_radians());
    [la.cos() * lo.cos(), la.sin(), -la.cos() * lo.sin()]
}

pub fn find(ground: &mut Ground, up: [f64; 3], level: u32) -> Found {
    let surface = ground.surface(up, level);
    let spot = Spot::new(up.map(|v| v * (mote::RADIUS + surface.height)));
    let place = Place {
        sine: spot.sine_latitude(),
        high: surface.height as f32,
        dry: mote::dry_noise(spot),
        relief: mote::relief(spot),
    };
    Found {
        place,
        surface,
        spot,
    }
}

pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// East and north on level ground.
pub fn level_axes(up: [f64; 3]) -> [[f64; 3]; 2] {
    let north = [-up[1] * up[0], 1.0 - up[1] * up[1], -up[1] * up[2]];
    let size = length(north).max(1e-9);
    let north = north.map(|v| v / size);
    let east = [
        north[1] * up[2] - north[2] * up[1],
        north[2] * up[0] - north[0] * up[2],
        north[0] * up[1] - north[1] * up[0],
    ];
    [east, north]
}

/// Direct sun on the slope over direct sun on level ground, in the warm half
/// of the year: hour by hour for three heights of the sun.
fn direct(up: [f64; 3], normal: [f64; 3]) -> f64 {
    let [east, north] = level_axes(up);
    let lean = [dot(normal, east), dot(normal, north), dot(normal, up)];
    let own = if up[1] < 0.0 { -1.0 } else { 1.0 };
    let (sin, cos) = (up[1], (1.0 - up[1] * up[1]).max(0.0).sqrt());
    let (mut slope, mut flat) = (0.0, 0.0);
    for declination in [6.0_f64, 15.0, 22.0] {
        let (s, c) = (own * declination).to_radians().sin_cos();
        for hour in 0..24 {
            let (hs, hc) = ((f64::from(hour) - 11.5) * 15.0).to_radians().sin_cos();
            let sun = [-c * hs, cos * s - sin * c * hc, sin * s + cos * c * hc];
            if sun[2] > 0.0 {
                flat += sun[2];
                slope += dot(lean, sun).max(0.0);
            }
        }
    }
    slope / flat.max(1e-9)
}

impl Found {
    /// The soil here. `around` is how high the ground stands when drawn eight
    /// times coarser.
    pub fn soil(&self, up: [f64; 3], around: f64, sun: f32) -> Soil {
        let level = dot(self.surface.normal, up) as f32;
        // Where mote draws moss instead of bare rock, there is soil.
        let holds = smoothstep(0.62, 0.86, level);
        let rock = mote::rockiness(self.spot, self.place.relief);
        // Only the light straight from the sun knows which way a slope faces.
        let beam = 0.5 * sun / (0.25 + 0.5 * sun);
        let ratio = direct(up, self.surface.normal) as f32;
        let soil = Soil {
            depth: holds * (1.0 - 0.8 * rock),
            facing: 1.0 + beam * (ratio - 1.0),
            gathers: ((around - self.surface.height) / HOLLOW).clamp(0.0, 1.0) as f32,
            ..Soil::LEVEL
        };
        Soil {
            nutrients: nutrients::of_rank(nutrients::rank(self.spot, &soil)),
            ..soil
        }
    }
}
