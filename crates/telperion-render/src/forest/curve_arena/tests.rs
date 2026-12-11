//! Unit and GPU compute tests for `ForestCurveArena` and `forest_curve.wgsl`.

use bytemuck::Zeroable;
use telperion_core::{
    math::Vec3,
    mesh,
    presets::Preset,
    surface::{Bounds, Curve, CurvePoint, CurveRun},
    Detail,
};

use super::*;
use crate::{
    buffer::Held,
    device::{Gpu, RenderError},
    forest::{
        arena::FOREST_WOOD_VERTEX_FLOATS,
        gpu_table::{ForestGpuTable, ForestMaterialGpu, ForestTreeGpu},
        TreePlacement,
    },
    Camera, FIELD_OF_VIEW,
};

fn synthetic_curve(run_points: usize, radius: f64, trunk: bool) -> Curve {
    let mut points = Vec::with_capacity(run_points);
    for i in 0..run_points {
        let t = i as f64 / (run_points.max(2) - 1) as f64;
        // High-frequency helix ensures segments exceed 4 mm error so paging/oversize tests preserve points.
        let wobble = (i as f64 * 1.1).sin() * 0.25;
        points.push(CurvePoint {
            centre: Vec3::new(wobble, t * 5.0, (i as f64 * 1.1).cos() * 0.25),
            radius: radius * (1.0 - 0.5 * t),
            along: t * 5.0,
            normal: Vec3::new(1.0, 0.0, 0.0),
            binormal: Vec3::new(0.0, 0.0, 1.0),
        });
    }
    Curve {
        points,
        runs: vec![CurveRun {
            first: 0,
            count: run_points as u32,
            trunk,
            parent: u32::MAX,
            section: None,
            largest_radius: radius,
        }],
        ..Curve::default()
    }
}

fn push_dummy_tree_row(table: &mut ForestGpuTable, tree_id: u32, bounds: Bounds) {
    let mat_id = table
        .intern_material(ForestMaterialGpu::zeroed())
        .expect("material interned");
    let mut dummy_row = ForestTreeGpu::new(
        TreePlacement::default(),
        mat_id,
        bounds,
        telperion_core::foliage::Reference {
            min: Vec3::ZERO,
            extent: Vec3::new(1.0, 1.0, 1.0),
        },
        0.05,
        1.0,
        None,
        0.0,
        [0.0; 4],
    );
    dummy_row.wind_sway = [0.0; 4];
    let pushed = table.push_tree(dummy_row).expect("tree row pushed");
    assert_eq!(pushed, tree_id);
}

#[test]
fn empty_and_sapling_curves_pack_and_refuse_oversize_cleanly() {
    let limits = wgpu::Limits {
        max_buffer_size: 4_096,
        max_storage_buffer_binding_size: 4_096,
        ..wgpu::Limits::default()
    };
    let mut arena = ForestCurveArena::with_limits(&limits);
    assert!(arena.push_curve(0, &Curve::default()).unwrap().is_none());

    // Straight/gently curved 16-point trunk within page limit (64 pt max = 2 KB, 63 segs = 1 KB).
    let small = synthetic_curve(16, 0.08, true);
    let s0 = arena.push_curve(0, &small).unwrap().unwrap();
    assert_eq!(s0.page, 0);
    assert!(s0.segment_count >= 1);

    // Sub-threshold sapling falls back to keeping all runs so saplings never vanish.
    let sapling = synthetic_curve(10, 0.006, true);
    let s1 = arena.push_curve(1, &sapling).unwrap().unwrap();
    assert_eq!(s1.page, 0);

    // Repeated large trees spill onto page 1 rather than exceeding `page_cap`.
    let curved = synthetic_curve(80, 0.12, true);
    let mut spilled = false;
    for id in 2..20u32 {
        let span = arena.push_curve(id, &curved).unwrap().unwrap();
        if span.page > 0 {
            spilled = true;
            break;
        }
    }
    assert!(
        spilled,
        "expected curve arena to spill cleanly onto a second page"
    );
    assert!(arena.pages().len() >= 2);

    // Single curve whose points exceed storage_hard_limit fails with RenderError::Oversize by name.
    let huge = synthetic_curve(200, 0.25, true);
    let tiny_limits = wgpu::Limits {
        max_buffer_size: 512,
        max_storage_buffer_binding_size: 512,
        ..wgpu::Limits::default()
    };
    let mut tiny = ForestCurveArena::with_limits(&tiny_limits);
    let err = tiny
        .push_curve(0, &huge)
        .expect_err("single oversize curve must fail");
    assert!(matches!(
        err,
        RenderError::Oversize {
            buffer: "forest curve arena points",
            ..
        }
    ));
}

