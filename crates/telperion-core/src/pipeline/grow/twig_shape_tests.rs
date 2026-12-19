use super::attachment_tests;
use crate::{
    math::Vec3,
    pipeline::{
        self,
        surface::{Curve, CurvePoint, Viewer},
        Detail, Request,
    },
    presets::Preset,
    tree::{NodeKind, Tree},
};
use std::collections::HashMap;

/// How a tree's carried shoots are drawn: the turn in degrees of the wood
/// at every joint inside a shoot, the most any eighth of a stretch turns
/// from the one before it, the radius a shoot's first internode ends at
/// and the radius a fork's first ring is drawn at, each as a share of its
/// bearer's, and the thinnest wood.
struct Shape {
    turns: Vec<f64>,
    chord: f64,
    step: Vec<f64>,
    fork: Vec<f64>,
    tip_mm: f64,
    twigs: usize,
}

fn tangent(p: &CurvePoint) -> Vec3 {
    p.normal.cross(p.binormal)
}

fn degrees(a: Vec3, b: Vec3) -> f64 {
    a.normalized()
        .dot(b.normalized())
        .clamp(-1., 1.)
        .acos()
        .to_degrees()
}

fn shape(tree: &Tree, curve: &Curve) -> Shape {
    let key = |p: Vec3| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    // Each stretch of wood by the node it ends on.
    let mut into = HashMap::new();
    for run in &curve.runs {
        for pair in curve.run_points(run).windows(2) {
            into.insert(key(pair[1].centre), (pair[0], pair[1]));
        }
    }
    let n = &tree.nodes;
    let mut s = Shape {
        turns: Vec::new(),
        chord: 0.,
        step: Vec::new(),
        fork: Vec::new(),
        tip_mm: f64::INFINITY,
        twigs: 0,
    };
    for node in n {
        if node.kind != NodeKind::Twig {
            continue;
        }
        s.twigs += 1;
        s.tip_mm = s.tip_mm.min(node.radius * 1000.);
        let p = &n[node.parent.unwrap() as usize];
        if p.kind != NodeKind::Twig {
            s.step.push(node.radius / p.radius);
        }
        let Some(&(a, b)) = into.get(&key(node.position)) else {
            continue;
        };
        // A fork's first ring as it is drawn, socket and all.
        if p.kind == NodeKind::Twig && p.branch != node.branch {
            s.fork.push(a.radius / p.radius);
        }
        // The cubic curve_walk.wgsl draws, an eighth at a time.
        let d = b.centre - a.centre;
        let (ta, tb) = (tangent(&a) * d.length(), tangent(&b) * d.length());
        let at = |t: f64| {
            a.centre + d * (t * t * (3. - 2. * t)) + (ta * (1. - t) - tb * t) * (t * (1. - t))
        };
        let mut before = tangent(&a);
        for k in 0..8 {
            let chord = at(f64::from(k + 1) / 8.) - at(f64::from(k) / 8.);
            if k > 0 {
                s.chord = s.chord.max(degrees(before, chord));
            }
            before = chord;
        }
        // A primary's first node sits on its bearer: no internode precedes it.
        let inside = p.kind == NodeKind::Twig
            && p.branch == node.branch
            && n[p.parent.unwrap() as usize].kind == NodeKind::Twig;
        if let (true, Some(&(_, end))) = (inside, into.get(&key(p.position))) {
            s.turns.push(degrees(tangent(&end), tangent(&a)));
        }
    }
    s.turns.sort_by(f64::total_cmp);
    s.step.sort_by(f64::total_cmp);
    s.fork.sort_by(f64::total_cmp);
    s
}

fn at(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.;
    }
    sorted[((sorted.len() - 1) as f64 * q) as usize]
}

fn drawn(preset: Preset, age: f64) -> (crate::Family, pipeline::Built) {
    let mut f = preset.parameters();
    f.age = age;
    let built = pipeline::build(&f, Request::drawn()).unwrap();
    (f, built)
}

/// The birch's whips are where the bent wire showed: its twigs reach
/// 1.45 m and droop hardest, and 58% of their joints turned past 18°,
/// the sharpest through 102°.
#[test]
fn no_joint_of_a_birch_twig_is_a_corner() {
    let (f, built) = drawn(Preset::SilverBirch, 40.);
    let s = shape(&built.skeleton.tree, built.outputs.curve.as_ref().unwrap());
    let sharpest = at(&s.turns, 1.);
    assert!(sharpest <= 18.0 + 1e-6, "a joint turns {sharpest}°");
    // The turn a corner held is spread along its bend. A joint turns 26°
    // at most (organic-sympodial-twigs), so the sharpest eighth of a
    // bend turns under 4°: still a bend, over 2°.
    assert!(s.chord > 2. && s.chord <= 18., "a bend turns {}°", s.chord);
    assert!(s.turns.len() > 10_000);
    assert!(attachment_tests::measure_bases(&f, Preset::SilverBirch, 0.) < 0.0005);
}

