//! Hillside clearing capture (`03-mid-fell-domino.png`, `04-post-fell-regrowth-15yr.png`)
//! and real G2 hardware/botanical metrics:
//! - `dominoNeighborMaxDeflectionDeg` & `recoveryDeg` (real `ForestRenderer` felling Hero slots)
//! - `postFellNeighborLeafAreaGainPct` (real +15 yr `GrowthSession` + `ExternalCanopy` vs unfelled control)
use std::path::Path;
use std::sync::Arc;

use telperion_core::{
    math::Vec3,
    mesh::{GrowthSession, TreeMesh},
    presets::by_identity,
    CrownSummary, Detail, ExternalCanopy, Family,
};
use telperion_render::{
    landscape::{
        landscape_terrain, landscape_undergrowth, terrain_height, ForestMood, LandscapeTree, Stand,
        ROOT_SINK,
    },
    write_png, Camera, FellCut, FellState, ForestRenderer, ForestTier, Gpu, TierPolicy,
    TreePlacement, FIELD_OF_VIEW, STILL_FORMAT,
};

const FRAME_DT: f64 = 1.0 / 60.0;
const FELL_YEAR: u32 = 20;
const REGROWTH_YEARS: u32 = 15;
const RECOVERY_FRAMES: usize = 900; // 15 seconds at 60 Hz

#[derive(Debug, Clone)]
pub struct ClearingMetrics {
    pub domino_max_deflection_deg: f64,
    pub recovery_deg: f64,
    pub mid_fall_tilt_deg: f64,
    pub rest_tilt_deg: f64,
    pub post_fell_leaf_area_gain_pct: f64,
    pub control_leaf_area_m2: f64,
    pub released_leaf_area_m2: f64,
    pub crown_shift_m: f64,
    pub peak_vram_bytes: u64,
}

#[derive(Clone)]
struct ClearingSeed {
    species: &'static str,
    seed: u32,
    planted: u32,
    horizon: u32,
    placement: TreePlacement,
}

fn hillside_site() -> (Vec3, Vec3, Vec3) {
    let grade = |x: f64, z: f64| {
        let dx = terrain_height(x + 1.0, z) - terrain_height(x - 1.0, z);
        let dz = terrain_height(x, z + 1.0) - terrain_height(x, z - 1.0);
        (-0.5 * dx, -0.5 * dz)
    };
    let (x, z) = (0..200)
        .map(|k| (30.0 + f64::from(k), 20.0))
        .find(|&(x, z)| (0.14..0.30).contains(&grade(x, z).0.hypot(grade(x, z).1)))
        .expect("valley hillside with 0.14..0.30 grade");
    let (gx, gz) = grade(x, z);
    let down = Vec3::new(gx, 0.0, gz).normalized();
    let across = Vec3::new(-down.z, 0.0, down.x);
    (Vec3::new(x, 0.0, z), down, across)
}

fn seated(p: Vec3, yaw: f64) -> TreePlacement {
    TreePlacement::new(
        Vec3::new(p.x, terrain_height(p.x, p.z) - ROOT_SINK, p.z),
        yaw,
    )
}

fn make_family(seed: &ClearingSeed) -> Result<Family, String> {
    let mut family = by_identity(seed.species).map_err(|e| e.to_string())?;
    family.skeleton.seed = seed.seed;
    family.age = f64::from(seed.horizon);
    Ok(family)
}

fn world_crown_center(placement: TreePlacement, crown: CrownSummary) -> Vec3 {
    let [x, y, z] = crown.center;
    // Grower coords [x, y, z] (Z up) draw at renderer local [x, z, -y] (Y up).
    placement.world_point(Vec3::new(x, z, -y))
}

struct CompetingRun {
    families: Vec<Family>,
    at_fell: Vec<TreeMesh>,
    after_regrowth: Vec<TreeMesh>,
    neighbor_crown: CrownSummary,
}

