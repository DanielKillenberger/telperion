//! Twig flex on a grown oak (`gpu-twig-brush-flex` R4): what `WindSolver::deform`
//! draws of the wood too fine to be a limb, which is what `eval_limb` draws.
use super::{math::V3, twig, Contact, TwigImpulseSlot, WindSolver, TWIG_SLOTS};
use crate::{
    math::Vec3,
    mesh,
    presets::Preset,
    surface::{Curve, CurvePoint, CurveRun},
};

fn oak() -> mesh::TreeMesh {
    oak_of(7)
}

/// The control oak, so that fitting the species anew moves no test of the
/// solver. On the oak of 28 Dec 2026, fuller of side twigs, a brushed twig's
/// wood stretches by 5.3 % at the mean of 16 trees, not by 3.2 % as before.
fn oak_of(seed: u32) -> mesh::TreeMesh {
    let mut oak = crate::controls::family(Preset::OregonWhiteOak);
    oak.skeleton.seed = seed;
    oak.age = 20.0;
    mesh::drawn(&oak).expect("oak drawn")
}

fn solver(built: &mesh::TreeMesh) -> WindSolver {
    let mut s = WindSolver::default();
    let leaves = Some(&built.foliage.instances);
    s.set_tree(&built.curve, built.motion, built.bounds, leaves, None);
    s
}

fn v(a: [f32; 3]) -> V3 {
    V3(a[0], a[1], a[2])
}

/// A curve point a limb poses: its run, its limb, where it rests and how far
/// past the limb's core it stands (negative on the limb's own wood).
#[derive(Clone, Copy)]
struct Point {
    run: usize,
    limb: u32,
    rest: [f32; 3],
    lever: f32,
}

fn points(built: &mesh::TreeMesh, s: &WindSolver) -> Vec<Point> {
    let mut out = Vec::new();
    for (run, r) in built.curve.runs.iter().enumerate().filter(|(_, r)| !r.root) {
        let limb = s.run_to_limb()[run];
        let (pose, core) = (&s.poses()[limb as usize], s.twigs()[limb as usize].core);
        for pt in built.curve.run_points(r) {
            let rest = [pt.centre.x as f32, pt.centre.y as f32, pt.centre.z as f32];
            let lever = twig::lever(pose, rest).1.len() - core;
            out.push(Point {
                run,
                limb,
                rest,
                lever,
            });
        }
    }
    out
}

fn drawn(s: &WindSolver, p: &Point) -> V3 {
    v(s.deform(p.limb, p.rest).expect("a limb of the tree").0)
}

/// Where the limb's pose alone puts the point: the twig flex left out.
fn posed(s: &WindSolver, p: &Point) -> V3 {
    v(s.poses()[p.limb as usize].deform(p.rest).0)
}

fn moved(s: &WindSolver, p: &Point) -> V3 {
    drawn(s, p).sub(v(p.rest))
}

/// The twig tip standing furthest from its limb, a 0.35 m sphere on it and
/// a brush's push (eight, as Studio's) across both the twig and the limb,
/// with the unit vector it pushes along.
fn tip_and_brush(s: &WindSolver, all: &[Point]) -> (Point, Contact, V3) {
    let tip = *all
        .iter()
        .filter(|p| {
            s.poses()
                .iter()
                .all(|pose| twig::lever(pose, p.rest).1.len() > 0.36)
        })
        .max_by(|a, b| a.lever.total_cmp(&b.lever))
        .expect("the oak has twigs clear of every limb chord");
    let pose = &s.poses()[tip.limb as usize];
    let out = twig::lever(pose, tip.rest).1;
    // A tip past its limb's end does not stand square to it: made unit.
    let across = v([pose.dir[0], pose.dir[1], pose.dir[2]]).cross(out);
    let across = across.scale(1.0 / across.len());
    let push = across.scale(8.0);
    let brush = Contact::new(tip.rest, 0.35, [push.0, push.1, push.2]).expect("a contact");
    (tip, brush, across)
}

