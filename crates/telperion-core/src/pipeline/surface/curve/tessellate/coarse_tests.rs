//! `Curve::coarse_prefix` (fn-389 R3): closed tubes only, every vertex
//! owned by a run thick enough, and fewer triangles as the threshold rises.
use std::collections::HashMap;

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
