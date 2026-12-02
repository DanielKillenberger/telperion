//! Smooth curve subdivision, exact `fn-360` fork girth easing, and basal root flare (`--features stills`).
//! Pure geometry helpers operating on `CurvePoint` runs before building `CurveCluster` bounds.

#[cfg(feature = "stills")]
pub mod ops {
    use telperion_core::math::Vec3;
    use telperion_core::surface::{Bounds, CurveCluster, CurvePoint, CLUSTER, LEVELS};

    use crate::rng::{sub, unit_or, V3};

    /// Rendered 2-subspan polyline for one structural segment in Z-up space after Catmull-Rom smoothing.
    #[derive(Clone, Copy, Debug)]
    pub struct SegSpan {
        pub p0: V3,
        pub pm: V3,
        pub p1: V3,
    }

    impl SegSpan {
        /// Sample exact position and unit tangent along the subdivided bearer polyline at `frac in [0, 1]`.
        #[inline]
        pub fn sample(&self, frac: f64, fallback_dir: V3) -> (V3, V3) {
            let f = frac.clamp(0.0, 1.0);
            if f <= 0.5 {
                let t = 2.0 * f;
                let p = [
                    self.p0[0] + t * (self.pm[0] - self.p0[0]),
                    self.p0[1] + t * (self.pm[1] - self.p0[1]),
                    self.p0[2] + t * (self.pm[2] - self.p0[2]),
                ];
                let d = unit_or(sub(self.pm, self.p0), fallback_dir);
                (p, d)
            } else {
                let t = 2.0 * f - 1.0;
                let p = [
                    self.pm[0] + t * (self.p1[0] - self.pm[0]),
                    self.pm[1] + t * (self.p1[1] - self.pm[1]),
                    self.pm[2] + t * (self.p1[2] - self.pm[2]),
                ];
                let d = unit_or(sub(self.p1, self.pm), fallback_dir);
                (p, d)
            }
        }
    }

    #[inline]
    fn v_add(a: Vec3, b: Vec3) -> Vec3 {
        Vec3::new(a.x + b.x, a.y + b.y, a.z + b.z)
    }

    #[inline]
    fn v_sub(a: Vec3, b: Vec3) -> Vec3 {
        Vec3::new(a.x - b.x, a.y - b.y, a.z - b.z)
    }

    #[inline]
    fn v_scale(a: Vec3, s: f64) -> Vec3 {
        Vec3::new(a.x * s, a.y * s, a.z * s)
    }

    #[inline]
    fn v_dot(a: Vec3, b: Vec3) -> f64 {
        a.x * b.x + a.y * b.y + a.z * b.z
    }

