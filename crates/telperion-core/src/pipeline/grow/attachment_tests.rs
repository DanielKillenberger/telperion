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
    let mut bearing = 0;
    for &(_, id, _, _) in crate::presets::CATALOGUE {
        let preset = Preset::from_id(id).unwrap();
        let mut f = preset.parameters();
        f.age = 8.;
        f.skeleton.seed = 101;
        // A crown that is all rosette has no shoot to seat a spray on.
        if f.traits.form.cauline_frac == 0. {
            continue;
        }
        bearing += 1;
        for floor in [0., 0.014] {
            worst = worst.max(measure_bases(&f, preset, floor));
        }
    }
    assert_eq!(bearing, 11);
    assert!(worst < 0.0005, "worst gap {worst} m");
}

/// A floor between none and the forest's prunes bare wood and keeps every
/// run that bears, whichever of its internodes does.
#[test]
fn a_floor_between_prunes_no_wood_from_under_a_spray() {
    for preset in [Preset::SilverBirch, Preset::NorwaySpruce] {
        let mut f = preset.parameters();
        f.age = 8.;
        f.skeleton.seed = 101;
        for floor in [0.0005, 0.001, 0.002, 0.004, 0.008] {
            let gap = measure_bases(&f, preset, floor);
            assert!(gap < 0.0005, "{preset:?} floor {floor}: gap {gap} m");
        }
    }
}

#[test]
fn short_unforked_shoots_keep_attached_needles() {
    let preset = Preset::NorwaySpruce;
    let mut f = preset.parameters();
    f.age = 8.;
    f.skeleton.seed = 101;
    f.traits.form.twig_reach_m = 0.05;
    f.traits.form.twig_fork_prob = 0.;
    f.validate().unwrap();
    for floor in [0., 0.014] {
        assert!(measure_bases(&f, preset, floor) < 0.0005);
    }
}

pub(super) fn measure_bases(f: &crate::Family, preset: Preset, floor: f64) -> f64 {
    let request = Request {
        detail: Detail {
            min_wood_radius: floor,
            foliage_prefix: 1.,
        },
        ..Request::drawn()
    };
    measure_built(f, preset, floor, pipeline::build(f, request).unwrap())
}

