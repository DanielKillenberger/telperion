//! Pure `solve_sections` (pipe + safeguarded bracketed mechanical load wood)
//! operating on frozen annual snapshot (`BENCH-V2-DESIGN.md` §5).

use super::arena::Segment;
use super::rng::V3;
use super::traits::{Traits, GRAVITY};
use crate::math::Transcendental;

/// Frozen start-of-commit annual retirement snapshot (computed ONCE per year).
#[derive(Debug, Clone)]
pub struct AnnualSnapshot {
    pub t_prev: Vec<f64>,
    pub s_kept: Vec<f64>,
}

impl AnnualSnapshot {
    pub fn zero_aging(n: usize) -> Self {
        Self {
            t_prev: vec![0.0; n],
            s_kept: vec![0.0; n],
        }
    }

    pub fn from_segments(segs: &[Segment], n_sap: f64) -> Self {
        let keep = (1.0 - 1.0 / n_sap).clamp(0.0, 1.0);
        let mut t_prev = Vec::with_capacity(segs.len());
        let mut s_kept = Vec::with_capacity(segs.len());
        for seg in segs {
            t_prev.push(seg.section);
            s_kept.push(seg.sapwood * keep);
        }
        Self { t_prev, s_kept }
    }
}

/// Lightweight tentative segment evaluated during Pass 4 trials without mutating the arena.
#[derive(Debug, Clone)]
pub struct TrialSeg {
    pub parent: usize, // index into 0..(existing.len() + extras.len())
    pub base: V3,
    pub tip: V3,
    pub length: f64,
    pub leaf_area: f64,
    pub fine_vol: f64,
    pub is_stem: bool,
}

#[derive(Debug, Clone)]
pub struct SectionSolve {
    pub t_final: Vec<f64>,
    pub s_final: Vec<f64>,
    pub d_b_wood: f64,
    pub c_wood: f64,
    pub mech_bound_count: usize,
    pub total_evaluated: usize,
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

    let moment_at = |t: f64| -> f64 {
        let qx = q_ext[0] + own_coeff[0] * t;
        let qy = q_ext[1] + own_coeff[1] * t;
        (G2 * (qx * qx + qy * qy) + m_wind_sq).sqrt()
    };
    let req_at = |t: f64| -> f64 { t_mech_of_moment(moment_at(t), sigma_work_pa) };

    let r0 = t_mech_of_moment(m2_0.sqrt(), sigma_work_pa);
    if r0 <= t_pipe {
        return (t_pipe, false);
    }
    // Fast path: 2 fixed-point steps cover wind-dominated and monotonic loads without 28-step bisection.
    let r1 = req_at(r0);
    if r1 <= r0 * 1.0005 {
        let hi_fast = r0.max(r1);
        if req_at(hi_fast) <= hi_fast * 1.0002 {
            return (hi_fast, true);
        }
    }
    let r2 = req_at(r1);
    if r2 <= r1 * 1.0005 {
        let hi_fast = r1.max(r2);
        if req_at(hi_fast) <= hi_fast * 1.0002 {
            return (hi_fast, true);
        }
    }

    let mut lo = t_pipe;
    let mut hi = (2.0 * t_pipe).max(r0 * 1.05).max(1e-10);
    for _ in 0..64 {
        if req_at(hi) <= hi {
            break;
        }
        lo = hi;
        hi *= 2.0;
    }
    assert!(
        req_at(hi) <= hi,
        "mechanical upper bracket failed to converge: hi={hi}"
    );

    for _ in 0..28 {
        if (hi - lo) <= 1e-4 * hi.max(1e-12) {
            break;
        }
        let mid = 0.5 * (lo + hi);
        if req_at(mid) <= mid {
            hi = mid;
        } else {
            lo = mid;
        }
    }

    let final_stress = stress_of_section(moment_at(hi), hi);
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
    let n_base = segs.len();
    let n_tot = n_base + extras.len();
    scratch.a_above.clear();
    scratch.a_above.resize(n_tot, 0.0);
    scratch.w_sub.clear();
    scratch.w_sub.resize(n_tot, 0.0);
    scratch.q_sub.clear();
    scratch.q_sub.resize(n_tot, [0.0; 2]);
    scratch.qa_sub.clear();
    scratch.qa_sub.resize(n_tot, [0.0; 3]);
    let a_above = &mut scratch.a_above;
    let w_sub = &mut scratch.w_sub;
    let q_sub = &mut scratch.q_sub;
    let qa_sub = &mut scratch.qa_sub;
    let mut t_final = vec![0.0f64; n_tot];
    let mut s_final = vec![0.0f64; n_tot];

