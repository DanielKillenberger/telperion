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

/// Exact CPU mirror of WGSL `leaf_emerge_ratio_scale` in `shaders/leaf.wgsl`,
/// for a crown whose leaves do not overlap.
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
    oak_forest(22.0)
}

fn oak_forest(age: f64) -> Option<ForestRenderer> {
    let gpu = test_gpu()?;
    let mut family = Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = 42;
    family.age = age;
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

    // Moved aside by half the width it sees, and by what the wind may sway a
    // leaf, the camera has the crown on the edge of its frame. Every leaf is as
    // deep in the view as before, and so drawn as fine: only the frustum makes
    // the count smaller.
    let half = 18.0 * (0.5 * FIELD_OF_VIEW).to_radians().tan() * f64::from(w) / f64::from(h);
    let side_cam = Camera {
        position: Vec3::new(half + 2.0, 4.0, 18.0),
        target: Vec3::new(half + 2.0, 4.0, 0.0),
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
        side_total > 0 && side_total < front_total,
        "per-leaf frustum culling did not reduce side-clipped crown: {side_total} vs {front_total}"
    );
    let (reported_inst, reported_tris) = forest.foliage_selector.steady.reported_counts(0);
    assert_eq!(reported_inst, side_total);
    assert_eq!(side_still.stats.instances, side_total);
    assert!(reported_tris > 0);

    // The same eye must reselect the moment the air moves. A stale cache
    // here drops leaves just outside the frame before they can blow in.
    // Compare with the same grouping policy. The woodland can merge
    // broad sheets even before the tighter calm frustum takes effect.
    forest.scene.bank_side = 1.;
    let mut row = *forest.scene();
    row.wind_strength = 0.6;
    forest.set_scene(row);
    let gust = forest.render(&side_cam, w, h).expect("wind before calm");
    row.wind_strength = 0.;
    forest.set_scene(row);
    let calm = forest.render(&side_cam, w, h).expect("calm edge");
    assert!(calm.stats.instances < side_total);
    assert!(calm.stats.instances < gust.stats.instances);
    row.wind_strength = 0.6;
    forest.set_scene(row);
    forest.set_wind_time(0.5);
    let windy = forest.render(&side_cam, w, h).expect("windy edge");
    assert_eq!(windy.stats.instances, gust.stats.instances);
    forest.scene.bank_side = 0.;
    let ordinary = forest.render(&side_cam, w, h).expect("original grouping");
    assert_eq!(ordinary.stats.instances, side_total);
}

#[test]
fn woodland_groups_distant_leaves_but_keeps_the_skyline() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.,
        ..Default::default()
    });
    forest.coarser = 1.;
    let mut count = |z, y, side| {
        forest.scene.bank_side = side;
        let camera = Camera {
            position: Vec3::new(0., y, z),
            target: Vec3::new(0., 4.5, 0.),
            field_of_view: FIELD_OF_VIEW,
            near: 0.2,
            far: 400.,
        };
        forest.render(&camera, 1280, 720).expect("crown");
        forest
            .foliage_selector
            .steady
            .read_level_counts(forest.gpu())
            .iter()
            .sum::<u32>()
    };
    let ordinary = count(54., 5., 0.);
    let grouped = count(54., 5., 1.);
    assert!(grouped > 0 && grouped < ordinary, "{grouped} of {ordinary}");
    // The same crown seen high against the sky, then from close by.
    for (z, y) in [(54., -20.), (25., 5.)] {
        assert_eq!(count(z, y, 0.), count(z, y, 1.));
    }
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

/// How many pixels are more than eight steps of 255 apart.
fn apart(a: &[u8], b: &[u8]) -> usize {
    let pixels = a.chunks(4).zip(b.chunks(4));
    let differ = |(a, b): &(&[u8], &[u8])| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 8);
    pixels.filter(differ).count()
}

