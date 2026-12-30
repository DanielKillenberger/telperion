//! `Curve::coarse_prefix` (fn-389 R3): closed tubes only, every vertex
//! owned by a run thick enough, and fewer triangles as the threshold rises.
use std::collections::HashMap;

use crate::math::Vec3;
use crate::pipeline::{self, surface::Curve, Request};
use crate::presets::Preset;
use crate::Error;

fn curve(preset: Preset) -> Curve {
    let mut f = preset.parameters();
    f.age = 40.0;
    let request = Request {
        curve: true,
        ..Request::default()
    };
    pipeline::build(&f, request).unwrap().outputs.curve.unwrap()
}

#[test]
fn coarse_parameters_off_their_range_are_refused() {
    let c = Curve::default();
    for (r, e) in [
        (-0.01, 0.01),
        (f64::NAN, 0.01),
        (f64::INFINITY, 0.01),
        (0.0, 0.0),
        (0.0, -1.0),
        (0.0, f64::NAN),
    ] {
        assert!(
            matches!(c.coarse_prefix(r, e), Err(Error::InvalidInput(_))),
            "{r} {e}"
        );
    }
    assert_eq!(c.coarse_prefix(0.0, 0.01).unwrap().mesh.radii.len(), 0);
}

#[test]
fn coarse_wood_is_closed_tubes_of_the_thick_runs() {
    for preset in [Preset::OregonWhiteOak, Preset::NorwaySpruce] {
        let curve = curve(preset);
        let mut report = format!("{preset:?}:");
        let mut last = usize::MAX;
        for (min, error) in [(0.0, 0.005), (0.0, 0.02), (0.03, 0.02), (0.06, 0.02)] {
            let w = curve.coarse_prefix(min, error).unwrap();
            let m = &w.mesh;
            let vertices = m.radii.len();
            assert!(m.ribbons.is_empty() && m.scale == 1.0);
            assert_eq!(m.positions.len(), 3 * vertices);
            assert_eq!(m.normals.len(), 3 * vertices);
            assert_eq!(w.vertex_runs.len(), vertices);
            assert!(m.indices.iter().all(|&i| (i as usize) < vertices));
            for n in m.normals.chunks_exact(3) {
                let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                assert!((l - 1.0).abs() < 1e-3, "{preset:?}: normal {l}");
            }
            for &r in &w.vertex_runs {
                assert!(curve.runs[r as usize].largest_radius >= min);
            }
            let triangles = m.indices.len() / 3;
            report += &format!(" ({min} m, {error} m) {triangles} tris;");
            if error == 0.02 {
                assert!(triangles <= last, "{preset:?}: {triangles} after {last}");
                last = triangles;
            }
        }
        let fine = curve.coarse_prefix(0.0, 0.005).unwrap().mesh.indices.len();
        let coarse = curve.coarse_prefix(0.03, 0.02).unwrap().mesh.indices.len();
        assert!(
            coarse > 0 && coarse * 4 < fine,
            "{preset:?}: {coarse} of {fine}"
        );
        println!("{report}");
    }
}

#[test]
fn a_wood_level_leaves_out_only_what_stands_within_its_error() {
    assert!(Curve::default().wood_level(0.0).is_err());
    for preset in [Preset::OregonWhiteOak, Preset::NorwaySpruce] {
        let curve = curve(preset);
        let mut finer = usize::MAX;
        for error in [0.01, 0.03, 0.09] {
            let level = curve.wood_level(error).unwrap();
            let closed = curve.coarse_prefix(0.0, error).unwrap().mesh.indices.len();
            let mut drawn = vec![false; curve.runs.len()];
            for &run in &level.vertex_runs {
                drawn[run as usize] = true;
            }
            for (run, _) in curve.runs.iter().zip(&drawn).filter(|(_, d)| !**d) {
                let points = &curve.points[run.first as usize..(run.first + run.count) as usize];
                assert!(run.parent != u32::MAX && run.largest_radius < error);
                for p in points {
                    assert!(p.centre.distance(points[0].centre) < 2.0 * error);
                }
            }
            let indices = level.mesh.indices.len();
            assert!(
                drawn.contains(&false),
                "{preset:?} {error}: nothing left out"
            );
            assert!(
                indices < finer && indices < closed,
                "{preset:?} {error}: {indices}"
            );
            finer = indices;
        }
    }
}

#[test]
fn coarse_prefix_refuses_error_below_tessellation_precision() {
    let curve = curve(Preset::OregonWhiteOak);
    assert!(matches!(
        curve.coarse_prefix(0.0, 1e-6),
        Err(Error::InvalidInput(msg)) if msg.contains("tessellation precision")
    ));
}

