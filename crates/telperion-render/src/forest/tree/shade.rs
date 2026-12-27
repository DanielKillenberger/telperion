//! The gathered twigs in a tree's coarse wood, which its shadow and the
//! water's reflection of it are drawn from: no leaf stands for them there.
use std::f64::consts::TAU;

use telperion_core::{math::Vec3, steps::TwigStick};

use crate::forest::arena::{pack_low, WoodVertex};

/// Appends `twigs` to the coarse wood of a tree. `run_to_limb` holds the limb
/// of each run.
pub(super) fn shade(
    twigs: &[TwigStick],
    run_to_limb: &[u32],
    vertices: &mut Vec<WoodVertex>,
    indices: &mut Vec<u32>,
) {
    for twig in twigs {
        let limb = run_to_limb.get(twig.run as usize).copied().unwrap_or(0);
        let first = vertices.len() as u32;
        vertices.extend(corners(twig, limb));
        for [a, b] in [[0, 1], [1, 2], [2, 0]] {
            indices.extend([a, b, a + 3, b, b + 3, a + 3].map(|i| first + i));
        }
    }
}

/// Three flat sides, as wide on average over a turn as the twig is drawn.
fn corners(twig: &TwigStick, limb: u32) -> impl Iterator<Item = WoodVertex> {
    let [foot, tip] = twig.ends;
    let along = (tip - foot).normalized();
    let up = match along.y.abs() > 0.9 {
        true => Vec3::new(1.0, 0.0, 0.0),
        false => Vec3::new(0.0, 1.0, 0.0),
    };
    let across = up.cross(along).normalized();
    let beside = along.cross(across);
    let out = twig.half * TAU / 27.0_f64.sqrt();
    let word = 0xFF0000 & ((twig.sky * 255.0).round() as u32) << 16 | limb & 0xFFFF;
    let radius = twig.radius;
    let ends = [(foot, 0.0), (tip, foot.distance(tip))];
    ends.into_iter().flat_map(move |(end, run)| {
        (0..3).map(move |side| {
            let angle = TAU * f64::from(side) / 3.0;
            let n = across * angle.cos() + beside * angle.sin();
            let p = end + n * out;
            let bits = |v: f64| (v as f32).to_bits();
            let [ny, nz] = [pack_low(n.y as f32, 127), pack_low(n.z as f32, 0)];
            let [x, y, z] = [p.x, p.y, p.z].map(bits);
            let chart = [run, angle, radius].map(bits);
            [
                x,
                y,
                z,
                bits(n.x),
                ny,
                nz,
                chart[0],
                chart[1],
                chart[2],
                0,
                word,
            ]
        })
    })
}
