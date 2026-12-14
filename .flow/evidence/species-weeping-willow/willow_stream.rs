use std::path::Path;
use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{write_png, Camera, ForestRenderer, Gpu, TreePlacement, STILL_FORMAT};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gpu = pollster::block_on(Gpu::request(None))?;
    println!("{}", gpu.adapter.name);
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for (i, seed) in [1, 42, 7].into_iter().enumerate() {
        let mut family = Preset::WeepingWillow.parameters();
        family.skeleton.seed = seed;
        let tree = mesh::drawn(&family)?;
        let p = TreePlacement::new(Vec3::new(11.0 * (i as f64 - 1.0), 0., 0.), -1.67);
        let id = forest.add_tree_streaming(&tree, &family, p)?;
        println!(
            "tree {id} seed {seed}, {} shoots",
            tree.foliage.instances.len()
        );
    }
    let camera = Camera {
        position: Vec3::new(0., 4., 31.),
        target: Vec3::new(0., 4., 0.),
        field_of_view: 45.,
        near: 0.5,
        far: 600.,
    };
    let frame = forest.render(&camera, 1280, 520)?;
    write_png(
        Path::new(".flow/evidence/species-weeping-willow/raw/forest.png"),
        &frame,
    )?;
    Ok(())
}
