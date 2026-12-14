#![cfg(feature = "geometry")]
//! Quantitative and structural regression tests for `organic-sympodial-twigs` (R2).
//!
//! Verifies across Japanese Maple, Oregon White Oak, Silver Birch, European Beech,
//! Weeping Willow, and Norway Spruce (plus full catalogue contact checks):
//! 1. Non-zero mid-shoot organic curvature measured from the true twig attachment
//!    seat (never the bearer endpoint) and bounded natural tortuosity (no straight
//!    wire rods, no corkscrews, no polygonal kinks > 18 deg).
//! 2. Exact `< 0.5 mm` twig-to-bearer AND leaf-to-twig spatial contact across all
//!    catalogue presets at both full (`floor = 0.0`) and coarse (`floor = 0.014`) detail.
//! 3. Bounded wood vertex, triangle, and curve-point footprint at both full detail
//!    (`floor = 0.0`) and coarse LOD (`floor = 0.014`), preserving exact zero-growth
//!    coarse curve-point baselines.
//! 4. Exact deterministic repeatability for seeded runs.

use std::collections::HashMap;
use telperion_core::{
    foliage::transform_point,
    math::Vec3,
    pipeline::{self, Detail, Request},
    presets::{Preset, CATALOGUE},
    surface::{Curve, CurvePoint, Viewer},
    tree::{NodeKind, Tree},
};

const HERO_SPECIES: [Preset; 6] = [
    Preset::JapaneseMaple,
    Preset::OregonWhiteOak,
    Preset::SilverBirch,
    Preset::EuropeanBeech,
    Preset::WeepingWillow,
    Preset::NorwaySpruce,
];

#[derive(Debug, Clone, Copy)]
struct CurvatureStats {
    primary_twigs: usize,
    secondary_twigs: usize,
    secondary_curved: usize,
    median_bow_ratio: f64,
    p90_bow_ratio: f64,
    median_tortuosity: f64,
    p90_tortuosity: f64,
    max_joint_turn_deg: f64,
    max_cubic_eighth_deg: f64,
}

fn degrees(a: Vec3, b: Vec3) -> f64 {
    let la = a.length();
    let lb = b.length();
    if la <= 1e-12 || lb <= 1e-12 {
        return 0.0;
    }
    (a.dot(b) / (la * lb)).clamp(-1.0, 1.0).acos().to_degrees()
}

fn tangent(p: &CurvePoint) -> Vec3 {
    p.normal.cross(p.binormal)
}

fn pos_key(p: Vec3) -> [u64; 3] {
    [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]
}

/// Compute `(bow_ratio, tortuosity)` for a shoot polyline starting at its true
/// attachment seat (`pts[0]`). Returns `None` for degenerate or too-short shoots.
fn polyline_bow_and_tortuosity(pts: &[Vec3]) -> Option<(f64, f64)> {
    if pts.len() < 3 {
        return None;
    }
    let mut path_len = 0.0;
    for w in pts.windows(2) {
        path_len += w[0].distance(w[1]);
    }
    let a = pts[0];
    let b = *pts.last()?;
    let chord = b - a;
    let chord_len = chord.length();
    if path_len < 0.15 || chord_len < 1e-6 {
        return None;
    }
    let chord_u = chord * (1.0 / chord_len);
    let mut max_perp = 0.0_f64;
    for &p in &pts[1..pts.len() - 1] {
        let rel = p - a;
        let proj = rel.dot(chord_u);
        let perp = (rel - chord_u * proj).length();
        max_perp = max_perp.max(perp);
    }
    Some((max_perp / path_len, path_len / chord_len))
}

