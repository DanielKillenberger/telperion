//! RTX 3080 1024x1024 visual proof gallery for `basitony-multistem` (`/traits/form/basitony`, wire 475):
//! 1. Continuous `basitony` walk (`0.00, 0.25, 0.50, 0.75, 1.00`) on River Birch (seed 1):
//!    bare + whole + close-up collar macro.
//! 2. Multi-seed proof (`seeds 1, 7, 13, 42`) for:
//!    - River Birch (tall slender multi-stem birch clump: bare + whole + collar macro)
//!    - Common Hazel (ground-level coppice shrub-tree: bare + whole + collar macro)
//!    - Mediterranean Olive (gnarled low multi-stem olive with cambial storage: bare + whole + collar macro)
//! Zero edits to shipped `.values` presets.

use std::path::{Path, PathBuf};
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::{Family, Preset},
};
use telperion_render::{
    render, write_png, Camera, Gpu, Level, Renderer, SceneRow, View, STILL_FORMAT,
};

fn river_birch(seed: u32, basitony: f64) -> Family {
    let mut f = Preset::SilverBirch.parameters();
    f.skeleton.seed = seed;
    f.age = 40.0;
    f.traits.form.basitony = basitony;
    f
}

fn common_hazel(seed: u32, basitony: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = seed;
    f.age = 25.0;
    f.traits.form.height_scale = 9.0;
    f.traits.form.shoot_max_m = 0.55;
    f.traits.form.apical_control = 0.34;
    f.traits.form.branch_readiness = 3.2;
    f.traits.form.sympodial_abort = 0.25;
    f.traits.form.neighbour_closeness = 0.0;
    f.traits.form.lateral_planarity = 0.15;
    f.traits.form.basitony = basitony;
    f
}

#[path = "common/olive.rs"]
mod olive;
use olive::mediterranean_olive;

/// Shared hero camera framing every mesh in a group at identical scale.
fn hero(meshes: &[&TreeMesh]) -> Camera {
    let (mut min, mut max) = (meshes[0].bounds.min, meshes[0].bounds.max);
    for m in meshes {
        min = Vec3::new(
            min.x.min(m.bounds.min.x),
            min.y.min(m.bounds.min.y),
            min.z.min(m.bounds.min.z),
        );
        max = Vec3::new(
            max.x.max(m.bounds.max.x),
            max.y.max(m.bounds.max.y),
            max.z.max(m.bounds.max.z),
        );
    }
    let h = (max.y - min.y).max(2.0);
    let r = (0.5 * (max.x - min.x)).max(0.5 * (max.z - min.z)).max(1.2);
    let (cx, cz) = (0.5 * (min.x + max.x), 0.5 * (min.z + max.z));
    let dist = (h * 1.32).max(r * 2.85);
    Camera {
        position: Vec3::new(cx + dist * 0.72, min.y + h * 0.48, cz + dist * 0.72),
        target: Vec3::new(cx, min.y + h * 0.48, cz),
        field_of_view: 44.0,
        near: 0.05,
        far: 200.0,
    }
}

/// Close-up macro camera centered on the root collar and basal stem emergence zone.
fn collar_macro(span_m: f64, target_y: f64) -> Camera {
    let target = Vec3::new(0.0, target_y, 0.0);
    let az = 36.0_f64.to_radians();
    let dir = Vec3::new(az.cos(), 0.22, az.sin()).normalized();
    Camera {
        position: target + dir * span_m,
        target,
        field_of_view: 38.0,
        near: 0.02,
        far: 80.0,
    }
}