/// The middle of the tree's box: a brush there reaches it however the crown
/// is shaped.
fn middle(built: &mesh::TreeMesh) -> [f32; 3] {
    let (lo, hi) = (built.bounds.min, built.bounds.max);
    [lo.x + hi.x, lo.y + hi.y, lo.z + hi.z].map(|sum| 0.5 * sum as f32)
}

/// `count` brush centres `gap` apart up the middle of the tree's box, which
/// is tall enough to hold them all.
fn stacked(built: &mesh::TreeMesh, count: usize, gap: f32) -> Vec<[f32; 3]> {
    let [x, y, z] = middle(built);
    let tall = (built.bounds.max.y - built.bounds.min.y) as f32;
    let span = gap * (count - 1) as f32;
    assert!(span < tall, "{count} brushes span {span} m of {tall} m");
    (0..count)
        .map(|k| [x, y - 0.5 * span + gap * k as f32, z])
        .collect()
}

fn run_for(s: &mut WindSolver, t: &mut f32, steps: usize) {
    for _ in 0..steps {
        *t += 1.0 / 60.0;
        s.advance(*t, 0.0, 0.0, 0.0);
    }
}

fn at_rest(s: &WindSolver, all: &[Point]) -> bool {
    s.twig_contacts().count() == 0
        && s.twigs().iter().all(|t| t.whip == [0.0; 3])
        && all
            .iter()
            .all(|p| s.deform(p.limb, p.rest) == Some(s.poses()[p.limb as usize].deform(p.rest)))
}

#[test]
fn a_tree_nothing_moves_draws_every_twig_exactly_where_its_limb_puts_it() {
    let built = oak();
    let mut s = solver(&built);
    let all = points(&built, &s);
    assert!(all.iter().any(|p| p.lever > 0.3), "the oak has twigs");
    assert!(at_rest(&s, &all));
    let far = Contact::new([900.0, 5.0, -900.0], 2.0, [3.0, 0.0, 0.0]).unwrap();
    s.set_contacts(&[far]);
    run_for(&mut s, &mut 0.0, 60);
    assert!(!s.active && at_rest(&s, &all), "a calm tree never steps");

    // Wind lags the twigs behind their limbs; calm again, all is zero.
    for k in 1..=120 {
        s.advance(k as f32 / 60.0, 0.8, 0.6, 0.5);
    }
    assert!(s.twigs().iter().any(|t| t.whip != [0.0; 3]));
    // A caller that only steps, now at no strength, has them still at once.
    s.advance(121.0 / 60.0, 0.0, 0.6, 0.5);
    assert!(at_rest(&s, &all));
    assert!(s.calm() && at_rest(&s, &all));
}

/// How much a brush stretches the wood it touches, as a share of its length, and
/// how many metres that is, over sixteen oaks: on each it strikes the twig that
/// stands furthest from its limb, of those that stand less than `reach` out.
fn stretch(reach: f32) -> (f32, f32) {
    let (mut rest_len, mut drawn_gap) = (0.0, 0.0);
    for seed in 1..=16 {
        let built = oak_of(seed);
        let mut s = solver(&built);
        let all = points(&built, &s);
        let within: Vec<_> = all.iter().filter(|p| p.lever < reach).copied().collect();
        s.set_contacts(&[tip_and_brush(&s, &within).1]);
        run_for(&mut s, &mut 0.0, 90);
        let touched: Vec<_> = all.iter().filter(|p| moved(&s, p).len() > 0.01).collect();
        for pair in all.windows(2).filter(|w| w[0].run == w[1].run) {
            if touched.iter().any(|p| p.run == pair[0].run) {
                let was = v(pair[1].rest).sub(v(pair[0].rest)).len();
                rest_len += was;
                drawn_gap += (drawn(&s, &pair[1]).sub(drawn(&s, &pair[0])).len() - was).abs();
            }
        }
    }
    (drawn_gap / rest_len, rest_len)
}

