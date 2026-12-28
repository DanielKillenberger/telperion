//! ferns-are-tree-ferns-without-a-trunk: a ground fern's habit. Its stem lies
//! in the soil, each stalk bends under its blade and winds as it grew, and an
//! old frond has lost leaflets from its foot up.
use super::fern_frond_tests::fern;
use telperion_core::{
    foliage::{self, packed},
    math::Vec3,
    pipeline::{self, executor, Request},
    presets::Family,
};

/// A sword fern's habit on the male fern's crown.
pub(super) fn habit(seed: u32, sag: f64, wander: f64) -> Family {
    let mut f = fern(seed, 0.3);
    let form = &mut f.traits.form;
    (form.height_scale, form.shoot_max_m, form.primary_radius_m) = (0.25, 0.05, 0.02);
    let c = &mut f.canopy;
    (c.stem_burial, c.frond_sag, c.frond_wander) = (0.3, sag, wander);
    (c.rachis_width, c.rachis_arch, c.frond_life) = (0.006, 0.0, 0.8);
    (c.leaf_bases, c.rosette_pitch, c.rosette_pitch_spread) = (0.0, 8.0, 60.0);
    f
}

/// Every frond's axis, newest first, foot to tip.
fn stalks(f: &Family) -> Vec<Vec<Vec3>> {
    let grown = pipeline::build(f, Request::default()).unwrap();
    let blade = foliage::blade(&executor::element(f.element).unwrap());
    let all = foliage::rachises(&grown.skeleton.tree, &f.canopy, blade);
    all.into_iter().map(|a| a.points).collect()
}

/// How far a stalk's tip hangs below its highest point.
fn hangs(stalk: &[Vec3]) -> f64 {
    let top = stalk.iter().map(|p| p.y).fold(f64::MIN, f64::max);
    top - stalk[stalk.len() - 1].y
}

/// How far a stalk strays to the side of the upright plane through its foot
/// and its tip, as a share of the way between them.
fn aside(stalk: &[Vec3]) -> f64 {
    let (foot, tip) = (stalk[0], stalk[stalk.len() - 1]);
    let across = (tip - foot).cross(Vec3::Y).normalized();
    let most = stalk.iter().map(|p| (*p - foot).dot(across).abs());
    most.fold(0.0, f64::max) / foot.distance(tip)
}

fn mean(all: &[Vec<Vec3>], of: impl Fn(&[Vec3]) -> f64) -> f64 {
    all.iter().map(|s| of(s)).sum::<f64>() / all.len() as f64
}

/// The lowest point of any stalk's axis.
fn lowest(all: &[Vec<Vec3>]) -> f64 {
    all.iter().flatten().map(|p| p.y).fold(f64::MAX, f64::min)
}

/// A buried stem shows nowhere, and its fronds stand on the ground a little
/// apart, those that lean out most the furthest.
#[test]
fn a_buried_stem_shows_only_its_fronds() {
    let _turn = crate::one_tree::turn();
    let f = habit(1, 0.0, 0.0);
    let tree = pipeline::build(&f, Request::default())
        .unwrap()
        .skeleton
        .tree;
    let stem = tree.nodes.iter().filter(|n| n.stem);
    assert!(stem.clone().count() > 1);
    let top = stem.map(|n| n.position.y).fold(f64::MIN, f64::max);
    assert!(top < 0.0, "the stem stands {top} m out of the soil");
    let feet: Vec<Vec3> = stalks(&f).iter().map(|s| s[0]).collect();
    assert!(feet.iter().all(|p| p.y > 0.0 && p.y < 0.02), "{feet:?}");
    let out = |p: &Vec3| p.x.hypot(p.z);
    assert!(
        out(&feet[feet.len() - 1]) > out(&feet[0]) + 0.05,
        "{feet:?}"
    );
}

/// Weight arches a stalk over: the more its blade weighs the lower its tip
/// stands and the further it hangs, and no part of it goes into the ground.
#[test]
fn a_heavier_blade_arches_its_stalk_over() {
    let _turn = crate::one_tree::turn();
    let shape = [0.0, 0.7, 2.0].map(|sag| {
        let mut f = habit(2, sag, 0.0);
        f.canopy.skirt_fronds = 0.0;
        let all = stalks(&f);
        assert!(lowest(&all) > 0.0, "{sag}: {}", lowest(&all));
        (mean(&all, |s| s[s.len() - 1].y), mean(&all, hangs))
    });
    assert!(shape[0].1 < 0.001, "{shape:?}");
    for w in shape.windows(2) {
        assert!(w[1].0 < w[0].0 - 0.05, "{shape:?}");
        assert!(w[1].1 > w[0].1, "{shape:?}");
    }
}