/// The same but for the last bit: the two are worked out in different stages.
#[test]
fn a_leaf_without_a_record_is_drawn_as_one_with() {
    let cam = Camera {
        position: Vec3::new(0.0, 4.0, 9.0),
        target: Vec3::new(0.0, 4.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let picture = |records: Option<u64>| {
        let mut forest = single_oak_forest()?;
        forest.foliage_selector.steady.test_records = records;
        let still = forest.render(&cam, 640, 480).expect("render");
        let room = forest.foliage_selector.steady.record_room();
        Some((still.rgba, room, still.stats.instances))
    };
    let Some((all, room, drawn)) = picture(None) else {
        return;
    };
    assert!(
        drawn > 1000 && room >= drawn,
        "{drawn} leaves, {room} records"
    );
    for few in [1, 777] {
        let (some, room, _) = picture(Some(few)).unwrap();
        assert_eq!(u64::from(room), few);
        let apart = apart(&all, &some);
        assert!(apart < 30, "{few} records of {drawn} change {apart} pixels");
    }
}

/// A picture drawn again only for its records asks for no more leaves than
/// before: a forest that stands would otherwise keep a quarter more.
#[test]
fn room_for_the_records_leaves_the_drawn_leaves_theirs() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    let cam = Camera {
        position: Vec3::new(0.0, 4.0, 9.0),
        target: Vec3::new(0.0, 4.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let mut sizes = |records: Option<u64>| {
        forest.foliage_selector.steady.test_records = records;
        forest.render(&cam, 640, 480).expect("render");
        let steady = &forest.foliage_selector.steady;
        let drawn = u64::from(steady.read_unclamped_demand(forest.gpu()));
        (steady.out_packed_capacity(), steady.record_room(), drawn)
    };
    let (leaves, records, drawn) = sizes(Some(1));
    assert_eq!(records, 1);
    assert!(drawn * 5 / 4 > leaves, "{drawn} drawn of {leaves}");
    let (after, records, _) = sizes(None);
    assert!(u64::from(records) >= drawn, "{records} records of {drawn}");
    assert_eq!(after, leaves, "room for leaves, after and before");
}

/// Two crowns in one place: every leaf has another exactly as near, with
/// its own samples cut out.
#[test]
fn shading_after_the_depth_changes_no_pixel() {
    let cam = Camera {
        position: Vec3::new(0.0, 4.0, 14.0),
        target: Vec3::new(0.0, 4.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 18.0;
    let built = mesh::drawn(&family).expect("the tree grows");
    for samples in [4, 1] {
        let picture = |one_round: bool| {
            let mut forest = ForestRenderer::with_samples(test_gpu()?, STILL_FORMAT, samples);
            assert_eq!(forest.batch.prepass_leaves(), samples > 1);
            forest.batch.test_one_round = one_round;
            for _ in 0..2 {
                let place = TreePlacement::new(Vec3::ZERO, 0.0);
                forest.add_tree(&built, &family, place).expect("room");
            }
            let still = forest.render(&cam, 640, 480).expect("render");
            Some((still.rgba, still.stats.draw_calls))
        };
        let Some((two, calls)) = picture(false) else {
            return;
        };
        let (one, fewer) = picture(true).unwrap();
        assert!(fewer < calls, "{fewer} and {calls} draws");
        let apart = apart(&one, &two);
        assert!(apart == 0, "{apart} pixels at {samples} samples");
    }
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
    let Some(mut forest) = oak_forest(40.0) else {
        return;
    };
    let cam = Camera {
        position: Vec3::new(0.0, 4.0, 14.0),
        target: Vec3::new(0.0, 4.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    // 1. Mid draws the resident groups, three for ten leaves at most.
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 0.30,
        ..Default::default()
    });
    let mid_still = forest.render(&cam, 1920, 1080).expect("mid render");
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
    let hero_still = forest.render(&cam, 1920, 1080).expect("hero render");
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
        let z = 44.0 - (step as f64) * 3.0; // 44m -> 11m across L0/L1 ElementBucket geomorph band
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

#[test]
fn effective_cluster_error_blocks_premature_child_split_and_partitions_continuously() {
    use crate::forest::arena::{CLUSTER_SPLIT_HI_PX, CLUSTER_SPLIT_LO_PX};

    let lo = CLUSTER_SPLIT_LO_PX;
    let hi = CLUSTER_SPLIT_HI_PX;
    let w = hi - lo;
    let smooth = |e: f32| -> f32 {
        let t = ((e - lo) / w).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let eval = |r3: f32, r2: f32, r1: f32| -> (u32, f32) {
        let e3 = r3;
        let e2 = r2.min(e3 - w);
        let e1 = r1.min(e2 - w);
        let emit_l3 = e3 <= lo;
        let emit_l2 = e3 > lo && e2 <= lo;
        let emit_l1 = e2 > lo && e1 <= lo;
        let emit_l0 = e1 > lo;
        let active_count =
            u32::from(emit_l3) + u32::from(emit_l2) + u32::from(emit_l1) + u32::from(emit_l0);
        assert_eq!(
            active_count, 1,
            "partition broke for raw=({r3},{r2},{r1}) eff=({e3},{e2},{e1})"
        );
        if emit_l3 {
            (3, 1.0)
        } else if emit_l2 {
            (2, smooth(e3))
        } else if emit_l1 {
            (1, smooth(e2))
        } else {
            (0, smooth(e1))
        }
    };

    // Exhaustive sweep including inverted/closer-child cases (r2 > r3, r1 > r2).
    let errs = [
        0.0_f32,
        lo * 0.5,
        lo - 1e-4,
        lo,
        lo + 1e-4,
        0.5 * (lo + hi),
        hi - 1e-4,
        hi,
        hi + 1e-4,
        hi + w - 1e-4,
        hi + w + 1e-4,
        hi + 2.0 * w + 1.0,
        50.0,
    ];
    for &r3 in &errs {
        for &r2 in &errs {
            for &r1 in &errs {
                let (lvl, t) = eval(r3, r2, r1);
                if r3 < hi {
                    // While L3 is still unsplit or morphing into L2, L1/L0 must never activate
                    // even when a closer child has huge raw error (e.g. r2 = 50, r1 = 50).
                    assert!(
                        lvl >= 2,
                        "descendant L{lvl} split prematurely while L3 err={r3} < hi={hi} (r2={r2}, r1={r1})"
                    );
                }
                if r3 > lo && r3 < hi {
                    assert_eq!(lvl, 2);
                    assert!((0.0..=1.0).contains(&t));
                    if (r3 - lo) > 0.01 && (hi - r3) > 0.01 {
                        assert!(t > 0.0 && t < 1.0);
                    }
                }
            }
        }
    }

    // Continuous handoff check even when children are strictly closer (raw_child = 100.0):
    // sweeping r3 across [lo, hi + 3w] must never jump to a non-zero child split_t.
    let (lvl_before, t_before) = eval(hi - 1e-4, 100.0, 100.0);
    let (lvl_after, t_after) = eval(hi + 1e-4, 100.0, 100.0);
    assert_eq!(lvl_before, 2);
    assert!(t_before > 0.999);
    assert_eq!(lvl_after, 1);
    assert!(
        t_after < 1e-3,
        "L2->L1 handoff jumped at r3==hi: t_after={t_after}"
    );
}

#[test]
fn prewarm_detail_install_at_zero_blend_is_pixel_identical_for_nonzero_page_offset() {
    use std::sync::Arc;

    let Some(gpu) = test_gpu() else {
        return;
    };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = 42;
    family.age = 22.0;
    let built = mesh::drawn(&family).expect("oak grew");
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    // Two streamed trees share one FoliageArena page so tree #1 has `first_placement > 0`.
    let id0 = forest
        .add_tree_streaming(&built, &family, TreePlacement::new(Vec3::ZERO, 0.0))
        .expect("tree 0");
    let id1 = forest
        .add_tree_streaming(
            &built,
            &family,
            TreePlacement::new(Vec3::new(24.0, 0.0, 0.0), 0.7),
        )
        .expect("tree 1");
    assert_eq!((id0, id1), (0, 1));
    assert!(
        forest.trees[1]
            .foliage
            .expect("tree 1 foliage")
            .first_placement
            > 0,
        "tree 1 must have a non-zero page offset to exercise seed invariance"
    );

    // Mid with `mid_prefix = 0.60 > resident_share (0.30)` exercises both:
    // 1) detail install starting at `t_hero = 0` (`detail_blend = 0`),
    // 2) page-offset-invariant leaf hinge/tint seeds when switching to DetailFoliagePage.
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 0.60,
        ..Default::default()
    });
    let cam = Camera {
        position: Vec3::new(24.0, 4.5, 16.0),
        target: Vec3::new(24.0, 4.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let before = forest
        .render(&cam, 320, 180)
        .expect("before detail install");
    assert!(before.has_subject());
    assert!(forest.hero_pool.detail_foliage_span(1).is_none());
    let before_lvls = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu());
    let before_prefix = forest.trees[1].active_prefix;
    let before_shd = forest.gpu_table.trees()[1].shadow_meta[0];

    // Install ONLY the streamed DetailFoliagePage (keeping base wood curve
    // unchanged) so the pixel comparison isolates foliage page handoff & seeds.
    let mut hero_foliage_only = built.clone();
    hero_foliage_only.curve.runs.clear();
    hero_foliage_only.curve.clusters.clear();
    forest
        .submit_hero_mesh(1, Arc::new(hero_foliage_only))
        .expect("submit prewarm hero mesh");
    let after = forest.render(&cam, 320, 180).expect("after detail install");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    assert!(
        forest.hero_pool.detail_foliage_span(1).is_some(),
        "prewarmed tree 1 should now have a resident DetailFoliagePage"
    );
    assert_eq!(forest.trees[1].detail_blend, 0.0);
    let after_lvls = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu());
    let after_prefix = forest.trees[1].active_prefix;
    let after_shd = forest.gpu_table.trees()[1].shadow_meta[0];
    let mut diff_px = 0usize;
    let mut max_ch = 0u8;
    for (a, b) in before.rgba.chunks_exact(4).zip(after.rgba.chunks_exact(4)) {
        let d = (0..4).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0);
        if d > 0 {
            diff_px += 1;
            max_ch = max_ch.max(d);
        }
    }
    assert_eq!(
        diff_px, 0,
        "installing a streamed DetailFoliagePage at detail_blend=0 changed {diff_px} pixels (max channel diff={max_ch}, before_inst={}, after_inst={}, before_lvls={before_lvls:?}, after_lvls={after_lvls:?}, prefix={before_prefix}->{after_prefix}, shd={before_shd}->{after_shd})",
        before.stats.instances, after.stats.instances
    );

    // Coarse-to-full streaming with unequal resident counts (20% coarse mesh
    // uploaded to FoliageArena -> 100% full mesh submitted to HeroPool):
    // installation at detail_blend=0 is also exact 0-pixel identical.
    let Some(gpu2) = test_gpu() else {
        return;
    };
    let mut coarse = built.clone();
    let full_total = built.foliage.instances.leaves.len();
    let coarse_count = (full_total / 5).max(1);
    coarse.foliage.instances.leaves.truncate(coarse_count);
    coarse.foliage.instances.source_prefix = coarse_count as f32 / full_total as f32;

    let mut forest2 = ForestRenderer::new(gpu2, STILL_FORMAT);
    forest2
        .add_tree_streaming(&coarse, &family, TreePlacement::new(Vec3::ZERO, 0.0))
        .expect("coarse tree 0");
    forest2
        .add_tree_streaming(
            &coarse,
            &family,
            TreePlacement::new(Vec3::new(24.0, 0.0, 0.0), 0.7),
        )
        .expect("coarse tree 1");
    assert_eq!(
        forest2.trees[1]
            .foliage
            .expect("coarse foliage")
            .resident_count as usize,
        coarse_count
    );
    forest2.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 0.60,
        ..Default::default()
    });
    let before2 = forest2.render(&cam, 320, 180).expect("before coarse->full");
    let before2_lvls = forest2
        .foliage_selector
        .steady
        .read_level_counts(forest2.gpu());
    let mut hero_full = built;
    hero_full.curve.runs.clear();
    hero_full.curve.clusters.clear();
    forest2
        .submit_hero_mesh(1, Arc::new(hero_full))
        .expect("submit full hero mesh over 20% coarse");
    let after2 = forest2.render(&cam, 320, 180).expect("after coarse->full");
    assert!(
        forest2.frame_error().is_none(),
        "{:?}",
        forest2.frame_error()
    );
    assert!(forest2.hero_pool.detail_foliage_span(1).is_some());
    let after2_lvls = forest2
        .foliage_selector
        .steady
        .read_level_counts(forest2.gpu());
    let mut diff2_px = 0usize;
    let mut max2_ch = 0u8;
    for (a, b) in before2
        .rgba
        .chunks_exact(4)
        .zip(after2.rgba.chunks_exact(4))
    {
        let d = (0..4).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0);
        if d > 0 {
            diff2_px += 1;
            max2_ch = max2_ch.max(d);
        }
    }
    assert_eq!(
        diff2_px, 0,
        "20%-coarse -> 100%-full DetailFoliagePage install at detail_blend=0 changed {diff2_px} pixels (max_ch={max2_ch}, inst={}->{}, lvls={before2_lvls:?}->{after2_lvls:?}, total_full={full_total}, span_total={})",
        before2.stats.instances, after2.stats.instances, forest2.trees[1].foliage.unwrap().total_count
    );
}

#[test]
fn cluster_split_boundary_is_visually_continuous_under_wind() {
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_scene(crate::SceneRow {
        sun_azimuth: 138.0,
        sun_elevation: 28.0,
        wind_strength: 0.70,
        wind_gust: 0.55,
        wind_direction: 35.0,
        ..Default::default()
    });
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        hero_ramp: 1.0,
        hero_ramp_rate: 1.0,
        ..Default::default()
    });
    // Hold wind_time fixed with active hierarchical limb/hinge wind so camera
    // motion isolates rendered continuity across the cluster split and
    // ElementBucket morph boundary (S1).
    forest.set_wind_time(2.25);

    let (w, h) = (640, 360);
    let steps = 48usize;
    let mut prev: Option<Vec<u8>> = None;
    let mut mads = Vec::with_capacity(steps);
    let mut first_inst = 0u32;
    let mut last_inst = 0u32;
    let mut saw_coarse = false;
    let mut saw_fine = false;

    for s in 0..steps {
        let u = s as f64 / (steps - 1) as f64;
        // Logarithmic zoom keeps screen-space parallax per step nearly constant
        // so any cluster-split or wind-hinge discontinuity spikes cleanly above
        // the baseline curve.
        let z = 42.0 * (10.0_f64 / 42.0).powf(u);
        let cam = Camera {
            position: Vec3::new(0.0, 4.5, z),
            target: Vec3::new(0.0, 4.5, 0.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.2,
            far: 400.0,
        };
        let still = forest.render(&cam, w, h).expect("wind split frame");
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        assert!(still.has_subject(), "missing oak at z={z}");
        let lvls = forest
            .foliage_selector
            .steady
            .read_level_counts(forest.gpu());
        let fine: u32 = lvls.iter().skip(1).sum();
        if lvls[0] > 0 {
            saw_coarse = true;
        }
        if fine > 0 {
            saw_fine = true;
        }
        if s == 0 {
            first_inst = still.stats.instances;
        }
        last_inst = still.stats.instances;
        if let Some(p) = &prev {
            let n = (w * h) as usize;
            let mut sum = 0.0_f64;
            for px in 0..n {
                let i = px * 4;
                let la = 0.299 * f64::from(p[i])
                    + 0.587 * f64::from(p[i + 1])
                    + 0.114 * f64::from(p[i + 2]);
                let lb = 0.299 * f64::from(still.rgba[i])
                    + 0.587 * f64::from(still.rgba[i + 1])
                    + 0.114 * f64::from(still.rgba[i + 2]);
                sum += (la - lb).abs();
            }
            mads.push(sum / n as f64);
        }
        prev = Some(still.rgba);
    }

    assert!(
        last_inst > first_inst * 2,
        "sweep must traverse cluster split ({first_inst} -> {last_inst})"
    );
    assert!(
        saw_coarse && saw_fine,
        "sweep must traverse ElementBucket levels across split (coarse={saw_coarse}, fine={saw_fine})"
    );
    // Check local continuity (deviation above the linear midpoint of adjacent
    // steps) so smooth zoom-area growth is separated from any single-frame
    // split or wind-hinge discontinuity spike.
    let mut max_spike = 0.0_f64;
    for k in 1..mads.len() - 1 {
        let spike = mads[k] - 0.5 * (mads[k - 1] + mads[k + 1]);
        if spike > max_spike {
            max_spike = spike;
        }
    }
    let max_mad = mads.iter().copied().fold(0.0_f64, f64::max);
    assert!(
        max_spike < 0.50 && max_mad < 7.5,
        "windy cluster split had a visual discontinuity spike: max_spike={max_spike:.4}, max_mad={max_mad:.4}"
    );
}

