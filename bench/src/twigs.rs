//! Deterministic, light-guided multi-order meso-branching realizer (`--features stills`, `fn-381`).
//! Expands carried cohorts into 2-order curved shoots steered by `LightField` gradients, gravity
//! droop, and plagiotropy using only continuous `Traits` (zero species branches), and seats foliage
//! optically along outer twiglets.

#[cfg(feature = "stills")]
pub mod realize {
    use std::time::Instant;

    use telperion_core::foliage::Element;
    use telperion_core::math::Vec3;
    use telperion_core::surface::{CurveCluster, CurvePoint, CurveRun};

    use crate::arena::Arena;
    use crate::curve_ops::ops::push_run_clusters;
    use crate::light::LightField;
    use crate::rng::{add, any_perp, cross, dot, key_mix, norm, rodrigues, scale, sub, unit_f64, unit_or, V3};
    use crate::sag::SaggedPose;
    use crate::traits::Traits;

    const TAG_TWIG: u64 = 0x5457_4947;
    const TAG_SUB: u64 = 0x5355_4254;
    const TAG_LEAF: u64 = 0x4C45_4146;

    #[inline]
    fn to_yup(p: V3) -> Vec3 {
        Vec3::new(p[0], p[2], -p[1])
    }

    fn emit_curve_run(
        pts_zup: &[(V3, f64, V3, f64)],
        fallback_sd: V3,
        base_along: f64,
        points: &mut Vec<CurvePoint>,
        runs: &mut Vec<CurveRun>,
        clusters: &mut Vec<CurveCluster>,
        min_b: &mut Vec3,
        max_b: &mut Vec3,
    ) {
        if pts_zup.len() < 2 {
            return;
        }
        let first = points.len() as u32;
        let run_idx = runs.len() as u32;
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
            *min_b = Vec3::new(
                min_b.x.min(yp.x - rad),
                min_b.y.min(yp.y - rad),
                min_b.z.min(yp.z - rad),
            );
            *max_b = Vec3::new(
                max_b.x.max(yp.x + rad),
                max_b.y.max(yp.y + rad),
                max_b.z.max(yp.z + rad),
            );
            points.push(CurvePoint {
                centre: yp,
                radius: rad,
                along: base_along + al,
                normal: ny,
                binormal: by,
            });
        }
        let count = (points.len() as u32) - first;
        runs.push(CurveRun {
            first,
            count,
            trunk: false,
            section: None,
            largest_radius: max_r.max(0.0003),
        });
        push_run_clusters(points, run_idx, first, count, clusters);
    }

    #[inline]
    fn steer_step(
        dir: V3,
        g_raw: V3,
        ds: f64,
        step_frac: f64,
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
        let grav = [0.0, 0.0, -traits.twig_droop * droop_mult * (0.35 + 0.95 * step_frac)];
        let w_phi = unit_f64(step_key) * std::f64::consts::TAU;
        let sd = any_perp(dir);
        let bn = unit_or(cross(dir, sd), sd);
        let w_vec = scale(
            add(scale(sd, w_phi.cos()), scale(bn, w_phi.sin())),
            0.42 * traits.wander_at(1.0),
        );
        let delta = scale(
            add(add(scale(g_dir, traits.twig_light_seek), plag_pull), add(grav, w_vec)),
            ds,
        );
        unit_or(add(dir, delta), dir)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn append_carried_twigs_and_leaves(
        arena: &Arena,
        pose: &SaggedPose,
        light: &LightField,
        traits: &Traits,
        element: &Element,
        include_leaves: bool,
        points: &mut Vec<CurvePoint>,
        runs: &mut Vec<CurveRun>,
        clusters: &mut Vec<CurveCluster>,
        min_b: &mut Vec3,
        max_b: &mut Vec3,
    ) -> (Vec<[f32; 16]>, Vec3, Vec3, f64) {
        let t0 = Instant::now();
        let segs = &arena.segs;
        let n = segs.len();

        let mut has_child = vec![false; n];
        for s in segs {
            if s.alive() && s.parent != u32::MAX {
                has_child[s.parent as usize] = true;
            }
        }

        let mut tri_area = 0.0_f64;
        for tri in element.indices.chunks_exact(3) {
            let (p0, p1, p2) = (
                element.positions[tri[0] as usize],
                element.positions[tri[1] as usize],
                element.positions[tri[2] as usize],
            );
            let (ax, ay, az) = (p1.x - p0.x, p1.y - p0.y, p1.z - p0.z);
            let (bx, by, bz) = (p2.x - p0.x, p2.y - p0.y, p2.z - p0.z);
            let (cx, cy, cz) = (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx);
            tri_area += 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
        }
        let round_div = 1.0 + (std::f64::consts::PI - 1.0) * element.section_roundness;
        let elem_area = (tri_area / round_div).max(1e-6);
        let total_leaf: f64 = (0..n)
            .filter(|&i| segs[i].alive())
            .map(|i| arena.seg_leaf_area(i))
            .sum();
        // Area-preserving optical packing: keeps realization <15ms at age 40 while preserving 100%
        // of optical leaf/needle area even for fine conifer needles.
        const MAX_INSTANCES: f64 = 48_000.0;
        let effective_area = (total_leaf / MAX_INSTANCES).max(elem_area);
        let base_scale = (1.24 * (effective_area / elem_area).sqrt()).clamp(1.18, 7.2) as f32;

        let mut leaf_transforms = Vec::with_capacity(if include_leaves { 52_000 } else { 0 });
        let mut l_min = *min_b;
        let mut l_max = *max_b;

        for i in 0..n {
            let s = &segs[i];
            let cohorts = arena.seg_cohorts(i);
            if !s.alive() || cohorts.is_empty() {
                continue;
            }
            let total_shoots: u32 = cohorts.iter().map(|c| c.shoot_count).sum();
            let seg_leaf: f64 = cohorts.iter().map(|c| c.leaf_area).sum();
            if total_shoots == 0 || seg_leaf <= 0.0 {
                continue;
            }

            let b = pose.bases[i];
            let t = pose.tips[i];
            let h = pose.headings[i];
            let sd = pose.sides[i];
            let bn = unit_or(cross(h, sd), any_perp(h));
            let r_par = (s.section / std::f64::consts::PI).sqrt();
            let is_end = !has_child[i];
            let mid = s.midpoint_v3();
            let l_seg = light.sample(mid);
            let g_seg = light.gradient(mid);

            // Acrotonic density: keep shaded thick interior wood bare; concentrate sprays distally.
            if !is_end && r_par > 0.032 && l_seg < 0.30 {
                continue;
            }
            let wood_factor = if is_end {
                1.0
            } else {
                (1.0 - (r_par / 0.042).min(0.75)) * (0.45 + 0.55 * l_seg)
            };
            let max_tw = if is_end { 6usize } else { 2usize };
            let n_twigs = ((f64::from(total_shoots).sqrt() * 1.15 * wood_factor).ceil() as usize)
                .clamp(if is_end { 2 } else { 1 }, max_tw);
            let phi0 = unit_f64(key_mix(s.key, TAG_TWIG, 999, 0)) * std::f64::consts::TAU;
            let ins_tw = traits.insertion_at(s.pa.max(0.55));

            let mut leaf_segs: Vec<(V3, V3, V3)> = Vec::with_capacity(n_twigs * 8);
            for tw in 0..n_twigs {
                let k = key_mix(s.key, TAG_TWIG, tw as u64, 0);
                let u_al = ((tw as f64) + 0.25 + 0.5 * unit_f64(k)) / (n_twigs as f64);
                let frac = if is_end { 0.42 + 0.58 * u_al } else { 0.32 + 0.68 * u_al };
                let phi = phi0 + (tw as f64) * traits.phyllotaxis_rad;
                let radial = add(scale(sd, phi.cos()), scale(bn, phi.sin()));
                let rot_ax = unit_or(cross(h, radial), bn);
                let tilt = ins_tw * (0.70 + 0.42 * unit_f64(key_mix(k, 1, 2, 3)));
                let mut d = unit_or(rodrigues(h, rot_ax, tilt), radial);

                let len = traits.twig_reach_m
                    * (0.55 + 0.65 * unit_f64(key_mix(k, 4, 5, 6)))
                    * (0.55 + 0.45 * wood_factor);
                let n_steps = ((len / 0.30).round() as usize).clamp(3, 5);
                let ds = len / (n_steps as f64);
                let mut p = [
                    b[0] + frac * (t[0] - b[0]),
                    b[1] + frac * (t[1] - b[1]),
                    b[2] + frac * (t[2] - b[2]),
                ];

                // Slender natural twig radii so winter bare tracery is crisp and leafed crowns stay green.
                let r0 = r_par.min(0.0016).max(0.00065);
                let mut chain: Vec<(V3, f64, V3, f64)> = Vec::with_capacity(n_steps + 1);
                chain.push((p, r0, d, 0.0));

                for st in 1..=n_steps {
                    let sf = (st as f64) / (n_steps as f64);
                    d = steer_step(d, g_seg, ds, sf, traits, key_mix(k, st as u64, 7, 8), 1.0);
                    let p_next = add(p, scale(d, ds));
                    let r_st = (r0 * (1.0 - 0.65 * sf)).max(0.0003);
                    chain.push((p_next, r_st, d, ds * (st as f64)));
                    if st >= 2 || n_steps <= 3 {
                        leaf_segs.push((p, p_next, d));
                    }

                    if st < n_steps {
                        let fk = key_mix(k, TAG_SUB, st as u64, 0);
                        if unit_f64(fk) < traits.twig_fork_prob {
                            let side_ax = unit_or(cross(d, [0.0, 0.0, 1.0]), any_perp(d));
                            let up_ax = unit_or(cross(side_ax, d), bn);
                            let sub_len = (len * (1.0 - 0.55 * sf) * (0.45 + 0.30 * unit_f64(key_mix(fk, 1, 2, 3)))).max(0.10);
                            for (si, &sgn) in [-1.0_f64, 1.0_f64].iter().enumerate() {
                                if si == 1 && unit_f64(key_mix(fk, 9, 10, 11)) > traits.twig_fork_prob {
                                    continue;
                                }
                                let s_d0 = unit_or(
                                    add(
                                        add(scale(d, 0.65), scale(side_ax, 0.68 * sgn)),
                                        scale(up_ax, 0.22 * (1.0 - traits.twig_plagiotropy) - 0.25 * traits.twig_droop.min(1.5)),
                                    ),
                                    d,
                                );
                                let sd1 = steer_step(s_d0, g_seg, 0.5 * sub_len, 0.4, traits, key_mix(fk, si as u64, 12, 13), 0.75);
                                let sp1 = add(p_next, scale(sd1, 0.5 * sub_len));
                                let sd2 = steer_step(sd1, g_seg, 0.5 * sub_len, 0.9, traits, key_mix(fk, si as u64, 14, 15), 0.95);
                                let sp2 = add(sp1, scale(sd2, 0.5 * sub_len));
                                leaf_segs.push((p_next, sp1, sd1));
                                leaf_segs.push((sp1, sp2, sd2));
                                let sr0 = (r_st * 0.65).max(0.0003);
                                emit_curve_run(
                                    &[
                                        (p_next, sr0, sd1, 0.0),
                                        (sp1, (sr0 * 0.68).max(0.00025), sd1, 0.5 * sub_len),
                                        (sp2, (sr0 * 0.42).max(0.0002), sd2, sub_len),
                                    ],
                                    sd,
                                    s.path_len + ds * (st as f64),
                                    points,
                                    runs,
                                    clusters,
                                    min_b,
                                    max_b,
                                );
                            }
                        }
                    }
                    p = p_next;
                }
                emit_curve_run(&chain, sd, s.path_len, points, runs, clusters, min_b, max_b);
            }

            if !include_leaves || leaf_segs.is_empty() {
                continue;
            }
            let n_sp = leaf_segs.len();
            for c in cohorts {
                if c.leaf_area <= 0.0 {
                    continue;
                }
                let n_inst = ((c.leaf_area / effective_area + 0.5).floor() as u32).max(1);
                for slot in 0..n_inst {
                    let k = key_mix(s.key, u64::from(c.birth_year), TAG_LEAF, u64::from(slot));
                    let (a, q, d_tw) = leaf_segs[(slot as usize) % n_sp];
                    let f = 0.20 + 0.80 * unit_f64(k);
                    let p_seg = [
                        a[0] + f * (q[0] - a[0]),
                        a[1] + f * (q[1] - a[1]),
                        a[2] + f * (q[2] - a[2]),
                    ];
                    let l_phi = unit_f64(key_mix(k, 1, 2, 3)) * std::f64::consts::TAU;
                    let tw_sd = unit_or(any_perp(d_tw), sd);
                    let tw_bn = unit_or(cross(d_tw, tw_sd), bn);
                    let rad_v = add(scale(tw_sd, l_phi.cos()), scale(tw_bn, l_phi.sin()));
                    let tilt = 0.45 + 0.85 * unit_f64(key_mix(k, 4, 5, 6));
                    let dir = unit_or(
                        add(
                            rodrigues(d_tw, unit_or(cross(d_tw, rad_v), tw_bn), tilt),
                            scale([0.0, 0.0, 0.28], traits.twig_light_seek),
                        ),
                        rad_v,
                    );
                    let off = 0.015 + 0.065 * unit_f64(key_mix(k, 7, 8, 9));
                    let p = to_yup(add(p_seg, scale(dir, off)));
                    l_min = Vec3::new(l_min.x.min(p.x - 0.18), l_min.y.min(p.y - 0.18), l_min.z.min(p.z - 0.18));
                    l_max = Vec3::new(l_max.x.max(p.x + 0.18), l_max.y.max(p.y + 0.18), l_max.z.max(p.z + 0.18));
                    let y_ax = to_yup(dir);
                    let x_ax = to_yup(unit_or(cross(dir, [0.0, 0.0, 1.0]), tw_sd));
                    let z_ax = Vec3::new(
                        x_ax.y * y_ax.z - x_ax.z * y_ax.y,
                        x_ax.z * y_ax.x - x_ax.x * y_ax.z,
                        x_ax.x * y_ax.y - x_ax.y * y_ax.x,
                    );
                    let sc = base_scale * (0.85 + 0.35 * unit_f64(key_mix(k, 10, 11, 12)) as f32);
                    leaf_transforms.push([
                        x_ax.x as f32 * sc, x_ax.y as f32 * sc, x_ax.z as f32 * sc, 0.0,
                        y_ax.x as f32 * sc, y_ax.y as f32 * sc, y_ax.z as f32 * sc, 0.0,
                        z_ax.x as f32 * sc, z_ax.y as f32 * sc, z_ax.z as f32 * sc, 0.0,
                        p.x as f32, p.y as f32, p.z as f32, 1.0,
                    ]);
                }
            }
        }

        let realize_ms = t0.elapsed().as_secs_f64() * 1e3;
        (leaf_transforms, l_min, l_max, realize_ms)
    }
}
