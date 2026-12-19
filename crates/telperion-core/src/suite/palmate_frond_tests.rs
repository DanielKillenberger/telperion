//! palmate-compound-and-fan-fronds: `leafletFanSpread` gathers a compound
//! leaf's leaflets from along its rachis to its end, the hastula, and
//! `leafletFanArc` fans them about it. One law draws the pinnate leaf, the
//! costapalmate and the palmate, on a rosette's frond and on a placement on
//! wood alike; at no spread it is the pinnate leaf to the bit.
use std::hash::{DefaultHasher, Hash, Hasher};
use telperion_core::{
    capability,
    foliage::{self, plan, transform_point, CanopyParams, Rachis, RECORD_UNQUANTISED},
    math::Vec3,
    mesh::TreeMesh,
    pipeline::{self, executor, FieldRequest, Request},
    presets::{Family, Preset},
    tree::Tree,
};

/// What "on the hastula" admits: the brief's millimetre.
const ON: f64 = 1e-3;
/// The thinnest wood the engine draws (`space.rs`).
const FINEST: f64 = 2e-4;
/// Where the hand-drawn leaves below leave from, and on what heading: one
/// whose frame is the world's (`lift` straight up).
const POINT: Vec3 = Vec3::new(0.3, 5.0, -0.2);
const HEADING: Vec3 = Vec3::X;

/// A compound leaf's table: `n` leaflets on two metres of rachis.
fn table(n: usize, spread: f64, arc: f64, arch: f64) -> CanopyParams {
    CanopyParams {
        leaflet_count: n as f64,
        rachis_length: 2.0,
        rachis_arch: arch,
        leaflet_pitch: 50.0,
        leaflet_fan_spread: spread,
        leaflet_fan_arc: arc,
        ..CanopyParams::default()
    }
}

/// Where each leaflet of `p`'s leaf leaves it and the way it points.
fn leaf(p: CanopyParams, n: usize) -> Vec<(Vec3, Vec3)> {
    foliage::leaflets(POINT, HEADING, (p, Some(0.02)), n, None)
        .map(|l| (l.at, l.axis))
        .collect()
}

/// The degrees `axis` is turned from `run` in the frond's surface there,
/// signed by its side: about `lift` made square to the run, which is what
/// a fan opens about.
fn off(axis: Vec3, run: Vec3, lift: Vec3) -> f64 {
    let surface = (lift - run * run.dot(lift)).normalized();
    axis.dot(surface.cross(run))
        .atan2(axis.dot(run))
        .to_degrees()
}

/// A fan's leaflets by their place: each at the middle of its own share of
/// the arc, `n` shares across it.
fn fanned(mut fan: Vec<f64>, arc: f64, what: &str) {
    let n = fan.len();
    fan.sort_by(f64::total_cmp);
    let step = arc / n as f64;
    for (j, angle) in fan.iter().enumerate() {
        let place = (j as f64 + 0.5) * step - arc / 2.;
        assert!(
            (angle - place).abs() < 1e-6,
            "{what}, {n} over {arc}: leaflet {j} at {angle}, not {place}"
        );
    }
}

/// A fan palm no preset ships: the date palm's stem and crown under a
/// frond of 28 segments on a short arched petiole, gathered by `spread`.
fn fan_palm(spread: f64, age: f64) -> Family {
    let mut f = Preset::DatePalm.parameters();
    (f.skeleton.seed, f.age) = (1, age);
    let c = &mut f.canopy;
    (c.leaflet_count, c.rachis_length, c.rachis_arch) = (28.0, 1.8, -0.25);
    (c.acanthophylls, c.rachis_width) = (0.0, 0.08);
    (c.leaflet_fan_spread, c.leaflet_fan_arc) = (spread, 300.0);
    f
}

/// The family grown and clothed, and its CPU build with every leaf's
/// transform as placement made it, before the box quantised it.
fn built(f: &Family) -> (Tree, TreeMesh) {
    let x = executor::grow(f).unwrap().expansion().unwrap();
    RECORD_UNQUANTISED.with(|r| r.set(true));
    let mesh = x.mesh();
    RECORD_UNQUANTISED.with(|r| r.set(false));
    (x.tree().clone(), mesh.unwrap())
}

fn axes(tree: &Tree, f: &Family) -> Vec<Rachis> {
    let blade = foliage::blade(&executor::element(f.element).unwrap());
    foliage::rachises(tree, &f.canopy, blade)
}

fn base_of(m: &[f32; 16]) -> Vec3 {
    Vec3::new(m[12].into(), m[13].into(), m[14].into())
}

fn bases(mesh: &TreeMesh) -> Vec<Vec3> {
    mesh.foliage
        .instances
        .unquantised
        .iter()
        .map(base_of)
        .collect()
}

/// How far `p` stands off the polyline through `points`.
fn off_line(points: &[Vec3], p: Vec3) -> f64 {
    let ends = points.iter().map(|q| q.distance(p));
    let spans = points.windows(2).map(|w| {
        let run = w[1] - w[0];
        let t = ((p - w[0]).dot(run) / run.length_squared()).clamp(0., 1.);
        p.distance(w[0] + run * t)
    });
    ends.chain(spans).fold(f64::INFINITY, f64::min)
}

/// Every leaf's transform before quantisation, every drawn wood point and
/// the leaves' own packed words, folded by their bits.
fn digest(mesh: &TreeMesh) -> u64 {
    let mut h = DefaultHasher::new();
    let leaves = &mesh.foliage.instances;
    for m in &leaves.unquantised {
        m.map(f32::to_bits).hash(&mut h);
    }
    leaves.leaves.hash(&mut h);
    for p in &mesh.curve.points {
        let c = p.centre;
        [c.x, c.y, c.z, p.radius].map(f64::to_bits).hash(&mut h);
    }
    h.finish()
}

#[test]
fn the_vocabulary_expresses_the_palmate_frond() {
    assert!(capability::EXPRESSED
        .iter()
        .any(|c| c.name == "palmate-frond"));
    assert!(capability::UNEXPRESSED
        .iter()
        .all(|c| c.name != "palmate-frond"));
}

