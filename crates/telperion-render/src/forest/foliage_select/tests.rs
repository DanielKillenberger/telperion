//! Unit and GPU tests for the shared view-evaluated forest foliage selector,
//! smooth leaf emergence math, multi-level ElementBucket LOD selection,
//! per-leaf 6-plane frustum culling, atomicMin capacity clamp + retry growth,
//! and named `RenderError::Oversize` refusal.

use telperion_core::{math::Vec3, mesh, presets::Preset};

use crate::{
    device::{Gpu, RenderError},
    forest::{ForestRenderer, ForestTier, TierPolicy, TreePlacement},
    Camera, FIELD_OF_VIEW, STILL_FORMAT,
};

const LEAF_EMERGE_BAND_COEFF: f32 = 0.45;
const LEAF_EMERGE_RAMP_AREA: f32 = 1.0 / 3.0;

/// Exact CPU mirror of WGSL `leaf_emerge_scale_n` in `shaders/leaf.wgsl`.
fn cpu_leaf_emerge_scale_n(kept: f32, rank: f32, total_count: f32) -> f32 {
    let n = total_count.max(1.0);
    let min_k = (1.0 / n).clamp(1e-4, 1.0);
    let k = kept.max(min_k).clamp(1e-4, 1.0);
    if rank >= k {
        return 0.0;
    }
    let kn = k * n;
    let m = (kn - 0.5).ceil().clamp(1.0, n);
    let band = LEAF_EMERGE_BAND_COEFF * k * (1.0 - k);
    let band_n = band * n;
    let mut w = 1.0_f32;
    let mut sum_w2 = m;
    if band_n > 1e-5 {
        w = ((k - rank) / band).clamp(0.0, 1.0);
        let m_full = ((kn - band_n - 0.5).floor() + 1.0).clamp(0.0, m);
        let p = (m - m_full).max(0.0);
        if p > 0.0 {
            let a = kn - 0.5 - m_full;
            let inv_b = 1.0 / band_n;
            let u = (a - 0.5 * (p - 1.0)) * inv_b;
            let dp = p * inv_b;
            let ramp_sum = p * u * u + p * (dp * dp - inv_b * inv_b).max(0.0) / 12.0;
            sum_w2 = m_full + ramp_sum;
        } else {
            sum_w2 = m_full;
        }
    }
    let eff_kept = (sum_w2 / n).max(1e-4);
    w / eff_kept.sqrt()
}

