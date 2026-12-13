//! Solid obstacles and cuts on a growing tree (fn-16).
use super::arena::{compute_arena_stocks, mark_main_stem, Arena, Segment, FLAG_SEVERED};
use super::light::{sky_directions, LightField, LightScratch};
use super::rng::{norm, sub, V3};
use super::traits::{ModelConstants, Traits};
use super::{CutOutcome, GrowthSession, Occluder, Solid};
use crate::{mesh, presets::Preset, Error};
use std::collections::HashMap;

pub(super) fn session(traits: Traits, seed: u64) -> GrowthSession {
    GrowthSession::begin(traits, ModelConstants::default(), seed)
}

pub(super) fn traits_of(preset: Preset) -> Traits {
    preset.parameters().traits.to_traits()
}

/// A growth-frame vector as the world direction a tree at the origin draws it in.
fn world(g: V3) -> [f64; 3] {
    [g[0], g[2], -g[1]]
}

/// Everything at or above `height`, in the frame of a tree at the origin.
pub(super) fn above(height: f64) -> Solid {
    Solid::from_world([0.; 3], 0., &[([0., height, 0.], [0., -1., 0.])])
}

/// Everything at or beyond `x`, in the frame of a tree at the origin.
fn beyond(x: f64) -> Solid {
    Solid::from_world([0.; 3], 0., &[([x, 0., 0.], [-1., 0., 0.])])
}

/// An opaque wall 8 m tall, 20 m long and half a metre thick, its face `x` away.
pub(super) fn wall(x: f64) -> Occluder {
    Occluder {
        solid: Solid::cuboid([0.; 3], 0., [x + 0.25, 4., 0.], [0.25, 4., 10.], 0.),
        attenuation: f64::INFINITY,
    }
}

/// The summer height of the living wood.
pub(super) fn height(tree: &GrowthSession) -> f64 {
    let pose = tree.try_sag().unwrap();
    let segs = tree.arena().segs.iter().enumerate();
    segs.filter(|(_, s)| s.alive())
        .map(|(i, _)| pose.tips[i][2])
        .fold(0., f64::max)
}

/// Shoots born after `year` on wood that stood before it, away from that
/// wood's tip: neither a continuation nor a fork, but a woken bud.
pub(super) fn sprouts(tree: &GrowthSession, year: u16) -> usize {
    let segs = &tree.arena().segs;
    let woken = |s: &&Segment| {
        if !s.alive() || s.birth_year <= year || s.parent == u32::MAX {
            return false;
        }
        let parent = &segs[s.parent as usize];
        let gap = norm(sub(s.base_v3(), parent.tip_v3()));
        parent.birth_year <= year && gap > 0.25 * parent.length
    };
    segs.iter().filter(woken).count()
}

/// The highest summer tip of an order-0 shoot born after `year`.
pub(super) fn new_leader(tree: &GrowthSession, year: u16) -> f64 {
    let pose = tree.try_sag().unwrap();
    let segs = tree.arena().segs.iter().enumerate();
    segs.filter(|(_, s)| s.alive() && s.order == 0 && s.birth_year > year)
        .map(|(i, _)| pose.tips[i][2])
        .fold(0., f64::max)
}

/// Live shoots on the far and the near side of the stem, by `x`.
pub(super) fn shoots_by_side(tree: &GrowthSession) -> [u64; 2] {
    let mut n = [0u64; 2];
    for (i, s) in tree.arena().segs.iter().enumerate() {
        if s.alive() {
            n[(s.midpoint_v3()[0] > 0.) as usize] += u64::from(tree.arena().seg_shoots(i));
        }
    }
    n
}

/// Every bit of the arena as text: equal exactly when the two states are.
fn bits(arena: &Arena) -> String {
    format!("{:?}{:?}", arena.segs, arena.cohorts)
}

/// What R7 says a whole survivor keeps, with its cohorts.
fn kept_bits(arena: &Arena, i: usize) -> String {
    let s = &arena.segs[i];
    let own = (s.key, s.base, s.tip, s.heading, s.side, s.length);
    let wood = (s.section, s.sapwood, s.pa, s.birth_year, s.dormant_buds);
    format!("{own:?}{wood:?}{:?}", arena.seg_cohorts(i))
}

