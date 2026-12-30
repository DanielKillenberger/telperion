//! Cuts on a growing tree, and how the survivor answers them (fn-16).
use super::arena::{compute_arena_stocks, mark_main_stem, Arena, Segment, FLAG_SEVERED};
use super::convert::{established_position, summer_limbs};
use super::environment_tests::{
    above, axis_top, beyond, bits, canopy_of, height, new_leader, session, sprouts, traits_of,
    woken_top_and_share,
};
use super::rng::{norm, sub};
use super::traits::Traits;
use super::{CutOutcome, GrowthSession, Occluder, Solid};
use crate::pipeline::SLIVER_M;
use crate::{
    math::Vec3,
    mesh,
    over_seeds::{over_seeds, worst_of},
    presets::Preset,
    Error,
};
use std::collections::HashMap;

/// What R7 says a whole survivor keeps, but for its cohorts. Its place it does
/// not in later years: it springs back from the load it lost.
fn kept_bits(arena: &Arena, i: usize) -> String {
    let s = &arena.segs[i];
    let own = (s.key, s.length);
    let wood = (s.section, s.sapwood, s.pa, s.birth_year, s.dormant_buds);
    format!("{own:?}{wood:?}")
}

#[test]
fn cut_keeps_every_whole_survivor_and_every_gram() {
    let mut family = Preset::Ordinary.parameters();
    family.skeleton.seed = 42;
    family.age = 25.;
    // The third meets the trunk at a joint, where what stands on it goes flush.
    let at_joint = |tree: &GrowthSession| {
        let main = mark_main_stem(&tree.arena().segs);
        let pose = tree.try_sag().unwrap();
        let joints = (0..main.len())
            .filter(|&i| main[i])
            .map(|i| pose.tips[i][2]);
        above(joints.fold(f64::MAX, |low, z| if z > 2. { low.min(z) } else { low }))
    };
    let regions: [&dyn Fn(&GrowthSession) -> Solid; 3] =
        [&|_| above(2.5), &|_| beyond(0.8), &at_joint];
    let mut trimmed = 0;
    for region in regions {
        let mut tree = session(traits_of(Preset::Ordinary), 42);
        tree.grow_to(25);
        let region = region(&tree);
        let before = tree.arena().clone();
        let stocks = compute_arena_stocks(&before, tree.traits()).total;
        let reserve = tree.snapshot().c_res;
        let index: HashMap<u64, usize> = (0..before.segs.len())
            .map(|i| (before.segs[i].key, i))
            .collect();
        assert_eq!(index.len(), before.segs.len());

        let out = tree.cut(&region, &canopy_of(Preset::Ordinary)).unwrap();
        let after = tree.arena();
        // One count for each piece the cut let fall: an axis shortened, or
        // one gone from wood that still reaches to where it stood.
        let left: HashMap<u64, f64> = after.segs.iter().map(|s| (s.key, s.length)).collect();
        let fell = |s: &&Segment| match left.get(&s.key) {
            Some(&length) => length < s.length,
            None if !s.alive() => false,
            None => {
                let on = &before.segs[s.parent as usize];
                let along = norm(sub(s.base_v3(), on.base_v3()));
                left.get(&on.key).is_some_and(|&l| along <= l + 1e-6)
            }
        };
        let pieces = before.segs.iter().filter(fell).count();
        eprintln!("{pieces} pieces, {} axes", out.severed);
        assert!(pieces > 0 && pieces <= out.severed as usize);
        let (mut ends, mut promoted) = (0, 0);
        for (i, s) in after.segs.iter().enumerate() {
            let was = &before.segs[index[&s.key]];
            assert!(s.alive());
            if s.parent != u32::MAX {
                let (parent, old) = (s.parent as usize, was.parent as usize);
                assert!(parent < i && after.segs[parent].key == before.segs[old].key);
            }
            if s.length < was.length {
                ends += 1;
                assert!(s.flags & FLAG_SEVERED != 0 && !s.terminal_alive());
                assert_eq!(s.section, was.section);
                continue;
            }
            let old = index[&s.key];
            assert_eq!(kept_bits(after, i), kept_bits(&before, old));
            // Its cohorts too, unless the cut met its twigs.
            if after.trim_share(i) < 1. {
                trimmed += 1;
                assert!(after.seg_shoots(i) < before.seg_shoots(old) && s.wound > 0);
            } else if after.seg_fine_vol(i) != before.seg_fine_vol(old) {
                // Its twigs lost wood, and no whole shoot.
                assert!(after.seg_fine_vol(i) < before.seg_fine_vol(old));
                assert!(!after.seg_twig_ends(i).is_empty());
                assert_eq!(after.seg_shoots(i), before.seg_shoots(old));
                assert!(after.seg_leaf_area(i) < before.seg_leaf_area(old));
            } else {
                let cohorts = |arena: &Arena, i| format!("{:?}", arena.seg_cohorts(i));
                assert_eq!(cohorts(after, i), cohorts(&before, old));
            }
            assert_eq!(s.flags & !FLAG_SEVERED, was.flags);
            if s.order != was.order {
                promoted += 1;
                assert!(s.order < was.order && s.terminal_alive());
            }
        }
        assert!(ends > 0 && promoted > 0 && promoted <= out.severed);
        let gone = before.segs.iter().filter(|s| s.alive()).count() - after.segs.len();
        assert_eq!(out.removed_segments as usize, gone);

        // R8: the outcome is the fall in the stocks, and the years after conserve.
        let left = compute_arena_stocks(after, tree.traits()).total;
        assert!((out.removed_carbon - (stocks - left)).abs() < 1e-9 * stocks);
        assert!(out.removed_reserve > 0.);
        assert_eq!(tree.snapshot().c_res, reserve - out.removed_reserve);
        tree.grow_to(40);
        let grown = tree.snapshot();
        assert!(grown.alive);
        assert!(grown.max_eps_flow < 1e-9 && grown.max_eps_stock < 1e-9);

        // The public session takes the same cut, by the line it draws a limb
        // through, and still draws.
        let mut drawn = mesh::GrowthSession::begin(family.clone()).unwrap();
        drawn.grow_to(25.).unwrap();
        let shown = drawn.cut(&region).unwrap();
        assert!((shown.removed_carbon / out.removed_carbon - 1.0).abs() < 0.01);
        let mesh = drawn.drawn(25.).unwrap();
        assert!(!mesh.curve.points.is_empty() && !mesh.foliage.instances.leaves.is_empty());
    }
    assert!(trimmed > 0);
}

