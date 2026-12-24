//! GPU integration tests for `ForestRenderer`: multi-tree placement,
//! distance-driven LOD tier transitions and frustum culling, 8-tree unique
//! mixed-species grove (calm and wind), and refusal of non-finite placements.
use telperion_core::{math::Vec3, mesh, presets::Preset, Family};
use telperion_render::{
    Camera, ForestRenderer, Frame, RenderError, SceneRow, Session, Still, TierPolicy,
    TreePlacement, FIELD_OF_VIEW, STILL_FORMAT,
};

mod common;
#[path = "../../telperion-core/tests/shoot_controls/mod.rs"]
mod controls;
use common::gpu;

fn grow(preset: Preset, seed: u32, age: f64) -> (Family, mesh::TreeMesh) {
    let mut family = preset.parameters();
    family.skeleton.seed = seed;
    family.age = age;
    let built = mesh::drawn(&family).expect("tree grew and built mesh");
    (family, built)
}

fn diff_pixels_in_region(a: &Still, b: &Still, x0: u32, x1: u32, y0: u32, y1: u32) -> usize {
    assert_eq!((a.width, a.height), (b.width, b.height));
    let mut changed = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = ((y * a.width + x) * 4) as usize;
            let dr = a.rgba[idx].abs_diff(b.rgba[idx]);
            let dg = a.rgba[idx + 1].abs_diff(b.rgba[idx + 1]);
            let db = a.rgba[idx + 2].abs_diff(b.rgba[idx + 2]);
            if dr.max(dg).max(db) > 3 {
                changed += 1;
            }
        }
    }
    changed
}

fn darkened_pixels_in_region(
    still: &Still,
    empty: &Still,
    x0: u32,
    x1: u32,
    y0: u32,
    y1: u32,
) -> usize {
    assert_eq!((still.width, still.height), (empty.width, empty.height));
    let luma = |s: &Still, idx: usize| -> i32 {
        i32::from(s.rgba[idx]) * 299
            + i32::from(s.rgba[idx + 1]) * 587
            + i32::from(s.rgba[idx + 2]) * 114
    };
    let mut darkened = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = ((y * still.width + x) * 4) as usize;
            if luma(empty, idx) - luma(still, idx) > 10_000 {
                darkened += 1;
            }
        }
    }
    darkened
}

/// With furrows disabled, cavity strength affects only the foot of the
/// trunk. Placing it well above sea level catches absolute-Y contact.
#[test]
fn forest_basal_contact_follows_the_planted_origin() {
    let Some(gpu) = gpu() else { return };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 20.0;
    family.material.ridge_scale = 0.0;
    let tree = mesh::drawn(&family).unwrap();
    let base = Vec3::new(0.0, 20.0, 0.0);
    let camera = Camera {
        position: base + Vec3::new(0.0, 0.42, 1.3),
        target: base + Vec3::new(0.0, 0.42, 0.0),
        field_of_view: 44.0,
        near: 0.05,
        far: 80.0,
    };
    let mut draw = |cavity| {
        forest.clear();
        family.material.cavity_strength = cavity;
        forest
            .add_tree(&tree, &family, TreePlacement::new(base, 0.0))
            .unwrap();
        let still = forest.render(&camera, 128, 128).unwrap();
        assert!(forest.frame_error().is_none());
        still.rgba
    };
    let unshaded = draw(0.0);
    let shaded = draw(1.0);
    let darkened = |rows: std::ops::Range<usize>| {
        let pixels = rows.start * 128 * 4..rows.end * 128 * 4;
        unshaded[pixels.clone()]
            .iter()
            .zip(&shaded[pixels])
            .filter(|(a, b)| a.saturating_sub(**b) > 2)
            .count()
    };
    assert!(darkened(80..128) > 0, "the elevated trunk lost its contact");
    assert_eq!(darkened(0..32), 0, "contact reached up the trunk");
}

