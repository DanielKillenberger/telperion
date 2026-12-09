//! Pass 4a pure monotone proposal generator `BuildProposal(s)` (`BENCH-V2-DESIGN.md` §5.2).

use super::arena::{Segment, FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
use super::mechanics::TrialSeg;
use super::rng::{
    add, any_perp, cross, dot, key_mix, norm, parallel_transport, rodrigues, scale, sub, unit_f64,
    unit_or, wander_perp, V3,
};
use super::sinks::{SinkCandidate, SinkKind};
use super::traits::{ModelConstants, Traits};
use crate::math::Transcendental;

const TAG_WANDER: u64 = 0x5741_4E44;
const TAG_CONT_KEY: u64 = 0x434F_4E54;
const TAG_RELAY_DOM: u64 = 0x5244_4F4D;
const TAG_RELAY_SIS: u64 = 0x5253_4953;
const TAG_LAT_KEY: u64 = 0x4C41_544B;
const TAG_EPI_KEY: u64 = 0x4550_494B;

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
    pub order: u8,
    pub flags: u8,
    pub init_shoots: u32,
    pub is_epicormic: bool,
}

#[derive(Default)]
pub struct Proposal {
    pub extras: Vec<TrialSeg>,
    pub meta_segs: Vec<CommittedNewSeg>,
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
        self.bearer_add.clear();
        self.cont_parents.clear();
        self.epi_parents.clear();
        self.c_fol_fine_new = 0.0;
        self.d_b_fol_fine_new = 0.0;
    }
}