#[test]
fn real_oak_gpu_tessellation_scales_continuously_with_distance_and_culls_behind() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 16.0;
    let built = mesh::drawn_with_detail(
        &oak,
        Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.30,
        },
    )
    .expect("coarse oak built");

    let mut arena = ForestCurveArena::new(&gpu);
    let mut table = ForestGpuTable::new(&gpu.device.limits());
    push_dummy_tree_row(&mut table, 0, built.bounds);
    let span = arena
        .push_curve(0, &built.curve)
        .expect("pushed")
        .expect("non-empty span");

    // Empty dispatch with zero visible trees is a clean no-op producing 0 triangles.
    arena
        .prepare_selected(
            &gpu,
            &table,
            &[],
            1,
            &Camera {
                position: Vec3::new(0.0, 5.0, 20.0),
                target: Vec3::new(0.0, 5.0, 0.0),
                field_of_view: FIELD_OF_VIEW,
                near: 0.1,
                far: 500.0,
            },
            (1280, 720),
            true,
        )
        .expect("empty prepare");
    assert!(!arena.dirty());
    assert_eq!(arena.draw_targets(false).count(), 0);

    table.sync(&gpu);
    arena.sync(&gpu);
    assert!(arena.resident_bytes() > 0);

    let mid_y = 0.5 * (built.bounds.min.y + built.bounds.max.y);
    let run_pass = |arena: &mut ForestCurveArena, cam: &Camera, fading: bool| -> u32 {
        arena
            .prepare_selected(
                &gpu,
                &table,
                &[(span, fading, 100.0)],
                1,
                cam,
                (1920, 1080),
                true,
            )
            .expect("prepare");
        assert!(arena.dirty(), "fresh camera pose must schedule compute");
        let mut encoder = gpu.encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            arena.dispatch(&mut pass);
        }
        arena.finish(&mut encoder);
        gpu.submit([encoder.finish()]);
        arena.submitted();
        let (tris, needs_redraw) = arena
            .read_drawn_triangles_blocking(&gpu)
            .expect("read_drawn_triangles_blocking");
        assert!(!needs_redraw, "small active tree must not overflow");
        tris
    };

    let cam_at = |z: f64, look_z: f64| Camera {
        position: Vec3::new(0.0, mid_y, z),
        target: Vec3::new(0.0, mid_y, look_z),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 1200.0,
    };

    let far_tris = run_pass(&mut arena, &cam_at(160.0, 0.0), false);
    let mid_tris = run_pass(&mut arena, &cam_at(45.0, 0.0), false);
    let close_tris = run_pass(&mut arena, &cam_at(14.0, 0.0), false);
    assert!(
        far_tris > 0 && far_tris < mid_tris && mid_tris < close_tris,
        "expected strict continuous LOD growth with proximity: far={far_tris}, mid={mid_tris}, close={close_tris}"
    );
    let (cap_v, cap_i) = arena.slots()[0].0.caps();
    assert!(cap_v > 0 && cap_i >= u64::from(close_tris) * 3);
    assert!(arena.slots()[0].0.active_segments() > 0);

    // Repeating exact same pose uses cache cleanly (zero compute dispatch).
    arena
        .prepare_selected(
            &gpu,
            &table,
            &[(span, false, 100.0)],
            1,
            &cam_at(14.0, 0.0),
            (1920, 1080),
            true,
        )
        .expect("cached prepare");
    assert!(!arena.dirty(), "stationary pose should reuse compute cache");
    assert_eq!(arena.draw_targets(false).count(), 1);
    assert_eq!(arena.draw_targets(true).count(), 0);

    // Inspect emitted GPU vertices to verify finite 44-byte layout, unit normals, tree_id, and limb.
    let (vbuf, _, _, _) = arena
        .draw_targets(false)
        .next()
        .expect("steady output buffer");
    let raw_v = read_buffer_head(&gpu, vbuf, FOREST_WOOD_VERTEX_FLOATS * 4 * 4);
    let floats: &[f32] = bytemuck::cast_slice(&raw_v);
    for chunk in floats.chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
        assert!(
            chunk[..9].iter().all(|v| v.is_finite()),
            "non-finite vertex: {chunk:?}"
        );
        let n_len = (chunk[3] * chunk[3] + chunk[4] * chunk[4] + chunk[5] * chunk[5]).sqrt();
        assert!(
            (n_len - 1.0).abs() < 1e-3,
            "normal not unit length: {n_len}"
        );
        assert_eq!(chunk[9].to_bits(), 0, "word 9 must encode tree_id=0");
        assert_eq!(chunk[10].to_bits(), 0, "word 10 must encode local_limb=0");
    }

    // Turning camera away culls all segments cleanly to 0 triangles.
    let behind_tris = run_pass(&mut arena, &cam_at(14.0, 64.0), false);
    assert_eq!(behind_tris, 0, "behind-camera segments must cull to 0");

    // Crossfading tree emits solely into the fade slot while steady stays idle.
    let fade_tris = run_pass(&mut arena, &cam_at(14.0, 0.0), true);
    assert_eq!(fade_tris, close_tris);
    assert_eq!(arena.draw_targets(false).count(), 0);
    assert_eq!(arena.draw_targets(true).count(), 1);
    assert!(arena.transient_bytes() > 0);

    arena.clear();
    assert_eq!(arena.bytes(), 0);
    let _ = Held::buffer;
}