/// Exact CPU mirror of WGSL `leaf_emerge_ratio_scale` in `shaders/leaf.wgsl`.
fn cpu_leaf_emerge_ratio_scale(prefix_keep: f32, raw_kept: f32, rank: f32, coeff: f32) -> f32 {
    let pk = prefix_keep.clamp(1e-4, 1.0);
    let raw_ratio = (raw_kept / pk).clamp(0.0, 1.0);
    if raw_kept < pk && rank >= raw_ratio {
        return 0.0;
    }
    let band = coeff.max(0.0) * raw_ratio * (1.0 - raw_ratio);
    let w = if band > 1e-12 {
        ((raw_ratio - rank) / band).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let eff_ratio = (raw_ratio - (1.0 - LEAF_EMERGE_RAMP_AREA) * band).max(1e-4);
    let eff_kept = (pk * eff_ratio).max(1e-4);
    w / eff_kept.sqrt()
}

fn test_gpu() -> Option<Gpu> {
    pollster::block_on(Gpu::request(None)).ok()
}

fn single_oak_forest() -> Option<ForestRenderer> {
    let gpu = test_gpu()?;
    let mut family = Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = 42;
    family.age = 22.0;
    let built = mesh::drawn(&family).expect("oak grew");
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest
        .add_tree(&built, &family, TreePlacement::new(Vec3::ZERO, 0.0))
        .expect("oak placed");
    Some(forest)
}

#[test]
fn smooth_leaf_emergence_preserves_area_is_continuous_and_finite() {
    // Full kept share (`1.0`) is exact unattenuated 1.0 across all ranks, and
    // standalone `coeff = 0.0` matches exact `1 / sqrt(kept)` at every rank.
    for i in 0..100 {
        let r = (i as f32 + 0.5) / 100.0;
        let s = cpu_leaf_emerge_scale_n(1.0, r, 100.0);
        assert!((s - 1.0).abs() < 1e-6, "kept=1 rank={r} gave {s}");
        let hr = cpu_leaf_emerge_ratio_scale(1.0, 1.0, r, LEAF_EMERGE_BAND_COEFF);
        assert!((hr - 1.0).abs() < 1e-6, "ratio kept=1 rank={r} gave {hr}");
        if r < 0.25 {
            let standalone = cpu_leaf_emerge_ratio_scale(1.0, 0.25, r, 0.0);
            assert!(
                (standalone - 2.0).abs() < 1e-6,
                "standalone coeff=0 must preserve 1/sqrt(0.25)=2.0, got {standalone}"
            );
        }
    }

    // For every kept share across Far/Mid/Hero on a dense crown, verify:
    // 1) strictly 0 for rank >= kept,
    // 2) monotonic non-increasing in rank (continuous ramp from 0 up to 1/sqrt(eff_kept)),
    // 3) total projected area integral `sum scale(k, r)^2 / N == 1.0`,
    // 4) zero NaNs/infs even at extreme boundaries.
    let samples = 4096usize;
    for &kept in &[0.005_f32, 0.02, 0.08, 0.20, 0.35, 0.60, 0.85, 0.99] {
        let mut area_sum = 0.0_f64;
        let mut prev = f32::INFINITY;
        for i in 0..samples {
            let r = (i as f32 + 0.5) / samples as f32;
            let s = cpu_leaf_emerge_scale_n(kept, r, samples as f32);
            assert!(
                s.is_finite() && s >= 0.0,
                "non-finite scale at k={kept} r={r}"
            );
            assert!(
                s <= prev + 1e-6,
                "non-monotonic scale at k={kept} r={r}: {s} > {prev}"
            );
            prev = s;
            if r >= kept {
                assert_eq!(s, 0.0);
            }
            area_sum += f64::from(s) * f64::from(s);
        }
        let area = area_sum / samples as f64;
        assert!(
            (area - 1.0).abs() < 0.015,
            "projected area drifted at kept={kept}: {area:.4}"
        );
        // Emergence boundary just below `kept` starts near 0 (not binary 1/sqrt(k)).
        let edge = cpu_leaf_emerge_scale_n(kept, kept - 1e-5, samples as f32);
        assert!(
            edge < 0.05 / kept.sqrt(),
            "emergence edge popped at kept={kept}: {edge}"
        );
    }

    // Sparse finite crowns (1, 2, 3, 24, 64 leaves) swept across the first few
    // discrete leaf thresholds (including `N = 24, kept = 0.006` and `0.0625`)
    // must preserve exact `1.0x` summed projected area via O(1) discrete sum.
    let sparse_kept = [
        0.006_f32, 0.02, 0.0417, 0.05, 0.0625, 0.065, 0.07, 0.08, 0.105, 0.15, 0.25, 0.5, 0.85, 1.0,
    ];
    for &total in &[1usize, 2, 3, 24, 64] {
        for &kept in &sparse_kept {
            let mut area_sum = 0.0_f64;
            for i in 0..total {
                let r = (i as f32 + 0.5) / total as f32;
                let s = cpu_leaf_emerge_scale_n(kept, r, total as f32);
                assert!(s.is_finite() && s >= 0.0);
                area_sum += f64::from(s) * f64::from(s);
            }
            let area = area_sum / total as f64;
            assert!(
                (area - 1.0).abs() < 1e-3,
                "sparse crown area drifted for N={total} kept={kept}: {area:.6}"
            );
        }
    }

    // Extreme thinning below the `1e-4` scale floor still discards ranks above
    // the unclamped `raw_kept / prefix_keep` cutoff (preserving standalone Renderer),
    // and Hero emergence (`coeff > 0`) ramps smoothly from `0` across that same rank.
    assert_eq!(
        cpu_leaf_emerge_ratio_scale(1.0, 0.000025, 0.00007695, 0.0),
        0.0
    );
    assert!(cpu_leaf_emerge_ratio_scale(1.0, 0.000025, 0.00001, 0.0) > 0.0);
    let hero_rank = 1288.0 / 16_777_216.0;
    assert_eq!(
        cpu_leaf_emerge_ratio_scale(1.0, hero_rank - 1e-7, hero_rank, LEAF_EMERGE_BAND_COEFF),
        0.0
    );
    let just_entered =
        cpu_leaf_emerge_ratio_scale(1.0, hero_rank + 1e-7, hero_rank, LEAF_EMERGE_BAND_COEFF);
    assert!(
        just_entered > 0.0 && just_entered < 1.0,
        "Hero emergence below 1e-4 must start near 0 without jumping: {just_entered}"
    );

    // Extreme clamping inputs must stay finite.
    for &bad in &[0.0_f32, -1.0, 1e-9, 2.0] {
        let s = cpu_leaf_emerge_scale_n(bad, 0.0, 100.0);
        assert!(s.is_finite() && s >= 0.0);
        let hr = cpu_leaf_emerge_ratio_scale(bad, bad, 0.0, LEAF_EMERGE_BAND_COEFF);
        assert!(hr.is_finite() && hr >= 0.0);
    }
}

#[test]
fn wind_blend_clamps_smoothly_without_bayer_crossfade() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    let tree = &mut forest.trees[0];
    tree.hero_wind_blend = -0.2;
    assert_eq!(tree.wind_blend(), 0.0);
    tree.hero_wind_blend = 0.4;
    assert!((tree.wind_blend() - 0.4).abs() < 1e-5);
    tree.hero_wind_blend = 1.5;
    assert_eq!(tree.wind_blend(), 1.0);
}

