//! Pass 1 light deposit collection and Pass 2a/2b summer assimilation, turnover,
//! bud decay, apex retirement, cohort aging, and shedding of limbs in debt.

use super::arena::{mark_main_stem, Arena, Cohort, FlatCohorts, FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
use super::light::LightField;
use super::mechanics::AnnualSnapshot;
use super::rng::{key_mix, unit_f64, V3};
use super::traits::{whole_shoots, ModelConstants, Traits};
use crate::math::Transcendental;

const TAG_RENEW_DRAW: u64 = 0x5245_4E45;
const TAG_KEEP_DRAW: u64 = 0x4B45_4550;

/// Pass 1 light deposit collection (carried cauline midpoints + continuous apical rosette ring).
pub fn collect_light_deposits(
    arena: &Arena,
    traits: &Traits,
    mc: &ModelConstants,
    deposits: &mut Vec<(V3, f64)>,
) -> f64 {
    collect_deposits_inner(arena, None, traits, mc, 1.0, deposits)
}

/// Conversion-time deposits follow the actual seated segments,
/// scaled by `area_scale` (e.g. `season.leaf_keep * season.leaf_scale^2`, `1.0` at mature summer).
pub(super) fn collect_sagged_light_deposits(
    arena: &Arena,
    span: &dyn Fn(usize) -> Option<(V3, V3)>,
    traits: &Traits,
    mc: &ModelConstants,
    area_scale: f64,
    deposits: &mut Vec<(V3, f64)>,
) {
    let _ = collect_deposits_inner(arena, Some(span), traits, mc, area_scale, deposits);
}

fn collect_deposits_inner(
    arena: &Arena,
    pose: Option<&dyn Fn(usize) -> Option<(V3, V3)>>,
    traits: &Traits,
    mc: &ModelConstants,
    area_scale: f64,
    deposits: &mut Vec<(V3, f64)>,
) -> f64 {
    deposits.clear();
    if area_scale <= 0.0 {
        return 0.0;
    }
    let is_main = if traits.rosette_leaf_cap > 0.0 {
        mark_main_stem(&arena.segs)
    } else {
        Vec::new()
    };
    let mut h_tree = 0.0f64;
    for (i, s) in arena.segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        h_tree = h_tree.max(f64::from(s.tip[2]).max(0.0));
        let raw_a = arena.seg_leaf_area(i);
        let a = raw_a * area_scale;
        if a <= 0.0 {
            continue;
        }
        let (mid, tip) = match pose {
            Some(p) => {
                let Some((b, t)) = p(i) else { continue };
                (
                    [
                        0.5 * (b[0] + t[0]),
                        0.5 * (b[1] + t[1]),
                        0.5 * (b[2] + t[2]),
                    ],
                    t,
                )
            }
            None => (s.midpoint_v3(), s.tip_v3()),
        };
        let diam_m = 2.0 * (s.section / std::f64::consts::PI).sqrt();
        let is_stem_apex = s.terminal_alive() && !is_main.is_empty() && is_main[i];
        let mut ros_share = traits.rosette_share(s.length, diam_m, is_stem_apex, mc);
        if traits.rosette_leaf_cap > 0.0 && ros_share <= 0.0 {
            let caul_cap_a = traits.cauline_frac.clamp(0.0, 1.0)
                * mc.spray_pack
                * (s.length / traits.fine_shoot_len_m)
                * (-diam_m / mc.d_bark_m).exp_fixed()
                * traits.fine_shoot_leaf_m2;
            let a_ex = (raw_a - caul_cap_a).clamp(0.0, traits.rosette_leaf_cap);
            if a_ex > 0.0 {
                ros_share = (a_ex / raw_a).clamp(0.0, 1.0);
            }
        }
        if ros_share <= 0.0 {
            deposits.push((mid, a));
        } else {
            let a_caul = a * (1.0 - ros_share);
            if a_caul > 0.0 {
                deposits.push((mid, a_caul));
            }
            let a_ros = a * ros_share;
            let r_ros = (a_ros / (std::f64::consts::PI * 3.0)).sqrt().min(3.6);
            const N_ROS: usize = 24;
            let da = a_ros / (N_ROS as f64);
            for k in 0..N_ROS {
                let f = (k as f64 + 0.5) / (N_ROS as f64);
                let r = r_ros * (0.45 + 0.55 * f.sqrt());
                let phi = (k as f64) * traits.phyllotaxis_rad;
                let dz = r_ros * (0.55 * (1.0 - f) - 0.15 * f);
                deposits.push((
                    [
                        tip[0] + r * phi.cos_fixed(),
                        tip[1] + r * phi.sin_fixed(),
                        tip[2] + dz,
                    ],
                    da,
                ));
            }
        }
    }
    h_tree
}