#[test]
fn demanded_output_exceeding_storage_limit_refuses_by_name() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    assert!(PAGE_SEGMENT_CEILING * 72 <= u64::from(u32::MAX));
    let limits = wgpu::Limits {
        max_buffer_size: 8_192,
        max_storage_buffer_binding_size: 8_192,
        ..gpu.device.limits()
    };
    let mut arena = ForestCurveArena::new_with_limits(&gpu, &limits);
    let mut table = ForestGpuTable::new(&gpu.device.limits());
    let bounds = Bounds {
        min: Vec3::new(-1.0, 0.0, -1.0),
        max: Vec3::new(1.0, 5.0, 1.0),
    };
    push_dummy_tree_row(&mut table, 0, bounds);
    table.sync(&gpu);

    let dense = synthetic_curve(200, 0.25, true);
    let span = arena
        .push_curve(0, &dense)
        .expect("input curve fits 8 KiB limit")
        .expect("non-empty span");
    arena.sync(&gpu);

    let cam = Camera {
        position: Vec3::new(0.0, 2.5, 4.0),
        target: Vec3::new(0.0, 2.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };
    arena
        .prepare_selected(
            &gpu,
            &table,
            &[(span, false, 16.0)],
            1,
            &cam,
            (1920, 1080),
            true,
        )
        .expect("initial speculative allocation fits within 8 KiB");
    let mut encoder = gpu.encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        arena.dispatch(&mut pass);
    }
    arena.finish(&mut encoder);
    gpu.submit([encoder.finish()]);
    arena.submitted();
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());

    let err = arena
        .prepare_selected(
            &gpu,
            &table,
            &[(span, false, 16.0)],
            1,
            &cam,
            (1920, 1080),
            true,
        )
        .expect_err("demanded output past storage limit must refuse with RenderError::Oversize");
    assert!(
        matches!(
            err,
            RenderError::Oversize {
                buffer: "forest curve out_vertices" | "forest curve out_indices",
                limit: 8_192,
                bytes,
            } if bytes > 8_192
        ),
        "unexpected error: {err:?}"
    );
}