/// A dead stalk gives way with time: each hangs lower than the one that died
/// after it, the longest dead straight down, by degree, and no living frond
/// moves.
#[test]
fn a_dead_stalk_sinks_with_the_time_since_it_died() {
    let _turn = crate::one_tree::turn();
    let dead = 5;
    let all = |wilt: f64| {
        // On a stem over the ground, every frond as strong as the next.
        let mut f = habit(2, 0.5, 0.0);
        let form = &mut f.traits.form;
        (form.height_scale, form.shoot_max_m) = (8.0, 0.6);
        let c = &mut f.canopy;
        (c.stem_burial, c.frond_variation) = (0.0, 0.0);
        (c.skirt_fronds, c.skirt_length, c.skirt_pitch) = (dead as f64, 0.7, 95.0);
        c.skirt_wilt = wilt;
        stalks(&f)
    };
    // How far down a stalk runs over its whole length.
    let down = |s: &Vec<Vec3>| {
        let run: f64 = s.windows(2).map(|w| w[0].distance(w[1])).sum();
        (s[0].y - s[s.len() - 1].y) / run
    };
    let (stiff, some, limp) = (all(0.0), all(5.0), all(60.0));
    let living = stiff.len() - dead;
    assert_eq!(stiff[..living], limp[..living]);
    let sunk = [&stiff, &some, &limp].map(|s| s[living..].iter().map(down).collect::<Vec<_>>());
    println!("{sunk:.2?}");
    for k in 1..dead - 1 {
        assert!(sunk[1][k] > sunk[0][k] + 0.01, "{k}: {sunk:?}");
        assert!(sunk[2][k] > sunk[1][k], "{k}: {sunk:?}");
        assert!(sunk[2][k] > sunk[2][k - 1] - 1e-3, "{k}: {sunk:?}");
    }
    assert!(sunk[2][dead - 2] > 0.85, "{sunk:?}");
}

/// Without a skirt no frond is dead, at any day of the year: not even the one
/// that fades while a new one unfolds.
#[test]
fn no_living_stalk_gives_way() {
    let _turn = crate::one_tree::turn();
    let mut fading = 0;
    for (fronds, length) in [(0.0, 0.7), (4.0, 0.0)] {
        let mut f = habit(2, 0.5, 0.0);
        (f.canopy.skirt_fronds, f.canopy.skirt_length) = (fronds, length);
        let mut tree = pipeline::build(&f, Request::default())
            .unwrap()
            .skeleton
            .tree;
        let blade = foliage::blade(&executor::element(f.element).unwrap());
        for day in 1..=20 {
            tree.year.as_mut().unwrap().age = 2.0 + day as f64 / 20.0;
            let mut all = |wilt: f64| {
                f.canopy.skirt_wilt = wilt;
                foliage::rachises(&tree, &f.canopy, blade)
            };
            let still = all(0.0);
            fading += usize::from(still.len() > 12);
            assert_eq!(still, all(100.0), "{fronds} {length}, {day}");
        }
    }
    assert!(fading > 0, "no frond faded");
}

/// Uneven growth winds a stalk out of its plane, by degree, each frond its
/// own way, and the same frond the same way in a second build.
#[test]
fn a_stalk_winds_as_it_grew() {
    let _turn = crate::one_tree::turn();
    let all = |wander: f64| stalks(&habit(3, 1.0, wander));
    let (still, some, much) = (all(0.0), all(1.0), all(3.0));
    let strayed = [&still, &some, &much].map(|s| mean(s, aside));
    assert!(strayed[0] < 0.01, "{strayed:?}");
    assert!(strayed[1] > strayed[0] + 0.005, "{strayed:?}");
    assert!(strayed[2] > strayed[1] + 0.01, "{strayed:?}");
    let each: Vec<f64> = much.iter().map(|s| aside(s)).collect();
    assert!(
        each.windows(2).any(|w| (w[0] - w[1]).abs() > 0.03),
        "{each:?}"
    );
    assert_eq!(much, all(3.0));
}

/// How far each leaf's own axis has turned from where it was, in degrees.
fn turned(a: &[Vec3], b: &[Vec3]) -> f64 {
    let off = |(a, b): (&Vec3, &Vec3)| a.dot(*b).clamp(-1.0, 1.0).acos().to_degrees();
    a.iter().zip(b).map(off).sum::<f64>() / a.len() as f64
}

