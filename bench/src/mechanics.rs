//! Segment layout, pure `solve_sections` (pipe + safeguarded bracketed load wood),
//! and Pass 5 integrated Euler-Bernoulli sag with `sag/turn.rs` hanging settle.

use crate::rng::{add, cross, mat_mul, mat_vec, norm, rot_axis_angle, scale, sub, unit_or, MAT3_ID, V3};
use crate::traits::{Traits, GRAVITY};

pub const FLAG_TERMINAL_ALIVE: u8 = 1 << 0;
pub const FLAG_ALIVE: u8 = 1 << 1;
pub const FLAG_FINE_EXPLICIT: u8 = 1 << 2;
pub const FLAG_CONTINUATION: u8 = 1 << 3;

#[derive(Debug, Clone)]
pub struct Cohort {
    pub birth_year: u16,
    pub shoot_count: u32,
    pub orig_leaf_area: f64,
    pub leaf_area: f64,
    pub wood_vol: f64,
}

#[derive(Debug, Clone)]
pub struct Segment {
    pub parent: u32, // u32::MAX for root collar
    pub key: u64,
    pub base: V3,
    pub tip: V3,
    pub heading: V3,
    pub side: V3,
    pub length: f64,
    pub path_len: f64,
    pub section: f64, // total wood area T (m^2)
    pub sapwood: f64, // active living sapwood area S (m^2)
    pub cohorts: Vec<Cohort>,
    pub peak_distal_leaf: f64,
    pub dormant_buds: f64,
    pub bare_years: u8,
    pub birth_year: u16,
    pub order: u8,
    pub flags: u8,
}

impl Segment {
    #[inline]
    pub fn alive(&self) -> bool {
        self.flags & FLAG_ALIVE != 0
    }
    #[inline]
    pub fn terminal_alive(&self) -> bool {
        self.flags & FLAG_TERMINAL_ALIVE != 0
    }
    #[inline]
    pub fn is_fine_explicit(&self) -> bool {
        self.flags & FLAG_FINE_EXPLICIT != 0
    }
    #[inline]
    pub fn midpoint(&self) -> V3 {
        [
            0.5 * (self.base[0] + self.tip[0]),
            0.5 * (self.base[1] + self.tip[1]),
            0.5 * (self.base[2] + self.tip[2]),
        ]
    }
    #[inline]
    pub fn total_leaf_area(&self) -> f64 {
        self.cohorts.iter().map(|c| c.leaf_area).sum()
    }
    #[inline]
    pub fn total_fine_vol(&self) -> f64 {
        self.cohorts.iter().map(|c| c.wood_vol).sum()
    }
    #[inline]
    pub fn total_shoots(&self) -> u32 {
        self.cohorts.iter().map(|c| c.shoot_count).sum()
    }
}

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

