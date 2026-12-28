//! Rosemary stress study. Both renderers see the same grown curve.
use telperion_core::{
    math::Vec3,
    mesh,
    params::overlay,
    presets::{Family, Preset},
};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, Gpu, Level, Renderer, TreePlacement, STILL_FORMAT,
};

fn rosemary() -> Family {
    let recipe = serde_json::from_str(include_str!("common/stool/rosemary.json")).unwrap();
    let mut f = overlay(&Preset::EuropeanBeech.parameters(), &recipe).unwrap();
    f.skeleton.seed = 7;
    f.element.margin_roll = -0.95;
    f.material.leaf_back_pubescence = 0.88;
    f
}

/// A tip thins only where leaves hide it, which is chance: 7 of 12 of these
/// shrubs have one. The rest is asked of every one.
#[test]
fn evergreen_renewal() {
    let mut tapered = 0;
    for seed in 1..=12 {
        let mut f = rosemary();
        f.skeleton.seed = seed;
        tapered += thinned_tips(&f);
    }
    assert!(tapered > 0);
}

/// How many shoot tips of `f` end thin once it renews its leaves.
fn thinned_tips(f: &Family) -> usize {
    let old = mesh::drawn(f).unwrap();
    let inst = &old.foliage.instances;
    let lowest = inst
        .leaves
        .iter()
        .map(|&l| inst.reference.position(l).y)
        .fold(f64::INFINITY, f64::min);
    eprintln!("{} sprays, lowest seat {lowest:.5} m", inst.len());
    let new = overlay(
        f,
        &serde_json::json!({"canopy":{"apicalTuft":1.0,"basalShedding":0.35}}),
    )
    .unwrap();
    let m = mesh::drawn(&new).unwrap();
    let now = &m.foliage.instances;
    assert!(now.len() > 0 && now.len() < inst.len());
    assert!(now
        .leaves
        .iter()
        .all(|&l| now.reference.position(l).y > lowest + 0.02));
    assert_eq!(m.curve.runs.len(), old.curve.runs.len());
    let ends = old.curve.runs.iter().zip(old.curve.shoot_links());
    ends.filter(|(_, link)| link >> 31 != 0)
        .filter(|(run, _)| {
            let tip = old.curve.run_points(run).last().unwrap();
            let mut tips = m
                .curve
                .runs
                .iter()
                .map(|r| m.curve.run_points(r).last().unwrap());
            let after = tips.find(|p| p.centre == tip.centre).unwrap();
            after.radius < 0.1 * tip.radius
        })
        .count()
}

#[test]
#[ignore = "Set EVERGREEN_DIR for RTX close-ups"]
fn gallery() {
    let dir = std::path::PathBuf::from(std::env::var_os("EVERGREEN_DIR").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let mut f = rosemary();
    if std::env::var_os("SINGLE_BLADES").is_some() {
        // Same single-blade study as leaf_felt::shoot_view.
        f.traits.form.rosette_leaf_cap = 0.001;
        f.canopy.shoot_radius = 0.001;
        f.canopy.size_variation = 0.14;
        f.canopy.scatter = 18.;
        f.canopy.size = 0.8;
        f.material.shoot_red = 0.28;
        f.material.shoot_green = 0.18;
        f.material.shoot_blue = 0.10;
        f.traits.form.twig_plagiotropy = 0.5;
        f.material.leaf_front_red = 0.009;
        f.material.leaf_front_green = 0.049;
        f.material.leaf_front_blue = 0.016;
        f.age = 5.;
        f.element.length = 0.019;
        f.traits.form.fine_shoot_leaf_m2 = 0.006;
        f.traits.form.fine_shoot_len_m = 0.072;
        f.element.width = 0.0036;
    }
    let old = mesh::drawn(&f).unwrap();
    let tip = old
        .curve
        .runs
        .iter()
        .zip(old.curve.shoot_links())
        .filter(|(_, link)| link >> 31 != 0)
        .map(|(run, _)| old.curve.run_points(run).last().unwrap().centre)
        .max_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap();
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    let mut hero = Renderer::new(gpu.clone(), STILL_FORMAT);
    hero.set_figure(false);
    for (label, share) in [("base", 0.), ("half", 0.5), ("full", 1.)] {
        if share != 0. && std::env::var_os("BASE_ONLY").is_some() {
            break;
        }
        let f = if share == 0. {
            f.clone()
        } else {
            overlay(
                &f,
                &serde_json::json!({"canopy":{"apicalTuft":share,"basalShedding":share*0.35}}),
            )
            .unwrap()
        };
        let m = mesh::drawn(&f).unwrap();
        hero.submit_at(&m, Level::Chosen).unwrap();
        hero.set_family(&f);
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        let id = forest
            .add_tree_streaming(&m, &f, TreePlacement::new(Vec3::ZERO, 0.))
            .unwrap();
        forest.submit_hero_mesh(id, std::sync::Arc::new(m)).unwrap();
        for (view, target, dist) in [
            ("tip", tip - Vec3::new(0., 0.027, 0.), 0.16),
            ("base", Vec3::new(0., 0.12, 0.), 0.52),
        ] {
            let cam = Camera {
                position: target + Vec3::new(0.6, 0.12, 0.8) * dist,
                target,
                field_of_view: 38.,
                near: 0.005,
                far: 20.,
            };
            for _ in 0..4 {
                render(&mut hero, &cam, 1024, 1024).unwrap();
                forest.render(&cam, 1024, 1024).unwrap();
            }
            let a = render(&mut hero, &cam, 1024, 1024).unwrap();
            let b = forest.render(&cam, 1024, 1024).unwrap();
            assert_eq!(forest.last_stats().hero_trees, 1);
            assert!(forest.frame_error().is_none());
            for (engine, img) in [("hero", a), ("forest", b)] {
                write_png(&dir.join(format!("{view}-{engine}-{label}.png")), &img).unwrap();
            }
        }
    }
}

#[test]
fn basal_gradient_preserves_upper_spray_streams() {
    let mut f = rosemary();
    let old = mesh::drawn(&f).unwrap();
    let leaves = &old.foliage.instances;
    let height = old
        .curve
        .points
        .iter()
        .map(|p| p.centre.y)
        .fold(0., f64::max);
    let upper = |l: &telperion_core::foliage::Leaf| leaves.reference.position(*l).y > 0.5 * height;
    // Prefix ordering uses a stride coprime with the remaining count.
    // Compare every packed transform including multiplicity, in canonical order.
    let upper_sprays = |sprays: &telperion_core::foliage::Instances| {
        let mut top: Vec<_> = sprays.leaves.iter().copied().filter(upper).collect();
        top.sort_unstable();
        top
    };
    let top = upper_sprays(leaves);
    assert!(!top.is_empty());
    let mut previous = leaves.len();
    for share in [0.15, 0.25, 0.35] {
        f.canopy.basal_shedding = share;
        let m = mesh::drawn(&f).unwrap();
        let kept = &m.foliage.instances;
        assert!(kept.len() < previous);
        previous = kept.len();
        assert_eq!(kept.reference, leaves.reference);
        assert_eq!(upper_sprays(kept), top);
        assert_eq!(m.curve, old.curve);
        eprintln!("zone {share} height {height} kept {previous}");
    }
}