fn simulate_clearing(seeds: &[ClearingSeed], fell_dominant: bool) -> Result<CompetingRun, String> {
    let end_year = FELL_YEAR + REGROWTH_YEARS;
    let mut families = Vec::with_capacity(seeds.len());
    let mut sessions = Vec::with_capacity(seeds.len());
    for s in seeds {
        let fam = make_family(s)?;
        let sess = GrowthSession::begin(fam.clone()).map_err(|e| e.to_string())?;
        families.push(fam);
        sessions.push(sess);
    }

    let mut crowns: Vec<Option<CrownSummary>> = vec![None; seeds.len()];
    let mut at_fell = Vec::new();

    for year in 1..=end_year {
        if fell_dominant && year > FELL_YEAR {
            crowns[0] = None;
        }
        for i in 0..seeds.len() {
            if fell_dominant && i == 0 && year > FELL_YEAR {
                continue;
            }
            if year <= seeds[i].planted {
                continue;
            }
            let age = (year - seeds[i].planted).min(seeds[i].horizon);
            let self_p = seeds[i].placement;
            let self_pos = [self_p.position.x, self_p.position.y, self_p.position.z];
            let mut ext = Vec::new();
            for j in 0..seeds.len() {
                if i == j {
                    continue;
                }
                if let Some(summary) = crowns[j] {
                    let nb_p = seeds[j].placement;
                    let nb_pos = [nb_p.position.x, nb_p.position.y, nb_p.position.z];
                    ext.push(ExternalCanopy::from_world(
                        self_pos,
                        self_p.yaw_rad,
                        nb_pos,
                        nb_p.yaw_rad,
                        summary,
                    ));
                }
            }
            sessions[i].set_external_canopies(ext);
            sessions[i]
                .grow_to(f64::from(age))
                .map_err(|e| format!("clearing tree {i} year {year}: {e}"))?;
        }
        for i in 0..seeds.len() {
            if fell_dominant && i == 0 && year > FELL_YEAR {
                crowns[i] = None;
            } else if year > seeds[i].planted {
                crowns[i] = Some(sessions[i].crown_summary());
            }
        }
        if year == FELL_YEAR && fell_dominant {
            at_fell.reserve(seeds.len());
            for (i, sess) in sessions.iter().enumerate() {
                let age = f64::from((year - seeds[i].planted).min(seeds[i].horizon));
                at_fell.push(
                    sess.drawn_with_detail(age, Detail::FULL)
                        .map_err(|e| format!("fell snapshot tree {i}: {e}"))?,
                );
            }
        }
    }

    let mut after_regrowth = Vec::new();
    if fell_dominant {
        after_regrowth.reserve(seeds.len());
        for (i, sess) in sessions.iter().enumerate() {
            let age = if i == 0 {
                f64::from(FELL_YEAR)
            } else {
                f64::from((end_year - seeds[i].planted).min(seeds[i].horizon))
            };
            after_regrowth.push(
                sess.drawn_with_detail(age, Detail::FULL)
                    .map_err(|e| format!("regrowth snapshot tree {i}: {e}"))?,
            );
        }
    }

    let neighbor_crown = crowns[2].ok_or("measured understorey neighbor has no crown summary")?;
    Ok(CompetingRun {
        families,
        at_fell,
        after_regrowth,
        neighbor_crown,
    })
}

/// Runs the controlled +15 yr regrowth competition simulation on CPU (used by
/// fast unit tests).
#[cfg(test)]
pub fn measure_regrowth_competition() -> Result<(f64, f64, f64, f64), String> {
    let (foot, down, across) = hillside_site();
    let seeds = build_clearing_seeds(foot, down, across)?;
    let released = simulate_clearing(&seeds, true)?;
    let control = simulate_clearing(&seeds, false)?;
    let gain_pct =
        100.0 * (released.neighbor_crown.leaf_area / control.neighbor_crown.leaf_area - 1.0);
    let ctrl_w = world_crown_center(seeds[2].placement, control.neighbor_crown);
    let rel_w = world_crown_center(seeds[2].placement, released.neighbor_crown);
    let dist = |p: Vec3| (p.x - foot.x).hypot(p.z - foot.z);
    let shift_m = dist(ctrl_w) - dist(rel_w);
    Ok((
        gain_pct,
        control.neighbor_crown.leaf_area,
        released.neighbor_crown.leaf_area,
        shift_m,
    ))
}

