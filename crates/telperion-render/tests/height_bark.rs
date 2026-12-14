//! Height-graded bark maturation: lower-bole mature bark (colour and furrows)
//! yields smoothly to upper bark over `[upperBarkHeight, upperBarkHeight + upperBarkSpan]`,
//! independently of branch radius, in both standalone hero and batched forest wood.
//! When `upperBarkHeight == 0`, rendered wood is byte-identical to base.
mod common;

use telperion_core::{
    foliage::{Element, Instances},
    material::MaterialParams,
    math::Vec3,
    mesh::{self, Foliage, TreeMesh},
    surface::{Bounds, Curve, CurvePoint, CurveRun},
    Family,
};
use telperion_render::{
    render, Camera, ForestRenderer, ForestTier, Renderer, Still, TierPolicy, TreePlacement, View,
    STILL_FORMAT,
};

const TRUNK_W: u32 = 160;
const TRUNK_H: u32 = 320;
const TRUNK_HEIGHT: f64 = 6.0;
const TRUNK_RADIUS: f64 = 0.20;
const H_LOW: f64 = 2.0;
const H_HIGH: f64 = 4.0;

fn near(a: [i32; 3], b: [i32; 3]) -> bool {
    (0..3).all(|c| (a[c] - b[c]).abs() <= 1)
}

/// A vertical constant-radius trunk from `y = 0` to `TRUNK_HEIGHT`, so only
/// height along the bole varies across rows of the image.
fn vertical_trunk(radius: f64) -> TreeMesh {
    let rings = 151_u32;
    let points = (0..rings)
        .map(|ring| {
            let y = TRUNK_HEIGHT * f64::from(ring) / f64::from(rings - 1);
            CurvePoint {
                centre: Vec3::new(0.0, y, 0.0),
                radius,
                along: y,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            }
        })
        .collect();
    let run = CurveRun {
        first: 0,
        count: rings,
        trunk: true,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: radius,
    };
    TreeMesh {
        wood: None,
        curve: Curve::of_runs(points, vec![run]),
        foliage: Foliage {
            element: Element::default(),
            instances: Instances::default(),
        },
        organ: None,
        bounds: Bounds {
            min: Vec3::new(-radius, 0.0, -radius),
            max: Vec3::new(radius, TRUNK_HEIGHT, radius),
        },
        motion: Default::default(),
    }
}

fn trunk_camera(base_y: f64) -> Camera {
    let mid_y = base_y + TRUNK_HEIGHT / 2.0;
    Camera {
        position: Vec3::new(0.0, mid_y, 12.0),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: 30.0,
        near: 0.1,
        far: 100.0,
    }
}

fn trunk_rows() -> impl Iterator<Item = (usize, f64)> {
    let half = 12.0 * (30.0_f64.to_radians() / 2.0).tan();
    let per_metre = f64::from(TRUNK_H) / (2.0 * half);
    let mid_row = f64::from(TRUNK_H) / 2.0;
    (0..TRUNK_H as usize).filter_map(move |row| {
        let y = TRUNK_HEIGHT / 2.0 + (mid_row - (row as f64 + 0.5)) / per_metre;
        (0.45..=(TRUNK_HEIGHT - 0.35))
            .contains(&y)
            .then_some((row, y))
    })
}

fn trunk_pixel(still: &Still, row: usize) -> [i32; 3] {
    let at = (row * TRUNK_W as usize + (TRUNK_W as usize / 2)) * 4;
    [0, 1, 2].map(|c| i32::from(still.rgba[at + c]))
}

fn draw(renderer: &mut Renderer, camera: &Camera, row: MaterialParams) -> Still {
    renderer.set_material(row);
    render(renderer, camera, 320, 160).unwrap()
}

fn draw_trunk(renderer: &mut Renderer, camera: &Camera, row: MaterialParams) -> Still {
    renderer.set_material(row);
    render(renderer, camera, TRUNK_W, TRUNK_H).unwrap()
}

fn pinelike() -> MaterialParams {
    MaterialParams {
        bark_red: 0.78,
        bark_green: 0.36,
        bark_blue: 0.12,
        mature_red: 0.08,
        mature_green: 0.07,
        mature_blue: 0.06,
        mature_radius: 0.0,
        mature_span: 0.0,
        upper_bark_height: H_LOW,
        upper_bark_span: H_HIGH - H_LOW,
        ..Default::default()
    }
}

