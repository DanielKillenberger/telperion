//! a-tree-fern-s-trunk-is-shaggy-and-its-fronds-start-bare: the loose fibre
//! on a trunk, the bare foot of a frond's stalk, and a dead frond that goes
//! on losing its leaflets.
use super::{fern_frond_tests::fern, skirt::placed};
use telperion_core::{
    branching::clothe,
    foliage::{self, CanopyParams},
    math::Vec3,
    pipeline::{self, executor, Request},
    presets::{Family, Preset},
    tree::Tree,
};

/// The date palm's trunk with its boots off, under `share` of loose fibre
/// that grows `length` metres and wears by `wear` toward the foot.
fn trunk(share: f64, length: f64, wear: f64) -> Family {
    let mut f = Preset::DatePalm.parameters();
    f.skeleton.seed = 1;
    let c = &mut f.canopy;
    c.leaf_bases = 0.0;
    (c.stem_fibre, c.stem_fibre_length, c.stem_fibre_wear) = (share, length, wear);
    f
}

fn grown(f: &Family) -> Tree {
    let grown = pipeline::build(f, Request::default()).unwrap();
    grown.skeleton.tree
}

/// Each strand's root and loose end.
fn strands(tree: &Tree) -> Vec<[Vec3; 2]> {
    let at = |k: u32| tree.nodes[k as usize].position;
    let each = tree.fibre.clone().step_by(2);
    each.map(|k| [at(k), at(k + 1)]).collect()
}

/// With no share, no length or no crown a stem bears none, whatever the
/// other rows say.
#[test]
fn fibre_is_dormant_without_a_share_a_length_or_a_crown() {
    let _turn = crate::one_tree::turn();
    let plain = grown(&trunk(0.0, 0.3, 0.0));
    assert!(plain.fibre.is_empty());
    for (share, length, wear) in [(0.0, 2.0, 1.0), (1.0, 0.0, 0.5)] {
        assert!(grown(&trunk(share, length, wear)) == plain);
    }
    let [none, all] = [0.0, 1.0].map(|share| {
        let mut f = trunk(share, 0.3, 0.0);
        f.canopy.rosette_fronds = 0.0;
        grown(&f)
    });
    assert!(none == all, "a crownless stem bore fibre");
}

/// More share, more strands, each where it was; none hangs into the soil.
#[test]
fn fibre_comes_in_by_degree_and_stops_at_the_soil() {
    let _turn = crate::one_tree::turn();
    let mut last = 0;
    for share in [0.01, 0.3, 0.6, 1.0] {
        let tree = grown(&trunk(share, 0.9, 0.0));
        let all = strands(&tree);
        assert!(all.len() > last, "{share}");
        last = all.len();
        let foot = tree.nodes[0].position.y;
        for [_, end] in all {
            assert!(end.y > foot - 0.02, "{share}: {} under the soil", end.y);
        }
    }
}

/// A long fibre hangs by its weight, a short one lies as it was woven.
#[test]
fn a_long_fibre_hangs_straighter_than_a_short_one() {
    let _turn = crate::one_tree::turn();
    let slant = |length: f64| {
        let tree = grown(&trunk(1.0, length, 0.0));
        let all = strands(&tree);
        let slant = |s: &[Vec3; 2]| (s[0] - s[1]).normalized().dot(Vec3::Y).acos();
        all.iter().map(slant).sum::<f64>() / all.len() as f64
    };
    let (short, long) = (slant(0.05), slant(1.5));
    assert!(short > 2.0 * long, "{short} {long}");
}

/// Roots last and a dead leaf's sheath rots: with wear the foot, which has
/// stood longest, bears less than the stem below the crown.
#[test]
fn wear_thins_the_fibre_at_the_foot() {
    let _turn = crate::one_tree::turn();
    let halves = |wear: f64| {
        let tree = grown(&trunk(0.8, 0.3, wear));
        let heights: Vec<f64> = strands(&tree).iter().map(|s| s[0].y).collect();
        let top = heights.iter().fold(0.0, |a: f64, b| a.max(*b));
        let low = heights.iter().filter(|y| **y < 0.5 * top).count();
        (low as f64, (heights.len() - low) as f64)
    };
    let ((low, high), (worn, kept)) = (halves(0.0), halves(0.9));
    assert!((low / high - 1.0).abs() < 0.25, "{low} {high}");
    assert!(worn < 0.6 * kept, "{worn} {kept}");
}

/// A strand lies on the stem as it is drawn, however wide its foot flares,
/// and is cut with the few sides a ragged strand asks for.
#[test]
fn fibre_lies_on_the_drawn_stem_and_costs_little() {
    let _turn = crate::one_tree::turn();
    let mut f = trunk(1.0, 0.2, 0.0);
    let off = |f: &Family| {
        let tree = grown(f);
        let foot = tree.nodes[0].position;
        let out = |p: Vec3| (p.x - foot.x).hypot(p.z - foot.z);
        let low = strands(&tree).into_iter().filter(|s| s[1].y < 0.3);
        let all: Vec<f64> = low.map(|s| out(s[1])).collect();
        all.iter().sum::<f64>() / all.len() as f64
    };
    f.surface.flare_radius = 1.0;
    let straight = off(&f);
    (f.surface.flare_radius, f.surface.flare_falloff) = (2.0, 0.5);
    let flared = off(&f);
    assert!(flared > 1.7 * straight, "{flared} {straight}");

    let request = Request {
        curve: true,
        ..Request::default()
    };
    let curve = pipeline::build(&f, request).unwrap().outputs.curve.unwrap();
    let runs: Vec<_> = curve.runs.iter().filter(|r| r.fibre).collect();
    assert!(runs.len() > 100);
    assert!(
        runs.iter().all(|r| r.sides(20) <= 5 && r.count == 3),
        "{:?}",
        runs.iter().map(|r| (r.sides(20), r.count)).max()
    );
}