fn still(r: &mut Renderer, dir: &Path, name: &str, view: View, figure: bool, cam: &Camera) {
    r.set_figure(figure);
    r.set_view(view);
    // Settle adaptive GPU curve feedback across camera jumps (hero -> collar macro)
    // so late curve runs (surface roots) are never dropped by first-frame overrun.
    let mut img = render(r, cam, 1024, 1024).unwrap();
    for _ in 0..3 {
        let settled = r
            .curve_report()
            .is_none_or(|rep| rep.overrun == 0 && rep.scale <= 1.0);
        if settled {
            break;
        }
        img = render(r, cam, 1024, 1024).unwrap();
    }
    if let Some(rep) = r.curve_report() {
        assert!(
            rep.overrun == 0 && rep.scale <= 1.0,
            "{name}: curve feedback did not settle (overrun={}, scale={})",
            rep.overrun,
            rep.scale
        );
    }
    write_png(&dir.join(format!("{name}.png")), &img).unwrap();
}

fn built(tag: &str, f: &Family) -> TreeMesh {
    let m = mesh::drawn(f).expect("basitony specimen builds");
    let width = (m.bounds.max.x - m.bounds.min.x).max(m.bounds.max.z - m.bounds.min.z);
    eprintln!(
        "[{tag}] runs={} leaves={} H={:.2}m W={:.2}m",
        m.curve.runs.len(),
        m.foliage.instances.len(),
        m.bounds.max.y,
        width,
    );
    m
}

#[test]
#[ignore = "RTX 3080 GPU visual proof capture for basitony-multistem"]
fn capture_basitony_multistem_gallery() {
    let dir = PathBuf::from(
        std::env::var_os("BASITONY_GALLERY_DIR")
            .unwrap_or_else(|| "/tmp/telperion-gallery/basitony-multistem".into()),
    );
    std::fs::create_dir_all(&dir).unwrap();
    let gpu = pollster::block_on(Gpu::request(None)).expect("hardware WebGPU required");
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    r.set_scene(SceneRow {
        sun_azimuth: 42.0,
        sun_elevation: 32.0,
        ..SceneRow::default()
    });
    let mut show = |f: &Family, m: &TreeMesh, shots: &[(&str, View, bool, &Camera)]| {
        r.submit_at(m, Level::Chosen).unwrap();
        r.set_family(f);
        for (name, view, figure, cam) in shots {
            still(&mut r, &dir, name, *view, *figure, cam);
        }
    };

    // 1. Continuous basitony walk on River Birch (seed 1): 0.00, 0.25, 0.50, 0.75, 1.00.
    let walk_vals = [0.00, 0.25, 0.50, 0.75, 1.00];
    let walk_fams: Vec<Family> = walk_vals.iter().map(|&b| river_birch(1, b)).collect();
    let walk_meshes: Vec<TreeMesh> = walk_vals
        .iter()
        .zip(&walk_fams)
        .map(|(b, f)| built(&format!("birch_walk_{b:.2}"), f))
        .collect();
    let walk_refs: Vec<&TreeMesh> = walk_meshes.iter().collect();
    let walk_hero = hero(&walk_refs);
    let birch_collar = collar_macro(3.8, 0.75);
    for ((&b, f), m) in walk_vals.iter().zip(&walk_fams).zip(&walk_meshes) {
        let slug = format!("walk_birch_{:03}", (b * 100.0).round() as u32);
        show(
            f,
            m,
            &[
                (&format!("{slug}_whole"), View::Whole, true, &walk_hero),
                (&format!("{slug}_bare"), View::Bare, true, &walk_hero),
                (&format!("{slug}_collar"), View::Bare, false, &birch_collar),
            ],
        );
    }

    // 2. Multi-seed proof (seeds 1, 7, 13, 42) for River Birch, Common Hazel, and Mediterranean Olive.
    let seeds = [1u32, 7, 13, 42];
    let groups: [(&str, fn(u32) -> Family, Camera); 3] = [
        (
            "river_birch",
            |s| river_birch(s, 0.80),
            collar_macro(3.8, 0.75),
        ),
        (
            "common_hazel",
            |s| common_hazel(s, 0.95),
            collar_macro(2.4, 0.45),
        ),
        (
            "med_olive",
            |s| mediterranean_olive(s, 0.70),
            collar_macro(3.2, 0.55),
        ),
    ];

    for (label, builder, collar_cam) in groups {
        let fams: Vec<Family> = seeds.iter().map(|&s| builder(s)).collect();
        let meshes: Vec<TreeMesh> = seeds
            .iter()
            .zip(&fams)
            .map(|(s, f)| built(&format!("{label}_seed{s:02}"), f))
            .collect();
        let refs: Vec<&TreeMesh> = meshes.iter().collect();
        let cam_hero = hero(&refs);
        for ((&s, f), m) in seeds.iter().zip(&fams).zip(&meshes) {
            let slug = format!("{label}_seed{s:02}");
            show(
                f,
                m,
                &[
                    (&format!("{slug}_whole"), View::Whole, true, &cam_hero),
                    (&format!("{slug}_bare"), View::Bare, true, &cam_hero),
                    (&format!("{slug}_collar"), View::Bare, false, &collar_cam),
                ],
            );
        }
    }
}