#[test]
fn cut_topped_ordinary_sprouts_and_raises_a_new_leader() {
    // On 18 of 24 a sprout leads, as on 19 of the control tree. On five a limb
    // that stood leads, and one cut below its last limb wakes no bud and dies.
    let short = |seed: u32| {
        let mut tree = session(traits_of(Preset::Ordinary), seed.into());
        tree.grow_to(25);
        let cut = 0.3 * height(&tree);
        let out = tree.cut(&above(cut), &canopy_of(Preset::Ordinary)).unwrap();
        assert!(out.severed > 0 && out.removed_segments > 0);
        assert!((height(&tree) - cut).abs() < 1e-3);
        tree.grow_to(27);
        let woken = sprouts(&tree, 25);
        tree.grow_to(40);
        let (tall, leader) = (height(&tree), new_leader(&tree, 25));
        eprintln!("{seed}: cut {cut:.2} m, {woken} sprouts, {tall:.2} m, leader {leader:.2} m");
        if !tree.snapshot().alive {
            return f64::INFINITY;
        }
        worst_of([3. / woken as f64, 1.5 * cut / tall, cut / leader])
    };
    over_seeds("a topped ordinary tree", 24, 1., short).holds(13, f64::INFINITY);
}

#[test]
fn cut_response_follows_the_traits() {
    // No bud stock and no branching: a palm that loses its crown dies.
    let mut palm = session(traits_of(Preset::DatePalm), 1001);
    palm.grow_to(25);
    // One stem is one axis, however often the cut goes through it.
    assert_eq!(
        palm.cut(&above(0.6 * height(&palm)), &canopy_of(Preset::DatePalm))
            .unwrap()
            .severed,
        1
    );
    palm.grow_to(40);
    assert!(!palm.snapshot().alive && sprouts(&palm, 25) == 0);
    // Its crown went with the cut: the stump is drawn bare, at once and after.
    let mut family = Preset::DatePalm.parameters();
    family.age = 30.;
    let mut drawn = mesh::GrowthSession::begin(family).unwrap();
    drawn.grow_to(25.).unwrap();
    let whole = drawn.drawn(25.).unwrap();
    assert!(!whole.foliage.instances.leaves.is_empty());
    let cut = 0.5 * whole.bounds.max.y;
    drawn.cut(&above(cut)).unwrap();
    for year in [25., 30.] {
        drawn.grow_to(year).unwrap();
        let stump = drawn.drawn(year).unwrap();
        assert!(stump.foliage.instances.leaves.is_empty());
        let points = stump.curve.points.iter().map(|p| p.centre.y);
        let top = points.fold(0., f64::max);
        assert!(top < cut + 0.05, "{year}: {top} over {cut}");
    }

    // The same cut with and without a bud stock: one wakes sprouts, and the
    // other loses every stub that stays bare.
    let limbs = |bud_stock_per_m: f64, reach: f64, seed: u64| {
        let traits = Traits {
            bud_stock_per_m,
            ..crate::controls::family(Preset::Ordinary).traits.to_traits()
        };
        let mut tree = session(traits, seed);
        tree.grow_to(25);
        tree.cut(&beyond(reach), &canopy_of(Preset::Ordinary))
            .unwrap();
        let arena = tree.arena();
        let main = mark_main_stem(&arena.segs);
        let bare = |i: &usize| {
            let end = arena.segs[*i].flags & FLAG_SEVERED != 0 && !main[*i];
            let carries = arena.segs.iter().any(|s| s.parent == *i as u32);
            end && !carries && arena.seg_leaf_area(*i) == 0.
        };
        let stubs: Vec<u64> = (0..arena.segs.len())
            .filter(bare)
            .map(|i| arena.segs[i].key)
            .collect();
        tree.grow_to(28);
        let arena = tree.arena();
        let still_bare = |i: usize| {
            let s = &arena.segs[i];
            s.alive() && stubs.contains(&s.key) && arena.seg_leaf_area(i) == 0.
        };
        let left = (0..arena.segs.len()).filter(|&i| still_bare(i)).count();
        (stubs.len(), left, sprouts(&tree, 25))
    };
    // Whether one cut leaves a leafless stub turns on where it meets the
    // shoots, so the bare stubs of eight trees are pooled.
    let (mut stubs, mut left, mut woken) = (0, 0, 0);
    for seed in 1..=8 {
        let (s, l, w) = limbs(0., 1.0, seed);
        (stubs, left, woken) = (stubs + s, left + l, woken + w);
    }
    assert!(stubs > 0 && left == 0 && woken == 0);
    assert!(limbs(40., 1.2, 123).2 > 0);
}

