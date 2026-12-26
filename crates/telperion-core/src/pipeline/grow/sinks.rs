//! Pass 3 non-compounding sink weights, exact `c_est`, and pre-drawn keyed uniforms
//! (`BENCH-V2-DESIGN.md` §5.2 plus `BENCH-V2-RESULTS.md` §2 epicormic delta).

use super::arena::{Arena, Segment, FLAG_SEVERED};
use super::light::{LightField, CELL};
use super::rng::{key_mix, unit_f64, V3};
use super::traits::{whole_shoots, ModelConstants, Traits};
use crate::math::Transcendental;

const TAG_LAT_DRAW: u64 = 0x4C41_5444;
const TAG_BEARER_DRAW: u64 = 0x4245_4152;
const TAG_OPEN_DRAW: u64 = 0x4F50_454E;
const TAG_WAKE_DRAW: u64 = 0x5741_4B45;
const TAG_ABORT_DRAW: u64 = 0x4142_4F52;
const TAG_TERM_CHECK: u64 = 0x5445_524D;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinkKind {
    Apex,
    Bearer,
    Epicormic,
}

#[derive(Debug, Clone)]
pub struct SinkCandidate {
    pub kind: SinkKind,
    pub seg_idx: usize,
    pub weight: f64,
    pub c_est: f64,
    pub ref_share: f64,
    pub l_cap: f64,
    pub g_val: f64,
    pub room: u32,
    pub relay: f64,
    pub u_draw: f64,
    pub grad_light: V3,
    pub pa_new: f64,
    pub share: f64,
    /// Smooth terminal bud hesitation factor in `(0, 1]` (1.0 on ~95% of flushes).
    pub term_check: f64,
}

/// Basal trunk reiteration identity in `[0, 1]` for a sink candidate, derived
/// on demand from `arena.reiter` and `traits.basitony` so `SinkCandidate` adds
/// zero bytes on the dormant path.
#[inline]
pub(crate) fn candidate_reiteration(
    cand: &SinkCandidate,
    segs: &[Segment],
    reiter: &[f64],
    traits: &Traits,
) -> f64 {
    if traits.basitony <= 0.0 && reiter.is_empty() {
        return 0.0;
    }
    match cand.kind {
        SinkKind::Bearer => 0.0,
        SinkKind::Apex => reiter.get(cand.seg_idx).copied().unwrap_or(0.0),
        SinkKind::Epicormic => {
            let s = &segs[cand.seg_idx];
            if traits.basitony > 0.0 && s.order == 0 {
                let base_path = (s.path_len - s.length).max(0.0);
                traits.basitony * (-base_path / (2.0 * traits.shoot_max_m)).exp_fixed()
            } else if s.flags & FLAG_SEVERED != 0 {
                reiter.get(cand.seg_idx).copied().unwrap_or(0.0)
            } else {
                0.0
            }
        }
    }
}

/// What an apex of this order turns to at `tip`: the light gradient, the
/// room its own crown leaves, the gap beside a neighbour's crown and one
/// side's sky light over the other. That last is read over the span the
/// gradient is taken across, for the turning `phototropism` adds.
pub(super) fn light_pull(light: &LightField, traits: &Traits, order: u8, tip: V3) -> V3 {
    let gl = light.gradient(tip);
    let gc = light.crowding_avoidance(tip);
    let gap = light.canopy_gap(tip);
    let reach = 1.2 * traits.branch_activity();
    let side = light.side_light(tip);
    let lean = traits.phototropic_share(order) / (2.0 * CELL);
    [
        gl[0] + 0.30 * gc[0] + reach * gap[0] + lean * side[0],
        gl[1] + 0.30 * gc[1] + reach * gap[1] + lean * side[1],
        gl[2] + 0.30 * gc[2],
    ]
}

