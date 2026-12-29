use super::*;
use crate::{shadow, FIELD_OF_VIEW};

fn project(light: &Light, p: Vec3) -> (f64, f64, f64) {
    let m = &light.view_projection;
    let e = |r: usize| {
        f64::from(m[r]) * p.x
            + f64::from(m[4 + r]) * p.y
            + f64::from(m[8 + r]) * p.z
            + f64::from(m[12 + r])
    };
    (e(0), e(1), e(2))
}

fn forest_box() -> Bounds {
    Bounds {
        min: Vec3::new(-280.0, -4.0, -280.0),
        max: Vec3::new(280.0, 38.0, 280.0),
    }
}

fn cam(pos: Vec3, target: Vec3) -> Camera {
    Camera {
        position: pos,
        target,
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 1500.0,
    }
}

#[test]
fn near_cascade_uniform_is_80_bytes() {
    assert_eq!(size_of::<NearCascadeUniform>(), 80);
}

#[test]
fn texel_snapping_is_invariant_under_small_and_arbitrary_camera_moves() {
    let row = SceneRow {
        sun_azimuth: 132.0,
        sun_elevation: 32.0,
        ..Default::default()
    };
    let cam_a = cam(Vec3::new(10.0, 6.0, 40.0), Vec3::new(10.0, 5.0, 0.0));
    let (light_a, _) = fit_near_light(&row, &cam_a, forest_box(), NEAR_HALF_EXTENT_M);

    let tiny = light_a.texel_size * 0.2;
    let cam_tiny = cam(
        cam_a.position + Vec3::new(tiny, 0.0, -tiny),
        cam_a.target + Vec3::new(tiny, 0.0, -tiny),
    );
    assert_eq!(
        light_a,
        fit_near_light(&row, &cam_tiny, forest_box(), NEAR_HALF_EXTENT_M).0
    );

    for delta in [
        Vec3::new(0.13, 0.0, -0.27),
        Vec3::new(-1.73, 0.4, 2.19),
        Vec3::new(11.4, -0.8, -7.6),
    ] {
        let (light_b, _) = fit_near_light(
            &row,
            &cam(cam_a.position + delta, cam_a.target + delta),
            forest_box(),
            NEAR_HALF_EXTENT_M,
        );
        let sample = Vec3::new(12.3, 4.5, 18.7);
        let ((ax, ay, _), (bx, by, _)) = (project(&light_a, sample), project(&light_b, sample));
        let (du, dv) = (
            0.5 * (bx - ax) * f64::from(RESOLUTION),
            -0.5 * (by - ay) * f64::from(RESOLUTION),
        );
        assert!(
            (du - du.round()).abs() < 1e-3 && (dv - dv.round()).abs() < 1e-3,
            "drift ({du}, {dv})"
        );
    }
}

#[test]
fn near_light_is_finite_aligned_and_covers_focus_and_casters() {
    let bounds = forest_box();
    let camera = cam(Vec3::new(0.0, 8.0, 30.0), Vec3::new(0.0, 4.0, -10.0));
    for (az, el) in [(135.0, 30.0), (0.0, 80.0), (215.0, 8.0), (90.0, 90.0)] {
        let row = SceneRow {
            sun_azimuth: az,
            sun_elevation: el,
            ..Default::default()
        };
        let wide = shadow::light(&row, &[bounds]);
        let (near, caster_box) = fit_near_light(&row, &camera, bounds, NEAR_HALF_EXTENT_M);
        assert!(near.view_projection.iter().all(|v| v.is_finite()));
        assert_eq!(near.direction, wide.direction);
        assert!(
            (near.texel_size - (2.0 * NEAR_HALF_EXTENT_M) / f64::from(RESOLUTION)).abs() < 1e-12
        );
        let focus = Vec3::new(0.0, 8.0, 6.0);
        let (fx, fy, fz) = project(&near, focus);
        assert!(fx.abs() < 0.01 && fy.abs() < 0.01 && (fz - 0.5).abs() < 0.01);
        let to_sun = Vec3::new(
            f64::from(near.direction[0]),
            f64::from(near.direction[1]),
            f64::from(near.direction[2]),
        );
        let ridge = focus + to_sun * 150.0;
        let (rx, ry, rz) = project(&near, ridge);
        assert!(rx.abs() < 0.02 && ry.abs() < 0.02 && (0.0..=1.0).contains(&rz));
        assert!(bounds_overlap(
            Bounds {
                min: ridge - Vec3::new(1.0, 1.0, 1.0),
                max: ridge + Vec3::new(1.0, 1.0, 1.0)
            },
            caster_box
        ));
    }
    let down = cam(Vec3::new(5.0, 90.0, 5.0), Vec3::new(5.0, 0.0, 5.0));
    assert!(
        fit_near_light(&SceneRow::default(), &down, bounds, NEAR_HALF_EXTENT_M)
            .0
            .view_projection
            .iter()
            .all(|v| v.is_finite())
    );
}