/// Old leaf bases, fibre and a dead frond's stalk are dead wood; the living
/// fronds' stalks and the stem are not, and only a bark that colours its
/// young shoots is told.
#[test]
fn dead_wood_and_fibre_are_marked_whatever_the_bark_colours() {
    let _turn = crate::one_tree::turn();
    let request = Request {
        curve: true,
        ..Request::default()
    };
    let dead = |shoot: f64, share: f64, skirt: f64| {
        let mut f = fern(1, 0.0);
        // Old enough to have lost fronds.
        (f.age, f.material.shoot_radius) = (12.0, shoot);
        let c = &mut f.canopy;
        (c.stem_fibre, c.stem_fibre_length, c.skirt_fronds) = (share, 0.2, skirt);
        c.rachis_width = 0.03;
        let built = pipeline::build(&f, request.clone()).unwrap();
        let curve = built.outputs.curve.unwrap();
        let all = curve.runs.iter().filter(|r| r.dead);
        assert!(!curve.runs[0].dead, "the stem is alive");
        (all.count(), curve.runs.iter().filter(|r| r.fibre).count())
    };
    let bases = dead(0.02, 0.0, 0.0);
    let skirt = dead(0.02, 0.0, 6.0);
    assert!(bases.1 == 0 && skirt.0 > bases.0, "{bases:?} {skirt:?}");
    let clothed = dead(0.02, 1.0, 6.0);
    assert_eq!(clothed.0, skirt.0 + clothed.1);
    assert_eq!(dead(0.0, 1.0, 6.0), clothed);
}

/// Clothing a clothed stem again changes nothing.
#[test]
fn fibre_is_hung_once() {
    let _turn = crate::one_tree::turn();
    let mut f = trunk(0.5, 0.3, 0.2);
    f.canopy.leaf_bases = 20.0;
    f.surface.flare_radius = 1.0;
    let once = grown(&f);
    let mut twice = once.clone();
    let blade = foliage::blade(&executor::element(f.element).unwrap());
    clothe(&mut twice, &f.canopy, blade, &|_| 1.0).unwrap();
    assert!(once.sections.len() == 20 && once.fibre.len() > 20);
    assert!(once == twice);
}

/// The leaflets begin past the bare foot, keep their order and their end,
/// and leave the stalk at the angle they had.
#[test]
fn a_bare_foot_moves_the_leaflets_and_turns_none() {
    let stand = |bare: f64| {
        let mut p: CanopyParams = fern(1, 0.0).canopy;
        (p.petiole_share, p.rachis_arch, p.leaflet_fan_spread) = (bare, 0.0, 0.0);
        let count = p.leaflet_count as usize;
        // High over the ground, so that no frond rests on it.
        let (foot, stalk) = (Vec3::Y * 5.0, Some(0.005.into()));
        let all = foliage::leaflets(foot, Vec3::X, (p, stalk), count, None);
        let each: Vec<_> = all.map(|l| (l.at.x / p.rachis_length, l.axis)).collect();
        each
    };
    let (none, bare) = (stand(0.0), stand(0.3));
    assert!(none[0].0 < 0.05);
    assert!(bare[0].0 >= 0.3, "{}", bare[0].0);
    assert!((none[59].0 - bare[59].0).abs() < 1e-9);
    assert!(bare.windows(2).all(|w| w[1].0 >= w[0].0));
    for (a, b) in none.iter().zip(&bare) {
        assert!((a.1 - b.1).length() < 1e-9, "a leaflet turned");
    }
}

/// A dead frond goes on losing leaflets, the longest dead the most, and the
/// living ones lose what they lost.
#[test]
fn a_dead_frond_ends_as_a_bare_stalk() {
    let _turn = crate::one_tree::turn();
    let left = |loss: f64, dead: f64| -> Vec<usize> {
        let mut f = fern(6, 0.0);
        // Old enough to have shed nine fronds.
        f.age = 12.0;
        (f.canopy.leaflet_loss, f.canopy.skirt_fronds) = (loss, dead);
        let (_, crown) = placed(&f);
        // No size is left of a fallen one in the scale's half float.
        let hangs = |l: &foliage::Leaf| l[2] & 0x7fff_0000 != 0;
        let fronds = crown.leaves.chunks(f.canopy.leaflet_count as usize);
        fronds
            .map(|f| f.iter().filter(|l| hangs(l)).count())
            .collect()
    };
    let (whole, lost) = (left(0.0, 9.0), left(0.2, 9.0));
    // Twelve living, one still a bud, and nine dead.
    assert!(whole[1..].iter().all(|n| *n == 60), "{whole:?}");
    assert_eq!(whole.len(), 22);
    let alive = lost.len() - 9;
    assert_eq!(lost[..alive], left(0.2, 0.0)[..]);
    let dead = &lost[alive..];
    assert!(dead[0] > dead[4] && dead[4] > dead[8], "{dead:?}");
    assert!(dead[8] < 6, "{dead:?} of 60");
}
