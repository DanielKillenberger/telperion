//! Solid obstacles beside a growing tree, and what the cut tests share (fn-16).
use super::arena::{Arena, Segment};
use super::light::{sky_directions, LightField, LightScratch};
use super::rng::{norm, sub, V3};
use super::traits::{ModelConstants, Traits};
use super::{GrowthSession, Occluder, Solid};
use crate::pipeline::foliage::CanopyParams;
use crate::{mesh, presets::Preset, Error};

pub(super) fn session(traits: Traits, seed: u64) -> GrowthSession {
    GrowthSession::begin(traits, ModelConstants::default(), seed)
}

pub(super) fn traits_of(preset: Preset) -> Traits {
    preset.parameters().traits.to_traits()
}

/// The canopy the preset's limbs and twigs are drawn with, which a cut tests.
pub(super) fn canopy_of(preset: Preset) -> CanopyParams {
    preset.parameters().canopy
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
pub(super) fn beyond(x: f64) -> Solid {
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
    segs.iter().filter(|s| woken(segs, s, year)).count()
}

fn woken(segs: &[Segment], s: &Segment, year: u16) -> bool {
    if !s.alive() || s.birth_year <= year || s.parent == u32::MAX {
        return false;
    }
    let parent = &segs[s.parent as usize];
    let gap = norm(sub(s.base_v3(), parent.tip_v3()));
    parent.birth_year <= year && gap > 0.25 * parent.length
}

/// The highest summer tip on the buds woken after `year`, and the share of the
/// tree's leafy shoots they carry.
pub(super) fn woken_top_and_share(tree: &GrowthSession, year: u16) -> (f64, f64) {
    let (arena, pose) = (tree.arena(), tree.try_sag().unwrap());
    let segs = &arena.segs;
    let mut on_woken = vec![false; segs.len()];
    let (mut top, mut carried, mut all) = (0f64, 0f64, 0f64);
    for (i, s) in segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        let shoots = f64::from(arena.seg_shoots(i));
        all += shoots;
        on_woken[i] = woken(segs, s, year) || on_woken.get(s.parent as usize) == Some(&true);
        if on_woken[i] {
            top = top.max(pose.tips[i][2]);
            carried += shoots;
        }
    }
    (top, carried / all)
}

/// The highest summer tip of the axis that runs on from the wood keyed `apex`,
/// none of it a bud woken after `year`; zero where that wood is gone.
pub(super) fn axis_top(tree: &GrowthSession, apex: u64, year: u16) -> f64 {
    let (segs, pose) = (&tree.arena().segs, tree.try_sag().unwrap());
    let mut on = vec![false; segs.len()];
    let mut top = 0f64;
    for (i, s) in segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        let runs_on = s.order == 0 && on.get(s.parent as usize) == Some(&true);
        on[i] = s.key == apex || (runs_on && !woken(segs, s, year));
        if on[i] {
            top = top.max(pose.tips[i][2]);
        }
    }
    top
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
pub(super) fn bits(arena: &Arena) -> String {
    format!("{:?}{:?}", arena.segs, arena.cohorts)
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
            assert_eq!(lit.node_count, 2 * 2 * 4); // two cells down to the ground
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
    // A wall to one side takes the rays that lean toward it and no other.
    // The rays along it run beside it, however their cosines round, and
    // however long the normal that states the wall.
    let sides = [[1., 0., 0.], [-1., 0., 0.], [0., 1., 0.], [0., -1., 0.]];
    let stated = sides
        .iter()
        .flat_map(|&toward| [1., 1e-200, 1e200].map(|size| (toward, size)));
    for (toward, size) in stated {
        let outward = world(toward.map(|v: f64| -v * size));
        let face = (world(toward.map(|v| 3. * v)), outward);
        let lit = field(
            vec![Occluder {
                solid: Solid::from_world([0.; 3], 0., &[face]),
                attenuation: f64::INFINITY,
            }],
            &mut scratch,
        );
        let taken = |&(ray, share): &(V3, f64)| {
            let lean: f64 = (0..3).map(|a| ray[a] * toward[a]).sum();
            share * f64::from(lean > 1e-9)
        };
        let expected = 1. - rays.iter().map(taken).sum::<f64>();
        assert!(expected < 0.9);
        for at in [p, [p[0], p[1], p[2] + 3.]] {
            assert!(
                (lit.sample(at) - expected).abs() < 1e-6,
                "{toward:?} {size}"
            );
        }
    }
    // Within a cell of the lattice's face a sample blends its own sky with
    // the nodes beside it, as it does between two nodes, so the field has no
    // step there. This node is under a small cube, which the sample half a
    // cell away is clear of.
    let over = Solid::cuboid([0.; 3], 0., world([p[0], p[1], p[2] + 3.]), [0.1; 3], 0.);
    let lit = field(
        vec![Occluder {
            solid: over,
            attenuation: f64::INFINITY,
        }],
        &mut scratch,
    );
    let overhead = rays[0].1;
    assert!((lit.sample(p) - (1. - overhead)).abs() < 1e-6);
    let beside = [p[0] - 0.25, p[1], p[2]];
    assert!((lit.sample(beside) - (1. - 0.5 * overhead)).abs() < 1e-6);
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
        let out = tree.cut(&above(2.), &canopy_of(Preset::Ordinary)).unwrap();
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
        // Refused by the next call, whether or not it asks for a year.
        for age in [8., 6.] {
            assert_eq!(tried.grow_to(age), Err(Error::InvalidInput(message)));
        }
        assert_eq!(tried.committed(), 6);
        assert_eq!(tried.crown_summary(), before);
    }
    // And before the creep a failed year left pending.
    let mut core = session(traits_of(Preset::Ordinary), 42);
    core.grow_to(6);
    let wood = bits(core.arena());
    core.mark_pending_creep_for_test();
    core.set_occluders(vec![Occluder {
        solid: above(f64::NAN),
        attenuation: 1.,
    }]);
    assert_eq!(core.try_grow_to(7), Err(Error::InvalidInput("occluder")));
    assert_eq!(bits(core.arena()), wood);
    // A box reaches its half extents either way, whatever their sign.
    let mirrored = Solid::cuboid([0.; 3], 0., [3., 1., 0.], [-1., 1., -1.], 0.4);
    assert_eq!(mirrored, sound());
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