/// `measure_bases` of a tree already built with every leaf at `floor`.
fn measure_built(f: &crate::Family, preset: Preset, floor: f64, built: pipeline::Built) -> f64 {
    let tree = &built.skeleton.tree;
    for (i, n) in tree.nodes.iter().enumerate().skip(1) {
        if n.kind == crate::tree::NodeKind::Twig || n.branch as usize != i {
            continue;
        }
        let socket = &tree.nodes[n.parent.unwrap() as usize];
        let d = n.position - socket.position;
        let [x, y, z, ..] = tree.frames[i].map(f64::from);
        assert!(
            d.dot(Vec3::new(x, y, z)) >= 0.,
            "{preset:?} floor {floor}: reverse socket at {i}"
        );
    }
    let curve = built.outputs.curve.unwrap();
    let leaves = built.outputs.leaves.unwrap().instances;
    let elem = built.outputs.element.unwrap();
    let base = build_element(f.element).unwrap();
    let peg_offset = base.positions.len() - 2;
    let base = match crate::pipeline::foliage::hand(&f.canopy, &f.element) {
        Some((rows, _)) => {
            let n = rows.leaflet_count as usize;
            crate::pipeline::foliage::compound(base, &f.element, &f.canopy, n).unwrap()
        }
        None => base,
    };
    // The first copy always has the full blade and connector. Its
    // indices include any duplicated vertices at petiole seams.
    let stride = 1 + *elem.indices[..base.indices.len()].iter().max().unwrap() as usize;
    let count = 1 + (*elem.indices.iter().max().unwrap() as usize) / stride;
    let roots: Vec<_> = (0..count)
        .map(|i| {
            let first = i * stride;
            let peg = first + peg_offset;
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
                assert!(
                    ix.iter().any(|&v| elem.positions[v as usize] == root),
                    "{preset:?} stride={stride} count={count} root={root:?}"
                );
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
    eprintln!(
        "{preset:?} {floor} {} runs, {} instances x {count} bases",
        curve.runs.len(),
        leaves.len()
    );
    // Bucket the chords, so a spray reads only the wood within its reach.
    let cells = |lo: [f64; 3], hi: [f64; 3]| {
        let c = |v: f64| (v / 0.25).floor() as i32;
        (c(lo[0])..=c(hi[0])).flat_map(move |x| {
            (c(lo[1])..=c(hi[1])).flat_map(move |y| (c(lo[2])..=c(hi[2])).map(move |z| [x, y, z]))
        })
    };
    let mut grid = std::collections::HashMap::<_, Vec<Segment>>::new();
    for &segment in &segments {
        let Segment(a, b, r, s) = segment;
        let pad = r.max(s);
        let lo = [a.x.min(b.x) - pad, a.y.min(b.y) - pad, a.z.min(b.z) - pad];
        let hi = [a.x.max(b.x) + pad, a.y.max(b.y) + pad, a.z.max(b.z) + pad];
        for cell in cells(lo, hi) {
            grid.entry(cell).or_default().push(segment);
        }
    }
    let mut max = 0_f64;
    let mut loose = 0;
    let mut candidates = Vec::new();
    for m in leaves.matrices() {
        let p = transform_point(&m, Vec3::ZERO);
        let reach = roots
            .iter()
            .map(|&root| transform_point(&m, root).distance(p))
            .fold(0., f64::max);
        let near = reach + 0.001;
        candidates.clear();
        for cell in cells(
            [p.x - near, p.y - near, p.z - near],
            [p.x + near, p.y + near, p.z + near],
        ) {
            let bucket = grid.get(&cell).into_iter().flatten();
            candidates.extend(bucket.copied().filter(|s| s.gap(p) <= near));
        }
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
    max
}

// Trace every support, even when the optical area assigned it no instance.
#[test]
fn every_span_is_a_straight_stretch_of_wood_and_forks_share_nodes() {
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
            // Each stretch of wood by the node it ends on.
            let mut ends = HashMap::new();
            for run in &curve.runs {
                for pair in curve.run_points(run).windows(2) {
                    ends.insert(key(pair[1].centre), (pair[0], pair[1]));
                }
            }
            let mut forks = 0;
            let mut spans = 0;
            let mut worst = 0_f64;
            for bearer in &tree.carried.as_ref().unwrap().bearers {
                assert!(!bearer.spans.is_empty());
                for span in &bearer.spans {
                    let tip = &tree.nodes[span.node as usize];
                    assert_eq!(tip.kind, NodeKind::Twig);
                    let base = &tree.nodes[tip.parent.unwrap() as usize];
                    // A fork's first internode is bare where leaves fall
                    // each year, so a fork is known by where its shoot
                    // starts, whichever of its internodes this span is: at
                    // a node of its bearer's own shoot, with no second
                    // node laid there.
                    let first = &tree.nodes[tip.branch as usize];
                    let seat = &tree.nodes[first.parent.unwrap() as usize];
                    if seat.kind == NodeKind::Twig {
                        forks += 1;
                        assert_ne!(seat.branch, tip.branch);
                        assert_ne!(seat.position, first.position);
                        // The shoot it leaves is a fork itself or stands
                        // on the limb: by a fork or two, on this bearer.
                        let mut shoot = seat.branch as usize;
                        let mut limb = tree.nodes[shoot].parent.unwrap() as usize;
                        while tree.nodes[limb].kind == NodeKind::Twig {
                            shoot = tree.nodes[limb].branch as usize;
                            limb = tree.nodes[shoot].parent.unwrap() as usize;
                        }
                        let mut station = bearer.node_idx;
                        while station != limb {
                            assert_eq!(tree.nodes[station].branch, tree.nodes[limb].branch);
                            station = tree.nodes[station].parent.unwrap() as usize;
                        }
                    }
                    // The cubic between two tangents along one line is that line.
                    let (socket, end) = ends[&key(tip.position)];
                    for point in [socket, end] {
                        let dir = point.normal.cross(point.binormal);
                        for node in [base, tip] {
                            let offset = node.position - point.centre;
                            worst = worst.max(offset.cross(dir).length());
                        }
                        assert!(dir.dot(tip.position - base.position) > 0.);
                    }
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

#[test]
fn stale_carried_nodes_are_refused_on_expansion() {
    use crate::pipeline::executor::{expand, grow};
    let f = Preset::NorwaySpruce.parameters();
    let mut tree = grow(&f).unwrap().expansion().unwrap().tree().clone();
    tree.nodes.truncate(tree.crossover);
    assert!(matches!(
        expand(tree, &f).and_then(|e| e.curve()),
        Err(crate::Error::InvalidInput("foliage bearing edge"))
    ));
}

#[test]
fn single_carried_leaves_keep_their_petiole() {
    let mut f = Preset::SilverBirch.parameters();
    f.age = 8.;
    f.skeleton.seed = 101;
    f.traits.form.rosette_leaf_cap = 0.01;
    assert!(measure_bases(&f, Preset::SilverBirch, 0.) < 0.0005);
}

#[test]
fn reduced_spruce_keeps_the_crown_density_before_prefix_thinning() {
    let form = Preset::NorwaySpruce.parameters().traits.form;
    reduced_spruce(form.twig_reach_m, form.twig_fork_prob);
}

/// A short primary must keep its density when supported by a single chord.
#[test]
fn reduced_spruce_of_short_twigs_keeps_the_crown_density() {
    reduced_spruce(0.05, 0.);
}

#[test]
fn reduced_spruce_of_short_forked_twigs_keeps_the_crown_density() {
    let form = Preset::NorwaySpruce.parameters().traits.form;
    reduced_spruce(0.05, form.twig_fork_prob);
}

fn reduced_spruce(reach: f64, fork: f64) {
    let preset = Preset::NorwaySpruce;
    let mut f = preset.parameters();
    f.skeleton.seed = 101;
    f.traits.form.twig_reach_m = reach;
    f.traits.form.twig_fork_prob = fork;
    for age in [8., 25., 50.] {
        f.age = age;
        let draw = |floor, prefix| {
            let detail = Detail {
                min_wood_radius: floor,
                foliage_prefix: prefix,
            };
            let request = Request {
                detail,
                ..Request::drawn()
            };
            pipeline::build(&f, request).unwrap()
        };
        let leaves = |built: &pipeline::Built| {
            let leaves = &built.outputs.leaves.as_ref().unwrap().instances;
            (leaves.len() as f64, f64::from(leaves.source_prefix))
        };
        let measured = |floor| {
            let built = draw(floor, 1.);
            let count = leaves(&built).0;
            if reach == 0.05 {
                let gap = measure_built(&f, preset, floor, built);
                assert!(
                    gap < 0.0005,
                    "fork {fork} age {age} floor {floor}: gap {gap} m"
                );
            }
            count
        };
        let (full, coarse) = (measured(0.), measured(0.014));
        let (kept, prefix) = leaves(&draw(0.014, 0.3));
        let implied = kept / prefix;
        // The prefix is an `f32`: its rounding moves the count it
        // implies by up to a part in 2^23, past 0.01 from 84,000 on.
        let rounding = coarse * f64::from(f32::EPSILON);
        assert!(
            (implied - coarse).abs() < rounding.max(0.01),
            "reach {reach} fork {fork} age {age}: {implied} vs {coarse}"
        );
        assert!(
            (implied / full - 1.).abs() < 0.25,
            "reach {reach} fork {fork} age {age}: {implied} vs {full}"
        );
    }
}

#[test]
fn retaining_short_internodes_does_not_enable_coarse_blooms() {
    let mut f = Preset::Laurelin.parameters();
    f.age = 8.;
    f.skeleton.seed = 101;
    f.supernatural.enabled = true;
    f.supernatural.flowering.set(12, 1.);
    for reach in [0.359, 0.360] {
        f.traits.form.twig_reach_m = reach;
        let blooms = |floor| {
            let request = Request {
                detail: Detail {
                    min_wood_radius: floor,
                    foliage_prefix: 1.,
                },
                ..Request::drawn()
            };
            pipeline::build(&f, request)
                .unwrap()
                .skeleton
                .tree
                .blooms
                .len()
        };
        assert!(blooms(0.) > 0);
        assert_eq!(blooms(0.020), 0);
    }
}

/// A fork's side round its shoot moves by degree with how leafy the tree
/// is and with its node's place in the phyllotaxis, also where the leaf
/// stands straight across the shoot or straight up: a turn between a
/// keyed side and the leaf had a step wherever the two stood opposite
/// (review rounds 4 and 5, S8).
#[test]
fn a_fork_leaves_by_its_leaf_pressed_level_by_degree_of_needles() {
    use super::rng::{dot, norm, V3};
    use super::twigs::fork_side;
    // The grower's frame of a shoot heading along x: its level side, and
    // up as the side crossed with the heading.
    let (frame, heading): ((V3, V3), V3) = (([0., -1., 0.], [0., 0., 1.]), [1., 0., 0.]);
    let step = (1.0_f64).to_radians().cos();
    for (across, up) in [(-1., 0.), (-1., -0.), (-0.8, 0.6), (0.3, -0.9), (1., 0.)] {
        let at = |leafy: f64| fork_side(frame, (across, up), leafy);
        let long = f64::hypot(across, up);
        // Under needles the fork is level, on its leaf's side.
        assert!(dot(at(0.), [0., -f64::signum(across), 0.]) > 1. - 1e-12);
        assert!(dot(at(1.), [0., -across / long, up / long]) > 1. - 1e-12);
        for k in 0..200 {
            let (a, b) = (at(f64::from(k) / 200.), at(f64::from(k + 1) / 200.));
            assert!((norm(a) - 1.).abs() < 1e-12 && dot(a, heading).abs() < 1e-12);
            assert!(dot(a, b) > step, "leaf ({across}, {up}): a step at {k}/200");
        }
    }
    // Round the phyllotaxis at every share of shed leaves, through the
    // leaf straight across on either side and straight up and down.
    for leafy in [0.02, 0.25, 0.5, 0.75, 1.] {
        let at = |phi: f64| fork_side(frame, (phi.cos(), 0.75 * phi.sin()), leafy);
        let n = 36_000;
        for k in 0..n {
            let turn = std::f64::consts::TAU / f64::from(n);
            let (a, b) = (at(f64::from(k) * turn), at(f64::from(k + 1) * turn));
            assert!(dot(a, b) > step, "leafy {leafy}: a step at {k}/{n}");
        }
    }
}

/// A shoot laid level through internodes of `lens`, turning `turn` at
/// every joint, one way and then the other.
fn zigzag(lens: &[f64], turn: f64) -> Vec<super::rng::V3> {
    let mut at = vec![[0.0; 3]];
    for (i, len) in lens.iter().enumerate() {
        let (heading, from) = (if i % 2 == 0 { 0.0 } else { turn }, at[i]);
        at.push([
            from[0] + len * heading.cos(),
            from[1] + len * heading.sin(),
            0.0,
        ]);
    }
    at
}

/// Where leafy wood crooks, every internode keeps the same share of its
/// own length straight for its spray, whatever its neighbours' lengths,
/// and its bends take the rest: half each, or all of it at the one bend
/// of a shoot's first or last internode. The chord between a bend's two
/// nodes turns under 18 degrees from either internode up to the most a
/// joint turns. Under kept needles the bend is the arc it was, and the
/// degree between has no step.
#[test]
fn an_internode_keeps_its_share_straight_and_its_bends_take_the_rest() {
    use super::rng::{dot, norm, sub, V3};
    use super::twigs::bend_nodes;
    let angle = |a: V3, b: V3| (dot(a, b) / (norm(a) * norm(b))).clamp(-1.0, 1.0).acos();
    // What the joints of a shoot take of the internode before and after.
    let took = |at: &[V3], bends: (f64, f64)| {
        let mut took = vec![(0.0, 0.0); at.len()];
        for j in 1..at.len() - 1 {
            let nodes = bend_nodes(at, j, [0.0; 3], bends);
            assert_eq!(nodes.len(), 2);
            let ((from, leaves), (to, meets)) = (nodes[0], nodes[1]);
            let (before, after) = (sub(at[j], at[j - 1]), sub(at[j + 1], at[j]));
            // It leaves one internode and meets the next along them.
            assert!(angle(leaves, before) < 1e-7 && angle(meets, after) < 1e-7);
            assert!(angle(sub(at[j], from), before) < 1e-7 && angle(sub(to, at[j]), after) < 1e-7);
            let most = 18.0_f64.to_radians();
            assert!(angle(before, sub(to, from)) <= most && angle(sub(to, from), after) <= most);
            took[j] = (norm(sub(at[j], from)), norm(sub(to, at[j])));
        }
        took
    };
    // The joint cap, `twig_steer::NODE_TURN`.
    let cap = 0.45;
    let shoots = [
        vec![0.09; 4],
        vec![0.05, 0.12, 0.07, 0.10, 0.04],
        vec![0.03, 0.14],
    ];
    for lens in &shoots {
        for turn in [0.004, 0.02, 0.1, 0.3, cap] {
            let at = zigzag(lens, turn);
            let crooked = took(&at, (0.25, 1.0));
            for (i, len) in lens.iter().enumerate() {
                let straight = len - crooked[i].1 - crooked[i + 1].0;
                assert!(
                    straight >= 0.5 * len - 1e-12,
                    "{lens:?} at {turn}: internode {i} keeps {straight} of {len}"
                );
                // Even internodes that turn enough to fill their room
                // keep exactly their share.
                if lens[0] == 0.09 && turn >= 0.1 {
                    assert!((straight - 0.045).abs() < 1e-12, "{i}: {straight}");
                }
            }
            // Under needles: one radius, over three tenths of the shorter.
            let needled = took(&at, (0.3, 0.0));
            for j in 1..lens.len() {
                let arc = (0.2 * (0.5 * turn).tan()).min(0.3 * lens[j - 1].min(lens[j]));
                assert!((needled[j].0 - arc).abs() < 1e-12 && (needled[j].1 - arc).abs() < 1e-12);
            }
            // By degree between the two.
            for k in 0..100 {
                let at_degree = |k: i32| took(&at, (0.25, f64::from(k) / 100.0));
                for (a, b) in at_degree(k).iter().zip(at_degree(k + 1)) {
                    assert!((a.0 - b.0).abs() < 0.005 && (a.1 - b.1).abs() < 0.005);
                }
            }
        }
    }
}

/// A shoot of one internode has no joint, so its end turns as far as its
/// wood crooks: its straight wood stops two shares short of its length
/// and the rest bends to where its bud heads. Under kept needles, and
/// where the end does not turn, it stays one node, and the bend grows
/// from nothing with either. As it is drawn, into its tip along its last
/// chord, the wood's last heading is half the bud's turn and its tip
/// stands off the internode's line by a share times the sine of the turn
/// (review round 10, S15).
#[test]
fn a_shoot_of_one_internode_turns_at_its_end_as_far_as_its_wood_crooks() {
    use super::rng::{norm, sub, V3};
    use super::twigs::bend_nodes;
    let (len, most, along): (f64, f64, V3) = (0.08, 0.25, [1.0, 0.0, 0.0]);
    let at = [[0.0; 3], [len, 0.0, 0.0]];
    let bud = |turn: f64| [turn.cos(), turn.sin(), 0.0];
    assert_eq!(
        bend_nodes(&at, 1, bud(0.3), (0.3, 0.0)),
        vec![(at[1], along)]
    );
    assert_eq!(bend_nodes(&at, 1, along, (most, 1.0)), vec![(at[1], along)]);
    // A turn over less than a tenth of a millimetre is left out.
    for (crook, nodes) in [(1e-9, 1), (0.0024, 1), (0.0026, 2)] {
        assert_eq!(bend_nodes(&at, 1, bud(0.3), (most, crook)).len(), nodes);
    }
    for crook in [0.0026, 0.25, 0.5, 1.0] {
        let nodes = bend_nodes(&at, 1, bud(0.3), (most, crook));
        let half = crook * most * len;
        let tip = [len - half + half * bud(0.3)[0], half * bud(0.3)[1], 0.0];
        assert_eq!(nodes.len(), 2);
        assert!(norm(sub(nodes[0].0, [len - 2.0 * half, 0.0, 0.0])) < 1e-12);
        assert!(norm(sub(nodes[1].0, tip)) < 1e-12);
        assert!(nodes[0].1 == along && nodes[1].1 == bud(0.3));
        let chord = sub(nodes[1].0, nodes[0].0);
        assert!((chord[1].atan2(chord[0]) - 0.15).abs() < 1e-9);
        assert!((nodes[1].0[1] - half * 0.3_f64.sin()).abs() < 1e-12);
    }
    // A slight turn bends at the wood's radius, short of its room.
    let slight = bend_nodes(&at, 1, bud(0.002), (most, 1.0));
    assert!((norm(sub(at[1], slight[0].0)) - 2.0 * 2.0 * 0.001_f64.tan()).abs() < 1e-9);
}

/// The turned end of a shoot of one internode stays over the ground: it
/// is levelled off from the corner it turns about, so a shoot lifted to
/// the clearance does not dip back under it, nor one falling to it, at
/// any length, slope, share of crook or turn its bud asks, and its tip
/// is never lower than the clearance and the unturned tip both. In
/// free air its end turns no more than a joint (review round 10,
/// S13: an 8 cm shoot born at 0.204 m and lifted to 0.22 m ended at
/// 0.216 m when its bud headed level).
#[test]
fn a_turned_end_stays_over_the_ground() {
    use super::rng::{add, scale, unit_or, V3};
    use super::twig_steer::{level_radius, turn_between, CLEARANCE};
    use super::twigs::{bend_nodes, bud_heading};
    let (most, least) = (0.25, 0.12);
    let level = level_radius(0.1485);
    let emitted = |tip: V3, d: V3, to: V3, len: f64, crook: f64| {
        let bud = bud_heading(
            tip,
            d,
            to,
            crook * most * len,
            least * crook,
            level,
            CLEARANCE,
        );
        let at = [add(tip, scale(d, -len)), tip];
        let nodes = bend_nodes(&at, 1, bud, (most, crook));
        (nodes[nodes.len() - 1].0, bud)
    };
    // The reviewer's shoot.
    let d = unit_or([0.96_f64.sqrt(), 0.0, 0.2], [1.0, 0.0, 0.0]);
    let tip = add([0.0, 0.0, 0.204], scale(d, 0.08));
    let (end, _) = emitted(tip, d, [1.0, 0.0, 0.0], 0.08, 1.0);
    assert!(end[2] >= CLEARANCE - 1e-9, "ends at {:.4} m", end[2]);
    for len in [0.04, 0.08, 0.1485] {
        for crook in [0.05, 0.23, 1.0] {
            // From under the clearance to over it, and in free air.
            let heights = (0..=40).map(|k| CLEARANCE - 0.02 + 0.004 * f64::from(k));
            for up in heights.chain([CLEARANCE + level + len, 3.0]) {
                for slope in [-0.9, -0.4, -0.1, 0.0, 0.2, 0.6] {
                    let d = unit_or([1.0, 0.0, slope], [1.0, 0.0, 0.0]);
                    for to in [[1.0, 0.0, 0.0], [0.6, 0.8, -0.5], [0.0, 0.0, -1.0]] {
                        let tip = [0.0, 0.0, up];
                        let to = unit_or(to, d);
                        let (end, bud) = emitted(tip, d, to, len, crook);
                        assert!(
                            end[2] >= CLEARANCE.min(up) - 1e-9,
                            "{len} m at {up:.3} m, slope {slope}: ends at {:.4} m",
                            end[2]
                        );
                        // In free air its end turns as a joint does,
                        // under the cap.
                        if up >= CLEARANCE + level + len {
                            assert!(turn_between(d, bud) < 0.45, "{len} m at {up:.3} m");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn rosemary_direct_stems_support_sprays_below_the_detail_floor() {
    let mut f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    f.skeleton.seed = 1;
    let floor = 0.005;
    let built = pipeline::build(
        &f,
        Request {
            detail: Detail {
                min_wood_radius: floor,
                foliage_prefix: 1.,
            },
            ..Request::drawn()
        },
    )
    .unwrap();
    let tree = &built.skeleton.tree;
    let trace =
        |radius| pipeline::surface::traced_with(tree, 1.1, &f.surface, true, radius).unwrap();
    let full = trace(0.);
    let coarse = trace(floor);
    let mut direct = 0;
    for i in tree.bearing_edges() {
        if tree.nodes[i].kind != crate::tree::NodeKind::Twig {
            direct += 1;
            let path = full.order[full.node_to_run[i] as usize];
            assert_eq!(
                coarse.order[coarse.node_to_run[i] as usize], path,
                "dropped bearing node {i}"
            );
        }
    }
    assert!(direct > 0);
    assert_eq!(
        built.outputs.curve.unwrap().runs.len(),
        coarse.curve.runs.len()
    );
}

#[test]
fn coarse_spruce_bears_directly_on_structural_wood() {
    let mut f = Preset::NorwaySpruce.parameters();
    f.age = 8.;
    f.skeleton.seed = 101;
    let built = pipeline::build(
        &f,
        Request {
            detail: Detail {
                min_wood_radius: 0.014,
                foliage_prefix: 1.,
            },
            ..Request::drawn()
        },
    )
    .unwrap();
    assert!(!built.outputs.leaves.unwrap().instances.is_empty());
    let tree = &built.skeleton.tree;
    for node in &tree.nodes {
        if node.kind == crate::tree::NodeKind::Twig {
            assert_ne!(
                tree.nodes[node.parent.unwrap() as usize].kind,
                crate::tree::NodeKind::Twig
            );
        }
    }
}

#[test]
fn a_short_persistent_spray_keeps_its_basal_needle() {
    let mut f = Preset::NorwaySpruce.parameters();
    f.age = 8.;
    f.skeleton.seed = 101;
    f.traits.form.shoot_max_m = 0.05;
    f.traits.form.twig_reach_m = 0.05;
    f.traits.wood.leaf_years = 0.5;
    f.traits.wood.p_max = 5.;
    let built = pipeline::build(&f, Request::drawn()).unwrap();
    assert!(!built.outputs.element.unwrap().positions.is_empty());
}

/// Two buds a centimetre apart on a shoot that bent after they were set each
/// keep a joint of their own. A joint no shoot leaves is a stub at full
/// girth, and the limb would start again beside it.
#[test]
fn close_buds_on_a_bent_shoot_keep_their_own_joints() {
    use super::arena::{Arena, Segment as Shoot, FLAG_ALIVE};
    use super::convert::{tree_from_parts, SeasonPose};
    use super::{light::LightField, sag::SaggedPose};

    let f = Preset::ScotsPine.parameters();
    let traits = f.traits.to_traits();
    let input = pipeline::GrowInput::of(&f).unwrap();
    let light = LightField::build(&[], traits.extinction_k);
    // A trunk, and its bearer after it along x; the bearer's buds' seats
    // turned 0.13 rad off it.
    let seat = |d: f64| [d * 0.13_f64.cos(), 0., -d * 0.13_f64.sin()];
    let ends = [
        (u32::MAX, [-1., 0., 0.], [0., 0., 0.]),
        (0, [0., 0., 0.], [1., 0., 0.]),
        (1, seat(0.80), [0.9, 0.2, 0.2]),
        (1, seat(0.81), [1.1, -0.2, 0.1]),
    ];
    // Grown long ago, and in this spring with the bearer.
    for (birth, elong) in [(1, 1.), (5, 0.9)] {
        let mut arena = Arena::default();
        let mut pose = SaggedPose::default();
        for (i, &(parent, base, tip)) in ends.iter().enumerate() {
            let chord = [0, 1, 2].map(|k: usize| tip[k] - base[k]);
            let length = chord.iter().map(|c| c * c).sum::<f64>().sqrt();
            let heading = chord.map(|c| c / length);
            let single = |v: [f64; 3]| v.map(|c| c as f32);
            arena.segs.push(Shoot {
                parent,
                key: i as u64 + 1,
                drive: 0.,
                recruitment: 1.,
                base: single(base),
                tip: single(tip),
                heading: single(heading),
                side: [0., 1., 0.],
                length,
                path_len: length,
                section: 0.001,
                sapwood: 0.001,
                pa: 0.05,
                peak_distal_leaf: 0.,
                dormant_buds: 0.,
                cohort_start: 0,
                cohort_len: 0,
                birth_year: if i == 0 { 0 } else { birth },
                debt_years: 0,
                order: u8::from(i > 1),
                flags: FLAG_ALIVE,
                wound: 0,
            });
            pose.bases.push(base);
            pose.tips.push(tip);
            pose.headings.push(heading);
            pose.sides.push([0., 1., 0.]);
        }
        let season = SeasonPose {
            shoot_elong: elong,
            ..SeasonPose::summer()
        };
        let tree = tree_from_parts(&arena, &light, &pose, 5, &traits, &input, season).unwrap();
        // The joints stand on the bearer's line, y and z both nought.
        let mut joints: Vec<_> = tree
            .nodes
            .iter()
            .skip(1)
            .filter(|n| n.position.y.abs() + n.position.z.abs() > 1e-6)
            .map(|n| tree.nodes[n.parent.unwrap() as usize].position)
            .filter(|p| p.y.abs() + p.z.abs() < 1e-6)
            .map(|p| p.x)
            .collect();
        joints.sort_by(f64::total_cmp);
        assert_eq!(joints.len(), 2, "{birth}: {joints:?}");
        assert!(
            (joints[0] - 0.80).abs() < 1e-3 && (joints[1] - 0.81).abs() < 1e-3,
            "born in year {birth}: buds at 0.80 and 0.81 m leave the shoot at {joints:?}"
        );
    }
}

/// The soil presses a young palm's years together. The youngest may have grown
/// next to nothing, straight up or aslant: it stands no lower than the others.
#[test]
fn a_stems_shortest_year_stands_on_the_ones_below() {
    use super::{
        convert::{tree_from_parts, SeasonPose},
        grow_closed_loop, ModelConstants,
    };
    let mut palm = Preset::DatePalm.parameters();
    palm.canopy.frond_establishment = 100.;
    let (traits, input) = (
        palm.traits.to_traits(),
        pipeline::GrowInput::of(&palm).unwrap(),
    );
    let mut g = grow_closed_loop(&traits, &ModelConstants::default(), 1, 3);
    let height = |i: &usize| g.sagged.tips[*i][2];
    let top = (0..g.arena.segs.len())
        .max_by(|a, b| height(a).total_cmp(&height(b)))
        .unwrap();
    let [x, y, z] = g.sagged.bases[top];
    for [aside, up] in [[0., 5e-5], [3e-5, 4e-5], [0., 1e-4], [9e-5, 9e-5]] {
        g.sagged.tips[top] = [x + aside, y, z + up];
        let summer = SeasonPose::summer();
        let tree =
            tree_from_parts(&g.arena, &g.light, &g.sagged, 3, &traits, &input, summer).unwrap();
        for node in tree.nodes.iter().skip(1).filter(|n| n.stem) {
            let below = &tree.nodes[node.parent.unwrap() as usize];
            let rise = node.position.y - below.position.y;
            assert!(rise > 5e-5, "{aside} aside, {up} up: rises {rise}");
        }
    }
}
