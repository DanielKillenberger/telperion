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

mod cut;
mod floor;
mod relief;
mod standing;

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
            sky_visibility: 1.0,
        });
    }
    Curve {
        points,
        runs: vec![CurveRun {
            first: 0,
            count: run_points as u32,
            trunk,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
            largest_radius: radius,
        }],
        ..Curve::default()
    }
}

/// A page of one tree as the card has it, and where the tree lies in it.
fn paged(
    gpu: &Gpu,
    tree_id: u32,
    pts: &[CurvePointGpu],
    segs: &[CurveSegmentGpu],
) -> (CurvePage, CurveSpan) {
    let mut arena = ForestCurveArena::with_limits(&gpu.device.limits());
    let span = arena.push_packed(Some(gpu), tree_id, pts, segs, Default::default());
    (arena.pages.remove(0), span.unwrap().unwrap())
}

fn push_dummy_tree_row(table: &mut ForestGpuTable, tree_id: u32, bounds: Bounds) {
    let row = dummy_tree_row(table, bounds);
    let pushed = table.push_tree(row).expect("tree row pushed");
    assert_eq!(pushed, tree_id);
}

fn dummy_tree_row(table: &mut ForestGpuTable, bounds: Bounds) -> ForestTreeGpu {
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
        None,
        false,
        0.0,
        [0.0; 4],
    );
    dummy_row.wind_sway = [0.0; 4];
    dummy_row
}