/// At no spread every leaflet is the pinnate leaf's own, to the bit: its
/// station evenly along the rachis and its pitch to alternating sides,
/// computed here as the engine computed them before the fan, whatever the
/// arc says. The date palm's own table, arched, closed and spined.
#[test]
fn at_no_spread_the_leaf_is_the_pinnate_leaf_to_the_bit() {
    let palm = Preset::DatePalm.parameters().canopy;
    let plain = CanopyParams {
        terminal_leaflet: 0.35,
        ..table(9, 0.0, 180.0, 0.3)
    };
    for p in [palm, plain] {
        let n = p.leaflet_count as usize;
        let (lift, _) = foliage::frame(HEADING);
        let girth = 0.02;
        let turned = CanopyParams {
            leaflet_fan_arc: 317.0,
            ..p
        };
        let drawn = leaf(p, n);
        assert_eq!(drawn.len(), n);
        for (drawn, arc) in [(drawn, p), (leaf(turned, n), turned)] {
            for (k, (at, axis)) in drawn.into_iter().enumerate() {
                let t = (k + 1) as f64 / n as f64;
                let (was, run) = foliage::rachis(POINT, HEADING, lift, &arc, girth, t);
                let closing = if k + 1 == n {
                    1. - p.terminal_leaflet
                } else {
                    1.
                };
                let hand = if k % 2 == 0 { 1. } else { -1. };
                let spine = (k as f64) < p.acanthophylls && p.acanthophyll_length > 0.;
                let pitch = match spine {
                    true => p.acanthophyll_pitch,
                    false => p.leaflet_pitch,
                }
                .to_radians();
                let pointed = run.rotate(lift, hand * pitch * closing);
                let bits = |v: Vec3| [v.x, v.y, v.z].map(f64::to_bits);
                assert_eq!(bits(at), bits(was), "leaflet {k} of {n} moved");
                assert_eq!(bits(axis), bits(pointed), "leaflet {k} of {n} turned");
            }
        }
    }
}

/// The date palm is the tree it was: with its arc turned and no spread it
/// draws every leaf, every packed word and every point of wood to the bit
/// (its pins, `suite/catalogue/pins.rs`, hold the shipped table itself to
/// what it was before the rows).
#[test]
fn the_date_palm_reads_no_arc_without_a_spread() {
    let _turn = crate::one_tree::turn();
    let mut f = Preset::DatePalm.parameters();
    f.age = 25.0;
    assert_eq!(f.canopy.leaflet_fan_spread, 0.0);
    let (_, shipped) = built(&f);
    f.canopy.leaflet_fan_arc = 317.0;
    let (_, turned) = built(&f);
    assert!(shipped.foliage.instances.len() > 1000);
    assert_eq!(digest(&shipped), digest(&turned));
}

/// At a whole spread every leaflet leaves the rachis's end, and they share
/// the arc evenly, centred on the rachis: the palmate hand of seven over
/// half a turn, the fan palm's 28 over 300 degrees, an even count, a pair.
/// An arched rachis gathers them at its own arched end, and a whole turn is
/// filled once: no two leaflets on one line, a pair opposite each other.
#[test]
fn at_a_whole_spread_the_leaflets_fan_from_the_hastula() {
    for (n, arc, arch) in [
        (7, 180.0, 0.0),
        (28, 300.0, -0.4),
        (5, 160.0, 0.2),
        (6, 200.0, 0.0),
        (2, 90.0, 0.0),
        (7, 360.0, 0.0),
        (2, 360.0, 0.3),
    ] {
        let p = table(n, 1.0, arc, arch);
        let (lift, _) = foliage::frame(HEADING);
        let (hastula, run) = foliage::rachis(POINT, HEADING, lift, &p, 0.02, 1.0);
        let drawn = leaf(p, n);
        let fan: Vec<f64> = drawn
            .iter()
            .map(|&(at, axis)| {
                assert_eq!(at, hastula, "{n} leaflets: a base off the hastula");
                off(axis, run, lift)
            })
            .collect();
        fanned(fan, arc, "a free frond");
        for (i, a) in drawn.iter().enumerate() {
            for b in &drawn[..i] {
                let apart = a.1.dot(b.1).clamp(-1., 1.).acos().to_degrees();
                let least = (arc / n as f64).min(360. - arc * (n - 1) as f64 / n as f64);
                assert!(apart > least - 1e-6, "{n} over {arc}: two {apart} apart");
            }
        }
        // Each side's leaflets step inward from the base to the tip.
        for (k, pair) in drawn.windows(3).enumerate() {
            let (outer, inner) = (off(pair[0].1, run, lift), off(pair[2].1, run, lift));
            assert!(inner.abs() < outer.abs(), "leaflet {k} of {n}");
        }
    }
}

/// The costapalmate leaf is strictly between: at half a spread every
/// leaflet stands strictly between its pinnate station and the hastula,
/// halfway on a straight rachis, and points strictly between its pinnate
/// pitch and its place in the fan.
#[test]
fn the_costapalmate_leaf_is_strictly_between() {
    for (n, arc) in [(7, 180.0), (28, 300.0)] {
        let at = |spread: f64| leaf(table(n, spread, arc, 0.0), n);
        let (pinnate, costa, palmate) = (at(0.0), at(0.5), at(1.0));
        let (lift, _) = foliage::frame(HEADING);
        for k in 0..n {
            let x = |l: &[(Vec3, Vec3)]| (l[k].0 - POINT).dot(HEADING);
            let turn = |l: &[(Vec3, Vec3)]| off(l[k].1, HEADING, lift);
            let (a, m, b) = (x(&pinnate), x(&costa), x(&palmate));
            assert!((m - (a + b) / 2.).abs() < 1e-12, "leaflet {k} of {n}");
            if k + 1 < n {
                assert!(a < m && m < b, "leaflet {k} of {n}: {a} {m} {b}");
            }
            let (a, m, b) = (turn(&pinnate), turn(&costa), turn(&palmate));
            assert!((m - (a + b) / 2.).abs() < 1e-9, "leaflet {k} of {n}");
            if (a - b).abs() > 1e-9 {
                assert!(a.min(b) < m && m < a.max(b), "leaflet {k} of {n}");
            }
        }
        // The leaflet-bearing span shortens as the spread rises.
        let span = |l: &[(Vec3, Vec3)]| l[n - 1].0.distance(l[0].0);
        assert!(span(&pinnate) > span(&costa) && span(&costa) > span(&palmate));
        assert_eq!(span(&palmate), 0.0);
    }
}