/// No wood is thinner than a living shoot, none thickens outward along
/// its shoot, and a fork starts from most of its bearer's girth: a fork
/// used to start at 0.44 of it and thin to 0.72 of a living tip.
#[test]
fn twigs_taper_from_their_bearer_to_a_living_tip() {
    for &(_, id, _, _) in crate::presets::CATALOGUE {
        let preset = Preset::from_id(id).unwrap();
        let (f, built) = drawn(preset, 25.);
        let tree = &built.skeleton.tree;
        let Some(carried) = &tree.carried else {
            continue;
        };
        let living = (0.09 * f.traits.form.primary_radius_m).max(0.0003) * carried.scale;
        let mut forks = 0;
        for (i, node) in tree.nodes.iter().enumerate() {
            if node.kind != NodeKind::Twig {
                continue;
            }
            assert!(
                node.radius >= living * (1. - 1e-9),
                "{id}: node {i} is {} m, a living shoot {living} m",
                node.radius
            );
            let p = &tree.nodes[node.parent.unwrap() as usize];
            if p.kind != NodeKind::Twig {
                continue;
            }
            if p.branch == node.branch {
                assert!(node.radius <= p.radius * (1. + 1e-9), "{id}: node {i}");
            } else {
                forks += 1;
                assert!(
                    node.start_radius >= 0.75 * p.radius,
                    "{id}: fork {i} start={} parent={}",
                    node.start_radius,
                    p.radius
                );
            }
        }
        assert!(forks > 0 || carried.traits.twig_fork_prob == 0., "{id}");
    }
}

#[test]
#[ignore = "measurement for RESULT.md"]
fn measure_twigs() {
    for preset in [
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
    ] {
        let mut f = preset.parameters();
        f.age = 40.;
        for floor in [0., 0.014] {
            let request = Request {
                detail: Detail {
                    min_wood_radius: floor,
                    foliage_prefix: 1.,
                },
                ..Request::drawn()
            };
            // The median of five builds; the first also warms the allocator.
            let mut times = [0.; 5];
            let mut built = None;
            for time in &mut times {
                let start = std::time::Instant::now();
                built = Some(pipeline::build(&f, request).unwrap());
                *time = start.elapsed().as_secs_f64();
            }
            times.sort_by(f64::total_cmp);
            let (secs, built) = (times[2], built.unwrap());
            let tree = &built.skeleton.tree;
            let curve = built.outputs.curve.unwrap();
            let s = shape(tree, &curve);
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
            let whole = curve.tessellate(&viewer(1.), 0.5, None).unwrap();
            let (wt, wr, wv) = (
                whole.indices.len() / 3,
                whole.ribbons.len() / 3,
                whole.positions.len() / 3,
            );
            drop(whole);
            let close = curve.tessellate(&viewer(0.25), 0.5, None).unwrap();
            let area: f64 = built.outputs.leaves.as_ref().map_or(0., |l| {
                l.instances
                    .matrices()
                    .map(|m| f64::from(m[0] * m[0] + m[1] * m[1] + m[2] * m[2]))
                    .sum()
            });
            eprintln!(
                "{preset:?} floor {floor}: build {secs:.3} s, nodes {} twig {} points {} runs {} clusters {} leaves {} area {area:.0}\n  \
                 turn max {:.1} p99 {:.1} p90 {:.1} p50 {:.1} over18 {:.3} chord {:.1}; tip {:.3} mm; base/bearer p10 {:.3} p50 {:.3}; fork/bearer p10 {:.3} p50 {:.3}\n  \
                 whole tube {wt} ribbon {wr} verts {wv}; close tube {} ribbon {} verts {}",
                tree.nodes.len(),
                s.twigs,
                curve.points.len(),
                curve.runs.len(),
                curve.clusters.len(),
                built.outputs.leaves.as_ref().map_or(0, |l| l.instances.len()),
                at(&s.turns, 1.),
                at(&s.turns, 0.99),
                at(&s.turns, 0.9),
                at(&s.turns, 0.5),
                s.turns.iter().filter(|&&t| t > 18.).count() as f64 / s.turns.len().max(1) as f64,
                s.chord,
                s.tip_mm,
                at(&s.step, 0.1),
                at(&s.step, 0.5),
                at(&s.fork, 0.1),
                at(&s.fork, 0.5),
                close.indices.len() / 3,
                close.ribbons.len() / 3,
                close.positions.len() / 3,
            );
        }
    }
}