#[test]
fn single_render_call_refuses_demanded_oversize_and_retries_grown_capacity() {
    use crate::forest::{ForestRenderer, TierPolicy};
    use crate::STILL_FORMAT;

    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 16.0;
    let built = mesh::drawn(&oak).expect("oak built");
    let mid_y = 0.5 * (built.bounds.min.y + built.bounds.max.y);
    let cam = Camera {
        position: Vec3::new(0.0, mid_y, 12.0),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };

    // 1. Tight storage limit: first ForestRenderer::render() call must return RenderError::Oversize
    // directly rather than silently returning capacity-clamped wood.
    let mut limited = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    limited
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak fits initial limit");
    limited.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..TierPolicy::default()
    });
    limited.curve_arena.set_storage_limit_for_test(16_384);
    let err = limited
        .render(&cam, 1280, 720)
        .expect_err("first render() call past storage limit must refuse by name");
    assert!(
        matches!(
            err,
            RenderError::Oversize {
                buffer: "forest curve out_vertices" | "forest curve out_indices",
                limit: 16_384,
                bytes,
            } if bytes > 16_384
        ),
        "unexpected error from render(): {err:?}"
    );

    // 2. Speculative under-allocation within device limit: first render() call must
    // automatically grow capacity and redraw full un-truncated wood matching unconstrained output.
    let mut reference = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    reference
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak added");
    reference.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..TierPolicy::default()
    });
    let expected = reference
        .render(&cam, 1280, 720)
        .expect("unconstrained render succeeds");

    let mut grown = ForestRenderer::new(gpu, STILL_FORMAT);
    grown
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak added");
    grown.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..TierPolicy::default()
    });
    grown.curve_arena.sync(&grown.gpu);
    grown
        .curve_arena
        .set_speculative_vert_cap_for_test(Some(64));
    let still = grown
        .render(&cam, 1280, 720)
        .expect("single render() call must grow and redraw cleanly");
    assert!(still.has_subject());
    assert_eq!(
        still.stats.triangles, expected.stats.triangles,
        "retried render() must match full unconstrained triangle count"
    );
    assert!(
        grown.curve_arena.slots()[0].0.caps().0 > 64,
        "feedback capacity must have grown above initial 64 vertices"
    );
}

#[test]
fn render_freezes_fade_transition_during_capacity_retry() {
    use crate::forest::{ForestRenderer, TierPolicy};
    use crate::STILL_FORMAT;

    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 16.0;
    let built = mesh::drawn(&oak).expect("oak built");
    let mid_y = 0.5 * (built.bounds.min.y + built.bounds.max.y);
    let cam = Camera {
        position: Vec3::new(0.0, mid_y, 12.0),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };

    let mut reference = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    reference
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak added");
    reference.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..TierPolicy::default()
    });
    reference.trees[0].spawn_blend = 0.90;
    let expected = reference
        .render(&cam, 1280, 720)
        .expect("unconstrained fade render succeeds");
    assert!(
        (reference.trees[0].spawn_blend - 0.98).abs() < 1e-6,
        "reference render advances spawn_blend once to 0.98"
    );

    let mut grown = ForestRenderer::new(gpu, STILL_FORMAT);
    grown
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak added");
    grown.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..TierPolicy::default()
    });
    grown.trees[0].spawn_blend = 0.90;
    grown.curve_arena.sync(&grown.gpu);
    grown
        .curve_arena
        .set_speculative_vert_cap_for_test(Some(64));

    let still = grown
        .render(&cam, 1280, 720)
        .expect("fading tree render() retry must keep the fade slot and grow cleanly");
    assert!(still.has_subject());
    assert!(
        (grown.trees[0].spawn_blend - 0.98).abs() < 1e-6,
        "retry must freeze transitions so spawn_blend stays at 0.98 (got {})",
        grown.trees[0].spawn_blend
    );
    assert!(
        grown.curve_arena.slots()[0].1.caps().0 > 64,
        "fade slot feedback capacity must have grown above initial 64 vertices"
    );
    assert_eq!(
        grown.curve_arena.slots()[0].0.active_segments(),
        0,
        "steady slot must remain idle while spawn_blend is frozen at 0.98"
    );
    assert_eq!(
        still.stats.triangles, expected.stats.triangles,
        "retried fading render() must match full unconstrained fade triangle count"
    );
}

