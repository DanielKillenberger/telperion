//! Surface shading alone must not move a wood silhouette.
mod common;
use common::surface;
use telperion_core::{
    material::MaterialParams, math::Vec3, mesh, presets::Preset, surface::SurfaceMesh,
};
use telperion_render::{render, Camera, Renderer, View, STILL_FORMAT};

fn hash(mesh: &SurfaceMesh) -> u64 {
    // The chunks laid end to end: the hash the flat wood had.
    let mesh = mesh.flattened();
    mesh.positions
        .iter()
        .chain(&mesh.normals)
        .chain(&mesh.coords)
        .flat_map(|v| v.to_le_bytes())
        .chain(mesh.indices.iter().flat_map(|v| v.to_le_bytes()))
        .fold(14695981039346656037, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(1099511628211)
        })
}

#[test]
fn relief_moves_the_light_while_every_wood_mesh_byte_holds() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = common::ordinary();
    family.skeleton.growth.max_nodes = Some(400);
    // Ridge scale also enables the stem's geometric furrows. Hold those
    // at zero so this pair isolates the baked relief and roughness.
    family.material.furrow_strength = 0.0;
    family.material.mature_furrow_strength = 0.0;
    let plain_material = family.material;
    let off = mesh::build(&family).unwrap();
    family.material = MaterialParams {
        ridge_scale: 0.02,
        plate_scale: 0.12,
        roughness_detail: 0.3,
        ..family.material
    };
    let on = mesh::build(&family).unwrap();
    println!(
        "R1 wood hash: off={}, on={}",
        hash(surface(&off)),
        hash(surface(&on))
    );
    assert_eq!(
        hash(surface(&off)),
        hash(surface(&on)),
        "R1 wood mesh bytes"
    );
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&off).unwrap();
    renderer.set_material(plain_material);
    renderer.set_view(View::Bare);
    let camera = Camera {
        position: Vec3::new(0.5, 0.6, 0.8),
        target: Vec3::new(0.0, 0.6, 0.0),
        field_of_view: 38.0,
        near: 0.01,
        far: 100.0,
    };
    let plain = render(&mut renderer, &camera, 160, 160).unwrap();
    renderer.set_material(family.material);
    let relief = render(&mut renderer, &camera, 160, 160).unwrap();
    let changed = plain
        .rgba
        .iter()
        .zip(&relief.rgba)
        .filter(|(a, b)| a != b)
        .count();
    assert!(changed > 100, "bark terms changed only {changed} channels");
}

#[test]
fn curve_points_are_refused_before_upload_when_only_their_binding_limit_is_exceeded() {
    let mut family = common::ordinary();
    family.skeleton.growth.max_nodes = Some(20);
    let mut tree = mesh::build(&family).unwrap();
    tree.foliage.instances.leaves.clear();
    // The points are bound in two slices: a binding under half their bytes
    // cannot hold them, though every buffer fits the device.
    let points = (tree.curve.points.len() * 32) as u64;
    let limits = wgpu::Limits {
        max_storage_buffer_binding_size: points / 2 - 4,
        ..Default::default()
    };
    let error =
        telperion_render::fits(&limits, &tree).expect_err("the points passed the binding limit");
    assert!(error.to_string().contains("wood points"), "{error}");
}

#[test]
fn bark_relief_is_visible_beyond_the_macro_view() {
    let Some(gpu) = common::gpu() else { return };
    let changes = bark_contrast(gpu, Preset::OregonWhiteOak, [3.0, 8.0, 18.0], |m| {
        m.ridge_scale = 0.0
    });
    eprintln!("Bark RGB change at 3, 8 and 18 m: {changes:?}");
    assert!(changes.iter().all(|&delta| delta > 4.0));
}

#[test]
fn smooth_grain_survives_the_walk_back_from_a_trunk() {
    let Some(gpu) = common::gpu() else { return };
    let changes = bark_contrast(gpu, Preset::EuropeanBeech, [2.5, 7.0, 18.0], |m| {
        m.bark_grain_strength = 0.0
    });
    eprintln!("Grain RGB change at 2.5, 7 and 18 m: {changes:?}");
    // A resolved grain must contribute more than one quantization step
    // even in the few pixels left across the trunk at the far pose.
    assert!(changes.iter().all(|&delta| delta > 1.0));
}

fn bark_contrast(
    gpu: telperion_render::Gpu,
    preset: Preset,
    distances: [f64; 3],
    disable: impl Fn(&mut MaterialParams),
) -> Vec<f64> {
    let mut family = preset.parameters();
    family.skeleton.seed = 7;
    let tree = mesh::build(&family).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_view(View::Bare);
    // Hold mesh, pigment and camera fixed. Disable the separate analytic
    // plates and view walk so only the filtered atlas can supply contrast.
    let material = MaterialParams {
        plate_cell_scale: 0.0,
        plate_identity: 0.0,
        depth_strength: 0.0,
        ..family.material
    };
    let mut changes = Vec::new();
    let mut control = material;
    disable(&mut control);
    for distance in distances {
        let camera = Camera {
            position: Vec3::new(distance, 1.6, 0.0),
            target: Vec3::new(0.0, 1.6, 0.0),
            field_of_view: 38.0,
            near: 0.01,
            far: 100.0,
        };
        let [flat, relief] = [control, material].map(|row| {
            renderer.set_material(row);
            render(&mut renderer, &camera, 960, 960).unwrap();
            render(&mut renderer, &camera, 960, 960).unwrap()
        });
        // Centre on the same 16 cm by 1 m patch of the lower trunk.
        let pixels = 480.0 / (distance * 19_f64.to_radians().tan());
        let w = (0.08 * pixels) as usize;
        let h = (0.50 * pixels) as usize;
        let mut sum = 0_u64;
        for y in 480 - h..480 + h {
            for x in 480 - w..480 + w {
                let i = 4 * (960 * y + x);
                for c in i..i + 3 {
                    sum += u64::from(flat.rgba[c].abs_diff(relief.rgba[c]));
                }
            }
        }
        changes.push(sum as f64 / (12 * w * h) as f64);
    }
    changes
}

#[test]
fn young_furrows_are_dormant_without_ridges_and_on_fully_mature_wood() {
    let Some(gpu) = common::gpu() else { return };
    let family = Preset::OregonWhiteOak.parameters();
    let tree = mesh::build(&family).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_view(View::Bare);
    let camera = Camera {
        position: Vec3::new(1.1, 1.6, 0.0),
        target: Vec3::new(0.0, 1.6, 0.0),
        field_of_view: 30.0,
        near: 0.01,
        far: 100.0,
    };
    let mut trunk = |ridge_scale, mature_radius, furrow_strength| {
        renderer.set_material(MaterialParams {
            ridge_scale,
            mature_radius,
            mature_span: 0.02,
            mature_furrow_strength: 1.0,
            furrow_strength,
            roughness_detail: 0.4,
            ..family.material
        });
        let image = render(&mut renderer, &camera, 320, 320).unwrap();
        image
            .rgba
            .chunks_exact(320 * 4)
            .skip(120)
            .take(80)
            .flat_map(|row| &row[140 * 4..180 * 4])
            .copied()
            .collect::<Vec<_>>()
    };
    assert!(trunk(0.032, 0.0, 0.1) != trunk(0.032, 0.0, 1.0));
    assert!(trunk(0.0, 0.0, 0.1) == trunk(0.0, 0.0, 1.0));
    assert!(trunk(0.032, 0.03, 0.1) == trunk(0.032, 0.03, 1.0));
}
