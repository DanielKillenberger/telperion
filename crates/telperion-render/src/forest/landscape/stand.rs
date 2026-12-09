//! Where the valley's trees stand: eight curated showcase trees framing the
//! flight's low corridor, then blue-noise dart throwing for the gorge and a
//! skyline band on the far crests, every
//! tree zoned to a stand by its elevation, given an understory or a mature
//! age, and planted a little into the ground beneath it.
use std::f64::consts::TAU;

use telperion_core::math::Vec3;

use super::{
    flight,
    ground::{creek_x, fbm, smoothstep, terrain_height, trail_distance, unit},
    LandscapeTree, Stand,
};

/// How far a trunk is set into the ground so none floats on a slope.
pub const ROOT_SINK: f64 = 0.18;
/// The disc the filled forest grows in, before it widens to fit a count:
/// the gorge and both its flanks up to the ridge lines, packed close so the
/// slopes read as one continuous wood.
const FOREST_RADIUS: f64 = 200.0;
/// The ring beyond it where the skyline band stands on the far crests and
/// the headland, inside the ground's mesh with room for a crown.
const MANTLE_OUTER: f64 = 262.0;
/// The skyline band's share of the filled trees, in 64ths: 174 of 1,016.
const MANTLE_SHARE: usize = 11;
const MIN_GAP: f64 = 6.4;
const MAX_GAP: f64 = 9.6;
const CREEK_CLEAR: f64 = 6.8;
const TRAIL_CLEAR: f64 = 3.0;
/// The clear tube round the flight's low stretch, in metres.
const CORRIDOR_CLEAR: f64 = 15.0;
/// How far a filled tree keeps from a showcase tree's trunk.
const HERO_CLEAR: f64 = 10.0;
/// The share of filled trees that are young understory.
const UNDERSTORY: f64 = 0.35;
const FIRST_SEED: u32 = 10_000;

/// A tree planted at a place: its base sunk into the ground there.
fn planted(stand: Stand, seed: u32, age: f64, x: f64, z: f64, yaw: f64) -> LandscapeTree {
    LandscapeTree {
        stand,
        seed,
        age,
        position: Vec3::new(x, terrain_height(x, z) - ROOT_SINK, z),
        yaw,
        hero: true,
    }
}

/// The eight showcase trees: the monumental valley tree on its knoll at the
/// creek's bend, a glade of four pale-barked trees on both banks, two shade
/// trees and a ridge tree framing the creek corridor. Each stands 8 to 13 m
/// off the low flight line.
pub(super) fn heroes() -> Vec<LandscapeTree> {
    let bank = |z: f64, offset: f64| creek_x(z) + offset;
    vec![
        planted(Stand::Knoll, 9001, 58.0, bank(30.0, 11.5), 30.0, 0.6),
        planted(Stand::Glade, 9002, 38.0, bank(-2.0, -9.5), -2.0, 1.9),
        planted(Stand::Glade, 9003, 44.0, bank(-7.5, -12.0), -7.5, 4.1),
        planted(Stand::Glade, 9004, 49.0, bank(3.5, -13.0), 3.5, 5.3),
        planted(Stand::Shade, 9005, 54.0, bank(-40.0, 11.0), -40.0, 2.7),
        planted(Stand::Ridge, 9006, 50.0, bank(-52.0, -12.5), -52.0, 0.9),
        planted(Stand::Glade, 9007, 46.0, bank(-20.0, 10.5), -20.0, 3.4),
        planted(Stand::Shade, 9008, 52.0, bank(58.0, 12.5), 58.0, 5.9),
    ]
}

/// A filled tree's age: about a third young understory of 12 to 25 years,
/// the rest mature canopy of 36 to 62, each a whole year.
fn age(id: u64) -> f64 {
    if unit(id, 6) < UNDERSTORY {
        12.0 + (unit(id, 4) * 14.0).floor().min(13.0)
    } else {
        36.0 + (unit(id, 4) * 27.0).floor().min(26.0)
    }
}

