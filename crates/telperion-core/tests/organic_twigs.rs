//! What `organic-sympodial-twigs` promises of the carried twig layer, on
//! Japanese maple, Oregon white oak, silver birch, European beech, weeping
//! willow and Norway spruce:
//! 1. A shoot curves and never folds: smooth at every joint, no elbow
//!    within a short length of itself, hardly one ruler straight, and no
//!    corkscrew.
//! 2. Forks are shoots too, of several internodes, and the wood is not
//!    mostly as thin as a living tip.
//! 3. No twig leaves its bearer and no leaf its twig.
//! 4. The wood's points and vertices stay within a measured budget, at
//!    full detail and at the coarse floor.
//! 5. A seeded build repeats exactly.

use std::collections::HashMap;
use telperion_core::{
    foliage::transform_point,
    math::Vec3,
    pipeline::{self, Detail, Request},
    presets::Preset,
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
    /// The most two consecutive edges of one shoot turn at a node.
    max_node_turn_deg: f64,
    /// The most one shoot turns within `SPAN` of its own length.
    max_span_turn_deg: f64,
    /// The share of measured primaries that bow under 1% of their length.
    straight_share: f64,
    /// The median twig node's radius over the thinnest twig node's.
    median_over_thinnest: f64,
}

/// The length of shoot, in metres, an elbow is looked for within.
const SPAN: f64 = 0.08;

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

