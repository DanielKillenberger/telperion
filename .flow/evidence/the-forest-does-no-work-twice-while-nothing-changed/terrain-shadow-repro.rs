//! A tree darkens a flat terrain as it darkens the plain ground.
use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{
    Camera, ForestRenderer, Gpu, SceneRow, TerrainMesh, TreePlacement, FIELD_OF_VIEW, STILL_FORMAT,
};

#[test]
fn a_tree_darkens_a_terrain_as_it_does_the_plain_ground() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut family = Preset::EuropeanBeech.parameters();
    family.age = 20.0;
    let tree = mesh::drawn(&family).unwrap();
    let e = 80.0;
    let meadow = TerrainMesh {
        positions: vec![[-e, 0.0, -e], [e, 0.0, -e], [-e, 0.0, e], [e, 0.0, e]],
        normals: vec![[0.0, 1.0, 0.0]; 4],
        meta: vec![[0.0, 1.0, 0.0, 0.0]; 4],
        indices: vec![0, 2, 1, 1, 2, 3],
    };
    let picture = |height: f64, terrain: bool, planted: bool| {
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        forest.set_scene(SceneRow {
            sun_azimuth: 53.0,
            sun_elevation: 25.0,
            wind_strength: 0.0,
            ..Default::default()
        });
        if terrain {
            forest.set_terrain(Some(&meadow)).unwrap();
        }
        if planted {
            forest
                .add_tree(&tree, &family, TreePlacement::default())
                .unwrap();
        }
        let camera = Camera {
            position: Vec3::new(0.0, height, 0.1),
            target: Vec3::default(),
            field_of_view: FIELD_OF_VIEW,
            near: 0.3,
            far: 500.0,
        };
        forest.render(&camera, 320, 180).unwrap()
    };
    let luma = |p: &[u8]| i32::from(p[0]) * 3 + i32::from(p[1]) * 6 + i32::from(p[2]);
    // How much planting the tree darkens each pixel.
    let darkened = |terrain: bool| -> Vec<i32> {
        let (with, bare) = (picture(40.0, terrain, true), picture(40.0, terrain, false));
        let both = bare.rgba.chunks(4).zip(with.rgba.chunks(4));
        both.map(|(bare, with)| luma(bare) - luma(with)).collect()
    };
    let (plain, terrain) = (darkened(false), darkened(true));
    // The shadow as the plain ground shows it, clear of the crown itself.
    let clear = |i: &usize| (i % 320).abs_diff(160).max((i / 320).abs_diff(90)) > 25;
    let (shadow, lit): (Vec<usize>, Vec<usize>) = (0..plain.len())
        .filter(clear)
        .partition(|&i| plain[i] > 200);
    let mean = |of: &[i32], at: &[usize]| at.iter().map(|&i| of[i]).sum::<i32>() / at.len() as i32;
    let depth = |of: &[i32]| (mean(of, &shadow), mean(of, &lit));
    eprintln!(
        "darkened in the shadow and beside it: plain ground {:?}, terrain {:?}",
        depth(&plain),
        depth(&terrain)
    );
    let (inside, beside) = depth(&terrain);
    assert!(shadow.len() > 300 && inside > beside + 100);
}