/// Pass 3: compute non-compounding sink weights, exact `c_est`, and pre-drawn keyed uniforms.
#[allow(clippy::too_many_arguments)]
pub fn build_sink_candidates(
    arena: &Arena,
    summer: &super::pass2::SummerAssimilate,
    n_cap_by_seg: &[u32],
    shoots_after_p2: &[u32],
    light: &LightField,
    h_tree: f64,
    r_ls: f64,
    n_sap: f64,
    year: u32,
    yr_mod: f64,
    site_bias: [f64; 2],
    c_avail: f64,
    traits: &Traits,
    mc: &ModelConstants,
) -> Vec<SinkCandidate> {
    let segs = &arena.segs;
    let a_f = traits.fine_shoot_leaf_m2;
    let c_shoot = traits.fine_shoot_build_cost(r_ls);
    let c_path_unit = traits.path_unit_cost(n_sap);
    let inv_pipe = 1.0 / (r_ls * 1e4);
    let pa_step_eff = traits.pa_step_eff(mc);
    let root_key = segs[0].key;
    // Continuous low-bole sympodial onset modulated by clear-bole fraction, seed propensity,
    // and continuous relaxation by `(1 - basitony)` so low-forking crowns are never blocked by
    // a hardcoded metre floor (bit-identical when `basitony == 0.0`).
    let fork_prop = unit_f64(key_mix(root_key, 0, TAG_ABORT_DRAW, 1));
    let clear_lift = (2.0 + 0.15 * traits.crown_clear_strength) * traits.crown_clear_frac;
    let (z_fork_lo, z_fork_hi) = if traits.basitony > 0.0 {
        let bas_relax = 1.0 - traits.basitony;
        (
            (0.70 + clear_lift * (0.20 + 0.80 * fork_prop)) * bas_relax,
            (mc.abort_min_h + clear_lift * (0.35 + 0.65 * fork_prop)) * bas_relax,
        )
    } else {
        (
            0.70 + clear_lift * (0.20 + 0.80 * fork_prop),
            mc.abort_min_h + clear_lift * (0.35 + 0.65 * fork_prop),
        )
    };
    let mut cands = Vec::new();

    for (i, s) in segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        let mid = s.midpoint_v3();
        let mid_path = (s.path_len - 0.5 * s.length).max(0.0);
        let l_mid = light.sample(mid);
        let g_mid = traits.hydraulic_g(mid[2], mid_path, mc);
        let p_mid = summer.p_mid[i];
        let c_be_mid = summer.c_be_mid[i];

        // 1. Living terminal apex sink.
        if s.terminal_alive() {
            let reit = arena.seg_reiter(i);
            let tip = s.tip_v3();
            let l_tip = light.sample(tip);
            let g_tip = summer.tip_g(i, arena, traits, mc);
            let g_lateral = g_tip * f64::from(s.recruitment);
            let p_tip = traits.gross_per_m2(l_tip, tip[2], s.path_len, mc);
            let c_be_tip = traits.break_even_c(summer.path_sap_tip[i], r_ls, n_sap)
                * summer.clear_mult_reiter_seg(
                    i,
                    tip[2],
                    h_tree,
                    summer.is_main[i],
                    arena.stem_reiter(i),
                    s.drive,
                    traits,
                )
                - summer.shared_renewal[i];
            let mut v_self = s.extension_with_reiter(reit, traits, mc);
            if s.order == 0 && traits.basal_stool_spread > 0. {
                // A renewing crown divides apical vigour with its basal buds.
                let renewal =
                    traits.basitony * traits.basal_stool_spread * traits.branch_activity();
                v_self /= 1. + renewal * (1. - traits.apical_control);
            }
            // Lever 2a directional PAR growth response on lateral shoots facing the
            // brighter microsite sky hemisphere: softly normalized horizontal projection
            // `(h_xy . bias) / (|h_xy| + 0.15)` fades smoothly to 0 at vertical with
            // zero threshold discontinuity and is zero-sum over azimuth.
            let site_lat_mod = if s.order > 0 {
                let h = s.heading_v3();
                let hxy = h[0].hypot_fixed(h[1]);
                let align = (h[0] * site_bias[0] + h[1] * site_bias[1]) / (hxy + 0.15);
                let excurrent = super::trait_curves::smoothstep(0.51, 0.71, traits.apical_control);
                let gain_base = 0.34 + 1.25 * excurrent + 0.35 * traits.whorl_strength;
                let gain = if reit > 0.0 {
                    gain_base * (1.0 - reit)
                } else {
                    gain_base
                };
                (gain * align).exp_fixed()
            } else {
                1.0
            };
            // Lever 5: Rare smooth developmental terminal bud hesitation on branching main
            // leaders past establishment, producing genuine bayonet crooks and occasional
            // upper-crown codominant leader splits on non-whorl broadleaves (`sympodial_abort > 0`).
            // Keyed on `root_key` + `year` so fixed-seed trait walks experience the exact
            // same hesitation years without discrete leader-key jumps.
            let (term_check, hes_dip) = if s.order == 0 && year >= 4 {
                let u_check = unit_f64(key_mix(root_key, u64::from(year), TAG_TERM_CHECK, 0));
                let h_check = super::trait_curves::smoothstep(2.8, 5.0, tip[2]);
                let p_hes = 0.095 * (1.0 - 0.65 * traits.whorl_strength);
                let dip = h_check * (1.0 - super::trait_curves::smoothstep(0.0, p_hes, u_check));
                (1.0 - 0.45 * traits.branch_activity() * dip, dip)
            } else {
                (1.0, 0.0)
            };
            let arrest = traits.bough_arrest(s) * (1.0 - reit);
            let term_check = term_check * (1.0 - 0.2 * arrest);
            let l_cap = traits.shoot_max_m * v_self * g_tip * yr_mod * site_lat_mod * term_check;
            if p_tip > c_be_tip && l_cap >= mc.min_flush_m {
                let e_k = ((p_tip - c_be_tip) / traits.p_max).clamp(0.0, 1.0);
                let u_abort = unit_f64(key_mix(s.key, u64::from(year), TAG_ABORT_DRAW, 0));
                let h_ramp = super::trait_curves::smoothstep(z_fork_lo, z_fork_hi, tip[2]);
                let p_relay = if reit > 0.0 {
                    traits.relay_prob_eff(h_ramp, s.pa, s.order, reit, mc)
                } else {
                    traits.relay_prob(h_ramp, s.pa, s.order, mc)
                };
                // A more dominant axis yields less to its competitor. Spread
                // each keyed bud's recruitment over a band of abortion rates.
                let base_pressure = p_relay * (1.0 - 0.65 * (1.0 - p_relay) * f64::from(s.drive));
                // Occasional leader-yield codominant fork when a broadleaf terminal bud
                // hesitates (`sympodial_abort > 0`, strictly dormant at `sympodial_abort == 0`).
                let symp_gate = super::trait_curves::smoothstep(0.0, 0.012, traits.sympodial_abort);
                let hes_relay = 0.85 * symp_gate * (1.0 - traits.whorl_strength) * hes_dip;
                let pressure = base_pressure + hes_relay * (1.0 - base_pressure);
                let stem_weight = if s.order == 0 { 1.0 } else { reit };
                let pressure = if traits.crown_arrest > 0.0 && stem_weight > 0.0 {
                    let rel = traits.crown_release_at(tip[2]) * stem_weight;
                    let arrest_relay = rel * (1.0 - s.pa / mc.relay_pa_max).clamp(0.0, 1.0) * 0.85;
                    pressure + arrest_relay * (1.0 - pressure)
                } else {
                    pressure
                };
                let relay = traits.branch_activity()
                    * super::trait_curves::smoothstep(
                        0.64 * u_abort,
                        0.05 + 0.95 * u_abort,
                        pressure,
                    );
                let n_fork = 1.0 + relay;
                let n_b = traits.cauline_frac.clamp(0.0, 1.0)
                    * mc.init_fill_frac
                    * mc.spray_pack
                    * (l_cap / traits.fine_shoot_len_m);

                let pa_lat = traits.crown_lateral_pa(s.pa, stem_weight, tip[2], mc);
                let (m_lat_cap, l_lat_full, _) = traits.lateral_burst_crown(
                    s.pa,
                    traits.differentiation_eff(s.order, reit, mc),
                    stem_weight,
                    tip[2],
                    l_cap,
                    l_cap,
                    g_lateral,
                    mc,
                );
                let (m_lat_cap, l_lat_full, _) =
                    super::bough::release(arrest, m_lat_cap, l_lat_full, 0.0);
                let opp = if traits.opposite_branching < 0.0 {
                    0.0
                } else if traits.opposite_branching > 1.0 {
                    1.0
                } else {
                    traits.opposite_branching
                };
                let (m_full, n_bl) = if pa_lat < 1.0 && l_lat_full >= mc.min_flush_m {
                    let m_base = m_lat_cap
                        * (1. + s.early_release(&arena.reiter, reit, traits))
                        * traits.crown_lateral_keep(relay, stem_weight, tip[2]);
                    let m_eff = if opp > 0.0 {
                        m_base * (1.0 + opp)
                    } else {
                        m_base
                    };
                    (
                        m_eff,
                        traits.cauline_frac.clamp(0.0, 1.0)
                            * mc.init_fill_frac
                            * mc.spray_pack
                            * (l_lat_full / traits.fine_shoot_len_m),
                    )
                } else {
                    (0.0, 0.0)
                };
                let a_est = (n_fork * n_b + m_full * n_bl) * a_f;
                let l_est = n_fork * l_cap + m_full * l_lat_full;
                let prim_wood_c = if s.order == 0 {
                    traits.primary_section_floor() * l_cap * traits.c_wood_cr()
                } else {
                    0.0
                };
                let c_est = (n_fork * n_b + m_full * n_bl) * c_shoot
                    + a_est * (summer.path_sap_tip[i] + l_est * inv_pipe) * c_path_unit
                    + prim_wood_c;
                let w = e_k.powf_fixed(mc.gamma) * c_est * v_self;
                if w > 0.0 {
                    cands.push(SinkCandidate {
                        kind: SinkKind::Apex,
                        seg_idx: i,
                        weight: w,
                        c_est,
                        ref_share: 0.0,
                        l_cap,
                        g_val: g_lateral,
                        room: 0,
                        relay,
                        u_draw: unit_f64(key_mix(s.key, u64::from(year), TAG_LAT_DRAW, 0)),
                        grad_light: light_pull(light, traits, s.order, tip),
                        pa_new: s.pa,
                        share: 1.0,
                        term_check,
                    });
                }
            }
        }

        // 2. Bearer fine-foliage expansion sink (no apical-dominance inhibition).
        if p_mid > c_be_mid {
            let empty = n_cap_by_seg[i].saturating_sub(shoots_after_p2[i]);
            let room = whole_shoots(
                f64::from(empty) * traits.opened_share(p_mid, c_be_mid),
                unit_f64(key_mix(s.key, u64::from(year), TAG_OPEN_DRAW, 0)),
            );
            if room > 0 {
                let e_k = ((p_mid - c_be_mid) / traits.p_max).clamp(0.0, 1.0);
                let c_est =
                    f64::from(room) * (c_shoot + a_f * summer.path_sap_mid[i] * c_path_unit);
                let w = e_k.powf_fixed(mc.gamma) * c_est;
                if w > 0.0 {
                    cands.push(SinkCandidate {
                        kind: SinkKind::Bearer,
                        seg_idx: i,
                        weight: w,
                        c_est,
                        ref_share: 0.0,
                        l_cap: 0.0,
                        g_val: g_mid,
                        room,
                        relay: 0.0,
                        u_draw: unit_f64(key_mix(s.key, u64::from(year), TAG_BEARER_DRAW, 0)),
                        grad_light: [0.0; 3],
                        pa_new: s.pa,
                        share: 1.0,
                        term_check: 1.0,
                    });
                }
            }
        }

        // 3. Epicormic & basitonic proximal collar wake candidate (per-metre
        // subdivision-invariant rate + Barthélémy & Caraglio 2007 peripheral
        // pauperization; basitony wakes juvenile proximal collar buds without
        // wounding and reiterates trunk identity smoothly by degree).
        if s.dormant_buds >= 1.0 && p_mid > c_be_mid && s.peak_distal_leaf > 0.0 {
            let delta_loss =
                (1.0 - summer.a_above_summer[i] / s.peak_distal_leaf.max(1e-3)).clamp(0.0, 1.0);
            let light_gate = l_mid / (l_mid + traits.light_half);
            // A wound releases the buds beside it whatever leaf the wood
            // has lost; the term is exactly zero where there is no wound.
            let p_epi = traits.branch_activity()
                * mc.r_wake
                * s.length
                * (delta_loss * delta_loss)
                * light_gate
                * g_mid
                + traits.branch_activity()
                    * mc.r_release
                    * (f64::from(s.wound) / 255.0)
                    * s.length
                    * light_gate
                    * g_mid;
            let (p_basal, reit) = if traits.basitony > 0.0 && s.order == 0 {
                let base_path = (s.path_len - s.length).max(0.0);
                // Higher basitony concentrates basal release continuously closer to the
                // root collar (relative to the species' own shoot scale) while keeping
                // low-basitony multi-stem crowns organically distributed near the base.
                let prox_scale = (1.25 - 0.55 * traits.basitony) * traits.shoot_max_m;
                let prox = (-base_path / prox_scale).exp_fixed();
                let wood_sec = (s.section - arena.seg_storage(i)).max(0.0);
                let diam_wood = 2.0 * (wood_sec / std::f64::consts::PI).sqrt();
                let bark_gate = (-diam_wood / (1.5 * mc.d_bark_m)).exp_fixed();
                // The initial flush retains its bud complement as internodes shorten.
                let flush_units = if i == 0 && traits.basal_bud_release > 0. {
                    s.length / (traits.shoot_max_m * traits.establishment(1.))
                } else {
                    s.length / traits.shoot_max_m
                };
                let p_b = traits.branch_activity()
                    * traits.basitony
                    * flush_units
                    * prox
                    * bark_gate
                    * light_gate
                    * g_mid;
                let prox_r = (-base_path / (2.0 * traits.shoot_max_m)).exp_fixed();
                // Protected crown buds remain available under closing bark.
                // Move renewal towards the collar as its own reserves grow.
                let spread = traits.basal_stool_spread;
                let crown = if i == 0 {
                    traits.branch_activity() * traits.basitony * flush_units * g_mid
                } else {
                    0.
                };
                (p_b + spread * (crown - p_b), traits.basitony * prox_r)
            } else if s.flags & FLAG_SEVERED != 0 {
                (0.0, arena.seg_reiter(i))
            } else {
                (0.0, 0.0)
            };
            let p_wake = if p_basal > 0.0 {
                p_epi + p_basal
            } else {
                p_epi
            };
            let u_wake = unit_f64(key_mix(s.key, u64::from(year), TAG_WAKE_DRAW, 0));
            if u_wake < p_wake {
                let pa_epi_std =
                    s.pa.max(pa_step_eff.max(mc.epi_pa_floor).min(mc.epi_pa_cap))
                        .min(1.0);
                let pa_epi = if reit > 0.0 {
                    let pa_basal = (s.pa + pa_step_eff * (1.0 - reit)).min(1.0);
                    let basal_share = if p_basal > 0.0 {
                        p_basal / p_wake.max(mc.eps_div)
                    } else {
                        0.0
                    };
                    let blend = basal_share.max(reit);
                    pa_epi_std + blend * (pa_basal - pa_epi_std)
                } else {
                    pa_epi_std
                };
                let wake_ramp = if reit > 0.0 {
                    mc.r_wake + reit * (0.20 - mc.r_wake)
                } else {
                    mc.r_wake
                };
                let share = super::trait_curves::smoothstep(0.0, wake_ramp, p_wake - u_wake);
                let v_epi = traits.vigor(pa_epi, mc) * share * f64::from(s.recruitment);
                let l_cap_epi = traits.shoot_max_m
                    * v_epi
                    * g_mid
                    * summer.extension_factor(i, mid_path, traits)
                    * traits.establishment(reit);
                if l_cap_epi >= mc.min_flush_m {
                    let e_k = ((p_mid - c_be_mid) / traits.p_max).clamp(0.0, 1.0);
                    let n_be =
                        mc.init_fill_frac * mc.spray_pack * (l_cap_epi / traits.fine_shoot_len_m);
                    let c_est = n_be * c_shoot
                        + (n_be * a_f)
                            * (summer.path_sap_mid[i] + l_cap_epi * inv_pipe)
                            * c_path_unit;
                    let w = e_k.powf_fixed(mc.gamma) * c_est * v_epi;
                    if w > 0.0 {
                        cands.push(SinkCandidate {
                            kind: SinkKind::Epicormic,
                            seg_idx: i,
                            weight: w,
                            c_est,
                            ref_share: 0.0,
                            l_cap: l_cap_epi,
                            g_val: g_mid,
                            room: 0,
                            relay: 0.0,
                            u_draw: 0.0,
                            grad_light: [0.0; 3],
                            pa_new: pa_epi,
                            share,
                            term_check: 1.0,
                        });
                    }
                }
            }
        }
    }

    let w_total: f64 = cands.iter().map(|c| c.weight).sum();
    if w_total > 0.0 {
        for c in &mut cands {
            c.ref_share = (c_avail * (c.weight / w_total)) / c.c_est.max(mc.eps_div);
        }
    }
    cands
}