fn measure_twig_curvature(tree: &Tree, curve: &Curve) -> CurvatureStats {
    // Group primary and secondary twig nodes by their `branch` id.
    let mut primaries: HashMap<u32, Vec<Vec3>> = HashMap::new();
    let mut secondaries: HashMap<u32, usize> = HashMap::new();
    for node in &tree.nodes {
        if node.kind != NodeKind::Twig {
            continue;
        }
        let Some(p_idx) = node.parent else {
            continue;
        };
        let branch_root = &tree.nodes[node.branch as usize];
        let Some(root_parent_idx) = branch_root.parent else {
            continue;
        };
        if tree.nodes[root_parent_idx as usize].kind == NodeKind::Twig {
            *secondaries.entry(node.branch).or_insert(0) += 1;
            continue;
        }
        let entry = primaries
            .entry(node.branch)
            .or_insert_with(|| vec![tree.nodes[p_idx as usize].position]);
        entry.push(node.position);
    }
    let secondary_twigs = secondaries.len();
    let secondary_curved = secondaries.values().filter(|&&n| n >= 2).count();

    let mut bows = Vec::with_capacity(primaries.len());
    let mut torts = Vec::with_capacity(primaries.len());
    for pts in primaries.values() {
        if pts.len() < 3 {
            continue;
        }
        let mut path_len = 0.0;
        for w in pts.windows(2) {
            path_len += w[0].distance(w[1]);
        }
        let a = pts[0];
        let b = *pts.last().unwrap();
        let chord = b - a;
        let chord_len = chord.length();
        if path_len < 0.15 || chord_len < 1e-6 {
            continue;
        }
        let chord_u = chord * (1.0 / chord_len);
        let mut max_perp = 0.0_f64;
        for &p in &pts[1..pts.len() - 1] {
            let rel = p - a;
            let proj = rel.dot(chord_u);
            let perp = (rel - chord_u * proj).length();
            max_perp = max_perp.max(perp);
        }
        bows.push(max_perp / path_len);
        torts.push(path_len / chord_len);
    }
    bows.sort_by(f64::total_cmp);
    torts.sort_by(f64::total_cmp);

    let key = |p: Vec3| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    let mut into = HashMap::new();
    for run in &curve.runs {
        for pair in curve.run_points(run).windows(2) {
            into.insert(key(pair[1].centre), (pair[0], pair[1]));
        }
    }
    let mut max_joint = 0.0_f64;
    let mut max_eighth = 0.0_f64;
    for node in &tree.nodes {
        if node.kind != NodeKind::Twig {
            continue;
        }
        let p = &tree.nodes[node.parent.unwrap() as usize];
        let Some(&(a, b)) = into.get(&key(node.position)) else {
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
        if let (true, Some(&(_, end))) = (inside, into.get(&key(p.position))) {
            max_joint = max_joint.max(degrees(tangent(&end), tangent(&a)));
        }
    }

    // Each shoot as its own nodes in order: the edge off its bearer is a
    // branching, not a turn of the shoot.
    let mut shoots: HashMap<u32, Vec<Vec3>> = HashMap::new();
    let mut radii = Vec::new();
    for node in tree.nodes.iter().filter(|n| n.kind == NodeKind::Twig) {
        radii.push(node.radius);
        shoots.entry(node.branch).or_default().push(node.position);
    }
    let (mut max_node, mut max_span) = (0.0_f64, 0.0_f64);
    for pts in shoots.values().filter(|pts| pts.len() >= 3) {
        // The turn at each inner node, and its distance along the shoot.
        let mut turns = Vec::with_capacity(pts.len() - 2);
        let mut along = 0.0;
        for w in pts.windows(3) {
            along += w[0].distance(w[1]);
            turns.push((along, degrees(w[1] - w[0], w[2] - w[1])));
        }
        for (i, &(from, turn)) in turns.iter().enumerate() {
            max_node = max_node.max(turn);
            let span: f64 = turns[i..]
                .iter()
                .take_while(|&&(at, _)| at - from <= SPAN)
                .map(|&(_, t)| t)
                .sum();
            max_span = max_span.max(span);
        }
    }
    radii.sort_by(f64::total_cmp);
    let straight = bows.iter().filter(|&&b| b < 0.01).count();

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
        max_node_turn_deg: max_node,
        max_span_turn_deg: max_span,
        straight_share: straight as f64 / bows.len().max(1) as f64,
        median_over_thinnest: q(&radii, 0.5) / radii.first().copied().unwrap_or(1.0),
    }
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
        // A joint is smooth: the drawn curve keeps its heading across it,
        // and turns gently along every internode.
        assert!(
            stats.max_joint_turn_deg <= 1.0,
            "{preset:?}: a joint breaks the curve by {} deg",
            stats.max_joint_turn_deg
        );
        assert!(
            stats.max_cubic_eighth_deg <= 8.0,
            "{preset:?}: an eighth of an internode turns {} deg",
            stats.max_cubic_eighth_deg
        );
        assert!(
            stats.max_node_turn_deg <= 18.0 + 1e-6,
            "{preset:?}: a node turns {} deg",
            stats.max_node_turn_deg
        );

        // No elbow, by the turn within `SPAN` of a shoot (d834c2460 turned
        // up to 31 deg on the maple and 100 on the willow); a median bow
        // well over the straighter shoots of before (0.03 to 0.05 on the
        // maple, oak and beech); and no corkscrew. Weeping whips turn and
        // bow more, falling to plumb.
        let (max_span, min_med_bow, max_med_tort, max_p90_tort) = match preset {
            Preset::NorwaySpruce => (32.0, 0.040, 1.15, 1.30),
            Preset::SilverBirch | Preset::WeepingWillow => (50.0, 0.100, 1.45, 1.85),
            _ => (32.0, 0.055, 1.25, 1.55),
        };
        assert!(
            stats.max_span_turn_deg <= max_span,
            "{preset:?}: a shoot turns {:.1} deg within {SPAN} m, over {max_span}",
            stats.max_span_turn_deg
        );
        assert!(
            stats.straight_share <= 0.005,
            "{preset:?}: {:.4} of the shoots are ruler straight (stats={stats:?})",
            stats.straight_share
        );
        assert!(
            stats.median_bow_ratio >= min_med_bow,
            "{preset:?}: median bow ratio {:.4} below {min_med_bow:.4} (stats={stats:?})",
            stats.median_bow_ratio
        );
        assert!(
            stats.median_tortuosity > 1.002 && stats.median_tortuosity <= max_med_tort,
            "{preset:?}: median tortuosity {:.4} outside (1.002, {max_med_tort}] (stats={stats:?})",
            stats.median_tortuosity
        );
        assert!(
            stats.p90_tortuosity <= max_p90_tort,
            "{preset:?}: p90 tortuosity {:.4} over {max_p90_tort} (stats={stats:?})",
            stats.p90_tortuosity
        );
        // Half the twig wood is clearly stouter than a living tip. The
        // spruce's shoots are all as thick as its tip, by its own rows.
        if preset != Preset::NorwaySpruce {
            assert!(
                stats.median_over_thinnest >= 1.5,
                "{preset:?}: the median twig node is {:.2} of the thinnest",
                stats.median_over_thinnest
            );
        }
        // A broadleaf's forks are shoots of several nodes, not single sticks.
        if matches!(
            preset,
            Preset::JapaneseMaple | Preset::OregonWhiteOak | Preset::EuropeanBeech
        ) {
            assert!(
                stats.secondary_twigs >= 100 && stats.secondary_curved * 2 >= stats.secondary_twigs,
                "{preset:?}: {} of {} forks have more than one node, under half",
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

fn sample_curve_segments(curve: &Curve) -> Vec<Seg> {
    let mut out = Vec::new();
    for run in &curve.runs {
        let pts = curve.run_points(run);
        for pair in pts.windows(2) {
            let (a, b) = (pair[0], pair[1]);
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
                let q = a.centre
                    + d * (t * t * (3. - 2. * t))
                    + (ta * (1. - t) - tb * t) * (t * (1. - t));
                let s = a.radius + (b.radius - a.radius) * t;
                out.push(Seg(prev, q, r, s));
                (prev, r) = (q, s);
            }
        }
    }
    out
}

#[test]
fn twigs_and_leaves_maintain_exact_spatial_contact() {
    for preset in HERO_SPECIES {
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

            // Every twig node follows its parent and never thickens outward,
            // and a fork starts at no less than three quarters of its bearer.
            for (i, node) in tree.nodes.iter().enumerate() {
                if node.kind != NodeKind::Twig {
                    continue;
                }
                let p_idx = node.parent.expect("twig must have parent") as usize;
                assert!(
                    p_idx < i,
                    "{preset:?}: twig {i} parent {p_idx} out of order"
                );
                let p = &tree.nodes[p_idx];
                if p.kind == NodeKind::Twig && p.branch == node.branch {
                    assert!(
                        node.radius <= p.radius * (1.0 + 1e-9),
                        "{preset:?}: twig {i} thickened outward"
                    );
                } else if p.kind == NodeKind::Twig {
                    assert!(
                        node.start_radius >= 0.75 * p.radius,
                        "{preset:?}: fork {i} collar below 0.75x bearer"
                    );
                }
            }

            // Every foliage base touches emitted wood within 0.5 mm.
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
                "{preset:?} floor {floor}: worst leaf-to-twig gap {:.4} mm >= 0.5 mm",
                worst * 1000.0
            );
        }
    }
}