#[test]
fn fresh_close_view_sizes_output_without_frame_zero_clipping() {
    let Some(gpu) = test_gpu() else {
        return;
    };
    // No two leaves of a cherry are fixed at one point, where the order they
    // are drawn in would show.
    let mut family = Preset::YoshinoCherry.parameters();
    family.skeleton.seed = 42;
    family.age = 50.0;
    let built = mesh::drawn(&family).expect("cherry grew");

    // Place three rows of close cherries (> 64k visible placements) so frame 0 would overflow
    // an underestimated speculative cap on a fresh close view (S6).
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for idx in 0..15 {
        let col = (idx % 5) as f64 - 2.0;
        let row = (idx / 5) as f64;
        forest
            .add_tree(
                &built,
                &family,
                TreePlacement::new(Vec3::new(col * 5.0, 0.0, -row * 6.0), f64::from(idx) * 0.5),
            )
            .expect("close cherry");
    }
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        max_heroes: 15,
        hero_ramp: 1.0,
        hero_ramp_rate: 1.0,
        ..Default::default()
    });
    let cam = Camera {
        position: Vec3::new(0.0, 6.0, 26.0),
        target: Vec3::new(0.0, 5.0, -3.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };

    let f0 = forest.render(&cam, 1280, 720).expect("frame 0");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    let cap0 = forest.foliage_selector.steady.out_packed_capacity();
    let unclamped0 = u64::from(
        forest
            .foliage_selector
            .steady
            .read_unclamped_demand(forest.gpu()),
    );
    let drawn0: u64 = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu())
        .into_iter()
        .map(u64::from)
        .sum();
    assert!(
        unclamped0 > 65_536,
        "test must exceed the 64k threshold to exercise close-view sizing, unclamped demand={unclamped0}"
    );
    assert!(
        cap0 >= unclamped0,
        "frame-0 output buffer ({cap0}) must fit unclamped GPU demand ({unclamped0}) without clipping"
    );
    assert_eq!(
        drawn0, unclamped0,
        "frame-0 drawn instances ({drawn0}) must equal unclamped GPU demand ({unclamped0})"
    );

    // Wait for async readback, then render a stationary frame 1 and verify exact
    // 0-pixel identity (no frame-0 clipping jump after feedback readback).
    let _ = forest
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely());
    forest.foliage_selector.steady.invalidate();
    let f1 = forest.render(&cam, 1280, 720).expect("frame 1");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    let unclamped1 = u64::from(
        forest
            .foliage_selector
            .steady
            .read_unclamped_demand(forest.gpu()),
    );
    assert_eq!(
        unclamped0, unclamped1,
        "stationary close view demand changed ({unclamped0} -> {unclamped1})"
    );
    assert_eq!(
        f0.rgba, f1.rgba,
        "frame 0 and frame 1 of stationary close view must be 0-pixel identical"
    );

    // Frustum-straddling close view (S6): camera aims high through the upper
    // crowns so trunks sit outside the bottom frustum plane while crowns fill
    // the view on a fresh ForestRenderer with zero prior feedback.
    let Some(gpu2) = test_gpu() else {
        return;
    };
    let mut forest2 = ForestRenderer::new(gpu2, STILL_FORMAT);
    for idx in 0..10 {
        let col = (idx % 5) as f64 - 2.0;
        let row = (idx / 5) as f64;
        forest2
            .add_tree(
                &built,
                &family,
                TreePlacement::new(Vec3::new(col * 5.0, 0.0, -row * 6.0), f64::from(idx) * 0.5),
            )
            .expect("straddling cherry");
    }
    forest2.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        max_heroes: 10,
        hero_ramp: 1.0,
        hero_ramp_rate: 1.0,
        ..Default::default()
    });
    // Aim up by half the vertical field so the lower plane cuts the
    // actual crown in half, independent of the specimen's height.
    let crown = crate::submit::crown_of(&built.foliage).expect("leafy cherry");
    let cut = 0.5 * (crown.min.y + crown.max.y);
    let rise = 23.0 * (0.5 * FIELD_OF_VIEW).to_radians().tan();
    let crown_only_cam = Camera {
        position: Vec3::new(0.0, cut, 20.0),
        target: Vec3::new(0.0, cut + rise, -3.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let s0 = forest2
        .render(&crown_only_cam, 1280, 720)
        .expect("straddling frame 0");
    assert!(
        forest2.frame_error().is_none(),
        "{:?}",
        forest2.frame_error()
    );
    let scap0 = forest2.foliage_selector.steady.out_packed_capacity();
    let sunclamped0 = u64::from(
        forest2
            .foliage_selector
            .steady
            .read_unclamped_demand(forest2.gpu()),
    );
    let sdrawn0: u64 = forest2
        .foliage_selector
        .steady
        .read_level_counts(forest2.gpu())
        .into_iter()
        .map(u64::from)
        .sum();
    assert!(
        scap0 >= sunclamped0 && sdrawn0 == sunclamped0 && sunclamped0 > 0,
        "frustum-straddling close view clipped on frame 0: cap={scap0}, unclamped={sunclamped0}, drawn={sdrawn0}"
    );
    let _ = forest2
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely());
    forest2.foliage_selector.steady.invalidate();
    let s1 = forest2
        .render(&crown_only_cam, 1280, 720)
        .expect("straddling frame 1");
    assert_eq!(
        s0.rgba, s1.rgba,
        "frustum-straddling close view frame 0 and frame 1 must be 0-pixel identical"
    );
}

