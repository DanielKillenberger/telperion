//! The twigs a coarse step leaves out of its wood, drawn as fewer, thicker
//! ones: in each group's box the longest twig stays where it is and takes the
//! width of all of them, so a bare crown keeps its haze of twigs.
use super::{boxes::boxes, cover::Cover, StepWood};
use crate::{
    math::{Transcendental, Vec3},
    surface::Curve,
};

/// The stretch of a run between two of its points.
struct Stretch {
    ends: [Vec3; 2],
    radii: [f64; 2],
    run: usize,
    sky: f64,
}

impl Stretch {
    fn length(&self) -> f64 {
        self.ends[0].distance(self.ends[1])
    }
}

/// One twig that stands for all in its box.
pub(super) struct Stick {
    ends: [Vec3; 2],
    /// Half the width that covers what the twigs of the box covered.
    half: f64,
    /// The mean radius those twigs had, which their bark's age is read by.
    radius: f64,
    sky: f64,
}

/// Every run's stretches above the ground, but for those `kept` draws.
fn stretches(curve: &Curve, kept: impl Fn(f64) -> bool) -> Vec<Stretch> {
    let mut out = Vec::new();
    for (run, r) in curve.runs.iter().enumerate() {
        if kept(r.largest_radius) {
            continue;
        }
        for pair in curve.run_points(r).windows(2) {
            let ends = [pair[0].centre, pair[1].centre];
            if ends[0].y.max(ends[1].y) > 0.0 {
                out.push(Stretch {
                    ends,
                    radii: [pair[0].radius, pair[1].radius],
                    run,
                    sky: f64::from(pair[1].sky_visibility),
                });
            }
        }
    }
    out
}

/// Covers all the wood of a tree, at its own width.
pub(super) fn cover_wood(curve: &Curve, cover: &mut Cover) {
    for s in stretches(curve, |_| false) {
        cover.stroke(s.ends[0], s.ends[1], s.radii);
    }
}

/// The twigs thinner than `min_radius`, one for each box `size` across.
pub(super) fn sticks(curve: &Curve, min_radius: f64, size: f64) -> Vec<Stick> {
    let all = stretches(curve, |radius| radius >= min_radius);
    let middles: Vec<Vec3> = all.iter().map(|s| s.ends[0].lerp(s.ends[1], 0.5)).collect();
    let (mut order, groups) = boxes(&middles, size);
    groups
        .into_iter()
        .map(|g| {
            let group = &mut order[g];
            group.sort_unstable();
            stick(&all, group, size)
        })
        .collect()
}

/// The longest run in the box, from where it comes in to as far out as any.
fn stick(all: &[Stretch], group: &[u32], size: f64) -> Stick {
    let at = |i: u32| &all[i as usize];
    let chord = |run: &[u32]| [at(run[0]).ends[0], at(run[run.len() - 1]).ends[1]];
    let long = |run: &[u32]| {
        let [a, b] = chord(run);
        a.distance_squared(b)
    };
    let mut ends = group
        .chunk_by(|&a, &b| at(a).run == at(b).run)
        .max_by(|a, b| long(a).total_cmp(&long(b)))
        .map_or([Vec3::ZERO; 2], chord);
    // It reaches as far out as any twig there, so no box loses its tips.
    let out = (ends[1] - ends[0]).normalized();
    let past = |&i: &u32| (at(i).ends[1] - ends[1]).dot(out);
    ends[1] += out * group.iter().map(past).fold(0.0, f64::max);
    let (mut length, mut area, mut sky) = (0.0, 0.0, 0.0);
    for &i in group {
        let s = at(i);
        length += s.length();
        area += s.length() * (s.radii[0] + s.radii[1]) / 2.0;
        sky += s.length() * s.sky;
    }
    let length = length.max(1e-12);
    Stick {
        ends,
        // A box whose twigs are all short stubs does not swell into a ball.
        half: area / ends[0].distance(ends[1]).max(size / 2.0),
        radius: area / length,
        sky: sky / length,
    }
}

/// Covers the sticks, `wide` times their width.
pub(super) fn cover_sticks(sticks: &[Stick], wide: f64, cover: &mut Cover) {
    for s in sticks {
        // Three sides show, on average over a turn, this share of the width.
        let half = s.half * wide * 3.0 * 3f64.sqrt() / (2.0 * std::f64::consts::PI);
        cover.stroke(s.ends[0], s.ends[1], [half, half]);
    }
}

/// Writes the sticks after the wood `out` holds, three sides each.
pub(super) fn write(sticks: &[Stick], wide: f64, out: &mut StepWood) {
    for s in sticks {
        let along = (s.ends[1] - s.ends[0]).normalized();
        let side = along.perpendicular();
        let other = along.cross(side);
        let first = out.radii.len() as u32;
        for end in s.ends {
            for k in 0..3 {
                let turn = std::f64::consts::TAU * f64::from(k) / 3.0;
                let out_ward = side * turn.cos_fixed() + other * turn.sin_fixed();
                super::push(&mut out.positions, end + out_ward * (s.half * wide));
                super::push_normal(&mut out.normals, out_ward);
                out.radii.push(s.radius as f32);
                out.sky_visibility.push((s.sky * 255.0).round() as u8);
            }
        }
        for k in 0..3 {
            let (a, b) = (first + k, first + (k + 1) % 3);
            out.indices.extend([a, b, a + 3, b, b + 3, a + 3]);
        }
    }
}
