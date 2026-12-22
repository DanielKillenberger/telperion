//! Pass 4a pure monotone proposal generator `BuildProposal(s)` (`BENCH-V2-DESIGN.md` §5.2).

use super::arena::{
    decussate_flags, Segment, FLAG_ALIVE, FLAG_DECUSSATE_MASK, FLAG_SEVERED, FLAG_TERMINAL_ALIVE,
};
use super::mechanics::{AnnualSnapshot, TrialSeg};
use super::rng::{
    add, any_perp, cross, dot, key_mix, norm, parallel_transport, scale, sub, unit_f64, unit_or,
    wander_perp, V3,
};
use super::shoot::lateral_frame;
use super::sinks::{candidate_reiteration, SinkCandidate, SinkKind};
use super::traits::{ModelConstants, Traits};
use crate::math::Transcendental;

const TAG_WANDER: u64 = 0x5741_4E44;
const TAG_CONT_KEY: u64 = 0x434F_4E54;
const TAG_RELAY_DOM: u64 = 0x5244_4F4D;
const TAG_RELAY_SIS: u64 = 0x5253_4953;
const TAG_LAT_KEY: u64 = 0x4C41_544B;
const TAG_LAT_TWIN: u64 = 0x4C41_5454;
const TAG_EPI_KEY: u64 = 0x4550_494B;

/// Only the original apical bud has this lineage. A dormant bud can
/// break at the same order as its parent without continuing its axis.
pub(crate) fn continuation_key(parent: u64, year: impl Into<u64>) -> u64 {
    key_mix(parent, year.into(), TAG_CONT_KEY, 0)
}

#[derive(Debug, Clone)]
pub struct CommittedNewSeg {
    pub parent: usize,
    pub key: u64,
    pub base: V3,
    pub tip: V3,
    pub heading: V3,
    pub side: V3,
    pub length: f64,
    pub path_len: f64,
    pub pa: f64,
    pub share: f64,
    pub order: u8,
    pub flags: u8,
    pub init_shoots: u32,
    pub is_epicormic: bool,
}

#[derive(Default)]
pub struct Proposal {
    pub extras: Vec<TrialSeg>,
    pub meta_segs: Vec<CommittedNewSeg>,
    /// Optional per-`meta_segs` basal trunk reiteration identity in `[0, 1]`,
    /// left completely empty when `basitony == 0.0` and `arena.reiter` is empty.
    pub meta_reiter: Vec<f64>,
    pub bearer_add: Vec<(usize, u32)>,
    pub c_fol_fine_new: f64,
    pub d_b_fol_fine_new: f64,
    pub cont_parents: Vec<usize>,
    pub epi_parents: Vec<usize>,
}

impl Proposal {
    fn clear(&mut self) {
        self.extras.clear();
        self.meta_segs.clear();
        self.meta_reiter.clear();
        self.bearer_add.clear();
        self.cont_parents.clear();
        self.epi_parents.clear();
        self.c_fol_fine_new = 0.0;
        self.d_b_fol_fine_new = 0.0;
    }

    /// Restates the new leaves' cost over every bough a shoot stands for.
    pub(super) fn weigh(&mut self, snapshot: &AnnualSnapshot, a_f: f64, c_shoot: f64) {
        if snapshot.counts.is_empty() || self.c_fol_fine_new <= 0.0 {
            return;
        }
        let base = snapshot.counts.len();
        let borne = self.extras.iter().enumerate();
        let borne = borne.map(|(j, e)| snapshot.copies(base + j, &self.extras) * e.leaf_area / a_f);
        let filled = self.bearer_add.iter();
        let filled = filled.map(|&(i, n)| snapshot.counts[i].copies * f64::from(n));
        let cost = (borne.sum::<f64>() + filled.sum::<f64>()) * c_shoot;
        self.d_b_fol_fine_new *= cost / self.c_fol_fine_new;
        self.c_fol_fine_new = cost;
    }
}

/// What one candidate's proposal reads that no probe's scale changes, worked
/// out once a year before the solver's first probe.
#[derive(Debug, Clone, Copy)]
pub enum CandPlan {
    Bearer,
    /// The epicormic or basal-collar shoot's seat, frame and key.
    Epicormic {
        mid: V3,
        path_back: f64,
        heading: V3,
        side: V3,
        key: u64,
    },
    /// The apex's frame and the turn each metre of new shoot steers it by.
    Apex {
        heading: V3,
        side: V3,
        steer: V3,
    },
}

/// Fills `plan` with one entry per candidate, in the candidates' order.
pub fn plan_proposals(
    plan: &mut Vec<CandPlan>,
    segs: &[Segment],
    cands: &[SinkCandidate],
    year: u32,
    traits: &Traits,
    mc: &ModelConstants,
) {
    plan_proposals_with_reiter(plan, segs, &[], cands, year, traits, mc);
}

