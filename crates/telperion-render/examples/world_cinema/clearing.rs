//! Hillside clearing capture (`03-mid-fell-domino.png`, `04-post-fell-regrowth-15yr.png`)
//! and real G2 hardware/botanical metrics:
//! - `dominoNeighborMaxDeflectionDeg` & `recoveryDeg` (real `ForestRenderer` felling + `WindSolver`)
//! - `postFellNeighborLeafAreaGainPct` (real +15 yr `GrowthSession` + `ExternalCanopy` vs unfelled control)
use std::path::Path;
use std::sync::Arc;

use telperion_core::{
    math::Vec3,
    presets::by_identity,
    wind::{Contact, LimbPose, WindSolver},
};
use telperion_render::{
    landscape::{
        landscape_terrain, landscape_undergrowth, terrain_height, ForestMood, LandscapeTree, Stand,
    },
    write_png, Camera, FellCut, FellSphere, FellState, ForestRenderer, ForestTier, Gpu, TierPolicy,
    TreePlacement, FIELD_OF_VIEW, STILL_FORMAT,
};

use super::competition::{
    build_clearing_seeds, hillside_site, run_regrowth_comparison, seated, FELL_YEAR,
};

const FRAME_DT: f64 = 1.0 / 60.0;
/// Matches `felling::PUSH_PER_SPEED` in `telperion-render`.
const PUSH_PER_SPEED: f32 = 0.35;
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

fn max_bend_deg(poses: &[LimbPose]) -> f64 {
    poses
        .iter()
        .map(|p| {
            p.bend[..3]
                .iter()
                .map(|&b| f64::from(b).powi(2))
                .sum::<f64>()
        })
        .fold(0.0, f64::max)
        .sqrt()
        .to_degrees()
}

fn local_fell_contacts(placement: &TreePlacement, spheres: &[FellSphere]) -> Vec<Contact> {
    spheres
        .iter()
        .filter_map(|s| {
            let push = s.velocity.map(|v| v * PUSH_PER_SPEED);
            Contact::new(s.centre, s.radius, push).ok().map(|c| {
                c.in_frame(
                    |p| placement.local_point(p),
                    |d| placement.local_direction(d),
                )
            })
        })
        .collect()
}

/// Runs the controlled +15 yr regrowth competition simulation on CPU (used by
/// fast unit tests).
#[cfg(test)]
pub fn measure_regrowth_competition() -> Result<(f64, f64, f64, f64), String> {
    let (foot, down, across) = hillside_site();
    let seeds = build_clearing_seeds(foot, down, across)?;
    let cmp = run_regrowth_comparison(foot, &seeds)?;
    Ok((
        cmp.leaf_area_gain_pct,
        cmp.control_leaf_area_m2,
        cmp.released_leaf_area_m2,
        cmp.crown_shift_m,
    ))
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
    let cmp = run_regrowth_comparison(foot, &seeds)?;
    let released = cmp.released;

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
        position: middle + across * (1.85 * height) + Vec3::Y * (0.25 * height),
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

    // Mirror Tree 1's Hero WindSolver identically to measure exact limb bend degrees.
    let mut domino_solver = WindSolver::default();
    domino_solver.set_tree(
        &released.at_fell[1].curve,
        released.at_fell[1].motion,
        released.at_fell[1].bounds,
        None,
        None,
    );
    let neighbor_place = seeds[1].placement;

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
        let local = local_fell_contacts(&neighbor_place, forest.felling_contacts());
        domino_solver.set_contacts(&local);
        domino_solver.advance_lagged(clock as f32, 0.0, 0.0, 0.0, 0.0);
        peak_deflection_deg = peak_deflection_deg.max(max_bend_deg(domino_solver.poses()));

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
    domino_solver.set_contacts(&[]);
    let mut recovery_deg = 0.0_f64;
    for _ in 0..RECOVERY_FRAMES {
        clock += FRAME_DT;
        forest.set_wind_time(clock as f32);
        domino_solver.advance_lagged(clock as f32, 0.0, 0.0, 0.0, 0.0);
        recovery_deg = max_bend_deg(domino_solver.poses());
    }

    // Clear the fallen log (leaving the rooted buttress stump) and replace trees 1..=4
    // with their +15 yr regrown crowns from the exact same camera.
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
    let regrowth_still = forest
        .render(&wide_cam, size.0, size.1)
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
        post_fell_leaf_area_gain_pct: cmp.leaf_area_gain_pct,
        control_leaf_area_m2: cmp.control_leaf_area_m2,
        released_leaf_area_m2: cmp.released_leaf_area_m2,
        crown_shift_m: cmp.crown_shift_m,
        peak_vram_bytes,
    })
}
