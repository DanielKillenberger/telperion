//! Temporal continuity regression tests on an 8-tree mixed-species grove:
//! - Smooth camera approach across Far -> Mid -> Hero with active wind, Hero
//!   promotion, and Hero eviction (compared against master `a611a38d6` baseline).
//! - Wind-aligned Mid <-> Hero handoff verifying zero double-vision ghosting
//!   during Bayer crossfades and smooth post-crossfade hierarchical wind ease.
//! - Calm prefix sweep verifying continuous leaf emergence (`0 -> scale_inv`).
use crate::common;

use std::path::PathBuf;

use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{
    write_png, Camera, ForestRenderer, ForestTier, SceneRow, Still, TierPolicy, TreePlacement,
    FIELD_OF_VIEW, STILL_FORMAT,
};

fn build_eight_tree_grove() -> Option<ForestRenderer> {
    let gpu = common::gpu()?;
    let specs = [
        (
            Preset::OregonWhiteOak,
            101,
            20.0,
            Vec3::new(-9.0, 0.0, 0.0),
            0.2,
        ),
        (
            Preset::SilverBirch,
            102,
            20.0,
            Vec3::new(8.5, 0.0, -3.0),
            -0.6,
        ),
        (
            Preset::EuropeanBeech,
            103,
            20.0,
            Vec3::new(-3.5, 0.0, -10.0),
            1.1,
        ),
        (
            Preset::NorwaySpruce,
            104,
            20.0,
            Vec3::new(5.0, 0.0, -14.0),
            -1.4,
        ),
        (
            Preset::OregonWhiteOak,
            105,
            19.0,
            Vec3::new(-12.0, 0.0, -18.0),
            0.8,
        ),
        (
            Preset::SilverBirch,
            106,
            21.0,
            Vec3::new(11.0, 0.0, -21.0),
            2.1,
        ),
        (
            Preset::EuropeanBeech,
            107,
            19.0,
            Vec3::new(-2.0, 0.0, -26.0),
            -0.3,
        ),
        (
            Preset::NorwaySpruce,
            108,
            21.0,
            Vec3::new(4.5, 0.0, -30.0),
            1.7,
        ),
    ];
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(SceneRow {
        sun_azimuth: 138.0,
        sun_elevation: 28.0,
        wind_strength: 0.70,
        wind_gust: 0.55,
        wind_direction: 35.0,
        ..Default::default()
    });
    for (preset, seed, age, pos, yaw) in specs {
        let mut family = preset.parameters();
        family.skeleton.seed = seed;
        family.age = age;
        let built = mesh::drawn(&family).expect("grove tree grew");
        forest
            .add_tree(&built, &family, TreePlacement::new(pos, yaw))
            .expect("grove tree placed");
    }
    Some(forest)
}

fn luma(rgba: &[u8], i: usize) -> f64 {
    0.299 * f64::from(rgba[i]) + 0.587 * f64::from(rgba[i + 1]) + 0.114 * f64::from(rgba[i + 2])
}

/// Returns `(mean_abs_luma_delta, jump_pixel_fraction)` between two stills.
fn frame_delta(a: &Still, b: &Still) -> (f64, f64) {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let n = (a.width * a.height) as usize;
    let mut sum = 0.0;
    let mut jumps = 0usize;
    for p in 0..n {
        let i = p * 4;
        let d = (luma(&a.rgba, i) - luma(&b.rgba, i)).abs();
        sum += d;
        if d > 20.0 {
            jumps += 1;
        }
    }
    (sum / n as f64, jumps as f64 / n as f64)
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    let idx = ((sorted.len() as f64 * p).ceil() as usize).clamp(1, sorted.len()) - 1;
    sorted[idx]
}

fn maybe_save_still(dir: &Option<PathBuf>, name: &str, still: &Still) {
    if let Some(dir) = dir {
        let _ = std::fs::create_dir_all(dir);
        write_png(&dir.join(name), still).expect("save continuity still");
    }
}

