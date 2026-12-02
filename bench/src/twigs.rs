//! Deterministic, light-guided multi-order meso-branching realizer (`--features stills`, `fn-381`).
//! Expands carried cohorts into 2-order curved shoots attached to the exact subdivided bearer
//! curves, steered by `LightField` gradients and PA-continuous droop/plagiotropy traits (zero
//! species branches), delegating optical-area leaf packing to `foliage_pack`.

#[cfg(feature = "stills")]
pub mod realize {
    use telperion_core::foliage::Element;
    use telperion_core::math::Vec3;
    use telperion_core::surface::{CurveCluster, CurvePoint, CurveRun};

    use crate::arena::Arena;
    use crate::curve_ops::ops::{push_run_clusters, SegSpan};
    pub use crate::foliage_pack::pack::{element_optical_area, MAX_INSTANCES};
    use crate::foliage_pack::pack::{allocate_tree_instances, emit_bearer_leaves, ActiveBearer};
    use crate::light::LightField;
    use crate::rng::{
        add, any_perp, cross, dot, key_mix, norm, rodrigues, scale, sub, unit_f64, unit_or, V3,
    };
    use crate::sag::SaggedPose;
    use crate::traits::Traits;

    const TAG_TWIG: u64 = 0x5457_4947;
    const TAG_SUB: u64 = 0x5355_4254;