#[test]
fn occluder_depth_is_exact_on_every_sky_ray_inside_and_outside_the_lattice() {
    let p = [-0.25, -0.25, 1.0];
    let mut scratch = LightScratch::default();
    let field = |occluders: Vec<Occluder>, scratch: &mut LightScratch| {
        LightField::try_build_with_neighbors(&[(p, 1e-10)], 0.5, scratch, &[], &occluders.into())
            .unwrap()
    };
    let rays = sky_directions();
    for (ray, share) in rays {
        // A two-metre cube ten metres up this ray meets no other ray, and
        // this one passes through its centre.
        let centre: V3 = std::array::from_fn(|a| p[a] + 10. * ray[a]);
        let cube = Solid::cuboid([0.; 3], 0., world(centre), [1.; 3], 0.);
        let chord = 2. / ray.iter().fold(0., |m: f64, v| m.max(v.abs()));
        for attenuation in [0.3, 2., f64::INFINITY] {
            let lit = field(
                vec![Occluder {
                    solid: cube.clone(),
                    attenuation,
                }],
                &mut scratch,
            );
            let expected = 1. - share * (1. - (-attenuation * chord).exp());
            assert_eq!(lit.node_count, 8);
            assert!((lit.sample(p) - expected).abs() < 1e-6, "{ray:?}");
            let outside = std::array::from_fn(|a| p[a] + 2. * ray[a]);
            assert!((lit.sample(outside) - expected).abs() < 1e-6, "{ray:?}");
            if attenuation == f64::INFINITY {
                assert_eq!(lit.sample(centre), 0.);
            }
        }
        // A slab square to this ray is crossed by every ray that climbs
        // toward it, each on its own slant: two faces, nine chords.
        let face = |at: f64, sign: f64| {
            let on = std::array::from_fn(|a| p[a] + at * ray[a]);
            (world(on), world(ray.map(|v| v * sign)))
        };
        let slab = Solid::from_world([0.; 3], 0., &[face(10., -1.), face(11., 1.)]);
        let lit = field(
            vec![Occluder {
                solid: slab,
                attenuation: 0.7,
            }],
            &mut scratch,
        );
        let lost = |&(other, share): &(V3, f64)| {
            let slant: f64 = (0..3).map(|a| ray[a] * other[a]).sum();
            if slant > 0. {
                share * (1. - (-0.7 / slant).exp())
            } else {
                0.
            }
        };
        let expected = 1. - rays.iter().map(lost).sum::<f64>();
        assert!((lit.sample(p) - expected).abs() < 1e-6, "{ray:?}");
    }
    // Inside the lattice, between its nodes, an opaque solid is still dark.
    let inside = [-0.1, -0.15, 1.2];
    let around = Solid::cuboid([0.; 3], 0., world(inside), [0.1; 3], 0.);
    let dark = field(
        vec![Occluder {
            solid: around.clone(),
            attenuation: f64::INFINITY,
        }],
        &mut scratch,
    );
    let dim = field(
        vec![Occluder {
            solid: around,
            attenuation: 1.,
        }],
        &mut scratch,
    );
    assert_eq!(dark.sample(inside), 0.);
    assert!(dim.sample(inside) > 0.5);
}

#[test]
fn occluder_wall_moves_the_crown_away_and_thins_its_near_side() {
    for seed in [1001, 42, 123] {
        let mut open = session(traits_of(Preset::Ordinary), seed);
        let mut walled = session(traits_of(Preset::Ordinary), seed);
        walled.set_occluders(vec![wall(3.)]);
        open.grow_to(30);
        walled.grow_to(30);
        let dx = walled.crown_summary().center[0] - open.crown_summary().center[0];
        let [left, right] = shoots_by_side(&open);
        let [far, near] = shoots_by_side(&walled);
        eprintln!("{seed}: dx={dx:.4} m, shoots [-X,+X] [{left},{right}] -> [{far},{near}]");
        assert!(dx < -0.01);
        // Fewer live shoots both in count and as a share of the crown, so
        // a uniformly smaller tree cannot pass.
        assert!(near * 4 < right * 3 && near * left < right * far);
    }
}

#[test]
fn occluder_and_cut_scenario_repeats_bit_for_bit() {
    let run = || {
        let mut tree = session(traits_of(Preset::Ordinary), 42);
        tree.set_occluders(vec![wall(3.)]);
        tree.grow_to(15);
        let out = tree.cut(&above(2.)).unwrap();
        tree.grow_to(22);
        (out, bits(tree.arena()))
    };
    let (first, again) = (run(), run());
    assert!(first.0.severed > 0);
    assert_eq!(first, again);
}