/// A walk from the pinnate leaf to the palmate at one seed pops nowhere:
/// over 512 even steps no leaflet's base moves further than the rachis
/// runs in a step, nor turns further than the fan opens in one.
#[test]
fn the_leaf_walks_from_pinnate_to_palmate_without_a_pop() {
    const STEPS: usize = 512;
    for (n, arc, arch) in [(7, 180.0, 0.0), (28, 300.0, -0.4), (12, 360.0, 0.6)] {
        let at = |i: usize| leaf(table(n, i as f64 / STEPS as f64, arc, arch), n);
        let step = 1. / STEPS as f64;
        let length = 2.0 * (1. + 2. * f64::abs(arch));
        // The pitch closes about the lift as the fan opens about the
        // surface, and the two differ on an arched rachis.
        let turn = (arc / 2.).to_radians() + 50f64.to_radians() + 2. * f64::abs(arch);
        let (mut moved, mut turned) = (0f64, 0f64);
        let mut before = at(0);
        for i in 1..=STEPS {
            let now = at(i);
            for (a, b) in before.iter().zip(&now) {
                moved = moved.max(a.0.distance(b.0));
                turned = turned.max(a.1.dot(b.1).clamp(-1., 1.).acos());
            }
            before = now;
        }
        assert!(moved > 0. && moved <= length * step * 1.01, "{n}: {moved}");
        assert!(turned > 0. && turned <= turn * step * 1.01, "{n}: {turned}");
    }
}

/// On the fan palm, grown whole: every segment's base stands on its
/// frond's hastula, the wood petiole's last point, well inside a
/// millimetre; no petiole runs past its fan or doubles a point; and every
/// petiole tapers and is never thinner than the finest wood.
#[test]
fn a_fan_palms_segments_stand_on_its_petioles_ends() {
    let _turn = crate::one_tree::turn();
    let f = fan_palm(1.0, 40.0);
    let (tree, mesh) = built(&f);
    let (axes, bases) = (axes(&tree, &f), bases(&mesh));
    assert!(axes.len() > 20, "{} fronds", axes.len());
    assert_eq!(bases.len(), mesh.foliage.instances.len());
    let hastulas: Vec<Vec3> = axes.iter().map(|a| *a.points.last().unwrap()).collect();
    let worst = bases
        .iter()
        .map(|b| {
            hastulas
                .iter()
                .map(|h| h.distance(*b))
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0., f64::max);
    println!(
        "{} fronds, worst base {worst:.2e} m off its hastula",
        axes.len()
    );
    assert!(worst < ON / 100., "a base {worst} m off every hastula");
    for (axis, hastula) in axes.iter().zip(&hastulas) {
        let borne = bases.iter().filter(|b| b.distance(*hastula) < ON).count();
        assert!(borne >= 2, "a petiole ends on no fan");
        assert!(axis.points.windows(2).all(|w| w[0].distance(w[1]) > 1e-4));
        let r = &axis.radii;
        assert!(r.iter().all(|&r| r >= FINEST) && r.windows(2).all(|w| w[1] <= w[0]));
        // The petiole keeps the arch the rachis had: more than one span.
        assert!(axis.points.len() > 3, "a straight stick");
    }
    // The drawn wood carries each of them: the curve holds every hastula.
    for hastula in &hastulas {
        let on = |p: &telperion_core::surface::CurvePoint| p.centre.distance(*hastula) < 1e-6;
        assert!(mesh.curve.points.iter().any(on), "an undrawn hastula");
    }
}

/// The costapalmate palm, grown whole at half a spread and almost whole:
/// every segment's base lies on its frond's drawn axis, and each axis ends
/// where its last segment stands, with no wood past it.
#[test]
fn a_costapalmate_palms_segments_stand_on_its_costas() {
    let _turn = crate::one_tree::turn();
    for spread in [0.5, 0.999] {
        let f = fan_palm(spread, 40.0);
        let (tree, mesh) = built(&f);
        let (axes, bases) = (axes(&tree, &f), bases(&mesh));
        let worst = bases
            .iter()
            .map(|b| {
                let off = axes.iter().map(|a| off_line(&a.points, *b));
                off.fold(f64::INFINITY, f64::min)
            })
            .fold(0., f64::max);
        println!("spread {spread}: worst base {worst:.2e} m off its axis");
        assert!(worst < ON / 100., "spread {spread}: a base {worst} m off");
        let near = |p: Vec3| bases.iter().any(|b| b.distance(p) < 1e-5);
        for axis in &axes {
            assert!(near(*axis.points.last().unwrap()), "wood past the fan");
            assert!(axis.points.windows(2).all(|w| w[0] != w[1]));
        }
        assert!(mesh.wood.is_none() || mesh.curve.points.iter().all(|p| p.centre.is_finite()));
    }
}

/// The whole palm walks from pinnate to fan without a pop: the same
/// leaves at every step, each within a step's run of where one stood the
/// step before, and each frond's axis within a step's run of itself.
#[test]
fn the_palm_walks_from_pinnate_to_fan_without_a_pop() {
    let _turn = crate::one_tree::turn();
    const STEPS: usize = 8;
    let at = |i: usize| {
        let f = fan_palm(i as f64 / STEPS as f64, 16.0);
        let (tree, mesh) = built(&f);
        (axes(&tree, &f), bases(&mesh))
    };
    let c = fan_palm(0.0, 16.0).canopy;
    // What a station moves in one step, with the chord a span of the
    // pinnate rachis cuts off its arch.
    let run = c.rachis_length * (1. + 2. * c.rachis_arch.abs()) / STEPS as f64 * 1.01 + ON;
    let mut before = at(0);
    for i in 1..=STEPS {
        let now = at(i);
        assert_eq!(now.1.len(), before.1.len(), "step {i} changed the leaves");
        assert_eq!(now.0.len(), before.0.len(), "step {i} changed the fronds");
        for b in &now.1 {
            let nearest = before.1.iter().map(|a| a.distance(*b));
            let moved = nearest.fold(f64::INFINITY, f64::min);
            assert!(moved <= run, "step {i}: a leaf {moved} m from any before");
        }
        for (a, b) in before.0.iter().zip(&now.0) {
            assert_eq!(a.at, b.at);
            assert_eq!(a.points[0], b.points[0], "step {i} moved a frond's base");
            for (from, to) in [(a, b), (b, a)] {
                for p in &from.points {
                    let moved = off_line(&to.points, *p);
                    assert!(moved <= run, "step {i}: an axis {moved} m off itself");
                }
            }
        }
        before = now;
    }
}

/// The leaf plan bounds the fan as placement draws it: one box a segment,
/// each placed segment's every vertex inside a box of its own, on the fan
/// palm grown whole and on the young one whose fronds rest on the ground;
/// and the box the leaves are packed against holds them, so none is
/// clamped: each stored leaf stands within a millimetre of where placement
/// put it.
#[test]
fn the_plan_and_the_box_hold_every_segment_of_the_fan() {
    let _turn = crate::one_tree::turn();
    for (spread, age) in [(1.0, 40.0), (0.6, 40.0), (1.0, 12.0)] {
        let family = fan_palm(spread, age);
        let request = Request {
            leaves: true,
            field: Some(FieldRequest {
                n: 24,
                limb_order: None,
            }),
            ..Request::default()
        };
        RECORD_UNQUANTISED.with(|r| r.set(true));
        let built = pipeline::build(&family, request);
        RECORD_UNQUANTISED.with(|r| r.set(false));
        let built = built.unwrap();
        let o = &built.outputs;
        let (plan, element) = (o.plan.as_ref().unwrap(), o.element.as_ref().unwrap());
        let leaves = &o.leaves.as_ref().unwrap().instances;
        assert!(leaves.len() > 100, "{} leaves", leaves.len());
        assert_eq!(plan.descriptors.len(), leaves.len(), "one box a segment");
        let holds = |d: &plan::Descriptor, m: &[f32; 16]| {
            let [a, b] = d.endpoints;
            let (centre, run) = ((a + b) * 0.5, (b - a) * 0.5);
            let along = run.normalized();
            let across = along.cross(d.side).normalized();
            base_of(m).distance(centre) <= run.length() + d.side.length() + d.radii[0] + 1e-6
                && element.positions.iter().all(|v| {
                    let r = transform_point(m, *v) - centre;
                    r.dot(along).abs() <= run.length() + 1e-6
                        && r.dot(d.side.normalized()).abs() <= d.side.length() + 1e-6
                        && r.dot(across).abs() <= d.radii[0] + 1e-6
                })
        };
        let candidates: Vec<Vec<usize>> = leaves
            .matrices()
            .map(|m| {
                (0..plan.descriptors.len())
                    .filter(|&i| holds(&plan.descriptors[i], &m))
                    .collect()
            })
            .collect();
        let unheld = candidates.iter().filter(|c| c.is_empty()).count();
        assert_eq!(unheld, 0, "spread {spread} at {age}: outside every box");
        let matched = super::field_fronds::matching(&candidates, plan.descriptors.len());
        assert_eq!(matched, leaves.len(), "spread {spread} at {age}");
        let clamped = leaves
            .matrices()
            .zip(&leaves.unquantised)
            .map(|(stored, placed)| base_of(&stored).distance(base_of(placed)))
            .fold(0., f64::max);
        assert!(clamped < ON, "a leaf packed {clamped} m from its place");
        let bounds = leaves.bounds(element).unwrap().unwrap();
        for m in leaves.matrices() {
            for v in &element.positions {
                let p = transform_point(&m, *v);
                let inside = (bounds.min.x..=bounds.max.x).contains(&p.x)
                    && (bounds.min.y..=bounds.max.y).contains(&p.y)
                    && (bounds.min.z..=bounds.max.z).contains(&p.z);
                assert!(inside, "a segment outside the leaves' box");
            }
        }
    }
}

/// The area of an element's triangles from index `from` on.
fn area(e: &foliage::Element, from: usize) -> f64 {
    let at = |i: u32| e.positions[i as usize];
    let triangles = e.indices[from..].chunks_exact(3);
    triangles
        .map(|t| (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0])).length() / 2.)
        .sum()
}

