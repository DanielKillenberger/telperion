//! The valley's reserved clearings for planted gift trees (the Schrottwichtel
//! gift): sixteen places just off the low flight, each seated by the same
//! rules as a native tree and clear of every native trunk at every density,
//! so a planted tree stands in the same place whichever valley is grown.
use std::sync::OnceLock;

use super::{
    flight,
    ground::site,
    stand::{landscape_specs, seated},
    LandscapeTree, Stand,
};
use telperion_core::math::Vec3;

/// How many gift trees the valley holds.
pub const GIFT_CLEARINGS: usize = 16;
/// The densities the landscape page grows; a clearing avoids all of them.
pub const DENSITIES: [usize; 4] = [64, 256, 512, 1024];
/// The least distance from a clearing to any native trunk, in metres.
pub const NATIVE_CLEARANCE_M: f64 = 5.5;
/// The least distance between two clearings, in metres.
const SPACING_M: f64 = 14.0;
const OFFSETS_M: [f64; 5] = [11.0, 12.5, 14.5, 17.0, 20.0];
const SHIFTS: [i64; 9] = [0, 6, -6, 14, -14, 24, -24, 36, -36];

/// One reserved clearing: where a gift tree's foot stands and the world
/// angle (radians, `atan2(z, x)`) from it toward the flight it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GiftClearing {
    pub position: Vec3,
    pub facing: f64,
}

/// The sixteen clearings, in the order gifts are given them.
pub fn gift_clearings() -> &'static [GiftClearing] {
    static CLEARINGS: OnceLock<Vec<GiftClearing>> = OnceLock::new();
    CLEARINGS.get_or_init(place)
}

fn place() -> Vec<GiftClearing> {
    let track = flight::corridor_track();
    let natives: Vec<Vec3> = DENSITIES
        .iter()
        .flat_map(|&n| landscape_specs(n))
        .map(|t| t.position)
        .collect();
    let mut found: Vec<GiftClearing> = Vec::with_capacity(GIFT_CLEARINGS);
    let last = track.len() as i64 - 2;
    for k in 0..GIFT_CLEARINGS {
        let anchor = ((k as f64 + 0.5) / GIFT_CLEARINGS as f64 * last as f64) as i64;
        let candidate = SHIFTS.iter().find_map(|shift| {
            let i = (anchor + shift).clamp(1, last) as usize;
            let (tx, tz) = (
                track[i + 1].0 - track[i - 1].0,
                track[i + 1].1 - track[i - 1].1,
            );
            let length = tx.hypot(tz).max(1e-9);
            let (nx, nz) = (-tz / length, tx / length);
            let sides = if k % 2 == 0 { [1.0, -1.0] } else { [-1.0, 1.0] };
            sides.iter().find_map(|side| {
                OFFSETS_M.iter().find_map(|offset| {
                    let (x, z) = (
                        track[i].0 + side * offset * nx,
                        track[i].1 + side * offset * nz,
                    );
                    let tree = LandscapeTree {
                        stand: Stand::Knoll,
                        seed: 0,
                        age: 40.0,
                        position: Vec3::new(x, 0.0, z),
                        yaw: 0.0,
                        hero: false,
                    };
                    let seated = seated(tree, site(x, z), &track)?;
                    let p = seated.position;
                    let clear = |q: &Vec3, gap: f64| (q.x - p.x).hypot(q.z - p.z) >= gap;
                    let fits = natives.iter().all(|q| clear(q, NATIVE_CLEARANCE_M))
                        && found.iter().all(|g| clear(&g.position, SPACING_M));
                    fits.then(|| GiftClearing {
                        position: p,
                        facing: (track[i].1 - p.z).atan2(track[i].0 - p.x),
                    })
                })
            })
        });
        if let Some(clearing) = candidate {
            found.push(clearing);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forest::landscape::terrain_height;

    #[test]
    fn sixteen_clearings_clear_every_native_trunk_at_every_density() {
        let clearings = gift_clearings();
        assert_eq!(clearings.len(), GIFT_CLEARINGS, "{clearings:?}");
        for n in DENSITIES {
            for native in landscape_specs(n) {
                for (i, g) in clearings.iter().enumerate() {
                    let gap =
                        (native.position.x - g.position.x).hypot(native.position.z - g.position.z);
                    assert!(
                        gap >= NATIVE_CLEARANCE_M,
                        "clearing {i} is {gap:.2} m from a native at density {n}"
                    );
                }
            }
        }
        for (i, a) in clearings.iter().enumerate() {
            let ground = terrain_height(a.position.x, a.position.z);
            assert!(
                (a.position.y - ground).abs() < 0.6,
                "clearing {i} floats or sinks: {a:?} over {ground}"
            );
            for b in &clearings[i + 1..] {
                assert!(
                    (a.position.x - b.position.x).hypot(a.position.z - b.position.z) >= SPACING_M
                );
            }
        }
    }

    #[test]
    fn every_clearing_faces_the_flight_beside_it() {
        let track = flight::corridor_track();
        for g in gift_clearings() {
            let distance = flight::track_distance(&track, g.position.x, g.position.z);
            assert!(
                (8.6..=22.0).contains(&distance),
                "{g:?} stands {distance:.1} m off the flight"
            );
            let ahead = (
                g.position.x + distance * g.facing.cos(),
                g.position.z + distance * g.facing.sin(),
            );
            assert!(flight::track_distance(&track, ahead.0, ahead.1) < 0.5 * distance);
        }
    }
}
