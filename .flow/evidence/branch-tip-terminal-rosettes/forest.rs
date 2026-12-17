// Run as a temporary render example from this evidence directory.
use std::sync::Arc;
use telperion_core::{math::Vec3, mesh, params};
use telperion_render::*;
fn main() {
    let gpu = pollster::block_on(Gpu::request(None)).unwrap();
    println!("{}", gpu.adapter.name);
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_tier_policy(TierPolicy {
        hero_ramp: 0.25,
        hero_ramp_rate: 0.1,
        ..TierPolicy::default()
    });
    let cases: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string("probes.json").unwrap()).unwrap();
    let mut families = Vec::new();
    for (i, id) in ["4", "4a", "4z", "12z", "12", "12a", "5z", "5"]
        .iter()
        .enumerate()
    {
        let row = &cases[*id];
        let mut value = params::metadata(&params::by_identity(row[0].as_str().unwrap()).unwrap());
        for (k, x) in row[1].as_object().unwrap() {
            *value.pointer_mut(k).unwrap() = x.clone();
        }
        let mut f = params::parse(&value).unwrap();
        f.canopy.size_variation = 0.;
        for share in [0., 0.25, 0.5, 0.75, 1.] {
            f.canopy.branch_rosette = share;
            let built = mesh::drawn(&f).unwrap();
            let a = &built.foliage.instances;
            let mut bins = [0; 4];
            let stride = (f.canopy.rosette_fronds + f.canopy.skirt_fronds) as usize;
            // Output is interleaved in prefix order. Each case uses one blade
            // per frond and equal living and dead scale, with no variation.
            for &leaf in &a.leaves {
                let max = a.reference.scale(leaf);
                bins[if max < 0.1 {
                    0
                } else if max < 0.5 {
                    1
                } else if max < 0.9 {
                    2
                } else {
                    3
                }] += 1;
            }
            for bin in &mut bins {
                assert_eq!(*bin % stride, 0);
                *bin /= stride;
            }
            println!("{id} {share} {} {bins:?}", a.len());
        }
        f.canopy.size_variation = value["canopy"]["sizeVariation"].as_f64().unwrap();
        let coarse = mesh::drawn_with_detail(
            &f,
            mesh::Detail {
                min_wood_radius: 0.012,
                foliage_prefix: 0.4,
            },
        )
        .unwrap();
        let placement = TreePlacement::new(Vec3::new((i as f64 - 3.) * 6., 0., 0.), 0.);
        assert_eq!(
            forest.add_tree_streaming(&coarse, &f, placement).unwrap(),
            i
        );
        families.push(f);
    }
    let mut supplied = 0;
    let mut promoted = 0;
    for z in [
        80., 43., 23., 17., 13., 10., 9., 8., 8., 8., 8., 8., 8., 8., 8., 8., 8., 8., 20., 80.,
    ] {
        let cam = Camera {
            position: Vec3::new(0., 5., z),
            target: Vec3::new(0., 4., 0.),
            field_of_view: 55.,
            near: 0.1,
            far: 200.,
        };
        let image = forest.render(&cam, 1024, 1024).unwrap();
        assert!(image.has_subject());
        let stats = forest.last_stats();
        println!(
            "z={z} hero={} mid={} far={} visible leaves={}",
            stats.hero_trees, stats.mid_trees, stats.far_trees, stats.foliage_instances
        );
        promoted += stats.hero_trees;
        if z == 17. || z == 8. {
            write_png(std::path::Path::new(&format!("raw/forest-{z}.png")), &image).unwrap();
        }
        for i in forest.wanted_heroes(&cam, (1024, 1024)) {
            let m = mesh::drawn(&families[i]).unwrap();
            forest.submit_hero_mesh(i, Arc::new(m)).unwrap();
            supplied += 1;
        }
    }
    assert!(supplied > 0 && promoted > 0);
}
