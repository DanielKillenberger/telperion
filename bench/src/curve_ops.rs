//! Smooth curve subdivision, `fn-360` fork girth easing, and basal root flare (`--features stills`).
//! Pure geometry helpers operating on `CurvePoint` runs before building `CurveCluster` bounds.

#[cfg(feature = "stills")]
pub mod ops {
    use telperion_core::math::Vec3;
    use telperion_core::surface::{Bounds, CurveCluster, CurvePoint, CLUSTER, LEVELS};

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

    /// Apply `fn-360` girth easing along a run: any radius drop eases smoothly over at least
    /// `2 * r_prev` and never falls steeper than 1:1 (`dr <= ds`).
    pub fn ease_run_girth(pts: &mut [CurvePoint]) {
        if pts.len() < 2 {
            return;
        }
        for i in 1..pts.len() {
            let ds = (pts[i].along - pts[i - 1].along).max(0.0);
            let r_prev = pts[i - 1].radius;
            let r_cur = pts[i].radius;
            if r_cur < r_prev && ds > 0.0 {
                // Smooth exponential ease over 2*r_prev, bounded by 1:1 slope.
                let decay = (-ds / (2.0 * r_prev).max(1e-4)).exp();
                let r_eased = r_cur + (r_prev - r_cur) * decay;
                let r_floor = (r_prev - ds).max(r_cur);
                pts[i].radius = r_eased.max(r_floor).min(r_prev);
            }
        }
    }

    /// Insert one Catmull-Rom midpoint per span to remove polygonal kinks along curved runs.
    pub fn subdivide_run(raw: &[CurvePoint]) -> Vec<CurvePoint> {
        let m = raw.len();
        if m <= 2 {
            return raw.to_vec();
        }
        let mut out = Vec::with_capacity(2 * m - 1);
        for i in 0..m - 1 {
            out.push(raw[i]);
            let p0 = raw[i.saturating_sub(1)].centre;
            let p1 = raw[i].centre;
            let p2 = raw[i + 1].centre;
            let p3 = raw[(i + 2).min(m - 1)].centre;
            // Centripetal-like Catmull-Rom midpoint at t = 0.5: (-p0 + 9p1 + 9p2 - p3) / 16.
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
        out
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