/// The leaf a grown shoot carries, with seven leaflets a hand, on a
/// petiole `connector` long (the beech's own where none is given).
fn hand_on(spread: f64, connector: Option<f64>) -> (foliage::Element, foliage::Element) {
    let mut element = Preset::EuropeanBeech.parameters().element;
    element.connector_length = connector.unwrap_or(element.connector_length);
    let base = executor::element(element).unwrap();
    let p = CanopyParams {
        rachis_length: 0.1,
        ..table(7, spread, 180.0, 0.0)
    };
    (
        foliage::compound(base.clone(), &element, &p, 7).unwrap(),
        base,
    )
}

fn hand(spread: f64) -> (foliage::Element, foliage::Element) {
    hand_on(spread, None)
}

/// A broadleaf bears the palmate hand by the same two rows: its shoots
/// carry one element a spray, so the leaf itself is compound, one petiole
/// and from its end the blade drawn once a leaflet by the law that stands
/// a frond's. At a whole spread the seven share half a turn evenly in the
/// leaf's own plane about the rachis's end; at none they are the pinnate
/// leaf, each on its station of the drawn rachis; and a table that groups
/// none is the element it was.
#[test]
fn a_shoots_leaf_is_a_palmate_hand_of_its_own_blade() {
    let (palmate, base) = hand(1.0);
    let a = base.anatomy.as_ref().unwrap();
    let (blade, whole) = (a.vertices.end, base.positions.len());
    let hastula = base.positions[blade + 9];
    assert!(hastula.y > 0. && hastula.x == 0. && hastula.z == 0.);
    palmate.validate().unwrap();
    // Seven blades, the rachis and a stalk a leaflet: the petiole's
    // vertices once more for each.
    assert_eq!(
        palmate.positions.len(),
        whole + 6 * blade + 8 * (whole - blade)
    );
    // The rachis's end, a tenth of a metre on from the petiole's.
    let end = hastula + Vec3::Y * 0.1;
    assert_eq!(palmate.coords.len(), 2 * palmate.positions.len());
    assert_eq!(palmate.anatomy, base.anatomy, "the anatomy names one blade");
    assert_eq!(
        palmate.positions[blade..whole],
        base.positions[blade..],
        "one petiole"
    );
    assert_eq!(palmate.levels.len(), base.levels.len());
    let finest = palmate.levels.last().unwrap();
    let range = finest.indices.start as usize..finest.indices.end as usize;
    assert_eq!(palmate.level_indices[range], palmate.indices[..]);
    // The blade's tip, the vertex furthest up the base's own blade.
    let tip = (0..blade)
        .max_by(|i, j| base.positions[*i].y.total_cmp(&base.positions[*j].y))
        .unwrap();
    let reach = base.positions[tip].distance(hastula);
    let tips = |e: &foliage::Element| -> Vec<Vec3> {
        let copy = |i: usize| {
            if i == 0 {
                tip
            } else {
                whole + (i - 1) * blade + tip
            }
        };
        (0..7).map(|i| e.positions[copy(i)] - end).collect()
    };
    let fan: Vec<f64> = tips(&palmate)
        .iter()
        .map(|t| {
            assert!(
                (t.length() - reach).abs() < 1e-9,
                "a leaflet off the rachis's end"
            );
            assert!(t.z.abs() < 1e-6 * reach + base.positions[tip].z.abs() + 1e-9);
            t.x.atan2(t.y).to_degrees()
        })
        .collect();
    let spaced = |mut fan: Vec<f64>, what: &str| {
        fan.sort_by(f64::total_cmp);
        for (j, angle) in fan.iter().enumerate() {
            let place = (j as f64 + 0.5) * 180. / 7. - 90.;
            assert!(
                (angle - place).abs() < 0.5,
                "{what}: leaflet {j} at {angle}"
            );
        }
    };
    spaced(fan, "the beech's petiole");
    // The leaf's frame is its own, not the world's: a petiole a tenth of a
    // millimetre long, and a leaf with none, open the same hand.
    let (short, stub) = hand_on(1.0, Some(1e-4));
    let stub = stub.positions[blade + 9];
    assert!(stub.y < FINEST, "the petiole is not short");
    let turned = |e: &foliage::Element, from: Vec3| -> Vec<f64> {
        let at = |i: usize| {
            e.positions[if i == 0 {
                tip
            } else {
                whole + (i - 1) * blade + tip
            }]
        };
        let off = (0..7).map(|i| at(i) - from);
        off.map(|t| t.x.atan2(t.y).to_degrees()).collect()
    };
    spaced(turned(&short, stub + Vec3::Y * 0.1), "a short petiole");
    let bare = foliage::Element {
        anatomy: None,
        ..base.clone()
    };
    let p = CanopyParams {
        rachis_length: 0.1,
        ..table(7, 1.0, 180.0, 0.0)
    };
    let card = foliage::compound(bare, &Preset::EuropeanBeech.parameters().element, &p, 7).unwrap();
    assert_eq!(card.positions.len(), 7 * whole);
    let ends = (0..7).map(|i| card.positions[i * whole + tip]);
    spaced(
        ends.map(|t| t.x.atan2(t.y).to_degrees()).collect(),
        "a leaf with no petiole",
    );
    // Seven blades' area on the one petiole, and after them the rachis's
    // and the leaflets' stalks'.
    let (one, petiole) = (area(&base, 0), area(&base, a.indices.end));
    let rachis = area(&palmate, base.indices.len() + 6 * a.indices.end);
    let seven = area(&palmate, 0) - rachis;
    assert!(((seven - petiole) / (one - petiole) - 7.).abs() < 1e-6);
    // The rachis is the petiole drawn on: it leaves the petiole's end and
    // ends where the hand opens, and every level of the leaf draws some of
    // it, so no level's hand floats off its petiole.
    let stretch = whole + 6 * blade;
    assert!(rachis > 0. && palmate.positions[stretch + 8].distance(hastula) < 1e-12);
    assert!(palmate.positions[stretch + 9].distance(end) < 1e-12);
    for level in &palmate.levels {
        let range = level.indices.start as usize..level.indices.end as usize;
        let on_rachis = |v: &u32| *v as usize >= stretch;
        assert!(
            palmate.level_indices[range].iter().any(on_rachis),
            "a level of deviation {} draws no rachis",
            level.deviation
        );
    }
    // A rachis too short to leave the petiole's end draws nothing, and the
    // hand opens on the petiole, each leaflet on its own stalk.
    let short = CanopyParams {
        rachis_length: 1e-300,
        ..table(7, 1.0, 180.0, 0.0)
    };
    let seated = foliage::compound(
        base.clone(),
        &Preset::EuropeanBeech.parameters().element,
        &short,
        7,
    )
    .unwrap();
    seated.validate().unwrap();
    assert_eq!(
        seated.positions.len(),
        whole + 6 * blade + 7 * (whole - blade)
    );
    // The most a leaf tapers leaves every leaflet a drawn blade.
    for n in [2, 7] {
        let tapered = CanopyParams {
            rachis_length: 0.1,
            leaflet_taper: 0.9,
            ..table(n, 1.0, 180.0, 0.0)
        };
        let leaf = foliage::compound(
            base.clone(),
            &Preset::EuropeanBeech.parameters().element,
            &tapered,
            n,
        )
        .unwrap();
        leaf.validate().unwrap();
    }
    // The pinnate leaf: each leaflet on its own station of the rachis, in
    // two rows either side, so those of a row share a heading.
    let (pinnate, _) = hand(0.0);
    let seat = |i: usize| pinnate.positions[if i == 0 { 0 } else { whole + (i - 1) * blade }];
    for i in 0..7 {
        let station = hastula + Vec3::Y * (0.1 * (i + 1) as f64 / 7.);
        assert!(
            seat(i).distance(station) < 1e-12,
            "leaflet {i} off its station"
        );
    }
    let rows: Vec<Vec3> = (0..7).map(|i| tips(&pinnate)[i] + end - seat(i)).collect();
    assert!(rows[0].distance(rows[2]) < 1e-9 && rows[1].distance(rows[3]) < 1e-9);
    assert!(rows[0].distance(rows[1]) > reach);
    // No grouping, no change.
    let lone = CanopyParams {
        leaflet_fan_spread: 1.0,
        ..CanopyParams::default()
    };
    assert_eq!(
        foliage::compound(
            base.clone(),
            &Preset::EuropeanBeech.parameters().element,
            &lone,
            1
        )
        .unwrap(),
        base
    );
}