/// The spruce of `seed`, cut at 25 years at 0.6 of its height, at 40; the
/// height of the cut, and the key of the branch tip that took the lead with the
/// order it had before, if one did.
fn topped_spruce(seed: u64) -> (GrowthSession, f64, Option<(u64, u8)>) {
    let mut spruce = session(
        crate::controls::family(Preset::NorwaySpruce)
            .traits
            .to_traits(),
        seed,
    );
    spruce.grow_to(25);
    let cut = 0.6 * height(&spruce);
    let trunk: Vec<u64> = spruce
        .arena()
        .segs
        .iter()
        .filter(|s| s.order == 0)
        .map(|s| s.key)
        .collect();
    let was: HashMap<u64, u8> = spruce
        .arena()
        .segs
        .iter()
        .map(|s| (s.key, s.order))
        .collect();
    spruce
        .cut(&above(cut), &canopy_of(Preset::NorwaySpruce))
        .unwrap();
    // The lead went to the whorl nearest the cut that still bears a
    // living apex, and in it to the lowest order, then the highest.
    let segs = &spruce.arena().segs;
    let stands = |mut i: usize| loop {
        let on = segs[i].parent as usize;
        if trunk.contains(&segs[on].key) {
            break segs[on].tip[2];
        }
        i = on;
    };
    let lateral = |i: &usize| segs[*i].terminal_alive() && !trunk.contains(&segs[*i].key);
    let laterals: Vec<usize> = (0..segs.len()).filter(lateral).collect();
    let nearest = laterals.iter().map(|&i| stands(i)).fold(0., f32::max);
    let whorl = laterals.iter().copied().filter(|&i| stands(i) == nearest);
    let order = |i: usize| was[&segs[i].key];
    let top = whorl.min_by(|&a, &b| {
        let higher = segs[b].tip[2].total_cmp(&segs[a].tip[2]);
        order(a).cmp(&order(b)).then(higher)
    });
    let heirs: Vec<_> = laterals
        .iter()
        .copied()
        .filter(|&i| segs[i].order == 0)
        .collect();
    assert!(heirs.is_empty() || heirs == [top.unwrap()]);
    let heir = heirs.first().map(|&i| (segs[i].key, order(i)));
    spruce.grow_to(40);
    (spruce, cut, heir)
}