fn build_clearing_seeds(foot: Vec3, down: Vec3, across: Vec3) -> Result<Vec<ClearingSeed>, String> {
    // Measure dominant tree height at FELL_YEAR so the domino partner sits at
    // the exact G2 contact offset (0.62 h downhill, 0.22 h across).
    let mut dom = by_identity("oregon-white-oak").map_err(|e| e.to_string())?;
    dom.skeleton.seed = 9101;
    dom.age = f64::from(FELL_YEAR);
    let dom_mesh = telperion_core::mesh::drawn(&dom).map_err(|e| e.to_string())?;
    let h = dom_mesh.bounds.max.y;

    Ok(vec![
        // 0: Dominant oak felled at FELL_YEAR.
        ClearingSeed {
            species: "oregon-white-oak",
            seed: 9101,
            planted: 0,
            horizon: FELL_YEAR + REGROWTH_YEARS,
            placement: seated(foot, 0.7),
        },
        // 1: Domino partner oak positioned in the fall corridor.
        ClearingSeed {
            species: "oregon-white-oak",
            seed: 9102,
            planted: 0,
            horizon: FELL_YEAR + REGROWTH_YEARS,
            placement: seated(foot + down * (0.62 * h) + across * (0.22 * h), 1.1),
        },
        // 2: Measured understorey birch 2.56 m behind/beside stump (clear sightline).
        ClearingSeed {
            species: "silver-birch",
            seed: 9103,
            planted: 8,
            horizon: FELL_YEAR + REGROWTH_YEARS - 8,
            placement: seated(foot + down * 0.9 - across * 2.4, 2.3),
        },
        // 3: Surging understory Japanese maple uphill-behind stump.
        ClearingSeed {
            species: "japanese-maple",
            seed: 9104,
            planted: 11,
            horizon: FELL_YEAR + REGROWTH_YEARS - 11,
            placement: seated(foot - down * 2.5 - across * 1.8, 4.1),
        },
        // 4: Surging Yoshino cherry sapling beside the clearing edge.
        ClearingSeed {
            species: "yoshino-cherry",
            seed: 9105,
            planted: 12,
            horizon: FELL_YEAR + REGROWTH_YEARS - 12,
            placement: seated(foot + down * 3.1 - across * 3.5, 5.2),
        },
    ])
}