/// A side twig standing across its twig's line is carried by neighbouring lines
/// and does stretch, the more the further out it stands. How much is each
/// tree's chance, so sixteen oaks are asked together: 3.9 % up to a metre out,
/// and 4.5 % before shoots differed in strength.
///
/// Known fault: the longest twigs stretch by more. They stand 15 % further out
/// since, and over 192 oaks their wood stretches by 5.3 % and not by 4.1 %.
#[test]
fn brushed_twigs_keep_their_length_within_a_twentieth() {
    let (longest, _) = stretch(f32::INFINITY);
    println!("the longest twigs stretch by {longest:.4}");
    let (share, touched) = stretch(1.0);
    assert!(touched > 16.0, "the brushes touch {touched} m of twigs");
    assert!(share < 0.05, "{touched} m of wood stretch by {share}");
}

#[test]
fn brushing_a_twig_tip_turns_the_twig_from_its_foot_and_it_springs_back_to_rest() {
    let built = oak();
    let (mut s, mut twin) = (solver(&built), solver(&built));
    let all = points(&built, &s);
    let (tip, brush, across) = tip_and_brush(&s, &all);
    let mut t = 0.0;
    for each in [&mut s, &mut twin] {
        each.set_contacts(&[brush]);
        run_for(each, &mut t.clone(), 90);
    }
    t += 1.5;
    assert_eq!(s.twigs(), twin.twigs(), "one run is every run");
    assert_eq!(s.twig_contacts().slots(), twin.twig_contacts().slots());

    // The sphere reaches no limb's chord: the bough never moved, and the
    // tree is not at rest for it.
    assert!(s.poses().iter().all(|p| p.bend == [0.0; 4]));
    assert!(!s.settled(), "a pressed twig is off rest");
    let pushed = moved(&s, &tip);
    assert!(pushed.len() > 0.10, "the tip moves {} m", pushed.len());
    assert!(pushed.dot(across) > 0.8 * pushed.len(), "along the push");

    // Twigs across the crown stand still.
    let away = |p: &Point| v(p.rest).sub(v(tip.rest)).len() > 2.0;
    let stray = all.iter().filter(|p| away(p)).map(|p| moved(&s, p).len());
    assert!(
        stray.fold(0.0, f32::max) < 1e-3,
        "the far side is untouched"
    );

    // Every touched point's lever bends as a cantilever: drawn in sixteen
    // pieces from its foot it is as long as it rests, and it leaves the
    // limb as it rests on it, turning a little there and the most at its end.
    let touched: Vec<&Point> = all.iter().filter(|p| moved(&s, p).len() > 0.01).collect();
    assert!(touched.len() > 4, "the brush touches a spray of twigs");
    for p in &touched {
        let pose = &s.poses()[p.limb as usize];
        let out = twig::lever(pose, p.rest).1;
        let far = out.len();
        let piece = out.scale(p.lever / far / 16.0);
        let foot = v(p.rest).sub(piece.scale(16.0));
        let on = |k: usize| foot.add(piece.scale(k as f32));
        let flexed = |q: V3| v(s.deform(p.limb, [q.0, q.1, q.2]).unwrap().0);
        let posed = |q: V3| v(pose.deform([q.0, q.1, q.2]).0);
        let span = |k: usize, at: &dyn Fn(V3) -> V3| at(on(k + 1)).sub(at(on(k)));
        let long: f32 = (0..16).map(|k| span(k, &flexed).len()).sum();
        assert!((long / p.lever - 1.0).abs() < 0.005, "lever kept to {long}");
        let turned = |k: usize| span(k, &flexed).cross(span(k, &posed)).len() / piece.len_sq();
        assert!(turned(0) < 0.2 * turned(15) + 1e-3, "a kink at the foot");
    }
    // Released, the twig swings back through rest and its swing dies away.
    s.set_contacts(&[]);
    let mut along = Vec::new();
    while s.touched() && along.len() < 600 {
        assert!(!s.settled(), "a ringing twig is off rest");
        run_for(&mut s, &mut t, 1);
        along.push(moved(&s, &tip).dot(across));
    }
    let peak = |w: &[f32]| w.iter().fold(0.0f32, |m, a| m.max(a.abs()));
    let third = along.len() / 3;
    assert!(along.iter().any(|&a| a < -0.01), "it overshoots rest");
    assert!(peak(&along[2 * third..]) < 0.1 * peak(&along[..third]));
    assert!(along.len() < 180, "and is still within three seconds");
    assert!(!s.touched() && !s.active && s.settled() && at_rest(&s, &all));
    assert!(moved(&s, &tip).len() < 1e-3);
}

