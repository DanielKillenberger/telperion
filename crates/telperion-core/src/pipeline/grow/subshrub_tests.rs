use super::{
    arena::FLAG_STOOL,
    engine::{grow_closed_loop, GrowthSession},
    traits::ModelConstants,
};
use crate::presets::{Family, Preset};

fn rosemary() -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = 7;
    f.age = 8.;
    let t = &mut f.traits.form;
    t.height_scale = 2.;
    t.shoot_max_m = 0.24;
    t.basitony = 1.;
    t.basal_stool_spread = 1.;
    t.secondary_growth = 0.08;
    t.wander_rad_per_m = 3.;
    t.apical_control = 0.26;
    t.tropism = 3.;
    t.branch_readiness = 3.2;
    t.neighbour_closeness = 0.0;
    t.primary_radius_m = 0.0025;
    t.fine_shoot_len_m = 0.042;
    t.fine_shoot_leaf_m2 = 0.012;
    t.opposite_branching = 1.;
    t.basal_bud_release = 1.;
    t.basal_decumbency = 1.;
    f
}

#[test]
fn short_hydraulic_scale() {
    let mut f = rosemary();
    f.traits.form.height_scale = 0.25;
    f.validate().unwrap();
}

#[test]
fn short_establishment() {
    let f = rosemary();
    let tree = grow_closed_loop(&f.traits.to_traits(), &ModelConstants::default(), 7, 1);
    let stems: Vec<_> = tree
        .arena
        .segs
        .iter()
        .filter(|s| s.birth_year == 0 || s.flags & FLAG_STOOL != 0)
        .map(|s| s.tip[2])
        .collect();
    assert!(
        stems.len() >= 2 && stems.iter().all(|&z| z <= 0.05),
        "{stems:?}"
    );
}

#[test]
fn development_across_short_scales() {
    let mut f = rosemary();
    let mc = ModelConstants::default();
    for height in [0.25, 0.25_f64.next_up(), 0.5, 1.5, 2_f64.next_down(), 2.] {
        f.traits.form.height_scale = height;
        for seed in [1, 7, 13, 42] {
            let t = f.traits.to_traits();
            let mut live = GrowthSession::begin(t, mc, seed);
            assert!((0.25..=2.).contains(&live.traits().height_scale));
            for y in 1..=8 {
                live.try_grow_to(y).unwrap();
                for s in &live.arena().segs {
                    let g = live.traits().hydraulic_g(s.tip_v3()[2], s.path_len, &mc);
                    assert!(g > 0. && g <= 1.);
                    assert!(s.section.is_finite() && s.sapwood.is_finite());
                }
            }
            let tree = live.into_grown();
            assert!(tree.sagged.tips.iter().flatten().all(|v| v.is_finite()));
            assert!(
                tree.c_res.is_finite() && tree.max_eps_flow < 1e-9 && tree.max_eps_stock < 1e-9
            );
            assert_eq!(
                tree.sagged.tips,
                grow_closed_loop(&t, &mc, seed, 8).sagged.tips
            );
        }
    }
    f.traits.form.height_scale = 0.25_f64.next_down();
    assert!(f.validate().is_err());
}

#[test]
fn first_extension_releases_low_laterals_and_turns_upward() {
    for seed in [1, 7, 13, 42] {
        let mut f = rosemary();
        f.traits.form.height_scale = 1.2;
        // Isolate basal release from inherited crown maturation.
        f.traits.form.pa_step_branch = 0.245;
        f.traits.form.sympodial_abort = 0.14;
        f.traits.form.bud_stock_per_m = 45.;
        f.traits.form.insertion_rad = 0.64;
        f.traits.form.insertion_pa_slope = 0.22;
        f.traits.form.crown_arrest = 0.;
        f.traits.form.apical_relax = 0.;
        f.traits.form.sympodial_order_decay = 0.;
        f.traits.form.pa_aging_rate = 0.0045;
        f.traits.form.twig_droop_lo = 0.1;
        f.traits.form.twig_droop_hi = 0.28;
        f.traits.form.shoot_orthotropy = 0.;
        let traits = f.traits.to_traits();
        let mut tree = GrowthSession::begin(traits, ModelConstants::default(), seed);
        let mut low_renewals = 0;
        let mut primary = None;
        // Each cane in the year its first extension grew, before any lateral is shed.
        for year in 1..=8 {
            tree.grow_to(u32::from(year));
            let segs = &tree.arena().segs;
            for (i, cane) in segs
                .iter()
                .enumerate()
                .filter(|(i, s)| *i == 0 || s.flags & FLAG_STOOL != 0)
            {
                let Some((j, extension)) = segs.iter().enumerate().find(|(_, s)| {
                    s.parent as usize == i && s.order == cane.order && s.birth_year == year
                }) else {
                    continue;
                };
                let low = segs
                    .iter()
                    .filter(|s| {
                        s.parent as usize == j
                            && s.order > cane.order
                            && s.birth_year == extension.birth_year
                            && s.flags & FLAG_STOOL == 0
                    })
                    .map(|s| s.base[2])
                    .reduce(f32::min);
                if i == 0 {
                    primary = low;
                    assert!(extension.heading[2] > cane.heading[2]);
                } else if low.is_some_and(|z| (0.0..=0.08).contains(&z)) {
                    low_renewals += 1;
                }
                eprintln!(
                    "seed {seed} yr {} start {:.3} next {:.3} low {low:?}",
                    cane.birth_year, cane.heading[2], extension.heading[2]
                );
            }
        }
        assert!(
            primary.is_some_and(|z| (0.0..=0.05).contains(&z)),
            "{seed} {primary:?}"
        );
        assert!(low_renewals >= 2, "seed {seed}");
    }
}

