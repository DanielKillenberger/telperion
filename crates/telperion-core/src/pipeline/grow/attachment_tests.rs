use crate::{
    math::Vec3,
    pipeline::{
        self,
        foliage::{build_element, transform_point},
        surface::CurvePoint,
        Detail, Request,
    },
    presets::Preset,
};

#[derive(Clone, Copy)]
struct Segment(Vec3, Vec3, f64, f64);

impl Segment {
    fn gap(self, p: Vec3) -> f64 {
        let Self(a, b, r, s) = self;
        let d = b - a;
        let t = ((p - a).dot(d) / d.length_squared()).clamp(0., 1.);
        p.distance(a.lerp(b, t)) - (r + (s - r) * t)
    }
}

// Sample the same cubic as curve_walk.wgsl. A straight stretch needs only one chord.
fn sample(a: CurvePoint, b: CurvePoint, segments: &mut Vec<Segment>) {
    let d = b.centre - a.centre;
    let ta = a.normal.cross(a.binormal) * d.length();
    let tb = b.normal.cross(b.binormal) * d.length();
    let n = if ta.distance(d) + tb.distance(d) < 1e-8 {
        1
    } else {
        32
    };
    let (mut prev, mut r) = (a.centre, a.radius);
    for i in 1..=n {
        let t = f64::from(i) / f64::from(n);
        let q = a.centre + d * (t * t * (3. - 2. * t)) + (ta * (1. - t) - tb * t) * (t * (1. - t));
        let s = a.radius + (b.radius - a.radius) * t;
        segments.push(Segment(prev, q, r, s));
        (prev, r) = (q, s);
    }
}

#[test]
fn packed_bases_touch_emitted_wood() {
    let mut worst = 0_f64;
    for (preset, floor) in [
        (Preset::NorwaySpruce, 0.),
        (Preset::NorwaySpruce, 0.014),
        (Preset::SilverBirch, 0.),
        (Preset::OregonWhiteOak, 0.),
        (Preset::EuropeanBeech, 0.),
        (Preset::Telperion, 0.),
        (Preset::Laurelin, 0.),
        (Preset::Ordinary, 0.),
    ] {
        let mut f = preset.parameters();
        f.age = 8.;
        f.skeleton.seed = 101;
        let request = Request {
            detail: Detail {
                min_wood_radius: floor,
                foliage_prefix: 1.,
            },
            ..Request::drawn()
        };
        let started = std::time::Instant::now();
        let built = pipeline::build(&f, request).unwrap();
        let elapsed = started.elapsed();
        let curve = built.outputs.curve.unwrap();
        let leaves = built.outputs.leaves.unwrap().instances;
        let elem = built.outputs.element.unwrap();
        let base = build_element(f.element).unwrap();
        // The first copy always has the full blade and connector. Its
        // indices include any duplicated vertices at petiole seams.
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
        // All nested simplifications retain the same seats. Mid/far
        // envelopes with a separate vertex set use disjoint geometry.
        for level in &elem.levels {
            let ix = &elem.level_indices[level.indices.start as usize..level.indices.end as usize];
            if ix.iter().any(|&v| (v as usize) < stride) {
                for &root in &roots {
                    assert!(ix.iter().any(|&v| elem.positions[v as usize] == root));
                }
            }
        }
        let mut segments = Vec::new();
        for run in &curve.runs {
            let start = run.first as usize;
            for pair in curve.points[start..start + run.count as usize].windows(2) {
                sample(pair[0], pair[1], &mut segments);
            }
        }
        eprintln!("{preset:?} {floor} {elapsed:?} {} runs {} pts {} instances x {count} bases, {} tris, {} chords, step {:?}",curve.runs.len(),curve.points.len(),leaves.len(),elem.indices.len()/3*leaves.len(),segments.len(),leaves.reference.step());
        let mut max = 0_f64;
        let mut loose = 0;
        let mut candidates = Vec::new();
        for m in leaves.matrices() {
            let p = transform_point(&m, Vec3::ZERO);
            let reach = roots
                .iter()
                .map(|&root| transform_point(&m, root).distance(p))
                .fold(0., f64::max);
            candidates.clear();
            candidates.extend(
                segments
                    .iter()
                    .copied()
                    .filter(|s| s.gap(p) <= reach + 0.001),
            );
            for &root in &roots {
                let q = transform_point(&m, root);
                let mut gap = candidates
                    .iter()
                    .map(|s| s.gap(q))
                    .fold(f64::INFINITY, f64::min);
                if gap > 0.001 {
                    gap = segments
                        .iter()
                        .map(|s| s.gap(q))
                        .fold(f64::INFINITY, f64::min);
                }
                if gap > 0. {
                    loose += 1;
                }
                max = max.max(gap);
            }
        }
        eprintln!(
            "{preset:?} {floor} max {:.5} mm; {loose} outside",
            max * 1000.
        );
        assert!(!leaves.is_empty());
        worst = worst.max(max);
    }
    assert!(worst < 0.0005, "worst gap {worst} m");
}

// Trace every support, even when the optical area assigned it no instance.
#[test]
fn every_span_is_a_straight_wood_run_and_forks_share_nodes() {
    use crate::tree::NodeKind;
    use std::collections::HashMap;
    let key = |p: Vec3| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    for preset in [
        Preset::NorwaySpruce,
        Preset::OregonWhiteOak,
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::Telperion,
        Preset::Laurelin,
        Preset::Ordinary,
    ] {
        for floor in [0., 0.0015, 0.014] {
            let mut family = preset.parameters();
            family.skeleton.seed = 101;
            family.age = 25.;
            let built = pipeline::build(
                &family,
                Request {
                    detail: Detail {
                        min_wood_radius: floor,
                        foliage_prefix: 0.25,
                    },
                    ..Request::drawn()
                },
            )
            .unwrap();
            let tree = &built.skeleton.tree;
            let curve = built.outputs.curve.unwrap();
            let ends: HashMap<_, _> = curve
                .runs
                .iter()
                .filter(|run| run.count == 2)
                .map(|run| {
                    let i = run.first as usize;
                    (key(curve.points[i + 1].centre), curve.points[i])
                })
                .collect();
            let mut forks = 0;
            let mut spans = 0;
            let mut worst = 0_f64;
            for bearer in &tree.carried.as_ref().unwrap().bearers {
                assert!(!bearer.spans.is_empty());
                for span in &bearer.spans {
                    let tip = &tree.nodes[span.node as usize];
                    assert_eq!(tip.kind, NodeKind::Twig);
                    let base = &tree.nodes[tip.parent.unwrap() as usize];
                    if base.branch != tip.branch && base.kind == NodeKind::Twig {
                        forks += 1;
                        assert_eq!(span.node, tip.branch);
                        assert_eq!(
                            tree.nodes[base.branch as usize].parent,
                            Some(bearer.node_idx as u32)
                        );
                    }
                    let socket = ends[&key(tip.position)];
                    let dir = socket.normal.cross(socket.binormal);
                    let offset = base.position - socket.centre;
                    worst = worst.max(offset.cross(dir).length());
                    assert!(dir.dot(tip.position - base.position) > 0.);
                    spans += 1;
                }
            }
            eprintln!(
                "{preset:?} {floor}: {spans} spans {forks} forks, maximum axis error {worst}"
            );
            assert!(spans > 0);
            if floor == 0. {
                assert!(forks > 0);
            }
            assert!(worst < 1e-7);
        }
    }
}
