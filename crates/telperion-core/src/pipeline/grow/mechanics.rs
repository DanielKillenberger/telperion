//! Pure `solve_sections` (pipe + safeguarded bracketed mechanical load wood)
//! operating on frozen annual snapshot (`BENCH-V2-DESIGN.md` §5).

use super::arena::{Count, Segment};
use super::rng::V3;
use super::storage::Deposit;
use super::traits::{Traits, GRAVITY};
use crate::math::Transcendental;

/// Pre-packed per-segment geometry for sequential, cache-friendly solver probes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BaseGeom {
    pub(crate) parent: u32,
    pub(crate) is_stem: bool,
    pub(crate) len: f64,
    pub(crate) mid: [f64; 3],
    pub(crate) off: [f64; 3],
}

/// Frozen start-of-commit annual retirement snapshot (computed ONCE per year).
#[derive(Debug, Clone)]
pub struct AnnualSnapshot {
    pub t_prev: Vec<f64>,
    pub s_kept: Vec<f64>,
    /// Parenchyma area each section held, as `Arena::storage` keeps it.
    pub st_prev: Vec<f64>,
    /// What each segment stands for, as `Arena::counts` keeps it.
    pub(crate) counts: Vec<Count>,
    pub(crate) geom: Vec<BaseGeom>,
}

impl AnnualSnapshot {
    pub fn zero_aging(n: usize) -> Self {
        Self {
            t_prev: vec![0.0; n],
            s_kept: vec![0.0; n],
            st_prev: Vec::new(),
            counts: Vec::new(),
            geom: Vec::new(),
        }
    }

    pub fn from_segments(segs: &[Segment], storage: &[f64], n_sap: f64) -> Self {
        let keep = (1.0 - 1.0 / n_sap).clamp(0.0, 1.0);
        let n = segs.len();
        let mut t_prev = Vec::with_capacity(n);
        let mut s_kept = Vec::with_capacity(n);
        let mut geom = Vec::with_capacity(n);
        for seg in segs {
            t_prev.push(seg.section);
            s_kept.push(seg.sapwood * keep);
            let b = seg.base_v3();
            let t = seg.tip_v3();
            let off = if seg.parent == u32::MAX {
                [0.0; 3]
            } else {
                let pb = segs[seg.parent as usize].base_v3();
                [b[0] - pb[0], b[1] - pb[1], b[2] - pb[2]]
            };
            geom.push(BaseGeom {
                parent: seg.parent,
                is_stem: seg.order == 0,
                len: seg.length,
                mid: [
                    0.5 * (t[0] - b[0]),
                    0.5 * (t[1] - b[1]),
                    0.5 * (t[2] - b[2]),
                ],
                off,
            });
        }
        Self {
            t_prev,
            s_kept,
            st_prev: storage.to_vec(),
            counts: Vec::new(),
            geom,
        }
    }

    /// Copies a segment stands for in the whole tree; a new shoot stands for
    /// as many as its bearer.
    pub(super) fn copies(&self, mut idx: usize, extras: &[TrialSeg]) -> f64 {
        if self.counts.is_empty() {
            return 1.0;
        }
        while let Some(e) = idx.checked_sub(self.geom.len()) {
            idx = extras[e].parent;
        }
        self.counts[idx].copies
    }
}

/// Lightweight tentative segment evaluated during Pass 4 trials without mutating the arena.
#[derive(Debug, Clone)]
pub struct TrialSeg {
    pub stool: bool,
    pub parent: usize, // index into 0..(existing.len() + extras.len())
    pub base: V3,
    pub tip: V3,
    pub length: f64,
    pub leaf_area: f64,
    pub fine_vol: f64,
    pub is_stem: bool,
    /// Water path from the collar to this shoot's tip, as the arena will
    /// hold it once the shoot is committed.
    pub path_len: f64,
}