#[test]
#[ignore = "RTX 3080 shrub gallery. Set STOOL_GALLERY_DIR to a scratch directory"]
fn capture_spreading_stools() {
    let dir = PathBuf::from(std::env::var_os("STOOL_GALLERY_DIR").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    eprintln!("adapter {}", gpu.adapter.name);
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    for (name, json) in [
        ("hazel", include_str!("common/stool/hazel.json")),
        ("rosemary", include_str!("common/stool/rosemary.json")),
        (
            "rhododendron",
            include_str!("common/stool/rhododendron.json"),
        ),
    ] {
        let mut f = telperion_core::params::overlay(
            &Preset::EuropeanBeech.parameters(),
            &serde_json::from_str(json).unwrap(),
        )
        .unwrap();
        for seed in [1, 7, 13, 42] {
            if seed > 7 && name != "rosemary" {
                continue;
            }
            f.skeleton.seed = seed;
            for spread in [0., 0.1, 0.25, 0.5, 0.75, 1.] {
                if spread < 1. && (seed != 7 || name != "hazel") {
                    continue;
                }
                f.traits.form.basal_stool_spread = spread;
                let tag = format!("{name}-{seed}-{spread:.2}");
                let m = built(&tag, &f);
                r.submit_at(&m, Level::Chosen).unwrap();
                r.set_family(&f);
                let len = f.traits.form.shoot_max_m;
                still(
                    &mut r,
                    &dir,
                    &format!("{tag}-collar"),
                    View::Bare,
                    false,
                    &collar_macro(len * 3.6, len * 0.6),
                );
                still(
                    &mut r,
                    &dir,
                    &format!("{tag}-whole"),
                    View::Whole,
                    false,
                    &hero(&[&m]),
                );
            }
        }
    }
}

#[test]
#[ignore = "RTX 3080 streamed shrub proof. Set STOOL_GALLERY_DIR"]
fn capture_streaming_shrub() {
    use telperion_render::{ForestRenderer, TreePlacement};
    let dir = PathBuf::from(std::env::var_os("STOOL_GALLERY_DIR").unwrap());
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let mut f = telperion_core::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("common/stool/hazel.json")).unwrap(),
    )
    .unwrap();
    f.skeleton.seed = 7;
    let coarse = mesh::drawn_with_detail(
        &f,
        mesh::Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.30,
        },
    )
    .unwrap();
    let full = mesh::drawn(&f).unwrap();
    let id = forest
        .add_tree_streaming(&coarse, &f, TreePlacement::new(Vec3::ZERO, 0.))
        .unwrap();
    let camera = hero(&[&full]);
    let mid = forest.render(&camera, 1024, 1024).unwrap();
    write_png(&dir.join("forest-mid.png"), &mid).unwrap();
    forest
        .submit_hero_mesh(id, std::sync::Arc::new(full))
        .unwrap();
    forest.set_scene(SceneRow {
        wind_strength: 0.6,
        ..Default::default()
    });
    for i in 1..=32 {
        forest.set_wind_time(i as f32 / 30.);
        let still = forest.render(&camera, 1024, 1024).unwrap();
        assert!(forest.frame_error().is_none());
        if i == 32 {
            assert_eq!(forest.last_stats().hero_trees, 1);
            write_png(&dir.join("forest-hero.png"), &still).unwrap();
        }
    }
}

