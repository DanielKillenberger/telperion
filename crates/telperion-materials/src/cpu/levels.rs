//! Cracks never add up to a ring: how far the bark at one height agrees with
//! itself around the stem.
use super::bark::{
    bake_bark_maps, bark_blend_cpu, bark_coords_collar_cpu, bark_tile_size,
    sample_bark_height_bilinear,
};
use crate::BarkBakeInputs;
use telperion_core::{material::MaterialParams, presets::Preset};

/// Samples a plate's width, and a plate's length, are read at.
const ACROSS: usize = 8;
const ALONG: usize = 48;
/// The stem a bark is read on, and the plates' lengths of it.
const RADIUS: f32 = 0.5;
const PLATES: usize = 12;
/// Photographs of western hemlock, English oak, Douglas fir and ponderosa pine
/// read 0.02 at most by this measure, between lines a few plates apart.
const MOST: f64 = 0.03;
/// And no one separation stands out: the map comes back around the stem, and
/// did so at its own height. The photographs reach 0.12, on few lines each.
const AGAIN: f64 = 0.09;

/// One line's mean about each sample, `reach` samples either way.
fn mean(line: &[f64], reach: usize) -> Vec<f64> {
    (0..line.len())
        .map(|i| {
            let near = &line[i.saturating_sub(reach)..(i + reach + 1).min(line.len())];
            near.iter().sum::<f64>() / near.len() as f64
        })
        .collect()
}

/// `layers.wgsl::bark_join`: the height where two charts meet, each filling up
/// as it runs out. The heights are signed about the map's middle.
fn joined(a: f32, b: f32, blend: f32, along: f32) -> f32 {
    if blend <= 0. || blend >= 1. {
        return a + (b - a) * blend;
    }
    let turn = std::f32::consts::TAU * along;
    let waver =
        0.55 * (3. * turn).sin() + 0.33 * (7. * turn + 1.3).sin() + 0.12 * (16. * turn + 4.1).sin();
    let way = blend + 1.1 * waver * blend * (1. - blend);
    let middle = 128. / 255.;
    let first = (a + middle).max(way * way);
    let second = (b + middle).max((1. - way) * (1. - way));
    let t = ((first - second + 0.05) / 0.1).clamp(0., 1.);
    let w = t * t * (3. - 2. * t);
    first + (second - first) * w - middle
}

/// The correlation of the bark's height along the stem between lines around it:
/// the mean over lines one and a half to four plates apart, and the most at any
/// one separation up to twelve. What is slower than the map is high, and each
/// line's own level, are taken out: they are no bands.
fn agreement(material: &MaterialParams) -> [f64; 2] {
    let inputs = BarkBakeInputs::from_material(material);
    let edge = 512;
    let maps = bake_bark_maps(&inputs, edge, false);
    let tile = bark_tile_size(inputs.values[0], material.plate_stretch as f32);
    // The map holds ten plates around by three along.
    let (wide, long) = (tile[0] / 10., tile[1] / 3.);
    let turn = std::f32::consts::TAU;
    let lines = (turn * RADIUS / wide) as usize * ACROSS;
    let read: Vec<Vec<f64>> = (0..lines)
        .map(|x| {
            let (sin, cos) = (x as f32 / lines as f32 * turn).sin_cos();
            let height = |y: usize| {
                let along = y as f32 / ALONG as f32 * long;
                let uv = bark_coords_collar_cpu([cos, sin], along, RADIUS, tile, 0.);
                let read = |blend| sample_bark_height_bilinear(&maps.atlas_a, edge, uv, blend);
                // Layered bark's charts meet by `bark_join`, over a longer way.
                let layered = inputs.values[14];
                let short = bark_blend_cpu([cos, sin]);
                let long = ((cos * cos - 0.27) / 0.46).clamp(0., 1.);
                let blend = short + layered * (long - short);
                let blended = read(blend);
                let joined = joined(read(0.), read(1.), blend, uv[1]);
                f64::from(blended + layered * (joined - blended))
            };
            let line: Vec<f64> = (0..PLATES * ALONG).map(height).collect();
            let (fine, slow) = (mean(&line, 1), mean(&line, 2 * ALONG));
            let cracks: Vec<f64> = fine.iter().zip(slow).map(|(a, b)| a - b).collect();
            let level = cracks.iter().sum::<f64>() / cracks.len() as f64;
            let spread = cracks
                .iter()
                .map(|v| (v - level).powi(2))
                .sum::<f64>()
                .sqrt();
            cracks.iter().map(|v| (v - level) / spread).collect()
        })
        .collect();
    let apart = |k: usize| {
        let pair = |x: usize| read[x].iter().zip(&read[(x + k) % lines]);
        let agree = |x: usize| pair(x).map(|(a, b)| a * b).sum::<f64>();
        (0..lines).map(agree).sum::<f64>() / lines as f64
    };
    let all: Vec<f64> = (3 * ACROSS / 2..=12 * ACROSS).map(apart).collect();
    let near = &all[..=5 * ACROSS / 2];
    let mean = near.iter().sum::<f64>() / near.len() as f64;
    [mean, all.iter().fold(0., |a: f64, b| a.max(*b))]
}