#[test]
fn eight_tree_approach_far_mid_hero_temporal_continuity() {
    let dump_dir = std::env::var_os("TELPERION_CONTINUITY_STILLS").map(PathBuf::from);
    let steps = 120usize;
    let (w, h) = (320, 180);

    let run_approach =
        |policy: TierPolicy, save: bool| -> Option<(f64, f64, f64, f64, bool, bool, bool, u64)> {
            let mut forest = build_eight_tree_grove()?;
            forest.set_tier_policy(policy);
            let mut prev: Option<Still> = None;
            let mut mads = Vec::with_capacity(steps);
            let mut jumps = Vec::with_capacity(steps);
            let mut saw_all_far = false;
            let mut saw_mid = false;
            let mut saw_hero = false;

            for s in 0..steps {
                let u = s as f64 / (steps - 1) as f64;
                let z = 145.0 * (1.0 - u) + (-14.0) * u;
                let look_z = z - 32.0;
                let cam = Camera {
                    position: Vec3::new((u * 1.5).sin() * 2.0, 5.5 + 3.0 * (1.0 - u), z),
                    target: Vec3::new(0.0, 5.0, look_z),
                    field_of_view: FIELD_OF_VIEW,
                    near: 0.2,
                    far: 800.0,
                };
                forest.set_wind_time(1.5 + s as f32 / 60.0);
                let still = forest.render(&cam, w, h).expect("approach frame renders");
                assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
                let stats = forest.last_stats();
                if s == 0 && stats.far_trees == 8 && stats.mid_trees == 0 && stats.hero_trees == 0 {
                    saw_all_far = true;
                }
                if stats.mid_trees > 0 {
                    saw_mid = true;
                }
                if stats.hero_trees > 0 {
                    saw_hero = true;
                }
                if save && matches!(s, 0 | 40 | 75 | 85 | 95 | 110) {
                    maybe_save_still(&dump_dir, &format!("approach-{s:03}.png"), &still);
                }
                if let Some(p) = &prev {
                    let (mad, jump) = frame_delta(p, &still);
                    mads.push(mad);
                    jumps.push(jump);
                }
                prev = Some(still);
            }
            mads.sort_by(f64::total_cmp);
            jumps.sort_by(f64::total_cmp);
            let mad_mean = mads.iter().sum::<f64>() / mads.len() as f64;
            let mad_p95 = percentile(&mads, 0.95);
            let mad_max = mads.last().copied().unwrap_or(0.0);
            let jump_max = jumps.last().copied().unwrap_or(0.0);
            Some((
                mad_mean,
                mad_p95,
                mad_max,
                jump_max,
                saw_all_far,
                saw_mid,
                saw_hero,
                forest.hero_evictions(),
            ))
        };

    let smooth_policy = TierPolicy {
        max_heroes: 3,
        hero_px: 300.0,
        mid_px: 120.0,
        horizon_px: 35.0,
        mid_prefix: 0.30,
        far_prefix: 0.08,
        horizon_prefix: 0.015,
        hero_hold: 0.80,
        mid_hold: 0.85,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.08,
        ..Default::default()
    };
    let Some((s_mean, s_p95, s_max, s_jmax, saw_far, saw_mid, saw_hero, evictions)) =
        run_approach(smooth_policy, true)
    else {
        return;
    };

    eprintln!(
        "approach smooth: mean={s_mean:.4} p95={s_p95:.4} max={s_max:.4} jmax={s_jmax:.5} evictions={evictions}"
    );
    assert!(
        saw_far && saw_mid && saw_hero && evictions > 0,
        "approach must start all-8 Far ({saw_far}), pass Mid ({saw_mid}), promote Hero ({saw_hero}), and evict resident Heroes ({evictions})"
    );
    // Measured `origin/master` (`a2168913a` / `a611a38d6` code) on this exact
    // 120-step path: mean=3.8757, p95=14.0135, max=15.6630, jmax=0.25938.
    assert!(
        s_mean < 3.8757,
        "approach mean ({s_mean:.4}) must improve over master (3.8757)"
    );
    assert!(
        s_p95 < 14.0135,
        "approach p95 ({s_p95:.4}) must improve over master (14.0135)"
    );
    assert!(
        s_max < 15.6630,
        "approach max ({s_max:.4}) must improve over master (15.6630)"
    );
    assert!(
        s_jmax < 0.25938,
        "approach max jump fraction ({s_jmax:.5}) must improve over master (0.25938)"
    );
}