/// What one candidate's proposal reads that no probe's scale changes, worked
/// out once a year before the solver's first probe.
#[derive(Debug, Clone, Copy)]
pub enum CandPlan {
    Bearer,
    /// The epicormic shoot's seat, frame and key.
    Epicormic {
        mid: V3,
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
    plan.clear();
    plan.extend(cands.iter().map(|cand| {
        let s = &segs[cand.seg_idx];
        match cand.kind {
            SinkKind::Bearer => CandPlan::Bearer,
            SinkKind::Epicormic => {
                let h_par = s.heading_v3();
                let sd_par = s.side_v3();
                let phi_epi = unit_f64(key_mix(s.key, u64::from(year), TAG_EPI_KEY, 1))
                    * 2.0
                    * std::f64::consts::PI;
                let (h_out, _) = tilt_from_frame(h_par, sd_par, phi_epi, traits.insertion_at(s.pa));
                let h_epi = unit_or(
                    add(
                        scale(h_out, 1.0 - mc.epicormic_up_blend),
                        scale([0.0, 0.0, 1.0], mc.epicormic_up_blend),
                    ),
                    [0.0, 0.0, 1.0],
                );
                CandPlan::Epicormic {
                    mid: s.midpoint_v3(),
                    heading: h_epi,
                    side: parallel_transport(sd_par, h_par, h_epi),
                    key: key_mix(s.key, u64::from(year), TAG_EPI_KEY, 0),
                }
            }
            SinkKind::Apex => CandPlan::Apex {
                heading: s.heading_v3(),
                side: s.side_v3(),
                steer: steer_dir(s, cand.grad_light, year, traits, mc),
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
fn steer_dir(s: &Segment, grad_light: V3, year: u32, traits: &Traits, mc: &ModelConstants) -> V3 {
    let h = s.heading_v3();
    let sd = s.side_v3();
    let lam_c = traits.lam_clamped(mc);

    let g_perp_raw = sub(grad_light, scale(h, dot(grad_light, h)));
    let g_mag = norm(g_perp_raw);
    let g_perp = if g_mag > mc.eps_div {
        scale(g_perp_raw, 1.0 / (g_mag + mc.g_light_half))
    } else {
        [0.0; 3]
    };

    let (u_trop, tau) = if s.order == 0 {
        let crown_relax = (1.0 - (1.0 - lam_c) * s.pa).max(0.15);
        ([0.0, 0.0, 1.0], traits.tropism_at(s.pa) * crown_relax)
    } else {
        let tip = s.tip_v3();
        let r_h = tip[0].hypot_fixed(tip[1]);
        let theta = traits.bough_pitch_at(s.pa, r_h);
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
        let tau_lat = traits.tropism_at(s.pa) * (1.0 - 0.5 * lam_c);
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
        if ortho_w > 0.0 {
            let tau_up = traits.tropism_at(s.pa) * (1.0 - (1.0 - lam_c) * s.pa).max(0.15);
            let u_mix = unit_or(
                add(scale(u_lat, 1.0 - ortho_w), scale([0.0, 0.0, 1.0], ortho_w)),
                [0.0, 0.0, 1.0],
            );
            (u_mix, tau_lat + ortho_w * (tau_up - tau_lat))
        } else {
            (u_lat, tau_lat)
        }
    };

    let trop_perp = sub(u_trop, scale(h, dot(u_trop, h)));
    let eta = wander_perp(key_mix(s.key, u64::from(year), TAG_WANDER, 0), h, sd);
    // Lateral branches actively steer toward local light gradients and away from
    // crowded neighbouring foliage so growth organically discovers open 3D space
    // instead of following a rigid predetermined rail; vertical trunk leaders
    // keep their authored phototropism.
    let seek = traits.phototropism + if s.order > 0 { 0.24 } else { 0.0 };
    add(
        add(scale(trop_perp, tau), scale(g_perp, seek)),
        scale(eta, traits.wander_at(s.pa)),
    )
}

fn tilt_from_frame(h: V3, sd: V3, phi: f64, angle: f64) -> (V3, V3) {
    let bn = unit_or(cross(h, sd), any_perp(h));
    let radial = add(scale(sd, phi.cos_fixed()), scale(bn, phi.sin_fixed()));
    let rot_ax = unit_or(cross(h, radial), bn);
    let h_out = unit_or(rodrigues(h, rot_ax, angle), h);
    let s_out = parallel_transport(sd, h, h_out);
    (h_out, s_out)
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
    prop.clear();
    if s_scale <= 0.0 {
        return;
    }
    let Proposal {
        extras,
        meta_segs,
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
                let path_len = (s.path_len - 0.5 * s.length).max(0.0) + l_epi;
                extras.push(TrialSeg {
                    parent: cand.seg_idx,
                    base: mid,
                    tip,
                    length: l_epi,
                    leaf_area: f64::from(init_shoots) * a_f,
                    fine_vol: f64::from(init_shoots) * v_f,
                    is_stem: false,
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
                        order: 1,
                        flags: FLAG_ALIVE
                            | if cand.pa_new < 1.0 {
                                FLAG_TERMINAL_ALIVE
                            } else {
                                0
                            },
                        init_shoots,
                        is_epicormic: true,
                    });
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
                let (h_prime, s_prime) = steered(heading, side, steer, l_new);
                if record {
                    cont_parents.push(cand.seg_idx);
                }

                if cand.do_relay {
                    let phi0 = unit_f64(key_mix(s.key, u64::from(year), TAG_RELAY_DOM, 1))
                        * 2.0
                        * std::f64::consts::PI;
                    let ins = traits.insertion_at(s.pa);
                    let forks = [
                        (
                            TAG_RELAY_DOM,
                            phi0,
                            mc.relay_dom_angle_frac * ins,
                            traits.pa_step_yr(s.pa, mc),
                            s.order,
                        ),
                        (
                            TAG_RELAY_SIS,
                            phi0 + std::f64::consts::PI,
                            mc.relay_sis_angle_frac * ins,
                            (s.pa + mc.relay_pa_frac * pa_step_eff).min(1.0),
                            s.order.saturating_add(1),
                        ),
                    ];
                    for (tag, phi, ang, pa_f, ord_f) in forks {
                        let (hf, sf) = tilt_from_frame(h_prime, s_prime, phi, ang);
                        let tip = add(base, scale(hf, l_new));
                        let key = key_mix(s.key, u64::from(year), tag, 0);
                        let init_shoots = traits.birth_n_init(key, l_new, mc);
                        extras.push(TrialSeg {
                            parent: cand.seg_idx,
                            base,
                            tip,
                            length: l_new,
                            leaf_area: f64::from(init_shoots) * a_f,
                            fine_vol: f64::from(init_shoots) * v_f,
                            is_stem: ord_f == 0,
                        });
                        if record {
                            meta_segs.push(CommittedNewSeg {
                                parent: cand.seg_idx,
                                key,
                                base,
                                tip,
                                heading: hf,
                                side: sf,
                                length: l_new,
                                path_len: s.path_len + l_new,
                                pa: pa_f,
                                order: ord_f,
                                flags: FLAG_ALIVE
                                    | if pa_f < 1.0 { FLAG_TERMINAL_ALIVE } else { 0 },
                                init_shoots,
                                is_epicormic: false,
                            });
                        }
                        total_new_shoots += u64::from(init_shoots);
                    }
                } else {
                    let cont_idx = n_base + extras.len();
                    let cont_tip = add(base, scale(h_prime, l_new));
                    let cont_key = key_mix(s.key, u64::from(year), TAG_CONT_KEY, 0);
                    let pa_cont = traits.pa_step_yr(s.pa, mc);
                    let cont_shoots = traits.birth_n_init(cont_key, l_new, mc);
                    extras.push(TrialSeg {
                        parent: cand.seg_idx,
                        base,
                        tip: cont_tip,
                        length: l_new,
                        leaf_area: f64::from(cont_shoots) * a_f,
                        fine_vol: f64::from(cont_shoots) * v_f,
                        is_stem: s.order == 0,
                    });
                    if record {
                        meta_segs.push(CommittedNewSeg {
                            parent: cand.seg_idx,
                            key: cont_key,
                            base,
                            tip: cont_tip,
                            heading: h_prime,
                            side: s_prime,
                            length: l_new,
                            path_len: s.path_len + l_new,
                            pa: pa_cont,
                            order: s.order,
                            flags: FLAG_ALIVE
                                | if pa_cont < 1.0 {
                                    FLAG_TERMINAL_ALIVE
                                } else {
                                    0
                                },
                            init_shoots: cont_shoots,
                            is_epicormic: false,
                        });
                    }
                    total_new_shoots += u64::from(cont_shoots);

                    let pa_lat = s.pa + pa_step_eff;
                    let (m_exp, l_lat, t_start) =
                        traits.lateral_burst(s.pa, l_new, cand.l_cap, cand.g_val, mc);
                    if pa_lat < 1.0 && l_lat >= mc.min_flush_m {
                        let m_fl = m_exp.floor();
                        let m = (m_fl as u32) + u32::from(cand.u_draw < (m_exp - m_fl));
                        let phi0 = unit_f64(key_mix(s.key, u64::from(year), TAG_LAT_KEY, 999))
                            * 2.0
                            * std::f64::consts::PI;
                        let ins_lat = traits.insertion_at(s.pa);
                        let p_eff = traits.planarity_at(s.pa);
                        let bn_p = unit_or(cross(h_prime, s_prime), any_perp(h_prime));
                        let flank_p = unit_or(cross([0.0, 0.0, 1.0], h_prime), s_prime);
                        let phi_f = dot(flank_p, bn_p).atan2_fixed(dot(flank_p, s_prime));
                        let pa_band = if traits.pa_step_branch > 0.10 {
                            traits.pa_step_branch
                        } else {
                            0.10
                        };
                        let u_raw = s.pa / pa_band;
                        let u_w = if u_raw < 0.0 {
                            0.0
                        } else if u_raw > 1.0 {
                            1.0
                        } else {
                            u_raw
                        };
                        let ws = if traits.whorl_strength < 0.0 {
                            0.0
                        } else if traits.whorl_strength > 1.0 {
                            1.0
                        } else {
                            traits.whorl_strength
                        };
                        let whorl_w = ws * (1.0 - u_w * u_w * u_w);
                        let n_whorl_raw = (f64::from(m) * 0.68).ceil() as u32;
                        let n_whorl = if m <= 3 {
                            m
                        } else if n_whorl_raw < 2 {
                            2
                        } else if n_whorl_raw > m {
                            m
                        } else {
                            n_whorl_raw
                        };
                        let n_inter = m.saturating_sub(n_whorl);
                        for j in 0..m {
                            let lat_key =
                                key_mix(s.key, u64::from(year), TAG_LAT_KEY, u64::from(j));
                            let t_base =
                                t_start + (1.0 - t_start) * (f64::from(j + 1) / f64::from(m + 1));
                            let is_inter = whorl_w > 0.0 && n_inter > 0 && j >= n_whorl;
                            let t_attach = if whorl_w > 0.0 {
                                let u_t = unit_f64(key_mix(lat_key, 1, 2, 3));
                                let t_org = if is_inter {
                                    let idx_i = j - n_whorl;
                                    0.28 + 0.50
                                        * ((f64::from(idx_i) + 0.25 + 0.50 * u_t)
                                            / f64::from(n_inter))
                                } else {
                                    0.83 + 0.16
                                        * ((f64::from(j) + 0.20 + 0.60 * u_t) / f64::from(n_whorl))
                                };
                                t_base + whorl_w * (t_org - t_base)
                            } else {
                                t_base
                            };
                            let attach_pos = add(base, scale(h_prime, t_attach * l_new));
                            let phi_jitter = if whorl_w > 0.0 {
                                (unit_f64(key_mix(lat_key, 4, 5, 6)) - 0.5) * 0.50 * whorl_w
                            } else {
                                0.0
                            };
                            let phi_sp = phi0 + f64::from(j) * traits.phyllotaxis_rad + phi_jitter;
                            let phi = if p_eff > 0.0 {
                                let target = phi_f + std::f64::consts::PI * f64::from(j & 1);
                                let mut d = (target - phi_sp).rem_euclid(std::f64::consts::TAU);
                                if d > std::f64::consts::PI {
                                    d -= std::f64::consts::TAU;
                                }
                                phi_sp + p_eff * d
                            } else {
                                phi_sp
                            };
                            let ins_j = if whorl_w > 0.0 {
                                let pitch_j =
                                    (unit_f64(key_mix(lat_key, 7, 8, 9)) - 0.5) * 0.34 * whorl_w
                                        + if is_inter { 0.08 * whorl_w } else { 0.0 };
                                let raw_ins = ins_lat + pitch_j;
                                if raw_ins < 0.35 {
                                    0.35
                                } else if raw_ins > 2.20 {
                                    2.20
                                } else {
                                    raw_ins
                                }
                            } else {
                                ins_lat
                            };
                            let l_lat_j = if whorl_w > 0.0 {
                                let u_l = unit_f64(key_mix(lat_key, 10, 11, 12));
                                let factor = if is_inter {
                                    0.60 + 0.28 * u_l
                                } else {
                                    0.78 + 0.44 * u_l
                                };
                                l_lat * (1.0 + whorl_w * (factor - 1.0))
                            } else {
                                l_lat
                            };
                            let (h_lat, s_lat) = tilt_from_frame(h_prime, s_prime, phi, ins_j);
                            let lat_tip = add(attach_pos, scale(h_lat, l_lat_j));
                            let lat_shoots = traits.birth_n_init(lat_key, l_lat_j, mc);
                            extras.push(TrialSeg {
                                parent: cont_idx,
                                base: attach_pos,
                                tip: lat_tip,
                                length: l_lat_j,
                                leaf_area: f64::from(lat_shoots) * a_f,
                                fine_vol: f64::from(lat_shoots) * v_f,
                                is_stem: false,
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
                                    order: s.order.saturating_add(1),
                                    flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                                    init_shoots: lat_shoots,
                                    is_epicormic: false,
                                });
                            }
                            total_new_shoots += u64::from(lat_shoots);
                        }
                    }
                }
            }
        }
    }

    let c_fol_fine_new = (total_new_shoots as f64) * traits.fine_shoot_build_cost(r_ls);
    prop.c_fol_fine_new = c_fol_fine_new;
    prop.d_b_fol_fine_new = c_fol_fine_new / (1.0 + traits.growth_resp);
}