#[test]
fn a_row_with_no_upper_bark_height_is_byte_identical_even_with_span_set() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = common::ordinary();
    family.skeleton.growth.max_nodes = Some(400);
    family.material.ridge_scale = 0.02;
    family.material.furrow_strength = 0.5;
    let tree = mesh::build(&family).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    let camera = telperion_render::hero_pose(tree.bounds, 1.0, telperion_render::GROUND_REACH);
    for view in [View::Whole, View::Bare] {
        renderer.set_view(view);
        let neutral = draw(&mut renderer, &camera, family.material);
        let stated = MaterialParams {
            mature_red: 1.0,
            mature_green: 0.0,
            mature_blue: 1.0,
            mature_furrow_strength: 0.0,
            upper_bark_height: 0.0,
            upper_bark_span: 3.0,
            ..family.material
        };
        assert!(
            neutral.rgba == draw(&mut renderer, &camera, stated).rgba,
            "{view:?}: dormant upper_bark_height moved pixels"
        );
        let radius_only = MaterialParams {
            mature_red: 0.1,
            mature_green: 0.08,
            mature_blue: 0.06,
            mature_radius: 0.05,
            mature_span: 0.05,
            ..family.material
        };
        let with_span = MaterialParams {
            upper_bark_span: 4.0,
            ..radius_only
        };
        assert!(
            draw(&mut renderer, &camera, radius_only).rgba
                == draw(&mut renderer, &camera, with_span).rgba,
            "{view:?}: dormant upper_bark_span altered radius-only maturation"
        );
    }
}

#[test]
fn height_graded_bark_blends_colour_smoothly_on_constant_radius_trunk() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&vertical_trunk(TRUNK_RADIUS)).unwrap();
    renderer.set_view(View::Bare);
    renderer.set_figure(false);
    let camera = trunk_camera(0.0);
    let row = pinelike();
    let blended = draw_trunk(&mut renderer, &camera, row);
    let upper = draw_trunk(
        &mut renderer,
        &camera,
        MaterialParams {
            upper_bark_height: 0.0,
            ..row
        },
    );
    let lower = draw_trunk(
        &mut renderer,
        &camera,
        MaterialParams {
            bark_red: row.mature_red,
            bark_green: row.mature_green,
            bark_blue: row.mature_blue,
            upper_bark_height: 0.0,
            ..row
        },
    );
    let (mut previous, mut crossed, mut read) = (None::<f64>, false, 0);
    // Rows iterate top-to-bottom (high y -> low y), so age rises monotonically.
    for (r, y) in trunk_rows() {
        let (b, u, l) = (
            trunk_pixel(&blended, r),
            trunk_pixel(&upper, r),
            trunk_pixel(&lower, r),
        );
        if y < H_LOW - 0.1 {
            assert!(near(b, l), "y={y:.2}: {b:?} is not lower mature bark {l:?}");
        }
        if y > H_HIGH + 0.1 {
            assert!(near(b, u), "y={y:.2}: {b:?} is not upper bark {u:?}");
        }
        let c = (0..3).max_by_key(|&c| (l[c] - u[c]).abs()).unwrap();
        if (l[c] - u[c]).abs() <= 4 {
            continue;
        }
        let age = f64::from(b[c] - u[c]) / f64::from(l[c] - u[c]);
        crossed |= (0.3..0.7).contains(&age);
        if let Some(before) = previous {
            assert!(
                age >= before - 0.04,
                "y={y:.2}: blend turned back ({before} -> {age})"
            );
            assert!(
                age - before <= 0.10,
                "y={y:.2}: step from {before} to {age}"
            );
        }
        previous = Some(age);
        read += 1;
    }
    assert!(read > 150, "only {read} trunk rows were read");
    assert!(crossed, "no row fell between upper and lower bark colours");
}