/// The map comes round without a seam, though each repeat stands higher.
#[test]
fn the_map_joins_itself_around_the_stem() {
    let edge = 256;
    for (id, bark_fibre) in [
        ("norway-spruce", 0.),
        ("norway-spruce", 1.),
        ("silver-birch", 0.),
    ] {
        let material = MaterialParams {
            bark_fibre,
            ..Preset::from_id(id).unwrap().parameters().material
        };
        let maps = bake_bark_maps(&BarkBakeInputs::from_material(&material), edge, false);
        let step = |x: usize| {
            let at = |x: usize, y: usize| f64::from(maps.atlas_a[4 * (y * 256 + x % 256) + 2]);
            (0..256)
                .map(|y| (at(x, y) - at(x + 1, y)).abs())
                .sum::<f64>()
        };
        let usual = (0..255).map(step).fold(0., f64::max);
        assert!(step(255) <= usual, "{id}: {} against {usual}", step(255));
    }
}

/// Plates and swells that started at shared heights lined up around the stem,
/// the map's repeats beside them, and a hemlock looked wrapped in rings.
#[test]
fn bark_never_lines_up_around_a_stem() {
    let preset = |id: &str| Preset::from_id(id).unwrap().parameters().material;
    let hemlock = MaterialParams {
        ridge_scale: 0.0179,
        plate_scale: 0.0945,
        mature_furrow_strength: 0.9,
        bark_grain_strength: 0.4,
        bark_grain_scale: 0.00848,
        ..preset("norway-spruce")
    };
    let long = MaterialParams {
        plate_stretch: 9.,
        ..hemlock.clone()
    };
    let barks = [
        ("western hemlock", hemlock),
        ("a hemlock of long plates", long),
        ("Oregon white oak", preset("oregon-white-oak")),
        ("Norway spruce", preset("norway-spruce")),
        ("Scots pine", preset("scots-pine")),
        ("Laurelin", preset("laurelin")),
        ("weeping willow", preset("weeping-willow")),
    ];
    let read = barks.map(|(name, bark)| (name, agreement(&bark)));
    println!("{read:.3?}");
    let bare = |[mean, most]: [f64; 2]| mean <= MOST && most <= AGAIN;
    assert!(read.iter().all(|(_, v)| bare(*v)), "{read:.3?}");
}

/// The bark wanders along the stem by a length. By a share of the map, a tall
/// map's plates were pressed to a third in a whole ring, and here and there it
/// ran backwards.
#[test]
fn no_ring_of_plates_is_pressed_short() {
    const STEP: f32 = 0.02;
    for (ridge, stretch) in [
        (0.018, 3.44),
        (0.018, 9.),
        (0.06, 3.44),
        (0.12, 3.44),
        (0.12, 9.),
    ] {
        let tile = bark_tile_size(ridge, stretch);
        let run = |i: usize, along: f32| {
            let turn = i as f32 / 64. * std::f32::consts::TAU;
            let uv = bark_coords_collar_cpu([turn.cos(), turn.sin()], along, 0.45, tile, 1.);
            [uv[1], uv[3]]
        };
        // How fast the map runs along the stem, in its own height: a plate is
        // drawn that many times too short. Both charts, wherever one shows.
        let wide = |[low, high]: [f32; 2], v: f32| [low.min(v), high.max(v)];
        let (mut ring, mut place) = ([f32::MAX, f32::MIN], [f32::MAX, f32::MIN]);
        for k in 0..1500 {
            let along = k as f32 * STEP;
            let mut mean = 0.;
            for i in 0..64 {
                let (from, to) = (run(i, along), run(i, along + STEP));
                let turn = i as f32 / 64. * std::f32::consts::TAU;
                let second = bark_blend_cpu([turn.cos(), turn.sin()]);
                for (chart, weight) in [1. - second, second].into_iter().enumerate() {
                    let speed = (to[chart] - from[chart]) * tile[1] / STEP;
                    mean += weight * speed / 64.;
                    if weight > 0.05 {
                        place = wide(place, speed);
                    }
                }
            }
            ring = wide(ring, mean);
        }
        println!("{tile:?}: a ring {ring:.2?}, a place {place:.2?}");
        assert!(ring[0] > 0.75 && ring[1] < 1.3, "{tile:?}: {ring:?}");
        assert!(place[0] > 0.4 && place[1] < 1.7, "{tile:?}: {place:?}");
    }
}

/// A fissure's floor lies level across: a crest two texels wide along it once
/// drew a pale line down every fissure, and beads on a coarser map.
#[test]
fn no_crest_runs_along_a_fissures_floor() {
    let material = Preset::from_id("scots-pine").unwrap().parameters().material;
    for edge in [1024usize, 512] {
        let maps = bake_bark_maps(
            &BarkBakeInputs::from_material(&material),
            edge as u32,
            false,
        );
        let at = |x: usize, y: usize| maps.atlas_a[4 * (y * edge + x % edge) + 2];
        let crest = |x: usize, y: usize| {
            let low = |from: usize| (from..from + 3).map(|x| at(x, y)).min().unwrap();
            at(x + 3, y).saturating_sub(low(x).max(low(x + 4)))
        };
        let crests = (0..edge * edge).filter(|k| crest(k % edge, k / edge) > 30);
        // A few stand where a fissure turns level or two meet.
        let along = crests.count() as f64 / edge as f64;
        assert!(
            along < 0.1,
            "{edge}: crests {along:.2} times as long as the map"
        );
    }
}