#[test]
fn async_draw_then_render_preserves_oversize_error() {
    use crate::forest::{ForestRenderer, TierPolicy};
    use crate::STILL_FORMAT;

    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 16.0;
    let built = mesh::drawn(&oak).expect("oak built");
    let mid_y = 0.5 * (built.bounds.min.y + built.bounds.max.y);
    let cam = Camera {
        position: Vec3::new(0.0, mid_y, 12.0),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };

    let mut limited = ForestRenderer::new(gpu, STILL_FORMAT);
    limited
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak fits initial limit");
    limited.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        ..TierPolicy::default()
    });
    limited.curve_arena.set_storage_limit_for_test(16_384);

    let frame = limited.frame("async oversize", (1280, 720));
    limited.draw(&cam, (1280, 720), frame.target());
    let _ = limited.gpu.device.poll(wgpu::PollType::wait_indefinitely());

    let err = limited
        .render(&cam, 1280, 720)
        .expect_err("render after async demand overflow must preserve RenderError::Oversize");
    assert!(
        matches!(
            err,
            RenderError::Oversize {
                buffer: "forest curve out_vertices" | "forest curve out_indices",
                limit: 16_384,
                bytes,
            } if bytes > 16_384
        ),
        "expected typed Oversize error after async draw(), got {err:?}"
    );
}

#[test]
fn render_freezes_automatic_tier_promotion_during_capacity_retry() {
    use crate::forest::ForestRenderer;
    use crate::STILL_FORMAT;

    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 16.0;
    let built = mesh::drawn(&oak).expect("oak built");
    let mid_y = 0.5 * (built.bounds.min.y + built.bounds.max.y);
    let cam = Camera {
        position: Vec3::new(0.0, mid_y, 8.0),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };

    // Confirm the pose promotes cleanly to Hero when `spawn_blend` starts at 1.0.
    let mut hero_check = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    hero_check
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak added");
    hero_check
        .render(&cam, 1280, 720)
        .expect("hero baseline render succeeds");
    assert_eq!(
        hero_check.trees[0].last_tier,
        ForestTier::Hero,
        "test camera must place oak inside Hero range once spawn_blend reaches 1.0"
    );

    let mut reference = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    reference
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak added");
    reference.trees[0].spawn_blend = 0.96;
    let expected = reference
        .render(&cam, 1280, 720)
        .expect("unconstrained spawn transition render succeeds");
    assert_eq!(reference.trees[0].last_tier, ForestTier::Mid);

    let mut grown = ForestRenderer::new(gpu, STILL_FORMAT);
    grown
        .add_tree(&built, &oak, TreePlacement::default())
        .expect("oak added");
    grown.trees[0].spawn_blend = 0.96;
    grown.curve_arena.sync(&grown.gpu);
    grown
        .curve_arena
        .set_speculative_vert_cap_for_test(Some(64));

    let still = grown
        .render(&cam, 1280, 720)
        .expect("automatic tier capacity retry must keep frozen Mid tier without DeviceRefused");
    assert!(still.has_subject());
    assert_eq!(
        grown.trees[0].last_tier,
        ForestTier::Mid,
        "retry must reuse pass 1 tiers rather than promoting spawn_blend=1.0 to Hero"
    );
    assert!(
        (grown.trees[0].spawn_blend - 1.0).abs() < 1e-6,
        "spawn_blend should advance once to 1.0"
    );
    assert!(
        grown.curve_arena.slots()[0].0.caps().0 > 64,
        "steady slot feedback capacity must grow above initial 64 vertices"
    );
    assert!(grown.curve_arena.slots()[0].0.active_segments() > 0);
    assert_eq!(grown.curve_arena.slots()[0].1.active_segments(), 0);
    assert_eq!(
        still.stats.triangles, expected.stats.triangles,
        "retried render() must match unconstrained reference triangle count"
    );
}