/// A frond lying on the ground fans on it. One that met the ground
/// straight down lies along its own lift, and one that met it on a slant
/// lies level where it was headed; at a whole spread the segments of each
/// share the arc in the ground's plane, no two on one line.
#[test]
fn a_resting_frond_fans_on_the_ground() {
    let slant = Vec3::new(0.6, -0.8, 0.0);
    for heading in [Vec3::new(0.0, -1.0, 0.0), slant] {
        let p = table(7, 1.0, 180.0, 0.0);
        let from = Vec3::new(0.0, 0.81, 0.0);
        let (lift, _) = foliage::frame(heading);
        let (hastula, run) = foliage::rachis(from, heading, lift, &p, 0.02, 1.0);
        assert!(run.y == 0.0 && hastula.y <= 0.02, "the frond does not rest");
        let fan = foliage::leaflets(from, heading, (p, Some(0.02)), 7, None)
            .map(|l| {
                assert!(l.axis.y.abs() < 1e-9, "a segment leaves the ground");
                assert!((l.sky - Vec3::Y).length() < 1e-9, "a segment faces aside");
                l.axis
                    .dot(Vec3::Y.cross(run))
                    .atan2(l.axis.dot(run))
                    .to_degrees()
            })
            .collect();
        fanned(fan, 180.0, "a resting frond");
    }
}