#[test]
fn mid_to_hero_wind_aligned_handoff_suppresses_ghosting() {
    let Some(mut forest) = build_eight_tree_grove() else {
        return;
    };
    let dump_dir = std::env::var_os("TELPERION_CONTINUITY_STILLS").map(PathBuf::from);
    let (w, h) = (320, 180);
    let static_cam = Camera {
        position: Vec3::new(-2.0, 5.5, 22.0),
        target: Vec3::new(-6.0, 5.0, -2.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 800.0,
    };

    // Establish steady Mid/Far background at strong wind (0.70, gust 0.55) with
    // `max_heroes = 0` so only the promoted Hero trees transition on promotion.
    let base_policy = TierPolicy {
        max_heroes: 0,
        hero_px: 200.0,
        mid_px: 100.0,
        mid_prefix: 0.30,
        far_prefix: 0.08,
        hero_hold: 0.80,
        mid_hold: 0.85,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.08,
        ..Default::default()
    };
    forest.set_tier_policy(base_policy);
    forest.set_wind_time(3.0);
    // Warm up two frames so `FarWindState` settles onto the wind pose.
    let _ = forest.render(&static_cam, w, h).expect("warmup 0");
    forest.set_wind_time(3.0 + 1.0 / 60.0);
    let mid_still = forest.render(&static_cam, w, h).expect("mid baseline");
    maybe_save_still(&dump_dir, "xfade-00-mid.png", &mid_still);

    // Promote foreground trees to Hero and step 36 frames (13-frame Bayer
    // crossfade locked to FarWindState + smooth hierarchical wind ease).
    forest.set_tier_policy(TierPolicy {
        max_heroes: 4,
        ..base_policy
    });
    let mut prev = mid_still;
    let mut xfade_mads = Vec::with_capacity(36);
    let mut xfade_jumps = Vec::with_capacity(36);
    for k in 0..36 {
        forest.set_wind_time(3.0 + (k + 2) as f32 / 60.0);
        let cur = forest.render(&static_cam, w, h).expect("xfade frame");
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        if matches!(k, 4 | 8 | 12 | 24 | 35) {
            maybe_save_still(&dump_dir, &format!("xfade-{:02}.png", k + 1), &cur);
        }
        let (mad, jump) = frame_delta(&prev, &cur);
        xfade_mads.push(mad);
        xfade_jumps.push(jump);
        prev = cur;
    }

    let mut sorted_mad = xfade_mads.clone();
    sorted_mad.sort_by(f64::total_cmp);
    let mut sorted_jump = xfade_jumps.clone();
    sorted_jump.sort_by(f64::total_cmp);
    let max_mad = sorted_mad.last().copied().unwrap_or(0.0);
    let p95_mad = percentile(&sorted_mad, 0.95);
    let max_jump = sorted_jump.last().copied().unwrap_or(0.0);

    eprintln!(
        "static_xfade_wind: p95_mad={p95_mad:.4} max_mad={max_mad:.4} max_jump={max_jump:.5}"
    );
    // Unaligned wind / master crossfade spiked to mad=2.4498, jump=0.04521.
    // With wind-aligned camera + shadow crossfade and decoupled smooth wind
    // release, peak single-frame delta stays well below 1.50 (jump < 0.024).
    assert!(
        max_mad < 1.50,
        "Mid->Hero wind handoff spiked: max_mad={max_mad:.4} (expected < 1.50)"
    );
    assert!(
        max_jump < 0.024,
        "Mid->Hero wind handoff jump fraction spiked: max_jump={max_jump:.5} (expected < 0.024)"
    );
}

#[test]
fn calm_prefix_sweep_smooth_leaf_emergence() {
    let Some(mut forest) = build_eight_tree_grove() else {
        return;
    };
    forest.set_scene(SceneRow {
        sun_azimuth: 138.0,
        sun_elevation: 28.0,
        wind_strength: 0.0,
        ..Default::default()
    });
    let (w, h) = (320, 180);
    let sweep_cam = Camera {
        position: Vec3::new(0.0, 7.0, 58.0),
        target: Vec3::new(0.0, 5.5, -14.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 800.0,
    };
    let mut prev: Option<Still> = None;
    let mut mads = Vec::new();
    let mut jumps = Vec::new();
    for k in 0..=26 {
        let prefix = 0.04 + (0.30 - 0.04) * (k as f32 / 26.0);
        forest.set_tier_policy(TierPolicy {
            forced: Some(ForestTier::Mid),
            mid_prefix: prefix,
            far_prefix: prefix,
            horizon_prefix: prefix,
            ..Default::default()
        });
        let cur = forest.render(&sweep_cam, w, h).expect("sweep frame");
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        if let Some(p) = &prev {
            let (mad, jump) = frame_delta(p, &cur);
            mads.push(mad);
            jumps.push(jump);
        }
        prev = Some(cur);
    }
    mads.sort_by(f64::total_cmp);
    jumps.sort_by(f64::total_cmp);
    let p95 = percentile(&mads, 0.95);
    let max = mads.last().copied().unwrap_or(0.0);
    let jump_p95 = percentile(&jumps, 0.95);
    let jump_max = jumps.last().copied().unwrap_or(0.0);
    eprintln!(
        "calm_prefix_sweep: mad_p95={p95:.4} mad_max={max:.4} jump_p95={jump_p95:.5} jump_max={jump_max:.5}"
    );
    // Master baseline (`a611a38d6`): mad_p95=0.3867, mad_max=0.4450,
    // jump_p95=0.00615, jump_max=0.00786.
    assert!(
        p95 < 0.365,
        "calm prefix sweep p95 delta did not improve over master (0.3867): {p95:.4}"
    );
    assert!(
        jump_p95 < 0.0057,
        "calm prefix sweep p95 jump fraction did not improve over master (0.00615): {jump_p95:.5}"
    );
}

#[test]
fn async_streaming_promotes_in_motion_without_post_stop_pop_burst() {
    use std::{collections::VecDeque, sync::Arc};
    use telperion_core::Detail;

    let Some(gpu) = common::gpu() else { return };
    let coarse_detail = Detail {
        min_wood_radius: 0.014,
        foliage_prefix: 0.30,
    };
    let specs = [
        (
            Preset::OregonWhiteOak,
            101,
            20.0,
            Vec3::new(-6.0, 0.0, 0.0),
            0.2,
        ),
        (
            Preset::SilverBirch,
            102,
            20.0,
            Vec3::new(6.0, 0.0, -3.0),
            -0.6,
        ),
        (
            Preset::EuropeanBeech,
            103,
            20.0,
            Vec3::new(-3.0, 0.0, -10.0),
            1.1,
        ),
        (
            Preset::NorwaySpruce,
            104,
            20.0,
            Vec3::new(4.5, 0.0, -14.0),
            -1.4,
        ),
    ];
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(SceneRow {
        sun_azimuth: 138.0,
        sun_elevation: 28.0,
        wind_strength: 0.0,
        ..Default::default()
    });
    let mut full_meshes = Vec::with_capacity(specs.len());
    for (preset, seed, age, pos, yaw) in specs {
        let mut family = preset.parameters();
        family.skeleton.seed = seed;
        family.age = age;
        let coarse = mesh::drawn_with_detail(&family, coarse_detail).expect("coarse tree");
        let full = Arc::new(mesh::drawn(&family).expect("full tree"));
        forest
            .add_tree_streaming(&coarse, &family, TreePlacement::new(pos, yaw))
            .expect("streamed tree placed");
        full_meshes.push(full);
    }
    forest.set_tier_policy(TierPolicy {
        max_heroes: 4,
        hero_px: 380.0,
        mid_px: 150.0,
        horizon_px: 40.0,
        mid_prefix: 0.30,
        far_prefix: 0.08,
        horizon_prefix: 0.015,
        hero_hold: 0.80,
        mid_hold: 0.85,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.06,
        prewarm: 0.42,
        forced: None,
    });

    let (w, h) = (320, 180);
    // Simulate async Web Worker latency: meshes requested by `wanted_heroes`
    // arrive 6 frames later via `submit_hero_mesh`.
    let worker_latency = 6usize;
    let mut in_flight: VecDeque<(usize, usize)> = VecDeque::new();
    let mut requested = vec![false; specs.len()];
    let mut heroes_promoted_in_motion = 0u32;

    let move_frames = 60usize;
    let stop_frames = 25usize;
    let mut stop_cam = Camera {
        position: Vec3::new(0.0, 5.5, 68.0),
        target: Vec3::new(0.0, 5.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 800.0,
    };
    let mut prev: Option<Still> = None;
    let mut post_stop_mads = Vec::new();
    let mut post_stop_jumps = Vec::new();

    for frame in 0..(move_frames + stop_frames) {
        while in_flight.front().is_some_and(|&(due, _)| due <= frame) {
            let (_, id) = in_flight.pop_front().unwrap();
            forest
                .submit_hero_mesh(id, Arc::clone(&full_meshes[id]))
                .expect("submit streamed hero");
        }
        let cam = if frame < move_frames {
            let u = frame as f64 / (move_frames - 1) as f64;
            let z = 68.0 * (1.0 - u) + 32.0 * u;
            let c = Camera {
                position: Vec3::new(0.0, 5.5, z),
                target: Vec3::new(0.0, 5.0, z - 36.0),
                field_of_view: FIELD_OF_VIEW,
                near: 0.2,
                far: 800.0,
            };
            stop_cam = c;
            c
        } else {
            stop_cam
        };
        // Query current + look-ahead pose just as `landscape.tsx` does.
        for id in forest.wanted_heroes(&cam, (w, h)) {
            if !requested[id] {
                requested[id] = true;
                in_flight.push_back((frame + worker_latency, id));
            }
        }
        if frame < move_frames {
            let ahead_u = ((frame + 12).min(move_frames - 1)) as f64 / (move_frames - 1) as f64;
            let az = 68.0 * (1.0 - ahead_u) + 32.0 * ahead_u;
            let ahead_cam = Camera {
                position: Vec3::new(0.0, 5.5, az),
                target: Vec3::new(0.0, 5.0, az - 36.0),
                ..cam
            };
            for id in forest.wanted_heroes(&ahead_cam, (w, h)) {
                if !requested[id] {
                    requested[id] = true;
                    in_flight.push_back((frame + worker_latency, id));
                }
            }
        }

        let still = forest.render(&cam, w, h).expect("streaming frame renders");
        assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
        let stats = forest.last_stats();
        if frame < move_frames {
            heroes_promoted_in_motion = heroes_promoted_in_motion.max(stats.hero_trees);
        } else if let Some(p) = &prev {
            let (mad, jump) = frame_delta(p, &still);
            post_stop_mads.push(mad);
            post_stop_jumps.push(jump);
        }
        prev = Some(still);
    }

    let max_stop_mad = post_stop_mads.iter().copied().fold(0.0_f64, f64::max);
    let max_stop_jump = post_stop_jumps.iter().copied().fold(0.0_f64, f64::max);
    eprintln!(
        "async_streaming_move_stop: heroes_in_motion={heroes_promoted_in_motion} max_stop_mad={max_stop_mad:.4} max_stop_jump={max_stop_jump:.5}"
    );
    assert!(
        heroes_promoted_in_motion > 0,
        "streamed heroes must promote during motion, not wait until camera stops"
    );
    assert!(
        max_stop_mad < 0.35 && max_stop_jump < 0.005,
        "stopping camera at mid-range must not trigger a post-stop pop burst (mad={max_stop_mad:.4}, jump={max_stop_jump:.5})"
    );
}

/// A prewarmed slot changes residency only. With the camera, sun, visible
/// prefix and wind held still, even a single changed shadow pixel is a pop.
#[test]
fn eight_tree_shadow_is_identical_when_detail_arrives_before_promotion() {
    let Some(gpu) = common::gpu() else { return };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 22.0;
    let mesh = std::sync::Arc::new(mesh::drawn(&family).unwrap());
    // The last tree forces the wide cascade. The first casts into the near one.
    for x in [0.0, -8.0, 8.0, -16.0, 16.0, -24.0, 24.0, 200.0] {
        forest
            .add_tree_streaming(
                &mesh,
                &family,
                TreePlacement::new(Vec3::new(x, 0.0, 0.0), 0.0),
            )
            .unwrap();
    }
    forest.set_scene(SceneRow {
        sun_azimuth: 138.0,
        sun_elevation: 28.0,
        wind_strength: 0.0,
        ..Default::default()
    });
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Mid),
        prewarm: 0.0,
        ..Default::default()
    });
    let camera = Camera {
        position: Vec3::new(0.0, 7.0, 20.0),
        target: Vec3::new(0.0, 2.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 800.0,
    };
    let before = forest.render(&camera, 640, 360).unwrap();
    assert!(before.has_subject());
    forest.submit_hero_mesh(0, mesh).unwrap();
    let after = forest.render(&camera, 640, 360).unwrap();
    assert!(!forest.has_pending_heroes());
    assert_eq!(forest.last_stats().hero_trees, 0);
    let changed = before
        .rgba
        .chunks_exact(4)
        .zip(after.rgba.chunks_exact(4))
        .filter(|(a, b)| a != b)
        .count();
    eprintln!(
        "prewarm shadow changed pixels={changed}, delta={:?}",
        frame_delta(&before, &after)
    );
    assert_eq!(changed, 0);
    assert!(forest.shadow_cached(), "prewarming must preserve both maps");

    // Rebuild the maps with the slot installed. Reusing cached depth alone
    // must not hide a change in which wood or leaves cast into the near map.
    forest.set_tier_policy(TierPolicy {
        prewarm: 0.5,
        ..forest.tier_policy()
    });
    let rebuilt = forest.render(&camera, 640, 360).unwrap();
    assert!(!forest.shadow_cached());
    assert!(
        before.rgba == rebuilt.rgba,
        "rebuilt shadow changed on prewarm"
    );
}