#[derive(Debug, Clone)]
pub struct SectionSolve {
    pub t_final: Vec<f64>,
    pub s_final: Vec<f64>,
    /// Parenchyma area within each `t_final`; empty where the tree holds none.
    pub st_final: Vec<f64>,
    pub d_b_wood: f64,
    pub c_wood: f64,
    pub mech_bound_count: usize,
    pub total_evaluated: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SectionSummary {
    pub d_b_wood: f64,
    pub c_wood: f64,
    pub mech_bound_count: usize,
    pub total_evaluated: usize,
}

/// Deterministic IEEE 754 cube root for `x > 0` using bit-seeded Halley iteration
/// (cubic convergence to `< 1e-12` in 2 steps, identical across x86_64/ARM/Wasm).
#[inline]
fn fast_cbrt_pos(x: f64) -> f64 {
    if !(1e-300..=1e300).contains(&x) {
        return x.cbrt_fixed();
    }
    let mut y = f64::from_bits(x.to_bits() / 3 + 0x2a9f_7893_e000_0000);
    let y3 = y * y * y;
    y *= (y3 + 2.0 * x) / (2.0 * y3 + x);
    let y3 = y * y * y;
    y * ((y3 + 2.0 * x) / (2.0 * y3 + x))
}

#[inline]
pub fn t_mech_of_moment(m_nm: f64, sigma_work_pa: f64) -> f64 {
    if m_nm <= 0.0 {
        return 0.0;
    }
    let inner = (4.0 * m_nm) / (std::f64::consts::PI * sigma_work_pa);
    std::f64::consts::PI * inner.cbrt_fixed().powi(2)
}

#[inline]
pub fn stress_of_section(m_nm: f64, t_m2: f64) -> f64 {
    if m_nm <= 0.0 || t_m2 <= 0.0 {
        return 0.0;
    }
    let r = (t_m2 / std::f64::consts::PI).sqrt();
    (4.0 * m_nm) / (std::f64::consts::PI * r * r * r)
}

/// Safeguarded bracketed solver for `T >= t_pipe` satisfying `sigma(M(T), T) <= sigma_work_pa`.
/// Combines self-weight gravity moment and aerodynamic wind-drag moment in quadrature;
/// handles opposing distal and own-wood moments safely by IVT bracketing (`T_mech = O(T^(2/3))`).
pub fn solve_mechanical_section(
    t_pipe: f64,
    q_ext: [f64; 2],
    own_coeff: [f64; 2],
    m_wind_sq: f64,
    sigma_work_pa: f64,
) -> (f64, bool) {
    const G2: f64 = GRAVITY * GRAVITY;
    let qx0 = q_ext[0] + own_coeff[0] * t_pipe;
    let qy0 = q_ext[1] + own_coeff[1] * t_pipe;
    let m2_0 = G2 * (qx0 * qx0 + qy0 * qy0) + m_wind_sq;
    // Exact algebraic check for `t_mech_of_moment(sqrt(m2_0), sigma) <= t_pipe`:
    // pi * (4*M / (pi*sigma))^(2/3) <= T  <=>  M^2 <= (sigma^2 / (16*pi)) * T^3.
    let cap_coeff = (sigma_work_pa * sigma_work_pa) / (16.0 * std::f64::consts::PI);
    if m2_0 <= cap_coeff * (t_pipe * t_pipe * t_pipe) {
        return (t_pipe, false);
    }

    let inv_cap = 1.0 / cap_coeff;
    let m2_at = |t: f64| -> f64 {
        let qx = q_ext[0] + own_coeff[0] * t;
        let qy = q_ext[1] + own_coeff[1] * t;
        G2 * (qx * qx + qy * qy) + m_wind_sq
    };
    let ok_at = |t: f64, factor: f64| -> bool {
        let lim = t * factor;
        m2_at(t) <= cap_coeff * (lim * lim * lim)
    };
    let req_at = |t: f64| -> f64 {
        let m2 = m2_at(t);
        if m2 <= 0.0 {
            0.0
        } else {
            fast_cbrt_pos(m2 * inv_cap)
        }
    };

    let r0 = fast_cbrt_pos(m2_0 * inv_cap);
    if r0 <= t_pipe {
        return (t_pipe, false);
    }
    // Fast path: algebraic check avoids a second cube root whenever opposing
    // own-wood moment lowers M(r0) below M(t_pipe); otherwise 1-2 fixed-point
    // steps cover wind-dominated and monotonic loads without 28-step bisection.
    let m2_1 = m2_at(r0);
    if m2_1 <= cap_coeff * (r0 * r0 * r0) {
        return (r0, true);
    }
    let r1 = fast_cbrt_pos(m2_1 * inv_cap);
    if r1 <= r0 * 1.0005 {
        let hi_fast = r0.max(r1);
        if ok_at(hi_fast, 1.0002) {
            return (hi_fast, true);
        }
    }
    let r2 = req_at(r1);
    if r2 <= r1 * 1.0005 {
        let hi_fast = r1.max(r2);
        if ok_at(hi_fast, 1.0002) {
            return (hi_fast, true);
        }
    }

    let mut lo = t_pipe;
    let mut hi = (2.0 * t_pipe).max(r0 * 1.05).max(1e-10);
    for _ in 0..64 {
        if ok_at(hi, 1.0) {
            break;
        }
        lo = hi;
        hi *= 2.0;
    }
    assert!(
        ok_at(hi, 1.0),
        "mechanical upper bracket failed to converge: hi={hi}"
    );

    for _ in 0..28 {
        if (hi - lo) <= 1e-4 * hi.max(1e-12) {
            break;
        }
        let mid = 0.5 * (lo + hi);
        if ok_at(mid, 1.0) {
            hi = mid;
        } else {
            lo = mid;
        }
    }

    let final_stress = stress_of_section(m2_at(hi).sqrt(), hi);
    assert!(
        final_stress <= 1.001 * sigma_work_pa + 1e-3,
        "mechanical residual stress violated: {final_stress} > {sigma_work_pa}"
    );
    (hi, true)
}

/// Reusable per-solve scratch buffers avoiding multi-MB heap churn across solver probes.
#[derive(Default)]
pub struct SectionScratch {
    a_above: Vec<f64>,
    w_sub: Vec<f64>,
    q_sub: Vec<[f64; 2]>,
    qa_sub: Vec<[f64; 3]>,
    pub(crate) t_final: Vec<f64>,
    pub(crate) s_final: Vec<f64>,
    pub(crate) best_t: Vec<f64>,
    pub(crate) best_s: Vec<f64>,
    pub(crate) st_final: Vec<f64>,
    pub(crate) best_st: Vec<f64>,
    st_bound: Vec<f64>,
}

/// Pure bottom-up pipe + safeguarded self-weight & wind-drag mechanical solve against frozen `snapshot`.
#[allow(clippy::too_many_arguments)]
pub fn solve_sections(
    snapshot: &AnnualSnapshot,
    segs: &[Segment],
    leaf_by_seg: &[f64],
    fine_vol_by_seg: &[f64],
    extras: &[TrialSeg],
    r_ls: f64,
    wind_drag_pa: f64,
    traits: &Traits,
) -> SectionSolve {
    let mut scratch = SectionScratch::default();
    solve_sections_with_scratch(
        snapshot,
        segs,
        leaf_by_seg,
        fine_vol_by_seg,
        extras,
        r_ls,
        wind_drag_pa,
        traits,
        &mut scratch,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn solve_sections_with_scratch(
    snapshot: &AnnualSnapshot,
    segs: &[Segment],
    leaf_by_seg: &[f64],
    fine_vol_by_seg: &[f64],
    extras: &[TrialSeg],
    r_ls: f64,
    wind_drag_pa: f64,
    traits: &Traits,
    scratch: &mut SectionScratch,
) -> SectionSolve {
    let summary = solve_sections_into_scratch(
        snapshot,
        segs,
        leaf_by_seg,
        fine_vol_by_seg,
        extras,
        r_ls,
        wind_drag_pa,
        traits,
        scratch,
    );
    SectionSolve {
        t_final: scratch.t_final.clone(),
        s_final: scratch.s_final.clone(),
        st_final: scratch.st_final.clone(),
        d_b_wood: summary.d_b_wood,
        c_wood: summary.c_wood,
        mech_bound_count: summary.mech_bound_count,
        total_evaluated: summary.total_evaluated,
    }
}

/// Solves pipe + mechanical sections directly into `scratch.t_final` and
/// `scratch.s_final` without allocating new output vectors per solver probe.
#[allow(clippy::too_many_arguments)]
pub fn solve_sections_into_scratch(
    snapshot: &AnnualSnapshot,
    segs: &[Segment],
    leaf_by_seg: &[f64],
    fine_vol_by_seg: &[f64],
    extras: &[TrialSeg],
    r_ls: f64,
    wind_drag_pa: f64,
    traits: &Traits,
    scratch: &mut SectionScratch,
) -> SectionSummary {
    let n_base = segs.len();
    let n_tot = n_base + extras.len();
    let sigma_pa = traits.sigma_work_pa();
    let inv_pipe = 1.0 / (r_ls * 1e4);
    let rho_c = traits.rho_c();
    let rho_green = traits.rho_green;
    let leaf_wet = traits.leaf_wet_kg_m2;
    let wind_drag_sq = wind_drag_pa * wind_drag_pa;
    let sec_g = traits.secondary_growth.clamp(0.0, 1.0);
    let prim_floor = traits.primary_section_floor();
    let rho_st = traits.rho_storage_c();
    let deposit = Deposit::read(traits, sec_g, segs, leaf_by_seg, extras);
    let stored = deposit.awake() || !snapshot.st_prev.is_empty();
    let has_geom = snapshot.geom.len() == n_base;

    scratch.st_bound.clear();

    // Converge mechanical loads and parent-monotonic parenchyma caps together:
    // dormant trees (`!stored`) and uncapped solves exit after the first pass.
    // After 8 gentle fixed-point passes, any segment still tightening a cap is
    // frozen at `st_prev`, guaranteeing termination with `!any_capped` (exact
    // working-stress equilibrium on final masses) while leaving unrelated
    // branches untouched.
    let mut pass = 0usize;
    let (mut d_b_wood, mech_bound_count, total_evaluated) = loop {
        scratch.a_above.clear();
        scratch.a_above.resize(n_tot, 0.0);
        scratch.w_sub.clear();
        scratch.w_sub.resize(n_tot, 0.0);
        scratch.q_sub.clear();
        scratch.q_sub.resize(n_tot, [0.0; 2]);
        scratch.qa_sub.clear();
        scratch.qa_sub.resize(n_tot, [0.0; 3]);
        scratch.t_final.clear();
        scratch.t_final.resize(n_tot, 0.0);
        scratch.s_final.clear();
        scratch.s_final.resize(n_tot, 0.0);
        scratch.st_final.clear();
        if stored {
            scratch.st_final.resize(n_tot, 0.0);
        }
        let a_above = &mut scratch.a_above;
        let w_sub = &mut scratch.w_sub;
        let q_sub = &mut scratch.q_sub;
        let qa_sub = &mut scratch.qa_sub;
        let t_final = &mut scratch.t_final;
        let s_final = &mut scratch.s_final;
        let st_final = &mut scratch.st_final;
        let st_bound = &mut scratch.st_bound;
        let mut d_b_wood = 0.0f64;
        let mut mech_bound_count = 0usize;
        let mut total_evaluated = 0usize;

        // 1. Evaluate tentative new trial segments (`extras`) in reverse topological order.
        for j in (0..extras.len()).rev() {
            let i = n_base + j;
            let e = &extras[j];
            total_evaluated += 1;
            a_above[i] += e.leaf_area;
            let t_pipe = (a_above[i] * inv_pipe).max(if e.is_stem { prim_floor } else { 0.0 });

            let mid_dx = 0.5 * (e.tip[0] - e.base[0]);
            let mid_dy = 0.5 * (e.tip[1] - e.base[1]);
            let mid_dz = 0.5 * (e.tip[2] - e.base[2]);
            let w_org = e.leaf_area * leaf_wet + e.fine_vol * rho_green;
            let q_ext = [q_sub[i][0] + w_org * mid_dx, q_sub[i][1] + w_org * mid_dy];
            let own_coeff = [rho_green * e.length * mid_dx, rho_green * e.length * mid_dy];
            let qa_here = [
                qa_sub[i][0] + e.leaf_area * mid_dx,
                qa_sub[i][1] + e.leaf_area * mid_dy,
                qa_sub[i][2] + e.leaf_area * mid_dz,
            ];
            let m_wind_sq = wind_drag_sq
                * (qa_here[0] * qa_here[0] + qa_here[1] * qa_here[1] + qa_here[2] * qa_here[2]);

            let (t_new, mech_bound) =
                solve_mechanical_section(t_pipe, q_ext, own_coeff, m_wind_sq, sigma_pa);
            if mech_bound {
                mech_bound_count += 1;
            }
            let d_t = t_new.max(0.0);
            t_final[i] = d_t;
            s_final[i] = d_t;
            d_b_wood += snapshot.copies(i, extras) * (d_t * e.length * rho_c);

            let w_here = w_sub[i] + w_org + rho_green * d_t * e.length;
            let q_here = [q_ext[0] + own_coeff[0] * d_t, q_ext[1] + own_coeff[1] * d_t];
            let parent = e.parent;
            if parent != usize::MAX {
                let p_base = if parent < n_base {
                    segs[parent].base_v3()
                } else {
                    extras[parent - n_base].base
                };
                let off_x = e.base[0] - p_base[0];
                let off_y = e.base[1] - p_base[1];
                let off_z = e.base[2] - p_base[2];
                let share = if e.stool {
                    1. - traits.basal_stool_spread
                } else {
                    1.
                };
                a_above[parent] += share * a_above[i];
                w_sub[parent] += share * w_here;
                q_sub[parent][0] += share * (q_here[0] + w_here * off_x);
                q_sub[parent][1] += share * (q_here[1] + w_here * off_y);
                qa_sub[parent][0] += share * (qa_here[0] + a_above[i] * off_x);
                qa_sub[parent][1] += share * (qa_here[1] + a_above[i] * off_y);
                qa_sub[parent][2] += share * (qa_here[2] + a_above[i] * off_z);
            }
        }

        // 2. Evaluate existing arena segments sequentially using pre-packed `snapshot.geom`.
        for i in (0..n_base).rev() {
            let s = &segs[i];
            let t_prev = snapshot.t_prev[i];
            let s_kept = snapshot.s_kept[i];
            let st_prev = snapshot.st_prev.get(i).copied().unwrap_or(0.0);
            if !s.alive() {
                t_final[i] = t_prev;
                s_final[i] = s_kept;
                if stored {
                    st_final[i] = st_prev;
                }
                continue;
            }
            total_evaluated += 1;

            let (parent, is_stem, len, mid, off) = if has_geom {
                let g = snapshot.geom[i];
                (g.parent, g.is_stem, g.len, g.mid, g.off)
            } else {
                let b = s.base_v3();
                let t = s.tip_v3();
                let off = if s.parent == u32::MAX {
                    [0.0; 3]
                } else {
                    let pb = segs[s.parent as usize].base_v3();
                    [b[0] - pb[0], b[1] - pb[1], b[2] - pb[2]]
                };
                (
                    s.parent,
                    s.order == 0,
                    s.length,
                    [
                        0.5 * (t[0] - b[0]),
                        0.5 * (t[1] - b[1]),
                        0.5 * (t[2] - b[2]),
                    ],
                    off,
                )
            };

            let leaf_i = leaf_by_seg[i];
            let fvol_i = fine_vol_by_seg[i];
            a_above[i] += leaf_i;
            let s_need = a_above[i] * inv_pipe;
            let d_t_pipe = (s_need - s_kept).max(0.0);
            // The structural wood, which alone conducts and bears load; a shoot
            // in its first solve has no cambium yet and deposits no parenchyma.
            let ts_prev = t_prev - st_prev;
            let gain = if ts_prev > 0.0 {
                deposit.gain(s, a_above[i])
            } else {
                0.0
            };
            let t_prim = if ts_prev <= 0.0 && is_stem {
                prim_floor
            } else {
                0.0
            };
            let t_pipe = (ts_prev + d_t_pipe).max(t_prim);

            let w_org = leaf_i * leaf_wet + fvol_i * rho_green;
            let q_ext = [q_sub[i][0] + w_org * mid[0], q_sub[i][1] + w_org * mid[1]];
            let own_coeff = [rho_green * len * mid[0], rho_green * len * mid[1]];
            let qa_here = [
                qa_sub[i][0] + leaf_i * mid[0],
                qa_sub[i][1] + leaf_i * mid[1],
                qa_sub[i][2] + leaf_i * mid[2],
            ];
            let m_wind_sq = wind_drag_sq
                * (qa_here[0] * qa_here[0] + qa_here[1] * qa_here[1] + qa_here[2] * qa_here[2]);

            // Parenchyma weighs as green wood: what the section holds already,
            // and the year's deposit riding on each unit of new structural wood.
            let (q_load, own_load) = if gain > 0.0 || st_prev > 0.0 {
                let held = st_prev - gain * ts_prev;
                (
                    [
                        q_ext[0] + own_coeff[0] * held,
                        q_ext[1] + own_coeff[1] * held,
                    ],
                    [own_coeff[0] * (1.0 + gain), own_coeff[1] * (1.0 + gain)],
                )
            } else {
                (q_ext, own_coeff)
            };
            let (mut t_new, mut mech_bound) =
                solve_mechanical_section(t_pipe, q_load, own_load, m_wind_sq, sigma_pa);
            let mut d_t = if ts_prev <= 0.0 || sec_g >= 1.0 {
                (t_new - ts_prev).max(0.0)
            } else {
                sec_g * (t_new - ts_prev).max(0.0)
            };
            let mut d_st = gain * d_t;
            let mut st_next = st_prev + d_st;
            if let Some(&st_lim) = st_bound.get(i) {
                if st_next > st_lim {
                    let eff_gain = if ts_prev <= 0.0 || sec_g >= 1.0 {
                        gain
                    } else {
                        gain * sec_g
                    };
                    let t_kink = ts_prev + (st_lim - st_prev).max(0.0) / eff_gain;
                    let q_cap = [
                        q_ext[0] + own_coeff[0] * st_lim,
                        q_ext[1] + own_coeff[1] * st_lim,
                    ];
                    let (t_cap, cap_bound) = solve_mechanical_section(
                        t_pipe.max(t_kink),
                        q_cap,
                        own_coeff,
                        m_wind_sq,
                        sigma_pa,
                    );
                    t_new = t_cap;
                    mech_bound = cap_bound || t_new > t_pipe;
                    d_t = if ts_prev <= 0.0 || sec_g >= 1.0 {
                        (t_new - ts_prev).max(0.0)
                    } else {
                        sec_g * (t_new - ts_prev).max(0.0)
                    };
                    st_next = (st_prev + gain * d_t).min(st_lim).max(st_prev);
                    d_st = st_next - st_prev;
                }
            }
            if mech_bound {
                mech_bound_count += 1;
            }
            let tf = t_prev + d_t + d_st;
            t_final[i] = tf;
            s_final[i] = s_kept + d_t;
            d_b_wood += snapshot.copies(i, extras) * (d_t * len * rho_c);
            if stored {
                st_final[i] = st_next;
            }

            let w_here = w_sub[i] + w_org + rho_green * tf * len;
            let q_here = [q_ext[0] + own_coeff[0] * tf, q_ext[1] + own_coeff[1] * tf];
            if parent != u32::MAX {
                let p = parent as usize;
                let mut share = segs[i].bearer_share(traits);
                let (mut q_here, mut qa_here) = (q_here, qa_here);
                if let Some(count) = snapshot.counts.get(i) {
                    // Per copy again: `share` below brings the copies in.
                    let one = 1.0 / count.borne;
                    q_here = count.pulled(q_here).map(|q| q * one);
                    let [x, y] = count.pulled([qa_here[0], qa_here[1]]);
                    qa_here = [x * one, y * one, qa_here[2]];
                    share *= count.borne;
                }
                a_above[p] += share * a_above[i];
                w_sub[p] += share * w_here;
                q_sub[p][0] += share * (q_here[0] + w_here * off[0]);
                q_sub[p][1] += share * (q_here[1] + w_here * off[1]);
                qa_sub[p][0] += share * (qa_here[0] + a_above[i] * off[0]);
                qa_sub[p][1] += share * (qa_here[1] + a_above[i] * off[1]);
                qa_sub[p][2] += share * (qa_here[2] + a_above[i] * off[2]);
            }
        }

        if !stored {
            break (d_b_wood, mech_bound_count, total_evaluated);
        }

        // 3. Enforce monotonic parenchyma taper top-down; if any segment is
        //    capped, record its tighter bound and re-solve so ancestor loads
        //    reflect the final deposited mass.
        let mut any_capped = false;
        for i in 0..n_base {
            let s = &segs[i];
            if !s.alive() || s.parent == u32::MAX {
                continue;
            }
            let p = s.parent as usize;
            let st_prev = snapshot.st_prev.get(i).copied().unwrap_or(0.0);
            let ts_p = t_final[p] - st_final[p];
            let ts_i = t_final[i] - st_final[i];
            let st_cap = if ts_p > 0.0 {
                (ts_i * (st_final[p] / ts_p)).min((t_final[p] - ts_i).max(0.0))
            } else {
                0.0
            };
            let st_max = st_cap.max(st_prev);
            if st_final[i] > st_max {
                if st_bound.is_empty() {
                    st_bound.resize(n_base, f64::INFINITY);
                }
                let next_bound = if pass >= 7 { st_prev } else { st_max };
                st_bound[i] = st_bound[i].min(next_bound);
                let cut = st_final[i] - st_max;
                st_final[i] = st_max;
                t_final[i] = (t_final[i] - cut).max(snapshot.t_prev[i] + (st_max - st_prev));
                any_capped = true;
            }
        }
        if !any_capped {
            break (d_b_wood, mech_bound_count, total_evaluated);
        }
        pass += 1;
    };

    if stored {
        for (i, s) in segs.iter().enumerate() {
            if !s.alive() {
                continue;
            }
            let st_prev = snapshot.st_prev.get(i).copied().unwrap_or(0.0);
            d_b_wood +=
                snapshot.copies(i, extras) * ((scratch.st_final[i] - st_prev) * s.length * rho_st);
        }
    }

    let c_wood = d_b_wood * (1.0 + traits.coarse_root_ratio) * (1.0 + traits.growth_resp);
    SectionSummary {
        d_b_wood,
        c_wood,
        mech_bound_count,
        total_evaluated,
    }
}

#[cfg(test)]
mod fast_math_tests {
    use super::*;

    #[test]
    fn fast_cbrt_matches_cbrt_fixed_across_orders_of_magnitude() {
        for exp in -24..=24 {
            for &mant in &[1.0_f64, 1.732_050_8, 3.141_592_6, 7.89] {
                let x = mant * 10.0_f64.powi(exp);
                let got = fast_cbrt_pos(x);
                let want = x.cbrt_fixed();
                let rel = (got - want).abs() / want.max(1e-300);
                assert!(
                    rel < 1e-11,
                    "fast_cbrt_pos({x:e}) = {got:e} vs {want:e} (rel {rel:e})"
                );
            }
        }
    }

    #[test]
    fn solve_mechanical_section_handles_opposing_and_monotonic_moments() {
        let sigma = 20e6;
        for &(t_pipe, q_ext, own, wind_sq) in &[
            (1e-5, [120.0, -40.0], [15.0, 8.0], 0.0),
            (1e-4, [200.0, 0.0], [-500.0, 0.0], 1e4),
            (1e-3, [0.0, 0.0], [0.0, 0.0], 1e8),
        ] {
            let (t, bound) = solve_mechanical_section(t_pipe, q_ext, own, wind_sq, sigma);
            assert!(t >= t_pipe);
            let qx = q_ext[0] + own[0] * t;
            let qy = q_ext[1] + own[1] * t;
            let m = (GRAVITY * GRAVITY * (qx * qx + qy * qy) + wind_sq).sqrt();
            let stress = stress_of_section(m, t);
            assert!(
                stress <= 1.001 * sigma + 1e-3,
                "bound={bound} t={t} stress={stress} > {sigma}"
            );
        }
    }
}