#[test]
fn closely_spaced_disjoint_levels_finish_morph_before_switch() {
    use telperion_core::foliage::{Element, Instances, Level, Reference};

    let Some(gpu) = test_gpu() else {
        return;
    };
    // Disjoint 3-level ladder with deviations [0.10, 0.08, 0.0] (S8):
    // L1 -> L2 switches at `0.08 * scale_px = 0.35` -> `scale_px = 4.375 px/m`.
    // L1 must finish morphing (`lod_morph -> 0`) before `4.375` so L2 enters
    // at `lod_morph -> 1` with matching unmorphed L1 geometry.
    let element = Element {
        positions: vec![
            // L0 (far)
            Vec3::new(-0.2, 0.0, 0.0),
            Vec3::new(0.2, 0.0, 0.0),
            Vec3::new(0.0, 0.4, 0.0),
            // L1 (mid, disjoint)
            Vec3::new(-0.18, 0.0, 0.0),
            Vec3::new(0.18, 0.0, 0.0),
            Vec3::new(0.0, 0.36, 0.0),
            // L2 (fine, disjoint)
            Vec3::new(-0.16, 0.0, 0.0),
            Vec3::new(0.16, 0.0, 0.0),
            Vec3::new(0.0, 0.32, 0.0),
        ],
        coords: vec![0.0; 18],
        indices: vec![6, 7, 8],
        level_indices: vec![0, 1, 2, 3, 4, 5, 6, 7, 8],
        levels: vec![
            Level {
                indices: 0..3,
                deviation: 0.10,
            },
            Level {
                indices: 3..6,
                deviation: 0.08,
            },
            Level {
                indices: 6..9,
                deviation: 0.0,
            },
        ],
        ..Element::default()
    };
    let reference = Reference::spanning(Vec3::new(-1.0, 0.0, -1.0), Vec3::new(1.0, 2.0, 1.0));
    let m = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0,
    ];
    let mut built = mesh::drawn(&Preset::OregonWhiteOak.parameters()).expect("template oak");
    built.curve.runs.clear();
    built.curve.clusters.clear();
    built.foliage = mesh::Foliage {
        element,
        instances: Instances {
            development: Vec::new(),
            scales: Vec::new(),
            reference,
            leaves: vec![reference.pack(&m)],
            thinned: 0,
            source_prefix: 1.0,
            overlap: 0.0,
            sky_visibility: Vec::new(),
        },
    };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest
        .add_tree(
            &built,
            &Preset::OregonWhiteOak.parameters(),
            TreePlacement::new(Vec3::ZERO, 0.0),
        )
        .expect("single-leaf disjoint tree");
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });

    let (w, h) = (320, 180);
    let ppm = crate::select::frame::pixels_per_metre(h as f64, FIELD_OF_VIEW);
    let eval_at = |forest: &mut ForestRenderer, scale_px: f64| -> (Vec<u32>, f32) {
        let d = ppm / scale_px;
        let cam = Camera {
            position: Vec3::new(0.0, 1.0, d),
            target: Vec3::new(0.0, 1.0, 0.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.2,
            far: 400.0,
        };
        let _ = forest.render(&cam, w, h).expect("s8 render");
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        let lvls = forest
            .foliage_selector
            .steady
            .read_level_counts(forest.gpu());
        let packed = forest
            .foliage_selector
            .steady
            .read_packed_leaves(forest.gpu(), 1);
        assert_eq!(packed.len(), 1);
        let morph = ((packed[0][3] >> 16) & 0xFFFF) as f32 / 65535.0;
        (lvls, morph)
    };

    let (lvls_below, morph_below) = eval_at(&mut forest, 4.36);
    assert_eq!(
        (lvls_below[0], lvls_below[1], lvls_below[2]),
        (0, 1, 0),
        "expected L1 just below 4.375 px/m, got {lvls_below:?}"
    );
    assert!(
        morph_below < 0.05,
        "L1 must finish morphing toward unmorphed L1 before switching to L2 at 4.375 px/m, got lod_morph={morph_below}"
    );

    let (lvls_above, morph_above) = eval_at(&mut forest, 4.39);
    assert_eq!(
        (lvls_above[0], lvls_above[1], lvls_above[2]),
        (0, 0, 1),
        "expected L2 just above 4.375 px/m, got {lvls_above:?}"
    );
    assert!(
        morph_above > 0.95,
        "L2 must enter at unmorphed L1 (lod_morph -> 1) right above 4.375 px/m, got lod_morph={morph_above}"
    );

    // Ultra-close strictly decreasing ladder [0.1000001, 0.10, 0.0] (S8):
    // L1's morph band spans [0.35, 0.35000035] px (~3.5e-7 px, still representable
    // in f32). Verify L1 enters near lod_morph = 1 (not snapped to 0) and exits
    // near lod_morph = 0 before L2 enters near lod_morph = 1.
    let Some(gpu2) = test_gpu() else {
        return;
    };
    let mut built2 = built;
    built2.foliage.element.levels[0].deviation = 0.100_000_1;
    built2.foliage.element.levels[1].deviation = 0.10;
    let mut forest2 = ForestRenderer::new(gpu2, STILL_FORMAT);
    forest2
        .add_tree(
            &built2,
            &Preset::OregonWhiteOak.parameters(),
            TreePlacement::new(Vec3::ZERO, 0.0),
        )
        .expect("ultra-close disjoint tree");
    forest2.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    let (lvls_entry, morph_entry) = eval_at(&mut forest2, 3.499_996_8);
    assert_eq!(
        (lvls_entry[0], lvls_entry[1], lvls_entry[2]),
        (0, 1, 0),
        "expected L1 right after entry on [0.1000001, 0.10, 0.0], got {lvls_entry:?}"
    );
    assert!(
        morph_entry > 0.75,
        "L1 must enter smoothly from L0 (not snap to 0) on [0.1000001, 0.10, 0.0], got lod_morph={morph_entry}"
    );
    let (lvls_exit, morph_exit) = eval_at(&mut forest2, 3.499_998_8);
    assert_eq!(
        (lvls_exit[0], lvls_exit[1], lvls_exit[2]),
        (0, 1, 0),
        "expected L1 right before L2 switch on [0.1000001, 0.10, 0.0], got {lvls_exit:?}"
    );
    assert!(
        morph_exit < 0.25,
        "L1 must finish morphing toward unmorphed L1 before L2 switch, got lod_morph={morph_exit}"
    );
    let (lvls_l2, morph_l2) = eval_at(&mut forest2, 3.500_01);
    assert_eq!(
        (lvls_l2[0], lvls_l2[1], lvls_l2[2]),
        (0, 0, 1),
        "expected L2 right after 3.50 px/m on [0.1000001, 0.10, 0.0], got {lvls_l2:?}"
    );
    assert!(
        morph_l2 > 0.95,
        "L2 must enter near unmorphed L1 (lod_morph -> 1), got lod_morph={morph_l2}"
    );

    // Draw-level pruning independence (S8): on [0.10, 0.08, 0.0], an L1
    // instance at 4.374 px/m must have the EXACT same `lod_morph` whether the
    // slot exposes 2 draw levels (`max_draw_level = 1`) or 3 (`max_draw_level = 2`).
    let Some(gpu3) = test_gpu() else {
        return;
    };
    let tight_ref = Reference::spanning(
        Vec3::new(-0.001, 0.999, -0.001),
        Vec3::new(0.001, 1.001, 0.001),
    );
    let mut built3 = built2;
    built3.bounds = telperion_core::surface::Bounds {
        min: tight_ref.min,
        max: tight_ref.min + tight_ref.extent,
    };
    built3.foliage.element.levels[0].deviation = 0.10;
    built3.foliage.element.levels[1].deviation = 0.08;
    built3.foliage.instances = Instances {
        development: Vec::new(),

        scales: Vec::new(),
        reference: tight_ref,
        leaves: vec![tight_ref.pack(&m)],
        thinned: 0,
        source_prefix: 1.0,
        overlap: 0.0,
        sky_visibility: Vec::new(),
    };
    let mut forest3 = ForestRenderer::new(gpu3, STILL_FORMAT);
    forest3
        .add_tree(
            &built3,
            &Preset::OregonWhiteOak.parameters(),
            TreePlacement::new(Vec3::ZERO, 0.0),
        )
        .expect("pruned-level tree");
    forest3.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    let (lvls_two, morph_two) = eval_at(&mut forest3, 4.374);
    assert_eq!(
        forest3.foliage_selector.steady.active_slot_level_counts(),
        vec![2],
        "single tree at 4.374 px/m must prune slot to 2 draw levels"
    );
    assert_eq!((lvls_two[0], lvls_two[1]), (0, 1));
    assert!(
        morph_two < 0.05,
        "pruned 2-level slot must still cap L1 morph band using L2 deviation, got lod_morph={morph_two}"
    );
    // Add a closer second tree sharing the same bucket so the slot now exposes all 3 levels.
    forest3
        .add_tree(
            &built3,
            &Preset::OregonWhiteOak.parameters(),
            TreePlacement::new(Vec3::new(0.0, 0.0, 40.0), 0.0),
        )
        .expect("closer tree exposing L2");
    let d_4374 = ppm / 4.374;
    let cam_4374 = Camera {
        position: Vec3::new(0.0, 1.0, d_4374),
        target: Vec3::new(0.0, 1.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let _ = forest3.render(&cam_4374, w, h).expect("3-level render");
    let lvls_three = forest3
        .foliage_selector
        .steady
        .read_level_counts(forest3.gpu());
    assert_eq!(
        forest3.foliage_selector.steady.active_slot_level_counts(),
        vec![3],
        "closer tree must expose 3 draw levels"
    );
    assert_eq!((lvls_three[0], lvls_three[1], lvls_three[2]), (0, 1, 1));
    let packed_three = forest3
        .foliage_selector
        .steady
        .read_packed_leaves(forest3.gpu(), 2);
    // L1's instance is the first packed leaf (L0 has 0, L1 has 1, L2 has 1).
    let morph_three = ((packed_three[0][3] >> 16) & 0xFFFF) as f32 / 65535.0;
    assert!(
        (morph_two - morph_three).abs() < 1e-4,
        "exposing L2 must not snap L1 lod_morph ({morph_two} vs {morph_three})"
    );

    // Sub-1e-6 deviation ladder [9e-7, 8e-7, 0.0] (S8): band capping must still
    // apply for every positive d_self without a 1e-6 cutoff.
    let Some(gpu4) = test_gpu() else {
        return;
    };
    let mut built4 = built3;
    built4.foliage.element.levels[0].deviation = 9.0e-7;
    built4.foliage.element.levels[1].deviation = 8.0e-7;
    let m_scaled = [
        1000.0, 0.0, 0.0, 0.0, 0.0, 1000.0, 0.0, 0.0, 0.0, 0.0, 1000.0, 0.0, 0.0, 1.0, 0.0, 1.0,
    ];
    built4.foliage.instances = Instances {
        development: Vec::new(),

        scales: Vec::new(),
        reference: tight_ref,
        leaves: vec![tight_ref.pack(&m_scaled)],
        thinned: 0,
        source_prefix: 1.0,
        overlap: 0.0,
        sky_visibility: Vec::new(),
    };
    let mut forest4 = ForestRenderer::new(gpu4, STILL_FORMAT);
    forest4
        .add_tree(
            &built4,
            &Preset::OregonWhiteOak.parameters(),
            TreePlacement::new(Vec3::ZERO, 0.0),
        )
        .expect("tiny-deviation tree");
    forest4.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    // scale = 1000 -> scale_px = 1000 * pixels; switch to L2 at pixels = 437.5.
    let (lvls_tiny_lo, morph_tiny_lo) = eval_at(&mut forest4, 437.0);
    assert_eq!((lvls_tiny_lo[0], lvls_tiny_lo[1]), (0, 1));
    assert!(
        morph_tiny_lo < 0.05,
        "tiny deviation ladder [9e-7, 8e-7, 0.0] must finish morphing before L2 switch, got lod_morph={morph_tiny_lo}"
    );
    let (lvls_tiny_hi, morph_tiny_hi) = eval_at(&mut forest4, 438.0);
    assert_eq!(
        (lvls_tiny_hi[0], lvls_tiny_hi[1], lvls_tiny_hi[2]),
        (0, 0, 1)
    );
    assert!(
        morph_tiny_hi > 0.95,
        "tiny deviation ladder [9e-7, 8e-7, 0.0] must enter L2 near lod_morph=1, got lod_morph={morph_tiny_hi}"
    );
}

/// A leaf as it is, at a place.
fn upright(x: f32, y: f32, z: f32) -> [f32; 16] {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
    ]
}

/// Four leaves at the corners of a square of 2 cm facing along x.
fn corners(x: f32) -> [[f32; 16]; 4] {
    [(-0.01, -0.01), (-0.01, 0.01), (0.01, -0.01), (0.01, 0.01)].map(|(y, z)| upright(x, y, z))
}

#[test]
fn projected_woodland_blade_opens_even_under_a_low_horizon() {
    use telperion_core::foliage::{Element, Instances, Level, Reference};
    let Some(gpu) = test_gpu() else { return };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 8.;
    let mut built = mesh::drawn(&family).unwrap();
    built.curve.runs.clear();
    built.curve.clusters.clear();
    // Four blades on a 2 cm square. At 54 m a single 56 cm blade
    // spans 10.84 pixels horizontally. Its double-scale representative
    // spans over 21 pixels. The smaller group fits in three.
    let mut count = |r: f64| {
        forest.clear();
        forest.scene.bank_side = 1.;
        forest.set_tier_policy(TierPolicy {
            forced: Some(ForestTier::Mid),
            mid_prefix: 1.,
            ..Default::default()
        });
        forest.coarser = 1.;
        let reference =
            Reference::spanning(Vec3::new(53.99, -0.01, -0.01), Vec3::new(54.01, 0.01, 0.01));
        built.foliage = mesh::Foliage {
            element: Element {
                positions: vec![
                    Vec3::new(0., 0., -r),
                    Vec3::new(0., 0., r),
                    Vec3::new(0., r, 0.),
                ],
                coords: vec![0.; 6],
                indices: vec![0, 1, 2],
                level_indices: vec![0, 1, 2],
                levels: vec![Level {
                    indices: 0..3,
                    deviation: 0.,
                }],
                ..Default::default()
            },
            instances: Instances {
                scales: Vec::new(),
                development: vec![],
                reference,
                leaves: corners(54.).map(|m| reference.pack(&m)).to_vec(),
                thinned: 0,
                source_prefix: 1.,
                overlap: 0.,
                sky_visibility: vec![],
            },
        };
        forest
            .add_tree(&built, &family, TreePlacement::new(Vec3::ZERO, 0.))
            .unwrap();
        let cam = Camera {
            position: Vec3::ZERO,
            target: Vec3::new(54., 0., 0.),
            field_of_view: FIELD_OF_VIEW,
            near: 0.2,
            far: 400.,
        };
        forest.render(&cam, 1280, 720).unwrap();
        forest
            .foliage_selector
            .steady
            .read_level_counts(forest.gpu())
            .into_iter()
            .sum::<u32>()
    };
    assert_eq!([count(0.026), count(0.28)], [1, 4]);
}

#[test]
fn detail_page_extending_closer_than_base_bounds_retains_clusters() {
    use std::sync::Arc;
    use telperion_core::foliage::{Element, Instances, Reference};

    let Some(gpu) = test_gpu() else {
        return;
    };
    // Exact S6 streamed-detail-bounds scenario: base leaves sit at x = 10 m
    // from the camera at origin facing +X, while the streamed DetailFoliagePage
    // adds a 4-leaf cluster at x = 1 m (r = 0.0144 m, ppm ≈ 500 px/m).
    // CPU depth bound must use `meta.reference` (not base `tree.leaf_reference`),
    // otherwise CPU sees 0.72 px and omits child jobs while GPU sees 7.2 px and
    // suppresses the parent cluster.
    let r = 0.0144_f64;
    let element = Element {
        positions: vec![
            Vec3::new(-r, 0.0, 0.0),
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(0.0, r, 0.0),
        ],
        coords: vec![0.0; 6],
        indices: vec![0, 1, 2],
        level_indices: vec![0, 1, 2],
        levels: vec![telperion_core::foliage::Level {
            indices: 0..3,
            deviation: 0.0,
        }],
        ..Element::default()
    };
    let leaves = |reference: &Reference, x: f32| corners(x).map(|m| reference.pack(&m)).to_vec();
    let base_ref = Reference::spanning(Vec3::new(9.99, -0.01, -0.01), Vec3::new(10.01, 0.01, 0.01));
    let mut base_built = mesh::drawn(&Preset::OregonWhiteOak.parameters()).expect("template oak");
    base_built.curve.runs.clear();
    base_built.curve.clusters.clear();
    base_built.foliage = mesh::Foliage {
        element: element.clone(),
        instances: Instances {
            development: Vec::new(),
            scales: Vec::new(),
            reference: base_ref,
            leaves: leaves(&base_ref, 10.0),
            thinned: 0,
            source_prefix: 1.0,
            overlap: 0.0,
            sky_visibility: Vec::new(),
        },
    };
    let detail_ref =
        Reference::spanning(Vec3::new(0.99, -0.01, -0.01), Vec3::new(10.01, 0.01, 0.01));
    let mut detail_built = base_built.clone();
    let mut detail_leaves = leaves(&detail_ref, 10.0);
    detail_leaves.extend(leaves(&detail_ref, 1.0));
    detail_built.foliage = mesh::Foliage {
        element,
        instances: Instances {
            development: Vec::new(),
            scales: Vec::new(),
            reference: detail_ref,
            leaves: detail_leaves,
            thinned: 0,
            source_prefix: 1.0,
            overlap: 0.0,
            sky_visibility: Vec::new(),
        },
    };

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let tree_id = forest
        .add_tree_streaming(
            &base_built,
            &Preset::OregonWhiteOak.parameters(),
            TreePlacement::new(Vec3::ZERO, 0.0),
        )
        .expect("streaming tree");
    forest
        .submit_hero_mesh(tree_id, Arc::new(detail_built))
        .expect("submit closer detail page");
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        hero_ramp: 1.0,
        hero_ramp_rate: 1.0,
        ..Default::default()
    });
    // Height 414 gives ppm ≈ 500 px/m.
    let cam = Camera {
        position: Vec3::ZERO,
        target: Vec3::new(10.0, 0.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let _ = forest.render(&cam, 414, 414).expect("detail bounds render");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    let drawn: u32 = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu())
        .into_iter()
        .sum();
    // Two groups 9 m apart are metres wide to the selection: both split.
    assert_eq!(drawn, 8, "every leaf of both clusters must survive");
}

