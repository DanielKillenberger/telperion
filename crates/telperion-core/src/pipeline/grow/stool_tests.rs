use super::{
    arena::FLAG_STOOL,
    engine::{grow_closed_loop, GrowthSession},
    traits::ModelConstants,
};
use crate::{
    pipeline::{build_on_ground, Request},
    presets::{Family, Preset},
    wind::WindSolver,
};

fn shrub(spread: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = 7;
    f.age = 15.;
    let form = &mut f.traits.form;
    form.height_scale = 9.;
    form.shoot_max_m = 0.55;
    form.apical_control = 0.34;
    form.branch_readiness = 3.2;
    form.sympodial_abort = 0.25;
    form.neighbour_closeness = 0.0;
    form.lateral_planarity = 0.15;
    form.basitony = 1.;
    form.basal_stool_spread = spread;
    f
}

#[test]
fn renewal_uses_the_same_keys_and_bears_its_own_load() {
    let mut base = 0.;
    for w in [0., 0.1, 0.25, 0.5, 0.75, 1.] {
        let f = shrub(w);
        f.validate().unwrap();
        let t = f.traits.to_traits();
        let mc = ModelConstants::default();
        let direct = grow_closed_loop(&t, &mc, 7, 15);
        let mut live = GrowthSession::begin(t, mc, 7);
        for year in 1..=15 {
            live.try_grow_to(year).unwrap();
        }
        let annual = live.into_grown();
        assert_eq!(direct.sagged.bases, annual.sagged.bases);
        assert_eq!(direct.sagged.tips, annual.sagged.tips);
        assert!(direct.alive && direct.max_eps_flow < 1e-9 && direct.max_eps_stock < 1e-9);
        let segs = &direct.arena.segs;
        let births: Vec<_> = segs
            .iter()
            .enumerate()
            .filter(|(_, s)| s.alive() && s.flags & FLAG_STOOL != 0)
            .collect();
        eprintln!(
            "spread {w}, leader area {}, births {:?}",
            segs[0].section,
            births
                .iter()
                .map(|(i, s)| (s.birth_year, direct.sagged.bases[*i], s.section))
                .collect::<Vec<_>>()
        );
        if w == 0. {
            base = segs[0].section;
            assert!(births.is_empty());
            continue;
        }
        assert!(!births.is_empty());
        if w == 1. {
            assert!(births.iter().all(|(_, s)| s.parent == 0));
            assert!(births.first().unwrap().1.birth_year < births.last().unwrap().1.birth_year);
            assert!(segs[0].section < base);
            for (i, s) in births {
                assert_eq!(s.bearer_share(&t), 0.);
                let [x, y, z] = direct.sagged.bases[i];
                assert!(x.hypot(y) > 0.08 && z.abs() < 1e-6);
            }
        }
    }
}

#[test]
fn collars_keep_their_pivots_on_local_ground() {
    for slope in [0., 0.12] {
        let ground = |x: f64, z: f64| slope * (x - z);
        let built = build_on_ground(&shrub(1.), Request::mesh(), &ground).unwrap();
        let tree = &built.skeleton.tree;
        let wood = built.outputs.wood.unwrap();
        let curve = built.outputs.curve.unwrap();
        assert!(curve.runs[0].trunk);
        let packed = curve.as_packed();
        let mut wind = WindSolver::default();
        wind.set_tree(
            &curve,
            built.outputs.motion_rig,
            curve.bounds().unwrap(),
            None,
            None,
        );
        for _ in 0..90 {
            wind.advance(1. / 60., 1., 0.3, 0.5);
        }
        let mut motions = Vec::new();
        for (_, foot) in &tree.basal_feet {
            assert!((foot.y - ground(foot.x, foot.z)).abs() < 1e-6);
            let (i, run) = curve
                .runs
                .iter()
                .enumerate()
                .find(|(_, run)| curve.run_points(run)[0].centre.distance(*foot) < 1e-6)
                .expect("cane run");
            assert!(run.independent_stem());
            // End caps contain the axis centre even on downhill wood.
            assert!(wood
                .chunks
                .iter()
                .any(|c| c.positions.chunks_exact(3).any(|p| {
                    let v = crate::math::Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64);
                    v.distance(*foot) < 0.001
                })));
            assert!(packed.run_points(run)[0].centre.distance(*foot) < 0.001);
            let limb = wind.run_to_limb()[i];
            let p = [foot.x as f32, foot.y as f32, foot.z as f32];
            let moved = wind.deform(limb, p).unwrap().0;
            assert!((0..3).all(|k| (p[k] - moved[k]).abs() < 0.0005));
            motions.push(wind.poses()[limb as usize].bend);
        }
        assert!(motions.windows(2).any(|pair| pair[0] != pair[1]));
    }
}

#[test]
fn local_grade_preserves_old_wood_bud_sites() {
    let mut f = shrub(1.);
    f.bloom.old_wood_flowering = 1.;
    let sites = |slope: f64| {
        let built = build_on_ground(&f, Request::mesh(), &|x, z| slope * (x - z)).unwrap();
        built
            .skeleton
            .tree
            .wood_blooms
            .iter()
            .map(|bud| bud.bloom.node)
            .collect::<Vec<_>>()
    };
    let level = sites(0.);
    assert!(!level.is_empty());
    assert_eq!(sites(0.6), level);
}

#[test]
fn pruning_starts_each_cane_at_its_drawn_foot() {
    let family = shrub(1.);
    let built = build_on_ground(&family, Request::mesh(), &|_, _| 0.).unwrap();
    let mut session = crate::mesh::GrowthSession::begin(family).unwrap();
    session.grow_to(15.).unwrap();
    let pick = session.pick_snapshot().unwrap();
    for (_, foot) in &built.skeleton.tree.basal_feet {
        assert!(pick
            .pieces()
            .iter()
            .any(|p| p.a == [foot.x, foot.y, foot.z]));
    }
}

#[test]
fn dormant_crown_never_queries_ground_even_with_aerial_roots() {
    let mut family = shrub(0.);
    family.traits.roots.adventitious_rooting = 0.1;
    build_on_ground(&family, Request::mesh(), &|_, _| {
        panic!("dormant ground callback")
    })
    .unwrap();
}

#[test]
fn aerial_contacts_follow_the_same_grade_transfer_as_canes() {
    let mut family = shrub(0.25);
    family.traits.roots.adventitious_rooting = 1.;
    family.traits.roots.aerial_persistence = 1.;
    let grade = |x: f64, z: f64| 0.12 * (x - z);
    let built = build_on_ground(&family, Request::mesh(), &grade).unwrap();
    let mut contacts = 0;
    for root in &built.skeleton.tree.roots {
        if root.bearer.is_none() {
            continue;
        }
        // At quarter spread the support smoothstep reaches half height.
        let above = |p: &crate::tree::RootSample| {
            let q = p.position;
            q.y - 0.5 * grade(q.x, q.z)
        };
        if above(root.samples.last().unwrap()) < -0.001 {
            assert!(root.samples.iter().any(|p| above(p).abs() < 0.001));
            contacts += 1;
        }
    }
    assert!(contacts > 0);
}