/// Fills `plan` with one entry per candidate, reading optional basal
/// reiteration state from `reiter` (empty when dormant).
pub fn plan_proposals_with_reiter(
    plan: &mut Vec<CandPlan>,
    segs: &[Segment],
    reiter: &[f64],
    cands: &[SinkCandidate],
    year: u32,
    traits: &Traits,
    mc: &ModelConstants,
) {
    plan.clear();
    plan.extend(cands.iter().map(|cand| {
        let s = &segs[cand.seg_idx];
        let cand_reit = candidate_reiteration(cand, segs, reiter, traits);
        let spread = if cand_reit > 0. && cand.seg_idx == 0 {
            traits.basal_stool_spread
        } else {
            0.
        };
        match cand.kind {
            SinkKind::Bearer => CandPlan::Bearer,
            SinkKind::Epicormic => {
                let h_par = s.heading_v3();
                let sd_par = s.side_v3();
                let phi_raw = unit_f64(key_mix(s.key, u64::from(year), TAG_EPI_KEY, 1))
                    * 2.0
                    * std::f64::consts::PI;
                let (mid, path_back, phi_epi, up_blend, ins_angle) = if cand_reit > 0.0 {
                    let r = cand_reit;
                    let u_t = unit_f64(key_mix(s.key, u64::from(year), TAG_EPI_KEY, 2));
                    let t_lo = 0.04;
                    let t_hi = 0.50 - 0.14 * traits.basitony;
                    let t_att = 0.5 + r * ((t_lo + (t_hi - t_lo) * u_t) - 0.5);
                    let b = s.base_v3();
                    let t = s.tip_v3();
                    let pos = [
                        b[0] + t_att * (t[0] - b[0]),
                        b[1] + t_att * (t[1] - b[1]),
                        b[2] + t_att * (t[2] - b[2]),
                    ];
                    let phi0 = unit_f64(key_mix(s.key, 0, TAG_EPI_KEY, 3)) * std::f64::consts::TAU;
                    let jitter =
                        (unit_f64(key_mix(s.key, u64::from(year), TAG_EPI_KEY, 4)) - 0.5) * 0.90;
                    let phi_spiral = phi0 + f64::from(year) * traits.phyllotaxis_rad + jitter;
                    let mut d = (phi_spiral - phi_raw).rem_euclid(std::f64::consts::TAU);
                    if d > std::f64::consts::PI {
                        d -= std::f64::consts::TAU;
                    }
                    // Depart cleanly outward from the root collar before orthotropic steering
                    // curves the reiterated stem gracefully upright, preventing parallel
                    // grazing against the parent trunk wall without flattening low shrubs.
                    let base_ins = traits.insertion_at(s.pa);
                    let ins = base_ins + r * (base_ins.max(0.68) - base_ins);
                    (
                        pos,
                        (1.0 - t_att) * s.length,
                        // A bud on a spreading crown is no longer constrained
                        // to the leaf ranks of the original shaft.
                        phi_raw + r * d * (1. - spread),
                        mc.epicormic_up_blend * (1.0 - 0.80 * r),
                        ins * (1. - 0.55 * spread),
                    )
                } else {
                    (
                        s.midpoint_v3(),
                        0.5 * s.length,
                        phi_raw,
                        mc.epicormic_up_blend,
                        traits.insertion_at(s.pa),
                    )
                };
                // A bud on a leaning bearer still senses gravity. Restore
                // the vertical reference before applying its insertion angle.
                let d = traits.basal_decumbency;
                let (axis, side) = if d > 0. && cand_reit > 0. {
                    let axis = unit_or(add(scale(h_par, 1. - d), [0., 0., d]), h_par);
                    (axis, parallel_transport(sd_par, h_par, axis))
                } else {
                    (h_par, sd_par)
                };
                let (h_out, _) = tilt_from_frame(axis, side, phi_epi, ins_angle);
                let h_epi = unit_or(
                    add(
                        scale(h_out, 1.0 - up_blend),
                        scale([0.0, 0.0, 1.0], up_blend),
                    ),
                    [0.0, 0.0, 1.0],
                );
                // As the primary axis leans, the emerging canes still spread
                // in the horizontal plane around the crown, in their keyed azimuth.
                let lean = traits.basal_decumbency * cand_reit;
                let h_epi = if lean > 0. {
                    let draw = unit_f64(key_mix(s.key, u64::from(year), TAG_EPI_KEY, 6));
                    let (r, z) = Traits::emergence_tilt(draw).sin_cos_fixed();
                    let (y, x) = phi_epi.sin_cos_fixed();
                    unit_or(
                        add(scale(h_epi, 1. - lean), scale([r * x, r * y, z], lean)),
                        h_epi,
                    )
                } else {
                    h_epi
                };
                let (mid, path_back) = if spread > 0. {
                    // Descend along the bearer before expanding across the soil.
                    // The keyed radial rank persists for the life of the cane.
                    let w = spread;
                    let down = super::trait_curves::smoothstep(0., 0.5, w);
                    let out = super::trait_curves::smoothstep(0.5, 1., w);
                    let rank = unit_f64(key_mix(s.key, u64::from(year), TAG_EPI_KEY, 5));
                    let reach = traits.shoot_max_m * (0.25 + 0.55 * rank) * out;
                    let radial = unit_or([h_epi[0], h_epi[1], 0.], [1., 0., 0.]);
                    let seat = add(segs[0].base_v3(), scale(radial, reach));
                    (
                        add(scale(mid, 1. - down), scale(seat, down)),
                        path_back + down * (s.path_len - path_back),
                    )
                } else {
                    (mid, path_back)
                };
                CandPlan::Epicormic {
                    mid,
                    path_back,
                    heading: h_epi,
                    side: parallel_transport(sd_par, h_par, h_epi),
                    key: mc
                        .counting
                        .drawn(key_mix(s.key, u64::from(year), TAG_EPI_KEY, 0)),
                }
            }
            SinkKind::Apex => CandPlan::Apex {
                heading: s.heading_v3(),
                side: s.side_v3(),
                steer: steer_dir(s, segs[0].key, cand.grad_light, cand_reit, year, traits, mc),
            },
        }
    }));
}

/// The apex's new heading and side after `l_new` metres of steering.
#[inline]
fn steered(h: V3, sd: V3, steer: V3, l_new: f64) -> (V3, V3) {
    let h_new = unit_or(add(h, scale(steer, l_new)), h);
    (h_new, parallel_transport(sd, h, h_new))
}

