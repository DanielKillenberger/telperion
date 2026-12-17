//! RTX 3080 1024x1024 visual proof gallery for `umbellate-crown-release` (`/traits/form/crownArrest`, wire 401):
//! 1. Continuous `crownArrest` walk (`0.00, 0.12, 0.25, 0.50, 0.62, 0.75, 1.00`) on African Umbrella Acacia (seed 1):
//!    whole + bare at shared camera scale.
//! 2. Multi-seed proof (`seeds 1, 7, 13, 42`) for:
//!    - Madagascar Baobab (*Adansonia grandidieri*): whole + bare + summit-junction close-up
//!    - African Umbrella Acacia (*Vachellia tortilis*): whole + bare
//!    - Italian Stone Pine (*Pinus pinea*): whole + bare
//!    - Cedar of Lebanon (*Cedrus libani*): whole + bare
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

fn madagascar_baobab(seed: u32, crown_arrest: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.traits.form = Preset::OregonWhiteOak.parameters().traits.form;
    f.skeleton.seed = seed;
    f.age = 100.0;
    f.traits.wood.rho_dry = 350.0;
    f.traits.wood.rho_green = 720.0;
    f.traits.wood.sapwood_rings_lo = 18.0;
    f.traits.wood.sapwood_rings_hi = 26.0;
    f.traits.wood.p_max = 0.62;
    f.traits.wood.storage_parenchyma = 11.5;
    f.traits.wood.storage_focus = 0.90;
    f.traits.form.height_scale = 80.0;
    f.traits.form.shoot_max_m = 1.15;
    f.traits.form.apical_control = 0.62;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.apical_relax_height_m = 13.5;
    f.traits.form.crown_arrest = crown_arrest;
    f.traits.form.branch_readiness = 2.4;
    f.traits.form.pa_step_branch = 0.18;
    f.traits.form.phyllotaxis_rad = 2.399_963_23;
    f.traits.form.insertion_rad = 0.72;
    f.traits.form.lateral_angle_target = 0.55;
    f.traits.form.lateral_pitch_hi = 0.06;
    f.traits.form.tropism = 0.85;
    f.traits.form.tropism_hi = 0.30;
    f.traits.form.sympodial_abort = 0.05;
    f.traits.form.sympodial_order_decay = 0.55;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.lateral_planarity = 0.25;
    f.traits.form.crown_clear_frac = 0.68;
    f.traits.form.crown_clear_strength = 12.0;
    // Smooth warm reddish-grey Madagascar baobab bark (in-memory only).
    f.material.bark_red = 0.22;
    f.material.bark_green = 0.15;
    f.material.bark_blue = 0.12;
    f.material.furrow_strength = 0.0;
    f.material.bark_roughness = 0.88;
    f.material.leaf_front_red = 0.055;
    f.material.leaf_front_green = 0.105;
    f.material.leaf_front_blue = 0.028;
    f
}

fn umbrella_acacia(seed: u32, crown_arrest: f64) -> Family {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.skeleton.seed = seed;
    f.age = 55.0;
    f.traits.form.height_scale = 20.0;
    f.traits.form.shoot_max_m = 0.72;
    f.traits.form.apical_control = 0.66;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.apical_relax_height_m = 5.5;
    f.traits.form.crown_arrest = crown_arrest;
    f.traits.form.branch_readiness = 2.5;
    f.traits.form.pa_step_branch = 0.18;
    f.traits.form.insertion_rad = 0.65;
    f.traits.form.lateral_angle_target = 0.78;
    f.traits.form.lateral_pitch_hi = 0.02;
    f.traits.form.tropism = 0.58;
    f.traits.form.tropism_hi = 0.25;
    f.traits.form.sympodial_abort = 0.28;
    f.traits.form.sympodial_order_decay = 0.45;
    f.traits.form.whorl_strength = 0.0;
    f.traits.form.lateral_planarity = 0.60;
    f.traits.form.crown_clear_frac = 0.52;
    f.traits.form.crown_clear_strength = 12.0;
    f.traits.form.twig_plagiotropy = 0.85;
    // Fine savanna olive-green foliage and dark fissured acacia bark (in-memory only).
    f.element.lobe_count = 0;
    f.element.lobe_depth = 0.0;
    f.element.length = 0.055;
    f.element.width = 0.016;
    f.material.bark_red = 0.095;
    f.material.bark_green = 0.082;
    f.material.bark_blue = 0.070;
    f.material.leaf_front_red = 0.068;
    f.material.leaf_front_green = 0.105;
    f.material.leaf_front_blue = 0.032;
    f
}