/// Whorled laterals and old wood with few buds: a lateral takes the lead, stands
/// above every shoot the cut woke, and those stay a small part of the tree.
///
/// Norway spruce does form shoots from buds that rested two seasons or more, in
/// place of needles lost under stress (Polak et al. 2006, Forest Ecology and
/// Management 225, 337-348). That says nothing of a tree that lost its top, so
/// both limits are ours: on 28 Dec 2026 the promoted branch stood at least 1.16
/// times as high as any woken shoot on these 36 trees, 1.13 on seed 1001, and
/// those shoots bore at most 6.3 % of the living leafy shoots, which is how the
/// grower counts needles. The test once allowed one woken bud, which held only because
/// a piece of wood with less than a whole bud never woke. These two promises
/// replaced it: "Yes, check the growth instead of the number" (owner, 28 Dec
/// 2026).
///
/// This spruce has 4 buds a metre. The shipped one has 45, and neither limit is
/// true of each of its trees.
///
/// On seeds 13 and 30 the tree used to spring up into the cut, which took the
/// new leader again, and none followed it.
///
/// On the ten seeds of `STALLED` the leader once grew on with a side branch's
/// share of the growth: it stood still, or died, and a woken shoot passed it.
/// Five more of the seeds 1 to 200 still miss, by an open spec:
/// `a-topped-spruce-raises-a-new-leader-on-every-seed`.
#[test]
fn a_topped_spruce_is_led_by_a_side_branch() {
    const STALLED: [u64; 10] = [62, 79, 114, 124, 132, 133, 134, 137, 186, 194];
    for seed in (1..=36).chain([1001, 42, 123]).chain(STALLED) {
        let (spruce, cut, heir) = topped_spruce(seed);
        let (apex, order) = heir.unwrap_or_else(|| panic!("seed {seed}: none leads"));
        let leader = axis_top(&spruce, apex, 25);
        let (sprout, share) = woken_top_and_share(&spruce, 25);
        let woken = sprouts(&spruce, 25);
        println!(
            "spruce {seed}: cut {cut:.2} m, leader {leader:.2} m, {woken} woken to {sprout:.2} m \
             with {share:.3} of the leafy shoots"
        );
        // Every tree has a leader, so every tree is asked.
        assert!(share <= 0.1, "seed {seed}: {share:.3} of the leafy shoots");
        assert!(leader >= 1.4 * cut, "seed {seed}");
        assert!(
            leader > sprout,
            "seed {seed}: a woken shoot at {sprout:.2} m leads"
        );
        // The cut at seed 123 clips its whorl's highest branch tips, and a side
        // twig a few mm higher once took the lead and stalled at 5.59 m. The
        // whorl branch's own tip leads instead.
        assert!(seed != 123 || order == 1);
    }
}

