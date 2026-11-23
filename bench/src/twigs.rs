//! Deterministic keyed carried-twig realization (`--features stills`).
//! Expands each bearer's carried fine-shoot count into tapered mini-twig curves and seats
//! foliage instances directly along those twigs using only continuous `Traits` (zero species branches).

#[cfg(feature = "stills")]
pub mod realize {
    use telperion_core::foliage::Element;
    use telperion_core::math::Vec3;
    use telperion_core::surface::{Bounds, CurveCluster, CurvePoint, CurveRun, LEVELS};

    use crate::arena::Arena;
    use crate::rng::{add, any_perp, cross, key_mix, rodrigues, scale, unit_f64, unit_or, V3};
    use crate::sag::SaggedPose;
    use crate::traits::Traits;

    const TAG_TWIG: u64 = 0x5457_4947;
    const TAG_LEAF: u64 = 0x4C45_4146;

    #[inline]
    fn to_yup(p: V3) -> Vec3 {
        Vec3::new(p[0], p[2], -p[1])
    }

    #[allow(clippy::too_many_arguments)]
    pub fn append_carried_twigs_and_leaves(
        arena: &Arena,
        pose: &SaggedPose,
        traits: &Traits,
        element: &Element,
        include_leaves: bool,
        points: &mut Vec<CurvePoint>,
        runs: &mut Vec<CurveRun>,
        clusters: &mut Vec<CurveCluster>,
        min_b: &mut Vec3,
        max_b: &mut Vec3,
    ) -> (Vec<[f32; 16]>, Vec3, Vec3) {
        let segs = &arena.segs;
        let n = segs.len();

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
        const MAX_INSTANCES: f64 = 450_000.0;
        let effective_area = (total_leaf / MAX_INSTANCES).max(elem_area);
        let cluster_scale =
            (1.35 * (effective_area / elem_area).sqrt()).clamp(1.25, 4.0) as f32;

        let mut leaf_transforms = Vec::new();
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
            let n_twigs = total_shoots.min(9) as usize;
            let phi0 = unit_f64(key_mix(s.key, TAG_TWIG, 999, 0)) * 2.0 * std::f64::consts::PI;

            // Realize keyed 2-segment tapered twigs + 2 forked sub-twiglets from carried count.
            let mut spray_segs: Vec<(V3, V3, V3)> = Vec::with_capacity(n_twigs * 4);
            for tw in 0..n_twigs {
                let k = key_mix(s.key, TAG_TWIG, tw as u64, 0);
                let frac = ((tw as f64) + 0.25 + 0.5 * unit_f64(k)) / (n_twigs as f64);
                let phi = phi0 + (tw as f64) * traits.phyllotaxis_rad;
                let radial = add(scale(sd, phi.cos()), scale(bn, phi.sin()));
                let rot_ax = unit_or(cross(h, radial), bn);
                let tilt = traits.insertion_rad * (0.72 + 0.40 * unit_f64(key_mix(k, 1, 2, 3)));
                let d0 = unit_or(rodrigues(h, rot_ax, tilt), radial);
                let droop = traits.twig_droop;
                let d1 = unit_or(add(d0, [0.0, 0.0, -0.35 * droop]), d0);
                let d2 = unit_or(
                    add(
                        add(d1, [0.0, 0.0, -0.90 * droop]),
                        scale(radial, 0.20 * (1.0 - droop.min(1.0))),
                    ),
                    d1,
                );
                let l_tw =
                    traits.fine_shoot_len_m * (4.2 + 3.6 * unit_f64(key_mix(k, 4, 5, 6)));
                let p0 = [
                    b[0] + frac * (t[0] - b[0]),
                    b[1] + frac * (t[1] - b[1]),
                    b[2] + frac * (t[2] - b[2]),
                ];
                let p1 = add(p0, scale(d1, 0.5 * l_tw));
                let p2 = add(p1, scale(d2, 0.5 * l_tw));
                spray_segs.push((p0, p1, d1));
                spray_segs.push((p1, p2, d2));

                // Two forked sub-twiglets fanning laterally off the midpoint for natural foliage clouds.
                let side_ax = unit_or(cross(d1, [0.0, 0.0, 1.0]), any_perp(d1));
                let up_ax = unit_or(cross(side_ax, d1), bn);
                for &sgn in &[-1.0_f64, 1.0_f64] {
                    let df = unit_or(
                        add(
                            add(scale(d1, 0.72), scale(side_ax, 0.62 * sgn)),
                            scale(up_ax, 0.15 - 0.45 * droop),
                        ),
                        d1,
                    );
                    let pf = add(p1, scale(df, 0.55 * l_tw));
                    spray_segs.push((p1, pf, df));
                }

                let first = points.len() as u32;
                let run_idx = runs.len() as u32;
                let r0 = r_par.min(0.0024).max(0.0010);
                let r1 = (r0 * 0.72).max(0.0008);
                let r2 = (r0 * 0.45).max(0.0006);
                let mut c_min = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
                let mut c_max = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                for (pt, rad, dir, al) in [
                    (p0, r0, d1, 0.0),
                    (p1, r1, d1, 0.5 * l_tw),
                    (p2, r2, d2, l_tw),
                ] {
                    let yp = to_yup(pt);
                    let hy = to_yup(dir);
                    let ny = to_yup(unit_or(any_perp(dir), sd));
                    let by = Vec3::new(
                        hy.y * ny.z - hy.z * ny.y,
                        hy.z * ny.x - hy.x * ny.z,
                        hy.x * ny.y - hy.y * ny.x,
                    );
                    c_min = Vec3::new(
                        c_min.x.min(yp.x - rad),
                        c_min.y.min(yp.y - rad),
                        c_min.z.min(yp.z - rad),
                    );
                    c_max = Vec3::new(
                        c_max.x.max(yp.x + rad),
                        c_max.y.max(yp.y + rad),
                        c_max.z.max(yp.z + rad),
                    );
                    points.push(CurvePoint {
                        centre: yp,
                        radius: rad,
                        along: s.path_len + al,
                        normal: ny,
                        binormal: by,
                    });
                }
                *min_b = Vec3::new(
                    min_b.x.min(c_min.x),
                    min_b.y.min(c_min.y),
                    min_b.z.min(c_min.z),
                );
                *max_b = Vec3::new(
                    max_b.x.max(c_max.x),
                    max_b.y.max(c_max.y),
                    max_b.z.max(c_max.z),
                );
                runs.push(CurveRun {
                    first,
                    count: 3,
                    trunk: false,
                    section: None,
                    largest_radius: r0,
                });
                let centre = Vec3::new(
                    0.5 * (c_min.x + c_max.x),
                    0.5 * (c_min.y + c_max.y),
                    0.5 * (c_min.z + c_max.z),
                );
                let reach = ((c_max.x - centre.x).powi(2)
                    + (c_max.y - centre.y).powi(2)
                    + (c_max.z - centre.z).powi(2))
                .sqrt();
                clusters.push(CurveCluster {
                    run: run_idx, first, count: 3, centre, reach,
                    bounds: Bounds { min: c_min, max: c_max },
                    largest_radius: r0, smallest_radius: r2, errors: [0.0; LEVELS],
                });
            }

            if !include_leaves {
                continue;
            }
            let n_sp = spray_segs.len().max(1);
            for c in cohorts {
                if c.leaf_area <= 0.0 {
                    continue;
                }
                let n_inst = ((c.leaf_area / effective_area + 0.5).floor() as u32).max(1);
                for slot in 0..n_inst {
                    let k = key_mix(s.key, u64::from(c.birth_year), TAG_LEAF, u64::from(slot));
                    let (a, q, d_tw) = spray_segs[(slot as usize) % n_sp];
                    let f = 0.15 + 0.85 * unit_f64(k);
                    let p_seg = [
                        a[0] + f * (q[0] - a[0]),
                        a[1] + f * (q[1] - a[1]),
                        a[2] + f * (q[2] - a[2]),
                    ];
                    let l_phi = unit_f64(key_mix(k, 1, 2, 3)) * 2.0 * std::f64::consts::PI;
                    let tw_sd = unit_or(any_perp(d_tw), sd);
                    let tw_bn = unit_or(cross(d_tw, tw_sd), bn);
                    let rad_v = add(scale(tw_sd, l_phi.cos()), scale(tw_bn, l_phi.sin()));
                    let tilt = 0.50 + 0.90 * unit_f64(key_mix(k, 4, 5, 6));
                    let dir = unit_or(rodrigues(d_tw, unit_or(cross(d_tw, rad_v), tw_bn), tilt), rad_v);
                    let off = 0.025 + 0.085 * unit_f64(key_mix(k, 7, 8, 9));
                    let p = to_yup(add(p_seg, scale(dir, off)));
                    l_min = Vec3::new(l_min.x.min(p.x - 0.2), l_min.y.min(p.y - 0.2), l_min.z.min(p.z - 0.2));
                    l_max = Vec3::new(l_max.x.max(p.x + 0.2), l_max.y.max(p.y + 0.2), l_max.z.max(p.z + 0.2));
                    let y_ax = to_yup(dir);
                    let x_ax = to_yup(unit_or(cross(dir, [0.0, 0.0, 1.0]), tw_sd));
                    let z_ax = Vec3::new(
                        x_ax.y * y_ax.z - x_ax.z * y_ax.y,
                        x_ax.z * y_ax.x - x_ax.x * y_ax.z,
                        x_ax.x * y_ax.y - x_ax.y * y_ax.x,
                    );
                    let sc = cluster_scale;
                    leaf_transforms.push([
                        x_ax.x as f32 * sc, x_ax.y as f32 * sc, x_ax.z as f32 * sc, 0.0,
                        y_ax.x as f32 * sc, y_ax.y as f32 * sc, y_ax.z as f32 * sc, 0.0,
                        z_ax.x as f32 * sc, z_ax.y as f32 * sc, z_ax.z as f32 * sc, 0.0,
                        p.x as f32, p.y as f32, p.z as f32, 1.0,
                    ]);
                }
            }
        }

        (leaf_transforms, l_min, l_max)
    }
}