/// A table off its rails is refused by its row's name before any leaflet
/// is drawn of it, on a build that asks for the leaves alone: a count past
/// the rail, a spread past one and an arc past a whole turn.
#[test]
fn a_shoots_leaf_off_its_rails_is_refused_by_name() {
    let _turn = crate::one_tree::turn();
    let stated = |[count, spread, arc, taper]: [f64; 4]| {
        let mut f = Preset::EuropeanBeech.parameters();
        (f.skeleton.seed, f.age) = (3, 6.0);
        let c = &mut f.canopy;
        (c.leaflet_count, c.rachis_length) = (count, 0.1);
        (c.leaflet_fan_spread, c.leaflet_fan_arc) = (spread, arc);
        c.leaflet_taper = taper;
        let request = Request {
            leaves: true,
            ..Request::default()
        };
        pipeline::build(&f, request)
            .map(|_| ())
            .map_err(|e| e.to_string())
    };
    assert_eq!(stated([7.0, 1.0, 180.0, 0.0]), Ok(()));
    // The most a leaf tapers builds, through the whole pipeline.
    assert_eq!(stated([7.0, 1.0, 180.0, 0.9]), Ok(()));
    assert_eq!(stated([2.0, 1.0, 180.0, 0.9]), Ok(()));
    for (table, row) in [
        ([257.0, 1.0, 180.0, 0.0], "leaflet count"),
        ([1e12, 1.0, 180.0, 0.0], "leaflet count"),
        ([7.0, 1.5, 180.0, 0.0], "leaflet fan spread"),
        ([7.0, 1.0, 400.0, 0.0], "leaflet fan arc"),
        // The taper's rail keeps the basal pair a drawn blade.
        ([7.0, 1.0, 180.0, 0.95], "leaflet taper"),
        // A table that groups no leaflets is held to its rails as well.
        ([1.0, 1.5, 180.0, 0.0], "leaflet fan spread"),
        ([1.0, 0.0, 400.0, 0.0], "leaflet fan arc"),
        ([1.0, 0.0, 180.0, 1.0], "leaflet taper"),
        ([0.5, 0.0, 180.0, 0.0], "leaflet count"),
    ] {
        let refused = stated(table).unwrap_err();
        assert!(refused.contains(row), "{table:?} answered {refused}");
    }
}

/// An arched hand is one surface: every blade of it faces the way the fan
/// lies, the surface square to the rachis's end, and none the element's
/// flat face.
#[test]
fn an_arched_hands_blades_face_its_surface() {
    let base = executor::element(Preset::EuropeanBeech.parameters().element).unwrap();
    let a = base.anatomy.as_ref().unwrap();
    let (blade, whole) = (a.vertices.end, base.positions.len());
    let hastula = base.positions[blade + 9];
    let p = CanopyParams {
        rachis_length: 0.1,
        ..table(3, 1.0, 270.0, 0.5)
    };
    let hand = foliage::compound(
        base.clone(),
        &Preset::EuropeanBeech.parameters().element,
        &p,
        3,
    )
    .unwrap();
    let far = |by: fn(Vec3) -> f64| {
        let reach = |i: &usize| by(base.positions[*i] - hastula);
        (0..blade)
            .max_by(|i, j| reach(i).total_cmp(&reach(j)))
            .unwrap()
    };
    let (tip, wide) = (far(|v| v.y), far(|v| v.x));
    // The surface the fan lies in: square to the run at the rachis's end.
    let (lift, _) = foliage::frame(Vec3::Y);
    let run = (Vec3::Y + lift * (2. * p.rachis_arch)).normalized();
    let surface = (lift - run * run.dot(lift)).normalized();
    assert!(surface.dot(Vec3::Z) < 0.8, "the hand is not arched");
    // The rachis's end, where every blade of a whole spread leaves it: the
    // leaf's rachis is drawn straight, and its arch turns the headings.
    let end = hastula + Vec3::Y * p.rachis_length;
    for i in 0..3 {
        let at = |v: usize| {
            hand.positions[if i == 0 {
                v
            } else {
                whole + (i - 1) * blade + v
            }]
        };
        let axis = (at(tip) - end).normalized();
        let across = at(wide) - end;
        let side = (across - axis * axis.dot(across)).normalized();
        let face = side.cross(axis);
        let off = face.dot(surface).abs().clamp(0., 1.).acos().to_degrees();
        assert!(off < 10., "blade {i} faces {off} degrees off the hand");
    }
}

/// A compound leaf the machine cannot hold is refused by its store's name
/// and the bytes it asked for, before a vertex of it is drawn.
#[test]
fn a_leaf_the_machine_cannot_hold_is_refused_with_its_bytes() {
    let base = executor::element(Preset::EuropeanBeech.parameters().element).unwrap();
    let p = CanopyParams {
        rachis_length: 0.1,
        ..table(7, 1.0, 180.0, 0.0)
    };
    let refused = foliage::compound(
        base,
        &Preset::EuropeanBeech.parameters().element,
        &p,
        1 << 40,
    )
    .unwrap_err();
    let said = refused.to_string();
    assert!(
        matches!(
            refused,
            telperion_core::Error::Memory {
                store: "compound leaf",
                ..
            }
        ),
        "{said}"
    );
    assert!(said.contains("bytes"), "{said}");
}

/// The plan counts the leaflets the element draws, and no others: a crown
/// that could stand rosettes shares one blade with them (`foliage::hand`),
/// so its plan and its element are what they are with no leaflets stated.
#[test]
fn the_plan_groups_what_the_element_groups() {
    let _turn = crate::one_tree::turn();
    let reached = |count: f64, cap: f64, rachis: f64, leaf: Option<(f64, f64)>| {
        let mut f = Preset::EuropeanBeech.parameters();
        (f.skeleton.seed, f.age) = (3, 8.0);
        if let Some(size) = leaf {
            (f.element.length, f.element.width) = size;
            (f.element.connector_length, f.element.axial_segments) = (0.01, 2);
        }
        f.traits.form.rosette_leaf_cap = cap;
        let c = &mut f.canopy;
        (c.leaflet_count, c.rachis_length) = (count, rachis);
        (c.leaflet_fan_spread, c.leaflet_fan_arc) = (1.0, 180.0);
        let request = Request {
            leaves: true,
            field: Some(FieldRequest {
                n: 16,
                limb_order: None,
            }),
            ..Request::default()
        };
        let o = pipeline::build(&f, request).unwrap().outputs;
        let (plan, element) = (o.plan.unwrap(), o.element.unwrap());
        // How far the drawn spray reaches from its seat on the shoot.
        let far = element.positions.iter().map(|v| v.length());
        (
            (plan.total, plan.blade, element.positions.len()),
            far.fold(0., f64::max),
        )
    };
    let planned = |count: f64, cap: f64| reached(count, cap, 0.1, None).0;
    assert_eq!(planned(7.0, 0.01), planned(1.0, 0.01), "a mixed crown");
    let (hands, leaves) = (planned(7.0, 0.0), planned(1.0, 0.0));
    // Where it stands none, both read the hand: the plan its reach, the
    // element its blades.
    assert!(
        hands.1 != leaves.1 && hands.2 != leaves.2,
        "{hands:?} {leaves:?}"
    );
    // The plan's reach holds the spray it plans for, a hand on a short
    // rachis and three leaflets on one far longer than they are.
    for (count, rachis) in [(7.0, 0.1), (3.0, 1.9)] {
        let ((_, blade, _), far) = reached(count, 0.0, rachis, None);
        assert!(
            far <= blade,
            "{count} leaflets on {rachis} m reach {far} m of a planned {blade}"
        );
    }
    // Small leaflets plan a dense spray, and their long stalk's own area
    // draws a grouped one: the planned reach holds that too.
    let ((_, blade, _), far) = reached(3.0, 0.0, 3.0, Some((0.04, 0.0075)));
    assert!(
        far <= blade,
        "the stalk reaches {far} m of a planned {blade}"
    );
}