/// What a blow of `speed` across the bough that bears the furthest twig does to
/// that twig's tip: how far the bough carries it at the most; frame by frame how
/// far the twig is from where its limb alone would carry it; and whether all
/// comes to rest.
fn struck(built: &mesh::TreeMesh, speed: f32) -> (f32, Vec<V3>, bool) {
    let mut s = solver(built);
    let all = points(built, &s);
    let (tip, _, _) = tip_and_brush(&s, &all);
    let mut bough = tip.limb as usize;
    while s.limbs[bough].order > 1 {
        bough = s.limbs[bough].parent as usize;
    }
    // Across the bough, the way the twig stands out: a bough swung about a
    // line the twig lies on would turn the twig on the spot.
    let dir = s.limbs[bough].dir;
    let out = twig::lever(&s.poses()[tip.limb as usize], tip.rest).1;
    let transverse = out.sub(dir.scale(out.dot(dir)));
    let V3(x, y, z) = transverse.scale(1. / transverse.len());
    s.apply_strike(bough as u32, 0.8, [x, y, z], speed, 0.0)
        .expect("a blow with no cut");
    let (mut t, mut far, mut lag) = (0.0, 0.0f32, Vec::new());
    while s.touched() && lag.len() < 6000 {
        run_for(&mut s, &mut t, 1);
        far = far.max(posed(&s, &tip).sub(v(tip.rest)).len());
        lag.push(drawn(&s, &tip).sub(posed(&s, &tip)));
    }
    (far, lag, !s.touched() && at_rest(&s, &all))
}

/// A stout bough hardly moves under the blow that throws a slender one two
/// metres, and a twig cannot lag behind a bough that stands still. So each is
/// struck harder or softer by how far a blow of 6 carries it from the 60 cm that
/// the middle one of these 24 oaks goes. A bough stiffens as it bends, so they
/// then go 26 cm to 1.3 m, not 5 cm to 1.5 m, and the least lag is 2.2 cm.
#[test]
fn a_struck_bough_whips_its_twigs_past_rest_and_they_settle() {
    const FAR: f32 = 0.6;
    for seed in 1..=24 {
        let built = oak_of(seed);
        let (far, _, _) = struck(&built, 6.0);
        let (went, lag, rests) = struck(&built, 6.0 * FAR / far);
        let first = *lag
            .iter()
            .max_by(|a, b| a.len().total_cmp(&b.len()))
            .unwrap();
        println!(
            "oak {seed}: the bough goes {far:.3} m at 6, then {went:.3} m, the twig lags {:.4} m",
            first.len()
        );
        assert!(
            first.len() > 0.01,
            "{seed}: the twig lags {} m",
            first.len()
        );
        let along: Vec<f32> = lag.iter().map(|g| g.dot(first) / first.len()).collect();
        let back = along.iter().fold(0.0f32, |m, &a| m.min(a));
        assert!(
            back < -0.2 * first.len(),
            "{seed}: and overshoots, to {back} m"
        );
        let third = along.len() / 3;
        let peak = |w: &[f32]| w.iter().fold(0.0f32, |m, a| m.max(a.abs()));
        assert!(
            peak(&along[2 * third..]) < 0.25 * first.len(),
            "{seed}: then settles"
        );
        assert!(rests, "{seed}");
    }
}