/// A new leader sawn off at its own foot leaves a cut face on the branch it
/// went on from, and the lead goes to another.
#[test]
fn a_leader_cut_at_its_foot_leaves_a_face() {
    let traits = crate::controls::family(Preset::NorwaySpruce).traits;
    let canopy = canopy_of(Preset::NorwaySpruce);
    let mut met = 0;
    for seed in 1..=6 {
        let mut spruce = session(traits.to_traits(), seed);
        spruce.grow_to(25);
        spruce.cut(&above(0.6 * height(&spruce)), &canopy).unwrap();
        spruce.grow_to(27);
        let segs = &spruce.arena().segs;
        let on = |s: &Segment| segs.get(s.parent as usize);
        let Some(foot) = segs
            .iter()
            .position(|s| on(s).is_some_and(|on| s.order < on.order))
        else {
            continue;
        };
        let branch = segs[segs[foot].parent as usize].key;
        let (pose, age) = (spruce.try_sag().unwrap(), spruce.committed());
        let limbs = summer_limbs(spruce.arena(), &pose, age, spruce.traits(), &canopy).unwrap();
        // A plane across the branch, a hair beyond the leader's foot.
        let foot = limbs.spans[foot].as_ref().unwrap();
        let [x, y, z]: [f64; 3] = std::array::from_fn(|k| foot.p0[k]);
        let [ox, oy] = [x, y].map(|k| k / norm([x, y, 0.]));
        let hair = 0.5 * SLIVER_M;
        let on_it = [x + ox * hair, z, -y - oy * hair];
        let beyond = Solid::from_world([0.; 3], 0., &[(on_it, [-ox, 0., oy])]);
        spruce.cut(&beyond, &canopy).unwrap();
        let arena = spruce.arena();
        let faced = arena
            .sawn
            .iter()
            .any(|face| arena.segs[face.seg as usize].key == branch);
        assert!(faced, "seed {seed}: the branch ends in no face");
        // And it is drawn there.
        let end = arena.segs.iter().position(|s| s.key == branch).unwrap();
        let pose = spruce.try_sag().unwrap();
        let limbs = summer_limbs(arena, &pose, age, spruce.traits(), &canopy).unwrap();
        assert!(limbs.tree.nodes[limbs.tip[end] as usize].cut, "seed {seed}");
        met += 1;
    }
    assert!(met > 3, "{met} leaders");
}

/// A branch that took the lead is followed when a later cut takes it: the lead
/// goes on from the branch it stood on. Both maples were left without one.
#[test]
fn a_new_leader_cut_in_its_turn_is_followed() {
    let spruce = (Preset::NorwaySpruce, 11, 0.4);
    for (preset, seed, first) in [
        spruce,
        (Preset::JapaneseMaple, 1, 0.8),
        (Preset::JapaneseMaple, 14, 0.8),
    ] {
        let mut tree = session(crate::controls::family(preset).traits.to_traits(), seed);
        for (age, share) in [(25, first), (30, 0.8)] {
            tree.grow_to(age);
            let region = above(share * height(&tree));
            tree.cut(&region, &canopy_of(preset)).unwrap();
            let segs = tree.arena().segs.iter();
            let leaders = segs.filter(|s| s.terminal_alive() && s.order == 0).count();
            assert_eq!(leaders, 1, "{preset:?} {seed} at {age} years");
        }
    }
}