#[test]
fn detail_curve_scales_fine_twigs_flutes_trunks_and_tapers_ribbons_smoothly() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    // Build a synthetic curve with one fluted trunk run (r=0.35 m) and one
    // fine twig run (r=0.005 m < WOOD_CURVE_MIN_RADIUS) on limb 3.
    let mut curve = Curve {
        points: vec![
            CurvePoint {
                centre: Vec3::new(0.0, 0.0, 0.0),
                radius: 0.35,
                along: 0.0,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
            },
            CurvePoint {
                centre: Vec3::new(0.0, 2.0, 0.0),
                radius: 0.35,
                along: 2.0,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
            },
            CurvePoint {
                centre: Vec3::new(0.5, 2.0, 0.0),
                radius: 0.005,
                along: 0.0,
                normal: Vec3::new(0.0, 1.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
            },
            CurvePoint {
                centre: Vec3::new(1.5, 2.5, 0.0),
                radius: 0.004,
                along: 1.1,
                normal: Vec3::new(0.0, 1.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
            },
        ],
        runs: vec![
            CurveRun {
                first: 0,
                count: 2,
                largest_radius: 0.35,
                trunk: true,
                parent: u32::MAX,
                section: None,
            },
            CurveRun {
                first: 2,
                count: 2,
                largest_radius: 0.005,
                trunk: false,
                parent: 1,
                section: None,
            },
        ],
        clusters: Vec::new(),
        sections: Vec::new(),
        lobe_depth: 0.22,
        twist_rate: 0.5,
        height: 4.0,
        lobes: 5,
    };
    let (pts, segs) = pack_detail_tree_curve(0, &curve, &[0, 3]);
    assert_eq!(segs.len(), 2, "both trunk and fine twig must pack");
    assert_eq!(segs[1].flags >> 8, 3, "fine twig must carry local_limb=3");

    let mut page = CurvePage::new();
    let (first_segment, segment_count) = page.push_packed(&pts, &segs);
    let hard_limit = gpu
        .device
        .limits()
        .max_buffer_size
        .min(gpu.device.limits().max_storage_buffer_binding_size)
        & !3;
    page.upload_full(&gpu, hard_limit);
    let span = CurveSpan {
        page: 0,
        first_segment,
        segment_count,
    };

    let mut table = ForestGpuTable::new(&gpu.device.limits());
    let mat_id = table
        .intern_material(ForestMaterialGpu::zeroed())
        .expect("material");
    let mut row = ForestTreeGpu::new(
        TreePlacement::default(),
        mat_id,
        Bounds {
            min: Vec3::new(-1.0, 0.0, -1.0),
            max: Vec3::new(2.0, 3.0, 1.0),
        },
        telperion_core::foliage::Reference {
            min: Vec3::ZERO,
            extent: Vec3::new(1.0, 1.0, 1.0),
        },
        0.05,
        1.0,
        None,
        0.0,
        [
            curve.lobe_depth as f32,
            curve.twist_rate as f32,
            curve.lobes as f32,
            (1.0 / curve.height) as f32,
        ],
    );
    row.wind_meta = [0.0, 4.0, 0.0, 0.0]; // detail_blend = 0.0
    table.push_tree(row).expect("tree");
    table.sync(&gpu);

    let mut arena = ForestCurveArena::new(&gpu);
    let close_cam = Camera {
        position: Vec3::new(0.0, 1.5, 4.0),
        target: Vec3::new(0.0, 1.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };
    let run_detail =
        |arena: &mut ForestCurveArena, table: &ForestGpuTable, hash: u64| -> (u32, Vec<f32>) {
            arena
                .prepare_selected_with_detail(
                    &gpu,
                    table,
                    &[],
                    &[(span, 16.0)],
                    std::slice::from_ref(&page),
                    hash,
                    1,
                    &close_cam,
                    (1920, 1080),
                    true,
                )
                .expect("prepare detail");
            let mut enc = gpu.encoder(&Default::default());
            {
                let mut pass = enc.begin_compute_pass(&Default::default());
                arena.dispatch(&mut pass);
            }
            arena.finish(&mut enc);
            gpu.submit([enc.finish()]);
            arena.submitted();
            let (tris, _) = arena.read_drawn_triangles_blocking(&gpu).expect("read");
            let (vbuf, _, _, _) = arena.draw_targets(false).next().expect("detail vbuf");
            let raw = read_buffer_head(&gpu, vbuf, FOREST_WOOD_VERTEX_FLOATS * 4 * 64);
            let floats: Vec<f32> = bytemuck::cast_slice(&raw).to_vec();
            (tris, floats)
        };

    // At detail_blend = 0.0, fine twig is culled while fluted trunk emits > 0 tris
    // with radial lobe modulation matching `lobe_depth = 0.22`.
    let (tris_zero, verts_zero) = run_detail(&mut arena, &table, 1);
    assert!(
        tris_zero >= 24,
        "close fluted trunk must tessellate finely, got {tris_zero}"
    );
    let mut min_r = f32::INFINITY;
    let mut max_r = 0.0f32;
    for chunk in verts_zero
        .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
        .take(24)
    {
        assert!(chunk[..9].iter().all(|v| v.is_finite()));
        let r = chunk[8];
        if r > 0.1 {
            min_r = min_r.min(r);
            max_r = max_r.max(r);
        }
    }
    assert!(
        max_r / min_r > 1.25,
        "fluted trunk must modulate radius (min={min_r:.4}, max={max_r:.4})"
    );

    // At detail_blend = 1.0, fine twig emits additional geometry cleanly.
    table.trees_mut()[0].wind_meta[3] = 1.0;
    table.sync(&gpu);
    let (tris_full, _) = run_detail(&mut arena, &table, 2);
    assert!(
        tris_full > tris_zero,
        "detail_blend=1.0 must emit fine twigs ({tris_full} > {tris_zero})"
    );

    // Sub-pixel ribbon taper: compare ribbon emitted at r_px ~ 0.25 vs r_px ~ 0.60
    // on a non-trunk segment (so taper applies).
    curve.runs[0].trunk = false;
    let (r_pts, r_segs) = pack_detail_tree_curve(0, &curve, &[0, 3]);
    let mut r_page = CurvePage::new();
    let (rf, rc) = r_page.push_packed(&r_pts, &r_segs);
    r_page.upload_full(&gpu, hard_limit);
    let r_span = CurveSpan {
        page: 0,
        first_segment: rf,
        segment_count: rc,
    };
    let ribbon_radius_at_z = |z: f64, hash: u64| -> f32 {
        let cam = Camera {
            position: Vec3::new(0.0, 1.0, z),
            target: Vec3::new(0.0, 1.0, 0.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.1,
            far: 5_000.0,
        };
        let mut a = ForestCurveArena::new(&gpu);
        a.prepare_selected_with_detail(
            &gpu,
            &table,
            &[],
            &[(r_span, z * z)],
            std::slice::from_ref(&r_page),
            hash,
            1,
            &cam,
            (1920, 1080),
            true,
        )
        .expect("ribbon prepare");
        let mut enc = gpu.encoder(&Default::default());
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            a.dispatch(&mut pass);
        }
        a.finish(&mut enc);
        gpu.submit([enc.finish()]);
        a.submitted();
        let (tris, _) = a.read_drawn_triangles_blocking(&gpu).expect("ribbon read");
        assert!(tris >= 2, "expected ribbon at z={z}, got {tris} tris");
        let (vbuf, _, _, _) = a.draw_targets(false).next().expect("ribbon vbuf");
        let raw = read_buffer_head(&gpu, vbuf, FOREST_WOOD_VERTEX_FLOATS * 4);
        let floats: &[f32] = bytemuck::cast_slice(&raw);
        assert!(floats[..9].iter().all(|v| v.is_finite()));
        floats[8]
    };
    // At 1080p fov=45deg, ppm ≈ 1303.6 -> r=0.35 m gives r_px ≈ 0.25 at z=1800, r_px ≈ 0.60 at z=760.
    let far_w = ribbon_radius_at_z(1800.0, 10);
    let mid_w = ribbon_radius_at_z(760.0, 11);
    assert!(
        far_w > 0.0 && far_w < mid_w && (mid_w - 0.35).abs() < 1e-3,
        "sub-pixel ribbon must taper smoothly from 0 ({far_w:.4}) up to full radius 0.35 ({mid_w:.4})"
    );
}

fn read_buffer_head(gpu: &Gpu, src: &wgpu::Buffer, max_bytes: u64) -> Vec<u8> {
    let bytes = src.size().min(max_bytes);
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("curve test readback"),
        size: bytes,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.encoder(&Default::default());
    encoder.copy_buffer_to_buffer(src, 0, &readback, 0, bytes);
    gpu.submit([encoder.finish()]);
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    let data = slice.get_mapped_range().expect("mapped").to_vec();
    readback.unmap();
    data
}