#[test]
fn height_graded_bark_transitions_furrow_relief_on_constant_radius_trunk() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&vertical_trunk(TRUNK_RADIUS)).unwrap();
    renderer.set_view(View::Bare);
    renderer.set_figure(false);
    let camera = trunk_camera(0.0);
    let shallow = MaterialParams {
        ridge_scale: 0.03,
        plate_scale: 0.06,
        furrow_strength: 0.1,
        fissure_red: -0.5,
        fissure_green: -0.5,
        fissure_blue: -0.5,
        fissure_strength: 1.0,
        ..Default::default()
    };
    let deep = MaterialParams {
        furrow_strength: 1.0,
        ..shallow
    };
    let blended = MaterialParams {
        mature_red: shallow.bark_red,
        mature_green: shallow.bark_green,
        mature_blue: shallow.bark_blue,
        mature_furrow_strength: deep.furrow_strength,
        mature_radius: 0.0,
        upper_bark_height: H_LOW,
        upper_bark_span: H_HIGH - H_LOW,
        ..shallow
    };
    let (b, s, d) = (
        draw_trunk(&mut renderer, &camera, blended),
        draw_trunk(&mut renderer, &camera, shallow),
        draw_trunk(&mut renderer, &camera, deep),
    );
    let mut fissured = 0;
    for (r, y) in trunk_rows() {
        let (b, s, d) = (trunk_pixel(&b, r), trunk_pixel(&s, r), trunk_pixel(&d, r));
        if y < H_LOW - 0.1 {
            assert!(near(b, d), "y={y:.2}: {b:?} is not deep lower bark {d:?}");
            fissured += usize::from(!near(s, d));
        }
        if y > H_HIGH + 0.1 {
            assert!(
                near(b, s),
                "y={y:.2}: {b:?} is not shallow upper bark {s:?}"
            );
        }
    }
    assert!(
        fissured > 10,
        "height-graded lower furrows moved only {fissured} rows"
    );
}

#[test]
fn batched_forest_wood_uses_tree_local_height_and_stays_dormant_at_zero() {
    let Some(gpu) = common::gpu() else { return };
    let trunk = vertical_trunk(TRUNK_RADIUS);
    let base_y = 20.0;
    let camera = trunk_camera(base_y);
    let render_forest = |material: MaterialParams| -> Still {
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        forest.set_tier_policy(TierPolicy {
            forced: Some(ForestTier::Mid),
            ..Default::default()
        });
        let family = Family {
            material,
            ..Default::default()
        };
        forest
            .add_tree(
                &trunk,
                &family,
                TreePlacement::new(Vec3::new(0.0, base_y, 0.0), 0.0),
            )
            .unwrap();
        let still = forest.render(&camera, TRUNK_W, TRUNK_H).unwrap();
        assert_eq!(forest.last_stats().mid_trees, 1);
        assert_eq!(forest.last_stats().hero_trees, 0);
        still
    };

    let row = pinelike();
    let dormant_zero = MaterialParams {
        upper_bark_height: 0.0,
        upper_bark_span: 0.0,
        ..row
    };
    let dormant_span = MaterialParams {
        upper_bark_height: 0.0,
        upper_bark_span: 3.0,
        ..row
    };
    let upper = render_forest(dormant_zero);
    assert!(
        upper.rgba == render_forest(dormant_span).rgba,
        "forest_wood moved pixels when upper_bark_height == 0"
    );

    let lower = render_forest(MaterialParams {
        bark_red: row.mature_red,
        bark_green: row.mature_green,
        bark_blue: row.mature_blue,
        ..dormant_zero
    });
    let blended = render_forest(row);
    let (mut lower_checked, mut upper_checked) = (0, 0);
    for (r, y) in trunk_rows() {
        let (b, u, l) = (
            trunk_pixel(&blended, r),
            trunk_pixel(&upper, r),
            trunk_pixel(&lower, r),
        );
        if y < H_LOW - 0.15 {
            assert!(near(b, l), "forest y={y:.2}: {b:?} is not lower bark {l:?}");
            assert!(
                !near(l, u),
                "forest y={y:.2}: upper and lower references did not separate"
            );
            lower_checked += 1;
        }
        if y > H_HIGH + 0.15 {
            assert!(near(b, u), "forest y={y:.2}: {b:?} is not upper bark {u:?}");
            upper_checked += 1;
        }
    }
    assert!(lower_checked > 30 && upper_checked > 30);
}