#[test]
fn cut_refusals_misses_and_repeats_change_nothing() {
    let grown = || {
        let mut tree = session(traits_of(Preset::Ordinary), 1001);
        tree.grow_to(20);
        tree
    };
    let (mut plain, mut tried) = (grown(), grown());
    let start = bits(tried.arena());
    let zero_normal = Solid::from_world([0.; 3], 0., &[([0.; 3], [0.; 3])]);
    for unsound in [
        Solid::from_world([0.; 3], 0., &[]),
        above(f64::NAN),
        zero_normal,
    ] {
        assert_eq!(
            tried.cut(&unsound, &canopy_of(Preset::Ordinary)),
            Err(Error::InvalidInput("cut region"))
        );
    }
    let round_base = Solid::cuboid([0.; 3], 0., [0.; 3], [1.; 3], 0.);
    for at_base in [above(0.), above(5e-5), round_base] {
        let refused = Err(Error::InvalidInput("the cut leaves no tree"));
        assert_eq!(tried.cut(&at_base, &canopy_of(Preset::Ordinary)), refused);
    }
    // A cut that misses, then the session grows as if never touched.
    assert_eq!(
        tried.cut(&above(50.), &canopy_of(Preset::Ordinary)),
        Ok(CutOutcome::default())
    );
    assert_eq!(bits(tried.arena()), start);
    plain.grow_to(26);
    tried.grow_to(26);
    assert_eq!(bits(tried.arena()), bits(plain.arena()));

    // The same cut again finds nothing, here and on a limb that sprang back.
    for region in [above(3.), beyond(0.7)] {
        let (mut once, mut twice) = (grown(), grown());
        let first = once.cut(&region, &canopy_of(Preset::Ordinary)).unwrap();
        assert_eq!(twice.cut(&region, &canopy_of(Preset::Ordinary)), Ok(first));
        assert!(first.severed > 0);
        assert_eq!(
            twice.cut(&region, &canopy_of(Preset::Ordinary)),
            Ok(CutOutcome::default())
        );
        once.grow_to(26);
        twice.grow_to(26);
        assert_eq!(bits(once.arena()), bits(twice.arena()));
        // Six years on, new shoots have grown back into the region.
        assert!(
            twice
                .cut(&region, &canopy_of(Preset::Ordinary))
                .unwrap()
                .removed_carbon
                > 0.
        );
    }

    // A dead tree is still wood, and a cut takes it.
    let mut palm = session(traits_of(Preset::DatePalm), 42);
    palm.grow_to(25);
    palm.cut(&above(0.6 * height(&palm)), &canopy_of(Preset::DatePalm))
        .unwrap();
    palm.grow_to(40);
    assert!(!palm.snapshot().alive);
    let snag = palm.cut(&above(2.), &canopy_of(Preset::DatePalm)).unwrap();
    assert!(snag.removed_carbon > 0. && snag.removed_reserve == 0.);
    // It stands 2 m tall as it is drawn, its stem lowered as it established.
    let (rise, years) = {
        let canopy = canopy_of(Preset::DatePalm);
        (palm.traits().shoot_max_m, canopy.frond_establishment)
    };
    let top = Vec3::new(0., height(&palm), 0.);
    let drawn = established_position(top, Vec3::ZERO, rise, years);
    assert!((drawn.y - 2.).abs() < 1e-3, "{drawn:?}");
    palm.grow_to(42);
    assert!(palm.snapshot().max_eps_stock < 1e-9);
}

#[test]
fn cut_and_occluder_types_cross_the_wire() {
    let solid = Solid::cuboid([1., 2., 3.], 0.5, [4., 1., -2.], [1., 2., 3.], 1.1);
    let stands = |attenuation: f64| Occluder {
        solid: solid.clone(),
        attenuation,
    };
    // `null` is the opaque wall alone: no other number JSON cannot state
    // is written, and so none reads back as one.
    for unsound in [f64::NAN, f64::NEG_INFINITY] {
        assert!(serde_json::to_string(&stands(unsound)).is_err());
        assert!(bincode::serialize(&stands(unsound)).is_err());
    }
    for attenuation in [0.25, f64::INFINITY] {
        let occluder = stands(attenuation);
        let text = serde_json::to_string(&occluder).unwrap();
        assert_eq!(serde_json::from_str::<Occluder>(&text).unwrap(), occluder);
        let wire = bincode::serialize(&occluder).unwrap();
        assert_eq!(bincode::deserialize::<Occluder>(&wire).unwrap(), occluder);
    }
    let mut tree = session(traits_of(Preset::Ordinary), 42);
    tree.grow_to(15);
    let out = tree.cut(&above(2.), &canopy_of(Preset::Ordinary)).unwrap();
    let text = serde_json::to_string(&out).unwrap();
    assert_eq!(serde_json::from_str::<CutOutcome>(&text).unwrap(), out);
}

/// Wood hangs after a cut as it hung before. A maple may lean on the ground,
/// which turns its foot up a little every year; each pass of a cut once did a
/// year of that, and its stems moved 0.38 m on 8 trees' median.
#[test]
fn a_cut_leaves_a_leaning_foot_where_it_leans() {
    let canopy = canopy_of(Preset::JapaneseMaple);
    for seed in 1..=4 {
        let mut maple = session(traits_of(Preset::JapaneseMaple), seed);
        maple.grow_to(30);
        let stood: HashMap<u64, _> = (maple.arena().segs.iter())
            .map(|s| (s.key, (s.length, s.tip_v3())))
            .collect();
        maple.cut(&above(3.0), &canopy).unwrap();
        let stems = maple.arena().segs.iter().filter(|s| s.section > 1.2e-3);
        for s in stems.filter(|s| stood[&s.key].0 == s.length) {
            let moved = norm(sub(s.tip_v3(), stood[&s.key].1));
            assert!(moved == 0., "seed {seed}: a stem moved {moved:.2} m");
        }
    }
}
