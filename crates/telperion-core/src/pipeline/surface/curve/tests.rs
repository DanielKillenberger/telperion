use super::*;
use crate::pipeline::{executor, grown_envelope, Inputs};
use crate::presets::{Preset, CATALOGUE, IN_WORK};

/// Every values preset's clothed skeleton, its surface rows and its name.
fn trees() -> Vec<(&'static str, Tree, f64, SurfaceParams)> {
    CATALOGUE
        .iter()
        .chain(IN_WORK)
        .map(|&(_, id, _, _)| {
            let mut family = Preset::from_id(id).unwrap().parameters();
            family.age = family.age.min(20.0);
            let x = executor::grow(&family).unwrap().expansion().unwrap();
            let tree = x.tree().clone();
            let inputs = Inputs::of(&family, grown_envelope(&tree));
            (id, tree, inputs.surface.height, inputs.surface.params)
        })
        .collect()
}

/// The curve carries the whole wood: the sweep's rings, drawn from the curve
/// alone, are the sweep's own to the bit at every run's side count (fn-362),
/// its shaped leaf-base cells included.
#[test]
fn every_presets_rings_are_drawn_from_its_curve_to_the_bit() {
    let _turn = crate::one_tree::turn();
    for (id, tree, height, params) in trees() {
        let mesh = build(&tree, height, &params).unwrap();
        let (runs, along) = (mesh.runs, mesh.along);
        let kept: Vec<u16> = mesh.chunks.iter().flat_map(|c| c.coords.clone()).collect();
        let mesh = mesh.flattened();
        let curve = curve(&tree, height, &params).unwrap();
        let (positions, coords) = curve.rings(segments(&params)).unwrap();
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(positions.len(), mesh.positions.len(), "{id}: vertex count");
        assert!(
            bits(&positions) == bits(&mesh.positions),
            "{id}: positions differ"
        );
        // The wood keeps its coords encoded; the curve's encode to them.
        let encoded = coords.as_chunks::<2>().0.iter().flat_map(|c| {
            let [d, angle] = c.map(f64::from);
            encode::coord(d, angle, along)
        });
        assert!(encoded.eq(kept), "{id}: coords differ");
        assert_eq!(curve.runs.len(), runs, "{id}: runs");
        if id == "date-palm" {
            assert!(
                !curve.sections.is_empty(),
                "the palm's leaf bases are shaped runs"
            );
        }
    }
}

/// Clusters tile every run with shared ends, hold every ring in their
/// sphere and keep a monotone error ladder that is zero at full detail.
#[test]
fn clusters_bound_every_ring_and_their_ladder_rises() {
    for (id, tree, height, params) in trees() {
        let curve = curve(&tree, height, &params).unwrap();
        for (r, run) in curve.runs.iter().enumerate() {
            let mut next = run.first;
            for c in curve.clusters.iter().filter(|c| c.run as usize == r) {
                assert_eq!(c.first, next, "{id}: clusters tile run {r}");
                assert!(c.count as usize <= CLUSTER && c.count >= 2 || run.count == 1);
                next = c.first + c.count - 1;
                assert_eq!(c.errors[0], 0.0);
                assert!(c.errors.windows(2).all(|w| w[0] <= w[1]), "{id}: ladder");
                for p in &curve.points[c.first as usize..(c.first + c.count) as usize] {
                    assert!(p.centre.distance(c.centre) + p.radius <= c.reach * (1.0 + 1e-9));
                }
            }
            assert_eq!(next, run.first + run.count - 1, "{id}: run {r} covered");
        }
    }
}