fn measure_twig_curvature(tree: &Tree, curve: &Curve) -> CurvatureStats {
    let mut into = HashMap::new();
    for run in &curve.runs {
        for pair in curve.run_points(run).windows(2) {
            into.insert(pos_key(pair[1].centre), (pair[0], pair[1]));
        }
    }

    // Group primary and secondary twig nodes by their `branch` id.
    // A primary twig's first emitted node (`node.branch`) sits directly at the
    // twig's attachment seat on the bearer span (`pts[0]`), unless `pts[0]`
    // coincided with `root_parent.position` (in which case `push_twig_chain`
    // skipped `idx == 0` and the emitted curve segment entering `branch_root`
    // starts at `root_parent.position`). Never prepend a displaced bearer
    // endpoint before the twig's actual attachment seat.
    let mut primaries: HashMap<u32, Vec<Vec3>> = HashMap::new();
    let mut secondaries: HashMap<u32, usize> = HashMap::new();
    for node in &tree.nodes {
        if node.kind != NodeKind::Twig {
            continue;
        }
        let branch_root = &tree.nodes[node.branch as usize];
        let Some(root_parent_idx) = branch_root.parent else {
            continue;
        };
        if tree.nodes[root_parent_idx as usize].kind == NodeKind::Twig {
            *secondaries.entry(node.branch).or_insert(0) += 1;
            continue;
        }
        let entry = primaries.entry(node.branch).or_insert_with(|| {
            let root_parent_pos = tree.nodes[root_parent_idx as usize].position;
            let starts_at_parent = into
                .get(&pos_key(branch_root.position))
                .is_some_and(|&(a, _)| a.centre.distance(root_parent_pos) < 1e-9);
            if starts_at_parent {
                vec![root_parent_pos]
            } else {
                Vec::new()
            }
        });
        entry.push(node.position);
    }
    let secondary_twigs = secondaries.len();
    let secondary_curved = secondaries.values().filter(|&&n| n >= 2).count();

    let mut bows = Vec::with_capacity(primaries.len());
    let mut torts = Vec::with_capacity(primaries.len());
    for pts in primaries.values() {
        if let Some((bow, tort)) = polyline_bow_and_tortuosity(pts) {
            bows.push(bow);
            torts.push(tort);
        }
    }
    bows.sort_by(f64::total_cmp);
    torts.sort_by(f64::total_cmp);

    let mut max_joint = 0.0_f64;
    let mut max_eighth = 0.0_f64;
    for node in &tree.nodes {
        if node.kind != NodeKind::Twig {
            continue;
        }
        let p = &tree.nodes[node.parent.unwrap() as usize];
        let Some(&(a, b)) = into.get(&pos_key(node.position)) else {
            continue;
        };
        let d = b.centre - a.centre;
        let (ta, tb) = (tangent(&a) * d.length(), tangent(&b) * d.length());
        let at = |t: f64| {
            a.centre + d * (t * t * (3. - 2. * t)) + (ta * (1. - t) - tb * t) * (t * (1. - t))
        };
        let mut prev = tangent(&a);
        for k in 0..8 {
            let chord = at(f64::from(k + 1) / 8.) - at(f64::from(k) / 8.);
            if k > 0 {
                max_eighth = max_eighth.max(degrees(prev, chord));
            }
            prev = chord;
        }
        let inside = p.kind == NodeKind::Twig
            && p.branch == node.branch
            && tree.nodes[p.parent.unwrap() as usize].kind == NodeKind::Twig;
        if let (true, Some(&(_, end))) = (inside, into.get(&pos_key(p.position))) {
            max_joint = max_joint.max(degrees(tangent(&end), tangent(&a)));
        }
    }

    let q = |v: &[f64], p: f64| {
        if v.is_empty() {
            0.0
        } else {
            v[((v.len() - 1) as f64 * p) as usize]
        }
    };
    CurvatureStats {
        primary_twigs: bows.len(),
        secondary_twigs,
        secondary_curved,
        median_bow_ratio: q(&bows, 0.5),
        p90_bow_ratio: q(&bows, 0.9),
        median_tortuosity: q(&torts, 0.5),
        p90_tortuosity: q(&torts, 0.9),
        max_joint_turn_deg: max_joint,
        max_cubic_eighth_deg: max_eighth,
    }
}

#[test]
fn straight_shoot_control_scores_zero_bow_and_unit_tortuosity() {
    // A perfectly straight 0.50 m twig attached 0.05 m along a perpendicular
    // bearer must score 0.0 bow and 1.0 tortuosity (never inflated by the
    // bearer endpoint).
    let straight_from_seat = [
        Vec3::new(0.05, 0.0, 0.0),
        Vec3::new(0.05, 0.25, 0.0),
        Vec3::new(0.05, 0.50, 0.0),
    ];
    let (bow, tort) = polyline_bow_and_tortuosity(&straight_from_seat).unwrap();
    assert!(bow.abs() < 1e-12, "straight shoot bow was {bow}");
    assert!((tort - 1.0).abs() < 1e-12, "straight shoot tort was {tort}");

    // Demonstrate that prepending a bearer endpoint at (0, 0, 0) would falsely
    // inflate curvature on the exact same straight shoot.
    let with_bearer_endpoint = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.05, 0.0, 0.0),
        Vec3::new(0.05, 0.25, 0.0),
        Vec3::new(0.05, 0.50, 0.0),
    ];
    let (fake_bow, fake_tort) = polyline_bow_and_tortuosity(&with_bearer_endpoint).unwrap();
    assert!(fake_bow > 0.08 && fake_tort > 1.08);
}

