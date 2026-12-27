//! `barkMoss` sets how much moss the bark carries, by degree: none at 0, the
//! cover every bark was drawn with at 0.5, and never less as the value rises.
#[path = "common/bole.rs"]
mod bole;
mod common;

use bole::vertical_trunk;
use telperion_core::{material::MaterialParams, math::Vec3, Family};
use telperion_render::{
    render, Camera, ForestRenderer, Renderer, SceneRow, Still, TreePlacement, View, STILL_FORMAT,
};

const VALUES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
const SIZE: (u32, u32) = (160, 240);

/// The shipped wrapper over a grid of the bark's places, at each value: moss,
/// the damp and the runoff, and beside them what the weathering law alone says.
#[test]
fn moss_rises_from_none_through_the_cover_the_law_lays_and_leaves_the_rest_alone() {
    let Some(gpu) = common::gpu() else { return };
    let bark = telperion_materials::wgsl::BARK;
    let start = bark.find("fn bark_weathering(").unwrap();
    let end = start + bark[start..].find("\n}").unwrap() + 2;
    let source = format!(
        r#"{math}
struct Uniforms {{ sun_direction: vec4f }}
var<private> u: Uniforms;
{wrapper}
@group(0) @binding(0) var<storage, read> places: array<vec4f>;
@group(0) @binding(1) var<storage, read_write> out: array<vec4f>;
@compute @workgroup_size(1) fn main(@builtin(global_invocation_id) id: vec3u) {{
    u.sun_direction = vec4f(1.0, 0.0, 0.0, 0.0);
    let p = places[id.x];
    let n = normalize(vec3f(cos(p.y), 0.3, sin(p.y)));
    let arc = vec2f(cos(p.y), sin(p.y)) * 0.3;
    let w = bark_weathering(p.x, 0.3, n, 1.0, 0.2, 0.8, 0.0, 0.9, 0.0, p.z, arc, p.x,
        vec2f(0.001), p.w);
    let law = bark_weathering_eval(p.x, 0.3, n.y, n.x, 1.0, 0.2, 0.8, 0.0, 0.9, 0.0, p.z, arc,
        p.x, vec2f(0.001));
    let moved = length(w.stain - law.stain) + abs(w.damp - law.damp) + abs(w.runoff - law.runoff);
    out[id.x] = vec4f(w.moss_mask, law.moss_mask, moved, 0.0);
}}
"#,
        math = include_str!("../../telperion-materials/src/shaders/material_math.wgsl"),
        wrapper = &bark[start..end],
    );
    let places: Vec<[f32; 4]> = (0..240)
        .flat_map(|i| {
            let place = [
                0.02 + 0.03 * (i % 60) as f32,
                0.7 * (i % 9) as f32,
                0.25 * (i / 60) as f32,
            ];
            VALUES.map(|v| [place[0], place[1], place[2], v as f32])
        })
        .collect();
    let read = common::compute(&gpu, &source, &places);
    let mut mossy = 0;
    for (place, at) in places.chunks(VALUES.len()).zip(read.chunks(VALUES.len())) {
        let law = at[0][1];
        assert_eq!(at[0][0], 0.0, "{place:?}: moss at 0");
        assert!(
            (at[2][0] - law).abs() < 1e-5,
            "{place:?}: {} at 0.5, not {law}",
            at[2][0]
        );
        for pair in at.windows(2) {
            assert!(
                pair[1][0] >= pair[0][0],
                "{place:?}: moss fell as the value rose"
            );
            assert!(
                law < 0.02 || pair[1][0] > pair[0][0],
                "{place:?}: moss stood still"
            );
        }
        assert!(
            at.iter().all(|a| a[2] == 0.0 && a[0] <= 1.0),
            "{place:?}: {at:?}"
        );
        mossy += usize::from(law > 0.1);
    }
    assert!(mossy > 40, "only {mossy} places carry moss");
}

/// The shaded side of a bole's foot.
fn foot() -> Camera {
    let (sin, cos) = (SceneRow::default().sun_azimuth + 180.0)
        .to_radians()
        .sin_cos();
    Camera {
        position: Vec3::new(4.0 * sin, 1.5, 4.0 * cos),
        target: Vec3::new(0.0, 1.5, 0.0),
        field_of_view: 46.0,
        near: 0.1,
        far: 100.0,
    }
}

/// The trees a value is read over. Moss grows in patches and each tree's seed
/// puts them elsewhere, so one bole's middle can be bare at every value.
const TREES: usize = 8;

fn seeded(seed: u32, bark_moss: f64) -> Family {
    let mut family = Family {
        material: MaterialParams {
            bark_moss,
            ..Default::default()
        },
        ..Default::default()
    };
    family.skeleton.seed = seed;
    family
}

/// `green` of each tree at each value.
fn over_trees(mut draw: impl FnMut(u32, f64) -> Still) -> [[[f64; 2]; TREES]; 5] {
    VALUES.map(|v| std::array::from_fn(|seed| green(&draw(seed as u32, v))))
}

/// The greenest that three rows of the bole's middle columns are on average,
/// in display steps of green over red, from its foot and from above the moss.
fn green(still: &Still) -> [f64; 2] {
    let band = |rows: std::ops::Range<u32>| {
        let mut sum = 0.0;
        let columns = SIZE.0 / 2 - 6..SIZE.0 / 2 + 6;
        let count = rows.len() * columns.len();
        for y in rows {
            for x in columns.clone() {
                let at = ((y * SIZE.0 + x) * 4) as usize;
                sum += f64::from(still.rgba[at + 1]) - f64::from(still.rgba[at]);
            }
        }
        sum / count as f64
    };
    // 1.5 m is the middle row, and the frame is 3.4 m high.
    [band(170..205), band(0..20)]
}

#[test]
fn the_studio_and_the_forest_draw_more_moss_as_the_value_rises() {
    let Some(gpu) = common::gpu() else { return };
    let bole = vertical_trunk(0.3);
    let mut studio = Renderer::new(gpu.clone(), STILL_FORMAT);
    studio.submit(&bole).unwrap();
    studio.set_view(View::Bare);
    studio.set_figure(false);
    let hero = over_trees(|seed, v| {
        studio.set_family(&seeded(seed, v));
        render(&mut studio, &foot(), SIZE.0, SIZE.1).unwrap()
    });
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let forest = over_trees(|seed, v| {
        forest.clear();
        let stand = TreePlacement::new(Vec3::new(0.0, 0.0, 0.0), 0.0);
        forest.add_tree(&bole, &seeded(seed, v), stand).unwrap();
        forest.render(&foot(), SIZE.0, SIZE.1).unwrap()
    });
    for (name, drawn) in [("studio", hero), ("forest", forest)] {
        let foot = drawn.map(|trees| trees.iter().map(|t| t[0]).sum::<f64>() / TREES as f64);
        eprintln!("{name}: green over red at the foot {foot:?}");
        for pair in foot.windows(2) {
            assert!(pair[1] > pair[0] + 0.2, "{name}: {foot:?}");
        }
        // No single tree is green without moss, or turns green above it.
        for trees in &drawn {
            for (tree, bare) in trees.iter().zip(&drawn[0]) {
                assert!(bare[0] < 0.0, "{name}: bark without moss is green");
                assert!((tree[1] - bare[1]).abs() < 0.5, "{name}: {drawn:?}");
            }
        }
    }
}
