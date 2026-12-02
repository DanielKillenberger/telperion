//! Fixed-seed continuous parameter walks (`Traits::lerp`) and numeric continuity verification (`fn-382`).

use crate::grow::grow;
use crate::metrics::measure;
use crate::traits::{ModelConstants, Traits};

#[inline]
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Geometric (log-scale) blend for strictly positive multi-decade scale traits.
#[inline]
fn log_mix(a: f64, b: f64, t: f64) -> f64 {
    if a > 0.0 && b > 0.0 {
        a * (b / a).powf(t)
    } else {
        mix(a, b, t)
    }
}

impl Traits {
    /// Linearly interpolate every continuous trait from `a` (`t = 0`) to `b` (`t = 1`).
    /// Returns exact `a` at `t <= 0` and exact `b` at `t >= 1`.
    pub fn lerp(a: &Self, b: &Self, t: f64) -> Self {
        if t <= 0.0 {
            return *a;
        }
        if t >= 1.0 {
            return *b;
        }
        Self {
            rho_dry: mix(a.rho_dry, b.rho_dry, t),
            rho_green: mix(a.rho_green, b.rho_green, t),
            moe_gpa: mix(a.moe_gpa, b.moe_gpa, t),
            working_stress_mpa: mix(a.working_stress_mpa, b.working_stress_mpa, t),
            carbon_fraction: mix(a.carbon_fraction, b.carbon_fraction, t),
            growth_resp: mix(a.growth_resp, b.growth_resp, t),
            sapwood_resp: mix(a.sapwood_resp, b.sapwood_resp, t),
            nsc_cap_frac: mix(a.nsc_cap_frac, b.nsc_cap_frac, t),
            leaf_per_sapwood_lo: mix(a.leaf_per_sapwood_lo, b.leaf_per_sapwood_lo, t),
            leaf_per_sapwood_hi: mix(a.leaf_per_sapwood_hi, b.leaf_per_sapwood_hi, t),
            r_ls_h_lo: mix(a.r_ls_h_lo, b.r_ls_h_lo, t),
            r_ls_h_hi: mix(a.r_ls_h_hi, b.r_ls_h_hi, t),
            sapwood_rings_lo: mix(a.sapwood_rings_lo, b.sapwood_rings_lo, t),
            sapwood_rings_hi: mix(a.sapwood_rings_hi, b.sapwood_rings_hi, t),
            n_sap_y_lo: mix(a.n_sap_y_lo, b.n_sap_y_lo, t),
            n_sap_y_hi: mix(a.n_sap_y_hi, b.n_sap_y_hi, t),
            lma_c: mix(a.lma_c, b.lma_c, t),
            leaf_wet_kg_m2: mix(a.leaf_wet_kg_m2, b.leaf_wet_kg_m2, t),
            leaf_dark_resp_rate: mix(a.leaf_dark_resp_rate, b.leaf_dark_resp_rate, t),
            froot_maint_rate: mix(a.froot_maint_rate, b.froot_maint_rate, t),
            leaf_years: mix(a.leaf_years, b.leaf_years, t),
            p_max: mix(a.p_max, b.p_max, t),
            light_half: mix(a.light_half, b.light_half, t),
            extinction_k: mix(a.extinction_k, b.extinction_k, t),
            fine_root_ratio: mix(a.fine_root_ratio, b.fine_root_ratio, t),
            coarse_root_ratio: mix(a.coarse_root_ratio, b.coarse_root_ratio, t),
            height_scale: mix(a.height_scale, b.height_scale, t),
            shoot_max_m: mix(a.shoot_max_m, b.shoot_max_m, t),
            apical_control: mix(a.apical_control, b.apical_control, t),
            branch_readiness: mix(a.branch_readiness, b.branch_readiness, t),
            pa_step_branch: mix(a.pa_step_branch, b.pa_step_branch, t),
            pa_aging_rate: mix(a.pa_aging_rate, b.pa_aging_rate, t),
            insertion_rad: mix(a.insertion_rad, b.insertion_rad, t),
            insertion_pa_slope: mix(a.insertion_pa_slope, b.insertion_pa_slope, t),
            lateral_angle_target: mix(a.lateral_angle_target, b.lateral_angle_target, t),
            lateral_pitch_hi: mix(a.lateral_pitch_hi, b.lateral_pitch_hi, t),
            tropism: mix(a.tropism, b.tropism, t),
            tropism_hi: mix(a.tropism_hi, b.tropism_hi, t),
            phototropism: mix(a.phototropism, b.phototropism, t),
            wander_rad_per_m: mix(a.wander_rad_per_m, b.wander_rad_per_m, t),
            wander_hi: mix(a.wander_hi, b.wander_hi, t),
            sympodial_abort: mix(a.sympodial_abort, b.sympodial_abort, t),
            phyllotaxis_rad: mix(a.phyllotaxis_rad, b.phyllotaxis_rad, t),
            acrotony_start: mix(a.acrotony_start, b.acrotony_start, t),
            whorl_strength: mix(a.whorl_strength, b.whorl_strength, t),
            lateral_planarity: mix(a.lateral_planarity, b.lateral_planarity, t),
            bough_upturn: mix(a.bough_upturn, b.bough_upturn, t),
            upturn_half_m: mix(a.upturn_half_m, b.upturn_half_m, t),
            twig_radial_scale: mix(a.twig_radial_scale, b.twig_radial_scale, t),
            crown_clear_frac: mix(a.crown_clear_frac, b.crown_clear_frac, t),
            primary_radius_m: log_mix(a.primary_radius_m, b.primary_radius_m, t),
            secondary_growth: mix(a.secondary_growth, b.secondary_growth, t),
            cauline_frac: mix(a.cauline_frac, b.cauline_frac, t),
            rosette_leaf_cap: mix(a.rosette_leaf_cap, b.rosette_leaf_cap, t),
            bud_stock_per_m: mix(a.bud_stock_per_m, b.bud_stock_per_m, t),
            bud_decay_rate: mix(a.bud_decay_rate, b.bud_decay_rate, t),
            fine_shoot_len_m: log_mix(a.fine_shoot_len_m, b.fine_shoot_len_m, t),
            fine_shoot_leaf_m2: log_mix(a.fine_shoot_leaf_m2, b.fine_shoot_leaf_m2, t),
            twig_droop_lo: mix(a.twig_droop_lo, b.twig_droop_lo, t),
            twig_droop_hi: mix(a.twig_droop_hi, b.twig_droop_hi, t),
            twig_reach_m: mix(a.twig_reach_m, b.twig_reach_m, t),
            twig_plagiotropy: mix(a.twig_plagiotropy, b.twig_plagiotropy, t),
            twig_light_seek: mix(a.twig_light_seek, b.twig_light_seek, t),
            twig_fork_prob: mix(a.twig_fork_prob, b.twig_fork_prob, t),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WalkPoint {
    pub t: f64,
    pub alive: bool,
    pub ms: f64,
    pub segs: usize,
    pub height_m: f64,
    pub spread_m: f64,
    pub dbh_cm: f64,
    pub leaf_m2: f64,
    pub max_eps: f64,
}

/// Evaluate one fixed-seed walk point `t in [0, 1]` between `a` and `b`.
pub fn eval_walk_point(
    a: &Traits,
    b: &Traits,
    t: f64,
    mc: &ModelConstants,
    seed: u64,
    age: u32,
) -> WalkPoint {
    let tr = Traits::lerp(a, b, t);
    let tree = grow(&tr, mc, seed, age);
    let m = measure(&tree, seed);
    WalkPoint {
        t,
        alive: tree.alive,
        ms: tree.timings.total_ms,
        segs: m.seg_count,
        height_m: m.height_m,
        spread_m: m.spread_m,
        dbh_cm: m.dbh_cm,
        leaf_m2: m.leaf_area_m2,
        max_eps: tree.max_eps_flow.max(tree.max_eps_stock),
    }
}

/// Relative shift `|x - base| / max(|base|, floor)` for endpoint convergence checks.
pub fn rel_diff(x: f64, base: f64, floor: f64) -> f64 {
    (x - base).abs() / base.abs().max(floor)
}

/// Print numeric walk diagnostics across all four Rung 1B pairs at fixed seed `1001`, age `40`.
pub fn run_walk_report(mc: &ModelConstants) {
    let pairs: [(&str, Traits, Traits); 4] = [
        ("oak->spruce", Traits::oak(), Traits::spruce()),
        ("oak->birch", Traits::oak(), Traits::birch()),
        ("beech->spruce", Traits::beech(), Traits::spruce()),
        ("oak->palm", Traits::oak(), Traits::palm()),
    ];
    let ts = [0.0, 1e-5, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1.0 - 1e-5, 1.0];
    println!("=== Rung 1B Fixed-Seed Walk Continuity (seed 1001, age 40) ===");
    println!("| Pair | t | Alive | ms | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m2) | MaxEps |");
    println!("|---|--:|---|--:|--:|--:|--:|--:|--:|--:|");
    for (name, a, b) in pairs {
        for &t in &ts {
            let p = eval_walk_point(&a, &b, t, mc, 1001, 40);
            println!(
                "| {name:<13} | {:7.5} | {:<5} | {:5.1} | {:5} | {:5.2} | {:8.2} | {:8.1} | {:9.1} | {:7.1e} |",
                p.t, p.alive, p.ms, p.segs, p.height_m, p.spread_m, p.dbh_cm, p.leaf_m2, p.max_eps
            );
        }
    }
}

#[cfg(feature = "stills")]
pub mod walk_stills {
    use std::path::Path;
    use telperion_core::math::Vec3;
    use telperion_core::presets::Preset;
    use telperion_core::surface::Bounds;
    use telperion_core::Family;
    use telperion_render::{
        hero_pose, render, write_png, Gpu, Level, Renderer, View, GROUND_REACH, STILL_FORMAT,
    };

    use crate::adapter::render_stills::{build_full_tree_mesh, SurfaceCfg};
    use crate::foliage_pack::pack::{build_composite_spray, MAX_INSTANCES};
    use crate::grow::grow;
    use crate::traits::{ModelConstants, Traits};

    /// Blend two preset `Family` tables smoothly at `t in [0, 1]` without invoking `telperion_space`.
    pub fn blend_visual_family(id_a: &str, id_b: &str, t: f64) -> Result<Family, String> {
        let mut fa = Preset::from_id(id_a)
            .ok_or_else(|| format!("missing preset `{id_a}`"))?
            .parameters();
        let mut fb = Preset::from_id(id_b)
            .ok_or_else(|| format!("missing preset `{id_b}`"))?
            .parameters();
        fa.space.species = None;
        fb.space.species = None;
        fa.skeleton.seed = 1001;
        fb.skeleton.seed = 1001;
        let mut blended = telperion_core::blend::families(&fa, &fb, t).map_err(|e| e.to_string())?;
        if t > 0.0 && t < 1.0 {
            // Geometric interpolation on multi-decade blade dimensions and linear-light leaf RGB
            // prevents broadleaf->needle size cliffs and blue-grey mid-walk specular/backface overshoots.
            blended.element.length = super::log_mix(fa.element.length, fb.element.length, t);
            blended.element.width = super::log_mix(fa.element.width, fb.element.width, t);
            let (ma, mb, mm) = (&fa.material, &fb.material, &mut blended.material);
            mm.leaf_front_red = super::log_mix(ma.leaf_front_red, mb.leaf_front_red, t);
            mm.leaf_front_green = super::log_mix(ma.leaf_front_green, mb.leaf_front_green, t);
            mm.leaf_front_blue = super::log_mix(ma.leaf_front_blue, mb.leaf_front_blue, t);
            mm.leaf_back_red = super::log_mix(ma.leaf_back_red, mb.leaf_back_red, t);
            mm.leaf_back_green = super::log_mix(ma.leaf_back_green, mb.leaf_back_green, t);
            mm.leaf_back_blue = super::log_mix(ma.leaf_back_blue, mb.leaf_back_blue, t);
            // Attenuate sky-sheen and back-scatter cross-talk across flat/glossy -> needle walks
            // (exact at t=0 and t=1).
            let w0 = (1.0 - t) * (1.0 - t);
            let w1 = t * t;
            mm.diffuse_transmission = w0 * ma.diffuse_transmission + w1 * mb.diffuse_transmission;
            mm.canopy_normal = w0 * ma.canopy_normal + w1 * mb.canopy_normal;
            mm.light_wrap = w0 * ma.light_wrap + w1 * mb.light_wrap;
            mm.cuticle_gloss = w0 * ma.cuticle_gloss + w1 * mb.cuticle_gloss;
            mm.leaf_sheen = w0 * ma.leaf_sheen + w1 * mb.leaf_sheen;
            if fa.element.section_roundness != fb.element.section_roundness {
                let s_flat = 1.0 - blended.element.section_roundness.clamp(0.0, 1.0);
                mm.leaf_front_blue = mm.leaf_front_blue.min(mm.leaf_front_green * (1.0 - 0.45 * s_flat));
                mm.leaf_back_blue = mm.leaf_back_blue.min(mm.leaf_back_green * (1.0 - 0.45 * s_flat));
            }
            // Avoid t^3 frond-volume sag when ramping from 0 rosette fronds to full pinnate palm crown.
            if (fa.canopy.rosette_fronds > 0.0) != (fb.canopy.rosette_fronds > 0.0) {
                let s = if fb.canopy.rosette_fronds > fa.canopy.rosette_fronds {
                    t.sqrt()
                } else {
                    1.0 - (1.0 - t).sqrt()
                };
                blended.canopy.rachis_length = super::mix(fa.canopy.rachis_length, fb.canopy.rachis_length, s);
                blended.canopy.leaflet_count = super::mix(fa.canopy.leaflet_count, fb.canopy.leaflet_count, s);
            }
        }
        Ok(blended)
    }

    pub fn surface_of(f: &Family) -> SurfaceCfg {
        SurfaceCfg {
            lobes: f.surface.lobes,
            lobe_depth: f.surface.lobe_depth,
            twist_rate: f.surface.twist_rate,
            flare_radius: f.surface.flare_radius,
            flare_falloff: f.surface.flare_falloff,
        }
    }

    /// Render 5-frame (`t = 0.0, 0.25, 0.50, 0.75, 1.0`) fixed-seed (`1001`) walk strips for all 4 pairs.
    pub fn render_walk_strips(mc: &ModelConstants, out_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
        let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
        let mut renderer = Renderer::new(gpu, STILL_FORMAT);
        let (width, height) = (720u32, 540u32);
        let aspect = f64::from(width) / f64::from(height);
        let ts = [0.0_f64, 0.25, 0.50, 0.75, 1.0];
        let pairs: [(&str, &str, Traits, &str, Traits, (f64, f64)); 4] = [
            ("oak-spruce", "oregon-white-oak", Traits::oak(), "norway-spruce", Traits::spruce(), (9.5, 16.0)),
            ("oak-birch", "oregon-white-oak", Traits::oak(), "silver-birch", Traits::birch(), (10.0, 18.0)),
            ("beech-spruce", "european-beech", Traits::beech(), "norway-spruce", Traits::spruce(), (9.5, 15.0)),
            ("oak-palm", "oregon-white-oak", Traits::oak(), "date-palm", Traits::palm(), (10.5, 22.0)),
        ];

        println!("=== Rung 1B Walk-Strip Realization & Render (seed 1001, age 40) ===");
        println!("| Pair | t | Grow ms | Realize ms | Total ms | Curve pts | Leaf inst |");
        println!("|---|--:|--:|--:|--:|--:|--:|");
        for (slug, id_a, tr_a, id_b, tr_b, (half_w, frame_h)) in pairs {
            let camera = hero_pose(
                Bounds {
                    min: Vec3::new(-half_w, 0.0, -half_w),
                    max: Vec3::new(half_w, frame_h, half_w),
                },
                aspect,
                GROUND_REACH,
            );
            for (k, &t) in ts.iter().enumerate() {
                let tr = Traits::lerp(&tr_a, &tr_b, t);
                let tree = grow(&tr, mc, 1001, 40);
                let fam = blend_visual_family(id_a, id_b, t)?;
                let surface = surface_of(&fam);
                let raw_elem = telperion_core::pipeline::executor::element(fam.element)
                    .map_err(|e| e.to_string())?;
                let elem = build_composite_spray(raw_elem, 240.0 / (MAX_INSTANCES as f64), &tr);
                let (mesh, real_ms) =
                    build_full_tree_mesh(&tree, &tr, &fam, &surface, elem, true)?;
                renderer.submit_at(&mesh, Level::Chosen).map_err(|e| e.to_string())?;
                renderer.set_family(&fam);
                renderer.set_view(View::Whole);
                let still = render(&mut renderer, &camera, width, height).map_err(|e| e.to_string())?;
                let path = out_dir.join(format!("walk-{slug}-{k}.png"));
                write_png(&path, &still).map_err(|e| e.to_string())?;
                println!(
                    "| {slug:<12} | {:4.2} | {:7.1} | {:10.1} | {:8.1} | {:9} | {:9} |",
                    t,
                    tree.timings.total_ms,
                    real_ms,
                    tree.timings.total_ms + real_ms,
                    mesh.curve.points.len(),
                    mesh.foliage.instances.len()
                );
            }
        }
        Ok(())
    }
}