    pub struct CurveOut<'a> {
        pub points: &'a mut Vec<CurvePoint>,
        pub runs: &'a mut Vec<CurveRun>,
        pub clusters: &'a mut Vec<CurveCluster>,
        pub min_b: &'a mut Vec3,
        pub max_b: &'a mut Vec3,
    }

    pub struct RealizeInput<'a> {
        pub arena: &'a Arena,
        pub pose: &'a SaggedPose,
        pub spans: &'a [Option<SegSpan>],
        pub light: &'a LightField,
        pub traits: &'a Traits,
        pub element: &'a Element,
        pub include_leaves: bool,
    }

    #[inline]
    fn to_yup(p: V3) -> Vec3 {
        Vec3::new(p[0], p[2], -p[1])
    }

    fn emit_curve_run(
        pts_zup: &[(V3, f64, V3, f64)],
        fallback_sd: V3,
        base_along: f64,
        out: &mut CurveOut<'_>,
    ) {
        if pts_zup.len() < 2 {
            return;
        }
        let first = out.points.len() as u32;
        let run_idx = out.runs.len() as u32;
        let mut max_r = 0.0f64;
        for &(pt, rad, dir, al) in pts_zup {
            max_r = max_r.max(rad);
            let yp = to_yup(pt);
            let hy = to_yup(dir);
            let ny = to_yup(unit_or(any_perp(dir), fallback_sd));
            let by = Vec3::new(
                hy.y * ny.z - hy.z * ny.y,
                hy.z * ny.x - hy.x * ny.z,
                hy.x * ny.y - hy.y * ny.x,
            );
            *out.min_b = Vec3::new(out.min_b.x.min(yp.x - rad), out.min_b.y.min(yp.y - rad), out.min_b.z.min(yp.z - rad));
            *out.max_b = Vec3::new(out.max_b.x.max(yp.x + rad), out.max_b.y.max(yp.y + rad), out.max_b.z.max(yp.z + rad));
            out.points.push(CurvePoint {
                centre: yp,
                radius: rad,
                along: base_along + al,
                normal: ny,
                binormal: by,
            });
        }
        let count = (out.points.len() as u32) - first;
        out.runs.push(CurveRun {
            first,
            count,
            trunk: false,
            section: None,
            largest_radius: max_r.max(0.0003),
        });
        push_run_clusters(out.points, run_idx, first, count, out.clusters);
    }

    /// Steer one meso-twig step using light gradient, plagiotropy, PA-continuous droop, and wander.
    #[inline]
    pub fn steer_step(
        dir: V3,
        g_raw: V3,
        ds: f64,
        step_frac: f64,
        pa: f64,
        traits: &Traits,
        step_key: u64,
        droop_mult: f64,
    ) -> V3 {
        let g_perp = sub(g_raw, scale(dir, dot(g_raw, dir)));
        let gm = norm(g_perp);
        let g_dir = if gm > 1e-6 {
            scale(g_perp, 1.0 / (gm + 0.25))
        } else {
            [0.0; 3]
        };
        let horiz = unit_or([dir[0], dir[1], 0.0], any_perp(dir));
        let plag_pull = scale(sub(horiz, scale(dir, dot(horiz, dir))), traits.twig_plagiotropy);
        let droop = traits.twig_droop_at(pa) * droop_mult * (0.35 + 0.95 * step_frac);
        let grav = [0.0, 0.0, -droop];
        let w_phi = unit_f64(step_key) * std::f64::consts::TAU;
        let sd = any_perp(dir);
        let bn = unit_or(cross(dir, sd), sd);
        let w_vec = scale(
            add(scale(sd, w_phi.cos()), scale(bn, w_phi.sin())),
            0.42 * traits.wander_at(pa),
        );
        let delta = scale(
            add(add(scale(g_dir, traits.twig_light_seek), plag_pull), add(grav, w_vec)),
            ds,
        );
        unit_or(add(dir, delta), dir)
    }

    fn collect_active_bearers(input: &RealizeInput<'_>) -> (Vec<ActiveBearer>, f64) {
        if input.traits.cauline_frac <= 0.0 {
            return (Vec::new(), 0.0);
        }
        let segs = &input.arena.segs;
        let n = segs.len();
        let mut has_child = vec![false; n];
        for s in segs {
            if s.alive() && s.parent != u32::MAX {
                has_child[s.parent as usize] = true;
            }
        }
        let mc_def = crate::traits::ModelConstants::default();
        let is_main = if input.traits.rosette_leaf_cap > 0.0 {
            crate::arena::mark_main_stem(segs)
        } else {
            Vec::new()
        };
        let mut tree_total_leaf = 0.0_f64;
        let mut active_leaf = 0.0_f64;
        let mut bearers: Vec<ActiveBearer> = Vec::with_capacity(n / 2 + 1);
        for i in 0..n {
            let s = &segs[i];
            let cohorts = input.arena.seg_cohorts(i);
            if !s.alive() || cohorts.is_empty() {
                continue;
            }
            let total_shoots: u32 = cohorts.iter().map(|c| c.shoot_count).sum();
            let r_par = (s.section / std::f64::consts::PI).sqrt();
            let is_stem_apex = s.terminal_alive() && !is_main.is_empty() && is_main[i];
            let ros_sh = input.traits.rosette_share(s.length, 2.0 * r_par, is_stem_apex, &mc_def);
            let seg_leaf: f64 =
                cohorts.iter().map(|c| c.leaf_area).sum::<f64>() * (1.0 - ros_sh);
            if total_shoots == 0 || seg_leaf <= 1e-6 {
                continue;
            }
            tree_total_leaf += seg_leaf;
            let is_end = !has_child[i];
            let l_seg = input.light.sample(s.midpoint_v3());
            if !is_end && r_par > 0.068 && l_seg < 0.22 {
                continue;
            }
            active_leaf += seg_leaf;
            bearers.push(ActiveBearer {
                seg_idx: i,
                total_shoots,
                eff_leaf: seg_leaf,
                l_seg,
                r_par,
                is_end,
                n_inst: 0,
            });
        }
        if bearers.is_empty() && tree_total_leaf > 0.0 {
            for i in 0..n {
                let s = &segs[i];
                let cohorts = input.arena.seg_cohorts(i);
                if !s.alive() || cohorts.is_empty() {
                    continue;
                }
                let total_shoots: u32 = cohorts.iter().map(|c| c.shoot_count).sum();
                let seg_leaf: f64 = cohorts.iter().map(|c| c.leaf_area).sum();
                if total_shoots > 0 && seg_leaf > 0.0 {
                    active_leaf += seg_leaf;
                    bearers.push(ActiveBearer {
                        seg_idx: i,
                        total_shoots,
                        eff_leaf: seg_leaf,
                        l_seg: input.light.sample(s.midpoint_v3()),
                        r_par: (s.section / std::f64::consts::PI).sqrt(),
                        is_end: !has_child[i],
                        n_inst: 0,
                    });
                }
            }
        }
        if active_leaf > 0.0 && (tree_total_leaf - active_leaf).abs() > 1e-12 {
            let redist = tree_total_leaf / active_leaf;
            for b in &mut bearers {
                b.eff_leaf *= redist;
            }
        }
        (bearers, tree_total_leaf)
    }

    pub fn append_carried_twigs_and_leaves(
        input: &RealizeInput<'_>,
        out: &mut CurveOut<'_>,
    ) -> (Vec<[f32; 16]>, Vec3, Vec3) {
        let segs = &input.arena.segs;
        let (mut bearers, tree_total_leaf) = collect_active_bearers(input);
        let elem_area = element_optical_area(input.element);
        if input.include_leaves {
            allocate_tree_instances(&mut bearers, tree_total_leaf, elem_area);
        }

        let mut leaf_transforms = Vec::with_capacity(if input.include_leaves { MAX_INSTANCES } else { 0 });
        let mut l_min = *out.min_b;
        let mut l_max = *out.max_b;
        let mut leaf_segs: Vec<(V3, V3, V3, f64)> = Vec::with_capacity(48);
        let mut chain: Vec<(V3, f64, V3, f64)> = Vec::with_capacity(8);
        let mut jitters: Vec<f64> = Vec::with_capacity(64);
        let traits = input.traits;
        let mut r_h_max = 0.5_f64;
        for (idx, s) in segs.iter().enumerate() {
            if s.alive() {
                let t = input.pose.tips[idx];
                r_h_max = r_h_max.max(t[0].hypot(t[1]));
            }
        }

        for b_info in &bearers {
            let i = b_info.seg_idx;
            let s = &segs[i];
            let sd = input.pose.sides[i];
            let h_base = input.pose.headings[i];
            let span = input.spans[i].unwrap_or_else(|| {
                let b = input.pose.bases[i];
                let t = input.pose.tips[i];
                SegSpan {
                    p0: b,
                    pm: [0.5 * (b[0] + t[0]), 0.5 * (b[1] + t[1]), 0.5 * (b[2] + t[2])],
                    p1: t,
                }
            });
            let g_seg = input.light.gradient(s.midpoint_v3());
            let wood_factor = if b_info.is_end {
                1.0
            } else {
                (1.0 - (b_info.r_par / 0.042).min(0.75)) * (0.45 + 0.55 * b_info.l_seg)
            };
            let max_tw = if b_info.is_end { 4usize } else { 1usize };
            let n_twigs = ((f64::from(b_info.total_shoots).sqrt() * 1.05 * wood_factor).ceil() as usize)
                .clamp(if b_info.is_end { 2 } else { 1 }, max_tw);
            let phi0 = unit_f64(key_mix(s.key, TAG_TWIG, 999, 0)) * std::f64::consts::TAU;
            let ins_tw = traits.insertion_at(s.pa.max(0.55));
            let sub_pa = (s.pa + 0.15).min(1.0);
            let sub_droop_eff = traits.twig_droop_at(sub_pa).min(1.5);
            let p_eff = traits.planarity_at(s.pa);
            let r_pipe = (b_info.eff_leaf
                / ((n_twigs as f64) * std::f64::consts::PI * traits.leaf_per_sapwood_lo.max(0.05) * 1e4))
                .sqrt();
            let r0 = r_pipe.clamp(0.0010, b_info.r_par.min(0.0038).max(0.0010));

            leaf_segs.clear();
            for tw in 0..n_twigs {
                let k = key_mix(s.key, TAG_TWIG, tw as u64, 0);
                let u_al = ((tw as f64) + 0.25 + 0.5 * unit_f64(k)) / (n_twigs as f64);
                let frac = if b_info.is_end { 0.42 + 0.58 * u_al } else { 0.32 + 0.68 * u_al };
                let (mut p, h) = span.sample(frac, h_base);
                let bn = unit_or(cross(h, sd), any_perp(h));
                let sd_orth = unit_or(cross(bn, h), sd);
                let phi_sp = phi0 + (tw as f64) * traits.phyllotaxis_rad;
                let phi = if p_eff > 0.0 {
                    let flank = unit_or(cross([0.0, 0.0, 1.0], h), sd_orth);
                    let phi_f = dot(flank, bn).atan2(dot(flank, sd_orth));
                    let target = phi_f + std::f64::consts::PI * f64::from((tw as u32) & 1);
                    let mut d_ang = (target - phi_sp).rem_euclid(std::f64::consts::TAU);
                    if d_ang > std::f64::consts::PI {
                        d_ang -= std::f64::consts::TAU;
                    }
                    phi_sp + p_eff * d_ang
                } else {
                    phi_sp
                };
                let radial = add(scale(sd_orth, phi.cos()), scale(bn, phi.sin()));
                let rot_ax = unit_or(cross(h, radial), bn);
                let tilt = ins_tw * (0.70 + 0.42 * unit_f64(key_mix(k, 1, 2, 3)));
                let mut d = unit_or(rodrigues(h, rot_ax, tilt), radial);

                let r_h = p[0].hypot(p[1]);
                let rad_scale = if traits.twig_radial_scale > 0.0 {
                    let rf = (r_h / (0.5 * r_h_max).max(0.25)).clamp(0.08, 1.0);
                    1.0 + traits.twig_radial_scale.clamp(0.0, 1.0) * (rf - 1.0)
                } else {
                    1.0
                };
                let droop_base = if s.order == 0 && traits.whorl_strength > 0.0 {
                    1.0 - traits.whorl_strength.clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let len = traits.twig_reach_m
                    * rad_scale
                    * (0.55 + 0.65 * unit_f64(key_mix(k, 4, 5, 6)))
                    * (0.55 + 0.45 * wood_factor);
                let n_steps = ((len / 0.36).round() as usize).clamp(2, 4);
                let ds = len / (n_steps as f64);
                chain.clear();
                chain.push((p, r0, d, 0.0));

                for st in 1..=n_steps {
                    let sf = (st as f64) / (n_steps as f64);
                    d = steer_step(d, g_seg, ds, sf, s.pa, traits, key_mix(k, st as u64, 7, 8), droop_base);
                    let p_next = add(p, scale(d, ds));
                    let r_st = (r0 * (1.0 - 0.65 * sf)).max(0.0003);
                    chain.push((p_next, r_st, d, ds * (st as f64)));
                    if st >= 2 || n_steps <= 2 {
                        leaf_segs.push((p, p_next, d, r_st));
                    }

                    if st < n_steps {
                        let fk = key_mix(k, TAG_SUB, st as u64, 0);
                        if unit_f64(fk) < traits.twig_fork_prob {
                            let side_ax = unit_or(cross(d, [0.0, 0.0, 1.0]), any_perp(d));
                            let up_ax = unit_or(cross(side_ax, d), bn);
                            let sub_len = (len
                                * (1.0 - 0.55 * sf)
                                * (0.45 + 0.30 * unit_f64(key_mix(fk, 1, 2, 3))))
                            .max(0.10);
                            for (si, &sgn) in [-1.0_f64, 1.0_f64].iter().enumerate() {
                                if si == 1 && unit_f64(key_mix(fk, 9, 10, 11)) > traits.twig_fork_prob {
                                    continue;
                                }
                                let s_d0 = unit_or(
                                    add(
                                        add(scale(d, 0.65), scale(side_ax, 0.68 * sgn)),
                                        scale(up_ax, 0.22 * (1.0 - traits.twig_plagiotropy) - 0.25 * sub_droop_eff),
                                    ),
                                    d,
                                );
                                let sd1 = steer_step(s_d0, g_seg, 0.5 * sub_len, 0.4, sub_pa, traits, key_mix(fk, si as u64, 12, 13), 0.75);
                                let sp1 = add(p_next, scale(sd1, 0.5 * sub_len));
                                let sd2 = steer_step(sd1, g_seg, 0.5 * sub_len, 0.9, sub_pa, traits, key_mix(fk, si as u64, 14, 15), 0.95);
                                let sp2 = add(sp1, scale(sd2, 0.5 * sub_len));
                                let sr0 = (r_st * 0.65).max(0.0003);
                                let sr1 = (sr0 * 0.68).max(0.00025);
                                let sr2 = (sr0 * 0.42).max(0.0002);
                                leaf_segs.push((p_next, sp1, sd1, sr1));
                                leaf_segs.push((sp1, sp2, sd2, sr2));
                                emit_curve_run(
                                    &[(p_next, sr0, sd1, 0.0), (sp1, sr1, sd1, 0.5 * sub_len), (sp2, sr2, sd2, sub_len)],
                                    sd,
                                    s.path_len + ds * (st as f64),
                                    out,
                                );
                            }
                        }
                    }
                    p = p_next;
                }
                emit_curve_run(&chain, sd, s.path_len, out);
            }

            if input.include_leaves {
                emit_bearer_leaves(
                    s.key,
                    s.pa,
                    b_info.eff_leaf,
                    b_info.n_inst as usize,
                    elem_area,
                    sd,
                    traits,
                    &leaf_segs,
                    &mut jitters,
                    &mut leaf_transforms,
                    &mut l_min,
                    &mut l_max,
                );
            }
        }

        (leaf_transforms, l_min, l_max)
    }
}