#[test]
fn occluder_refusals_leave_the_session_and_cleared_ones_leave_the_bytes() {
    let mut family = Preset::Ordinary.parameters();
    family.age = 12.;
    let mut plain = mesh::GrowthSession::begin(family.clone()).unwrap();
    let mut tried = mesh::GrowthSession::begin(family).unwrap();
    plain.grow_to(12.).unwrap();
    tried.grow_to(6.).unwrap();
    let before = tried.crown_summary();
    let sound = || Solid::cuboid([0.; 3], 0., [3., 1., 0.], [1.; 3], 0.4);
    let unsound = [
        (Solid::from_world([0.; 3], 0., &[]), 1.),
        (above(f64::NAN), 1.),
        (above(f64::INFINITY), 1.),
        (
            Solid::from_world([0.; 3], 0., &[([0.; 3], [0.; 3])]),
            f64::INFINITY,
        ),
        (sound(), -1.),
        (sound(), f64::NAN),
    ];
    let around_base = Solid::cuboid([0.; 3], 0., [0.; 3], [1.; 3], 0.);
    let refusals = unsound
        .into_iter()
        .map(|(solid, attenuation)| (solid, attenuation, "occluder"))
        .chain([(
            around_base.clone(),
            f64::INFINITY,
            "occluder encloses the tree's base",
        )]);
    for (solid, attenuation, message) in refusals {
        tried.set_occluders(vec![Occluder { solid, attenuation }]);
        assert_eq!(tried.grow_to(8.), Err(Error::InvalidInput(message)));
        assert_eq!(tried.committed(), 6);
        assert_eq!(tried.crown_summary(), before);
    }
    // A translucent solid may stand round the base, and one set and then
    // cleared leaves the wood and the leaves byte for byte.
    tried.set_occluders(vec![Occluder {
        solid: around_base,
        attenuation: 0.,
    }]);
    tried.grow_to(7.).unwrap();
    assert_eq!(tried.committed(), 7);
    let mut cleared = {
        let mut family = Preset::Ordinary.parameters();
        family.age = 12.;
        mesh::GrowthSession::begin(family).unwrap()
    };
    cleared.set_occluders(vec![Occluder {
        solid: sound(),
        attenuation: f64::INFINITY,
    }]);
    cleared.set_occluders(vec![]);
    cleared.grow_to(12.).unwrap();
    let (a, b) = (plain.drawn(12.).unwrap(), cleared.drawn(12.).unwrap());
    assert!(!a.curve.points.is_empty() && !a.foliage.instances.leaves.is_empty());
    assert_eq!(a.curve.packed(), b.curve.packed());
    assert_eq!(a.curve, b.curve);
    assert_eq!(a.foliage.instances, b.foliage.instances);
    assert_eq!(std::mem::size_of::<Segment>(), 136);
}

#[test]
fn cut_keeps_every_whole_survivor_and_every_gram() {
    let mut family = Preset::Ordinary.parameters();
    family.skeleton.seed = 42;
    family.age = 25.;
    for region in [above(2.5), beyond(0.8)] {
        let mut tree = session(traits_of(Preset::Ordinary), 42);
        tree.grow_to(25);
        let before = tree.arena().clone();
        let stocks = compute_arena_stocks(&before, tree.traits()).total;
        let reserve = tree.snapshot().c_res;
        let index: HashMap<u64, usize> = (0..before.segs.len())
            .map(|i| (before.segs[i].key, i))
            .collect();
        assert_eq!(index.len(), before.segs.len());

        let out = tree.cut(&region).unwrap();
        let after = tree.arena();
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
                assert_eq!((s.base, s.section), (was.base, was.section));
                continue;
            }
            assert_eq!(kept_bits(after, i), kept_bits(&before, index[&s.key]));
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

        // The public session takes the same cut and still draws.
        let mut drawn = mesh::GrowthSession::begin(family.clone()).unwrap();
        drawn.grow_to(25.).unwrap();
        assert_eq!(drawn.cut(&region), Ok(out));
        let mesh = drawn.drawn(25.).unwrap();
        assert!(!mesh.curve.points.is_empty() && !mesh.foliage.instances.leaves.is_empty());
    }
}

#[test]
fn cut_topped_ordinary_sprouts_and_raises_a_new_leader() {
    for seed in [1001, 42, 123] {
        let mut tree = session(traits_of(Preset::Ordinary), seed);
        tree.grow_to(25);
        let cut = 0.3 * height(&tree);
        let out = tree.cut(&above(cut)).unwrap();
        assert!(out.severed > 0 && out.removed_segments > 0);
        assert!((height(&tree) - cut).abs() < 1e-3);
        tree.grow_to(27);
        let woken = sprouts(&tree, 25);
        tree.grow_to(40);
        let (tall, leader) = (height(&tree), new_leader(&tree, 25));
        eprintln!("{seed}: cut {cut:.2} m, {woken} sprouts, {tall:.2} m, leader {leader:.2} m");
        assert!(woken >= 3);
        assert!(tree.snapshot().alive && tall >= 1.5 * cut && leader > cut);
    }
}