fn italian_stone_pine(seed: u32, crown_arrest: f64) -> Family {
    let mut f = Preset::ScotsPine.parameters();
    f.skeleton.seed = seed;
    f.age = 75.0;
    f.traits.form.height_scale = 45.0;
    f.traits.form.shoot_max_m = 0.92;
    f.traits.form.apical_control = 0.68;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.apical_relax_height_m = 9.0;
    f.traits.form.crown_arrest = crown_arrest;
    f.traits.form.branch_readiness = 2.6;
    f.traits.form.pa_step_branch = 0.18;
    f.traits.form.insertion_rad = 0.68;
    f.traits.form.lateral_angle_target = 0.72;
    f.traits.form.lateral_pitch_hi = 0.08;
    f.traits.form.tropism = 0.55;
    f.traits.form.tropism_hi = 0.30;
    f.traits.form.sympodial_abort = 0.18;
    f.traits.form.sympodial_order_decay = 0.45;
    f.traits.form.whorl_strength = 0.35;
    f.traits.form.lateral_planarity = 0.50;
    f.traits.form.crown_clear_frac = 0.68;
    f.traits.form.crown_clear_strength = 12.0;
    f
}

fn cedar_of_lebanon(seed: u32, crown_arrest: f64) -> Family {
    let mut f = Preset::ScotsPine.parameters();
    f.skeleton.seed = seed;
    f.age = 70.0;
    f.traits.form.height_scale = 50.0;
    f.traits.form.shoot_max_m = 0.95;
    f.traits.form.apical_control = 0.74;
    f.traits.form.apical_relax = 0.0;
    f.traits.form.apical_relax_height_m = 10.5;
    f.traits.form.crown_arrest = crown_arrest;
    f.traits.form.branch_readiness = 2.5;
    f.traits.form.pa_step_branch = 0.17;
    f.traits.form.insertion_rad = 1.25;
    f.traits.form.lateral_angle_target = 0.04;
    f.traits.form.lateral_pitch_hi = -0.04;
    f.traits.form.tropism = 0.85;
    f.traits.form.tropism_hi = 0.35;
    f.traits.form.sympodial_abort = 0.06;
    f.traits.form.sympodial_order_decay = 0.50;
    f.traits.form.whorl_strength = 0.55;
    f.traits.form.lateral_planarity = 0.85;
    f.traits.form.crown_clear_frac = 0.16;
    f.traits.form.crown_clear_strength = 2.0;
    f.traits.form.twig_plagiotropy = 0.85;
    // Deep blue-green cedar needles and dark grey plated cedar bark (in-memory only).
    f.material.bark_red = 0.11;
    f.material.bark_green = 0.105;
    f.material.bark_blue = 0.10;
    f.material.leaf_front_red = 0.032;
    f.material.leaf_front_green = 0.068;
    f.material.leaf_front_blue = 0.042;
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
    let dist = (h * 1.64).max(r * 3.35);
    Camera {
        position: Vec3::new(cx + dist * 0.72, min.y + h * 0.51, cz + dist * 0.72),
        target: Vec3::new(cx, min.y + h * 0.51, cz),
        field_of_view: 44.0,
        near: 0.05,
        far: 240.0,
    }
}

/// Close-up camera centered on the Baobab trunk summit-to-candelabra junction.
fn summit_macro(mesh: &TreeMesh) -> Camera {
    let h = (mesh.bounds.max.y - mesh.bounds.min.y).max(2.0);
    let target = Vec3::new(0.0, mesh.bounds.min.y + 0.76 * h, 0.0);
    let az = 38.0_f64.to_radians();
    let dir = Vec3::new(az.cos(), 0.08, az.sin()).normalized();
    Camera {
        position: target + dir * (0.54 * h),
        target,
        field_of_view: 38.0,
        near: 0.05,
        far: 120.0,
    }
}