    #[inline]
    fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
        Vec3::new(
            a.y * b.z - a.z * b.y,
            a.z * b.x - a.x * b.z,
            a.x * b.y - a.y * b.x,
        )
    }

    #[inline]
    fn v_norm(a: Vec3) -> f64 {
        v_dot(a, a).sqrt()
    }

    #[inline]
    fn v_unit(a: Vec3, fallback: Vec3) -> Vec3 {
        let n = v_norm(a);
        if n > 1e-12 {
            v_scale(a, 1.0 / n)
        } else {
            fallback
        }
    }

    #[inline]
    fn ease_hermite(t: f64) -> f64 {
        if t < 1.0 {
            let u = 1.0 - t;
            u * u * (1.0 + 2.0 * t)
        } else {
            0.0
        }
    }

    /// Exact `fn-360` finite-length additive holds over original radii clipped to remaining run length,
    /// plus a separate 1-in-1 slope floor (`crates/telperion-core/src/pipeline/surface/samples.rs`).
    pub fn ease_run_girth(pts: &mut [CurvePoint], orig_r_scratch: &mut Vec<f64>) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        orig_r_scratch.clear();
        orig_r_scratch.extend(pts.iter().map(|p| p.radius));
        let end = pts[n - 1].along;
        let mut reach = 0.0_f64;
        let mut below = 0.0_f64;

        for k in 0..n {
            let own = orig_r_scratch[k];
            reach = reach.max(2.0 * own);
            let mut girth = own;
            for j in (1..=k).rev() {
                let gap = (pts[k].along - pts[j - 1].along).max(0.0);
                if gap >= reach {
                    break;
                }
                let (from, to) = (orig_r_scratch[j - 1], orig_r_scratch[j]);
                if from > to {
                    let fade = (2.0 * from).min((end - pts[j - 1].along).max(0.0));
                    if fade > 1e-12 {
                        girth += (from - to) * ease_hermite(gap / fade);
                    }
                }
            }
            if k > 0 {
                let ds = (pts[k].along - pts[k - 1].along).max(0.0);
                girth = girth.max(below - ds);
            }
            below = girth;
            pts[k].radius = girth;
        }
    }

    /// Apply preset basal root flare after girth easing and subdivision (matches `samples.rs:24-27`),
    /// capping flare steepness at `<= 0.72:1` so sphere-swept curve rendering never forms a round bulb.
    pub fn apply_basal_flare(
        pts: &mut [CurvePoint],
        tree_h: f64,
        flare_radius: f64,
        flare_falloff: f64,
    ) {
        if pts.is_empty() || (flare_radius - 1.0).abs() <= 1e-6 || flare_falloff <= 0.0 || tree_h <= 0.0 {
            return;
        }
        let scale_y = (flare_falloff * tree_h).max(1e-6);
        let r_base = pts[0].radius.max(0.05);
        let max_extra = (0.72 * scale_y / r_base).min((flare_radius - 1.0).max(0.0));
        for p in pts.iter_mut() {
            let mult = 1.0 + max_extra * (-p.centre.y.max(0.0) / scale_y).exp();
            p.radius *= mult;
        }
    }

    /// Insert one Catmull-Rom midpoint per span into `out` to remove polygonal kinks along curved runs.
    pub fn subdivide_run_into(raw: &[CurvePoint], out: &mut Vec<CurvePoint>) {
        out.clear();
        let m = raw.len();
        if m <= 2 {
            out.extend_from_slice(raw);
            return;
        }
        out.reserve(2 * m - 1);
        for i in 0..m - 1 {
            out.push(raw[i]);
            let p0 = raw[i.saturating_sub(1)].centre;
            let p1 = raw[i].centre;
            let p2 = raw[i + 1].centre;
            let p3 = raw[(i + 2).min(m - 1)].centre;
            let mid = v_scale(
                v_sub(
                    v_add(v_scale(p1, 9.0), v_scale(p2, 9.0)),
                    v_add(p0, p3),
                ),
                1.0 / 16.0,
            );
            let tangent = v_unit(v_sub(p2, p1), Vec3::new(0.0, 1.0, 0.0));
            let n_avg = v_add(raw[i].normal, raw[i + 1].normal);
            let n_perp = v_sub(n_avg, v_scale(tangent, v_dot(n_avg, tangent)));
            let normal = v_unit(n_perp, raw[i].normal);
            let binormal = v_unit(v_cross(tangent, normal), raw[i].binormal);
            out.push(CurvePoint {
                centre: mid,
                radius: 0.5 * (raw[i].radius + raw[i + 1].radius),
                along: 0.5 * (raw[i].along + raw[i + 1].along),
                normal,
                binormal,
            });
        }
        out.push(raw[m - 1]);
    }

    /// Build `CurveCluster` records for one run stored at `points[first..first + count]`.
    pub fn push_run_clusters(
        points: &[CurvePoint],
        run_idx: u32,
        first: u32,
        count: u32,
        clusters: &mut Vec<CurveCluster>,
    ) {
        let mut c_start = 0u32;
        while c_start + 1 < count {
            let c_count = (count - c_start).min(CLUSTER as u32);
            let g_first = first + c_start;
            let mut c_min = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
            let mut c_max = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            let mut lr = 0.0f64;
            let mut sr = f64::INFINITY;
            for p in &points[g_first as usize..(g_first + c_count) as usize] {
                let r = p.radius;
                lr = lr.max(r);
                sr = sr.min(r);
                c_min = Vec3::new(
                    c_min.x.min(p.centre.x - r),
                    c_min.y.min(p.centre.y - r),
                    c_min.z.min(p.centre.z - r),
                );
                c_max = Vec3::new(
                    c_max.x.max(p.centre.x + r),
                    c_max.y.max(p.centre.y + r),
                    c_max.z.max(p.centre.z + r),
                );
            }
            let centre = Vec3::new(
                0.5 * (c_min.x + c_max.x),
                0.5 * (c_min.y + c_max.y),
                0.5 * (c_min.z + c_max.z),
            );
            let dx = c_max.x - centre.x;
            let dy = c_max.y - centre.y;
            let dz = c_max.z - centre.z;
            clusters.push(CurveCluster {
                run: run_idx,
                first: g_first,
                count: c_count,
                centre,
                reach: (dx * dx + dy * dy + dz * dz).sqrt(),
                bounds: Bounds { min: c_min, max: c_max },
                largest_radius: lr,
                smallest_radius: sr,
                errors: [0.0; LEVELS],
            });
            if c_start + c_count >= count {
                break;
            }
            c_start += c_count - 1;
        }
    }
}