#[test]
fn large_world_coordinate_tree_retains_child_instances_without_pruning_drop() {
    use telperion_core::foliage::{Element, Instances, Reference};

    let Some(gpu) = test_gpu() else {
        return;
    };
    // Exact S6 large-world-coordinate scenario: tree at x = 16_777_217.0,
    // camera at x = 16_777_214.0 facing +X. In f64 the separation is 3 m,
    // whereas in f32 `16_777_217` rounds to `16_777_216` (2 m). With root
    // radius ~0.0144 m and ppm ~ 500 px/m, CPU f64 error (2.4 px) would omit
    // child jobs while GPU f32 error (3.6 px > 2.8 px) suppresses the root,
    // dropping the crown completely unless depth is bounded in shader f32 space.
    let r = 0.0144_f64;
    let element = Element {
        positions: vec![
            Vec3::new(-r, 0.0, 0.0),
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(0.0, r, 0.0),
        ],
        coords: vec![0.0; 6],
        indices: vec![0, 1, 2],
        level_indices: vec![0, 1, 2],
        levels: vec![telperion_core::foliage::Level {
            indices: 0..3,
            deviation: 0.0,
        }],
        ..Element::default()
    };
    let reference =
        Reference::spanning(Vec3::new(-0.01, -0.01, -0.01), Vec3::new(0.01, 0.01, 0.01));
    let mut built = mesh::drawn(&Preset::OregonWhiteOak.parameters()).expect("template oak");
    built.curve.runs.clear();
    built.curve.clusters.clear();
    built.foliage = mesh::Foliage {
        element,
        instances: Instances {
            development: Vec::new(),
            scales: Vec::new(),
            reference,
            leaves: corners(0.0).map(|m| reference.pack(&m)).to_vec(),
            thinned: 0,
            source_prefix: 1.0,
            overlap: 0.0,
            sky_visibility: Vec::new(),
        },
    };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest
        .add_tree(
            &built,
            &Preset::OregonWhiteOak.parameters(),
            TreePlacement::new(Vec3::new(16_777_217.0, 0.0, 0.0), 0.0),
        )
        .expect("far-origin tree");
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    // Viewport height 414 gives ppm = 414 / (2 * tan(22.5 deg)) ≈ 500 px/m.
    let cam = Camera {
        position: Vec3::new(16_777_214.0, 0.0, 0.0),
        target: Vec3::new(16_777_224.0, 0.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    let _ = forest.render(&cam, 414, 414).expect("large-coord render");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    let drawn: u32 = forest
        .foliage_selector
        .steady
        .read_level_counts(forest.gpu())
        .into_iter()
        .sum();
    assert_eq!(
        drawn, 4,
        "all 4 L0 child leaves must survive at x=16_777_217 without CPU/GPU f32 depth mismatch dropping the crown, got {drawn}"
    );

    // Exact S8 large-coordinate draw-level reachability case: tree at
    // x = 16_777_217 with tight bounds, unit-scale leaf, and a two-level
    // ladder [0.00192, 0.0]. Moving camera along +X from 16_777_214.20 to
    // 16_777_214.40 at ppm ≈ 500 keeps GPU f32 camera identical (error 0.48 px),
    // so CPU draw-level reachability must use shader f32 max_pixels and expose
    // L1 with identical lod_morph on both frames (no silhouette jump).
    let Some(gpu2) = test_gpu() else {
        return;
    };
    use telperion_core::foliage::Level;
    let two_lvl_elem = Element {
        positions: vec![
            Vec3::new(-0.01, 0.0, 0.0),
            Vec3::new(0.01, 0.0, 0.0),
            Vec3::new(0.0, 0.02, 0.0),
            Vec3::new(-0.009, 0.0, 0.0),
            Vec3::new(0.009, 0.0, 0.0),
            Vec3::new(0.0, 0.018, 0.0),
        ],
        coords: vec![0.0; 12],
        indices: vec![3, 4, 5],
        level_indices: vec![0, 1, 2, 3, 4, 5],
        levels: vec![
            Level {
                indices: 0..3,
                deviation: 0.00192,
            },
            Level {
                indices: 3..6,
                deviation: 0.0,
            },
        ],
        ..Element::default()
    };
    let tight = Reference::spanning(
        Vec3::new(-0.001, -0.001, -0.001),
        Vec3::new(0.001, 0.001, 0.001),
    );
    let mut built2 = built;
    built2.bounds = telperion_core::surface::Bounds {
        min: tight.min,
        max: tight.min + tight.extent,
    };
    built2.foliage = mesh::Foliage {
        element: two_lvl_elem,
        instances: Instances {
            development: Vec::new(),
            scales: Vec::new(),
            reference: tight,
            leaves: vec![tight.pack(&upright(0.0, 0.0, 0.0))],
            thinned: 0,
            source_prefix: 1.0,
            overlap: 0.0,
            sky_visibility: Vec::new(),
        },
    };
    let mut forest2 = ForestRenderer::new(gpu2, STILL_FORMAT);
    forest2
        .add_tree(
            &built2,
            &Preset::OregonWhiteOak.parameters(),
            TreePlacement::new(Vec3::new(16_777_217.0, 0.0, 0.0), 0.0),
        )
        .expect("far-origin two-level tree");
    forest2.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        mid_prefix: 1.0,
        ..Default::default()
    });
    let eval_cam = |f: &mut ForestRenderer, cam_x: f64| -> (Vec<u32>, f32) {
        let c = Camera {
            position: Vec3::new(cam_x, 0.0, 0.0),
            target: Vec3::new(cam_x + 10.0, 0.0, 0.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.2,
            far: 400.0,
        };
        let _ = f
            .render(&c, 414, 414)
            .expect("large-coord two-level render");
        assert!(f.frame_error().is_none(), "{:?}", f.frame_error());
        let lvls = f.foliage_selector.steady.read_level_counts(f.gpu());
        let packed = f.foliage_selector.steady.read_packed_leaves(f.gpu(), 1);
        assert_eq!(packed.len(), 1);
        let morph = ((packed[0][3] >> 16) & 0xFFFF) as f32 / 65535.0;
        (lvls, morph)
    };
    let (lvls_a, morph_a) = eval_cam(&mut forest2, 16_777_214.20);
    let (lvls_b, morph_b) = eval_cam(&mut forest2, 16_777_214.40);
    assert_eq!(
        (lvls_a[0], lvls_a[1]),
        (0, 1),
        "L1 must already be exposed at cam_x=16_777_214.20 (got {lvls_a:?})"
    );
    assert_eq!(
        (lvls_b[0], lvls_b[1]),
        (0, 1),
        "L1 must stay exposed at cam_x=16_777_214.40 (got {lvls_b:?})"
    );
    assert!(
        (morph_a - morph_b).abs() < 1e-4,
        "identical GPU f32 view at x=16_777_217 must produce identical lod_morph ({morph_a} vs {morph_b})"
    );
}

#[test]
fn reflected_hero_preserves_per_limb_wind_ids() {
    use std::collections::BTreeSet;

    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    forest.set_scene(crate::SceneRow {
        sun_azimuth: 138.0,
        sun_elevation: 28.0,
        wind_strength: 0.70,
        wind_gust: 0.55,
        wind_direction: 35.0,
        ..Default::default()
    });
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        hero_ramp: 1.0,
        hero_ramp_rate: 1.0,
        ..Default::default()
    });
    forest.set_wind_time(1.5);
    let cam = Camera {
        position: Vec3::new(0.0, 5.0, 14.0),
        target: Vec3::new(0.0, 4.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 400.0,
    };
    // Render once to promote the Hero slot and populate `DetailFoliagePage` + `WindPool`.
    let _ = forest.render(&cam, 320, 180).expect("hero promote render");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    assert!(forest.hero_pool.detail_foliage_span(0).is_some());

    // Run a coarsest reflection pass (`force_coarsest = true`, matching `prepare_mirror`)
    // and verify the emitted reflected foliage preserves multiple distinct per-limb IDs
    // instead of collapsing every reflected leaf onto limb 0 (S10).
    let hard_limit = forest.foliage_selector.hard_limit();
    let mut mirror_pass = super::pass::FoliagePassState::new(forest.gpu());
    mirror_pass
        .prepare(
            forest.gpu(),
            &forest.foliage_selector.pipelines,
            &forest.batch,
            &forest.foliage_arena,
            &forest.hero_pool,
            &forest.gpu_table,
            &forest.trees,
            &[(0, 196.0)],
            &[],
            &[],
            forest.revision,
            &cam,
            (320, 180),
            forest.policy,
            forest.coarser,
            true,
            true,
            hard_limit,
        )
        .expect("mirror prepare");
    let mut enc = forest.gpu().encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("test mirror foliage select"),
    });
    mirror_pass.clear_cursor(&mut enc);
    {
        let mut cpass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("test mirror foliage pass"),
            timestamp_writes: None,
        });
        mirror_pass.dispatch(&forest.foliage_selector.pipelines, &mut cpass);
    }
    forest.gpu().submit([enc.finish()]);
    let drawn: u32 = mirror_pass
        .read_level_counts(forest.gpu())
        .into_iter()
        .sum();
    assert!(drawn > 64, "reflected hero must emit foliage, got {drawn}");
    let packed = mirror_pass.read_packed_leaves(forest.gpu(), drawn);
    // Follow the selected node IDs into the same detail page as the
    // draw. The wind limb lives in the low half of its shape word.
    use crate::forest::arena::{ClusterNodeGpu, CrownLeaf};
    let (span, _) = forest.hero_pool.detail_foliage_span(0).unwrap();
    let page = forest.hero_pool.detail_foliage_page(span.page).unwrap();
    let read = |b: &wgpu::Buffer| crate::buffer::read_first(forest.gpu(), b, b.size()).unwrap();
    let nodes = read(page.clusters_buffer().unwrap());
    let leaves = read(page.placements_buffer().unwrap());
    fn at<T: bytemuck::Pod>(bytes: &[u8], i: usize) -> T {
        let size = size_of::<T>();
        bytemuck::pod_read_unaligned(&bytes[i * size..(i + 1) * size])
    }
    let unique_limbs: BTreeSet<u32> = packed
        .iter()
        .map(|w| {
            assert_ne!(w[1] >> 31, 0, "expected the detail page");
            let i = (w[0] & 0x7fff_ffff) as usize;
            let shape = if w[0] >> 31 != 0 {
                at::<ClusterNodeGpu>(&nodes, i).shape
            } else {
                at::<CrownLeaf>(&leaves, i).shape
            };
            shape & 0xffff
        })
        .collect();
    assert!(
        unique_limbs.len() > 4,
        "reflected windy Hero foliage must retain multiple distinct per-limb IDs (got {unique_limbs:?})"
    );
}