/// No leaflet floats off its leaf. A blade narrows to a point at its base,
/// thinner there than a view resolves, so each leaflet stands on a stalk of
/// its own: from the leaflet's base on its station of the rachis, along the
/// leaflet, to where the blade's outline is twice the stalk's width; at no
/// spread, a half and a whole one, the terminal leaflet with the rest, and
/// at every level of detail.
#[test]
fn every_leaflet_stands_on_a_stalk_from_its_station_into_its_blade() {
    let leaf = Preset::EuropeanBeech.parameters().element;
    assert_eq!(
        leaf.lobe_count, 0,
        "the outline below is an entire margin's"
    );
    for spread in [0.0, 0.5, 1.0] {
        let (hand, base) = hand(spread);
        hand.validate().unwrap();
        let a = base.anatomy.as_ref().unwrap();
        let (blade, whole) = (a.vertices.end, base.positions.len());
        let (each, hastula) = (whole - blade, base.positions[blade + 9]);
        let radius = base.positions[blade].x;
        let tip = (0..blade)
            .max_by(|i, j| base.positions[*i].y.total_cmp(&base.positions[*j].y))
            .unwrap();
        let stalks = whole + 6 * blade + each;
        for i in 0..7 {
            let first = if i == 0 { 0 } else { whole + (i - 1) * blade };
            let (seat, tip) = (hand.positions[first], hand.positions[first + tip]);
            let at = |v: usize| hand.positions[stalks + i * each + v];
            // The connector's cap centres (`element::connector`).
            let (near, far) = (at(8), at(9));
            assert!(near.distance(seat) < 1e-12, "leaflet {i} leaves its stalk");
            let on_rachis = near.x.abs() < 1e-12
                && near.z.abs() < 1e-12
                && (hastula.y - 1e-12..=hastula.y + 0.1 + 1e-12).contains(&near.y);
            assert!(
                on_rachis,
                "leaflet {i}'s stalk leaves the rachis at {near:?}"
            );
            // The stalk runs along its leaflet, in the leaflet's own size.
            let share = at(0).distance(near) / radius;
            let (run, blade_run) = (far - near, tip - seat);
            let along = run.dot(blade_run) / (run.length() * blade_run.length());
            assert!(along > 0.95, "leaflet {i}'s stalk turns {along} off it");
            // It ends where the drawn outline is twice as wide as it is,
            // short of where the blade is widest.
            let t = run.length() / share / leaf.length;
            let rise = (std::f64::consts::FRAC_PI_2 * t / leaf.widest_at).sin();
            let half = leaf.width / 2. * rise.powf(leaf.base_fullness);
            assert!(
                t <= leaf.widest_at && half >= 1.99 * radius,
                "leaflet {i}'s stalk ends {t} up a blade {half} m to a side of it"
            );
        }
        for level in &hand.levels {
            let drawn =
                &hand.level_indices[level.indices.start as usize..level.indices.end as usize];
            for i in 0..7 {
                let own = stalks + i * each..stalks + (i + 1) * each;
                assert!(
                    drawn.iter().any(|v| own.contains(&(*v as usize))),
                    "a level draws no stalk under leaflet {i} at spread {spread}"
                );
            }
        }
    }
}

/// The compound leaf and the scale spray (scale-conifer-sprays) are rows of
/// one table: a hand of appressed, flattened leaflets builds through the
/// one pipeline, a sound element, with every leaflet still on its stalk.
#[test]
fn a_compound_leaf_builds_under_scale_appression_and_a_flattened_spray() {
    let _turn = crate::one_tree::turn();
    let mut f = Preset::EuropeanBeech.parameters();
    (f.skeleton.seed, f.age) = (3, 6.0);
    let c = &mut f.canopy;
    (c.leaflet_count, c.rachis_length) = (7.0, 0.1);
    (c.leaflet_fan_spread, c.leaflet_fan_arc) = (1.0, 180.0);
    let request = Request {
        leaves: true,
        ..Request::default()
    };
    let plain = pipeline::build(&f, request)
        .unwrap()
        .outputs
        .element
        .unwrap();
    for (appress, flatten) in [(0.5, 0.0), (1.0, 1.0), (0.0, 1.0)] {
        (f.element.scale_appress, f.canopy.spray_flatten) = (appress, flatten);
        let base = executor::element(f.element).unwrap();
        let a = base.anatomy.as_ref().unwrap();
        let (blade, whole) = (a.vertices.end, base.positions.len());
        let hand = foliage::compound(base, &f.element, &f.canopy, 7).unwrap();
        hand.validate().unwrap();
        assert_eq!(
            hand.positions.len(),
            whole + 6 * blade + 8 * (whole - blade)
        );
        // An appressed blade's base is drawn back down its connector, and
        // it is that base which stands on the station, under its own stalk.
        let (each, stalks) = (whole - blade, whole + 6 * blade + whole - blade);
        for i in 0..7 {
            let first = if i == 0 { 0 } else { whole + (i - 1) * blade };
            let near = hand.positions[stalks + i * each + 8];
            let gap = near.distance(hand.positions[first]);
            assert!(
                gap < 1e-12,
                "leaflet {i} is {gap} m off its stalk at {appress}"
            );
        }
        let drawn = pipeline::build(&f, request)
            .unwrap()
            .outputs
            .element
            .unwrap();
        drawn.validate().unwrap();
        // The grouping is read at no appression, so the spray keeps its copies.
        let copies = |e: &foliage::Element| e.positions.len() / hand.positions.len();
        assert_eq!(copies(&drawn), copies(&plain), "at {appress}, {flatten}");
    }
}

