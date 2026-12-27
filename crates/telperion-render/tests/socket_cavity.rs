//! A joined fork needs contact shade even when its bark relief is disabled.
mod common;
#[allow(dead_code)]
#[path = "common/trunk.rs"]
mod trunk;
use telperion_core::{material::MaterialParams, math::Vec3, mesh, presets::Preset, surface::Curve};
use telperion_render::{render, Camera, Level, Renderer, SceneRow, View, STILL_FORMAT};

/// Looks down into the socket where the lowest stout limb leaves the trunk,
/// from beside it: whichever tree it is, the picture's middle is the crotch.
fn at_the_fork(curve: &Curve) -> Camera {
    let (height, azimuth) = trunk::fork(curve).expect("a stout limb");
    let (centre, stem) = trunk::trunk_at(curve, height);
    let trunk = curve.runs.iter().position(|r| r.trunk).unwrap() as u32;
    let mut limbs = curve.runs.iter().filter(|r| !r.root && r.parent == trunk);
    let limb = limbs.find(|r| curve.run_points(r)[0].centre.y == height);
    let radius = curve.run_points(limb.unwrap())[2].radius;
    let (sin, cos) = azimuth.to_radians().sin_cos();
    let (rise, level) = 40_f64.to_radians().sin_cos();
    let target = centre + Vec3::new(sin * stem, radius, cos * stem);
    Camera {
        position: target + Vec3::new(cos * level, rise, -sin * level) * (14.0 * radius),
        target,
        field_of_view: 38.0,
        near: 0.01,
        far: 1000.0,
    }
}

/// The light of the socket in the middle of a 512 pixel picture.
fn socket(rgba: &[u8]) -> f64 {
    let pixels = (206..306).flat_map(|y| (206..306).map(move |x| (y * 512 + x) * 4));
    let light = |i: usize| {
        let weighed = [(0, 0.2126), (1, 0.7152), (2, 0.0722)];
        weighed.map(|(c, weight)| f64::from(rgba[i + c]) * weight)
    };
    pixels.flat_map(light).sum()
}

/// The sockets of eight oaks taken together: how deep one is, and whether the
/// sun finds it, is chance. A fixed place and crop held one oak's only, and
/// missed it when that oak grew otherwise.
#[test]
fn a_fork_socket_occludes_sun_and_sky_without_relief() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_view(View::Bare);
    // A zero-relief row separates geometric contact from the existing fissure
    // cavity.
    let off = MaterialParams::default();
    let shaded = MaterialParams {
        cavity_strength: 0.8,
        ..off
    };
    let sky = SceneRow {
        sun_red: 0.0,
        sun_green: 0.0,
        sun_blue: 0.0,
        ..Default::default()
    };
    let mut sums = [
        ("sky", sky, 0.0, 0.0),
        ("sun", SceneRow::default(), 0.0, 0.0),
    ];
    for seed in 1..=8 {
        let mut family = Preset::OregonWhiteOak.parameters();
        family.skeleton.seed = seed;
        let tree = mesh::drawn(&family).unwrap();
        renderer.submit_at(&tree, Level::Chosen).unwrap();
        let camera = at_the_fork(&tree.curve);
        for (name, scene, before, after) in &mut sums {
            renderer.set_scene(*scene);
            let mut draw = |material| {
                renderer.set_material(material);
                render(&mut renderer, &camera, 512, 512).unwrap().rgba
            };
            let (plain, dark) = (draw(off), draw(shaded));
            // Held to the byte on the oak it always was: on one card a view of
            // another's differs in a byte or two by one, now and then.
            if seed == 7 {
                assert_eq!(dark, draw(shaded), "oak {seed}: the same view changed");
            }
            let (plain, dark) = (socket(&plain), socket(&dark));
            eprintln!("oak {seed} {name}: {:.3} of its light", dark / plain);
            *before += plain;
            *after += dark;
        }
    }
    for (name, _, before, after) in sums {
        let left = after / before;
        eprintln!("sockets {name}: {left:.3} of their light");
        assert!(left < 0.98, "sockets {name}: {left:.3} of their light");
    }
}