#[test]
fn two_placed_trees_occupy_distinct_regions_and_cast_shadows() {
    let Some(gpu) = gpu() else { return };
    let (oak_family, oak_mesh) = grow(Preset::OregonWhiteOak, 11, 16.0);
    let (spruce_family, spruce_mesh) = grow(Preset::NorwaySpruce, 12, 16.0);

    let left_place = TreePlacement::new(Vec3::new(-8.0, 0.0, 0.0), 0.35);
    let right_place = TreePlacement::new(Vec3::new(8.0, 0.0, 0.0), -0.9);
    let left_wb = left_place.world_bounds(oak_mesh.bounds);
    let right_wb = right_place.world_bounds(spruce_mesh.bounds);

    let scene = SceneRow {
        sun_azimuth: 145.0,
        sun_elevation: 32.0,
        ..Default::default()
    };
    let camera = Camera {
        position: Vec3::new(0.0, 7.0, 34.0),
        target: Vec3::new(0.0, 4.5, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(scene);
    assert!(forest.is_empty());
    let empty_still = forest
        .render(&camera, 512, 288)
        .expect("empty forest renders sky and ground");

    assert_eq!(
        forest.add_tree(&oak_mesh, &oak_family, left_place).unwrap(),
        0
    );
    assert_eq!(
        forest
            .add_tree(&spruce_mesh, &spruce_family, right_place)
            .unwrap(),
        1
    );
    assert_eq!(forest.len(), 2);

    let bounds = forest.bounds().expect("combined bounds exist");
    assert!(bounds.min.x <= left_wb.min.x + 1e-9 && bounds.max.x >= right_wb.max.x - 1e-9);
    assert!(bounds.min.y <= left_wb.min.y.min(right_wb.min.y) + 1e-9);
    assert!(bounds.max.y >= left_wb.max.y.max(right_wb.max.y) - 1e-9);

    let frame = Frame::for_forest(&forest, "two trees", (512, 288));
    let stats = forest.draw(&camera, (512, 288), frame.target());
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
    assert_eq!(stats.culled_trees, 0);
    assert_eq!(stats.hero_trees + stats.mid_trees + stats.far_trees, 2);

    // Second calm frame with same sun/camera reuses the cached shadow map.
    let _ = forest.draw(&camera, (512, 288), frame.target());
    assert!(
        forest.shadow_cached(),
        "calm repeat frame should cache shadows"
    );

    let still = forest
        .render(&camera, 512, 288)
        .expect("two-tree forest still renders");
    assert!(still.has_subject());

    let left_changed = diff_pixels_in_region(&still, &empty_still, 0, 256, 0, 288);
    let right_changed = diff_pixels_in_region(&still, &empty_still, 256, 512, 0, 288);
    assert!(
        left_changed > 400,
        "left half should contain the placed oak + shadow, only {left_changed} pixels differed"
    );
    assert!(
        right_changed > 400,
        "right half should contain the placed spruce + shadow, only {right_changed} pixels differed"
    );

    // Lower foreground ground rows should be visibly darkened by both trees' shadows.
    let left_ground_shadow = darkened_pixels_in_region(&still, &empty_still, 0, 256, 205, 288);
    let right_ground_shadow = darkened_pixels_in_region(&still, &empty_still, 256, 512, 205, 288);
    assert!(
        left_ground_shadow > 50,
        "left tree should darken foreground ground with its shadow, only {left_ground_shadow} pixels darkened"
    );
    assert!(
        right_ground_shadow > 50,
        "right tree should darken foreground ground with its shadow, only {right_ground_shadow} pixels darkened"
    );
}

#[test]
fn tier_policy_transitions_hero_mid_far_and_culled() {
    let Some(gpu) = gpu() else { return };
    let (family, mesh) = grow(Preset::OregonWhiteOak, 21, 16.0);
    let full_leaves = mesh.foliage_instances() as u32;
    assert!(full_leaves > 0);

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_tier_policy(TierPolicy::default());
    forest
        .add_tree(&mesh, &family, TreePlacement::default())
        .expect("valid placement");

    let viewport = (1280, 720);
    let b = mesh.bounds;
    let mid_y = 0.5 * (b.min.y + b.max.y);
    let height = (b.max.y - b.min.y).max(1.0);
    // TierPolicy thresholds are normalized to a 1080 px reference viewport height.
    let ref_ppm = 1080.0 / (2.0 * (FIELD_OF_VIEW.to_radians() * 0.5).tan());
    let cam = |position: Vec3, target: Vec3| Camera {
        position,
        target,
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 1_000.0,
    };
    let target = Vec3::new(0.0, mid_y, 0.0);
    let near_z = height * ref_ppm / 600.0;
    let mid_z = height * ref_ppm / 260.0;
    let far_z = height * ref_ppm / 80.0;

    let near_cam = cam(Vec3::new(0.0, mid_y, near_z), target);
    let near_pan = cam(Vec3::new(0.5, mid_y, near_z), target);
    let mid_cam = cam(Vec3::new(0.0, mid_y, mid_z), target);
    let mid_pan = cam(Vec3::new(0.5, mid_y, mid_z), target);
    let far_cam = cam(Vec3::new(0.0, mid_y, far_z), target);
    let far_pan = cam(Vec3::new(0.5, mid_y, far_z), target);
    let away_cam = cam(
        Vec3::new(0.0, mid_y, near_z),
        Vec3::new(0.0, mid_y, near_z + 50.0),
    );

    let frame = forest.frame("tier check", viewport);

    // 1. Near -> Hero (first frame builds shadow map; after Hero budget settles, pan hits cache).
    let hero_stats = forest.draw(&near_cam, viewport, frame.target());
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
    assert_eq!(
        hero_stats.hero_trees, 1,
        "near camera should classify Hero: {hero_stats:?}"
    );
    assert!(!forest.shadow_cached(), "first frame must build shadow map");
    for _ in 0..3 {
        let _ = forest
            .gpu()
            .device
            .poll(wgpu::PollType::wait_indefinitely());
        let _ = forest.draw(&near_cam, viewport, frame.target());
    }
    let _ = forest
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely());
    let hero_pan = forest.draw(&near_pan, viewport, frame.target());
    assert_eq!(hero_pan.hero_trees, 1);
    assert!(
        forest.shadow_cached(),
        "camera pan within Hero tier should reuse cached shadow map"
    );

    // 2. Hero -> Mid transition invalidates shadow cache and reduces foliage prefix.
    let mid_stats = forest.draw(&mid_cam, viewport, frame.target());
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
    assert_eq!(
        mid_stats.mid_trees, 1,
        "mid camera should classify Mid: {mid_stats:?}"
    );
    assert!(
        !forest.shadow_cached(),
        "Hero -> Mid transition must invalidate shadow cache"
    );
    assert!(
        mid_stats.foliage_instances > 0 && mid_stats.foliage_instances < full_leaves,
        "Mid foliage ({}) should be reduced below full crown ({full_leaves})",
        mid_stats.foliage_instances
    );
    let _ = forest.draw(&mid_pan, viewport, frame.target());
    assert!(
        forest.shadow_cached(),
        "camera pan within Mid tier should reuse cached shadow map"
    );

    // 3. Mid -> Far transition invalidates shadow cache and reduces foliage prefix further.
    let far_stats = forest.draw(&far_cam, viewport, frame.target());
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
    assert_eq!(
        far_stats.far_trees, 1,
        "far camera should classify Far: {far_stats:?}"
    );
    assert!(
        !forest.shadow_cached(),
        "Mid -> Far transition must invalidate shadow cache"
    );
    assert!(
        far_stats.foliage_instances > 0
            && far_stats.foliage_instances < mid_stats.foliage_instances,
        "Far foliage ({}) should be strictly less than Mid foliage ({})",
        far_stats.foliage_instances,
        mid_stats.foliage_instances
    );
    let _ = forest.draw(&far_pan, viewport, frame.target());
    assert!(
        forest.shadow_cached(),
        "camera pan within Far tier should reuse cached shadow map"
    );

    // 4. Far -> Culled transition invalidates shadow cache.
    let culled_stats = forest.draw(&away_cam, viewport, frame.target());
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
    assert_eq!(
        culled_stats.culled_trees, 1,
        "turned-away camera should classify Culled: {culled_stats:?}"
    );
    assert!(
        !forest.shadow_cached(),
        "Far -> Culled transition must invalidate shadow cache"
    );
    let _ = forest.draw(&away_cam, viewport, frame.target());
    assert!(
        forest.shadow_cached(),
        "repeat Culled frame should reuse cached shadow map"
    );

    // 5. Culled -> Hero upgrade invalidates shadow cache and renders Hero fine sun shadows.
    let back_hero = forest.draw(&near_cam, viewport, frame.target());
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
    assert_eq!(back_hero.hero_trees, 1);
    assert!(
        !forest.shadow_cached(),
        "Culled -> Hero upgrade must invalidate shadow cache"
    );

    // 6. Active wind updates (including repeated set_wind_time(1.0)) and calm reset invalidate shadows.
    let _ = forest.draw(&mid_cam, viewport, frame.target());
    let _ = forest.draw(&mid_cam, viewport, frame.target());
    assert!(forest.shadow_cached());

    let windy = SceneRow {
        wind_strength: 0.6,
        wind_direction: 30.0,
        wind_gust: 0.6,
        ..Default::default()
    };
    forest.set_scene(windy);
    forest.set_wind_time(1.0);
    let _ = forest.draw(&mid_cam, viewport, frame.target());
    assert!(
        !forest.shadow_cached(),
        "first active wind step must invalidate shadows"
    );
    let _ = forest.draw(&mid_cam, viewport, frame.target());
    assert!(
        forest.shadow_cached(),
        "repeat draw with unchanged wind poses should cache shadows"
    );

    forest.set_wind_time(1.0);
    let _ = forest.draw(&mid_cam, viewport, frame.target());
    assert!(
        !forest.shadow_cached(),
        "repeated set_wind_time(1.0) under active wind must invalidate shadows"
    );

    forest.set_scene(SceneRow::default());
    let _ = forest.draw(&mid_cam, viewport, frame.target());
    assert!(
        !forest.shadow_cached(),
        "resetting wind to calm must invalidate shadows"
    );
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
}

#[test]
fn eight_unique_mixed_trees_render_calm_and_in_wind() {
    let Some(gpu) = gpu() else { return };
    let specs = [
        (Preset::OregonWhiteOak, 1, Vec3::new(-6.0, 0.0, 4.0), 0.2),
        (Preset::OregonWhiteOak, 2, Vec3::new(9.0, 0.0, -8.0), 1.4),
        (Preset::EuropeanBeech, 3, Vec3::new(5.5, 0.0, 5.0), -0.6),
        (Preset::EuropeanBeech, 4, Vec3::new(-11.0, 0.0, -10.0), 2.1),
        (Preset::NorwaySpruce, 5, Vec3::new(-1.5, 0.0, -5.0), 0.8),
        (Preset::NorwaySpruce, 6, Vec3::new(13.0, 0.0, -18.0), -1.7),
        (Preset::SilverBirch, 7, Vec3::new(-14.0, 0.0, 2.0), 0.5),
        (Preset::SilverBirch, 8, Vec3::new(2.0, 0.0, -24.0), 2.8),
    ];

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for (preset, seed, pos, yaw) in specs {
        let (family, mesh) = grow(preset, seed, 14.0);
        forest
            .add_tree(&mesh, &family, TreePlacement::new(pos, yaw))
            .expect("unique grove tree added");
    }
    assert_eq!(forest.len(), 8);

    let camera = Camera {
        position: Vec3::new(0.0, 8.5, 30.0),
        target: Vec3::new(0.0, 5.0, -6.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };

    let calm_row = SceneRow {
        sun_azimuth: 135.0,
        sun_elevation: 36.0,
        wind_strength: 0.0,
        ..Default::default()
    };
    forest.set_scene(calm_row);
    forest.set_wind_time(0.0);
    let calm = forest
        .render(&camera, 640, 360)
        .expect("calm 8-tree grove renders");
    assert!(
        forest.frame_error().is_none(),
        "calm GPU error: {:?}",
        forest.frame_error()
    );
    assert!(calm.has_subject());

    let windy_row = SceneRow {
        wind_strength: 0.6,
        wind_direction: 25.0,
        wind_gust: 0.6,
        ..calm_row
    };
    forest.set_scene(windy_row);
    forest.set_wind_time(1.5);
    let windy = forest
        .render(&camera, 640, 360)
        .expect("windy 8-tree grove renders");
    assert!(
        forest.frame_error().is_none(),
        "windy GPU error: {:?}",
        forest.frame_error()
    );
    assert!(windy.has_subject());

    let changed = diff_pixels_in_region(&calm, &windy, 0, 640, 0, 360);
    assert!(
        changed > 200,
        "windy grove should visibly differ from calm grove, only {changed} pixels changed"
    );

    if let Ok(session) = Session::new(forest.gpu()) {
        let frame = forest.frame("timed grove", (640, 360));
        let _ = forest.draw_timed(&camera, (640, 360), frame.target(), session.timed());
        assert!(
            forest.frame_error().is_none(),
            "timed GPU error: {:?}",
            forest.frame_error()
        );
        session.resolve(forest.gpu());
        let ms = session
            .read_ms(forest.gpu())
            .expect("timestamp readback succeeds");
        assert!(
            ms.iter().all(|v| v.is_finite() && *v >= 0.0),
            "invalid forest GPU timings: {ms:?}"
        );
        assert!(
            ms[0] > 0.0,
            "vegetation pass should record positive GPU time: {ms:?}"
        );
    }
}

#[test]
fn invalid_placement_is_refused() {
    let Some(gpu) = gpu() else { return };
    let (family, mesh) = grow(Preset::OregonWhiteOak, 31, 10.0);
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);

    let bad = [
        TreePlacement::new(Vec3::new(f64::NAN, 0.0, 0.0), 0.0),
        TreePlacement::new(Vec3::new(0.0, f64::INFINITY, 0.0), 0.0),
        TreePlacement::new(Vec3::new(0.0, 0.0, f64::NEG_INFINITY), 0.0),
        TreePlacement::new(Vec3::ZERO, f64::NAN),
        TreePlacement::new(Vec3::ZERO, f64::INFINITY),
    ];
    for placement in bad {
        let err = forest
            .add_tree(&mesh, &family, placement)
            .expect_err("non-finite placement must be refused");
        assert!(
            matches!(err, RenderError::InvalidInput(_)),
            "expected InvalidInput, got {err:?}"
        );
    }
    assert!(forest.is_empty());
    assert!(forest.bounds().is_none());
}

#[test]
fn batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low() {
    let Some(gpu) = gpu() else { return };
    let presets = [
        Preset::OregonWhiteOak,
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::NorwaySpruce,
    ];
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for i in 0..12usize {
        // Hold the element buckets and wood pages fixed across artistic retunes.
        let mut family = controls::family(presets[i % presets.len()]);
        family.skeleton.seed = 200 + i as u32;
        family.age = 12.0;
        let x = ((i % 4) as f64 - 1.5) * 9.0;
        let z = -((i / 4) as f64) * 9.0;
        forest
            .add_tree_recipe(
                family,
                TreePlacement::new(Vec3::new(x, 0.0, z), i as f64 * 0.4),
            )
            .expect("recipe tree added");
    }
    assert_eq!(forest.len(), 12);

    // Force Hero across all 12 visible trees, capped at max_heroes = 2.
    forest.set_tier_policy(TierPolicy {
        max_heroes: 2,
        forced: Some(telperion_render::ForestTier::Hero),
        ..TierPolicy::default()
    });
    let camera = Camera {
        position: Vec3::new(0.0, 9.0, 34.0),
        target: Vec3::new(0.0, 4.0, -9.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };
    let frame = forest.frame("batched cap", (640, 360));
    let stats = forest.draw(&camera, (640, 360), frame.target());
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
    assert_eq!(stats.hero_trees, 2, "Hero count must respect max_heroes=2");
    assert_eq!(
        stats.mid_trees, 10,
        "10 excess Hero candidates must demote cleanly to batched Mid"
    );
    assert!(stats.foliage_instances > 0);

    // Memory breakdown must be populated and sum cleanly.
    let mem = forest.gpu_bytes();
    assert!(mem.wood_arena > 0 && mem.foliage_arena > 0 && mem.gpu_table > 0 && mem.hero_pool > 0);
    assert_eq!(
        mem.total,
        mem.wood_arena
            + mem.foliage_arena
            + mem.gpu_table
            + mem.hero_pool
            + mem.material_atlas
            + mem.post
    );

    // Pure batched Mid draw calls stay tiny (sky + ground + 1 wood page + <= 4 element buckets * 2).
    forest.set_tier_policy(TierPolicy {
        forced: Some(telperion_render::ForestTier::Mid),
        ..TierPolicy::default()
    });
    let mid_stats = forest.draw(&camera, (640, 360), frame.target());
    assert!(forest.frame_error().is_none());
    assert_eq!(mid_stats.mid_trees, 12);
    // Two of them stand by for the nearest oak and the nearest birch: their
    // coarsest leaf, wide enough to keep the crown's cover, stands 0.35 pixels
    // off its outline there, from where the next shape is kept ready too. That
    // is one draw a species, however many trees there are.
    assert!(
        mid_stats.draw_calls <= 16,
        "12 batched Mid trees across 4 species should take <= 16 draw calls, got {}",
        mid_stats.draw_calls
    );

    forest.clear();
    assert!(forest.is_empty());
}

#[test]
fn sixty_four_unique_trees_batch_draws_and_evict_lru_heroes_across_opposite_poses() {
    let Some(gpu) = gpu() else { return };
    let presets = [
        Preset::OregonWhiteOak,
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::NorwaySpruce,
    ];
    let workers = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(8);
    let specs: Vec<(usize, Preset, u32, f64, TreePlacement)> = (0..64usize)
        .map(|i| {
            let row = i / 8;
            let col = i % 8;
            let x = (col as f64 - 3.5) * 12.0;
            let z = (row as f64 - 3.5) * 12.0;
            let preset = presets[(row * 3 + col) % presets.len()];
            let age = 9.0 + (i % 3) as f64;
            (
                i,
                preset,
                500 + i as u32,
                age,
                TreePlacement::new(Vec3::new(x, 0.0, z), (i as f64) * 0.37),
            )
        })
        .collect();

    let chunk_len = specs.len().div_ceil(workers);
    let mut built = Vec::with_capacity(specs.len());
    std::thread::scope(|scope| {
        let handles: Vec<_> = specs
            .chunks(chunk_len)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|&(_, preset, seed, age, placement)| {
                            let (family, mesh) = grow(preset, seed, age);
                            (family, mesh, placement)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for h in handles {
            built.extend(h.join().expect("tree worker finished"));
        }
    });

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for (family, mesh, placement) in built {
        forest
            .add_tree_with_recipe(&mesh, family, placement)
            .expect("unique tree added");
    }
    assert_eq!(forest.len(), 64);

    let max_heroes = 2usize;
    forest.set_tier_policy(TierPolicy {
        max_heroes,
        ..TierPolicy::default()
    });
    let viewport = (320, 180);
    let frame = forest.frame("64-tree forest", viewport);

    // Pose A: south edge looking north into the 8x8 forest; front trees promote to Hero.
    let pose_a = Camera {
        position: Vec3::new(0.0, 2.5, 48.0),
        target: Vec3::new(0.0, 2.5, -20.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };
    let stats_a = forest.draw(&pose_a, viewport, frame.target());
    assert!(
        forest.frame_error().is_none(),
        "pose A GPU error: {:?}",
        forest.frame_error()
    );
    assert!(
        (1..=max_heroes as u32).contains(&stats_a.hero_trees),
        "pose A must promote 1..={max_heroes} Hero trees, got {stats_a:?}"
    );
    assert!(
        stats_a.draw_calls <= 64,
        "64-tree batched draw calls must stay <= 64, got {}",
        stats_a.draw_calls
    );
    assert_eq!(
        stats_a.hero_trees + stats_a.mid_trees + stats_a.far_trees + stats_a.culled_trees,
        64
    );
    let still_a = forest
        .render(&pose_a, viewport.0, viewport.1)
        .expect("pose A renders");
    assert!(still_a.has_subject());
    assert!(still_a
        .rgba
        .chunks_exact(4)
        .any(|px| px[0] > 0 || px[1] > 0 || px[2] > 0));

    // Pose B: opposite north edge looking south, forcing LRU Hero promotion & eviction.
    let pose_b = Camera {
        position: Vec3::new(0.0, 2.5, -48.0),
        target: Vec3::new(0.0, 2.5, 20.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };
    let stats_b = forest.draw(&pose_b, viewport, frame.target());
    assert!(
        forest.frame_error().is_none(),
        "pose B GPU error: {:?}",
        forest.frame_error()
    );
    assert!(
        (1..=max_heroes as u32).contains(&stats_b.hero_trees),
        "pose B must promote 1..={max_heroes} Hero trees, got {stats_b:?}"
    );
    assert!(
        stats_b.draw_calls <= 64,
        "64-tree batched draw calls must stay <= 64, got {}",
        stats_b.draw_calls
    );
    assert_eq!(
        stats_b.hero_trees + stats_b.mid_trees + stats_b.far_trees + stats_b.culled_trees,
        64
    );
    let still_b = forest
        .render(&pose_b, viewport.0, viewport.1)
        .expect("pose B renders");
    assert!(still_b.has_subject());
    assert!(
        diff_pixels_in_region(&still_a, &still_b, 0, viewport.0, 0, viewport.1) > 500,
        "opposite camera poses must produce distinct forest views"
    );

    let mem = forest.gpu_bytes();
    assert!(mem.wood_arena > 0 && mem.foliage_arena > 0 && mem.gpu_table > 0 && mem.hero_pool > 0);
    assert_eq!(
        mem.total,
        mem.wood_arena
            + mem.foliage_arena
            + mem.gpu_table
            + mem.hero_pool
            + mem.material_atlas
            + mem.post
    );
}

#[test]
fn add_tree_preserves_caller_supplied_mesh_on_hero_promotion() {
    let Some(gpu) = gpu() else { return };
    let (family, full_mesh) = grow(Preset::OregonWhiteOak, 77, 14.0);
    let full_count = full_mesh.foliage_instances();
    assert!(
        full_count > 100,
        "full oak should have > 100 leaves, got {full_count}"
    );

    // Caller supplies an edited/seasonal mesh (e.g. a GrowthSession snapshot)
    // with only 12 leaves, while passing the mature `family`.
    let mut custom_mesh = full_mesh.clone();
    custom_mesh.foliage.instances.leaves.truncate(12);
    assert_eq!(custom_mesh.foliage_instances(), 12);

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest
        .add_tree(&custom_mesh, &family, TreePlacement::default())
        .expect("custom mesh added");
    forest.set_tier_policy(TierPolicy {
        forced: Some(telperion_render::ForestTier::Hero),
        ..TierPolicy::default()
    });

    let b = custom_mesh.bounds;
    let mid_y = 0.5 * (b.min.y + b.max.y);
    let camera = Camera {
        position: Vec3::new(0.0, mid_y, 12.0),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };
    let viewport = (1280, 720);
    let frame = forest.frame("custom hero mesh", viewport);
    let stats = forest.draw(&camera, viewport, frame.target());
    assert!(
        forest.frame_error().is_none(),
        "GPU error: {:?}",
        forest.frame_error()
    );
    assert_eq!(stats.hero_trees, 1);
    assert_eq!(
        stats.foliage_instances, 12,
        "Hero promotion must draw the exact caller-supplied mesh (12 leaves), not regenerate {full_count} from family"
    );
}

#[test]
fn streamed_trees_draw_mid_until_submitted_hero_meshes_upload_one_a_frame() {
    use std::sync::Arc;
    use telperion_core::Detail;

    let Some(gpu) = gpu() else { return };
    let (family, full) = grow(Preset::OregonWhiteOak, 77, 14.0);
    let coarse = mesh::drawn_with_detail(
        &family,
        Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.30,
        },
    )
    .expect("coarse mesh");
    assert!(coarse.foliage.instances.source_prefix < 1.0);

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    // Thresholds low enough that both trees want Hero from where the camera stands.
    forest.set_tier_policy(TierPolicy {
        hero_px: 100.0,
        mid_px: 40.0,
        horizon_px: 10.0,
        ..TierPolicy::default()
    });
    let place = |x: f64| TreePlacement::new(Vec3::new(x, 0.0, 0.0), 0.0);
    let a = forest
        .add_tree_streaming(&coarse, &family, place(-4.0))
        .expect("tree a");
    let b = forest
        .add_tree_streaming(&coarse, &family, place(4.0))
        .expect("tree b");

    let bounds = coarse.bounds;
    let mid_y = 0.5 * (bounds.min.y + bounds.max.y);
    let camera = Camera {
        position: Vec3::new(0.0, mid_y, 25.0),
        target: Vec3::new(0.0, mid_y, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };
    let viewport = (1280, 720);
    let frame = forest.frame("streamed heroes", viewport);
    let draw = |forest: &mut ForestRenderer| {
        let stats = forest.draw(&camera, viewport, frame.target());
        assert!(
            forest.frame_error().is_none(),
            "a streamed tree must never be generated inside draw: {:?}",
            forest.frame_error()
        );
        stats
    };

    // Nothing submitted yet: both draw as Mid from their coarse crowns.
    let waiting = draw(&mut forest);
    assert_eq!((waiting.hero_trees, waiting.mid_trees), (0, 2));
    assert!(waiting.foliage_instances > 0);
    let mut wanted = forest.wanted_heroes(&camera, viewport);
    wanted.sort_unstable();
    assert_eq!(wanted, vec![a, b]);

    let err = forest.submit_hero_mesh(99, Arc::new(full.clone()));
    assert!(matches!(err, Err(RenderError::InvalidInput(_))));
    forest.submit_hero_mesh(a, Arc::new(full.clone())).unwrap();
    forest.submit_hero_mesh(b, Arc::new(full)).unwrap();
    assert!(forest.has_pending_heroes());
    assert!(forest.wanted_heroes(&camera, viewport).is_empty());

    // One upload a frame: one Hero now, the other still Mid.
    let first = draw(&mut forest);
    assert_eq!((first.hero_trees, first.mid_trees), (1, 1));
    assert!(forest.has_pending_heroes());

    let second = draw(&mut forest);
    assert_eq!((second.hero_trees, second.mid_trees), (2, 0));
    assert!(!forest.has_pending_heroes());
    assert!(forest.wanted_heroes(&camera, viewport).is_empty());

    forest.clear();
    assert!(!forest.has_pending_heroes());
}

#[test]
fn sculpted_terrain_renders_with_shadows_and_clears_back_to_flat_ground() {
    use telperion_render::landscape::{landscape_terrain, terrain_height, ROOT_SINK};
    let Some(gpu) = gpu() else { return };
    let (family, built) = grow(Preset::SilverBirch, 21, 16.0);
    let (x, z) = (40.0, 20.0);
    let base = Vec3::new(x, terrain_height(x, z) - ROOT_SINK, z);
    let camera = Camera {
        position: Vec3::new(x + 4.0, base.y + 7.0, z + 26.0),
        target: Vec3::new(x, base.y + 4.0, z),
        field_of_view: FIELD_OF_VIEW,
        near: 0.3,
        far: 1200.0,
    };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(telperion_render::landscape::landscape_scene_row());
    forest
        .add_tree_with_recipe(&built, family, TreePlacement::new(base, 0.4))
        .expect("tree placed");
    let flat = forest.render(&camera, 160, 90).expect("flat frame");

    forest
        .set_terrain(Some(&landscape_terrain(&[])))
        .expect("terrain uploaded");
    assert!(forest.has_terrain());
    assert!(forest.gpu_bytes().terrain > 0);
    let sculpted = forest.render(&camera, 160, 90).expect("terrain frame");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    assert!(sculpted.has_subject());
    assert!(
        diff_pixels_in_region(&flat, &sculpted, 0, 160, 45, 90) > 500,
        "the sculpted ground replaced the flat disc"
    );

    forest.set_terrain(None).expect("cleared");
    assert!(!forest.has_terrain());
    assert_eq!(forest.gpu_bytes().terrain, 0);
    let again = forest.render(&camera, 160, 90).expect("flat again");
    assert_eq!(
        diff_pixels_in_region(&flat, &again, 0, 160, 0, 90),
        0,
        "set_terrain(None) restores the flat ground exactly"
    );
}

#[test]
fn flat_meadow_terrain_ignores_valley_coordinates_and_respects_meta_channels() {
    use telperion_render::landscape::{creek_x, landscape_mood_row};
    use telperion_render::TerrainMesh;

    let Some(gpu) = gpu() else { return };
    let flat_mesh = |meta: [f32; 4]| TerrainMesh {
        positions: vec![
            [-80.0, 0.0, -80.0],
            [80.0, 0.0, -80.0],
            [-80.0, 0.0, 80.0],
            [80.0, 0.0, 80.0],
        ],
        normals: vec![[0.0, 1.0, 0.0]; 4],
        meta: vec![meta; 4],
        indices: vec![0, 2, 1, 1, 2, 3],
    };

    // Look directly down at x = creek_x(0.0) where a hardcoded valley creek
    // would otherwise draw blue reflective water and wet dark stone.
    let cx = creek_x(0.0);
    let camera = Camera {
        position: Vec3::new(cx, 18.0, 14.0),
        target: Vec3::new(cx, 0.0, 0.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 500.0,
    };

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(landscape_mood_row("noon").expect("noon mood"));

    // Pure meadow meta = [0, 1, 0, 0]: every ground pixel must render green
    // meadow with zero hardcoded creek or path.
    forest
        .set_terrain(Some(&flat_mesh([0.0, 1.0, 0.0, 0.0])))
        .expect("meadow uploaded");
    let meadow = forest.render(&camera, 160, 90).expect("meadow renders");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());

    let mut green_over_blue = 0usize;
    let mut green_dominant = 0usize;
    let mut total = 0usize;
    for y in 20..80 {
        for x in 20..140 {
            let idx = ((y * 160 + x) * 4) as usize;
            let [r, g, b, _] = [
                meadow.rgba[idx],
                meadow.rgba[idx + 1],
                meadow.rgba[idx + 2],
                meadow.rgba[idx + 3],
            ];
            total += 1;
            if g > b.saturating_add(10) {
                green_over_blue += 1;
            }
            if g > b && g > r {
                green_dominant += 1;
            }
        }
    }
    assert_eq!(
        green_over_blue, total,
        "flat meta=[0,1,0,0] terrain over creek_x(0) must have zero water/stone pixels ({green_over_blue}/{total} with g > b + 10)"
    );
    assert!(
        green_dominant * 100 >= total * 95,
        "flat meta=[0,1,0,0] terrain over creek_x(0) must be overwhelmingly green meadow ({green_dominant}/{total})"
    );

    // Authoritative cover.x = 1.0 (open water) and cover.z = 1.0 (path) must
    // visibly replace meadow paint when requested through meta.
    forest
        .set_terrain(Some(&flat_mesh([1.0, 0.0, 0.0, 0.0])))
        .expect("water uploaded");
    let water = forest.render(&camera, 160, 90).expect("water renders");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    assert!(
        diff_pixels_in_region(&meadow, &water, 20, 140, 20, 80) > 5000,
        "meta.x = 1.0 must render open water in place of meadow"
    );

    forest
        .set_terrain(Some(&flat_mesh([0.0, 1.0, 1.0, 0.0])))
        .expect("path uploaded");
    let path = forest.render(&camera, 160, 90).expect("path renders");
    assert!(forest.frame_error().is_none(), "{:?}", forest.frame_error());
    assert!(
        diff_pixels_in_region(&meadow, &path, 20, 140, 20, 80) > 5000,
        "meta.z = 1.0 must render trodden earth in place of meadow"
    );
}

#[test]
fn promoted_flowers_read_their_bloom_colour() {
    let Some(gpu) = gpu() else { return };
    let (family, mesh) = grow(Preset::YoshinoCherry, 42, 40.);
    let mesh = std::sync::Arc::new(mesh);
    let flowers = &mesh.organ.as_ref().unwrap().instances;
    let direction = Vec3::new(0.35, -0.3, 1.).normalized();
    let target = (0..flowers.len())
        .filter(|&i| !telperion_core::foliage::withered(flowers.leaves[i]))
        .map(|i| flowers.position(i))
        .max_by(|a, b| a.dot(direction).total_cmp(&b.dot(direction)))
        .unwrap();
    let camera = Camera {
        position: target + direction * 0.18,
        target,
        field_of_view: 38.,
        near: 0.001,
        far: 500.,
    };
    let draw = |red: f64, freeze_before_promotion: bool| {
        let mut f = family.clone();
        f.material.bloom_front_red = red;
        f.material.bloom_back_red = red;
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        let placement = TreePlacement::new(Vec3::new(0., 0., 0.), 0.);
        let id = forest.add_tree_streaming(&mesh, &f, placement).unwrap();
        forest.set_lod_frozen(freeze_before_promotion);
        forest.submit_hero_mesh(id, mesh.clone()).unwrap();
        let still = forest.render(&camera, 256, 256).unwrap();
        assert_eq!(forest.last_stats().hero_trees, 1);
        forest.set_lod_frozen(true);
        forest.set_diagnostic_mode(telperion_render::DiagnosticMode::LodTier);
        let diagnostic = forest.render(&camera, 256, 256).unwrap();
        (still, diagnostic)
    };
    let (pale, before) = draw(1., true);
    let (cyan, after) = draw(0., false);
    assert!(diff_pixels_in_region(&pale, &cyan, 0, 256, 0, 256) > 100);
    // The Hero palette replaces even the florets' material, whether the
    // frozen camera arrived before or after the streaming promotion.
    assert!(before.rgba == after.rgba);
}