/// Cells that grow askew twist a stalk: its leaflets turn about it, faces and
/// all, by degree, while the stalk stays in its place.
#[test]
fn a_twisted_stalk_turns_its_leaflets_about_it() {
    let _turn = crate::one_tree::turn();
    let all = |twist: f64| {
        let mut f = habit(3, 0.0, 0.0);
        f.canopy.frond_twist = twist;
        let request = Request {
            leaves: true,
            ..Request::default()
        };
        let leaves = pipeline::build(&f, request).unwrap().outputs.leaves;
        let leaves = leaves.unwrap().instances;
        let column = |c: usize| -> Vec<Vec3> {
            let of = |m: [f32; 16]| Vec3::new(m[c].into(), m[c + 1].into(), m[c + 2].into());
            let axes = (0..leaves.len()).map(|i| of(leaves.matrix(i)));
            axes.map(|v| v.normalized()).collect()
        };
        (stalks(&f), column(4), column(8))
    };
    let [still, least, some, much] = [0.0, 0.01, 0.7, 1.4].map(all);
    for (a, b) in still.0.iter().flatten().zip(much.0.iter().flatten()) {
        assert!(a.distance(*b) < 1e-3, "{a:?} {b:?}");
    }
    let along = [&least, &some, &much].map(|t| turned(&still.1, &t.1));
    let face = [&least, &some, &much].map(|t| turned(&still.2, &t.2));
    for turn in [along, face] {
        assert!(turn[0] < 1.0 && turn[1] > 3.0, "{turn:?}");
        assert!(turn[2] > turn[1] + 3.0, "{turn:?}");
    }
}

/// However far the rows go a stalk keeps its length, stays finite and out of
/// the ground.
#[test]
fn a_stalk_keeps_its_length_at_the_rows_ends() {
    let _turn = crate::one_tree::turn();
    let run = |s: &[Vec3]| s.windows(2).map(|w| w[0].distance(w[1])).sum::<f64>();
    let straight = stalks(&habit(4, 0.0, 0.01));
    for (sag, wander) in [(50.0, 0.0), (0.0, 10.0), (50.0, 10.0)] {
        let mut f = habit(4, sag, wander);
        f.canopy.frond_twist = wander;
        let all = stalks(&f);
        assert!(lowest(&all) > 0.0, "{sag} {wander}: {}", lowest(&all));
        for (s, mean) in all.iter().zip(&straight) {
            assert!(s.iter().all(|p| p.is_finite()));
            let share = run(s) / run(mean);
            assert!((share - 1.0).abs() < 0.05, "{sag} {wander}: {share}");
        }
    }
}

/// The stalk nearest to `at` and how far off it is.
fn nearest(stalks: &[Vec<Vec3>], at: Vec3) -> (usize, f64) {
    let off = |w: &[Vec3]| {
        let run = w[1] - w[0];
        let t = ((at - w[0]).dot(run) / run.length_squared()).clamp(0.0, 1.0);
        at.distance(w[0] + run * t)
    };
    let all = stalks
        .iter()
        .map(|s| s.windows(2).map(off).fold(f64::MAX, f64::min));
    let least = all.enumerate().min_by(|a, b| a.1.total_cmp(&b.1));
    least.unwrap()
}

/// Every leaf of a fern with its place and whether it is withered.
fn leaves(f: &Family) -> Vec<(Vec3, packed::Leaf)> {
    let request = Request {
        leaves: true,
        ..Request::default()
    };
    let all = pipeline::build(f, request).unwrap().outputs.leaves.unwrap();
    let at = |m: [f32; 16]| Vec3::new(m[12].into(), m[13].into(), m[14].into());
    let places = (0..all.instances.len()).map(|i| at(all.instances.matrix(i)));
    places.zip(all.instances.leaves.iter().copied()).collect()
}

/// The leaflets stand on the stalk that is drawn, bent and wound as it is.
#[test]
fn the_leaflets_stand_on_the_wound_stalk() {
    let _turn = crate::one_tree::turn();
    let f = habit(5, 1.5, 3.0);
    let stalks = stalks(&f);
    for (at, _) in leaves(&f) {
        let (_, off) = nearest(&stalks, at);
        assert!(off < 0.004, "a leaflet {off} m off its stalk");
    }
}

/// Leaflets die from an old frond's foot: the newest frond keeps all of
/// them, the older half of the crown loses more than the younger, and about
/// half of the lost have fallen.
#[test]
fn an_old_frond_has_lost_leaflets() {
    let _turn = crate::one_tree::turn();
    let lost = |loss: f64| {
        let mut f = habit(6, 1.0, 1.0);
        (f.canopy.leaflet_loss, f.canopy.skirt_fronds) = (loss, 0.0);
        let stalks = stalks(&f);
        let (mut each, mut fallen) = (vec![0; stalks.len()], 0);
        for (at, leaf) in leaves(&f) {
            if packed::withered(leaf) {
                each[nearest(&stalks, at).0] += 1;
                // No size is left in the scale's half float.
                fallen += usize::from(leaf[2] & 0x7fff_0000 == 0);
            }
        }
        (each, fallen)
    };
    assert_eq!(lost(0.0).0.iter().sum::<usize>(), 0);
    let (each, fallen) = lost(0.8);
    let (young, old) = each.split_at(each.len() / 2);
    let sum = |part: &[usize]| part.iter().sum::<usize>();
    assert_eq!(each[0], 0, "{each:?}");
    assert!(sum(old) > sum(young) + 20, "{each:?}");
    let share = fallen as f64 / sum(&each) as f64;
    assert!((0.35..0.65).contains(&share), "{share} have fallen");
}