/// The turn one metre of new shoot steers an apex by: tropism, light seeking
/// and wander, which the shoot's length only scales.
fn steer_dir(
    s: &Segment,
    root: u64,
    grad_light: V3,
    reit: f64,
    year: u32,
    traits: &Traits,
    mc: &ModelConstants,
) -> V3 {
    let h = s.heading_v3();
    let sd = s.side_v3();
    let lam_c = traits.lam_clamped(mc);

    let g_perp_raw = sub(grad_light, scale(h, dot(grad_light, h)));
    let g_mag = norm(g_perp_raw);
    let tip = s.tip_v3();
    let (crown_rel, crown_ceil, crown_over) = if traits.crown_arrest > 0.0 {
        (
            traits.crown_release_at(tip[2]),
            traits.crown_ceiling_at(tip[2]),
            traits.crown_overshoot_at(tip[2]),
        )
    } else {
        (0.0, 0.0, 0.0)
    };
    let g_perp = if g_mag > mc.eps_div {
        let gp = scale(g_perp_raw, 1.0 / (g_mag + mc.g_light_half));
        if crown_ceil > 0.0 && gp[2] > 0.0 {
            [gp[0], gp[1], gp[2] * (1.0 - crown_ceil)]
        } else {
            gp
        }
    } else {
        [0.0; 3]
    };

    let (u_trop, tau) = if s.order == 0 {
        let crown_relax = (1.0 - (1.0 - lam_c) * s.pa).max(0.15);
        let tau_base = traits.tropism_at(s.pa) * crown_relax;
        if crown_rel > 0.0 {
            let hxy = h[0].hypot_fixed(h[1]);
            let tip_r = tip[0].hypot_fixed(tip[1]);
            let (ux, uy) = if hxy > mc.eps_vec {
                (h[0] / hxy, h[1] / hxy)
            } else if tip_r > mc.eps_vec {
                (tip[0] / tip_r, tip[1] / tip_r)
            } else {
                let sxy = sd[0].hypot_fixed(sd[1]);
                if sxy > mc.eps_vec {
                    (sd[0] / sxy, sd[1] / sxy)
                } else {
                    (1.0, 0.0)
                }
            };
            let base_theta = traits.bough_pitch_at(s.pa, tip_r).max(0.45);
            let theta_flat = if base_theta > 0.0 {
                base_theta * (1.0 - crown_ceil)
            } else {
                base_theta
            } - 0.28 * crown_over;
            let (st, ct) = theta_flat.sin_cos_fixed();
            let u_flat = [ct * ux, ct * uy, st];
            let u_mix = unit_or(
                add(
                    scale([0.0, 0.0, 1.0], 1.0 - crown_rel),
                    scale(u_flat, crown_rel),
                ),
                u_flat,
            );
            let tau_flat = tau_base + crown_ceil * (2.4 - tau_base).max(0.0);
            (u_mix, tau_flat)
        } else {
            ([0.0, 0.0, 1.0], tau_base)
        }
    } else {
        let r_h = tip[0].hypot_fixed(tip[1]);
        let theta_raw = traits.bough_pitch_at(s.pa, r_h)
            + (1.0 - s.pa)
                * traits.branch_activity()
                * (1.0 - traits.whorl_strength)
                * (0.26 + 0.35 * f64::from(s.drive));
        let theta = if crown_ceil > 0.0 {
            let t_flat = if theta_raw > 0.0 {
                theta_raw * (1.0 - crown_ceil)
            } else {
                theta_raw
            };
            t_flat - 0.28 * crown_over
        } else {
            theta_raw
        };
        let hxy = h[0].hypot_fixed(h[1]);
        let (ux, uy) = if hxy > mc.eps_vec {
            (h[0] / hxy, h[1] / hxy)
        } else {
            let sxy = sd[0].hypot_fixed(sd[1]);
            if sxy > mc.eps_vec {
                (sd[0] / sxy, sd[1] / sxy)
            } else {
                (1.0, 0.0)
            }
        };
        let (st, ct) = theta.sin_cos_fixed();
        let u_lat = [ct * ux, ct * uy, st];
        let tau_lat_base = traits.tropism_at(s.pa) * (1.0 - 0.5 * lam_c);
        let tau_lat = if crown_ceil > 0.0 {
            tau_lat_base + crown_ceil * (2.4 - tau_lat_base).max(0.0)
        } else {
            tau_lat_base
        };
        // Smooth orthotropic retention for low-PA relay forks on excurrent/monocot trees (`0.0` on all 5 endpoints).
        let mono = traits
            .whorl_strength
            .max((1.0 - traits.cauline_frac).clamp(0.0, 1.0))
            .clamp(0.0, 1.0);
        let ortho_w = if mono > 0.0 {
            (1.0 - s.pa / traits.pa_step_branch.max(0.10)).clamp(0.0, 1.0) * mono
        } else {
            0.0
        };
        let ortho_raw = if reit > 0.0 {
            1.0 - (1.0 - ortho_w) * (1.0 - reit)
        } else {
            ortho_w
        };
        let ortho_eff = if crown_rel > 0.0 {
            ortho_raw * (1.0 - crown_rel)
        } else {
            ortho_raw
        };
        if ortho_eff > 0.0 {
            let tau_up = traits.tropism_at(s.pa) * (1.0 - (1.0 - lam_c) * s.pa).max(0.15);
            let u_mix = unit_or(
                add(
                    scale(u_lat, 1.0 - ortho_eff),
                    scale([0.0, 0.0, 1.0], ortho_eff),
                ),
                [0.0, 0.0, 1.0],
            );
            (u_mix, tau_lat + ortho_eff * (tau_up - tau_lat))
        } else {
            (u_lat, tau_lat)
        }
    };

    let eta = wander_perp(key_mix(s.key, u64::from(year), TAG_WANDER, 0), h, sd);
    let activity = traits.branch_activity();
    let w_at = traits.wander_at(s.pa);
    let drift_term = if s.order == 0 {
        // Multi-meter 3D coherent trunk sweep / gentle S-curve scaled by seed
        // amplitude, `(1 - 0.85 * whorl_strength)`, and tropism balance so conifers
        // remain stately upright while medium-apical broadleaves (birch, beech, oak)
        // express graceful individual white/grey-bark S-curves without extreme lean.
        let non_whorl = 1.0 - 0.85 * traits.whorl_strength;
        let u_amp = unit_f64(key_mix(root, 0, TAG_WANDER, 1));
        let u_freq = unit_f64(key_mix(root, 0, TAG_WANDER, 2));
        let phase = unit_f64(root) * std::f64::consts::TAU;
        let freq = 0.18 + 0.18 * u_freq;
        let bend1 = 0.20 + 0.80 * (phase + freq * s.path_len).sin_fixed();
        let sweep1 = wander_perp(root ^ TAG_WANDER, h, sd);
        let sweep2 = unit_or(cross(h, sweep1), any_perp(h));
        let bend2 = 0.45 * (phase * 1.7 + 0.65 * freq * s.path_len).cos_fixed();
        let sweep_vec = add(scale(sweep1, bend1), scale(sweep2, bend2));
        let amp = (0.35 + 1.05 * u_amp) * non_whorl;
        // Peaks on moderate-wander woody trunks (birch, beech, oak) and scales with
        // leader tropism so high-tropism non-whorl poles (birch) still curve organically
        // while high-wander shrubs (maple) stay safely < 15% lean.
        let w_shape = (w_at / (w_at + 0.08)) / (1.0 + 1.05 * w_at);
        let tau_comp = 0.25 + 1.55 * (tau / (1.0 + 0.40 * tau));
        let sweep_rate = 0.19 * activity * amp * w_shape * tau_comp;
        add(
            scale(eta, w_at * (1.0 - 0.25 * activity)),
            scale(sweep_vec, sweep_rate),
        )
    } else {
        scale(eta, w_at)
    };
    let ortho = if s.order > 0 {
        traits.shoot_orthotropy * (1. - crown_ceil)
    } else {
        0.
    };
    let radius = (s.section / std::f64::consts::PI).sqrt();
    let turn = super::shoot::steer(
        h,
        u_trop,
        tau,
        ortho,
        g_perp,
        traits.light_seek(s.order),
        traits.droop(s.pa, radius),
    );
    add(turn, drift_term)
}

