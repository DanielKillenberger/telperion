//! RTX 3080 stills for `cambial-storage-parenchyma`: one synthetic pachycaul,
//! built in memory from shipped rows, against the same tree with the deposit
//! dormant, through its ages, across `storageFocus` and `storageParenchyma`,
//! and over four seeds. No shipped preset is edited.

use std::path::{Path, PathBuf};
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::{Family, Preset},
};
use telperion_render::{
    render, write_png, Camera, Gpu, Level, Renderer, SceneRow, View, STILL_FORMAT,
};

const DEPOSIT: f64 = 8.0;
const FOCUS: f64 = 0.5;
const AGE: f64 = 60.0;
const SEED: u32 = 42;

/// A low, wide-crowned broadleaf on a smooth grey bole: the beech's bark and
/// leaf on the oak's decurrent form, with the deposit the only row walked.
fn pachycaul(seed: u32, age: f64, deposit: f64, focus: f64) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.traits.form = Preset::OregonWhiteOak.parameters().traits.form;
    f.skeleton.seed = seed;
    f.age = age;
    f.traits.wood.storage_parenchyma = deposit;
    f.traits.wood.storage_focus = focus;
    f
}

/// One camera that holds every mesh of a group whole, so sizes compare.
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
    let dist = (h * 1.34).max(r * 2.95);
    Camera {
        position: Vec3::new(cx + dist * 0.72, min.y + h * 0.48, cz + dist * 0.72),
        target: Vec3::new(cx, min.y + h * 0.48, cz),
        field_of_view: 44.0,
        near: 0.05,
        far: 200.0,
    }
}

/// The collar, the bole and the first scaffolds of `mesh`, from a little above.
fn trunk(mesh: &TreeMesh) -> Camera {
    let h = (mesh.bounds.max.y - mesh.bounds.min.y).max(2.0);
    let target = Vec3::new(0.0, mesh.bounds.min.y + 0.20 * h, 0.0);
    let az = 32.0_f64.to_radians();
    let dir = Vec3::new(az.cos(), 0.16, az.sin()).normalized();
    Camera {
        position: target + dir * (0.62 * h),
        target,
        field_of_view: 40.0,
        near: 0.02,
        far: 120.0,
    }
}

fn still(r: &mut Renderer, dir: &Path, name: &str, view: View, figure: bool, cam: &Camera) {
    r.set_figure(figure);
    r.set_view(view);
    let img = render(r, cam, 1024, 1024).unwrap();
    write_png(&dir.join(format!("{name}.png")), &img).unwrap();
}

fn built(tag: &str, f: &Family) -> TreeMesh {
    let m = mesh::drawn(f).expect("the pachycaul builds");
    eprintln!(
        "[{tag}] runs={} leaves={} height={:.2} m",
        m.curve.runs.len(),
        m.foliage.instances.len(),
        m.bounds.max.y,
    );
    m
}

#[test]
#[ignore = "RTX 3080 GPU visual proof capture for cambial-storage-parenchyma"]
fn capture_cambial_parenchyma_gallery() {
    let dir = PathBuf::from(
        std::env::var_os("PARENCHYMA_GALLERY_DIR")
            .unwrap_or_else(|| "/tmp/telperion-gallery/cambial-storage-parenchyma".into()),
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

    // 1. The dormant tree against the pachycaul, whole and at the trunk.
    let pair = [0.0, DEPOSIT].map(|k| pachycaul(SEED, AGE, k, FOCUS));
    let meshes = [built("baseline", &pair[0]), built("baobab", &pair[1])];
    let whole = hero(&[&meshes[0], &meshes[1]]);
    let close = trunk(&meshes[1]);
    for (tag, f, m) in [
        ("baseline", &pair[0], &meshes[0]),
        ("baobab", &pair[1], &meshes[1]),
    ] {
        let name = |shot: &str| format!("compare_{tag}_{shot}");
        show(
            f,
            m,
            &[
                (&name("whole"), View::Whole, true, &whole),
                (&name("bare"), View::Bare, true, &whole),
                (&name("trunk_bark"), View::Bare, false, &close),
                (&name("trunk_clay"), View::Clay, false, &close),
            ],
        );
    }

    // 2. The pachycaul's own years, in the frame of its sixtieth.
    let old = hero(&[&meshes[1]]);
    for age in [5.0, 15.0, 30.0, 60.0] {
        let f = pachycaul(SEED, age, DEPOSIT, FOCUS);
        let m = built(&format!("age {age}"), &f);
        show(
            &f,
            &m,
            &[
                (&format!("age_{age:02}_whole"), View::Whole, true, &old),
                (&format!("age_{age:02}_bare"), View::Bare, true, &old),
            ],
        );
    }

    // 3. Where the deposit reaches, and how much is deposited.
    for focus in [0.0, 0.5, 1.0] {
        let f = pachycaul(SEED, AGE, DEPOSIT, focus);
        let m = built(&format!("focus {focus}"), &f);
        show(
            &f,
            &m,
            &[(&format!("focus_{focus:.1}_bare"), View::Bare, true, &whole)],
        );
    }
    for deposit in [0.0, 2.5, 6.0, 12.0] {
        let f = pachycaul(SEED, AGE, deposit, FOCUS);
        let m = built(&format!("deposit {deposit}"), &f);
        show(
            &f,
            &m,
            &[(
                &format!("deposit_{deposit:04.1}_bare"),
                View::Bare,
                true,
                &whole,
            )],
        );
    }

    // 4. Four seeds at the one point.
    for seed in [1, 7, 13, 42] {
        let f = pachycaul(seed, AGE, DEPOSIT, FOCUS);
        let m = built(&format!("seed {seed}"), &f);
        show(
            &f,
            &m,
            &[(&format!("seed_{seed:02}_bare"), View::Bare, true, &whole)],
        );
    }
}