#[test]
fn frustum_and_containment_helpers_distinguish_interior_edge_and_far_trees() {
    let camera = cam(Vec3::new(0.0, 6.0, 30.0), Vec3::new(0.0, 6.0, -10.0));
    let (near, _) = fit_near_light(
        &SceneRow::default(),
        &camera,
        forest_box(),
        NEAR_HALF_EXTENT_M,
    );
    let inside = Bounds {
        min: Vec3::new(-4.0, 0.0, 2.0),
        max: Vec3::new(4.0, 18.0, 10.0),
    };
    let edge = Bounds {
        min: Vec3::new(NEAR_HALF_EXTENT_M * 1.10 - 6.0, 0.0, 2.0),
        max: Vec3::new(NEAR_HALF_EXTENT_M * 1.10 + 10.0, 18.0, 12.0),
    };
    let far = Bounds {
        min: Vec3::new(140.0, 0.0, 140.0),
        max: Vec3::new(150.0, 18.0, 150.0),
    };
    assert!(intersects_near_frustum(inside, &near) && contained_in_near_cascade(inside, &near));
    assert!(intersects_near_frustum(edge, &near) && !contained_in_near_cascade(edge, &near));
    assert!(!intersects_near_frustum(far, &near) && !contained_in_near_cascade(far, &near));
}

#[test]
fn a_tree_behind_the_eye_casts_only_while_its_shadow_falls_in_view() {
    let camera = cam(Vec3::new(0.0, 1.7, 0.0), Vec3::new(0.0, 1.7, -10.0));
    let views = NearViews {
        planes: vec![crate::select::frame::planes(&camera.view_projection(1.6))],
        low: 0.0,
    };
    let casts = |z: f64, azimuth: f64| {
        let row = SceneRow {
            sun_azimuth: azimuth,
            sun_elevation: 45.0,
            ..Default::default()
        };
        let (light, _) = fit_near_light(&row, &camera, forest_box(), NEAR_HALF_EXTENT_M);
        let tree = Bounds {
            min: Vec3::new(-3.0, 0.0, z - 3.0),
            max: Vec3::new(3.0, 15.0, z + 3.0),
        };
        assert!(intersects_near_frustum(tree, &light));
        views.meets_shadow(tree, &light)
    };
    let (sun_behind, sun_ahead) = (0.0, 180.0);
    assert!(casts(-20.0, sun_behind) && casts(-20.0, sun_ahead));
    assert!(casts(10.0, sun_behind), "its shadow falls past the eye");
    assert!(!casts(10.0, sun_ahead), "its shadow falls away behind");
    assert!(!casts(25.0, sun_behind), "its shadow ends behind the eye");
}

#[test]
fn a_ridge_trees_shadow_is_followed_down_to_the_valley_it_falls_in() {
    // A 350 m valley under a sun of 45 degrees: the shadow falls 490 m.
    let valley = Bounds {
        min: Vec3::new(-600.0, 0.0, -600.0),
        max: Vec3::new(600.0, 350.0, 600.0),
    };
    let camera = Camera {
        position: Vec3::new(0.0, 2.0, 0.0),
        target: Vec3::new(0.0, 2.0, -40.0),
        field_of_view: 50.0,
        near: 0.1,
        far: 500.0,
    };
    let row = SceneRow {
        sun_azimuth: 0.0,
        sun_elevation: 45.0,
        ..Default::default()
    };
    let (light, _) = fit_near_light(&row, &camera, valley, NEAR_HALF_EXTENT_M);
    let [x, y, z, _] = light.direction.map(f64::from);
    let top = Vec3::new(0.0, 0.0, -20.0) + Vec3::new(x, y, z) * (335.0 / y);
    let tree = Bounds {
        min: top - Vec3::new(3.0, 15.0, 3.0),
        max: top + Vec3::new(3.0, 0.0, 3.0),
    };
    let views = NearViews {
        planes: vec![crate::select::frame::planes(&camera.view_projection(1.6))],
        low: valley.min.y,
    };
    assert!(intersects_near_frustum(tree, &light));
    assert!(views.meets_shadow(tree, &light));
}

/// A windy valley of four oaks, wide enough (400 m) for both cascades.
fn valley() -> Option<crate::ForestRenderer> {
    let gpu = pollster::block_on(crate::device::Gpu::request(None)).ok()?;
    let mut family = telperion_core::presets::Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = 42;
    family.age = 14.0;
    let built = telperion_core::mesh::drawn(&family).expect("build oak");
    let mut forest = crate::ForestRenderer::new(gpu, crate::STILL_FORMAT);
    forest.set_scene(SceneRow {
        sun_azimuth: 135.0,
        sun_elevation: 30.0,
        wind_strength: 0.45,
        wind_gust: 0.35,
        ..Default::default()
    });
    for (x, z) in [(-200.0, -200.0), (200.0, 200.0), (0.0, 0.0), (14.0, -12.0)] {
        forest
            .add_tree_with_recipe(
                &built,
                family.clone(),
                crate::TreePlacement::new(Vec3::new(x, 0.0, z), 0.0),
            )
            .expect("add valley tree");
    }
    Some(forest)
}