/// The stand a tree at this height belongs to: valley floor and meadow
/// edges hold the valley, glade and shade stands, mid slopes all four, and
/// the high ridges dark evergreen stands. A broad noise draws the glades
/// into clusters rather than scattering them.
fn zone(y: f64, x: f64, z: f64, roll: f64) -> Stand {
    let glade = fbm(x / 55.0, z / 55.0, 2, 71);
    let ridge = smoothstep(9.0, 17.0, y);
    if roll < ridge * 0.88 {
        return Stand::Ridge;
    }
    let roll = (roll - ridge * 0.88) / (1.0 - ridge * 0.88);
    let glade_share = 0.12 + 0.5 * smoothstep(0.45, 0.68, glade);
    if roll < glade_share {
        Stand::Glade
    } else if roll < glade_share + (1.0 - glade_share) * 0.5 {
        Stand::Shade
    } else if y < 15.0 {
        Stand::Knoll
    } else {
        Stand::Shade
    }
}

/// The gap a tree keeps from its neighbours here: widest on the open valley
/// floor, closest in the ridge stands.
fn gap(y: f64, x: f64, z: f64) -> f64 {
    let open = 1.0 - smoothstep(6.0, 18.0, y);
    let jitter = fbm(x / 40.0, z / 40.0, 2, 83) - 0.5;
    (MIN_GAP + (MAX_GAP - MIN_GAP) * open + 1.6 * jitter).clamp(MIN_GAP, MAX_GAP)
}

/// Whether a place is open for a filled tree: off the creek, off the path,
/// clear of the flight's low tube and of the showcase trees' crowns.
fn open_ground(x: f64, z: f64, heroes: &[LandscapeTree], track: &[(f64, f64)]) -> bool {
    (x - creek_x(z)).abs() >= CREEK_CLEAR
        && trail_distance(x, z) >= TRAIL_CLEAR
        && flight::track_distance(track, x, z) >= CORRIDOR_CLEAR
        && heroes
            .iter()
            .all(|h| (h.position.x - x).hypot(h.position.z - z) >= HERO_CLEAR)
}

/// Blue noise on a bucket grid: a dart lands where no tree stands closer
/// than the mean of the two trees' gaps.
struct Darts {
    cell: f64,
    side: usize,
    origin: f64,
    buckets: Vec<Vec<(f64, f64, f64)>>,
}

impl Darts {
    fn new(radius: f64) -> Self {
        let cell = MIN_GAP / std::f64::consts::SQRT_2;
        let side = (2.0 * radius / cell).ceil() as usize + 1;
        Self {
            cell,
            side,
            origin: -radius,
            buckets: vec![Vec::new(); side * side],
        }
    }

    fn slot(&self, x: f64, z: f64) -> (i64, i64) {
        (
            ((x - self.origin) / self.cell).floor() as i64,
            ((z - self.origin) / self.cell).floor() as i64,
        )
    }