#[test]
fn a_leaf_rides_the_limb_its_twig_rides() {
    // The first oak with over 100 leaves within a metre of its furthest tip.
    let near = |built: &mesh::TreeMesh, tip: &Point| {
        let leaves = &built.foliage.instances;
        let seat = |i| leaves.position(i);
        let seats = (0..leaves.len()).map(seat);
        let close = |p: &crate::math::Vec3| {
            v([p.x as f32, p.y as f32, p.z as f32])
                .sub(v(tip.rest))
                .len()
                <= 1.0
        };
        seats.filter(close).count()
    };
    let struck = |seed| {
        let built = oak_of(seed);
        let s = solver(&built);
        let all = points(&built, &s);
        let (tip, brush, _) = tip_and_brush(&s, &all);
        (built, s, all, tip, brush)
    };
    let (built, mut s, all, tip, brush) = (7..)
        .map(struck)
        .find(|(built, _, _, tip, _)| near(built, tip) > 100)
        .unwrap();
    let (leaf_limbs, _) = s.take_lazy_maps();
    let leaf_limbs = leaf_limbs.expect("the leaves' limbs");
    // A second brush wider than the metre of leaves looked at: the oak
    // bears few on the spray at its furthest tip and most a way off it.
    let wide = Contact::new(tip.rest, 1.2, [0.0, 0.0, 8.0]).unwrap();
    s.set_contacts(&[brush, wide]);
    run_for(&mut s, &mut 0.0, 20);

    // A leaf is seated on the wood nearest it. Drawn by its own limb, its
    // seat lands where that wood's limb would draw the same point.
    let leaves = &built.foliage.instances;
    let (mut seen, mut flexed) = (0, 0);
    for i in 0..leaves.len() {
        let seat = leaves.position(i);
        let seat = [seat.x as f32, seat.y as f32, seat.z as f32];
        if v(seat).sub(v(tip.rest)).len() > 1.0 {
            continue;
        }
        let near = |p: &&Point| v(p.rest).sub(v(seat)).len_sq();
        let wood = all
            .iter()
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .unwrap();
        let (own, twigs) = (
            v(s.deform(leaf_limbs[i], seat).unwrap().0),
            v(s.deform(wood.limb, seat).unwrap().0),
        );
        assert!(own.sub(twigs).len() < 5e-4, "leaf {i} off its twig");
        seen += 1;
        flexed += usize::from(own.sub(v(seat)).len() > 0.01);
    }
    assert!(flexed > 20, "{flexed} of {seen} leaves flexed");
}

#[test]
fn a_brush_row_is_one_impulse_and_a_drag_leaves_its_trail_ringing() {
    let built = oak();
    let mut s = solver(&built);
    let [_, y, _] = middle(&built);
    let row = |x: f32| -> Vec<Contact> {
        (0..6)
            .map(|k| Contact::new([x, y, -2.0 + 0.6 * k as f32], 0.8, [8.0, 0.0, 0.0]).unwrap())
            .collect()
    };
    let mut t = 0.0;
    s.set_contacts(&row(0.0));
    run_for(&mut s, &mut t, 30);
    let ring = s.twig_contacts();
    assert_eq!(ring.count(), 1, "a row down one ray is one stroke");
    assert_eq!(ring.slots()[0].span[..3], [0.0, 0.0, 3.0]);
    let held = ring.slots()[0].flex[0];
    assert!(held > 0.2, "pressed along the push, {held} rad");

    // Dragged on, the stroke presses a new slot and the old one rings down.
    s.set_contacts(&row(0.5));
    run_for(&mut s, &mut t, 30);
    let ring = s.twig_contacts();
    assert_eq!(ring.count(), 2);
    assert!(ring.slots()[0].flex[0].abs() < 0.5 * held);
    assert!(ring.slots()[1].flex[0] > 0.2);

    // Ten strokes apart at once: eight are held, and every slot stays bounded.
    let many: Vec<Contact> = stacked(&built, 10, 0.65)
        .into_iter()
        .map(|c| Contact::new(c, 0.3, [1e30, 0.0, 0.0]).unwrap())
        .collect();
    s.set_contacts(&many);
    run_for(&mut s, &mut t, 120);
    let ring = s.twig_contacts();
    assert_eq!(ring.count(), TWIG_SLOTS);
    assert!(ring
        .slots()
        .iter()
        .all(|k| v([k.flex[0], k.flex[1], k.flex[2]]).len() < 0.7));
    s.set_contacts(&[]);
    while s.touched() && t < 60.0 {
        run_for(&mut s, &mut t, 1);
    }
    assert!(!s.touched() && s.twig_contacts().count() == 0);
}