/// Lightweight tentative segment evaluated during Pass 4b trials without mutating the arena.
#[derive(Debug, Clone)]
pub struct TrialSeg {
    pub parent: usize, // index into 0..(existing.len() + extras.len())
    pub base: V3,
    pub tip: V3,
    pub length: f64,
    pub leaf_area: f64,
    pub fine_vol: f64,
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
fn t_mech_of_moment(m_nm: f64, sigma_work_pa: f64) -> f64 {
    if m_nm <= 0.0 {
        return 0.0;
    }
    let inner = (4.0 * m_nm) / (std::f64::consts::PI * sigma_work_pa);
    std::f64::consts::PI * inner.cbrt().powi(2)
}

#[inline]
fn stress_of_section(m_nm: f64, t_m2: f64) -> f64 {
    if m_nm <= 0.0 || t_m2 <= 0.0 {
        return 0.0;
    }
    let r = (t_m2 / std::f64::consts::PI).sqrt();
    (4.0 * m_nm) / (std::f64::consts::PI * r * r * r)
}

/// Safeguarded bracketed solver for `T >= t_pipe` satisfying `sigma(M(T), T) <= sigma_work_pa`.
/// Handles opposing distal and own-wood moments safely by IVT bracketing (`T_mech = O(T^(2/3))`).
pub fn solve_mechanical_section(
    t_pipe: f64,
    q_ext: [f64; 2],
    own_coeff: [f64; 2], // rho_green * len * (mid_xy - base_xy)
    sigma_work_pa: f64,
) -> (f64, bool) {
    let moment_at = |t: f64| -> f64 {
        let qx = q_ext[0] + own_coeff[0] * t;
        let qy = q_ext[1] + own_coeff[1] * t;
        GRAVITY * qx.hypot(qy)
    };
    let req_at = |t: f64| -> f64 { t_mech_of_moment(moment_at(t), sigma_work_pa) };

    let r0 = req_at(t_pipe);
    if r0 <= t_pipe {
        return (t_pipe, false);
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

/// Pure bottom-up pipe + safeguarded self-weight mechanical solve against frozen `snapshot`.
pub fn solve_sections(
    snapshot: &AnnualSnapshot,
    segs: &[Segment],
    leaf_by_seg: &[f64],
    fine_vol_by_seg: &[f64],
    extras: &[TrialSeg],
    r_ls: f64,
    traits: &Traits,
) -> SectionSolve {
    let n_base = segs.len();
    let n_tot = n_base + extras.len();
    let mut a_above = vec![0.0f64; n_tot];
    let mut w_sub = vec![0.0f64; n_tot];
    let mut q_sub = vec![[0.0f64; 2]; n_tot];
    let mut t_final = vec![0.0f64; n_tot];
    let mut s_final = vec![0.0f64; n_tot];

    let sigma_pa = traits.sigma_work_pa();
    let inv_pipe = 1.0 / (r_ls * 1e4);
    let rho_c = traits.rho_c();
    let mut d_b_wood = 0.0f64;
    let mut mech_bound_count = 0usize;
    let mut total_evaluated = 0usize;

    for i in (0..n_tot).rev() {
        let (parent, base, tip, len, leaf_i, fvol_i, t_prev, s_kept, alive) = if i < n_base {
            let s = &segs[i];
            (
                if s.parent == u32::MAX {
                    usize::MAX
                } else {
                    s.parent as usize
                },
                s.base,
                s.tip,
                s.length,
                leaf_by_seg[i],
                fine_vol_by_seg[i],
                snapshot.t_prev[i],
                snapshot.s_kept[i],
                s.alive(),
            )
        } else {
            let e = &extras[i - n_base];
            (e.parent, e.base, e.tip, e.length, e.leaf_area, e.fine_vol, 0.0, 0.0, true)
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
        let t_pipe = t_prev + d_t_pipe;

        let mid_dx = 0.5 * (tip[0] - base[0]);
        let mid_dy = 0.5 * (tip[1] - base[1]);
        let w_org = leaf_i * traits.leaf_wet_kg_m2 + fvol_i * traits.rho_green;
        let q_ext = [q_sub[i][0] + w_org * mid_dx, q_sub[i][1] + w_org * mid_dy];
        let own_coeff = [traits.rho_green * len * mid_dx, traits.rho_green * len * mid_dy];

        let (t_new, mech_bound) = solve_mechanical_section(t_pipe, q_ext, own_coeff, sigma_pa);
        if mech_bound {
            mech_bound_count += 1;
        }
        let d_t = (t_new - t_prev).max(0.0);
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
                segs[parent].base
            } else {
                extras[parent - n_base].base
            };
            let off_x = base[0] - p_base[0];
            let off_y = base[1] - p_base[1];
            a_above[parent] += a_above[i];
            w_sub[parent] += w_here;
            q_sub[parent][0] += q_here[0] + w_here * off_x;
            q_sub[parent][1] += q_here[1] + w_here * off_y;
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

/// Analytic hanging-settle map matching `crates/telperion-space/src/sag/turn.rs`.
/// `fall0` is angle in [0, pi] from straight down (-Z); returns settled `fall` in [0, fall0].
#[inline]
pub fn settle_fall(fall0: f64, k: f64) -> f64 {
    if k <= 0.0 || fall0 <= 0.0 || fall0 >= std::f64::consts::PI - 1e-12 {
        return fall0;
    }
    let half = 0.5 * fall0;
    let s = half.sin() * (-k).exp();
    let c = half.cos().max(0.0);
    if s == 0.0 && c <= 0.0 {
        return 0.0;
    }
    2.0 * s.atan2(c)
}

#[derive(Debug, Clone)]
pub struct SaggedPose {
    pub bases: Vec<V3>,
    pub tips: Vec<V3>,
    pub headings: Vec<V3>,
    pub sides: Vec<V3>,
}

/// Pass 5: integrated cantilever Euler-Bernoulli sag with `sag/turn.rs` analytic settle.
pub fn sag_tree(segs: &[Segment], traits: &Traits) -> SaggedPose {
    let n = segs.len();
    let mut w_dist = vec![0.0f64; n];
    let mut q_dist_tip = vec![[0.0f64; 3]; n];
    let mut w_local = vec![0.0f64; n];

    // Bottom-up 3D mass & first-moment gather on unsagged geometry.
    for i in (0..n).rev() {
        let s = &segs[i];
        if !s.alive() {
            continue;
        }
        let w_org = s.total_leaf_area() * traits.leaf_wet_kg_m2
            + s.total_fine_vol() * traits.rho_green;
        let w_own = traits.rho_green * s.section * s.length;
        w_local[i] = w_org + w_own;

        let d = sub(s.tip, s.base);
        let w_here = w_dist[i] + w_local[i];
        // First moment about segment base = distal about tip + W_dist * d + W_local * 0.5 * d.
        let q_about_base = add(
            q_dist_tip[i],
            add(scale(d, w_dist[i]), scale(d, 0.5 * w_local[i])),
        );

        if s.parent != u32::MAX {
            let p = s.parent as usize;
            let p_tip = segs[p].tip;
            let off = sub(s.base, p_tip);
            w_dist[p] += w_here;
            q_dist_tip[p] = add(q_dist_tip[p], add(q_about_base, scale(off, w_here)));
        }
    }

    let mut bases = vec![[0.0; 3]; n];
    let mut tips = vec![[0.0; 3]; n];
    let mut headings = vec![[0.0, 0.0, 1.0]; n];
    let mut sides = vec![[1.0, 0.0, 0.0]; n];
    let mut rots = vec![MAT3_ID; n];

    let e_pa = traits.moe_pa();
    for i in 0..n {
        let s = &segs[i];
        if !s.alive() {
            continue;
        }
        let (r_parent, base_pos) = if s.parent == u32::MAX {
            (MAT3_ID, s.base)
        } else {
            let p = s.parent as usize;
            let local_off = sub(s.base, segs[p].base);
            (rots[p], add(bases[p], mat_vec(&rots[p], local_off)))
        };

        let d_unbent = sub(s.tip, s.base);
        let d_turned = mat_vec(&r_parent, d_unbent);
        let q_tip_turned = mat_vec(&r_parent, q_dist_tip[i]);

        // Integrated effective cantilever 3D lever: matches FL^2/(2EI), wL^3/(6EI), M0*L/(EI).
        let q_eff = add(
            q_tip_turned,
            add(scale(d_turned, 0.5 * w_dist[i]), scale(d_turned, (1.0 / 6.0) * w_local[i])),
        );
        let q_unbent_eff = add(
            q_dist_tip[i],
            add(scale(d_unbent, 0.5 * w_dist[i]), scale(d_unbent, (1.0 / 6.0) * w_local[i])),
        );

        let r_eff = norm(q_eff);
        let cap_horiz = q_unbent_eff[0].hypot(q_unbent_eff[1]);
        let inertia = (s.section * s.section) / (4.0 * std::f64::consts::PI);

        let mut d_rot = MAT3_ID;
        if r_eff > 1e-12 && inertia > 1e-18 && s.length > 0.0 {
            let horiz = q_eff[0].hypot(q_eff[1]);
            let fall0 = horiz.atan2(-q_eff[2]); // [0, pi] from straight down (-Z)
            let eff_reach = if horiz > 1e-12 {
                r_eff * (cap_horiz / horiz).min(1.0)
            } else {
                0.0
            };
            let k = (GRAVITY * eff_reach * s.length) / (e_pa * inertia);
            let fall1 = settle_fall(fall0, k);
            let delta = (fall0 - fall1).max(0.0);
            if delta > 1e-12 && horiz > 1e-12 {
                // Torque axis: q_eff x (0, 0, -1) = (-q_y, q_x, 0) normalized.
                let axis = unit_or(cross(q_eff, [0.0, 0.0, -1.0]), [1.0, 0.0, 0.0]);
                d_rot = rot_axis_angle(axis, delta);
            }
        }

        let r_here = mat_mul(&d_rot, &r_parent);
        // Midpoint deflection for position (half the tip slope rotation for smooth curve).
        let r_pos = if d_rot == MAT3_ID {
            r_parent
        } else {
            // Half-angle rotation for tip displacement: exact for small angles (FL^3/3EI ≈ 0.67 * tip_slope*L).
            let h_mid = add(mat_vec(&r_parent, d_unbent), mat_vec(&r_here, d_unbent));
            let dir = unit_or(h_mid, mat_vec(&r_here, s.heading));
            bases[i] = base_pos;
            tips[i] = add(base_pos, scale(dir, s.length));
            headings[i] = mat_vec(&r_here, s.heading);
            sides[i] = mat_vec(&r_here, s.side);
            rots[i] = r_here;
            continue;
        };

        bases[i] = base_pos;
        tips[i] = add(base_pos, mat_vec(&r_pos, d_unbent));
        headings[i] = mat_vec(&r_here, s.heading);
        sides[i] = mat_vec(&r_here, s.side);
        rots[i] = r_here;
    }

    SaggedPose {
        bases,
        tips,
        headings,
        sides,
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SagStressDelta {
    pub p50_rel_moment_diff: f64,
    pub p90_rel_moment_diff: f64,
    pub max_post_sag_stress_mpa: f64,
}

/// Advisory check: compare horizontal bending moments & stress on unsagged vs sagged geometry.
pub fn measure_sag_delta(segs: &[Segment], pose: &SaggedPose, traits: &Traits) -> SagStressDelta {
    let compute = |use_sagged: bool| -> (Vec<f64>, Vec<f64>) {
        let n = segs.len();
        let mut w_sub = vec![0.0f64; n];
        let mut q_sub = vec![[0.0f64; 2]; n];
        let mut moments = vec![0.0f64; n];
        let mut stresses = vec![0.0f64; n];
        for i in (0..n).rev() {
            let s = &segs[i];
            if !s.alive() {
                continue;
            }
            let (b, t) = if use_sagged {
                (pose.bases[i], pose.tips[i])
            } else {
                (s.base, s.tip)
            };
            let mx = 0.5 * (t[0] - b[0]);
            let my = 0.5 * (t[1] - b[1]);
            let w_here = s.total_leaf_area() * traits.leaf_wet_kg_m2
                + s.total_fine_vol() * traits.rho_green
                + traits.rho_green * s.section * s.length;
            let qx = q_sub[i][0] + w_here * mx;
            let qy = q_sub[i][1] + w_here * my;
            let m_nm = GRAVITY * qx.hypot(qy);
            moments[i] = m_nm;
            stresses[i] = stress_of_section(m_nm, s.section) * 1e-6;
            if s.parent != u32::MAX {
                let p = s.parent as usize;
                let pb = if use_sagged { pose.bases[p] } else { segs[p].base };
                let wt = w_sub[i] + w_here;
                w_sub[p] += wt;
                q_sub[p][0] += qx + wt * (b[0] - pb[0]);
                q_sub[p][1] += qy + wt * (b[1] - pb[1]);
            }
        }
        (moments, stresses)
    };

    let (m_pre, _) = compute(false);
    let (m_post, s_post) = compute(true);
    let mut diffs = Vec::new();
    let mut max_stress = 0.0f64;
    for i in 0..segs.len() {
        if !segs[i].alive() {
            continue;
        }
        max_stress = max_stress.max(s_post[i]);
        if m_pre[i] > 10.0 {
            diffs.push((m_post[i] - m_pre[i]).abs() / m_pre[i]);
        }
    }
    diffs.sort_by(|a, b| a.total_cmp(b));
    let pct = |p: f64| -> f64 {
        if diffs.is_empty() {
            0.0
        } else {
            diffs[((diffs.len() - 1) as f64 * p).round() as usize]
        }
    };
    SagStressDelta {
        p50_rel_moment_diff: pct(0.50),
        p90_rel_moment_diff: pct(0.90),
        max_post_sag_stress_mpa: max_stress,
    }
}