#[test]
fn wood_geometry_footprint_stays_bounded_across_all_six_species() {
    // Full-detail curve points, whole-tree wood vertices and coarse curve
    // points, about a fifth over what age 40, seed 42 measured, so the
    // wood cannot grow unnoticed.
    let caps: [(Preset, usize, usize, usize); 6] = [
        (Preset::JapaneseMaple, 50_000, 200_000, 11_000),
        (Preset::OregonWhiteOak, 38_000, 132_000, 7_200),
        (Preset::SilverBirch, 65_000, 220_000, 12_000),
        (Preset::EuropeanBeech, 106_000, 340_000, 18_000),
        (Preset::WeepingWillow, 36_000, 170_000, 11_500),
        (Preset::NorwaySpruce, 150_000, 480_000, 35_000),
    ];
    for (preset, max_pts, max_whole_verts, max_coarse_pts) in caps {
        let mut f = preset.parameters();
        f.age = 40.0;
        f.skeleton.seed = 42;
        let full = pipeline::build(&f, Request::drawn()).unwrap();
        let curve = full.outputs.curve.unwrap();
        let top = curve.points.iter().map(|p| p.centre.y).fold(0.0, f64::max);
        let pixels = 360.0 / 0.344_327_613_289_665_3;
        let middle = Vec3::new(0.0, 0.5 * top, 0.0);
        let away = 1.15 * top * pixels / 720.0;
        let viewer = Viewer {
            eye: middle + Vec3::new(away * 0.906, 0.0, away * -0.423),
            forward: Vec3::new(-0.906, 0.0, 0.423),
            pixels_per_metre: pixels,
            near: 0.1,
            orthographic: false,
            planes: None,
        };
        let whole = curve.tessellate(&viewer, 0.5, None).unwrap();
        let whole_verts = whole.positions.len() / 3;
        assert!(
            curve.points.len() <= max_pts,
            "{preset:?}: full curve points {} > {max_pts}",
            curve.points.len()
        );
        assert!(
            whole_verts <= max_whole_verts,
            "{preset:?}: whole-tree wood verts {whole_verts} > {max_whole_verts}"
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
        let c_pts = coarse.outputs.curve.unwrap().points.len();
        assert!(
            c_pts <= max_coarse_pts,
            "{preset:?}: coarse curve points {c_pts} > {max_coarse_pts}"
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
        let c_pts = coarse.outputs.curve.unwrap().points.len();
        let leaves = &built.outputs.leaves.as_ref().unwrap().instances;
        let area: f64 = leaves
            .matrices()
            .map(|m| f64::from(m[0] * m[0] + m[1] * m[1] + m[2] * m[2]))
            .sum();
        eprintln!(
            "{preset:?}: build {:.3}s | leaves {} area {area:.0} | pts {} (coarse {}) runs {} clusters {} | whole tris {} verts {} | close tris {} verts {} | bow p50 {:.4} p90 {:.4} | tort p50 {:.4} p90 {:.4} | max_joint {:.1}deg max_eighth {:.1}deg max_node {:.1}deg max_span {:.1}deg | straight {:.4} | r p50/min {:.2} | forks {}/{} | twigs {}",
            times[2],
            leaves.len(),
            curve.points.len(),
            c_pts,
            curve.runs.len(),
            curve.clusters.len(),
            (whole.indices.len() + whole.ribbons.len()) / 3,
            whole.positions.len() / 3,
            (close.indices.len() + close.ribbons.len()) / 3,
            close.positions.len() / 3,
            stats.median_bow_ratio,
            stats.p90_bow_ratio,
            stats.median_tortuosity,
            stats.p90_tortuosity,
            stats.max_joint_turn_deg,
            stats.max_cubic_eighth_deg,
            stats.max_node_turn_deg,
            stats.max_span_turn_deg,
            stats.straight_share,
            stats.median_over_thinnest,
            stats.secondary_curved,
            stats.secondary_twigs,
            stats.primary_twigs,
        );
    }
}