pub struct SummerAssimilate {
    pub is_main: Vec<bool>,
    pub a_above_summer: Vec<f64>,
    pub path_sap_mid: Vec<f64>,
    pub path_sap_tip: Vec<f64>,
    pub p_mid: Vec<f64>,
    pub c_be_mid: Vec<f64>,
    pub shared_renewal: Vec<f64>,
    junction: Vec<f64>,
    fork_z: Vec<f64>,
    dominance: f64,
    reach_scale: f64,
    site_bias: [f64; 2],
    clear_extra: f64,
    pub c_gross: f64,
    pub r_maint_due: f64,
    /// Shoots a lean year drops with all they carry; empty in any other year.
    pub lean_shed: Vec<bool>,
}

impl SummerAssimilate {
    /// The shared stem supplies water to the junction. Beyond it, resistance
    /// to elongation builds with lateral reach, sooner high in the crown.
    /// This response affects flush length only, never gross assimilation.
    pub fn tip_g(&self, i: usize, arena: &Arena, traits: &Traits, mc: &ModelConstants) -> f64 {
        let s = &arena.segs[i];
        let g = traits.hydraulic_g(s.tip_v3()[2], s.path_len, mc);
        let reit = arena.stem_reiter(i);
        let site_reach = if s.order > 0 {
            let h = s.heading_v3();
            let hxy = h[0].hypot_fixed(h[1]);
            let align = (h[0] * self.site_bias[0] + h[1] * self.site_bias[1]) / (hxy + 0.15);
            let dir_term = (2.60 - 1.05 * traits.whorl_strength) * align;
            let limb_drive = 0.32
                * traits.branch_activity()
                * (1.0 - traits.whorl_strength)
                * f64::from(s.drive);
            (dir_term + limb_drive).exp_fixed()
        } else {
            1.0
        };
        let base = g * self.extension_factor_scaled(i, s.path_len, site_reach, reit, traits);
        if traits.crown_arrest > 0.0 {
            let ca = traits.crown_arrest;
            let rem = (1.0 - ca).max(0.0);
            let ca_damp = traits.crown_arrest_eff();
            let tip_z = s.tip_v3()[2];
            let h = traits.release_height_m();
            let h_ceil = traits.crown_ceiling_m();
            let hz = s.heading_v3()[2].clamp(0.0, 1.0);
            let stem_w = if s.order == 0 { 1.0 } else { reit };
            let span = (0.24 * h).max(1e-6);
            let over_c = ((tip_z - 0.88 * h_ceil) / span).max(0.0);
            let dir_w = 0.10 + 0.90 * hz * hz;
            let stem_z0 = (1.02 + 0.85 * rem * rem) * h;
            let over_stem = if stem_w > 0.0 {
                let os = ((tip_z - stem_z0) / (0.22 * h).max(1e-6)).max(0.0);
                stem_w * os * os * (0.35 + 0.65 * hz * hz)
            } else {
                0.0
            };
            base * (-ca_damp * (3.6 * over_c * over_c * dir_w + 2.2 * over_stem)).exp_fixed()
        } else {
            base
        }
    }

    /// Lower-bole self-pruning multiplier incorporating the seed's stand-clearing
    /// extra gain; strictly `1.0` when `is_main` or `crown_clear_frac <= 0`.
    #[inline]
    pub fn clear_mult(
        &self,
        z: f64,
        h_tree: f64,
        is_main: bool,
        drive: f32,
        traits: &Traits,
    ) -> f64 {
        clear_be_with_extra(z, h_tree, is_main, drive, self.clear_extra, traits)
    }