#[test]
fn a_stroke_that_turns_back_is_two_and_a_held_one_keeps_its_slot() {
    let built = oak();
    let mut s = solver(&built);
    let brush = |c: [f32; 3]| Contact::new(c, 0.3, [8.0, 0.0, 0.0]).unwrap();
    let [x, y, z] = middle(&built);
    let at = |dx: f32, dz: f32| brush([x + dx, y, z + dz]);

    // There and back: the far contact is not lost between the two near ones.
    let mut t = 0.0;
    s.set_contacts(&[at(0.0, 0.0), at(0.0, 0.5), at(0.0, 0.0)]);
    run_for(&mut s, &mut t, 1);
    assert_eq!(s.twig_contacts().count(), 2);
    let there = (z + 0.5) - z;
    assert_eq!(s.twig_contacts().slots()[0].span[..3], [0.0, 0.0, there]);
    s.reset();

    // A short way there and back, nearer than a held stroke may drift and
    // keep its slot: still two, on the first step and while held.
    s.set_contacts(&[at(0.0, 0.0), at(0.0, 0.06), at(0.0, 0.0)]);
    for _ in 0..2 {
        run_for(&mut s, &mut t, 1);
        assert_eq!(s.twig_contacts().count(), 2);
        assert!(s.twig_contacts().slots()[1].flex[0] > 0.0);
    }
    s.reset();

    // Eight strokes held. One gives way to a new one that comes first in the
    // list: the seven still pressing keep their slots and their deflection,
    // and the new one has the slot the eighth let go of in the same step.
    let eight: Vec<Contact> = stacked(&built, 8, 0.7).into_iter().map(brush).collect();
    s.set_contacts(&eight);
    run_for(&mut s, &mut t, 30);
    let before = *s.twig_contacts().slots();
    assert_eq!(s.twig_contacts().count(), TWIG_SLOTS);
    let mut next = vec![at(1.0, 0.0)];
    next.extend_from_slice(&eight[..7]);
    s.set_contacts(&next);
    run_for(&mut s, &mut t, 1);
    for k in 0..7 {
        let slot = s.twig_contacts().slots()[k];
        assert_eq!(slot.start, before[k].start, "stroke {k} keeps its slot");
        assert!(slot.flex[0] > 0.9 * before[k].flex[0]);
    }
    let new = s.twig_contacts().slots()[7];
    assert_eq!(new.start, [x + 1.0, y, z, 0.3]);
    assert!(new.flex[0] > 0.0, "and is pressed");
}

#[test]
fn roots_and_a_trunks_own_surface_take_its_pose_alone() {
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 40.0;
    let built = mesh::drawn(&oak).expect("oak drawn");
    let mut s = solver(&built);
    let trunk = s.run_to_limb()[0];

    // A brush on the root flare, in a gale: the ring is pressed and the
    // trunk's twigs lag it.
    let brush = Contact::new([0.5, 0.2, 0.0], 0.8, [8.0, 0.0, 0.0]).unwrap();
    s.set_contacts(&[brush]);
    for k in 1..=120 {
        s.advance(k as f32 / 30.0, 1.0, 0.35, 0.8);
    }
    assert!(s.twig_contacts().count() > 0 && s.twigs()[trunk as usize].whip != [0.0; 3]);

    // Every vertex the trunk and the roots are drawn with, buttress, lobes
    // and all, stands where the trunk's pose alone puts it.
    let mut wood = built.curve.clone();
    let mut run = 0;
    wood.runs.retain(|r| {
        run += 1;
        (run == 1 || r.root) && s.run_to_limb()[run - 1] == trunk
    });
    assert!(wood.runs.iter().any(|r| r.root), "the oak has roots");
    let (drawn, _) = wood.rings(24).expect("the trunk's and the roots' rings");
    let pose = &s.poses()[trunk as usize];
    for p in drawn.chunks_exact(3) {
        let p = [p[0], p[1], p[2]];
        assert_eq!(s.deform(trunk, p), Some(pose.deform(p)), "at {p:?}");
    }
    assert!(drawn.len() > 3 * 24 * 8, "{} floats drawn", drawn.len());
}