#[test]
fn organic_twig_curvature_and_smoothness_across_species() {
    for preset in HERO_SPECIES {
        let mut f = preset.parameters();
        f.age = 40.0;
        f.skeleton.seed = 42;
        let built = pipeline::build(&f, Request::drawn()).unwrap();
        let curve = built.outputs.curve.as_ref().unwrap();
        let stats = measure_twig_curvature(&built.skeleton.tree, curve);

        assert!(
            stats.primary_twigs >= 100,
            "{preset:?}: expected >= 100 multi-segment primary twigs, got {}",
            stats.primary_twigs
        );
        // Zero harsh polygonal kinks anywhere on any species.
        assert!(
            stats.max_joint_turn_deg <= 18.0 + 1e-6,
            "{preset:?}: joint turn {} deg exceeds 18 deg",
            stats.max_joint_turn_deg
        );
        assert!(
            stats.max_cubic_eighth_deg <= 18.0,
            "{preset:?}: cubic eighth turn {} deg exceeds 18 deg",
            stats.max_cubic_eighth_deg
        );

        // Broadleaf and weeping species must show genuine mid-shoot organic bow
        // measured strictly from the twig seat (far above ruler-straight wires)
        // without corkscrews.
        let (min_med_bow, max_med_tort, max_p90_tort) = match preset {
            Preset::NorwaySpruce => (0.008, 1.15, 1.30),
            Preset::SilverBirch | Preset::WeepingWillow => (0.075, 1.45, 1.85),
            _ => (0.045, 1.25, 1.55),
        };
        assert!(
            stats.median_bow_ratio >= min_med_bow,
            "{preset:?}: median bow ratio {:.4} below organic minimum {min_med_bow:.4} (stats={stats:?})",
            stats.median_bow_ratio
        );
        assert!(
            stats.median_tortuosity > 1.001 && stats.median_tortuosity <= max_med_tort,
            "{preset:?}: median tortuosity {:.4} out of natural bounds (1.001, {max_med_tort}] (stats={stats:?})",
            stats.median_tortuosity
        );
        assert!(
            stats.p90_tortuosity <= max_p90_tort,
            "{preset:?}: p90 tortuosity {:.4} indicates corkscrewing > {max_p90_tort} (stats={stats:?})",
            stats.p90_tortuosity
        );
        // Broadleaf secondary sub-twigs must also curve (multi-segment, not 1-stick needles).
        if matches!(
            preset,
            Preset::JapaneseMaple | Preset::OregonWhiteOak | Preset::EuropeanBeech
        ) {
            assert!(
                stats.secondary_twigs >= 100 && stats.secondary_curved * 2 >= stats.secondary_twigs,
                "{preset:?}: expected >= 50% multi-segment secondary sub-twigs, got {}/{}",
                stats.secondary_curved,
                stats.secondary_twigs
            );
        }
    }
}

#[derive(Clone, Copy)]
struct Seg(Vec3, Vec3, f64, f64);

impl Seg {
    fn gap(self, p: Vec3) -> f64 {
        let Self(a, b, r, s) = self;
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared().max(1e-18)).clamp(0.0, 1.0);
        p.distance(a.lerp(b, t)) - (r + (s - r) * t)
    }
}

fn sample_hermite_edge(a: CurvePoint, b: CurvePoint, out: &mut Vec<Seg>) {
    let d = b.centre - a.centre;
    let ta = tangent(&a) * d.length();
    let tb = tangent(&b) * d.length();
    let n = if ta.distance(d) + tb.distance(d) < 1e-8 {
        1
    } else {
        16
    };
    let (mut prev, mut r) = (a.centre, a.radius);
    for i in 1..=n {
        let t = f64::from(i) / f64::from(n);
        let q = a.centre + d * (t * t * (3. - 2. * t)) + (ta * (1. - t) - tb * t) * (t * (1. - t));
        let s = a.radius + (b.radius - a.radius) * t;
        out.push(Seg(prev, q, r, s));
        (prev, r) = (q, s);
    }
}