#[test]
fn a_conifer_shoot_keeps_its_cover_at_every_step_and_between_them() {
    use crate::forest::arena::{
        build_morph_bundle, f16_abs, handed_over, BucketLevel, GEOMORPH_HI_PX, GEOMORPH_LO_PX,
    };
    use crate::select::frame::pixels_per_metre;

    let mut family = crate::controls::family(Preset::NorwaySpruce);
    family.age = 20.0;
    family.skeleton.seed = 1;
    let built = mesh::drawn(&family).expect("spruce builds");
    let elem = &built.foliage.element;
    assert!(elem.levels.len() >= 4, "spruce must carry 4 LOD levels");

    // Build the exact GPU `MorphBundle` used by `ElementBucket` and `forest_foliage.wgsl`.
    let raw_levels: Vec<BucketLevel> = elem
        .levels
        .iter()
        .map(|l| BucketLevel {
            indices: l.indices.clone(),
            deviation: l.deviation as f32,
        })
        .collect();
    let positions = crate::foliage::positions(elem);
    let normals = crate::foliage::normals(elem);
    let coords = crate::buffer::attributes(&elem.coords, elem.positions.len() * 2).into_owned();
    let sections = elem.anatomy.as_ref().map_or(&[][..], |a| &a.sections);
    let bundle = build_morph_bundle(
        &positions,
        &normals,
        &coords,
        sections,
        &raw_levels,
        &elem.level_indices,
    );
    let v_count = elem.positions.len();

    // Exact CPU mirror of `forest_foliage_select.wgsl` + `forest_foliage.wgsl`
    // (morphed vertex positions).
    let ppm = pixels_per_metre(1080.0, 45.0) as f32;
    let devs: Vec<f32> = elem.levels.iter().map(|l| l.deviation as f32).collect();
    let leaves = &built.foliage.instances.leaves;
    let sizes = leaves.iter().map(|w| f16_abs((w[2] >> 16) as u16));
    let scale = sizes.sum::<f32>() / leaves.len() as f32;

    // Rasterizes the selected and morphed triangles, seen from `side`.
    let green = |lvl: usize, morph: f32, depth: f32, side: f64| -> f64 {
        let px_per_m = f64::from(ppm / depth);
        let range = &bundle.levels[lvl].indices;
        let slice = &bundle.indices[range.start as usize..range.end as usize];
        let disjoint = (bundle.disjoint_mask & (1u32 << lvl)) != 0;
        let (sin, cos) = side.sin_cos();
        let morphed_pt = |vi: usize| -> (f64, f64) {
            let mut p = [
                positions[vi * 3],
                positions[vi * 3 + 1],
                positions[vi * 3 + 2],
            ];
            if lvl > 0 && (morph > 0.0 || disjoint) {
                let mt = bundle.targets[lvl * v_count + vi];
                if mt.pos[3] > 0.5 {
                    let s = handed_over(morph)[1];
                    for k in 0..3 {
                        p[k] = mt.pos[k] + (p[k] - mt.pos[k]) * s;
                    }
                } else if mt.pos[3] < -0.5 {
                    let s = handed_over(morph)[0];
                    for k in 0..3 {
                        p[k] = mt.pos[k] + (p[k] - mt.pos[k]) * s;
                    }
                } else if morph > 0.0 {
                    for k in 0..3 {
                        p[k] = p[k] + (mt.pos[k] - p[k]) * morph;
                    }
                }
            }
            let across = f64::from(p[0]) * cos + f64::from(p[2]) * sin;
            let u = across * f64::from(scale) * px_per_m;
            let y = f64::from(p[1]) * f64::from(scale) * px_per_m;
            (u, y)
        };

        let mut u_min = f64::INFINITY;
        let mut u_max = f64::NEG_INFINITY;
        let mut y_min = f64::INFINITY;
        let mut y_max = f64::NEG_INFINITY;
        let tris: Vec<[(f64, f64); 3]> = slice
            .chunks_exact(3)
            .map(|tri| {
                [tri[0], tri[1], tri[2]].map(|idx| {
                    let (u, y) = morphed_pt(idx as usize);
                    u_min = u_min.min(u);
                    u_max = u_max.max(u);
                    y_min = y_min.min(y);
                    y_max = y_max.max(y);
                    (u, y)
                })
            })
            .collect();
        // The triangles a row of samples can meet.
        let row = |py: f64| -> Vec<[(f64, f64); 3]> {
            let meets = |&&[(_, ay), (_, by), (_, cy)]: &&[(f64, f64); 3]| {
                py >= ay.min(by).min(cy) && py <= ay.max(by).max(cy)
            };
            tris.iter().filter(meets).copied().collect()
        };
        let hit_tri = |row: &[[(f64, f64); 3]], pu: f64, py: f64| -> bool {
            for &[(ax, ay), (bx, by), (cx, cy)] in row {
                if pu < ax.min(bx).min(cx) || pu > ax.max(bx).max(cx) {
                    continue;
                }
                let a2 = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
                if a2.abs() < 1e-12 {
                    continue;
                }
                let inv = 1.0 / a2;
                let w0 = ((bx - pu) * (cy - py) - (by - py) * (cx - pu)) * inv;
                let w1 = ((cx - pu) * (ay - py) - (cy - py) * (ax - pu)) * inv;
                if w0 >= -1e-9 && w1 >= -1e-9 && (1.0 - w0 - w1) >= -1e-9 {
                    return true;
                }
            }
            false
        };

        let iu0 = (u_min - 1.0).floor() as i32;
        let iu1 = (u_max + 1.0).ceil() as i32;
        let iy0 = (y_min - 1.0).floor() as i32;
        let iy1 = (y_max + 1.0).ceil() as i32;
        // Six samples across a pixel read thin needles up to 9 % wrong, and
        // far off a needle is thinner still: 3,000 to a metre of the shoot.
        let phases = (3000.0 / (px_per_m * f64::from(scale)))
            .ceil()
            .clamp(12.0, 200.0) as i32;
        let mut g_hits = 0.0_f64;
        for py_p in 0..phases {
            let oy = (py_p as f64 + 0.5) / phases as f64;
            for iy in iy0..=iy1 {
                let py = iy as f64 + oy;
                let row = row(py);
                for pu_p in 0..phases {
                    let ou = (pu_p as f64 + 0.5) / phases as f64;
                    for iu in iu0..=iu1 {
                        let pu = iu as f64 + ou;
                        if hit_tri(&row, pu, py) {
                            g_hits += 1.0;
                        }
                    }
                }
            }
        }
        g_hits / (phases * phases) as f64
    };

    // Sides of a half turn; from behind, a shoot covers the same.
    const SIDES: usize = 8;
    // Forty distances in even steps of scale, and seven round ones.
    let swept = (0..40).map(|i| 5.0_f32 * 40.0_f32.powf(i as f32 / 39.0));
    let round = [5.0_f32, 15.0, 16.5, 30.0, 50.0, 100.0, 200.0];
    for depth in swept.chain(round) {
        let px = ppm / depth;
        let scale_px = scale * px;
        let mut bucket_lvl = devs.len() - 1;
        for (l, &d) in devs.iter().enumerate() {
            if d * scale_px < GEOMORPH_LO_PX {
                bucket_lvl = l;
                break;
            }
        }
        let morph = if bucket_lvl > 0 {
            let err_prev = devs[bucket_lvl - 1] * scale_px;
            // A band ends where the next finer level's own begins.
            let ratio = devs[bucket_lvl - 1] / devs[bucket_lvl];
            let band_hi = GEOMORPH_HI_PX.min(GEOMORPH_LO_PX * ratio);
            let u = ((err_prev - GEOMORPH_LO_PX) / (band_hi - GEOMORPH_LO_PX)).clamp(0.0, 1.0);
            1.0 - u * u * (3.0 - 2.0 * u)
        } else {
            0.0
        };

        // What it covers of the shoot drawn in full from here, over all sides:
        // the shoots of a crown stand every way, so no one side is what a
        // crown hides.
        let sides = |lvl, morph| {
            std::array::from_fn::<_, SIDES, _>(|i| {
                green(
                    lvl,
                    morph,
                    depth,
                    i as f64 / SIDES as f64 * std::f64::consts::PI,
                )
            })
        };
        let (drawn, full) = (sides(bucket_lvl, morph), sides(devs.len() - 1, 0.0));
        let cover = drawn.iter().sum::<f64>() / full.iter().sum::<f64>();
        if depth >= 30.0 {
            assert_eq!(
                bucket_lvl, 0,
                "Forest NorwaySpruce at {depth} m must use bucket L0 (got L{bucket_lvl})"
            );
        }
        // The simpler shapes keep the full shoot's cover, as the mean over all
        // sides, and so does the fade from one to the next.
        assert!(
            cover >= 0.95,
            "Forest NorwaySpruce at {depth} m (L{bucket_lvl} morph={morph:.2}): {cover:.3} of the full shoot's green"
        );
    }
}