#[cfg(feature = "geometry")]
#[test]
fn ground_clearance() {
    use crate::pipeline::{build_on_ground, Request};
    let mut f = rosemary();
    f.traits.form.height_scale = 1.2;
    for seed in [1, 7, 13, 42] {
        f.skeleton.seed = seed;
        for slope in [0., 0.12] {
            let ground = |x: f64, z: f64| slope * (x - z);
            let built = build_on_ground(&f, Request::mesh(), &ground).unwrap();
            let tree = &built.skeleton.tree;
            assert!(!tree.basal_feet.is_empty());
            for (_, foot) in &tree.basal_feet {
                assert_eq!(foot.y, ground(foot.x, foot.z));
            }
            for n in tree
                .nodes
                .iter()
                .filter(|n| n.stem || tree.basal_reiters.contains(&n.branch))
            {
                let p = n.position;
                assert!(p.y >= ground(p.x, p.z), "seed {seed} slope {slope} {p:?}");
            }
        }
    }
}

#[test]
fn short_shoots_can_spread_below_tree_clearance() {
    use super::twig_steer::{level_off, level_radius, CLEARANCE};
    let mut f = rosemary();
    let side = [1., 0., 0.];
    let origin = [0., 0., 0.06];
    for (height, rise) in [(0.35, 0.), (2., 1.)] {
        f.traits.form.height_scale = height;
        let clearance = CLEARANCE * f.traits.to_traits().clearance_scale();
        let d = level_off(origin, side, side, 0.04, level_radius(0.04), clearance);
        assert_eq!(d[2], rise);
    }
}

#[test]
fn partial_renewal_uses_an_upright_insertion_frame() {
    let mut f = rosemary();
    f.traits.form.basitony = 0.4;
    f.traits.form.basal_stool_spread = 0.5;
    f.traits.form.insertion_rad = 1.2;
    let t = f.traits.to_traits();
    let mut births = 0;
    for seed in 1..=32 {
        let tree = grow_closed_loop(&t, &ModelConstants::default(), seed, 3);
        for s in tree.arena.segs.iter().filter(|s| s.flags & FLAG_STOOL != 0) {
            births += 1;
            assert!(s.tip[2] > 0.);
        }
    }
    assert!(births > 0);
}

#[test]
fn basal_release_only_applies_at_the_start_of_reiteration() {
    let t = rosemary().traits.to_traits();
    let tree = grow_closed_loop(&t, &ModelConstants::default(), 7, 2);
    let mut regrowth = tree.arena.segs[0];
    // A cut axis can retain order zero through both renewal and continuation.
    regrowth.parent = 0;
    assert_eq!(regrowth.early_release(&[0.], 1., &t), 1.);
    assert_eq!(regrowth.early_release(&[1.], 1., &t), 0.);
}