    let sigma_pa = traits.sigma_work_pa();
    let inv_pipe = 1.0 / (r_ls * 1e4);
    let rho_c = traits.rho_c();
    let mut d_b_wood = 0.0f64;
    let mut mech_bound_count = 0usize;
    let mut total_evaluated = 0usize;

    for i in (0..n_tot).rev() {
        let (parent, base, tip, len, leaf_i, fvol_i, t_prev, s_kept, alive, is_stem) = if i < n_base
        {
            let s = &segs[i];
            (
                if s.parent == u32::MAX {
                    usize::MAX
                } else {
                    s.parent as usize
                },
                s.base_v3(),
                s.tip_v3(),
                s.length,
                leaf_by_seg[i],
                fine_vol_by_seg[i],
                snapshot.t_prev[i],
                snapshot.s_kept[i],
                s.alive(),
                s.order == 0,
            )
        } else {
            let e = &extras[i - n_base];
            (
                e.parent,
                e.base,
                e.tip,
                e.length,
                e.leaf_area,
                e.fine_vol,
                0.0,
                0.0,
                true,
                e.is_stem,
            )
        };

        if !alive {
            t_final[i] = t_prev;
            s_final[i] = s_kept;
            continue;
        }
        total_evaluated += 1;

        a_above[i] += leaf_i;
        let s_need = a_above[i] * inv_pipe;
        let d_t_pipe = (s_need - s_kept).max(0.0);
        let t_prim = if t_prev <= 0.0 && is_stem {
            traits.primary_section_floor()
        } else {
            0.0
        };
        let t_pipe = (t_prev + d_t_pipe).max(t_prim);

        let mid_dx = 0.5 * (tip[0] - base[0]);
        let mid_dy = 0.5 * (tip[1] - base[1]);
        let mid_dz = 0.5 * (tip[2] - base[2]);
        let w_org = leaf_i * traits.leaf_wet_kg_m2 + fvol_i * traits.rho_green;
        let q_ext = [q_sub[i][0] + w_org * mid_dx, q_sub[i][1] + w_org * mid_dy];
        let own_coeff = [
            traits.rho_green * len * mid_dx,
            traits.rho_green * len * mid_dy,
        ];
        let qa_here = [
            qa_sub[i][0] + leaf_i * mid_dx,
            qa_sub[i][1] + leaf_i * mid_dy,
            qa_sub[i][2] + leaf_i * mid_dz,
        ];
        let m_wind_sq = (wind_drag_pa * wind_drag_pa)
            * (qa_here[0] * qa_here[0] + qa_here[1] * qa_here[1] + qa_here[2] * qa_here[2]);

        let (t_new, mech_bound) =
            solve_mechanical_section(t_pipe, q_ext, own_coeff, m_wind_sq, sigma_pa);
        if mech_bound {
            mech_bound_count += 1;
        }
        let sec_g = traits.secondary_growth.clamp(0.0, 1.0);
        let d_t = if t_prev <= 0.0 || sec_g >= 1.0 {
            (t_new - t_prev).max(0.0)
        } else {
            sec_g * (t_new - t_prev).max(0.0)
        };
        t_final[i] = t_prev + d_t;
        s_final[i] = s_kept + d_t;
        d_b_wood += d_t * len * rho_c;

        let w_own = traits.rho_green * t_final[i] * len;
        let w_here = w_sub[i] + w_org + w_own;
        let q_here = [
            q_ext[0] + own_coeff[0] * t_final[i],
            q_ext[1] + own_coeff[1] * t_final[i],
        ];

        if parent != usize::MAX {
            let p_base = if parent < n_base {
                segs[parent].base_v3()
            } else {
                extras[parent - n_base].base
            };
            let off_x = base[0] - p_base[0];
            let off_y = base[1] - p_base[1];
            let off_z = base[2] - p_base[2];
            a_above[parent] += a_above[i];
            w_sub[parent] += w_here;
            q_sub[parent][0] += q_here[0] + w_here * off_x;
            q_sub[parent][1] += q_here[1] + w_here * off_y;
            qa_sub[parent][0] += qa_here[0] + a_above[i] * off_x;
            qa_sub[parent][1] += qa_here[1] + a_above[i] * off_y;
            qa_sub[parent][2] += qa_here[2] + a_above[i] * off_z;
        }
    }

    let c_wood = d_b_wood * (1.0 + traits.coarse_root_ratio) * (1.0 + traits.growth_resp);
    SectionSolve {
        t_final,
        s_final,
        d_b_wood,
        c_wood,
        mech_bound_count,
        total_evaluated,
    }
}