    /// Lower-bole self-pruning multiplier relaxed continuously by basal
    /// reiteration `reit in [0, 1]` (`reit == 0.0` is bit-identical to `clear_mult`).
    /// When `crown_arrest > 0` and `fork_z` is recorded, evaluates at `min(z, fork_z[seg])`
    /// once the summit crown is established so stray mid-trunk branches cannot escape
    /// clear-bole pruning merely by bending upward.
    #[inline]
    pub fn clear_mult_reiter_seg(
        &self,
        seg_idx: usize,
        z: f64,
        h_tree: f64,
        is_main: bool,
        reit: f64,
        drive: f32,
        traits: &Traits,
    ) -> f64 {
        let z_eff = if !is_main && !self.fork_z.is_empty() {
            let sharp = traits.crown_clear_sharp_at(h_tree);
            if sharp > 0.0 {
                let fz = self.fork_z[seg_idx];
                if fz < z {
                    z + sharp * (fz - z)
                } else {
                    z
                }
            } else {
                z
            }
        } else {
            z
        };
        let base = self.clear_mult(z_eff, h_tree, is_main, drive, traits);
        if reit > 0.0 && base > 1.0 {
            1.0 + (base - 1.0) * (1.0 - reit)
        } else {
            base
        }
    }

    pub fn extension_factor(&self, i: usize, path: f64, traits: &Traits) -> f64 {
        self.extension_factor_scaled(i, path, 1.0, 0.0, traits)
    }

    fn extension_factor_scaled(
        &self,
        i: usize,
        path: f64,
        site_reach: f64,
        reit: f64,
        traits: &Traits,
    ) -> f64 {
        let reach = (path - self.junction[i]).max(0.);

        let head = 1.0 + 4.0 * (self.junction[i] / traits.height_scale).powi(2);
        let dom = if reit > 0.0 {
            let one_minus = 1.0 - reit;
            self.dominance * one_minus * one_minus
        } else {
            self.dominance
        };
        let q = dom * self.reach_scale * reach * head / (traits.shoot_max_m * site_reach);
        1.0 / (1.0 + q.powi(8))
    }
}

#[inline]
fn clear_be_with_extra(
    z: f64,
    h_tree: f64,
    is_main: bool,
    drive: f32,
    clear_extra: f64,
    traits: &Traits,
) -> f64 {
    let base = traits.clear_be_mult(z, h_tree, is_main, drive);
    if base > 1.0 && clear_extra > 0.0 {
        let z_clear = traits.crown_clear_frac * h_tree;
        let u = if z > 0.0 { 1.0 - z / z_clear } else { 1.0 };
        let fade = super::trait_curves::smoothstep(0.25, 0.75, z_clear);
        base + clear_extra * fade * u * u
    } else {
        base
    }
}