#[cfg(feature = "geometry")]
#[test]
fn combined_rosemary_canes() {
    use crate::pipeline::{build_on_ground, Request};
    let mut f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    // Of seeds 1 to 24, 20 stand as tall as the last line asks; these are three.
    for seed in [4, 7, 10] {
        f.skeleton.seed = seed;
        let traits = f.traits.to_traits();
        let mc = ModelConstants::default();
        let grown = grow_closed_loop(&traits, &mc, seed.into(), f.age as u32);
        let mut fork = f32::INFINITY;
        for s in &grown.arena.segs {
            let g = traits.hydraulic_g(s.tip_v3()[2], s.path_len, &mc);
            assert!(g.is_finite() && g > 0. && s.section.is_finite() && s.sapwood.is_finite());
            if s.order > 0 && s.flags & FLAG_STOOL == 0 {
                fork = fork.min(s.base[2]);
            }
        }
        let built = build_on_ground(&f, Request::mesh(), &|_, _| 0.).unwrap();
        let t = &built.skeleton.tree;
        let mut height = 0f64;
        let mut thin = 0;
        for n in &t.nodes {
            assert!(n.position.length().is_finite() && n.radius.is_finite());
            height = height.max(n.position.y);
            // A lateral socket must not run back down its parent, though a thin
            // shoot may hang. Ignore sub-radius offsets inside a joint.
            if let Some(parent) = n.parent {
                let from = &t.nodes[parent as usize];
                let bearer = from
                    .parent
                    .map(|g| from.position - t.nodes[g as usize].position);
                if let (Some(way), true) = (bearer, n.kind != crate::tree::NodeKind::Twig) {
                    let back = (from.position - n.position).dot(way.normalized());
                    assert!(
                        back <= n.radius,
                        "seed {seed} runs {back} m back from {parent}"
                    );
                }
            }
            if n.stem || t.basal_reiters.contains(&n.branch) {
                assert!(n.position.y >= 0.);
                if n.position.y < 0.1 && (0.004..=0.015).contains(&(n.radius * 2.)) {
                    thin += 1;
                }
            }
        }
        eprintln!(
            "seed {seed} height {height} fork {fork} feet {} thin {thin}",
            t.basal_feet.len()
        );
        assert!(!t.basal_feet.is_empty() && thin > 0);
        assert!((0.0..=0.05).contains(&fork));
    }
    // Before the crown stood among neighbours 21 of 24 were of this height, the
    // worst off by 1.98; that rate leaves fewer than 18 one time in forty.
    let bush = |seed: u32| {
        let mut f = f.clone();
        f.skeleton.seed = seed;
        let built = build_on_ground(&f, Request::mesh(), &|_, _| 0.).unwrap();
        let nodes = built.skeleton.tree.nodes.iter();
        let height = nodes.map(|n| n.position.y).fold(0., f64::max);
        (height - 1.075).abs() / 0.125
    };
    let bushes = crate::over_seeds::over_seeds("a rosemary of 0.95 to 1.2 m", 24, 1., bush);
    bushes.holds(18, 4.);
}

#[test]
#[cfg(feature = "geometry")]
fn young_stems_take_over_from_lateral_twigs() {
    use crate::{
        pipeline::{skeleton, GrowInput},
        tree::NodeKind,
    };
    let mut f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    f.skeleton.seed = 1;
    f.bloom.flowering = 1.;
    let measure = |f: &mut Family, share| {
        f.canopy.cauline_stem_share = share;
        let tree = skeleton(GrowInput::of(&f).unwrap()).unwrap().tree;
        let branch = |i: u32| tree.nodes[i as usize].branch;
        assert!(tree
            .blooms
            .windows(2)
            .all(|pair| branch(pair[0].node) < branch(pair[1].node)));
        let mut direct = 0.;
        let mut lateral = 0.;
        for sp in tree
            .carried
            .as_ref()
            .unwrap()
            .bearers
            .iter()
            .flat_map(|b| &b.spans)
        {
            let [a, b] = sp.endpoints(&tree);
            let len = a.distance(b);
            assert!(sp.weight > 0. && len > 0.);
            if tree.nodes[sp.node as usize].kind == NodeKind::Twig {
                lateral += len * sp.weight;
            } else {
                direct += len * sp.weight;
            }
        }
        (direct, lateral)
    };
    let counts = [0., 1e-9, 0.5, 1.].map(|share| measure(&mut f, share));
    eprintln!("weighted metres {counts:?}");
    assert_eq!(counts[0].0, 0.);
    assert!((counts[1].1 - counts[0].1).abs() < 1e-4);
    assert!(counts[2].0 > 0. && (counts[2].0 * 2. - counts[3].0).abs() < 1e-6);
    assert!(counts[0].1 > counts[2].1 && counts[2].1 > counts[3].1);

    // Even prolific forks recede with their pair at each removal boundary.
    f.traits.form.twig_fork_prob = 1.;
    for edge in [0.5, 1.] {
        let before = measure(&mut f, edge - 1e-7);
        let after = measure(&mut f, edge);
        assert!((before.1 - after.1).abs() < 1e-3);
    }
}

#[test]
fn orthotropy_lifts_lateral_canes() {
    let mut f = crate::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("../../../tests/rosemary.json")).unwrap(),
    )
    .unwrap();
    let rise = [0., 0.5, 1.].map(|strength| {
        f.traits.form.shoot_orthotropy = strength;
        let traits = f.traits.to_traits();
        let grown = grow_closed_loop(&traits, &ModelConstants::default(), 1, f.age as u32);
        let mut upright = 0.;
        let mut length = 0.;
        for s in &grown.arena.segs {
            if s.alive() && s.order > 0 && s.terminal_alive() {
                let dz = s.tip_v3()[2] - s.base[2] as f64;
                if dz > 75_f64.to_radians().sin() * s.length {
                    upright += s.length;
                }
                length += s.length;
            }
        }
        upright / length
    });
    eprintln!("upright terminal length fraction {rise:?}");
    assert!(rise[0] < rise[1] && rise[1] < rise[2]);
}

#[test]
fn stem_share_checked_before_structure_growth() {
    use crate::pipeline::{build, Request};
    let mut f = rosemary();
    for share in [-0.1, 1.1, f64::NAN] {
        f.canopy.cauline_stem_share = share;
        assert!(matches!(
            build(
                &f,
                Request {
                    structure: true,
                    ..Default::default()
                }
            ),
            Err(crate::Error::InvalidInput("cauline stem share"))
        ));
    }
}