    fn fits(&self, x: f64, z: f64, own: f64) -> bool {
        let (cx, cz) = self.slot(x, z);
        let reach = (MAX_GAP / self.cell).ceil() as i64;
        for row in cz - reach..=cz + reach {
            for col in cx - reach..=cx + reach {
                if row < 0 || col < 0 || row >= self.side as i64 || col >= self.side as i64 {
                    continue;
                }
                for &(px, pz, other) in &self.buckets[row as usize * self.side + col as usize] {
                    if (px - x).hypot(pz - z) < 0.5 * (own + other) {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn add(&mut self, x: f64, z: f64, own: f64) {
        let (cx, cz) = self.slot(x, z);
        if cx >= 0 && cz >= 0 && (cx as usize) < self.side && (cz as usize) < self.side {
            self.buckets[cz as usize * self.side + cx as usize].push((x, z, own));
        }
    }
}

/// How many of `count` trees stand in the skyline band.
fn mantle_count(count: usize) -> usize {
    count.saturating_sub(heroes().len()) * MANTLE_SHARE / 64
}

/// How often a skyline dart landing at height `y` and depth `z` is kept: the
/// higher the more often, and as often as on a crest along the far shoulders
/// past 110 m up and down the valley, which the aerial shots see against
/// the sky, so trees stand there continuously instead of leaving them bare.
fn crest_keep(y: f64, z: f64) -> f64 {
    let ridge = smoothstep(8.0, 20.0, y);
    let shoulder = smoothstep(110.0, 150.0, z.abs()) * smoothstep(5.0, 13.0, y);
    0.18 + 0.82 * ridge.max(shoulder)
}

/// Throws darts into a ring and plants the ones that land on open ground.
struct Planting {
    heroes: Vec<LandscapeTree>,
    track: Vec<(f64, f64)>,
    seed: u32,
    throw: u64,
}

impl Planting {
    /// Plants until `trees` holds `target`, or 400,000 throws land nowhere,
    /// in the ring from `inner` to `outer`. On the crests (`crest`) a dart
    /// keeps by `crest_keep`, so the band crowns the ridges and far shoulders.
    fn scatter(
        &mut self,
        trees: &mut Vec<LandscapeTree>,
        target: usize,
        ring: (f64, f64),
        crest: bool,
    ) {
        let (inner, outer) = ring;
        let mut darts = Darts::new(outer);
        for tree in trees.iter() {
            let own = gap(tree.position.y, tree.position.x, tree.position.z);
            darts.add(tree.position.x, tree.position.z, own);
        }
        let budget = self.throw + 400_000;
        while trees.len() < target && self.throw < budget {
            self.throw += 1;
            let r = (inner * inner + (outer * outer - inner * inner) * unit(self.throw, 1)).sqrt();
            let angle = TAU * unit(self.throw, 2);
            let (x, z) = (r * angle.cos(), r * angle.sin());
            let y = terrain_height(x, z);
            let own = gap(y, x, z);
            let kept = !crest || unit(self.throw, 7) < crest_keep(y, z);
            if !kept || !darts.fits(x, z, own) || !open_ground(x, z, &self.heroes, &self.track) {
                continue;
            }
            darts.add(x, z, own);
            let id = u64::from(self.seed);
            let stand = zone(y, x, z, unit(id, 3));
            let mut tree = planted(stand, self.seed, age(id), x, z, TAU * unit(id, 5));
            tree.hero = false;
            trees.push(tree);
            self.seed += 1;
        }
    }
}

/// `count` trees: the showcase eight first, then the filled gorge, then a
/// skyline band on the far crests, each with its own seed, an understory or
/// mature age and a yaw anywhere round. The gorge's disc widens past 200 m
/// only when its share does not fit inside it, and whatever the band cannot
/// hold goes back to the widening disc.
pub fn landscape_specs(count: usize) -> Vec<LandscapeTree> {
    let mut trees: Vec<LandscapeTree> = heroes().into_iter().take(count).collect();
    let mut planting = Planting {
        heroes: trees.clone(),
        track: flight::corridor_track(),
        seed: FIRST_SEED,
        throw: 0,
    };
    let gorge = count - mantle_count(count);
    let mut radius = FOREST_RADIUS;
    planting.scatter(&mut trees, gorge, (0.0, radius), false);
    while trees.len() < gorge {
        radius += 15.0;
        planting.scatter(&mut trees, gorge, (0.0, radius), false);
    }
    planting.scatter(&mut trees, count, (FOREST_RADIUS, MANTLE_OUTER), true);
    while trees.len() < count {
        radius += 15.0;
        planting.scatter(&mut trees, count, (0.0, radius), false);
    }
    trees
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thousand_trees_stand_apart_on_open_ground_and_none_floats() {
        let trees = landscape_specs(1024);
        assert_eq!(trees.len(), 1024);
        assert_eq!(trees.iter().filter(|t| t.hero).count(), 8);
        let mut seeds: Vec<u32> = trees.iter().map(|t| t.seed).collect();
        seeds.sort_unstable();
        seeds.dedup();
        assert_eq!(seeds.len(), 1024, "every tree has its own seed");
        let heroes = heroes();
        let track = flight::corridor_track();
        let gorge = 1024 - mantle_count(1024);
        assert_eq!(mantle_count(1024), 174);
        for (i, tree) in trees.iter().enumerate() {
            let p = tree.position;
            let r = p.x.hypot(p.z);
            assert!(
                p.x.abs() < 272.0 && p.z.abs() < 272.0,
                "{p:?} is off the ground"
            );
            let ground = terrain_height(p.x, p.z);
            assert!((p.y - (ground - ROOT_SINK)).abs() < 1e-9, "{p:?} floats");
            let young = (12.0..=25.0).contains(&tree.age);
            let mature = (36.0..=62.0).contains(&tree.age);
            assert!(
                (young || mature) && tree.age.fract() == 0.0,
                "age {}",
                tree.age
            );
            assert!((0.0..TAU).contains(&tree.yaw));
            if tree.hero {
                assert!(mature, "a showcase tree is mature");
            } else {
                if i < gorge {
                    assert!(r <= FOREST_RADIUS, "{p:?} is inside the gorge");
                } else {
                    let band = FOREST_RADIUS..=MANTLE_OUTER;
                    assert!(band.contains(&r), "{p:?} is on the skyline band");
                }
                assert!(
                    open_ground(p.x, p.z, &heroes, &track),
                    "{p:?} stands in the open"
                );
            }
        }
        let filled: Vec<_> = trees.iter().filter(|t| !t.hero).collect();
        let young = filled.iter().filter(|t| t.age <= 25.0).count() as f64;
        let share = young / filled.len() as f64;
        assert!((0.28..=0.42).contains(&share), "understory share {share}");
        for (i, a) in filled.iter().enumerate() {
            for b in &filled[i + 1..] {
                let d = (a.position.x - b.position.x).hypot(a.position.z - b.position.z);
                assert!(d >= MIN_GAP - 1e-9, "{d} m between two trees");
            }
        }
    }

    #[test]
    fn the_stands_follow_the_ground_and_no_row_lines_up() {
        let trees = landscape_specs(1024);
        let share = |pick: &dyn Fn(&LandscapeTree) -> bool, stand: Stand| {
            let group: Vec<_> = trees.iter().filter(|t| pick(t)).collect();
            group.iter().filter(|t| t.stand == stand).count() as f64 / group.len().max(1) as f64
        };
        let high = |t: &LandscapeTree| t.position.y > 15.0;
        let low = |t: &LandscapeTree| t.position.y < 7.0;
        assert!(share(&high, Stand::Ridge) > 0.75, "ridges hold evergreens");
        assert!(share(&low, Stand::Ridge) < 0.1, "the valley floor does not");
        for stand in [Stand::Knoll, Stand::Glade, Stand::Shade] {
            assert!(share(&low, stand) > 0.1, "{stand:?} is on the valley floor");
        }
        // A grid shows as a peak in how many trees share a coordinate band:
        // binned at a metre, no band along either axis holds a crowd.
        for axis in [0, 1] {
            let mut bins = std::collections::HashMap::new();
            for t in &trees {
                let v = if axis == 0 {
                    t.position.x
                } else {
                    t.position.z
                };
                *bins.entry(v.floor() as i64).or_insert(0) += 1;
            }
            let most = bins.values().max().copied().unwrap_or(0);
            assert!(most <= 12, "{most} trees share one metre band");
        }
    }

    #[test]
    fn a_small_count_keeps_the_showcase_first() {
        let few = landscape_specs(4);
        assert_eq!(few.len(), 4);
        assert!(few.iter().all(|t| t.hero));
        assert_eq!(landscape_specs(64)[..8], heroes()[..]);
    }
}