#[test]
fn coarse_wood_tubes_are_watertight_with_zero_boundary_edges() {
    for preset in [Preset::OregonWhiteOak, Preset::NorwaySpruce] {
        let curve = curve(preset);
        let wood = curve.coarse_prefix(0.03, 0.02).unwrap();
        let indices = &wood.mesh.indices;
        assert!(!indices.is_empty(), "{preset:?}: expected coarse triangles");
        assert_eq!(indices.len() % 3, 0);
        let mut edge_counts: HashMap<(u32, u32), u32> = HashMap::with_capacity(indices.len());
        for tri in indices.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]];
            assert!(
                a != b && b != c && c != a,
                "{preset:?}: degenerate triangle {tri:?}"
            );
            for (u, v) in [(a, b), (b, c), (c, a)] {
                let key = if u < v { (u, v) } else { (v, u) };
                *edge_counts.entry(key).or_insert(0) += 1;
            }
        }
        let unmatched: Vec<_> = edge_counts
            .into_iter()
            .filter(|&(_, count)| count != 2)
            .take(5)
            .collect();
        assert!(
            unmatched.is_empty(),
            "{preset:?}: non-watertight edges (expected count 2): {unmatched:?}"
        );
    }
}

/// A tube's lids face out of it, the one at its foot against the way the wood
/// grows and the one at its end along it. A lid is a fan: only its middle comes
/// first in every triangle that has it, and the ring it closes comes before it.
#[test]
fn a_lid_faces_out_of_its_tube() {
    let mut f = Preset::SilverBirch.parameters();
    f.age = 20.0;
    let request = Request {
        curve: true,
        ..Request::default()
    };
    let curve = pipeline::build(&f, request).unwrap().outputs.curve.unwrap();
    let levels = [0.01, 0.03, 0.09].map(|error| curve.wood_level(error).unwrap());
    let full = curve.coarse_prefix(0.0, 0.005).unwrap();
    for (level, wood) in std::iter::once(&full).chain(&levels).enumerate() {
        let m = &wood.mesh;
        let at = |i: u32| {
            let p = &m.positions[3 * i as usize..][..3];
            Vec3::new(p[0].into(), p[1].into(), p[2].into())
        };
        let mut fans: Vec<Vec<[u32; 3]>> = vec![Vec::new(); m.radii.len()];
        let mut walls = fans.clone();
        for t in m.indices.as_chunks::<3>().0 {
            for &i in t {
                let of = if i == t[0] && t[0] > t[1].max(t[2]) {
                    &mut fans
                } else {
                    &mut walls
                };
                of[i as usize].push(*t);
            }
        }
        // How many lids at a foot and at an end, and how many of each face in.
        let (mut lids, mut inward) = ([0; 2], [0; 2]);
        for (middle, fan) in fans.iter().enumerate() {
            if fan.len() < 3 || !walls[middle].is_empty() {
                continue;
            }
            let middle = middle as u32;
            let out = fan.iter().fold(Vec3::ZERO, |sum, t| {
                sum + (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0]))
            });
            let ring = fan.iter().map(|t| t[1]).collect::<Vec<_>>();
            // The tube's next ring, which its walls lead to.
            let next = ring.iter().flat_map(|&i| &walls[i as usize]).flatten();
            let next = next.filter(|i| **i != middle && !ring.contains(i));
            let (mut body, mut along, mut count) = (Vec3::ZERO, 0.0, 0.0);
            for &i in next {
                body = body + at(i) - at(middle);
                along += f64::from(m.coords[2 * i as usize] - m.coords[2 * middle as usize]);
                count += 1.0;
            }
            // A twig drawn as a spike is a fan with no tube.
            if count == 0.0 {
                continue;
            }
            let end = usize::from(along < 0.0);
            lids[end] += 1;
            inward[end] += usize::from(out.dot(body) > 0.0);
        }
        println!("level {level}: {lids:?} lids at feet and ends, {inward:?} face in");
        // The coarser levels leave the ends of thin twigs open: the farthest
        // closes the trunk's foot alone.
        let least = if level == 0 { [1000; 2] } else { [1, 0] };
        let enough = lids.iter().zip(least).all(|(&n, least)| n >= least);
        assert!(enough, "level {level}: {lids:?} lids");
        assert_eq!(inward, [0, 0], "level {level}: of {lids:?} lids");
    }
}

/// A coarse tube ends on the plane of the blade that cut it, however its limb
/// leans, and keeps its own end where wind broke it.
#[test]
fn a_coarse_tube_ends_on_the_saws_plane() {
    use crate::{mesh::GrowthSession, tree::CutTool, Solid};
    const HIGH: f64 = 2.2;
    let above = Solid::from_world([0.0; 3], 0.0, &[([0.0, HIGH, 0.0], [0.0, -1.0, 0.0])]);
    for (tool, flat) in [(CutTool::CHAINSAW, true), (CutTool::BREAK, false)] {
        let mut tree = GrowthSession::begin(Preset::OregonWhiteOak.parameters()).unwrap();
        tree.grow_to(25.0).unwrap();
        tree.cut_with(&above, &tool).unwrap();
        let curve = tree.drawn(25.0).unwrap().curve;
        let wood = curve.coarse_prefix(0.0, 0.02).unwrap();
        for face in &curve.faces {
            let own = wood
                .vertex_runs
                .iter()
                .zip(wood.mesh.positions.chunks_exact(3));
            let heights = own.filter(|(run, _)| **run == face.at);
            let past: Vec<f64> = heights.map(|(_, p)| f64::from(p[1]) - HIGH).collect();
            let on = past.iter().filter(|y| y.abs() < 1e-4).count();
            assert!(!flat || past.iter().all(|y| *y < 1e-4), "run {}", face.at);
            assert_eq!(flat, on >= 4, "run {}: {on} on the plane", face.at);
        }
    }
}