/// With no burial a frond that leaves its stem below the ground still does,
/// straight at the stem, and a little burial moves it a little.
#[test]
fn zero_burial_preserves_subterranean_frond_insertions() {
    let _turn = crate::one_tree::turn();
    let feet = |burial: f64| -> Vec<Vec3> {
        let mut f = habit(1, 0.0, 0.0);
        (f.canopy.stem_burial, f.canopy.rosette_depth) = (burial, 0.6);
        stalks(&f).iter().map(|s| s[0]).collect()
    };
    let (still, least) = (feet(0.0), feet(1e-9));
    let low = still.iter().filter(|p| p.y < 0.005).count();
    assert!(low > 3, "{still:?}");
    // Each on the stem's own line, none pushed off it.
    let off = |p: &Vec3| Vec3::new(p.x - still[0].x, 0.0, p.z - still[0].z);
    let line = off(&still[still.len() - 1]).normalized();
    for foot in &still {
        let aside = off(foot).cross(line).length();
        assert!(aside < 1e-9, "{aside}: {still:?}");
    }
    for (a, b) in still.iter().zip(&least) {
        assert!(a.distance(*b) < 1e-6, "{a:?} {b:?}");
    }
}

/// The row is metres of the finished tree, whatever scale it is drawn at.
#[test]
fn stem_burial_metres_are_independent_of_supernatural_scale() {
    let _turn = crate::one_tree::turn();
    let top = |scale: f64, burial: f64| {
        let mut f = habit(1, 0.0, 0.0);
        (f.supernatural.enabled, f.supernatural.scale) = (true, scale);
        f.canopy.stem_burial = burial;
        let grown = pipeline::build(&f, Request::default()).unwrap();
        let nodes = grown.skeleton.tree.nodes;
        let stem = nodes.iter().filter(|n| n.stem);
        stem.map(|n| n.position.y).fold(f64::MIN, f64::max)
    };
    for scale in [0.5, 1.0, 2.0] {
        let grown = top(scale, 0.0) / top(1.0, 0.0);
        assert!(
            (grown - scale).abs() < 0.01,
            "drawn at {grown}, not {scale}"
        );
        let sunk = top(scale, 0.0) - top(scale, 0.3);
        assert!((sunk - 0.3).abs() < 1e-9, "scale {scale}: {sunk}");
    }
}

/// A frond of one blade, or with no stalk, has no leaflets to lose.
#[test]
fn leaflet_loss_is_dormant_without_grouping() {
    let _turn = crate::one_tree::turn();
    for (count, length) in [(1.0, 0.8), (60.0, 0.0)] {
        let [none, all] = [0.0, 1.0].map(|loss| {
            let mut f = habit(1, 0.0, 0.0);
            let c = &mut f.canopy;
            (c.leaflet_count, c.rachis_length, c.leaflet_loss) = (count, length, loss);
            leaves(&f)
        });
        assert!(!none.is_empty());
        assert!(none == all, "{count} leaflets on {length} m");
    }
}

/// A tree that stands no rosette is not drawn into the soil, nor is its bark
/// measured against how deep one would be.
#[test]
fn stem_burial_is_dormant_without_rosettes() {
    let _turn = crate::one_tree::turn();
    let [none, deep] = [0.0, 2.0].map(|burial| {
        let mut f = habit(1, 0.0, 0.0);
        (f.canopy.rosette_fronds, f.canopy.stem_burial) = (0.0, burial);
        (f.surface.spiral_grain, f.surface.flare_radius) = (1.0, 1.5);
        let request = Request {
            wood: true,
            ..Request::default()
        };
        let grown = pipeline::build(&f, request).unwrap();
        format!("{:?}", grown.outputs.wood.unwrap())
    });
    assert!(none.len() > 1000);
    assert!(none == deep, "the row moved a tree without a rosette");
}

/// A joined leaf is one sheet that every frond of the plant draws, so its
/// stalk neither sags, winds nor twists away from it.
#[test]
fn a_joined_blade_keeps_its_stalk_stiff() {
    let _turn = crate::one_tree::turn();
    let [still, moved] = [(0.0, 0.0), (2.0, 4.0)].map(|(sag, wander)| {
        let mut f = habit(1, sag, wander);
        (f.canopy.pinna_continuation, f.canopy.frond_twist) = (0.0, wander);
        (stalks(&f), leaves(&f))
    });
    assert!(!still.1.is_empty());
    assert!(still == moved, "a joined blade left its sheet");
}