fn tilt_from_frame(h: V3, sd: V3, phi: f64, angle: f64) -> (V3, V3) {
    lateral_frame(h, sd, phi, angle, 0.)
}

/// Pass 4a: pure monotone proposal generator `BuildProposal(s)` for any scalar `s >= 0`,
/// written into `prop`, whose buffers are reused. `plan` is `plan_proposals` of the
/// same candidates. A probe reads only the trial wood, the bearers' new shoots and the
/// foliage cost; the new segments' commit records and the parents a commit retires or
/// wakes are written only where `record` asks, so the commit's proposal is the same.
#[allow(clippy::too_many_arguments)]
pub fn build_proposal(
    prop: &mut Proposal,
    plan: &[CandPlan],
    s_scale: f64,
    segs: &[Segment],
    cands: &[SinkCandidate],
    r_ls: f64,
    year: u32,
    traits: &Traits,
    mc: &ModelConstants,
    record: bool,
) {
    build_proposal_with_reiter(
        prop,
        plan,
        s_scale,
        segs,
        &[],
        cands,
        r_ls,
        year,
        traits,
        mc,
        record,
    );
}

/// Proposal builder reading optional basal reiteration state from `reiter`
/// (empty when dormant; `prop.meta_reiter` stays empty on the dormant path).
#[allow(clippy::too_many_arguments)]
pub fn build_proposal_with_reiter(
    prop: &mut Proposal,
    plan: &[CandPlan],
    s_scale: f64,
    segs: &[Segment],
    reiter: &[f64],
    cands: &[SinkCandidate],
    r_ls: f64,
    year: u32,
    traits: &Traits,
    mc: &ModelConstants,
    record: bool,
) {
    prop.clear();
    if s_scale <= 0.0 {
        return;
    }
    let track_reiter = record && (traits.basitony > 0.0 || !reiter.is_empty());
    let Proposal {
        extras,
        meta_segs,
        meta_reiter,
        bearer_add,
        cont_parents,
        epi_parents,
        ..
    } = prop;
    let mut total_new_shoots = 0u64;

    let n_base = segs.len();
    let a_f = traits.fine_shoot_leaf_m2;
    let v_f = traits.fine_shoot_wood_vol(r_ls);
    let pa_step_eff = traits.pa_step_eff(mc);

    for (cand, step) in cands.iter().zip(plan) {
        let s = &segs[cand.seg_idx];
        let cand_reit = candidate_reiteration(cand, segs, reiter, traits);
        match *step {
            CandPlan::Bearer => {
                let x = (s_scale * cand.ref_share * f64::from(cand.room))
                    .min(f64::from(cand.room))
                    .max(0.0);
                let fl = x.floor();
                let n_add = (fl as u32) + u32::from(cand.u_draw < (x - fl));
                if n_add > 0 {
                    bearer_add.push((cand.seg_idx, n_add));
                    total_new_shoots += u64::from(n_add);
                }
            }
            CandPlan::Epicormic {
                mid,
                path_back,
                heading: h_epi,
                side: s_epi,
                key,
            } => {
                let l_epi = (s_scale * cand.ref_share * cand.l_cap).min(cand.l_cap);
                if l_epi < mc.min_flush_m {
                    continue;
                }
                let tip = add(mid, scale(h_epi, l_epi));
                let init_shoots = traits.birth_n_init(key, l_epi, mc);
                let path_len = (s.path_len - path_back).max(0.0) + l_epi;
                // A sprout on wood a cut ended repeats the axis it lost.
                let order = if s.flags & FLAG_SEVERED != 0 {
                    s.order
                } else {
                    1
                };
                let stool = cand_reit > 0. && cand.seg_idx == 0 && traits.basal_stool_spread > 0.;
                extras.push(TrialSeg {
                    stool,
                    parent: cand.seg_idx,
                    base: mid,
                    tip,
                    length: l_epi,
                    leaf_area: f64::from(init_shoots) * a_f,
                    fine_vol: f64::from(init_shoots) * v_f,
                    is_stem: order == 0,
                    path_len,
                });
                if record {
                    meta_segs.push(CommittedNewSeg {
                        parent: cand.seg_idx,
                        key,
                        base: mid,
                        tip,
                        heading: h_epi,
                        side: s_epi,
                        length: l_epi,
                        path_len,
                        pa: cand.pa_new,
                        share: cand.share,
                        order,
                        flags: FLAG_ALIVE
                            | if stool { super::arena::FLAG_STOOL } else { 0 }
                            | if cand.pa_new < 1.0 {
                                FLAG_TERMINAL_ALIVE
                            } else {
                                0
                            },
                        init_shoots,
                        is_epicormic: true,
                    });
                    if track_reiter {
                        meta_reiter.push(cand_reit);
                    }
                    epi_parents.push(cand.seg_idx);
                }
                total_new_shoots += u64::from(init_shoots);
            }
            CandPlan::Apex {
                heading,
                side,
                steer,
            } => {
                let l_new = (s_scale * cand.ref_share * cand.l_cap).min(cand.l_cap);
                if l_new < mc.min_flush_m {
                    continue;
                }
                let base = s.tip_v3();
                let (h_steered, s_steered) = steered(heading, side, steer, l_new);
                // Smooth bayonet-crook deflection when a terminal bud hesitates (`term_check < 1.0`).
                let arrest = traits.bough_arrest(s) * (1.0 - cand_reit);
                let (h_prime, s_prime) = if arrest > 0.0 {
                    let phi = unit_f64(key_mix(s.key, 0, TAG_CONT_KEY, 7)) * std::f64::consts::TAU;
                    tilt_from_frame(h_steered, s_steered, phi, 0.78 * arrest)
                } else if cand.term_check < 1.0 {
                    let phi_crook =
                        unit_f64(key_mix(segs[0].key, u64::from(year), TAG_CONT_KEY, 7))
                            * std::f64::consts::TAU;
                    let crook_scale = 0.85 - 0.45 * traits.whorl_strength;
                    let crook_ang = crook_scale * (1.0 - cand.term_check);
                    tilt_from_frame(h_steered, s_steered, phi_crook, crook_ang)
                } else {
                    (h_steered, s_steered)
                };
                if record {
                    cont_parents.push(cand.seg_idx);
                }

                // The leader keeps its key as the sister acquires a share.
                // Recruitment persists in the descendant sinks, so a
                // tiny first flush cannot resume as a full leader next year.
                let stem_weight = if s.order == 0 { 1.0 } else { cand_reit };
                let share = cand.relay;
                let phi0_raw = unit_f64(key_mix(s.key, u64::from(year), TAG_RELAY_DOM, 1))
                    * std::f64::consts::TAU;
                let ins = traits.insertion_at(s.pa);
                let (phi0, dom_frac) = if traits.crown_arrest > 0.0 && stem_weight > 0.0 {
                    let a = traits.crown_release_at(base[2]) * stem_weight;
                    let ceil_a = traits.crown_ceiling_at(base[2]) * stem_weight;
                    // Keep shortest-angle winding independent of `phyllotaxis_rad`, then
                    // add the continuous phyllotactic rotation afterward so walking
                    // `phyllotaxis_rad` never crosses a ±π branch cut.
                    let phi_base = unit_f64(key_mix(segs[0].key, 0, TAG_RELAY_DOM, 2))
                        * std::f64::consts::TAU
                        + (unit_f64(key_mix(s.key, u64::from(year), TAG_RELAY_DOM, 3)) - 0.5)
                            * 0.55;
                    let mut d = (phi_base - phi0_raw).rem_euclid(std::f64::consts::TAU);
                    if d > std::f64::consts::PI {
                        d -= std::f64::consts::TAU;
                    }
                    let dom_f = mc.relay_dom_angle_frac
                        + ceil_a * (0.82 - mc.relay_dom_angle_frac).max(0.0);
                    (
                        phi0_raw + a * (d + f64::from(year) * traits.phyllotaxis_rad),
                        dom_f,
                    )
                } else {
                    (phi0_raw, mc.relay_dom_angle_frac)
                };
                let (leader, frame) = if share > 0.0 {
                    tilt_from_frame(h_prime, s_prime, phi0, share * dom_frac * ins)
                } else {
                    (h_prime, s_prime)
                };
                let cont_idx = n_base + extras.len();
                let cont_tip = add(base, scale(leader, l_new));
                let cont_key = continuation_key(s.key, year);
                let pa_cont = traits.pa_step_yr(s.pa, mc);
                let pa_cont = super::bough::advance(pa_cont, 0.68, arrest);
                let cont_shoots = traits.birth_n_init(cont_key, l_new, mc);
                extras.push(TrialSeg {
                    stool: false,
                    parent: cand.seg_idx,
                    base,
                    tip: cont_tip,
                    length: l_new,
                    leaf_area: f64::from(cont_shoots) * a_f,
                    fine_vol: f64::from(cont_shoots) * v_f,
                    is_stem: s.order == 0,
                    path_len: s.path_len + l_new,
                });
                let cont_meta_idx = meta_segs.len();
                if record {
                    let carry_dec = if traits.opposite_branching > 0.0 {
                        decussate_flags(s.decussate_phase())
                    } else {
                        0
                    };
                    meta_segs.push(CommittedNewSeg {
                        parent: cand.seg_idx,
                        key: cont_key,
                        base,
                        tip: cont_tip,
                        heading: leader,
                        side: frame,
                        length: l_new,
                        path_len: s.path_len + l_new,
                        pa: pa_cont,
                        share: 1.0,
                        order: s.order,
                        flags: FLAG_ALIVE
                            | if pa_cont < 1.0 {
                                FLAG_TERMINAL_ALIVE
                            } else {
                                0
                            }
                            | carry_dec,
                        init_shoots: cont_shoots,
                        is_epicormic: false,
                    });
                    if track_reiter {
                        meta_reiter.push(cand_reit);
                    }
                }
                total_new_shoots += u64::from(cont_shoots);

                // The parent flush is already funded. Its buds can start
                // arbitrarily small as their recruitment rises from zero.
                let length = share * l_new;
                if length > 0.0 {
                    let key = mc
                        .counting
                        .drawn(key_mix(s.key, u64::from(year), TAG_RELAY_SIS, 0));
                    let skew = unit_f64(key) - 0.5;
                    let phi = phi0 + std::f64::consts::PI + skew;
                    let angle = mc.relay_sis_angle_frac * ins * (1.0 + 0.45 * skew);
                    let (heading, side) = tilt_from_frame(h_prime, s_prime, phi, angle);
                    let tip = add(base, scale(heading, length));
                    let init_shoots = traits.birth_n_init(key, length, mc);
                    extras.push(TrialSeg {
                        stool: false,
                        parent: cand.seg_idx,
                        base,
                        tip,
                        length,
                        leaf_area: f64::from(init_shoots) * a_f,
                        fine_vol: f64::from(init_shoots) * v_f,
                        is_stem: false,
                        path_len: s.path_len + length,
                    });
                    if record {
                        let pa = (s.pa + mc.relay_pa_frac * pa_step_eff).min(1.0);
                        meta_segs.push(CommittedNewSeg {
                            parent: cand.seg_idx,
                            key,
                            base,
                            tip,
                            heading,
                            side,
                            length,
                            path_len: s.path_len + length,
                            pa,
                            share,
                            order: s.order.saturating_add(1),
                            flags: FLAG_ALIVE | if pa < 1.0 { FLAG_TERMINAL_ALIVE } else { 0 },
                            init_shoots,
                            is_epicormic: false,
                        });
                        if track_reiter {
                            meta_reiter.push(0.0);
                        }
                    }
                    total_new_shoots += u64::from(init_shoots);
                }

                let pa_lat = traits.crown_lateral_pa(s.pa, stem_weight, base[2], mc);
                let axis = traits.differentiation_eff(s.order, cand_reit, mc);
                let (m_exp, l_lat, t_start) = traits.lateral_burst_crown(
                    s.pa,
                    axis,
                    stem_weight,
                    base[2],
                    l_new,
                    cand.l_cap,
                    cand.g_val,
                    mc,
                );
                let (m_exp, l_lat, t_start) = super::bough::release(arrest, m_exp, l_lat, t_start);
                let pa_lat = super::bough::advance(pa_lat, 1.0, arrest);
                if pa_lat < 1.0 && l_lat >= mc.min_flush_m {
                    let early = s.early_release(reiter, cand_reit, traits);
                    let t_start = t_start * (1. - early);
                    let expected = m_exp
                        * (1. + early)
                        * traits.crown_lateral_keep(share, stem_weight, base[2]);
                    let phi0 = unit_f64(key_mix(s.key, u64::from(year), TAG_LAT_KEY, 999))
                        * std::f64::consts::TAU;
                    let ins_lat = traits.insertion_at(s.pa);
                    let bn_p = unit_or(cross(leader, frame), any_perp(leader));
                    let flank_p = unit_or(cross([0.0, 0.0, 1.0], leader), frame);
                    let phi_f = dot(flank_p, bn_p).atan2_fixed(dot(flank_p, frame));
                    let whorl = traits.whorl_at(axis);
                    let opp = if traits.opposite_branching < 0.0 {
                        0.0
                    } else if traits.opposite_branching > 1.0 {
                        1.0
                    } else {
                        traits.opposite_branching
                    };
                    // Per-year main-stem tier rhythm & whorl spoke variation:
                    // past juvenile sapling establishment (`year >= 3`), broadleaves alternate
                    // quiet open-trunk internodes with bold scaffold bursts (breaking uniform
                    // ladder-rungs/bottle-brush), while conifers vary whorl spoke counts naturally.
                    // Independent of `opp` so walking `oppositeBranching` from 0 stays strictly continuous.
                    let u_whorl_n = unit_f64(key_mix(s.key, u64::from(year), TAG_LAT_KEY, 999));
                    let whorl_n_mod = 1.0 + 0.28 * whorl * (2.0 * u_whorl_n - 1.0);
                    // Per-year main-stem tier rhythm (`year >= 5`, smooth in `whorl` and
                    // completely independent of `opposite_branching` so walking `opp` never
                    // alters recruited bud counts or continuation decussate phase): alternates
                    // quiet trunk internodes (`0.36x`) with bold scaffold clusters (`2.28x`)
                    // without ever hard-zeroing buds or starving lower-bole cut survival (`year <= 4`).
                    let tier_mod = if s.order == 0 && year >= 5 {
                        let u_tier =
                            unit_f64(key_mix(segs[0].key, u64::from(year), TAG_LAT_KEY, 777));
                        let tier_w = 1.0 - whorl;
                        // Mean == 1.0 (`0.36 + 1.92 / 3 = 1.0`): creates genuine open-bark
                        // trunk windows alternating with bold primary scaffold bursts past year 4.
                        1.0 + tier_w * ((0.36 + 1.92 * u_tier * u_tier) - 1.0)
                    } else {
                        1.0
                    };
                    let expected = expected * whorl_n_mod * tier_mod * (1.0 + 0.22 * whorl);
                    let p_eff_base = if opp > 0.0 {
                        traits.planarity_at(axis) * (1.0 - opp)
                    } else {
                        traits.planarity_at(axis)
                    };
                    let p_eff = if traits.crown_arrest > 0.0 && s.order > 0 {
                        let ceil_b = traits.crown_ceiling_at(base[2]);
                        p_eff_base + ceil_b * (0.85 * (1.0 - opp) - p_eff_base).max(0.0)
                    } else {
                        p_eff_base
                    };
                    let mut dec_phase = s.decussate_phase();
                    for j in 0..expected.ceil() as u32 {
                        let lat_key = key_mix(s.key, u64::from(year), TAG_LAT_KEY, u64::from(j));
                        let lat_key = mc.counting.drawn(lat_key);
                        let bud_raw = super::trait_curves::smoothstep(
                            0.0,
                            0.22,
                            expected - f64::from(j) - 0.78 * cand.u_draw,
                        );
                        if bud_raw == 0.0 {
                            continue;
                        }
                        // Advance decussate phase for every recruited node (`bud_raw > 0`)
                        // independently of `dorm_gate`: since `expected` is independent of `opp`,
                        // both inter-year 90° decussate parity and `opp`-walk continuity hold.
                        let node_dec_phase = dec_phase;
                        if opp > 0.0 {
                            dec_phase = dec_phase.wrapping_add(1) & 0b11;
                        }
                        let inter = if j % 3 == 2 { whorl } else { 0.0 };
                        // Smooth per-bud keyed dormancy attenuation on conifer whorls (`whorl > 0`):
                        // dormant (`1.0`) at `whorl == 0` so broadleaf buds never suffer discrete
                        // birth/death pops on trait walks; broadleaf negative space instead emerges
                        // organically from skewed primary vigor + Beer-Lambert self-pruning.
                        let u_dorm = unit_f64(key_mix(lat_key, 13, 14, 15));
                        let gap_cut = 0.08 * whorl * (1.0 - 0.55 * inter);
                        let dorm_gate = 1.0
                            - whorl
                                * (1.0
                                    - super::trait_curves::smoothstep(0.0, 0.06, u_dorm - gap_cut));
                        let bud = bud_raw * dorm_gate;
                        if bud == 0.0 {
                            continue;
                        }
                        // A bud's rank stays fixed when a neighbour wakes.
                        let rank =
                            (f64::from(j) + 0.5 + unit_f64(lat_key) * 0.5) / (expected + 1.0);
                        // Release proximal ranks earlier, preserving order and the distal endpoint.
                        let rank = rank * (1. - 0.5 * early * (1. - rank));
                        let t_base = t_start + (1.0 - t_start) * rank;
                        let t_attach = t_base + whorl * (0.83 + 0.16 * rank - t_base)
                            - inter * (0.55 - 0.34 * rank);
                        let attach_pos = add(base, scale(leader, t_attach * l_new));
                        let u_phi = unit_f64(key_mix(lat_key, 4, 5, 6)) - 0.5;
                        let (base_spread, whorl_spread) = if s.order == 0 && year >= 2 {
                            (0.95, 0.25)
                        } else {
                            (0.65, 0.30)
                        };
                        // Keep shortest-angle interpolation winding independent of `whorl`,
                        // then apply the whorl-dependent scatter smoothly afterward so
                        // walking `whorl_strength` never crosses a ±π branch cut.
                        let phi_alt =
                            phi0 + f64::from(j) * traits.phyllotaxis_rad + u_phi * base_spread;
                        let phi_sp = if opp > 0.0 {
                            let phi_dec = f64::from(node_dec_phase) * std::f64::consts::FRAC_PI_2;
                            let mut d = (phi_dec - phi_alt).rem_euclid(std::f64::consts::TAU);
                            if d > std::f64::consts::PI {
                                d -= std::f64::consts::TAU;
                            }
                            phi_alt + opp * d
                        } else {
                            phi_alt
                        };
                        let phi_base = if p_eff > 0.0 {
                            let target = phi_f + std::f64::consts::PI * f64::from(j & 1);
                            let mut d = (target - phi_sp).rem_euclid(std::f64::consts::TAU);
                            if d > std::f64::consts::PI {
                                d -= std::f64::consts::TAU;
                            }
                            phi_sp + p_eff * d
                        } else {
                            phi_sp
                        };
                        let phi =
                            phi_base + (1.0 - opp) * (1.0 - p_eff) * u_phi * whorl_spread * whorl;
                        let twin_key = key_mix(s.key, u64::from(year), TAG_LAT_TWIN, u64::from(j));
                        // Unbiased lineage-keyed vigor asymmetry between opposite buds:
                        // both buds are born 180° opposite at the same node, but one side
                        // naturally leads while its partner lags so mature crowns develop
                        // organic broadleaf asymmetry rather than cloned ladder rungs.
                        let (lat_vigor, twin_vigor) = if opp > 0.0 {
                            let asym = 2.0 * unit_f64(key_mix(twin_key, 13, 14, 15)) - 1.0;
                            let lv = if asym > 0.0 {
                                1.0 - opp * 0.42 * asym
                            } else {
                                1.0
                            };
                            let tv = if asym < 0.0 {
                                1.0 + opp * 0.42 * asym
                            } else {
                                1.0
                            };
                            (lv, tv)
                        } else {
                            (1.0, 1.0)
                        };
                        let pitch = unit_f64(key_mix(lat_key, 7, 8, 9)) - 0.5;
                        let pitch_spread = if s.order == 0 && year >= 2 {
                            0.52
                        } else {
                            0.40
                        };
                        let ins_j = ins_lat * (1.0 + pitch_spread * pitch + 0.08 * inter);
                        let strength = unit_f64(key_mix(lat_key, 10, 11, 12));
                        let lat_bud = if opp > 0.0 { bud * lat_vigor } else { bud };
                        let vigor_mult = if s.order == 0 && year >= 4 {
                            // Skewed positive primary vigor (`0.46..1.70`, 3.7x contrast past
                            // juvenile establishment): subordinate buds stay fine twigs and
                            // self-prune naturally in shade while alpha boughs dominate girth.
                            let v_alpha = 0.46 + 1.24 * strength * strength;
                            let v_base = 0.62 + 0.76 * strength;
                            v_base + (1.0 - 0.60 * whorl) * (v_alpha - v_base)
                        } else if cand_reit > 0.0 && year >= 4 {
                            let v_std = 0.60 + 0.80 * strength;
                            let v_alpha = 0.46 + 1.24 * strength * strength;
                            let v_base = 0.62 + 0.76 * strength;
                            let v_stem = v_base + (1.0 - 0.60 * whorl) * (v_alpha - v_base);
                            v_std + cand_reit * (v_stem - v_std)
                        } else {
                            0.60 + 0.80 * strength
                        };
                        let l_lat_j = l_lat * lat_bud * vigor_mult * (1.0 - 0.26 * inter);
                        let (h_lat_raw, s_lat_raw) =
                            lateral_frame(leader, frame, phi, ins_j, traits.shoot_orthotropy);
                        let (h_lat, s_lat) = if traits.crown_arrest > 0.0 && opp < 1.0 {
                            let c_att = traits.crown_ceiling_at(attach_pos[2]) * (1.0 - opp);
                            if c_att > 0.0 && h_lat_raw[2] > 0.0 {
                                let hz_new = h_lat_raw[2] * (1.0 - 0.88 * c_att);
                                let h_flat =
                                    unit_or([h_lat_raw[0], h_lat_raw[1], hz_new], h_lat_raw);
                                (h_flat, parallel_transport(s_lat_raw, h_lat_raw, h_flat))
                            } else {
                                (h_lat_raw, s_lat_raw)
                            }
                        } else {
                            (h_lat_raw, s_lat_raw)
                        };
                        let lat_tip = add(attach_pos, scale(h_lat, l_lat_j));
                        let lat_shoots = traits.birth_n_init(lat_key, l_lat_j, mc);
                        extras.push(TrialSeg {
                            stool: false,
                            parent: cont_idx,
                            base: attach_pos,
                            tip: lat_tip,
                            length: l_lat_j,
                            leaf_area: f64::from(lat_shoots) * a_f,
                            fine_vol: f64::from(lat_shoots) * v_f,
                            is_stem: false,
                            path_len: s.path_len + t_attach * l_new + l_lat_j,
                        });
                        if record {
                            meta_segs.push(CommittedNewSeg {
                                parent: cont_idx,
                                key: lat_key,
                                base: attach_pos,
                                tip: lat_tip,
                                heading: h_lat,
                                side: s_lat,
                                length: l_lat_j,
                                path_len: s.path_len + t_attach * l_new + l_lat_j,
                                pa: pa_lat,
                                share: lat_bud,
                                order: s.order.saturating_add(1),
                                flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                                init_shoots: lat_shoots,
                                is_epicormic: false,
                            });
                            if track_reiter {
                                meta_reiter.push(0.0);
                            }
                        }
                        total_new_shoots += u64::from(lat_shoots);

                        // Opposite-decussate twin lateral at the same node, emerging
                        // smoothly from zero length and zero recruitment as
                        // `oppositeBranching` rises from 0 to 1.
                        if opp > 0.0 {
                            let twin_bud = bud * opp * twin_vigor;
                            let pitch_twin = unit_f64(key_mix(twin_key, 7, 8, 9)) - 0.5;
                            let ins_twin = ins_lat * (1.0 + 0.40 * pitch_twin + 0.08 * inter);
                            let strength_twin = unit_f64(key_mix(twin_key, 10, 11, 12));
                            let l_twin = l_lat
                                * twin_bud
                                * (0.64 + 0.72 * strength_twin)
                                * (1.0 - 0.26 * inter);
                            if l_twin > 0.0 {
                                let phi_twin = phi + std::f64::consts::PI;
                                let (h_twin_raw, s_twin_raw) = lateral_frame(
                                    leader,
                                    frame,
                                    phi_twin,
                                    ins_twin,
                                    traits.shoot_orthotropy,
                                );
                                // Slide the emerging twin's base smoothly from the parent tip
                                // (`t = 1.0`, matching `convert.rs`'s parent anchor) to `t_attach`
                                // so its converted first edge vanishes continuously as `opp -> 0+`
                                // and sits at exact `attach_pos` (`Δs = 0`) at `opp = 1.0`.
                                let twin_t = 1.0 + opp * (t_attach - 1.0);
                                let twin_base = add(base, scale(leader, twin_t * l_new));
                                let (h_twin, s_twin) = if traits.crown_arrest > 0.0 && opp < 1.0 {
                                    let c_att = traits.crown_ceiling_at(twin_base[2]) * (1.0 - opp);
                                    if c_att > 0.0 && h_twin_raw[2] > 0.0 {
                                        let hz_new = h_twin_raw[2] * (1.0 - 0.88 * c_att);
                                        let h_flat = unit_or(
                                            [h_twin_raw[0], h_twin_raw[1], hz_new],
                                            h_twin_raw,
                                        );
                                        (h_flat, parallel_transport(s_twin_raw, h_twin_raw, h_flat))
                                    } else {
                                        (h_twin_raw, s_twin_raw)
                                    }
                                } else {
                                    (h_twin_raw, s_twin_raw)
                                };
                                let twin_tip = add(twin_base, scale(h_twin, l_twin));
                                let twin_shoots = traits.birth_n_init(twin_key, l_twin, mc);
                                extras.push(TrialSeg {
                                    stool: false,
                                    parent: cont_idx,
                                    base: twin_base,
                                    tip: twin_tip,
                                    length: l_twin,
                                    leaf_area: f64::from(twin_shoots) * a_f,
                                    fine_vol: f64::from(twin_shoots) * v_f,
                                    is_stem: false,
                                    path_len: s.path_len + twin_t * l_new + l_twin,
                                });
                                if record {
                                    meta_segs.push(CommittedNewSeg {
                                        parent: cont_idx,
                                        key: twin_key,
                                        base: twin_base,
                                        tip: twin_tip,
                                        heading: h_twin,
                                        side: s_twin,
                                        length: l_twin,
                                        path_len: s.path_len + twin_t * l_new + l_twin,
                                        pa: pa_lat,
                                        share: twin_bud,
                                        order: s.order.saturating_add(1),
                                        flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                                        init_shoots: twin_shoots,
                                        is_epicormic: false,
                                    });
                                    if track_reiter {
                                        meta_reiter.push(0.0);
                                    }
                                }
                                total_new_shoots += u64::from(twin_shoots);
                            }
                        }
                    }
                    if record && opp > 0.0 {
                        meta_segs[cont_meta_idx].flags = (meta_segs[cont_meta_idx].flags
                            & !FLAG_DECUSSATE_MASK)
                            | decussate_flags(dec_phase);
                    }
                }
            }
        }
    }

    let c_fol_fine_new = (total_new_shoots as f64) * traits.fine_shoot_build_cost(r_ls);
    prop.c_fol_fine_new = c_fol_fine_new;
    prop.d_b_fol_fine_new = c_fol_fine_new / (1.0 + traits.growth_resp);
}

#[test]
fn orthotropy_lifts_a_downward_bud_before_transport() {
    let mut previous = -1.;
    for strength in [0., 0.5, 1.] {
        let (h, side) = lateral_frame([1., 0., 0.], [0., 0., -1.], 0., 1., strength);
        assert!(h[2] > previous && h[2] <= 0.);
        assert!(dot(h, side).abs() < 1e-12);
        previous = h[2];
    }
    assert_eq!(previous, 0.);
}