#[test]
fn empty_and_sapling_curves_pack_and_refuse_oversize_cleanly() {
    let limits = wgpu::Limits {
        max_buffer_size: 4_096,
        max_storage_buffer_binding_size: 4_096,
        ..wgpu::Limits::default()
    };
    let mut arena = ForestCurveArena::with_limits(&limits);
    assert!(arena
        .push_curve(None, 0, &Curve::default(), false)
        .unwrap()
        .is_none());

    // Straight/gently curved 16-point trunk within page limit (64 pt max = 2 KB, 63 segs = 1 KB).
    let small = synthetic_curve(16, 0.08, true);
    let s0 = arena.push_curve(None, 0, &small, false).unwrap().unwrap();
    assert_eq!(s0.page, 0);
    assert!(s0.segment_count >= 1);

    // Sub-threshold sapling falls back to keeping all runs so saplings never vanish.
    let sapling = synthetic_curve(10, 0.006, true);
    let s1 = arena.push_curve(None, 1, &sapling, false).unwrap().unwrap();
    assert_eq!(s1.page, 0);

    // Repeated large trees spill onto page 1 rather than exceeding `page_cap`.
    let curved = synthetic_curve(80, 0.12, true);
    let mut spilled = false;
    for id in 2..20u32 {
        let span = arena.push_curve(None, id, &curved, false).unwrap().unwrap();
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
        .push_curve(None, 0, &huge, false)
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
        .push_curve(Some(&gpu), 0, &built.curve, false)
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
        arena.clear_cursor(&mut encoder);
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
    let (cap_v, cap_i) = arena.shared_caps();
    assert!(cap_v > 0 && cap_i >= u64::from(close_tris) * 3);
    assert!(arena.active_segments().0 > 0);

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
        assert_eq!(
            chunk[10].to_bits() & 0xFFFF,
            0,
            "word 10 low 16 bits must encode local_limb=0"
        );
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
    assert!(arena.resident_bytes() == 0 && arena.active_segments() == (0, 0));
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
        .push_curve(Some(&gpu), 0, &dense, false)
        .expect("input curve fits 8 KiB limit")
        .expect("non-empty span");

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
    limited.curve_arena.set_storage_limit_for_test(32_768);
    let err = limited
        .render(&cam, 1280, 720)
        .expect_err("first render() call past storage limit must refuse by name");
    assert!(
        matches!(
            err,
            RenderError::Oversize {
                buffer: "forest curve out_vertices" | "forest curve out_indices",
                limit: 32_768,
                bytes,
            } if bytes > 32_768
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
        grown.curve_arena.shared_caps().0 > 64,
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
        grown.curve_arena.shared_caps().0 > 64,
        "fade slot feedback capacity must have grown above initial 64 vertices"
    );
    assert_eq!(
        grown.curve_arena.active_segments().0,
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
    limited.curve_arena.set_storage_limit_for_test(32_768);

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
                limit: 32_768,
                bytes,
            } if bytes > 32_768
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
        grown.curve_arena.shared_caps().0 > 64,
        "steady slot feedback capacity must grow above initial 64 vertices"
    );
    assert!(grown.curve_arena.active_segments().0 > 0);
    assert_eq!(grown.curve_arena.active_segments().1, 0);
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
        faces: Vec::new(),
        saws: Vec::new(),
        fillets: Vec::new(),
        unclustered: None,
        sites: vec![telperion_core::surface::CambialSite {
            first: 0,
            direction: [0., 0.4, 0.1],
            along: 2.,
            span: 0.8,
            amplitude: 4.,
            sharpness: -32.,
            fold: 2.,
        }],
        points: vec![
            CurvePoint {
                centre: Vec3::new(0.0, 0.0, 0.0),
                radius: 0.35,
                along: 0.0,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
            CurvePoint {
                centre: Vec3::new(0.0, 2.0, 0.0),
                radius: 0.35,
                along: 2.0,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
            CurvePoint {
                centre: Vec3::new(0.5, 2.0, 0.0),
                radius: 0.005,
                along: 0.0,
                normal: Vec3::new(0.0, 1.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
            CurvePoint {
                centre: Vec3::new(1.5, 2.5, 0.0),
                radius: 0.004,
                along: 1.1,
                normal: Vec3::new(0.0, 1.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
        ],
        runs: vec![
            CurveRun {
                first: 0,
                count: 2,
                largest_radius: 0.35,
                trunk: true,
                aerial: false,
                cut: false,
                dead: false,
                fibre: false,
                root: false,
                parent: u32::MAX,
                section: None,
            },
            CurveRun {
                first: 2,
                count: 2,
                largest_radius: 0.005,
                trunk: false,
                aerial: false,
                cut: false,
                dead: false,
                fibre: false,
                root: false,
                parent: 1,
                section: None,
            },
        ],
        clusters: Vec::new(),
        sections: Vec::new(),
        collars: Vec::new(),
        cambial_fluting: 0.75,
        spiral_grain: 0.35,
        furrow_depth: 0.0,
        bark_relief: [0.0; 7],
        flute_seed: 42,
        stood_crown: 0.0,
        height: 4.0,
    };
    let (pts, segs) = pack_detail_tree_curve(&curve, &[0, 3]);
    assert_eq!(segs.len(), 2, "both trunk and fine twig must pack");
    assert_eq!(
        std::mem::size_of_val(&segs[0]),
        8,
        "store only start and flags"
    );
    assert_eq!(pts[segs[1].p0 as usize], curve.points[2].pack());
    assert_eq!(pts[segs[1].p0 as usize + 1], curve.points[3].pack());
    assert_eq!(segs[1].flags >> 8, 3, "fine twig must carry local_limb=3");

    let (page, span) = paged(&gpu, 0, &pts, &segs);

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
        None,
        false,
        0.0,
        [
            curve.cambial_fluting as f32,
            curve.spiral_grain as f32,
            curve.furrow_depth as f32,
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
    // Near enough that both rings ask for every corner, so all stand evenly.
    let even_cam = Camera {
        position: Vec3::new(0.0, 1.5, 3.2),
        ..close_cam
    };
    let run_detail = |arena: &mut ForestCurveArena,
                      table: &ForestGpuTable,
                      hash: u64,
                      cam: &Camera|
     -> (u32, Vec<f32>) {
        arena
            .prepare_selected_with_detail(
                &gpu,
                table,
                &[],
                &[(span, 16.0)],
                std::slice::from_ref(&page),
                hash,
                1,
                cam,
                (1920, 1080),
                true,
                true,
                false,
            )
            .expect("prepare detail");
        let mut enc = gpu.encoder(&Default::default());
        arena.clear_cursor(&mut enc);
        {
            let mut pass = enc.begin_compute_pass(&Default::default());
            arena.dispatch(&mut pass);
        }
        arena.finish(&mut enc);
        gpu.submit([enc.finish()]);
        arena.submitted();
        let (tris, _) = arena.read_drawn_triangles_blocking(&gpu).expect("read");
        let (vbuf, _, _, _) = arena.draw_targets(false).next().expect("detail vbuf");
        let raw = read_buffer_head(&gpu, vbuf, FOREST_WOOD_VERTEX_FLOATS * 4 * 128);
        let floats: Vec<f32> = bytemuck::cast_slice(&raw).to_vec();
        (tris, floats)
    };

    // At detail_blend = 0.0, fine twig is culled while fluted trunk emits > 0 tris
    // with organic cambial radial modulation matching `cambial_fluting = 0.90`.
    let (tris_zero, verts_zero) = run_detail(&mut arena, &table, 1, &even_cam);
    assert!(
        tris_zero >= 24,
        "close fluted trunk must tessellate finely, got {tris_zero}"
    );
    // The two endpoint rings are fully resolved here. Remove the Forest
    // polygon coverage factor before comparing every radius with the sweep.
    let sides = tris_zero as usize / 2;
    let (cpu, _) = curve.rings(sides).unwrap();
    let coverage = (std::f64::consts::PI / sides as f64).cos().sqrt();
    for (v, p) in verts_zero
        .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
        .take(2 * sides)
        .zip(cpu.chunks_exact(3))
    {
        let actual = f64::from(v[8]) * coverage;
        let expected = f64::from(p[0].hypot(p[2]));
        assert!(
            (actual - expected).abs() / 0.35 < 0.001,
            "{actual} vs {expected}"
        );
    }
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
        max_r / min_r > 1.20,
        "fluted trunk must modulate radius (min={min_r:.4}, max={max_r:.4})"
    );

    // Coverage moves the silhouette. Test the material radius separately
    // both on the optical axis and near the edge of a wide lens.
    let wide = Camera {
        position: Vec3::new(-0.6, 2.0, 0.4),
        target: Vec3::new(-0.6, 2.0, 0.0),
        field_of_view: 2.0 * (540.0_f64 / 64.0).atan().to_degrees(),
        ..close_cam
    };
    for (hash, blend, cam) in [(3, 0.1, &close_cam), (4, 0.3, &wide)] {
        table.trees_mut()[0].wind_meta[3] = blend;
        table.sync(&gpu);
        let (triangles, partial) = run_detail(&mut arena, &table, hash, cam);
        // The one trunk zipper has one triangle per ring vertex, the
        // ribbon has four triangles and six vertices. Ignore unused capacity
        // left over from the preceding view in the shared output buffer.
        let tip: Vec<_> = partial
            .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
            .take(triangles as usize + 2)
            .filter(|v| (v[10].to_bits() & 0xFFFF) == 3)
            .collect();
        assert_eq!(tip.len(), 6);
        for (i, vertex) in tip.iter().enumerate() {
            let physical = curve.points[2 + i / 3].radius as f32 * blend;
            assert!((vertex[8] - physical).abs() < 1e-8);
        }
    }

    // At detail_blend = 1.0, fine twig emits additional geometry cleanly.
    table.trees_mut()[0].wind_meta[3] = 1.0;
    table.sync(&gpu);
    let (tris_full, _) = run_detail(&mut arena, &table, 2, &close_cam);
    assert!(
        tris_full > tris_zero,
        "detail_blend=1.0 must emit fine twigs ({tris_full} > {tris_zero})"
    );

    // Sub-pixel ribbon taper: compare ribbon emitted at r_px ~ 0.25 vs r_px ~ 0.60
    // on a non-trunk segment (so taper applies).
    curve.runs[0].trunk = false;
    let (r_pts, r_segs) = pack_detail_tree_curve(&curve, &[0, 3]);
    let (r_page, r_span) = paged(&gpu, 0, &r_pts, &r_segs);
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
            true,
            false,
        )
        .expect("ribbon prepare");
        let mut enc = gpu.encoder(&Default::default());
        a.clear_cursor(&mut enc);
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

#[test]
fn shared_output_pair_ribbon_transition_and_trunk_zipper() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };

    // 1. Base page + detail page must emit into ONE shared vertex/index buffer pair.
    let base_curve = synthetic_curve(8, 0.25, true);
    let detail_curve = synthetic_curve(8, 0.25, true);
    let (d_pts, d_segs) = pack_detail_tree_curve(&detail_curve, &[0]);
    let (d_page, d_span) = paged(&gpu, 1, &d_pts, &d_segs);

    let mut table = ForestGpuTable::new(&gpu.device.limits());
    let bounds = Bounds {
        min: Vec3::new(-2.0, 0.0, -2.0),
        max: Vec3::new(2.0, 5.0, 2.0),
    };
    push_dummy_tree_row(&mut table, 0, bounds);
    push_dummy_tree_row(&mut table, 1, bounds);
    table.trees_mut()[1].pos_yaw[0] = 3.0;
    table.trees_mut()[1].wind_meta[3] = 1.0;
    table.sync(&gpu);

    let mut arena = ForestCurveArena::new(&gpu);
    let b_span = arena
        .push_curve(Some(&gpu), 0, &base_curve, false)
        .expect("base pushed")
        .expect("non-empty base");
    let cam = Camera {
        position: Vec3::new(1.5, 2.5, 10.0),
        target: Vec3::new(1.5, 2.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };
    arena
        .prepare_selected_with_detail(
            &gpu,
            &table,
            &[(b_span, false, 100.0)],
            &[(d_span, 100.0)],
            std::slice::from_ref(&d_page),
            1,
            1,
            &cam,
            (1920, 1080),
            true,
            true,
            false,
        )
        .expect("prepare shared");
    let mut enc = gpu.encoder(&Default::default());
    arena.clear_cursor(&mut enc);
    {
        let mut pass = enc.begin_compute_pass(&Default::default());
        arena.dispatch(&mut pass);
    }
    arena.finish(&mut enc);
    gpu.submit([enc.finish()]);
    arena.submitted();
    let (tris, redraw) = arena.read_drawn_triangles_blocking(&gpu).expect("read");
    assert!(!redraw && tris > 0);
    let targets: Vec<_> = arena.draw_targets(false).collect();
    assert_eq!(targets.len(), 2, "expected base + detail draw target");
    assert!(
        std::ptr::eq(targets[0].0, targets[1].0) && std::ptr::eq(targets[0].1, targets[1].1),
        "base and detail slots must share one transient vertex/index buffer pair"
    );
    let args0: [u32; 8] = bytemuck::pod_read_unaligned(&read_buffer_head(&gpu, targets[0].2, 32));
    let args1: [u32; 8] = bytemuck::pod_read_unaligned(&read_buffer_head(&gpu, targets[1].2, 32));
    assert!(args0[0] > 0 && args1[0] > 0);
    assert_eq!(
        args1[2], args0[0],
        "detail first_index ({}) must start right after base indices ({})",
        args1[2], args0[0]
    );

    // 2. Ribbon-to-tube transition at 1.15 px viewed broadside with ring frame
    // rotated 45 degrees around branch axis: projected X width must stay within 10%.
    let c45 = std::f64::consts::FRAC_1_SQRT_2;
    let branch_45 = Curve {
        points: vec![
            CurvePoint {
                centre: Vec3::new(0.0, 0.0, 0.0),
                radius: 0.10,
                along: 0.0,
                normal: Vec3::new(c45, 0.0, c45),
                binormal: Vec3::new(-c45, 0.0, c45),
                sky_visibility: 1.0,
            },
            CurvePoint {
                centre: Vec3::new(0.0, 1.0, 0.0),
                radius: 0.10,
                along: 1.0,
                normal: Vec3::new(c45, 0.0, c45),
                binormal: Vec3::new(-c45, 0.0, c45),
                sky_visibility: 1.0,
            },
        ],
        runs: vec![CurveRun {
            first: 0,
            count: 2,
            largest_radius: 0.10,
            trunk: false,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
        }],
        ..Curve::default()
    };
    let measure_half_width = |z: f64| -> (u32, f32, f32) {
        let mut a = ForestCurveArena::new(&gpu);
        let sp = a
            .push_curve(Some(&gpu), 0, &branch_45, false)
            .unwrap()
            .unwrap();
        let mut t = ForestGpuTable::new(&gpu.device.limits());
        push_dummy_tree_row(&mut t, 0, bounds);
        t.sync(&gpu);
        let c = Camera {
            position: Vec3::new(0.0, 0.5, z),
            target: Vec3::new(0.0, 0.5, 0.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.1,
            far: 5_000.0,
        };
        a.prepare_selected(&gpu, &t, &[(sp, false, z * z)], 1, &c, (1920, 1080), true)
            .unwrap();
        let mut e = gpu.encoder(&Default::default());
        a.clear_cursor(&mut e);
        {
            let mut p = e.begin_compute_pass(&Default::default());
            a.dispatch(&mut p);
        }
        a.finish(&mut e);
        gpu.submit([e.finish()]);
        a.submitted();
        let (tr, _) = a.read_drawn_triangles_blocking(&gpu).unwrap();
        let (vb, _, ab, _) = a.draw_targets(false).next().unwrap();
        let da: [u32; 8] = bytemuck::pod_read_unaligned(&read_buffer_head(&gpu, ab, 32));
        let v_cnt = da[5] as usize;
        let raw = read_buffer_head(&gpu, vb, (v_cnt as u64) * FOREST_WOOD_VERTEX_FLOATS * 4);
        let floats: &[f32] = bytemuck::cast_slice(&raw);
        let mut max_x = 0.0f32;
        let mut max_nz = -1.0f32;
        for v in floats.chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize) {
            max_x = max_x.max(v[0].abs());
            max_nz = max_nz.max(v[5]);
        }
        (tr, max_x, max_nz)
    };
    let ppm = crate::select::frame::pixels_per_metre(1080.0, FIELD_OF_VIEW);
    let z_ribbon = 0.10 * ppm / 1.13;
    let z_tube = 0.10 * ppm / 1.17;
    let (tris_rib, w_rib, nz_rib) = measure_half_width(z_ribbon);
    let (tris_tube, w_tube, nz_tube) = measure_half_width(z_tube);
    // The branch's own span and the one that closes its end.
    assert_eq!(tris_rib, 2 * 4, "3-vertex curved ribbon emits 4 triangles");
    assert!(
        tris_tube >= 16,
        "tube starts at >=8 sides (16 tris), got {tris_tube}"
    );
    let width_ratio = w_tube / w_rib;
    assert!(
        (0.92..=1.08).contains(&width_ratio),
        "45-deg ribbon->tube width must stay within +-8%: ribbon={w_rib:.4}, tube={w_tube:.4}, ratio={width_ratio:.4}"
    );
    assert!(
        nz_rib > 0.95 && nz_tube > 0.90,
        "front-facing normals must match across ribbon->tube: rib={nz_rib:.3}, tube={nz_tube:.3}"
    );

    // 3. Adjoining fluted trunk segments with different endpoint radii (10 px -> 6 px)
    // must emit identical ring vertices at the shared middle point (zero seam).
    check_shared_ring(&gpu, bounds, ppm, true);
    check_shared_ring(&gpu, bounds, ppm, false);
}

fn check_shared_ring(gpu: &Gpu, bounds: Bounds, ppm: f64, trunk: bool) {
    // Mature scaffold limb (`r_mid ~ 0.25 m`) sits above the cambial thickening
    // threshold (`CAMBIAL_R_HI = 0.24 m`) while keeping the same 6 px screen radius.
    let z_trunk = if trunk { 10.0 } else { 55.0 };
    let r_mid = 6.0 * z_trunk / ppm;
    let r_bot = 10.0 * z_trunk / ppm;
    let r_top = 4.5 * z_trunk / ppm;
    let mut fluted_two_seg = Curve {
        sites: [1., -1.7]
            .map(|angle| telperion_core::surface::CambialSite {
                first: 0,
                direction: [angle, 0., 0.],
                along: 4.,
                span: 0.8,
                amplitude: 2.,
                sharpness: -32.,
                fold: 4.,
            })
            .to_vec(),
        points: vec![
            CurvePoint {
                centre: Vec3::new(0.0, 0.0, 0.0),
                radius: r_bot,
                along: 0.0,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
            CurvePoint {
                centre: Vec3::new(0.0, 2.0, 0.0),
                radius: r_mid,
                along: 2.0,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
            CurvePoint {
                centre: Vec3::new(0.0, 4.0, 0.0),
                radius: r_top,
                along: 4.0,
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
        ],
        runs: vec![CurveRun {
            first: 0,
            count: 3,
            largest_radius: r_bot,
            trunk,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
        }],
        cambial_fluting: 0.85,
        spiral_grain: 0.4,
        flute_seed: 7,
        height: 4.0,
        ..Curve::default()
    };
    if !trunk {
        for p in &mut fluted_two_seg.points {
            p.centre = Vec3::new(p.along - 2.0, 2.0, 0.0);
            p.normal = Vec3::Y;
        }
    }
    let (f_pts, f_segs) = pack_detail_tree_curve(&fluted_two_seg, &[0]);
    // A limb that ends this wide has a third that closes it.
    assert_eq!(f_segs.len(), 2 + usize::from(!trunk), "two segments");
    let (f_page, f_span) = paged(gpu, 0, &f_pts, &f_segs);
    let mut ft = ForestGpuTable::new(&gpu.device.limits());
    push_dummy_tree_row(&mut ft, 0, bounds);
    ft.trees_mut()[0].curve_shape = [0.85, 0.4, 0.0, 0.25];
    ft.sync(gpu);
    let mut fa = ForestCurveArena::new(gpu);
    let fcam = Camera {
        position: Vec3::new(0.0, 2.0, z_trunk),
        target: Vec3::new(0.0, 2.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };
    fa.prepare_selected_with_detail(
        gpu,
        &ft,
        &[],
        &[(f_span, z_trunk * z_trunk)],
        std::slice::from_ref(&f_page),
        7,
        1,
        &fcam,
        (1920, 1080),
        true,
        true,
        false,
    )
    .unwrap();
    let mut fe = gpu.encoder(&Default::default());
    fa.clear_cursor(&mut fe);
    {
        let mut p = fe.begin_compute_pass(&Default::default());
        fa.dispatch(&mut p);
    }
    fa.finish(&mut fe);
    gpu.submit([fe.finish()]);
    fa.submitted();
    let _ = fa.read_drawn_triangles_blocking(gpu).unwrap();
    let (vb, _, ab, _) = fa.draw_targets(false).next().unwrap();
    let da: [u32; 8] = bytemuck::pod_read_unaligned(&read_buffer_head(gpu, ab, 32));
    let v_cnt = da[5] as usize;
    let raw = read_buffer_head(gpu, vb, (v_cnt as u64) * FOREST_WOOD_VERTEX_FLOATS * 4);
    let floats: &[f32] = bytemuck::cast_slice(&raw);
    let mid_verts: Vec<[f32; 3]> = floats
        .chunks_exact(FOREST_WOOD_VERTEX_FLOATS as usize)
        .filter(|v| {
            if trunk {
                (v[1] - 2.0).abs() < 1e-4
            } else {
                v[0].abs() < 1e-4
            }
        })
        .map(|v| [v[0], v[1], v[2]])
        .collect();
    assert!(
        mid_verts.len() >= 16 && mid_verts.len() % 2 == 0,
        "expected two matching rings at the joint, got {} verts",
        mid_verts.len()
    );
    let half = mid_verts.len() / 2;
    if !trunk {
        // Opposite points on an ellipse have the same radius. The two
        // unevenly spaced outlets must break that symmetry.
        let mut max_asym = 0.0f32;
        for k in 0..half / 2 {
            let a = mid_verts[k];
            let b = mid_verts[k + half / 2];
            let ra = (a[1] - 2.0).hypot(a[2]);
            let rb = (b[1] - 2.0).hypot(b[2]);
            max_asym = max_asym.max((ra - rb).abs() / ra.min(rb));
        }
        assert!(
            max_asym > 0.05,
            "missing mature limb flutes: max_asym={max_asym}"
        );
    }
    for k in 0..half {
        for c in 0..3 {
            assert!(
                (mid_verts[k][c] - mid_verts[half + k][c]).abs() < 1e-5,
                "shared ring vertex {k} mismatch: {:?} vs {:?}",
                mid_verts[k],
                mid_verts[half + k]
            );
        }
    }
}

#[test]
fn hero_capacity_round_trip_prewarm_glide_and_detail_oversize() {
    use crate::forest::{ForestRenderer, TierPolicy};
    use crate::STILL_FORMAT;
    use std::sync::Arc;

    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 16.0;
    let coarse = mesh::drawn_with_detail(
        &oak,
        Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.30,
        },
    )
    .expect("coarse oak");
    let full = Arc::new(mesh::drawn(&oak).expect("full oak"));
    let mid_y = 0.5 * (coarse.bounds.min.y + coarse.bounds.max.y);

    // 1. Capacity round-trip 1 -> 0 -> 1 must not reuse stale bind groups on recreated detail pages.
    let mut rt = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    rt.add_tree(&full, &oak, TreePlacement::default())
        .expect("added");
    let close_cam = Camera {
        position: Vec3::new(0.0, mid_y, 8.0),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };
    rt.set_tier_policy(TierPolicy {
        max_heroes: 1,
        forced: Some(ForestTier::Hero),
        ..TierPolicy::default()
    });
    let s1 = rt.render(&close_cam, 640, 360).expect("render max=1 (A)");
    assert!(s1.has_subject() && rt.hero_pool.len() == 1);
    rt.set_tier_policy(TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    });
    let s0 = rt.render(&close_cam, 640, 360).expect("render max=0");
    assert!(s0.has_subject() && rt.hero_pool.is_empty());
    rt.set_tier_policy(TierPolicy {
        max_heroes: 1,
        forced: Some(ForestTier::Hero),
        ..TierPolicy::default()
    });
    let s2 = rt.render(&close_cam, 640, 360).expect("render max=1 (B)");
    assert!(s2.has_subject() && rt.hero_pool.len() == 1);

    // 2. Prewarmed streamed tree at ~260 px (< hero_px=380) must activate detail glides immediately.
    let mut streamed = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    let id = streamed
        .add_tree_streaming(&coarse, &oak, TreePlacement::default())
        .expect("streamed");
    streamed.set_tier_policy(TierPolicy {
        hero_px: 380.0,
        mid_px: 120.0,
        prewarm: 0.68,
        hero_hold: 0.80,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.20,
        max_heroes: 4,
        ..TierPolicy::default()
    });
    let h = coarse.bounds.max.y - coarse.bounds.min.y;
    let ppm = crate::select::frame::pixels_per_metre(1080.0, FIELD_OF_VIEW);
    let z_prewarm = h * ppm / 270.0;
    let prewarm_cam = Camera {
        position: Vec3::new(0.0, mid_y, z_prewarm),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };
    let frame = streamed.frame("prewarm", (1280, 720));
    streamed.draw(&prewarm_cam, (1280, 720), frame.target());
    assert_eq!(streamed.wanted_heroes(&prewarm_cam, (1280, 720)), vec![id]);
    streamed
        .submit_hero_mesh(id, Arc::clone(&full))
        .expect("submit");
    for _ in 0..20 {
        streamed.draw(&prewarm_cam, (1280, 720), frame.target());
    }
    let mid_detail = streamed.trees[id].detail_blend;
    let mid_hero = streamed.trees[id].hero_blend;
    assert!(
        mid_detail > 0.0 && mid_detail < 0.30 && mid_hero > 0.0 && mid_hero < 0.30,
        "prewarmed streamed tree stopped at ~270 px must stay distance-coupled without bursting to 1.0 (detail={mid_detail}, hero={mid_hero})"
    );
    // Moving closer (~500 px) smoothly drives both blends up to 1.0.
    let z_close = h * ppm / 500.0;
    let near_cam = Camera {
        position: Vec3::new(0.0, mid_y, z_close),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };
    for _ in 0..20 {
        streamed.draw(&near_cam, (1280, 720), frame.target());
    }
    assert!(
        streamed.trees[id].detail_blend > 0.95 && streamed.trees[id].hero_blend > 0.95,
        "approaching streamed tree to ~500 px must reach full detail (detail={}, hero={})",
        streamed.trees[id].detail_blend,
        streamed.trees[id].hero_blend
    );

    // 3. Oversized detail payload must fail with typed RenderError::Oversize and not install slot.
    let mut oversize = ForestRenderer::new(gpu, STILL_FORMAT);
    oversize
        .add_tree(&full, &oak, TreePlacement::default())
        .expect("added");
    oversize.set_tier_policy(TierPolicy {
        max_heroes: 1,
        forced: Some(ForestTier::Hero),
        ..TierPolicy::default()
    });
    oversize.hero_pool.set_storage_limit_for_test(Some(1_024));
    let err = oversize
        .render(&close_cam, 640, 360)
        .expect_err("oversized detail slot must return RenderError::Oversize");
    assert!(
        matches!(
            err,
            RenderError::Oversize {
                buffer: "forest detail curve points"
                    | "forest detail curve segments"
                    | "detail foliage placements"
                    | "detail foliage limbs",
                ..
            }
        ),
        "expected typed RenderError::Oversize, got {err:?}"
    );
    assert!(
        oversize.hero_pool.is_empty(),
        "rejected oversize slot must not stay resident in hero_pool"
    );

    // Tight shadows add the tapered detail draw to the same permanent
    // scaffold used in the valley. Neither path replaces the trunk.
    let scaffold = rt.trees[0].wood_far.expect("resident wood");
    assert!(
        rt.shadow_state.wood_bytes() < u64::from(scaffold.index_count) * 4,
        "shadow draws must reuse the resident indices"
    );
    assert!(
        rt.shadow_state.wood_packs[scaffold.page as usize].index_count() >= scaffold.index_count
    );
    assert!(rt.shadow_state.detail_light.is_some());
    assert!(
        rt.curve_arena.detail_draw_targets().next().is_some(),
        "tight shadow map must have an active detail indirect draw target"
    );

    // 5. Tight-map off-camera 30 mm branch shadow test: a detail branch positioned
    // far outside the camera frustum (y = 22 m, outside top frustum + 2.5 m pad)
    // is culled when `detail_culling = true` (wide shadow) and emitted when
    // `detail_culling = false` (tight shadow map).
    let off_cam_branch = Curve {
        points: vec![
            CurvePoint {
                centre: Vec3::new(-1.0, 22.0, 0.0),
                radius: 0.030,
                along: 0.0,
                normal: Vec3::new(0.0, 1.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
            CurvePoint {
                centre: Vec3::new(1.0, 22.0, 0.0),
                radius: 0.030,
                along: 2.0,
                normal: Vec3::new(0.0, 1.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, 1.0),
                sky_visibility: 1.0,
            },
        ],
        runs: vec![CurveRun {
            first: 0,
            count: 2,
            largest_radius: 0.030,
            trunk: false,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
        }],
        ..Curve::default()
    };
    let (b_pts, b_segs) = pack_detail_tree_curve(&off_cam_branch, &[0]);
    let (b_page, b_span) = paged(&rt.gpu, 0, &b_pts, &b_segs);
    let mut bt = ForestGpuTable::new(&rt.gpu.device.limits());
    push_dummy_tree_row(
        &mut bt,
        0,
        Bounds {
            min: Vec3::new(-2.0, 0.0, -2.0),
            max: Vec3::new(2.0, 23.0, 2.0),
        },
    );
    bt.sync(&rt.gpu);
    let low_cam = Camera {
        position: Vec3::new(0.0, 1.0, 8.0),
        target: Vec3::new(0.0, 1.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };
    let run_off_cam = |detail_culling: bool| -> u32 {
        let mut a = ForestCurveArena::new(&rt.gpu);
        a.prepare_selected_with_detail(
            &rt.gpu,
            &bt,
            &[],
            &[(b_span, 64.0)],
            std::slice::from_ref(&b_page),
            1,
            1,
            &low_cam,
            (1280, 720),
            true,
            detail_culling,
            false,
        )
        .unwrap();
        let mut e = rt.gpu.encoder(&Default::default());
        a.clear_cursor(&mut e);
        {
            let mut p = e.begin_compute_pass(&Default::default());
            a.dispatch(&mut p);
        }
        a.finish(&mut e);
        rt.gpu.submit([e.finish()]);
        a.submitted();
        a.read_drawn_triangles_blocking(&rt.gpu).unwrap().0
    };
    assert_eq!(
        run_off_cam(true),
        0,
        "wide-shadow camera-culled detail must cull off-camera 30 mm branch"
    );
    assert!(
        run_off_cam(false) >= 16,
        "tight-shadow detail_culling=false must retain off-camera 30 mm branch for shadow casting"
    );
}

/// At arm's length a segment of trunk holds more rings than one workgroup
/// walks. Every vertex its triangles name is written by one of its slices.
#[test]
fn a_dense_segment_is_emitted_whole() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.skeleton.seed = 7;
    let coarse = Detail {
        min_wood_radius: 0.014,
        foliage_prefix: 0.3,
    };
    let built = mesh::drawn_with_detail(&oak, coarse).expect("oak built");
    let mut arena = ForestCurveArena::new(&gpu);
    let mut table = ForestGpuTable::new(&gpu.device.limits());
    let mut row = dummy_tree_row(&mut table, built.bounds);
    row.set_bark_relief(&oak.material);
    table.push_tree(row).unwrap();
    let span = arena
        .push_curve(Some(&gpu), 0, &built.curve, false)
        .unwrap()
        .unwrap();
    table.sync(&gpu);
    let camera = Camera {
        position: Vec3::new(0.0, 1.4, 1.2),
        target: Vec3::new(0.0, 1.4, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.05,
        far: 100.0,
    };
    let mut triangles = 0;
    for _ in 0..3 {
        let active = [(span, false, 100.0)];
        arena
            .prepare_selected(&gpu, &table, &active, 1, &camera, (1920, 1080), true)
            .unwrap();
        let mut encoder = gpu.encoder(&Default::default());
        arena.clear_cursor(&mut encoder);
        arena.dispatch(&mut encoder.begin_compute_pass(&Default::default()));
        arena.finish(&mut encoder);
        gpu.submit([encoder.finish()]);
        arena.submitted();
        let (drawn, again) = arena.read_drawn_triangles_blocking(&gpu).unwrap();
        triangles = drawn;
        if !again {
            break;
        }
    }
    assert!(triangles > 100_000, "the relief stands: {triangles}");
    let (vertices, indices, _, _) = arena.draw_targets(false).next().unwrap();
    let indices = read_buffer_head(&gpu, indices, u64::from(triangles) * 12);
    let indices: &[u32] = bytemuck::cast_slice(&indices);
    let stride = FOREST_WOOD_VERTEX_FLOATS as usize;
    let held = (u64::from(*indices.iter().max().unwrap()) + 1) * stride as u64 * 4;
    let vertices = read_buffer_head(&gpu, vertices, held);
    let vertices: &[f32] = bytemuck::cast_slice(&vertices);
    let unwritten = indices.iter().filter(|&&i| {
        let normal = &vertices[i as usize * stride + 3..][..3];
        (normal.iter().map(|v| v * v).sum::<f32>() - 1.0).abs() > 1e-2
    });
    assert_eq!(unwritten.count(), 0, "of {} corners", indices.len());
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

#[test]
fn growing_sapling_keeps_fine_branches_after_trunk_crosses_cutoff() {
    let mut curve = synthetic_curve(2, 0.015, true);
    let mut branch = synthetic_curve(2, 0.003, false);
    branch.runs[0].first = 2;
    curve.points.extend(branch.points);
    curve.runs.extend(branch.runs);
    assert_eq!(pack_tree_curve(&curve, false, &[]).1.len(), 1);
    let (mut points, mut segments) = pack_tree_curve(&curve, true, &[]);
    let (hero_points, hero_segments) = pack_detail_tree_curve(&curve, &[0, 0]);
    assert_eq!(points.len(), 4);
    assert_eq!(segments.len(), 2);
    assert!(sites::valid_tail(&[], &segments));
    // Both runs are parentless. The private page carries a terminal
    // bud on the trunk and on the independent fine stem, with no socket.
    points.push([2, 0, 1, 0, 0, 0, 0, 0]);
    points.push([1 << 31, 1 << 31, 0, 0, 0, 0, 0, 0]);
    segments[0].flags |= sites::FLAG_DIRECTORY | sites::SHOOT;
    segments[1].flags |= sites::SHOOT;
    assert_eq!(points, hero_points);
    assert_eq!(segments, hero_segments);
}

#[test]
fn forest_pack_encodes_trunk_collars_and_is_dormant_without_roots() {
    use telperion_core::{pipeline, presets::Preset};

    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let oak_curve = pipeline::build(&oak, pipeline::Request::drawn())
        .unwrap()
        .outputs
        .curve
        .unwrap();
    assert!(!oak_curve.collars.is_empty());
    let (pts, segs) = pack_tree_curve(&oak_curve, false, &[]);
    assert_ne!(
        segs[0].flags & 16,
        0,
        "trunk segments with roots must carry FLAG_TRUNK_COLLARS"
    );
    let first_p0 = segs[0].p0 as usize;
    assert_eq!(
        first_p0,
        oak_curve.collars.len() + 1,
        "collar slots + 1 header slot must sit immediately before first trunk point"
    );
    let hdr = pts[first_p0 - 1];
    assert_eq!(hdr[0] as usize, oak_curve.collars.len());
    assert!(f32::from_bits(hdr[1]) > 0.0, "header max_rise must be > 0");
    assert!(f32::from_bits(hdr[2]) > 0.0, "header max_amp must be > 0");

    let mut palm = Preset::DatePalm.parameters();
    palm.age = 20.0;
    let palm_curve = pipeline::build(&palm, pipeline::Request::drawn())
        .unwrap()
        .outputs
        .curve
        .unwrap();
    assert!(palm_curve.collars.is_empty());
    let (_, palm_segs) = pack_tree_curve(&palm_curve, false, &[]);
    assert_eq!(
        palm_segs[0].flags & 16,
        0,
        "dormant palm must not set FLAG_TRUNK_COLLARS"
    );
    assert_eq!(
        palm_segs[0].p0, 0,
        "dormant palm must reserve zero collar slots"
    );
}

#[test]
fn forest_arena_compaction_preserves_trunk_collars_and_packed_bytes() {
    use telperion_core::{pipeline, presets::Preset};

    let build_curve = |preset: Preset| {
        let mut fam = preset.parameters();
        fam.age = 20.0;
        fam.skeleton.seed = 1;
        pipeline::build(&fam, pipeline::Request::drawn())
            .unwrap()
            .outputs
            .curve
            .unwrap()
    };
    let oak = build_curve(Preset::OregonWhiteOak);
    let palm = build_curve(Preset::DatePalm);
    let beech = build_curve(Preset::EuropeanBeech);
    assert!(!oak.collars.is_empty() && !beech.collars.is_empty());

    let gpu = pollster::block_on(Gpu::request(None)).ok();
    let card = gpu.as_ref();
    let mut arena = ForestCurveArena::with_limits(&wgpu::Limits::default());
    let mut s_oak = arena.push_curve(card, 0, &oak, false).unwrap().unwrap();
    let _s_dropped = arena.push_curve(card, 1, &palm, false).unwrap().unwrap();
    let mut s_beech = arena.push_curve(card, 2, &beech, false).unwrap().unwrap();

    // Snapshot points, collar prefix and all, segments and packed_bytes.
    let snapshot = |arena: &ForestCurveArena, span: CurveSpan| {
        let held = card.map(|gpu| {
            let page = &arena.pages[span.page as usize];
            let first = span.first_segment as usize;
            let segs = page.segments.read(gpu)[first..][..span.segment_count as usize].to_vec();
            let first = span.first_point as usize;
            let points = page.points.read(gpu)[first..][..span.point_count as usize].to_vec();
            (points, segs)
        });
        (held, span.packed_bytes())
    };

    let oak_before = snapshot(&arena, s_oak);
    let beech_before = snapshot(&arena, s_beech);
    // Packed bytes must include the N + 1 collar prefix slots.
    let (oak_pts, oak_segs) = pack_tree_curve(&oak, false, &[]);
    assert!(oak_segs[0].p0 > 1, "the collars come first");
    assert_eq!(
        oak_before.1,
        (oak_pts.len() as u64) * POINT_BYTES + (oak_segs.len() as u64) * SEGMENT_BYTES
    );

    // Compact keeping oak and beech (dropping the intervening palm so beech shifts).
    arena.compact(card, [&mut s_oak, &mut s_beech].into_iter());

    if let Some((points, segs)) = &oak_before.0 {
        assert_eq!((points, segs), (&oak_pts, &oak_segs));
    }

    let oak_after = snapshot(&arena, s_oak);
    let beech_after = snapshot(&arena, s_beech);
    assert_eq!(
        oak_before, oak_after,
        "oak collar payload or points drifted across compaction"
    );
    assert_eq!(
        beech_before, beech_after,
        "beech collar payload or points drifted across compaction"
    );
}

#[test]
fn forest_buttress_normal_r_match_agrees_with_finite_difference() {
    // Mirrors `emit_ring_vertices` in `shaders/forest_curve.wgsl` on an upright
    // 8-sided constant-radius trunk ring to verify `r_match` is applied to both
    // the buttress displacement and its vertical derivative.
    use telperion_core::math::Vec3;

    let sides = 8_u32;
    let r_match = (std::f64::consts::PI / f64::from(sides)).cos().recip();
    let base_r = 0.30_f64;
    let amp = 0.24_f64;
    let rise = 1.0_f64;
    let k = 12.0_f64;

    let eval_b = |y: f64, theta: f64| -> (f64, f64, f64) {
        let t = (y / rise).clamp(0.0, 1.0);
        let om = 1.0 - t;
        let v = om * om;
        let dv_dy = if y >= 0.0 { -2.0 * om / rise } else { 0.0 };
        let (st, ct) = theta.sin_cos();
        let g = (k * (ct - 1.0)).exp();
        let m = amp * v * g;
        let dm_dtheta = m * (-k * st);
        let dm_dy = amp * dv_dy * g;
        (m, dm_dtheta, dm_dy)
    };
    let pos = |y: f64, theta: f64| -> Vec3 {
        let (m, _, _) = eval_b(y, theta);
        let (st, ct) = theta.sin_cos();
        let rad = Vec3::new(ct, 0.0, st);
        Vec3::new(0.0, y, 0.0) + rad * ((base_r + m) * r_match)
    };

    let y = 0.25;
    let theta = 0.22;
    let (m, dm_dt, dm_dy) = eval_b(y, theta);
    let (st, ct) = theta.sin_cos();
    let rad = Vec3::new(ct, 0.0, st);
    let around = Vec3::new(-st, 0.0, ct);
    let tg = Vec3::Y;
    let nw = (base_r + m) * r_match;
    let d_width_dtheta = dm_dt * r_match;
    let d_r_ds = dm_dy * r_match * tg.y;
    let n_analytic = (rad * nw - around * d_width_dtheta - tg * (nw * d_r_ds)).normalized();

    let eps = 1e-6;
    let d_theta = (pos(y, theta + eps) - pos(y, theta - eps)) * (0.5 / eps);
    let d_y = (pos(y + eps, theta) - pos(y - eps, theta)) * (0.5 / eps);
    let n_fd = d_y.cross(d_theta).normalized();
    assert!(
        n_analytic.dot(n_fd) > 0.999999,
        "forest r_match buttress normal {n_analytic:?} disagreed with finite-difference {n_fd:?}"
    );
}

/// A fine shoot's packed axis stays inside its own wood: the two ends of
/// a bend between straight internodes are kept although each stands
/// under 2 mm off the chord that would replace it, so the sprays seated
/// along the internodes still touch the wood.
#[test]
fn a_fine_shoots_bend_survives_the_detail_pack() {
    let radius = 0.00045;
    let point = |centre: Vec3, tangent: Vec3, along: f64, radius: f64| CurvePoint {
        centre,
        radius,
        along,
        normal: Vec3::Z,
        binormal: tangent.cross(Vec3::Z),
        sky_visibility: 1.0,
    };
    let run = |first: u32, count: u32, largest_radius: f64| CurveRun {
        first,
        count,
        trunk: false,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius,
    };
    // Two 180 mm internodes turning 22 degrees, their joint laid as a bend.
    let (sin, cos) = 22f64.to_radians().sin_cos();
    let (before, after) = (Vec3::X, Vec3::new(cos, -sin, 0.0));
    let joint = Vec3::new(0.18, 1.0, 0.0);
    let trim = 0.004_86;
    let points = vec![
        point(Vec3::ZERO, Vec3::Y, 0.0, 0.05),
        point(Vec3::Y, Vec3::Y, 1.0, 0.05),
        point(Vec3::Y, before, 0.0, radius),
        point(joint - before * trim, before, 0.18 - trim, radius),
        point(joint + after * trim, after, 0.18 + trim, radius),
        point(joint + after * 0.18, after, 0.36, radius),
    ];
    let off = {
        let (a, b, p) = (points[2].centre, points[4].centre, points[3].centre);
        let chord = (b - a).normalized();
        ((p - a) - chord * (p - a).dot(chord)).length()
    };
    assert!(
        off > 0.5 * radius && off < pack::DETAIL_SIMPLIFY_ERROR_M,
        "{off} m"
    );
    let curve = Curve::of_runs(points, vec![run(0, 2, 0.05), run(2, 4, radius)]);
    let (_, segments) = pack_detail_tree_curve(&curve, &[]);
    // The bearer ends wide and has a second span that closes it.
    assert_eq!(segments.len(), 2 + 3);
}

#[test]
#[ignore = "measurement"]
fn measure_detail_pack() {
    use telperion_core::pipeline;
    for preset in [
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
    ] {
        let mut f = preset.parameters();
        f.age = 40.0;
        let curve = pipeline::build(&f, pipeline::Request::drawn())
            .unwrap()
            .outputs
            .curve
            .unwrap();
        let (points, segments) = pack_detail_tree_curve(&curve, &[]);
        let pieces: usize = curve.runs.iter().map(|r| r.count as usize - 1).sum();
        println!(
            "{preset:?}: curve pieces {pieces}, packed points {}, segments {}",
            points.len(),
            segments.len()
        );
    }
}

#[test]
fn aerial_round_wood_survives_forest_wire_and_pack() {
    use crate::forest::wire::{decode_tree_mesh, encode_tree_mesh};
    use telperion_core::{mesh, presets::Preset};
    let mut f = Preset::DatePalm.parameters();
    f.age = 11.;
    f.traits.roots.adventitious_rooting = 1.;
    let built = mesh::drawn(&f).unwrap();
    let (decoded, _) = decode_tree_mesh(&encode_tree_mesh(&built).unwrap()).unwrap();
    assert_eq!(decoded.curve.runs, built.curve.runs);
    assert_eq!(decoded.curve.fillets, built.curve.fillets);
    assert!(decoded.curve.collars.is_empty());
    for coarse in [true, false] {
        let (_, segs) = pack_tree_curve(&decoded.curve, coarse, &[]);
        assert!(segs.iter().any(|s| s.flags & 136 == 136));
        assert!(segs
            .iter()
            .all(|s| (s.flags & 8 != 0) == (s.flags & 136 == 136)));
    }
}

#[test]
fn shoot_links_preserve_bearer_only_on_private_detail_pages() {
    let mut curve = synthetic_curve(3, 0.02, true);
    for (i, p) in curve.points.iter_mut().enumerate() {
        p.centre = Vec3::Y * (0.1 * i as f64);
        p.along = p.centre.y;
        p.radius = 0.02;
        p.binormal = -Vec3::Z;
    }
    curve.points.extend([0., 0.08].map(|x| CurvePoint {
        centre: Vec3::new(x, 0.1, 0.),
        radius: 0.002,
        along: 0.1 + x,
        normal: Vec3::Y,
        binormal: Vec3::Z,
        sky_visibility: 1.,
    }));
    curve.runs.push(CurveRun {
        first: 3,
        count: 2,
        largest_radius: 0.002,
        parent: 0,
        trunk: false,
        root: false,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        section: None,
    });
    let (pts, segs) = pack_detail_tree_curve(&curve, &[]);
    assert_eq!(segs.len(), 3);
    let tail = &pts[5..];
    assert_eq!(tail[1][1], 0x8000_0001);
    assert!(!sites::valid_tail(tail, &segs));
    let (public, spans) = pack_tree_curve(&curve, true, &[]);
    assert_eq!(public.len(), 4);
    assert_eq!(spans.len(), 2);
    assert!(sites::valid_tail(&[], &spans));
}

/// Strands are drawn with four sides. The shoots' emitter draws eight or more,
/// past the room counted for a strand, so none goes there: also where the bark
/// colours no shoots.
#[test]
fn fibre_never_takes_the_shoots_way() {
    let mut f = telperion_core::presets::Preset::DatePalm.parameters();
    (f.canopy.stem_fibre, f.canopy.stem_fibre_length) = (1.0, 0.2);
    assert_eq!(f.material.shoot_radius, 0.0);
    let curve = telperion_core::mesh::drawn(&f).unwrap().curve;
    let links = curve.shoot_links();
    let strands = || curve.runs.iter().zip(&links).filter(|(r, _)| r.fibre);
    assert!(strands().count() > 100 && strands().all(|(_, &link)| link == 0));
    let (_, segments) = pack_detail_tree_curve(&curve, &[]);
    let fibre = || segments.iter().filter(|s| s.flags & pack::FLAG_FIBRE != 0);
    assert!(fibre().count() > 100);
    assert!(fibre().all(|s| !sites::is_shoot(s.flags)));
}

#[test]
#[ignore = "mature detail upload census"]
fn shoot_links_upload_bytes() {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.skeleton.seed = 11;
    f.age = 40.;
    let curve = mesh::drawn(&f).unwrap().curve;
    let (p, s) = pack_detail_tree_curve(&curve, &[]);
    let (old, prev) = pack_tree_curve(&curve, true, &[]);
    let bytes = (p.len() - old.len()) * 32 + (s.len() - prev.len()) * 8;
    println!(
        "points {} -> {}, segments {} -> {}, extra bytes {bytes}",
        old.len(),
        p.len(),
        prev.len(),
        s.len()
    );
}

#[test]
fn shoot_links_keep_a_short_turn_that_a_chord_would_drop() {
    let mut tree = synthetic_curve(2, 0.045, true);
    let (s, c) = 11f64.to_radians().sin_cos();
    let axis = Vec3::new(c, s, 0.);
    let joint = Vec3::X * 0.005;
    for (centre, tangent, along) in [
        (Vec3::ZERO, Vec3::X, 0.),
        (joint, axis, 0.005),
        (joint + axis * 0.095, axis, 0.1),
    ] {
        tree.points.push(CurvePoint {
            centre,
            along,
            radius: 0.002,
            normal: Vec3::Z,
            binormal: tangent.cross(Vec3::Z),
            sky_visibility: 1.,
        });
    }
    tree.runs.push(CurveRun {
        first: 2,
        count: 3,
        trunk: false,
        root: false,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        parent: 0,
        section: None,
        largest_radius: 0.002,
    });
    assert_eq!(pack_tree_curve(&tree, true, &[]).1.len(), 2);
    assert_eq!(pack_detail_tree_curve(&tree, &[]).1.len(), 3);
    // A continuing shoot has neither a socket nor a bud. Its resolved
    // segments still use Hermite interpolation, with the same error bound.
    tree.points[2].along = tree.points[1].along;
    tree.points[3].along = tree.points[2].along + 0.005;
    tree.points[4].along = tree.points[2].along + 0.1;
    let mut next = tree.runs[1];
    next.first = 5;
    next.count = 2;
    next.parent = 1;
    tree.runs.push(next);
    tree.points.extend_from_within(3..5);
    tree.points[5].along = tree.points[4].along;
    tree.points[6].along = tree.points[5].along + 0.095;
    assert_eq!(tree.shoot_links()[1], 0);
    assert_eq!(pack_detail_tree_curve(&tree, &[]).1.len(), 4);
}

#[test]
fn mixed_aerial_and_surface_roots_leave_links_to_crown_shoots() {
    let mut curve = synthetic_curve(2, 0.12, true);
    for (root, aerial) in [(true, false), (true, true), (false, false)] {
        let first = curve.points.len();
        curve.points.extend_from_within(0..2);
        for p in &mut curve.points[first..] {
            p.radius = 0.01;
            p.along += 0.5;
        }
        curve.runs.push(CurveRun {
            first: first as u32,
            count: 2,
            trunk: false,
            root,
            aerial,
            cut: false,
            dead: false,
            fibre: false,
            parent: 0,
            section: None,
            largest_radius: 0.01,
        });
    }

    let kinds = |segs: &[CurveSegmentGpu]| segs.iter().map(|s| s.flags & 136).collect::<Vec<_>>();
    let (public, spans) = pack_tree_curve(&curve, true, &[]);
    assert_eq!(kinds(&spans), [0, 8, 136, 0]);
    assert_eq!(public.len(), 8);
    assert!(sites::valid_tail(&[], &spans));

    let (detail, segs) = pack_detail_tree_curve(&curve, &[]);
    assert_eq!(kinds(&segs), [0, 8, 136, 128]);
    assert_eq!(&detail[9][..4], &[0, 0, 0, 0x8000_0001]);
    assert!(!sites::valid_tail(&detail[8..], &segs));

    curve.runs.pop();
    curve.points.truncate(6);
    let (roots, segs) = pack_detail_tree_curve(&curve, &[]);
    assert_eq!(kinds(&segs), [0, 8, 136]);
    assert_eq!(roots.len(), 6);
    assert!(sites::valid_tail(&[], &segs));
}

#[test]
fn spreading_canes_retain_their_soil_stations_in_both_uploads() {
    use telperion_core::pipeline::{build_on_ground, Request};
    let mut family = Preset::EuropeanBeech.parameters();
    family.skeleton.seed = 7;
    family.age = 12.;
    family.traits.form.basitony = 1.;
    family.traits.form.basal_stool_spread = 1.;
    for slope in [0., 0.12] {
        let ground = |x: f64, z: f64| (x - z) * slope;
        let built = build_on_ground(&family, Request::drawn(), &ground).unwrap();
        let curve = built.outputs.curve.unwrap();
        let hero = curve.packed();
        let (forest, _) = pack_detail_tree_curve(&curve, &[]);
        let mut count = 0;
        for run in &curve.runs {
            if run.parent != u32::MAX || run.trunk || run.root {
                continue;
            }
            let foot = &curve.points[run.first as usize];
            assert!((foot.centre.y - ground(foot.centre.x, foot.centre.z)).abs() < 0.001);
            let words = &hero[run.first as usize];
            assert!(forest.contains(words));
            assert!(CurvePoint::unpack(words).centre.distance(foot.centre) < 0.001);
            count += 1;
        }
        assert!(count >= 2);
    }
}