#[test]
fn foliage_selector_culls_leaves_outside_six_frustum_planes() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    let (w, h) = (640, 360);
    // Framing the tree directly in front of the camera emits visible leaves.
    let front_cam = Camera {
        position: Vec3::new(0.0, 4.0, 18.0),
        target: Vec3::new(0.0, 4.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let _ = forest.render(&front_cam, w, h).expect("front render");
    let front_counts = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu());
    let front_total: u32 = front_counts.iter().sum();
    assert!(
        front_total > 100,
        "visible tree emitted too few leaves: {front_total}"
    );

    // Half-clipped frustum (camera pointed beside the crown) emits strictly
    // fewer leaves than the centered view while keeping the visible half.
    let side_cam = Camera {
        position: Vec3::new(0.0, 4.0, 14.0),
        target: Vec3::new(10.5, 4.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let side_still = forest.render(&side_cam, w, h).expect("side render");
    let side_counts = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu());
    let side_total: u32 = side_counts.iter().sum();
    assert!(
        side_total < front_total,
        "per-leaf frustum culling did not reduce side-clipped crown: {side_total} vs {front_total}"
    );
    let (reported_inst, reported_tris) = forest.foliage_selector.steady.reported_counts(0);
    assert_eq!(reported_inst, side_total);
    assert_eq!(side_still.stats.instances, side_total);
    assert!(reported_tris > 0);
}

#[test]
fn foliage_selector_chooses_finer_element_bucket_levels_near_and_coarser_far() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    let (w, h) = (1280, 720);
    let near_cam = Camera {
        position: Vec3::new(0.0, 4.5, 6.0),
        target: Vec3::new(0.0, 4.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let _ = forest.render(&near_cam, w, h).expect("near render");
    let near_counts = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu());
    let near_fine: u32 = near_counts.iter().skip(1).sum();
    assert!(
        near_fine > 0,
        "near Mid crown must select finer ElementBucket levels (> 0), got {near_counts:?}"
    );

    let far_cam = Camera {
        position: Vec3::new(0.0, 6.0, 140.0),
        target: Vec3::new(0.0, 4.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let _ = forest.render(&far_cam, w, h).expect("far render");
    let far_counts = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu());
    let far_coarse = far_counts[0];
    let far_fine: u32 = far_counts.iter().skip(1).sum();
    assert!(
        far_coarse > 0 && far_fine == 0,
        "distant Mid crown should collapse to coarsest level 0, got {far_counts:?}"
    );
}

#[test]
fn foliage_selector_clamps_overflow_and_retries_cleanly() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    let (w, h) = (320, 180);
    let cam = Camera {
        position: Vec3::new(0.0, 4.0, 16.0),
        target: Vec3::new(0.0, 4.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    // Baseline full render with default speculative capacity.
    let baseline = forest.render(&cam, w, h).expect("baseline render");

    // Force a tiny speculative output cap (32 leaves) on a fresh forest so the
    // first compute pass overflows via `atomicMin`, blocking feedback catches
    // it, grows `out_packed`, and retries cleanly to the exact same pixels.
    let Some(mut clamped) = single_oak_forest() else {
        return;
    };
    clamped.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    clamped
        .foliage_selector
        .steady
        .set_test_speculative_cap(Some(32));
    let retried = clamped.render(&cam, w, h).expect("retried render");
    assert!(
        clamped.frame_error().is_none(),
        "{:?}",
        clamped.frame_error()
    );
    assert!(
        clamped.foliage_selector.steady.out_packed_capacity() > 32,
        "selector should have grown out_packed past 32 after overflow retry"
    );
    assert_eq!(
        baseline.rgba, retried.rgba,
        "overflow retry must recover exact full-crown pixels"
    );
}

#[test]
fn foliage_selector_refuses_demand_beyond_device_storage_limit_with_oversize() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    // Set an artificially tight storage limit (256 bytes = 21 packed leaves)
    // well below the oak's visible crown demand so `RenderError::Oversize` fires.
    forest.foliage_selector.set_storage_limit_for_test(256);
    let cam = Camera {
        position: Vec3::new(0.0, 4.0, 16.0),
        target: Vec3::new(0.0, 4.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let err = forest
        .render(&cam, 320, 180)
        .expect_err("demand exceeding device storage limit must return Oversize");
    match err {
        RenderError::Oversize {
            buffer,
            bytes,
            limit,
        } => {
            assert!(
                buffer.contains("forest foliage"),
                "unexpected Oversize buffer label: {buffer}"
            );
            assert!(
                bytes > limit,
                "Oversize must report bytes ({bytes}) > limit ({limit})"
            );
        }
        other => panic!("expected RenderError::Oversize, got {other:?}"),
    }
}

#[test]
fn detail_slot_streams_full_crown_with_limbs_through_shared_selector() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    let cam = Camera {
        position: Vec3::new(0.0, 4.0, 14.0),
        target: Vec3::new(0.0, 4.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    // 1. Mid draws capped 30% resident prefix through the shared selector.
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 0.30,
        ..Default::default()
    });
    let mid_still = forest.render(&cam, 320, 180).expect("mid render");
    let mid_leaves = mid_still.stats.instances;
    assert!(mid_leaves > 0);

    // 2. Hero promotes into the compact unified detail pool and draws 100% of
    // leaves + per-leaf limbs through the exact same shared selector with zero
    // Bayer fade and compact VRAM (< 32 MiB).
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        max_heroes: 4,
        ..Default::default()
    });
    let mut row = *forest.scene();
    row.wind_strength = 0.6;
    row.wind_gust = 0.4;
    forest.set_scene(row);
    forest.set_wind_time(1.5);
    let hero_still = forest.render(&cam, 320, 180).expect("hero render");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    assert!(hero_still.has_subject());
    assert!(
        hero_still.stats.instances > mid_leaves * 2,
        "Hero detail slot must route full 100% crown ({}) > 2x Mid 30% ({mid_leaves})",
        hero_still.stats.instances
    );
    assert!(
        forest.gpu_bytes().hero_pool < 32 * 1024 * 1024,
        "compact detail pool must stay well under 32 MiB, got {} B",
        forest.gpu_bytes().hero_pool
    );
    assert_eq!(
        forest.foliage_selector.fade.reported_counts(0).0,
        0,
        "unified Hero promotion uses zero Bayer fade pass"
    );
}

#[test]
fn cluster_hierarchy_reduces_instances_with_distance_and_morphs_continuously() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    let (w, h) = (640, 360);
    let mut counts = Vec::new();
    for &z in &[160.0_f64, 70.0, 28.0, 10.0] {
        let cam = Camera {
            position: Vec3::new(0.0, 4.5, z),
            target: Vec3::new(0.0, 4.5, 0.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.2,
            far: 500.0,
        };
        let still = forest.render(&cam, w, h).expect("distance render");
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        assert!(still.has_subject(), "missing crown at z={z}");
        counts.push(still.stats.instances);
    }
    // Distant L3/L2 clusters must dramatically reduce emitted instances compared
    // to close-up L0 leaves, increasing monotonically as the camera approaches.
    assert!(
        counts[0] < counts[1] && counts[1] < counts[2] && counts[2] <= counts[3],
        "expected monotonic cluster unfolding 160m->70m->28m->10m, got {counts:?}"
    );
    assert!(
        counts[3] > counts[0] * 10,
        "expected >10x cluster reduction at 160m vs 10m, got {counts:?}"
    );
}

#[test]
fn geomorph_band_renders_cleanly_across_element_bucket_level_handoff() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    let (w, h) = (640, 360);
    let mut saw_coarse_only = false;
    let mut saw_fine_levels = false;
    for step in 0..12 {
        let z = 30.0 - (step as f64) * 2.0; // 30m -> 8m across L0/L1 ElementBucket geomorph band
        let cam = Camera {
            position: Vec3::new(0.0, 4.5, z),
            target: Vec3::new(0.0, 4.5, 0.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.2,
            far: 400.0,
        };
        let still = forest.render(&cam, w, h).expect("geomorph frame");
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        assert!(still.has_subject(), "geomorph frame blank at z={z}");
        let lvls = forest
            .foliage_selector
            .steady
            .read_level_counts(forest.gpu());
        let fine: u32 = lvls.iter().skip(1).sum();
        if lvls[0] > 0 && fine == 0 {
            saw_coarse_only = true;
        }
        if fine > 0 {
            saw_fine_levels = true;
        }
    }
    assert!(
        saw_coarse_only && saw_fine_levels,
        "geomorph sweep must exercise coarse-only ({saw_coarse_only}) and finer ({saw_fine_levels}) ElementBucket levels"
    );
}