#[test]
fn the_far_map_stands_while_a_near_tree_trades_its_crown() {
    let Some(mut forest) = valley() else {
        return;
    };
    let viewport = (640, 360);
    let frame = forest.frame("far map at rest", viewport);
    let mut trading = 0;
    let mut detail = 0.0;
    for step in 0..60 {
        let z = 60.0 - f64::from(step) * 0.8;
        let camera = cam(Vec3::new(0.0, 6.0, z), Vec3::new(0.0, 5.0, 0.0));
        let _ = forest.draw(&camera, viewport, frame.target());
        let now = forest.trees[2].detail_blend;
        if step > 0 && now != detail {
            trading += 1;
            assert!(
                forest.shadow_state.cached(),
                "the far map was drawn again at step {step}, detail {now}"
            );
        }
        detail = now;
    }
    assert!(trading > 0, "the walk never reaches the trade");
}

#[test]
fn wide_valley_shadows_stay_camera_and_frustum_invariant() {
    let Some(mut forest) = valley() else {
        return;
    };
    let viewport = (640, 360);
    let frame = forest.frame("wide shadow invariance", viewport);
    let poses = [
        cam(Vec3::new(0.0, 12.0, 95.0), Vec3::new(0.0, 8.0, 0.0)),
        cam(Vec3::new(10.0, 14.0, 75.0), Vec3::new(5.0, 8.0, -5.0)),
        cam(Vec3::new(25.0, 16.0, 55.0), Vec3::new(14.0, 8.0, -12.0)),
        // Turn completely away so trees cross Mid/Far -> Culled.
        cam(Vec3::new(25.0, 16.0, 55.0), Vec3::new(25.0, 16.0, 155.0)),
    ];

    let _ = forest.draw(&poses[0], viewport, frame.target());
    let counts: Vec<_> = forest
        .gpu_table
        .trees()
        .iter()
        .map(|row| row.shadow_meta[2])
        .collect();
    assert!(counts.iter().all(|&n| n > 0.0));

    // Under steady ambient wind (no gust pulse), advancing the clock reuses
    // the cached wide valley map while keeping per-tree caster counts invariant.
    forest.set_wind_time(0.25);
    let _ = forest.draw(&poses[0], viewport, frame.target());
    assert!(
        forest.shadow_state.cached(),
        "steady ambient wind must keep the wide map cached"
    );

    // An active gust pulse animates wide casters across camera poses while
    // keeping per-tree caster counts camera- and frustum-invariant.
    forest.add_wind_emitter(0.0, 0.0, 60.0, 1.0);
    for (step, pose) in poses.iter().enumerate().skip(1) {
        let _ = forest.draw(pose, viewport, frame.target());
        // At a fixed clock the identical view must reuse the wide map.
        let _ = forest.draw(pose, viewport, frame.target());
        assert!(forest.shadow_state.cached());
        forest.set_wind_time(0.25 + step as f32 * 0.35);
        let _ = forest.draw(pose, viewport, frame.target());
        assert!(
            !forest.shadow_state.cached(),
            "the wide map must follow gust step {step}"
        );
        for (i, &expected) in counts.iter().enumerate() {
            assert_eq!(expected, forest.gpu_table.trees()[i].shadow_meta[2]);
        }
    }
}

#[test]
fn woodland_grid_holds_the_texels_as_the_eye_walks() {
    let row = SceneRow {
        sun_azimuth: 202.,
        sun_elevation: 13.,
        ..Default::default()
    };
    let grid = |x| {
        let eye = Vec3::new(x, 1.6, 0.);
        let view = cam(eye, eye - Vec3::Z * FOCUS_AHEAD_M);
        fit_near_grid(&row, &view, forest_box(), NEAR_HALF_EXTENT_M, 256).0
    };
    let a = grid(0.);
    let step = 256. * a.texel_size;
    assert_eq!(a, grid(step * 0.1));
    let b = grid(step * 2.);
    assert_ne!(a, b);
    assert_eq!(a.texel_size, b.texel_size);
    let old = project(&a, Vec3::ZERO);
    let new = project(&b, Vec3::ZERO);
    for delta in [old.0 - new.0, old.1 - new.1] {
        let cells = delta * f64::from(RESOLUTION) / 512.;
        assert!((cells - cells.round()).abs() < 1e-5);
    }
}