fn still(r: &mut Renderer, dir: &Path, name: &str, view: View, figure: bool, cam: &Camera) {
    r.set_figure(figure);
    r.set_view(view);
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
    let m = mesh::drawn(f).expect("umbellate specimen builds");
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
#[ignore = "RTX 3080 GPU visual proof capture for umbellate-crown-release"]
fn capture_umbellate_crown_release_gallery() {
    let dir = PathBuf::from(
        std::env::var_os("UMBELLATE_GALLERY_DIR")
            .unwrap_or_else(|| "/tmp/telperion-gallery/umbellate-crown-release".into()),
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

    // 1. Continuous crownArrest walk on African Umbrella Acacia (seed 1).
    let walk_vals = [0.00, 0.12, 0.25, 0.50, 0.62, 0.75, 1.00];
    let walk_fams: Vec<Family> = walk_vals.iter().map(|&c| umbrella_acacia(1, c)).collect();
    let walk_meshes: Vec<TreeMesh> = walk_vals
        .iter()
        .zip(&walk_fams)
        .map(|(c, f)| built(&format!("acacia_walk_{c:.2}"), f))
        .collect();
    let walk_refs: Vec<&TreeMesh> = walk_meshes.iter().collect();
    let walk_hero = hero(&walk_refs);
    for ((&c, f), m) in walk_vals.iter().zip(&walk_fams).zip(&walk_meshes) {
        let slug = format!("walk_acacia_{:03}", (c * 100.0).round() as u32);
        show(
            f,
            m,
            &[
                (&format!("{slug}_whole"), View::Whole, true, &walk_hero),
                (&format!("{slug}_bare"), View::Bare, true, &walk_hero),
            ],
        );
    }

    // 2. Madagascar Baobab (4 seeds, whole + bare + summit close-up).
    let seeds = [1u32, 7, 13, 42];
    let bao_fams: Vec<Family> = seeds.iter().map(|&s| madagascar_baobab(s, 0.92)).collect();
    let bao_meshes: Vec<TreeMesh> = seeds
        .iter()
        .zip(&bao_fams)
        .map(|(s, f)| built(&format!("baobab_seed{s:02}"), f))
        .collect();
    let bao_refs: Vec<&TreeMesh> = bao_meshes.iter().collect();
    let bao_hero = hero(&bao_refs);
    for ((&s, f), m) in seeds.iter().zip(&bao_fams).zip(&bao_meshes) {
        let slug = format!("baobab_seed{s:02}");
        let summit_cam = summit_macro(m);
        show(
            f,
            m,
            &[
                (&format!("{slug}_whole"), View::Whole, true, &bao_hero),
                (&format!("{slug}_bare"), View::Bare, true, &bao_hero),
                (&format!("{slug}_summit"), View::Bare, false, &summit_cam),
            ],
        );
    }

    // 3. Umbrella Acacia, Italian Stone Pine, and Cedar of Lebanon (4 seeds each, whole + bare).
    let groups: [(&str, fn(u32) -> Family); 3] = [
        ("umbrella_acacia", |s| umbrella_acacia(s, 0.96)),
        ("stone_pine", |s| italian_stone_pine(s, 0.85)),
        ("cedar_lebanon", |s| cedar_of_lebanon(s, 0.90)),
    ];
    for (label, builder) in groups {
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
                ],
            );
        }
    }
}

#[path = "umbellate_crown_release_gallery/shoulders.rs"]
mod shoulders;

#[path = "umbellate_crown_release_gallery/fillets.rs"]
mod fillets;
#[path = "common/olive.rs"]
mod olive;

#[path = "umbellate_crown_release_gallery/knuckles.rs"]
mod knuckles;

#[path = "umbellate_crown_release_gallery/burls.rs"]
mod burls;