#[test]
fn cut_response_follows_the_traits() {
    // No bud stock and no branching: a palm that loses its crown dies.
    let mut palm = session(traits_of(Preset::DatePalm), 1001);
    palm.grow_to(25);
    palm.cut(&above(0.6 * height(&palm))).unwrap();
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
        assert!(stump.bounds.max.y < cut + 0.05, "{}", stump.bounds.max.y);
    }

    // Whorled laterals and old wood without buds: a lateral takes the lead.
    for seed in [1001, 42, 123] {
        let mut spruce = session(traits_of(Preset::NorwaySpruce), seed);
        spruce.grow_to(25);
        let cut = 0.6 * height(&spruce);
        spruce.cut(&above(cut)).unwrap();
        spruce.grow_to(40);
        let (tall, leader) = (height(&spruce), new_leader(&spruce, 25));
        eprintln!("spruce {seed}: cut {cut:.2} m, {tall:.2} m, leader {leader:.2} m");
        assert!(sprouts(&spruce, 25) == 0 && leader >= 1.4 * cut && tall >= 1.4 * cut);
    }

    // The same cut with and without a bud stock: one wakes sprouts, and the
    // other loses every stub that stays bare.
    let limbs = |bud_stock_per_m: f64| {
        let traits = Traits {
            bud_stock_per_m,
            ..traits_of(Preset::Ordinary)
        };
        let mut tree = session(traits, 123);
        tree.grow_to(25);
        tree.cut(&beyond(1.2)).unwrap();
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
    let (stubs, left, woken) = limbs(0.);
    assert!(stubs > 0 && left == 0 && woken == 0);
    assert!(limbs(40.).2 > 0);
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
        assert_eq!(tried.cut(&unsound), Err(Error::InvalidInput("cut region")));
    }
    let round_base = Solid::cuboid([0.; 3], 0., [0.; 3], [1.; 3], 0.);
    for at_base in [above(0.), above(5e-5), round_base] {
        let refused = Err(Error::InvalidInput("the cut leaves no tree"));
        assert_eq!(tried.cut(&at_base), refused);
    }
    // A cut that misses, then the session grows as if never touched.
    assert_eq!(tried.cut(&above(50.)), Ok(CutOutcome::default()));
    assert_eq!(bits(tried.arena()), start);
    plain.grow_to(26);
    tried.grow_to(26);
    assert_eq!(bits(tried.arena()), bits(plain.arena()));

    // The same cut again finds nothing, here and on a limb that sprang back.
    for region in [above(3.), beyond(0.7)] {
        let (mut once, mut twice) = (grown(), grown());
        let first = once.cut(&region).unwrap();
        assert_eq!(twice.cut(&region), Ok(first));
        assert!(first.severed > 0);
        assert_eq!(twice.cut(&region), Ok(CutOutcome::default()));
        once.grow_to(26);
        twice.grow_to(26);
        assert_eq!(bits(once.arena()), bits(twice.arena()));
        // Six years on, new shoots have grown back into the region.
        assert!(twice.cut(&region).unwrap().removed_carbon > 0.);
    }

    // A dead tree is still wood, and a cut takes it.
    let mut palm = session(traits_of(Preset::DatePalm), 42);
    palm.grow_to(25);
    palm.cut(&above(0.6 * height(&palm))).unwrap();
    palm.grow_to(40);
    assert!(!palm.snapshot().alive);
    let snag = palm.cut(&above(2.)).unwrap();
    assert!(snag.removed_carbon > 0. && snag.removed_reserve == 0.);
    assert!((height(&palm) - 2.).abs() < 1e-3);
    palm.grow_to(42);
    assert!(palm.snapshot().max_eps_stock < 1e-9);
}

#[test]
fn cut_and_occluder_types_cross_the_wire() {
    let solid = Solid::cuboid([1., 2., 3.], 0.5, [4., 1., -2.], [1., 2., 3.], 1.1);
    for attenuation in [0.25, f64::INFINITY] {
        let occluder = Occluder {
            solid: solid.clone(),
            attenuation,
        };
        let text = serde_json::to_string(&occluder).unwrap();
        assert_eq!(serde_json::from_str::<Occluder>(&text).unwrap(), occluder);
        let wire = bincode::serialize(&occluder).unwrap();
        assert_eq!(bincode::deserialize::<Occluder>(&wire).unwrap(), occluder);
    }
    let mut tree = session(traits_of(Preset::Ordinary), 42);
    tree.grow_to(15);
    let out = tree.cut(&above(2.)).unwrap();
    let text = serde_json::to_string(&out).unwrap();
    assert_eq!(serde_json::from_str::<CutOutcome>(&text).unwrap(), out);
}