/// Captures `stills/03-mid-fell-domino.png` and `stills/04-post-fell-regrowth-15yr.png`
/// on the real valley hillside and measures real domino deflection, elastic recovery,
/// and controlled +15 yr post-fell neighbor leaf-area gain.
pub fn run_clearing(
    gpu: Gpu,
    stills_dir: &Path,
    size: (u32, u32),
) -> Result<ClearingMetrics, String> {
    let (foot, down, across) = hillside_site();
    let seeds = build_clearing_seeds(foot, down, across)?;
    let released = simulate_clearing(&seeds, true)?;
    let control = simulate_clearing(&seeds, false)?;

    let post_fell_leaf_area_gain_pct =
        100.0 * (released.neighbor_crown.leaf_area / control.neighbor_crown.leaf_area - 1.0);
    let ctrl_w = world_crown_center(seeds[2].placement, control.neighbor_crown);
    let rel_w = world_crown_center(seeds[2].placement, released.neighbor_crown);
    let dist = |p: Vec3| (p.x - foot.x).hypot(p.z - foot.z);
    let crown_shift_m = dist(ctrl_w) - dist(rel_w);

    // Add 3 mature hillside backdrop trees behind the clearing so the valley reads lush.
    let backdrop_specs = [
        (
            "scots-pine",
            9110,
            42.0,
            seated(foot - down * 7.0 - across * 14.0, 0.9),
        ),
        (
            "norway-spruce",
            9111,
            44.0,
            seated(foot + down * 9.0 - across * 16.0, 2.2),
        ),
        (
            "european-beech",
            9112,
            40.0,
            seated(foot - down * 12.0 - across * 10.0, 3.7),
        ),
    ];
    let mut terrain_trees: Vec<LandscapeTree> = seeds
        .iter()
        .map(|s| LandscapeTree {
            stand: Stand::Knoll,
            seed: s.seed,
            age: f64::from(FELL_YEAR),
            position: s.placement.position,
            yaw: s.placement.yaw_rad,
            hero: true,
        })
        .collect();
    for &(_, seed, age, placement) in &backdrop_specs {
        terrain_trees.push(LandscapeTree {
            stand: Stand::Ridge,
            seed,
            age,
            position: placement.position,
            yaw: placement.yaw_rad,
            hero: false,
        });
    }

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let mut calm_summer = ForestMood::preset("summer").map_err(|e| e.to_string())?;
    calm_summer.scene.wind_strength = 0.0;
    calm_summer.scene.wind_gust = 0.0;
    forest.set_mood(calm_summer).map_err(|e| e.to_string())?;
    forest
        .set_terrain(Some(&landscape_terrain(&terrain_trees)))
        .map_err(|e| e.to_string())?;
    forest
        .set_undergrowth(Some(&landscape_undergrowth(&terrain_trees)))
        .map_err(|e| e.to_string())?;
    forest.set_ground_height(Some(Box::new(terrain_height)));
    forest.set_cinema_grade(true);
    forest.set_tier_policy(TierPolicy {
        max_heroes: 16,
        forced: Some(ForestTier::Hero),
        hero_ramp: 1.0,
        hero_ramp_rate: 1.0,
        ..TierPolicy::default()
    });

    for i in 0..seeds.len() {
        let id = forest
            .add_tree_streaming(
                &released.at_fell[i],
                &released.families[i],
                seeds[i].placement,
            )
            .map_err(|e| e.to_string())?;
        forest
            .submit_hero_mesh(id, Arc::new(released.at_fell[i].clone()))
            .map_err(|e| e.to_string())?;
    }
    for &(species, seed, age, placement) in &backdrop_specs {
        let mut fam = by_identity(species).map_err(|e| e.to_string())?;
        fam.skeleton.seed = seed;
        fam.age = age;
        let mesh = telperion_core::mesh::drawn(&fam).map_err(|e| e.to_string())?;
        let id = forest
            .add_tree_streaming(&mesh, &fam, placement)
            .map_err(|e| e.to_string())?;
        forest
            .submit_hero_mesh(id, Arc::new(mesh))
            .map_err(|e| e.to_string())?;
    }

    let height = released.at_fell[0].bounds.max.y;
    let base = seeds[0].placement.position;
    let middle = base + down * (0.4 * height) + Vec3::Y * (0.35 * height);
    let wide_cam = Camera {
        position: middle + across * (1.62 * height) + Vec3::Y * (0.10 * height),
        target: middle,
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 1200.0,
    };

    let frame = forest.frame("clearing settle", size);
    forest.set_wind_time(1.0);
    for _ in 0..20 {
        forest.draw(&wide_cam, size, frame.target());
    }
    if let Some(err) = forest.frame_error() {
        return Err(err);
    }

    forest
        .fell_tree(0, FellCut::default(), wide_cam.position)
        .map_err(|e| e.to_string())?;
    let mut clock = 1.0_f64;
    let mut peak_deflection_deg = 0.0_f64;
    let mut mid_fall_saved = false;
    let mut mid_fall_tilt_deg = 0.0_f64;
    let mut peak_vram_bytes = forest.gpu_bytes().total;

    for _ in 0..3600 {
        forest.step_felling(FRAME_DT);
        clock += FRAME_DT;
        forest.set_wind_time(clock as f32);
        let bend = forest
            .hero_bend_degrees(1)
            .ok_or("Missing neighbour Hero")?;
        peak_deflection_deg = peak_deflection_deg.max(bend);

        if !mid_fall_saved {
            if let Some(st) = forest.felling_states().into_iter().find(|s| s.index == 0) {
                if st.tilt_rad >= 40.0_f64.to_radians() {
                    mid_fall_tilt_deg = st.tilt_rad.to_degrees();
                    let still = forest
                        .render(&wide_cam, size.0, size.1)
                        .map_err(|e| e.to_string())?;
                    if let Some(err) = forest.frame_error() {
                        return Err(err);
                    }
                    peak_vram_bytes = peak_vram_bytes.max(forest.gpu_bytes().total);
                    write_png(&stills_dir.join("03-mid-fell-domino.png"), &still)
                        .map_err(|e| e.to_string())?;
                    mid_fall_saved = true;
                }
            }
        }
        if forest.fell_state(0) == FellState::Resting {
            break;
        }
    }
    if !mid_fall_saved {
        return Err("felled tree never reached 40 deg tilt".into());
    }
    let rest_tilt_deg = forest
        .felling_states()
        .into_iter()
        .find(|s| s.index == 0)
        .map_or(0.0, |s| s.rest_tilt_rad.to_degrees());

    // Measure elastic cantilever recovery over 15 seconds after the log settles.

    let mut recovery_deg = 0.0_f64;
    for _ in 0..RECOVERY_FRAMES {
        clock += FRAME_DT;
        forest.set_wind_time(clock as f32);
        forest.step_felling(FRAME_DT);
        recovery_deg = forest
            .hero_bend_degrees(1)
            .ok_or("Missing recovering Hero")?;
    }

    // Clear the fallen log (leaving the rooted buttress stump) and replace trees 1..=4
    // with their +15 yr regrown crowns in the same clearing.
    let cleared = forest.clear_fallen_logs();
    if cleared != 1 {
        return Err(format!("expected 1 cleared fallen log, got {cleared}"));
    }
    for i in 1..seeds.len() {
        forest
            .update_tree_streaming(
                i,
                &released.after_regrowth[i],
                &released.families[i],
                seeds[i].placement,
            )
            .map_err(|e| e.to_string())?;
        forest
            .submit_hero_mesh(i, Arc::new(released.after_regrowth[i].clone()))
            .map_err(|e| e.to_string())?;
    }
    for _ in 0..20 {
        forest.draw(&wide_cam, size, frame.target());
    }
    let clearing_cam = Camera {
        position: base + across * 6.7 + Vec3::Y * 2.65,
        target: base + Vec3::Y * 1.83,
        ..wide_cam
    };
    let regrowth_still = forest
        .render(&clearing_cam, size.0, size.1)
        .map_err(|e| e.to_string())?;
    if let Some(err) = forest.frame_error() {
        return Err(err);
    }
    peak_vram_bytes = peak_vram_bytes.max(forest.gpu_bytes().total);
    write_png(
        &stills_dir.join("04-post-fell-regrowth-15yr.png"),
        &regrowth_still,
    )
    .map_err(|e| e.to_string())?;

    Ok(ClearingMetrics {
        domino_max_deflection_deg: peak_deflection_deg,
        recovery_deg,
        mid_fall_tilt_deg,
        rest_tilt_deg,
        post_fell_leaf_area_gain_pct,
        control_leaf_area_m2: control.neighbor_crown.leaf_area,
        released_leaf_area_m2: released.neighbor_crown.leaf_area,
        crown_shift_m,
        peak_vram_bytes,
    })
}