/// The 32-byte point: rings drawn from the packed curve stand within the
/// error the packing states: the octahedral frame's 1e-6 radians on the
/// run's radius, plus float32's rounding of a position (2 units in the last
/// place, 2.4e-7 of its distance from the origin).
#[test]
fn packed_points_stand_within_their_stated_error() {
    let _turn = crate::one_tree::turn();
    for (id, tree, height, params) in trees() {
        let curve = curve(&tree, height, &params).unwrap();
        let segments = segments(&params);
        let (exact, _) = curve.rings(segments).unwrap();
        let (packed, _) = curve.as_packed().rings(segments).unwrap();
        let (mut worst, mut share, mut at) = (0.0f64, 0.0f64, 0);
        for run in &curve.runs {
            let points = curve.run_points(run);
            let largest = points.iter().map(|p| p.radius).fold(0.0, f64::max);
            let lobe = curve.lobe();
            let vertices = points.len() * run.sides(segments) + 2;
            for v in at..at + vertices {
                let e = |k: usize| f64::from(exact[v * 3 + k]);
                let d = (0..3)
                    .map(|k| (e(k) - f64::from(packed[v * 3 + k])).powi(2))
                    .sum::<f64>()
                    .sqrt();
                let far = (0..3).map(|k| e(k) * e(k)).sum::<f64>().sqrt();
                let stated = 1e-6 * largest * lobe + 2.4e-7 * far.max(1.0);
                worst = worst.max(d);
                share = share.max(d / stated);
            }
            at += vertices;
        }
        eprintln!("{id}: packed off by at most {worst:.2e} m, {share:.2} of the stated error");
        assert!(share <= 1.0, "{id}: {share}");
    }
}

/// A cap under three (fn-351 review): a run is never cut with fewer than
/// three sides (`build::sides`), so the rings at caps 0 to 2 are the
/// three-sided rings, those at three, and nothing indexes past the rounds.
#[test]
fn a_cap_under_three_draws_three_sided_rings() {
    use crate::tree::Node;
    let tree = Tree {
        nodes: (0..3)
            .map(|i| Node {
                position: Vec3::new(0.0, i as f64 * 4.0, 0.0),
                parent: (i > 0).then(|| i - 1),
                radius: 1.0 / (i + 1) as f64,
                start_radius: 1.0,
                ..Node::root()
            })
            .collect(),
        ..Tree::default()
    };
    let params = SurfaceParams {
        radial_segments: 8,
        ..SurfaceParams::default()
    };
    let curve = curve(&tree, 24.0, &params).unwrap();
    assert!(!curve.runs.is_empty());
    let (three, _) = curve.rings(3).unwrap();
    let vertices: usize = (curve.runs.iter())
        .map(|r| curve.run_points(r).len() * 3 + 2)
        .sum();
    assert_eq!(three.len(), vertices * 3);
    for cap in 0..3 {
        assert!(curve.runs.iter().all(|r| r.sides(cap) == 3), "cap {cap}");
        let (rings, _) = curve.rings(cap).unwrap();
        assert_eq!(rings, three, "cap {cap}");
    }
}

#[test]
fn nonterminal_fillet_clusters_keep_the_runs_tip_flag_and_span_mask() {
    let family = Preset::DatePalm.parameters();
    let curve = executor::grow(&family)
        .unwrap()
        .expansion()
        .unwrap()
        .mesh()
        .unwrap()
        .curve;
    let links = curve.shoot_links();
    let mut checked = 0;
    for (c, words) in curve.clusters.iter().zip(curve.packed_clusters()) {
        let Some((_, fillet)) = curve.cluster_fillet(c) else {
            continue;
        };
        let run = &curve.runs[c.run as usize];
        let tip = links[c.run as usize] & (1 << 31);
        if c.first + c.count == run.first + run.count || tip == 0 {
            continue;
        }
        assert_eq!(words[10] & (1 << 31), tip);
        let points = &curve.points[c.first as usize..(c.first + c.count) as usize];
        for (i, pair) in points.windows(2).enumerate() {
            assert_eq!(
                words[10] & (1 << i) != 0,
                fillet.overlaps(pair[0].along, pair[1].along)
            );
        }
        checked += 1;
    }
    assert!(
        checked > 0,
        "fixture must exercise a living end beyond a fillet"
    );
}