/// At a detail factor of 1 every tree is drawn as before there was one, by its
/// own size and its thinning alone; at 2 half as finely, unless its crown has
/// few leaves or it is a near tree grown large.
#[test]
fn the_detail_factor_spares_crowns_of_few_leaves_and_near_trees() {
    use super::pass::{seen, THINNED_TO_WIDTH};
    use crate::forest::arena::RESIDENT_SHARE;
    let Some(mut forest) = single_oak_forest() else {
        return;
    };
    let policy = TierPolicy::default();
    let tree = &mut forest.trees[0];
    // The far page holds 0.3 of its leaves at the most, a near tree draws all.
    for prefix in [0.0, 0.05, 0.15, 0.2, 0.29, 0.3, 0.7, 1.0] {
        let thinned = (prefix / RESIDENT_SHARE).clamp(1e-4, 1.0);
        let alone = [thinned.powf(THINNED_TO_WIDTH), 1.0];
        tree.active_prefix = prefix;
        for (blend, height) in [0.0, 0.3, 1.0]
            .map(|b| [0.5, 1.0, 1.4, 3.0].map(|h| (b, h)))
            .concat()
        {
            tree.detail_blend = blend;
            tree.norm_px = height * policy.hero_px;
            for leaves in [0, 500, 6_000, 900_000] {
                assert_eq!(seen(tree, leaves as f32, (&policy, 1.0)), alone);
            }
        }
    }
    let mut share = |leaves: u32, blend: f32, height: f64| {
        tree.detail_blend = blend;
        tree.norm_px = height * policy.hero_px;
        seen(tree, leaves as f32, (&policy, 2.0))[1]
    };
    assert_eq!([500, 2_000].map(|n| share(n, 0.0, 1.0)), [1.0; 2]);
    assert_eq!([20_000, 900_000].map(|n| share(n, 0.0, 1.0)), [0.5; 2]);
    let between = [3_000, 6_000, 12_000].map(|n| share(n, 0.0, 1.0));
    assert!(between.is_sorted_by(|a, b| a > b), "{between:?}");
    let nearer = [1.0, 1.5, 2.0].map(|height| share(900_000, 1.0, height));
    assert_eq!(nearer, [0.5, 1.0 / 1.5, 1.0]);
    assert_eq!(share(900_000, 0.0, 3.0), 0.5, "it is not near");
}