#[test]
#[ignore = "RTX 3080 subshrub studies. Set STOOL_GALLERY_DIR"]
fn capture_subshrubs() {
    let dir = PathBuf::from(std::env::var_os("STOOL_GALLERY_DIR").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    eprintln!("adapter {}", gpu.adapter.name);
    let mut r = Renderer::new(gpu, STILL_FORMAT);
    let study = telperion_core::params::overlay(
        &Preset::EuropeanBeech.parameters(),
        &serde_json::from_str(include_str!("common/stool/rosemary.json")).unwrap(),
    )
    .unwrap();
    // Habit studies on the same physiology. Compare the two rosemary
    // settings with identical seed, shoot scale and collar camera. Whole views fit each crown.
    for (name, height, shoot, release, lean, lift, leaf) in [
        ("control", 1.2, 0.24, 0., 0., 3., 0.032),
        ("rosemary", 1.2, 0.24, 1., 1., 3., 0.032),
        ("lavender", 0.65, 0.14, 0.95, 0.85, 4.5, 0.024),
        ("heather", 0.35, 0.09, 0.9, 0.8, 3.5, 0.009),
        ("juniper", 0.55, 0.20, 0.7, 1., 1.2, 0.012),
    ] {
        let mut f = study.clone();
        f.age = 7.;
        let t = &mut f.traits.form;
        t.height_scale = height;
        t.shoot_max_m = shoot;
        t.basal_bud_release = release;
        t.basal_decumbency = lean;
        t.tropism = lift;
        t.secondary_growth = 0.08;
        t.wander_rad_per_m = 3.;
        t.primary_radius_m = 0.0012;
        t.fine_shoot_leaf_m2 = 0.003;
        t.fine_shoot_len_m = shoot * 0.22;
        t.twig_droop_lo = 0.04;
        t.twig_droop_hi = 0.10;
        t.twig_reach_m = shoot * 0.9;
        f.element.length = leaf;
        for seed in [1, 7] {
            f.skeleton.seed = seed;
            let tag = format!("{name}-{seed}");
            let m = built(&tag, &f);
            r.submit_at(&m, Level::Chosen).unwrap();
            r.set_family(&f);
            let mut collar = collar_macro(shoot * 7., shoot * 0.85);
            collar.field_of_view = 24.;
            still(
                &mut r,
                &dir,
                &format!("{tag}-bare"),
                View::Bare,
                false,
                &collar,
            );
            let centre = (m.bounds.min + m.bounds.max) * 0.5;
            let span = m.bounds.max - m.bounds.min;
            let width = span.x.max(span.z).max(span.y);
            let mut cam = hero(&[&m]);
            cam.position = centre + Vec3::new(1.14, 0.24, 1.14) * width;
            cam.target = centre;
            still(
                &mut r,
                &dir,
                &format!("{tag}-whole"),
                View::Whole,
                false,
                &cam,
            );
            // The mature outer twigs obscure the collar. Show the same
            // seed at year three with only structural wood resolved.
            let mut young = f.clone();
            young.age = 3.;
            let first = mesh::drawn_with_detail(
                &young,
                telperion_core::pipeline::Detail {
                    min_wood_radius: 0.003,
                    foliage_prefix: 1.,
                },
            )
            .unwrap();
            r.submit_at(&first, Level::Chosen).unwrap();
            r.set_family(&young);
            still(
                &mut r,
                &dir,
                &format!("{tag}-collar"),
                View::Bare,
                false,
                &collar,
            );
        }
    }
}