fn sample_curve_segments(curve: &Curve) -> Vec<Seg> {
    let mut out = Vec::new();
    for run in &curve.runs {
        let pts = curve.run_points(run);
        for pair in pts.windows(2) {
            sample_hermite_edge(pair[0], pair[1], &mut out);
        }
    }
    out
}

/// Measure minimum distance between a twig's emitted first wood segment
/// centerline (`a -> b`) and its actual emitted parent run's Hermite wood
/// segments (`parent_segs`). Catches both missing/culled bearer runs and
/// twigs whose emitted wood fails to seat into their intended bearer run
/// within `0.5 mm` at either detail floor.
fn emitted_twig_to_bearer_run_gap(a: CurvePoint, b: CurvePoint, parent_segs: &[Seg]) -> f64 {
    let mut twig_segs = Vec::with_capacity(16);
    sample_hermite_edge(a, b, &mut twig_segs);
    let mut best = f64::INFINITY;
    for ts in twig_segs {
        for &ps in parent_segs {
            best = best.min(ps.gap(ts.0)).min(ps.gap(ts.1));
        }
    }
    best
}

/// Measure distance from a twig's emitted first wood segment centerline
/// (`a -> b`) to its intended bearer node cylinder (`bearer_pos, bearer_r`).
fn emitted_twig_to_bearer_node_gap(
    a: CurvePoint,
    b: CurvePoint,
    bearer_pos: Vec3,
    bearer_r: f64,
) -> f64 {
    let mut segs = Vec::with_capacity(16);
    sample_hermite_edge(a, b, &mut segs);
    segs.into_iter()
        .map(|s| Seg(s.0, s.1, 0.0, 0.0).gap(bearer_pos) - bearer_r)
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn twigs_and_leaves_maintain_exact_spatial_contact() {
    for &(_, id, _, _) in CATALOGUE {
        let preset = Preset::from_id(id).unwrap();
        let mut f = preset.parameters();
        f.age = 12.0;
        f.skeleton.seed = 42;
        for floor in [0.0, 0.014] {
            let built = pipeline::build(
                &f,
                Request {
                    detail: Detail {
                        min_wood_radius: floor,
                        foliage_prefix: 1.0,
                    },
                    ..Request::drawn()
                },
            )
            .unwrap();
            let tree = &built.skeleton.tree;
            let curve = built.outputs.curve.as_ref().unwrap();
            let leaves = &built.outputs.leaves.as_ref().unwrap().instances;
            let elem = built.outputs.element.as_ref().unwrap();
            let base = {
                let mut fb = f.clone();
                fb.age = 1.0;
                fb.traits.form.cauline_frac = 0.0;
                pipeline::build(&fb, Request::drawn())
                    .unwrap()
                    .outputs
                    .element
                    .unwrap()
            };

            let mut into: HashMap<[u64; 3], (usize, CurvePoint, CurvePoint)> = HashMap::new();
            let mut run_segs: Vec<Vec<Seg>> = Vec::with_capacity(curve.runs.len());
            for (run_idx, run) in curve.runs.iter().enumerate() {
                let mut segs_for_run = Vec::new();
                for pair in curve.run_points(run).windows(2) {
                    into.insert(pos_key(pair[1].centre), (run_idx, pair[0], pair[1]));
                    sample_hermite_edge(pair[0], pair[1], &mut segs_for_run);
                }
                run_segs.push(segs_for_run);
            }

            // 1. Every twig node has a valid parent, never thickens outward,
            // every emitted twig root sits within < 0.5 mm of BOTH its actual
            // emitted parent run in `curve` and its intended bearer node cylinder,
            // and every secondary fork starts with flared collar start_radius.
            let mut worst_twig_gap = 0.0_f64;
            let mut checked_twig_roots = 0usize;
            let mut seen_branches = std::collections::HashSet::new();
            for (i, node) in tree.nodes.iter().enumerate() {
                if node.kind != NodeKind::Twig {
                    continue;
                }
                let p_idx = node.parent.expect("twig must have parent") as usize;
                assert!(p_idx < i, "{id}: twig {i} parent {p_idx} out of order");
                let p = &tree.nodes[p_idx];
                if p.kind == NodeKind::Twig && p.branch == node.branch {
                    assert!(
                        node.radius <= p.radius * (1.0 + 1e-9),
                        "{id}: twig {i} thickened outward"
                    );
                } else if p.kind == NodeKind::Twig {
                    assert!(
                        node.start_radius >= 0.75 * p.radius,
                        "{id}: fork {i} collar below 0.75x bearer"
                    );
                }
                if seen_branches.insert(node.branch) {
                    let root = &tree.nodes[node.branch as usize];
                    let root_par_idx = root.parent.expect("twig root must have parent") as usize;
                    let root_par = &tree.nodes[root_par_idx];
                    if let Some(&(run_idx, a, b)) = into.get(&pos_key(root.position)) {
                        let parent_run = curve.runs[run_idx].parent;
                        assert_ne!(
                            parent_run,
                            u32::MAX,
                            "{id} floor {floor}: emitted twig branch {} has no emitted parent run",
                            node.branch
                        );
                        let run_gap =
                            emitted_twig_to_bearer_run_gap(a, b, &run_segs[parent_run as usize]);
                        let node_gap = emitted_twig_to_bearer_node_gap(
                            a,
                            b,
                            root_par.position,
                            root_par.radius,
                        );
                        worst_twig_gap = worst_twig_gap.max(run_gap).max(node_gap);
                        checked_twig_roots += 1;
                    }
                }
            }
            if !seen_branches.is_empty() {
                assert!(
                    checked_twig_roots > 0,
                    "{id} floor {floor}: expected emitted twig roots"
                );
            }
            assert!(
                worst_twig_gap < 0.0005,
                "{id} floor {floor}: worst twig-to-bearer gap {:.4} mm >= 0.5 mm",
                worst_twig_gap * 1000.0
            );

            // 2. Every foliage base touches emitted wood within 0.5 mm.
            let stride = 1 + *elem.indices[..base.indices.len()].iter().max().unwrap() as usize;
            let count = 1 + (*elem.indices.iter().max().unwrap() as usize) / stride;
            let roots: Vec<_> = (0..count)
                .map(|i| {
                    let first = i * stride;
                    let peg = first + base.positions.len() - 2;
                    if elem.indices.contains(&(peg as u32)) {
                        elem.positions[peg]
                    } else {
                        elem.positions[first]
                    }
                })
                .collect();
            let segs = sample_curve_segments(curve);
            let cells = |lo: [f64; 3], hi: [f64; 3]| {
                let c = |v: f64| (v / 0.25).floor() as i32;
                (c(lo[0])..=c(hi[0])).flat_map(move |x| {
                    (c(lo[1])..=c(hi[1]))
                        .flat_map(move |y| (c(lo[2])..=c(hi[2])).map(move |z| [x, y, z]))
                })
            };
            let mut grid: HashMap<[i32; 3], Vec<Seg>> = HashMap::new();
            for &s in &segs {
                let pad = s.2.max(s.3);
                let lo = [
                    s.0.x.min(s.1.x) - pad,
                    s.0.y.min(s.1.y) - pad,
                    s.0.z.min(s.1.z) - pad,
                ];
                let hi = [
                    s.0.x.max(s.1.x) + pad,
                    s.0.y.max(s.1.y) + pad,
                    s.0.z.max(s.1.z) + pad,
                ];
                for cell in cells(lo, hi) {
                    grid.entry(cell).or_default().push(s);
                }
            }
            let mut worst = 0.0_f64;
            let mut cands = Vec::new();
            for m in leaves.matrices() {
                let origin = transform_point(&m, Vec3::ZERO);
                let reach = roots
                    .iter()
                    .map(|&r| transform_point(&m, r).distance(origin))
                    .fold(0.0, f64::max);
                let near = reach + 0.001;
                cands.clear();
                for cell in cells(
                    [origin.x - near, origin.y - near, origin.z - near],
                    [origin.x + near, origin.y + near, origin.z + near],
                ) {
                    if let Some(bucket) = grid.get(&cell) {
                        cands.extend(bucket.iter().copied().filter(|s| s.gap(origin) <= near));
                    }
                }
                for &root in &roots {
                    let q = transform_point(&m, root);
                    let mut gap = cands.iter().map(|s| s.gap(q)).fold(f64::INFINITY, f64::min);
                    if gap > 0.001 {
                        gap = segs.iter().map(|s| s.gap(q)).fold(f64::INFINITY, f64::min);
                    }
                    worst = worst.max(gap);
                }
            }
            assert!(
                worst < 0.0005,
                "{id} floor {floor}: worst leaf-to-twig gap {:.4} mm >= 0.5 mm",
                worst * 1000.0
            );
        }
    }
}

fn whole_tree_viewer(curve: &Curve) -> Viewer {
    let top = curve.points.iter().map(|p| p.centre.y).fold(0.0, f64::max);
    let pixels = 360.0 / 0.344_327_613_289_665_3;
    let middle = Vec3::new(0.0, 0.5 * top, 0.0);
    let away = 1.15 * top * pixels / 720.0;
    Viewer {
        eye: middle + Vec3::new(away * 0.906, 0.0, away * -0.423),
        forward: Vec3::new(-0.906, 0.0, 0.423),
        pixels_per_metre: pixels,
        near: 0.1,
        orthographic: false,
        planes: None,
    }
}

#[test]
fn wood_geometry_footprint_stays_bounded_across_all_six_species() {
    // Bounds at age 40, seed 42:
    // (preset, full_pts_cap, full_verts_cap, full_tris_cap, exact_coarse_pts, coarse_verts_cap, coarse_tris_cap)
    let caps: [(Preset, usize, usize, usize, usize, usize, usize); 6] = [
        (
            Preset::JapaneseMaple,
            44_000,
            190_000,
            225_000,
            9_219,
            68_000,
            100_000,
        ),
        (
            Preset::OregonWhiteOak,
            34_000,
            135_000,
            155_000,
            5_994,
            42_000,
            60_000,
        ),
        (
            Preset::SilverBirch,
            78_000,
            260_000,
            245_000,
            10_147,
            50_000,
            60_000,
        ),
        (
            Preset::EuropeanBeech,
            90_000,
            350_000,
            375_000,
            15_786,
            82_000,
            105_000,
        ),
        (
            Preset::WeepingWillow,
            46_000,
            195_000,
            225_000,
            9_439,
            72_000,
            105_000,
        ),
        (
            Preset::NorwaySpruce,
            140_000,
            455_000,
            375_000,
            30_978,
            135_000,
            140_000,
        ),
    ];
    for (
        preset,
        max_pts,
        max_full_verts,
        max_full_tris,
        exact_coarse_pts,
        max_coarse_verts,
        max_coarse_tris,
    ) in caps
    {
        let mut f = preset.parameters();
        f.age = 40.0;
        f.skeleton.seed = 42;
        let full = pipeline::build(&f, Request::drawn()).unwrap();
        let curve = full.outputs.curve.unwrap();
        let viewer = whole_tree_viewer(&curve);
        let whole = curve.tessellate(&viewer, 0.5, None).unwrap();
        let full_verts = whole.positions.len() / 3;
        let full_tris = (whole.indices.len() + whole.ribbons.len()) / 3;
        assert!(
            curve.points.len() <= max_pts,
            "{preset:?}: full curve points {} > {max_pts}",
            curve.points.len()
        );
        assert!(
            full_verts <= max_full_verts,
            "{preset:?}: full wood verts {full_verts} > {max_full_verts}"
        );
        assert!(
            full_tris <= max_full_tris,
            "{preset:?}: full wood tris {full_tris} > {max_full_tris}"
        );

        let coarse = pipeline::build(
            &f,
            Request {
                detail: Detail {
                    min_wood_radius: 0.014,
                    foliage_prefix: 1.0,
                },
                ..Request::drawn()
            },
        )
        .unwrap();
        let coarse_curve = coarse.outputs.curve.unwrap();
        let c_pts = coarse_curve.points.len();
        assert_eq!(
            c_pts, exact_coarse_pts,
            "{preset:?}: coarse curve points {c_pts} changed from baseline {exact_coarse_pts}"
        );
        let coarse_mesh = coarse_curve
            .tessellate(&whole_tree_viewer(&coarse_curve), 0.5, None)
            .unwrap();
        let coarse_verts = coarse_mesh.positions.len() / 3;
        let coarse_tris = (coarse_mesh.indices.len() + coarse_mesh.ribbons.len()) / 3;
        assert!(
            coarse_verts <= max_coarse_verts,
            "{preset:?}: coarse wood verts {coarse_verts} > {max_coarse_verts}"
        );
        assert!(
            coarse_tris <= max_coarse_tris,
            "{preset:?}: coarse wood tris {coarse_tris} > {max_coarse_tris}"
        );
    }
}

#[test]
fn organic_twigs_are_bit_exact_deterministic() {
    for preset in HERO_SPECIES {
        let mut f = preset.parameters();
        f.age = 25.0;
        f.skeleton.seed = 42;
        let a = pipeline::build(&f, Request::drawn()).unwrap();
        let b = pipeline::build(&f, Request::drawn()).unwrap();
        assert_eq!(
            a.skeleton.tree.nodes.len(),
            b.skeleton.tree.nodes.len(),
            "{preset:?}: node count nondeterministic"
        );
        for (i, (na, nb)) in a
            .skeleton
            .tree
            .nodes
            .iter()
            .zip(&b.skeleton.tree.nodes)
            .enumerate()
        {
            assert_eq!(na.position, nb.position, "{preset:?}: node {i} pos");
            assert_eq!(na.radius, nb.radius, "{preset:?}: node {i} radius");
            assert_eq!(na.parent, nb.parent, "{preset:?}: node {i} parent");
        }
        assert_eq!(
            a.outputs.curve.as_ref().unwrap().points,
            b.outputs.curve.as_ref().unwrap().points,
            "{preset:?}: curve points nondeterministic"
        );
        assert_eq!(
            a.outputs.leaves.as_ref().unwrap().instances.leaves,
            b.outputs.leaves.as_ref().unwrap().instances.leaves,
            "{preset:?}: foliage instances nondeterministic"
        );
    }
}

#[test]
#[ignore = "quantitative before/after report for RESULT.md"]
fn report_six_species_organic_twig_metrics() {
    for preset in HERO_SPECIES {
        let mut f = preset.parameters();
        f.age = 40.0;
        f.skeleton.seed = 42;
        let mut times = [0.0; 5];
        let mut built = None;
        for t in &mut times {
            let t0 = std::time::Instant::now();
            built = Some(pipeline::build(&f, Request::drawn()).unwrap());
            *t = t0.elapsed().as_secs_f64();
        }
        times.sort_by(f64::total_cmp);
        let built = built.unwrap();
        let tree = &built.skeleton.tree;
        let curve = built.outputs.curve.unwrap();
        let stats = measure_twig_curvature(tree, &curve);
        let top = curve.points.iter().map(|p| p.centre.y).fold(0.0, f64::max);
        let pixels = 360.0 / 0.344_327_613_289_665_3;
        let middle = Vec3::new(0.0, 0.5 * top, 0.0);
        let away = 1.15 * top * pixels / 720.0;
        let viewer = |k: f64| Viewer {
            eye: middle + Vec3::new(away * 0.906, 0.0, away * -0.423) * k,
            forward: Vec3::new(-0.906, 0.0, 0.423),
            pixels_per_metre: pixels,
            near: 0.1,
            orthographic: false,
            planes: None,
        };
        let whole = curve.tessellate(&viewer(1.0), 0.5, None).unwrap();
        let close = curve.tessellate(&viewer(0.25), 0.5, None).unwrap();
        let coarse = pipeline::build(
            &f,
            Request {
                detail: Detail {
                    min_wood_radius: 0.014,
                    foliage_prefix: 1.0,
                },
                ..Request::drawn()
            },
        )
        .unwrap();
        let coarse_curve = coarse.outputs.curve.unwrap();
        let coarse_mesh = coarse_curve
            .tessellate(&whole_tree_viewer(&coarse_curve), 0.5, None)
            .unwrap();
        eprintln!(
            "{preset:?}: build {:.3}s | pts {} (coarse {}) runs {} | whole tris {} verts {} | coarse tris {} verts {} | close tris {} | bow p50 {:.4} p90 {:.4} | tort p50 {:.4} p90 {:.4} | max_joint {:.1}deg max_eighth {:.1}deg | twigs {} sec {}/{}",
            times[2],
            curve.points.len(),
            coarse_curve.points.len(),
            curve.runs.len(),
            (whole.indices.len() + whole.ribbons.len()) / 3,
            whole.positions.len() / 3,
            (coarse_mesh.indices.len() + coarse_mesh.ribbons.len()) / 3,
            coarse_mesh.positions.len() / 3,
            (close.indices.len() + close.ribbons.len()) / 3,
            stats.median_bow_ratio,
            stats.p90_bow_ratio,
            stats.median_tortuosity,
            stats.p90_tortuosity,
            stats.max_joint_turn_deg,
            stats.max_cubic_eighth_deg,
            stats.primary_twigs,
            stats.secondary_curved,
            stats.secondary_twigs,
        );
    }
}
