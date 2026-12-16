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
    f.traits.form.crown_clear_frac = 0.0;
    f.traits.form.lateral_planarity = 0.15;
    f.traits.form.basitony = basitony;
    f
}

fn mediterranean_olive(seed: u32, basitony: f64) -> Family {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.skeleton.seed = seed;
    f.age = 45.0;
    f.traits.form.height_scale = 10.0;
    f.traits.form.shoot_max_m = 0.45;
    f.traits.form.apical_control = 0.32;
    f.traits.form.sympodial_abort = 0.42;
    f.traits.form.sympodial_order_decay = 0.45;
    f.traits.form.crown_clear_frac = 0.05;
    f.traits.form.crown_clear_strength = 0.0;
    f.traits.form.wander_rad_per_m = 0.42;
    f.traits.form.wander_hi = 1.05;
    f.traits.wood.storage_parenchyma = 1.2;
    f.traits.wood.storage_focus = 0.35;
    f.traits.form.basitony = basitony;
    // Small lanceolate sage-olive foliage for clear visual differentiation (in-memory only).
    f.element.lobe_count = 0;
    f.element.lobe_depth = 0.0;
    f.element.length = 0.065;
    f.element.width = 0.018;
    f.material.leaf_front_red = 0.095;
    f.material.leaf_front_green = 0.135;
    f.material.leaf_front_blue = 0.075;
    f.material.leaf_back_red = 0.24;
    f.material.leaf_back_green = 0.27;
    f.material.leaf_back_blue = 0.21;
    f
}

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