/// A compound leaf of small leaflets is drawn as the dense spray a needle
/// is: every copy of it keeps its first leaflet on the rachis's end, none
/// drawn back to the twig, and its petiole and rachis at every level.
#[test]
fn a_small_leafed_hand_keeps_its_leaflets_on_its_rachis() {
    let _turn = crate::one_tree::turn();
    let mut f = crate::controls::family(Preset::EuropeanBeech);
    (f.skeleton.seed, f.age) = (3, 6.0);
    (f.element.length, f.element.width) = (0.02, 0.004);
    f.element.connector_length = 0.01;
    let c = &mut f.canopy;
    (c.leaflet_count, c.rachis_length) = (7.0, 0.1);
    (c.leaflet_fan_spread, c.leaflet_fan_arc) = (1.0, 180.0);
    let base = executor::element(f.element).unwrap();
    let a = base.anatomy.as_ref().unwrap();
    let (blade, whole) = (a.vertices.end, base.positions.len());
    let tip = (0..blade)
        .max_by(|i, j| base.positions[*i].y.total_cmp(&base.positions[*j].y))
        .unwrap();
    let hand = foliage::compound(base.clone(), &f.element, &f.canopy, 7).unwrap();
    let request = Request {
        leaves: true,
        ..Request::default()
    };
    let spray = pipeline::build(&f, request).unwrap().outputs.element;
    let spray = spray.unwrap();
    let each = hand.positions.len();
    assert!(
        spray.positions.len() >= 4 * each,
        "the leaf is not drawn as a dense spray"
    );
    for copy in 0..4 {
        let at = |v: usize| spray.positions[copy * each + v];
        let long = at(0).distance(at(tip));
        assert!(
            long < 2. * f.element.length,
            "copy {copy}'s first leaflet is {long} m long"
        );
    }
    // The middle level draws its own copies last, and each of those keeps
    // its first leaflet out on its rachis's end, off the shoot's axis.
    assert_eq!(spray.levels.len(), 4, "no middle level");
    for copy in 1..=2 {
        let seat = spray.positions[spray.positions.len() - copy * each];
        let off = seat.x.hypot(seat.z);
        assert!(off > 0.01, "a middle copy's first leaflet is {off} m out");
    }
    // On a rachis too short to draw, the first leaflet still stays on its
    // own stalk at the petiole's end in every copy.
    f.canopy.rachis_length = 1e-300;
    let seated = pipeline::build(&f, request).unwrap().outputs.element;
    let seated = seated.unwrap();
    let each = whole + 6 * blade + 7 * (whole - blade);
    assert!(seated.positions.len() >= 4 * each);
    for copy in 0..4 {
        let at = |v: usize| seated.positions[copy * each + v];
        // The first stalk's near cap centre (`element::connector`).
        assert_eq!(at(0), at(whole + 6 * blade + 8), "copy {copy}");
    }
    // Every level of the hand draws its petiole and its rachis.
    let rachis = whole + 6 * blade;
    for level in &hand.levels {
        let drawn = &hand.level_indices[level.indices.start as usize..level.indices.end as usize];
        let any =
            |from: usize, to: usize| drawn.iter().any(|v| (from..to).contains(&(*v as usize)));
        assert!(any(blade, whole), "a level draws no petiole");
        assert!(
            any(rachis, rachis + whole - blade),
            "a level draws no rachis"
        );
    }
}

/// A grown broadleaf carries the hands: the beech's own crown under seven
/// leaflets draws the compound element, the same leaf area in fewer
/// sprays, every one inside the box it is packed against.
#[test]
fn a_grown_broadleaf_carries_palmate_hands() {
    let _turn = crate::one_tree::turn();
    let mut f = Preset::EuropeanBeech.parameters();
    (f.skeleton.seed, f.age) = (3, 12.0);
    let (_, plain) = built(&f);
    let c = &mut f.canopy;
    (c.leaflet_count, c.rachis_length) = (7.0, 0.1);
    (c.leaflet_fan_spread, c.leaflet_fan_arc) = (1.0, 180.0);
    let (_, hands) = built(&f);
    let (base, _) = hand(1.0);
    let drawn = &hands.foliage.element;
    assert!(
        drawn.positions.len() >= base.positions.len(),
        "no compound leaf"
    );
    let (few, many) = (hands.foliage.instances.len(), plain.foliage.instances.len());
    let leaf = |m: &TreeMesh| m.foliage.instances.len() as f64 * area(&m.foliage.element, 0);
    let kept = leaf(&hands) / leaf(&plain);
    println!("{many} sprays of beech leaves, {few} of palmate hands, {kept:.3} of the area");
    assert!(few > 50 && few < many, "{few} hands against {many} sprays");
    assert!(
        (0.85..1.15).contains(&kept),
        "the hands carry {kept} of the leaf area"
    );
    let leaves = &hands.foliage.instances;
    let clamped = leaves
        .matrices()
        .zip(&leaves.unquantised)
        .map(|(stored, placed)| base_of(&stored).distance(base_of(placed)))
        .fold(0., f64::max);
    assert!(clamped < ON, "a hand packed {clamped} m from its place");
}

/// A leaf's taper grades its leaflets by degree: the basal pair gives up
/// the row's share of its size, each pair toward the tip evenly less and
/// the last leaflet none; a leaf that states none is scaled by nothing.
#[test]
fn a_tapered_leafs_basal_leaflets_are_the_smaller() {
    let shares = |taper: f64, n: usize| -> Vec<Option<f64>> {
        let p = CanopyParams {
            leaflet_taper: taper,
            ..table(n, 1.0, 180.0, 0.0)
        };
        foliage::leaflets(POINT, HEADING, (p, Some(0.02)), n, None)
            .map(|l| l.share)
            .collect()
    };
    assert!(
        shares(0.0, 7).iter().all(Option::is_none),
        "no taper scales"
    );
    let near = |got: &[Option<f64>], want: &[f64]| {
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(want) {
            assert!((g.unwrap() - w).abs() < 1e-12, "{got:?} against {want:?}");
        }
    };
    let third = 0.4 / 3.;
    near(
        &shares(0.4, 7),
        &[
            0.6,
            0.6,
            0.6 + third,
            0.6 + third,
            1. - third,
            1. - third,
            1.0,
        ],
    );
    // An even count has no last leaflet on the rachis's line: its top pair
    // stands a half step short of one.
    near(&shares(0.4, 6), &[0.6, 0.6, 0.76, 0.76, 0.92, 0.92]);
    // By degree: a taper next to none is a size next to whole.
    for share in shares(1e-6, 7) {
        assert!((1. - share.unwrap()).abs() <= 1.001e-6);
    }
    // The pinnate leaf tapers by the same row.
    let pinnate = CanopyParams {
        leaflet_taper: 0.4,
        ..table(7, 0.0, 180.0, 0.0)
    };
    let first = foliage::leaflets(POINT, HEADING, (pinnate, Some(0.02)), 7, None)
        .next()
        .unwrap();
    assert!((first.share.unwrap() - 0.6).abs() < 1e-12);
}