/// Pass 2a: summer subtree leaf area, peak update before litterfall, top-down sapwood burden,
/// gross carbon assimilation, and wood + leaf + fine-root maintenance due.
pub fn run_pass2a_summer(
    arena: &mut Arena,
    light: &LightField,
    h_tree: f64,
    r_ls: f64,
    n_sap: f64,
    traits: &Traits,
    mc: &ModelConstants,
) -> SummerAssimilate {
    run_pass2a_summer_with_reach(
        arena, light, h_tree, r_ls, n_sap, 1.0, [0.0; 2], 0.0, traits, mc,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn run_pass2a_summer_with_reach(
    arena: &mut Arena,
    light: &LightField,
    h_tree: f64,
    r_ls: f64,
    n_sap: f64,
    reach_scale: f64,
    site_bias: [f64; 2],
    clear_extra: f64,
    traits: &Traits,
    mc: &ModelConstants,
) -> SummerAssimilate {
    let n = arena.segs.len();
    let inv_pipe = 1.0 / (r_ls * 1e4);
    let is_main = mark_main_stem(&arena.segs);

    // The highest shoot can leave a section before its end. Record where
    // the leader actually exits each section, then propagate fork distances.
    let mut junction: Vec<_> = arena.segs.iter().map(|s| s.path_len).collect();
    let mut a_above_summer = vec![0.0f64; n];
    for i in (0..n).rev() {
        if !arena.segs[i].alive() {
            continue;
        }
        a_above_summer[i] += arena.seg_leaf_area(i);
        let p = arena.segs[i].parent;
        if p != u32::MAX {
            a_above_summer[p as usize] += a_above_summer[i];
            if is_main[i] {
                junction[p as usize] = arena.segs[i].path_len - arena.segs[i].length;
            }
        }
    }

    let mut path_sap_tip = vec![0.0f64; n];
    let mut path_sap_mid = vec![0.0f64; n];
    let mut p_mid = vec![0.0f64; n];
    let mut c_be_mid = vec![0.0f64; n];
    // While walking the leader this stores its traversed renewal cost
    // at each section base. Lateral descendants inherit only their credit.
    let mut shared_renewal = vec![0.0; n];
    let has_reiter = !arena.reiter.is_empty();
    let mut reit_renewal = if has_reiter { vec![0.0; n] } else { Vec::new() };
    let track_fork_z = traits.crown_arrest > 0.0 && traits.crown_clear_frac > 0.0;
    let mut fork_z = if track_fork_z {
        vec![0.0f64; n]
    } else {
        Vec::new()
    };
    let clear_sharp = if track_fork_z {
        traits.crown_clear_sharp_at(h_tree)
    } else {
        0.0
    };
    let dominance = 0.3 * super::trait_curves::smoothstep(0.55, 0.72, traits.apical_control);
    let mut c_gross = 0.0f64;
    let mut r_maint_due = 0.0f64;

    for i in 0..n {
        if !arena.segs[i].alive() {
            continue;
        }
        if a_above_summer[i] > arena.segs[i].peak_distal_leaf {
            arena.segs[i].peak_distal_leaf = a_above_summer[i];
        }
        let s = &arena.segs[i];
        let r_i = if has_reiter {
            arena.stem_reiter(i)
        } else {
            0.0
        };
        let s_eff = if s.peak_distal_leaf <= 0.0 {
            inv_pipe
        } else {
            inv_pipe.max(s.sapwood / s.peak_distal_leaf)
        };
        let mut base_ps = 0.;
        if s.parent != u32::MAX {
            let parent = s.parent as usize;
            base_ps = path_sap_tip[parent];
            if is_main[parent] {
                let p = &arena.segs[parent];
                let fork = (s.path_len - s.length).min(junction[parent]);
                let beyond = ((p.path_len - fork) / p.length.max(mc.eps_div)).clamp(0., 1.);
                let segment = 2. * (base_ps - path_sap_mid[parent]);
                let traversed = segment * (1. - beyond);
                let ren = shared_renewal[parent]
                    + traits.apical_control.powi(2) * traversed * traits.c_wood_cr() / n_sap;
                if has_reiter && !is_main[i] && r_i > 0.0 {
                    reit_renewal[i] = ren;
                    shared_renewal[i] = ren * (1.0 - r_i);
                } else {
                    shared_renewal[i] = ren;
                }
                if !is_main[i] {
                    junction[i] = fork;
                }
            } else if has_reiter && arena.stem_reiter(parent) > 0.0 {
                let r_p = arena.stem_reiter(parent);
                let p = &arena.segs[parent];
                let fork = (s.path_len - s.length).min(p.path_len);
                let beyond = ((p.path_len - fork) / p.length.max(mc.eps_div)).clamp(0., 1.);
                let segment = 2. * (base_ps - path_sap_mid[parent]);
                let traversed = segment * (1. - beyond);
                let r_ren_fork = reit_renewal[parent]
                    + traits.apical_control.powi(2) * traversed * traits.c_wood_cr() / n_sap;
                if r_i > 0.0 {
                    junction[i] = junction[parent];
                    reit_renewal[i] = r_ren_fork;
                    shared_renewal[i] = shared_renewal[parent];
                } else {
                    junction[i] = junction[parent] + r_p * (fork - junction[parent]);
                    shared_renewal[i] =
                        shared_renewal[parent] + r_p * (r_ren_fork - shared_renewal[parent]);
                }
            } else {
                junction[i] = junction[parent];
                shared_renewal[i] = shared_renewal[parent];
            }
        }
        base_ps *= s.bearer_share(traits);
        path_sap_mid[i] = base_ps + 0.5 * s_eff * s.length;
        path_sap_tip[i] = base_ps + s_eff * s.length;

        let mid = s.midpoint_v3();
        if track_fork_z {
            if is_main[i] {
                fork_z[i] = f64::from(s.tip[2]);
            } else if s.parent != u32::MAX {
                let p = s.parent as usize;
                let base_z = f64::from(s.base[2]);
                let tip_z = f64::from(s.tip[2]);
                if is_main[p] {
                    fork_z[i] = if r_i > 0.0 {
                        base_z + r_i * (tip_z - base_z)
                    } else {
                        base_z
                    };
                } else if has_reiter && arena.stem_reiter(p) > 0.0 {
                    let r_p = arena.stem_reiter(p);
                    if r_i > 0.0 {
                        fork_z[i] = fork_z[p] + r_i * (tip_z - fork_z[p]);
                    } else {
                        fork_z[i] = fork_z[p] + r_p * (base_z - fork_z[p]);
                    }
                } else {
                    fork_z[i] = fork_z[p];
                }
            }
        }
        let mid_path = (s.path_len - 0.5 * s.length).max(0.0);
        let l_mid = light.sample(mid);
        let p_mid_i = traits.gross_per_m2(l_mid, mid[2], mid_path, mc);
        let z_clear_mid = if track_fork_z && !is_main[i] && clear_sharp > 0.0 && fork_z[i] < mid[2]
        {
            mid[2] + clear_sharp * (fork_z[i] - mid[2])
        } else {
            mid[2]
        };
        let base_clear = clear_be_with_extra(
            z_clear_mid,
            h_tree,
            is_main[i],
            s.drive,
            clear_extra,
            traits,
        );
        let clear_m = if r_i > 0.0 && base_clear > 1.0 {
            1.0 + (base_clear - 1.0) * (1.0 - r_i)
        } else {
            base_clear
        };
        let c_be_i = traits.break_even_c(path_sap_mid[i], r_ls, n_sap) * clear_m
            - if is_main[i] { 0. } else { shared_renewal[i] };
        c_be_mid[i] = c_be_i;

        let a_i = arena.seg_leaf_area(i);
        p_mid[i] = p_mid_i;
        c_gross += a_i * p_mid_i;
        for due in upkeep(arena, i, traits) {
            r_maint_due += due;
        }
    }

    // Leaders pay full renewal, including where a side shoot takes over.
    for (credit, &main) in shared_renewal.iter_mut().zip(&is_main) {
        if main {
            *credit = 0.;
        }
    }
    SummerAssimilate {
        is_main,
        a_above_summer,
        path_sap_mid,
        path_sap_tip,
        p_mid,
        c_be_mid,
        shared_renewal,
        junction,
        fork_z,
        dominance,
        reach_scale,
        site_bias,
        clear_extra,
        c_gross,
        r_maint_due,
        lean_shed: Vec::new(),
    }
}

/// What segment `i`'s living tissue respires in a year: its wood and leaves,
/// and its storage parenchyma, which is alive as sapwood is.
pub(super) fn upkeep(arena: &Arena, i: usize, traits: &Traits) -> [f64; 2] {
    let s = &arena.segs[i];
    let wood = (s.sapwood * s.length + arena.seg_fine_vol(i)) * traits.rho_c();
    let leaves = arena.seg_leaf_area(i) * traits.leaf_maint_m2();
    let storage = arena.seg_storage(i) * s.length * traits.rho_storage_c();
    [
        wood * traits.sapwood_resp + leaves,
        storage * traits.sapwood_resp,
    ]
}

pub struct Pass2bState {
    pub snapshot: AnnualSnapshot,
    pub n_cap_by_seg: Vec<u32>,
    pub cohorts: FlatCohorts,
    pub surv_shoots: Vec<u32>,
    pub surv_leaf: Vec<f64>,
    pub surv_fvol: Vec<f64>,
    pub n_rep: Vec<u32>,
    pub rep_leaf: Vec<f64>,
    pub rep_fvol: Vec<f64>,
    pub total_rep_shoots: u64,
    pub l_litter: f64,
    pub detached_count: usize,
    pub live_count: usize,
}

/// The main stem of what a lean year leaves.
fn main_stem_left(arena: &Arena, shed: &[bool]) -> Vec<bool> {
    let mut left = arena.segs.clone();
    for i in 0..left.len() {
        let p = left[i].parent;
        if shed[i] || (p != u32::MAX && !left[p as usize].alive()) {
            left[i].flags &= !FLAG_ALIVE;
        }
    }
    mark_main_stem(&left)
}

/// Pass 2b/2c: freeze snapshot, decay buds, retire shaded/aged apexes, age cohorts,
/// shed the side limbs that no longer pay their way, and compute baseline replacement demand.
#[allow(clippy::too_many_arguments)]
pub fn run_pass2b_turnover(
    arena: &mut Arena,
    summer: &SummerAssimilate,
    light: &LightField,
    h_tree: f64,
    r_ls: f64,
    n_sap: f64,
    year: u32,
    traits: &Traits,
    mc: &ModelConstants,
) -> Pass2bState {
    let n = arena.segs.len();
    let rho_c = traits.rho_c();
    let a_f = traits.fine_shoot_leaf_m2;
    let v_f = traits.fine_shoot_wood_vol(r_ls);

    let snapshot = AnnualSnapshot::from_segments(&arena.segs, &arena.storage, n_sap);
    let mut n_cap_by_seg = vec![0u32; n];
    let mut cohorts = FlatCohorts {
        items: Vec::with_capacity(arena.cohorts.len()),
        ranges: vec![(0u32, 0u16); n],
    };
    let mut lost_shoots = vec![0u32; n];
    let mut l_litter = 0.0f64;

    for i in 0..n {
        if !arena.segs[i].alive() {
            continue;
        }
        let diam_m = 2.0 * (snapshot.t_prev[i] / std::f64::consts::PI).sqrt();
        let is_stem_apex = arena.segs[i].terminal_alive() && summer.is_main[i];
        n_cap_by_seg[i] = traits.bearer_n_cap_with_rosette(
            arena.segs[i].key,
            arena.segs[i].length,
            diam_m,
            is_stem_apex,
            mc,
        );
        n_cap_by_seg[i] = arena.trimmed_shoots(i, n_cap_by_seg[i]);
        let protection = if i == 0 {
            traits.basitony * traits.basal_stool_spread
        } else {
            0.
        };
        arena.segs[i].dormant_buds *= (1.0 - traits.bud_decay_rate * (1. - protection)).max(0.0);

        if arena.segs[i].terminal_alive() {
            let reit = arena.seg_reiter(i);
            let stem_reit = arena.stem_reiter(i);
            let tip = arena.segs[i].tip_v3();
            let l_tip = light.sample(tip);
            let g_tip = summer.tip_g(i, arena, traits, mc);
            let p_tip = traits.gross_per_m2(l_tip, tip[2], arena.segs[i].path_len, mc);
            let c_be_tip = traits.break_even_c(summer.path_sap_tip[i], r_ls, n_sap)
                * summer.clear_mult_reiter_seg(
                    i,
                    tip[2],
                    h_tree,
                    summer.is_main[i],
                    stem_reit,
                    arena.segs[i].drive,
                    traits,
                );
            let l_cap =
                traits.extension_m(arena.segs[i].extension_with_reiter(reit, traits, mc), g_tip);
            // An apex that bears a rosette can replace its leaves without
            // extending the trunk. The bearer sink still pays for renewal.
            let renews = is_stem_apex && traits.rosette_leaf_cap > 0.;
            if p_tip <= c_be_tip - summer.shared_renewal[i] || (!renews && l_cap < mc.min_flush_m) {
                arena.segs[i].flags &= !FLAG_TERMINAL_ALIVE;
            }
        }

        let start = cohorts.items.len() as u32;
        for &c in arena.seg_cohorts(i) {
            let age_c = f64::from(year.saturating_sub(u32::from(c.birth_year)));
            let old_surv = (c.leaf_area / c.orig_leaf_area.max(1e-12)).clamp(0.0, 1.0);
            let surv = (traits.leaf_years - age_c).clamp(0.0, 1.0);
            let new_a = c.orig_leaf_area * surv;
            let da = (c.leaf_area - new_a).max(0.0);
            let kept = if surv <= 0.0 || old_surv <= 0.0 {
                0.0
            } else if (surv - old_surv).abs() <= 1e-12 {
                1.0
            } else {
                surv / old_surv
            };
            let new_wv = c.wood_vol * kept;
            let dwv = (c.wood_vol - new_wv).max(0.0);
            l_litter += da * traits.lma_c * (1.0 + traits.fine_root_ratio)
                + dwv * rho_c * (1.0 + traits.coarse_root_ratio);
            // Part of a shoot stays or falls whole, and what falls is what may
            // be renewed: a bearer that pays keeps its number of shoots.
            let draw = key_mix(
                arena.segs[i].key,
                u64::from(year),
                TAG_KEEP_DRAW,
                u64::from(c.birth_year),
            );
            let eff_shoots = whole_shoots(kept * f64::from(c.shoot_count), unit_f64(draw));
            lost_shoots[i] += c.shoot_count - eff_shoots;
            if surv > 0.0 {
                cohorts.items.push(Cohort {
                    shoot_count: eff_shoots,
                    leaf_area: new_a,
                    wood_vol: new_wv,
                    ..c
                });
            }
        }
        cohorts.ranges[i] = (start, (cohorts.items.len() as u32 - start) as u16);
    }

    // A lean year may have taken the main stem: the tallest left is spared.
    let left;
    let is_main = if summer.lean_shed.is_empty() {
        &summer.is_main
    } else {
        left = main_stem_left(arena, &summer.lean_shed);
        &left
    };
    let in_debt = super::limb_account::in_debt(arena, summer, n_sap, traits);
    let mut detached_count = 0usize;
    let mut live_count = 0usize;
    for i in 0..n {
        if !arena.segs[i].alive() {
            continue;
        }
        live_count += 1;
        let parent_dead =
            arena.segs[i].parent != u32::MAX && !arena.segs[arena.segs[i].parent as usize].alive();
        if parent_dead {
            arena.segs[i].flags &= !(FLAG_ALIVE | FLAG_TERMINAL_ALIVE);
        } else if summer.lean_shed.get(i) == Some(&true) {
            if traits.storage_parenchyma > 0.0 {
                super::storage::shed(arena, i, year);
            }
            arena.segs[i].flags &= !(FLAG_ALIVE | FLAG_TERMINAL_ALIVE);
        } else if !is_main[i] && in_debt[i] {
            arena.segs[i].debt_years = arena.segs[i].debt_years.saturating_add(1);
            if arena.segs[i].debt_years >= mc.debt_shed_years {
                if traits.storage_parenchyma > 0.0 {
                    super::storage::shed(arena, i, year);
                }
                arena.segs[i].flags &= !(FLAG_ALIVE | FLAG_TERMINAL_ALIVE);
            }
        } else {
            arena.segs[i].debt_years = 0;
        }
        if !arena.segs[i].alive() {
            detached_count += 1;
            let s = &arena.segs[i];
            let slice = cohorts.slice(i);
            let fv: f64 = slice.iter().map(|c| c.wood_vol).sum();
            let la: f64 = slice.iter().map(|c| c.leaf_area).sum();
            let st = arena.seg_storage(i);
            l_litter +=
                ((s.section - st) * s.length + fv) * rho_c * (1.0 + traits.coarse_root_ratio);
            l_litter += st * s.length * traits.rho_storage_c() * (1.0 + traits.coarse_root_ratio);
            l_litter += la * traits.lma_c * (1.0 + traits.fine_root_ratio);
            cohorts.clear_seg(i);
        }
    }

    let mut surv_shoots = vec![0u32; n];
    let mut surv_leaf = vec![0.0f64; n];
    let mut surv_fvol = vec![0.0f64; n];
    let mut n_rep = vec![0u32; n];
    let mut rep_leaf = vec![0.0f64; n];
    let mut rep_fvol = vec![0.0f64; n];
    let mut total_rep_shoots = 0u64;

    for i in 0..n {
        if !arena.segs[i].alive() {
            continue;
        }
        let slice = cohorts.slice(i);
        let sl: f64 = slice.iter().map(|c| c.leaf_area).sum();
        let sfv: f64 = slice.iter().map(|c| c.wood_vol).sum();
        let n_surv: u32 = slice.iter().map(|c| c.shoot_count).sum();
        surv_shoots[i] = n_surv;
        surv_leaf[i] = sl;
        surv_fvol[i] = sfv;
        let room_p2 = n_cap_by_seg[i].saturating_sub(n_surv);
        let want = if lost_shoots[i] > 0 {
            let share = traits.renewed_share(
                summer.p_mid[i],
                summer.c_be_mid[i],
                summer.path_sap_mid[i],
                r_ls,
                n_sap,
            );
            let draw = unit_f64(key_mix(
                arena.segs[i].key,
                u64::from(year),
                TAG_RENEW_DRAW,
                0,
            ));
            whole_shoots(share * f64::from(lost_shoots[i]), draw).min(room_p2)
        } else {
            0
        };
        n_rep[i] = want;
        total_rep_shoots += u64::from(want);
        rep_leaf[i] = sl + f64::from(want) * a_f;
        rep_fvol[i] = sfv + f64::from(want) * v_f;
    }

    Pass2bState {
        snapshot,
        n_cap_by_seg,
        cohorts,
        surv_shoots,
        surv_leaf,
        surv_fvol,
        n_rep,
        rep_leaf,
        rep_fvol,
        total_rep_shoots,
        l_litter,
        detached_count,
        live_count,
    }
}