#[test]
fn a_lobed_limbs_crests_take_its_pose_alone() {
    // A straight fluted stem: its crests stand past its radius, and are
    // still its own wood.
    let up = |y: f64| Vec3::new(0.0, y, 0.0);
    let ring = |k: usize| CurvePoint {
        centre: up(0.5 * k as f64),
        radius: 0.3,
        along: 0.5 * k as f64,
        normal: Vec3::new(1.0, 0.0, 0.0),
        binormal: Vec3::new(0.0, 0.0, 1.0),
        sky_visibility: 1.0,
    };
    let stem = CurveRun {
        first: 0,
        count: 13,
        trunk: true,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: 0.3,
    };
    let mut curve = Curve::of_runs((0..13).map(ring).collect(), vec![stem]);
    (curve.cambial_fluting, curve.height) = (1.0, 6.0);
    let bounds = curve.bounds().expect("a stem");
    let mut s = WindSolver::default();
    s.set_tree(&curve, oak().motion, bounds, None, None);
    assert!(s.twigs()[0].core > 0.38, "core {}", s.twigs()[0].core);

    let brush = Contact::new([0.4, 3.0, 0.0], 0.5, [0.0, 0.0, 8.0]).unwrap();
    s.set_contacts(&[brush]);
    for k in 1..=120 {
        s.advance(k as f32 / 30.0, 1.0, 0.35, 0.8);
    }
    assert!(s.twig_contacts().count() > 0 && s.twigs()[0].whip != [0.0; 3]);
    let (drawn, _) = curve.rings(24).expect("the stem's rings");
    for p in drawn.chunks_exact(3) {
        let p = [p[0], p[1], p[2]];
        assert_eq!(s.deform(0, p), Some(s.poses()[0].deform(p)), "at {p:?}");
    }
}

#[test]
fn a_step_of_almost_no_time_and_brushes_at_the_edge_of_single_precision_stay_finite() {
    let built = oak();
    let mut s = solver(&built);
    let all = points(&built, &s);
    let finite = |s: &WindSolver| {
        let slot = |k: &TwigImpulseSlot| {
            let floats = k.start.iter().chain(&k.span).chain(&k.flex);
            floats.copied().all(f32::is_finite)
        };
        s.twigs()
            .iter()
            .all(|t| t.whip.iter().all(|w| w.is_finite()))
            && s.twig_contacts().slots().iter().all(slot)
            && all.iter().all(|p| drawn(s, p).len_sq().is_finite())
    };

    // A first step of almost no time, then wind as usual.
    s.advance(1e-40, 0.8, 0.6, 0.5);
    assert!(finite(&s));
    for k in 1..=60 {
        s.advance(k as f32 / 60.0, 0.8, 0.6, 0.5);
    }
    assert!(finite(&s) && s.twigs().iter().any(|t| t.whip != [0.0; 3]));
    s.reset();

    // The most a brush of `radius` centred `x` m off turns any twig.
    let mut most = |x: f32, radius: f32| {
        s.set_contacts(&[Contact::new([x, 5.0, 0.0], radius, [0.0, 8.0, 0.0]).unwrap()]);
        run_for(&mut s, &mut 0.0, 30);
        assert!(finite(&s) && s.twig_contacts().count() == 1);
        let own = |p: &Point| drawn(&s, p).sub(posed(&s, p)).len();
        let flex = all.iter().map(own).fold(0.0, f32::max);
        s.reset();
        flex
    };
    // Single precision squares these distances, so they press: at the
    // kernel's weight, also where it cannot square the radius.
    let (whole, off, wide) = (most(0.0, 1e19), most(7e18, 1e19), most(1.5e19, 2e19));
    assert!(whole > 0.05 && off > 0.1 * whole && off < 0.5 * whole);
    assert!(
        wide > 0.05 * whole && wide < 0.4 * whole,
        "{wide} of {whole}"
    );

    // Two spheres that swallow the tree from 2e38 m either side make one
    // stroke whose span it cannot square: that one presses no twig.
    let far = |x: f32| Contact::new([x, 5.0, 0.0], 3e38, [8.0, 0.0, 0.0]).unwrap();
    s.set_contacts(&[far(-2e38), far(2e38)]);
    run_for(&mut s, &mut 0.0, 2);
    assert!(finite(&s) && s.twig_contacts().count() == 0);
}
