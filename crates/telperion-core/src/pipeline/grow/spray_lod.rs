//! Far and mid LOD ladder builder for composite conifer shoots (`fn-391`).
//!
//! Prepends up to three geometric simplification levels ahead of the existing
//! coarse and fine needle levels, strictly enclosed within the fine shoot's AABB:
//! - Level 0 (far shoot envelope, 6 triangles): three tapered quads at 0°, 60°,
//!   and 120° centered over the woody axis and sized directly from the fine
//!   shoot's orthographic X-Y and Z-Y silhouette areas so projected coverage
//!   stays near 1.0x across side, 45° oblique, and top views.
//! - Level 1 (sparse shoot, at most 64 triangles, `spray_sparse.rs`): sixteen
//!   of the mid level's needles as closed spikes. Left out where the mid level
//!   is no larger, for flat blades, and where spikes cannot keep the shoot's
//!   surface.
//! - Level 2 (mid shoot): every 3rd needle at coarse topology, widened by the
//!   exact needle-count and topology area ratio (`count_ratio * fine/coarse`)
//!   and clamped inside the fine shoot AABB so optical area is conserved.

use super::spray::{append_transformed_aniso, room, stands_on_peg};
use super::spray_sparse::{sparse_shoot, SPARSE};
use crate::math::Vec3;
use crate::pipeline::foliage::{outline::past_seam, Element, Level};
use crate::Result;

/// The far level's three quads: their vertices and their indices.
pub(super) const FAR: (usize, usize) = (12, 18);

pub(super) struct ShootNeedle {
    pub origin: Vec3,
    pub dir: Vec3,
    pub roll_up: Vec3,
    pub scale: f64,
    pub rad_scale: f64,
    /// How much longer and wider its cluster is than itself.
    pub cluster: (f64, f64),
}

#[allow(clippy::too_many_arguments)]
fn append_far_quad(
    (cx, cz): (f64, f64),
    (y0, y1): (f64, f64),
    (hx0, hz0): (f64, f64),
    (hx1, hz1): (f64, f64),
    positions: &mut Vec<Vec3>,
    coords: Option<&mut Vec<f32>>,
    out: &mut Vec<u32>,
) {
    let b = positions.len() as u32;
    positions.extend_from_slice(&[
        Vec3::new(cx - hx0, y0, cz - hz0),
        Vec3::new(cx + hx0, y0, cz + hz0),
        Vec3::new(cx + hx1, y1, cz + hz1),
        Vec3::new(cx - hx1, y1, cz - hz1),
    ]);
    if let Some(coords) = coords {
        coords.extend_from_slice(&[0.0, -1.0, 0.0, 1.0, 1.0, 1.0, 1.0, -1.0]);
    }
    out.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
}

fn fine_aabb(positions: &[Vec3]) -> (Vec3, Vec3) {
    let (mut min, mut max) = (positions[0], positions[0]);
    for &p in &positions[1..] {
        min = Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
        max = Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
    }
    (min, max)
}

pub(super) fn clamp_into(p: &mut Vec3, (lo, hi): (Vec3, Vec3)) {
    p.x = p.x.clamp(lo.x, hi.x);
    p.y = p.y.clamp(lo.y, hi.y);
    p.z = p.z.clamp(lo.z, hi.z);
}

/// Appends the triangles of `raw` that clamping left with an area.
pub(super) fn keep_solid(positions: &[Vec3], raw: &[u32], out: &mut Vec<u32>) {
    for tri in raw.chunks_exact(3) {
        let [p, q, r] = [tri[0], tri[1], tri[2]].map(|i| positions[i as usize]);
        if (q - p).cross(r - p).length_squared() > 0.0 {
            out.extend_from_slice(tri);
        }
    }
}

pub(super) fn slice_area(positions: &[Vec3], indices: &[u32]) -> f64 {
    let mut area = 0.0_f64;
    for tri in indices.chunks_exact(3) {
        let p0 = positions[tri[0] as usize];
        let p1 = positions[tri[1] as usize];
        let p2 = positions[tri[2] as usize];
        area += 0.5 * (p1 - p0).cross(p2 - p0).length();
    }
    area
}

/// How much wider a needle's cluster is than itself when it stands for `count`
/// needles, drawn with `coarse` triangles where they have `fine` ones.
pub(super) fn needle_cluster(base: &Element, coarse: &[u32], fine: &[u32], count: f64) -> f64 {
    let [coarse, fine] = [coarse, fine].map(|list| slice_area(&base.positions, list));
    let finer = if coarse > 1e-12 && fine > coarse {
        fine / coarse
    } else {
        1.0
    };
    count * finer
}

/// How much longer and wider the cluster is that stands for `count` leaves of
/// a forked shoot, each `stout` times as thick as `base`. For more than three
/// it is longer too, so it lies along its branch as they do. Its width is
/// solved for their surface: a stout blade gains more by it than in proportion.
pub(super) fn leaf_cluster(
    base: &Element,
    coarse: &[u32],
    fine: &[u32],
    count: f64,
    stout: f64,
) -> (f64, f64) {
    let surface = |list: &[u32], long: f64, wide: f64| -> f64 {
        let at = |i: u32| {
            let p = base.positions[i as usize];
            Vec3::new(p.x * wide, p.y * long, p.z * wide)
        };
        let triangles = list.as_chunks::<3>().0.iter();
        triangles
            .map(|t| {
                let [a, b, c] = t.map(at);
                0.5 * (b - a).cross(c - a).length()
            })
            .sum()
    };
    let long = (count / 3.).max(1.).sqrt();
    let due = count * surface(fine, 1., stout);
    let (mut low, mut high) = (0., 4. * count);
    for _ in 0..30 {
        let wide = 0.5 * (low + high);
        if surface(coarse, long, stout * wide) < due {
            low = wide;
        } else {
            high = wide;
        }
    }
    (long, low)
}

/// A needle's surface with its section closed over that surface as built. A
/// spike is closed, and an open half shaft hides as much sky with less
/// surface, by the face between its two edges. That face counts by how far
/// open the section is, so 1 on every needle that is not.
pub(super) fn closed_over_open(base: &Element) -> f64 {
    let Some(a) = &base.anatomy else { return 1. };
    // The first section and the last may be one point.
    let across = a.sections.iter().map(|s| s.len()).max();
    let open = 2. * past_seam(across.map_or(0, |n| n - 1), base.section_roundness);
    if open == 0. {
        return 1.;
    }
    let blade = slice_area(&base.positions, &base.indices[a.indices.clone()]);
    let edges = |s: &std::ops::Range<usize>| {
        let (left, right) = (base.positions[s.start], base.positions[s.end - 1]);
        ((left + right) * 0.5, (right - left).length())
    };
    let lid: f64 = a
        .sections
        .windows(2)
        .map(|w| {
            let ((p, from), (q, to)) = (edges(&w[0]), edges(&w[1]));
            0.5 * (from + to) * (q - p).length()
        })
        .sum();
    1. + open * lid / blade
}

/// Compact deterministic orthographic silhouette area (m²) projected onto the
/// `(axis_x, axis_z) × Y` plane over `[aabb_min, aabb_max]`.
pub(super) fn projected_axis_silhouette(
    positions: &[Vec3],
    indices: &[u32],
    aabb_min: Vec3,
    aabb_max: Vec3,
    use_z: bool,
) -> f64 {
    let (u_min, u_max) = if use_z {
        (aabb_min.z, aabb_max.z)
    } else {
        (aabb_min.x, aabb_max.x)
    };
    let (y_min, y_max) = (aabb_min.y, aabb_max.y);
    let (du_span, dy_span) = (u_max - u_min, y_max - y_min);
    let tiny = 1e-9_f64;
    if du_span <= tiny || dy_span <= tiny {
        return 0.0;
    }
    const NU: usize = 32;
    const NY: usize = 64;
    let lo_idx = 0_isize;
    let hi_u = (NU - 1) as isize;
    let hi_y = (NY - 1) as isize;
    let du = du_span / NU as f64;
    let dy = dy_span / NY as f64;
    let mut mask = [0u32; NY];
    for tri in indices.chunks_exact(3) {
        let pts = [tri[0], tri[1], tri[2]].map(|i| {
            let p = positions[i as usize];
            (if use_z { p.z } else { p.x }, p.y)
        });
        let [(ax, ay), (bx, by), (cx, cy)] = pts;
        let area2 = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        if area2.abs() < 1e-18 {
            continue;
        }
        let inv = 1.0 / area2;
        let iu0 =
            (((ax.min(bx).min(cx) - u_min) / du).floor() as isize).clamp(lo_idx, hi_u) as usize;
        let iu1 =
            (((ax.max(bx).max(cx) - u_min) / du).ceil() as isize).clamp(lo_idx, hi_u) as usize;
        let iy0 =
            (((ay.min(by).min(cy) - y_min) / dy).floor() as isize).clamp(lo_idx, hi_y) as usize;
        let iy1 =
            (((ay.max(by).max(cy) - y_min) / dy).ceil() as isize).clamp(lo_idx, hi_y) as usize;
        for iy in iy0..=iy1 {
            let py = y_min + (iy as f64 + 0.5) * dy;
            let row = &mut mask[iy];
            for iu in iu0..=iu1 {
                if (*row & (1u32 << iu)) != 0 {
                    continue;
                }
                let pu = u_min + (iu as f64 + 0.5) * du;
                let w0 = ((bx - pu) * (cy - py) - (by - py) * (cx - pu)) * inv;
                let w1 = ((cx - pu) * (ay - py) - (cy - py) * (ax - pu)) * inv;
                if w0 >= -1e-9 && w1 >= -1e-9 && (1.0 - w0 - w1) >= -1e-9 {
                    *row |= 1u32 << iu;
                }
            }
        }
    }
    let hits: u32 = mask.iter().map(|r| r.count_ones()).sum();
    hits as f64 * du * dy
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_conifer_levels(
    base: &Element,
    coarse_indices: &[u32],
    fine_indices: &[u32],
    mid_needles: &[ShootNeedle],
    coarse: &[u32],
    indices: &[u32],
    positions: &mut Vec<Vec3>,
    coords: &mut Vec<f32>,
    has_coords: bool,
) -> Result<(Vec<u32>, Vec<Level>)> {
    let (aabb_min, aabb_max) = fine_aabb(positions);
    let (span_x, span_y, span_z) = (
        aabb_max.x - aabb_min.x,
        aabb_max.y - aabb_min.y,
        aabb_max.z - aabb_min.z,
    );
    let coarse_dev = base.levels.first().map_or(0.00045, |l| {
        if l.deviation > 0.0 {
            l.deviation
        } else {
            0.00045
        }
    });
    // Analytic Hausdorff deviation of an elliptical shoot cross-section `(rx, rz)`
    // from three equiangular planes spaced by 60° (`sin(30°)/sin(45°) = 1/sqrt(2)`
    // times the 2-plane deviation `rx * rz / sqrt(rx^2 + rz^2)`).
    let (rx, rz) = (0.5 * span_x, 0.5 * span_z);
    let far_dev = if rx > 1e-9 && rz > 1e-9 {
        std::f64::consts::FRAC_1_SQRT_2 * (rx * rz) / (rx * rx + rz * rz).sqrt()
    } else {
        0.5 * rx.max(rz)
    };
    // The card is the coarsest level, so its error is never under a blade's: a
    // shoot of leaves pressed to it is hardly thicker than one of them.
    let far_dev = far_dev.max(1.03 * coarse_dev);
    let mid_floor = coarse_dev * 2.5;
    let mid_cand = far_dev * 0.35;
    let mid_raw = mid_cand.max(mid_floor);
    let mid_dev = if mid_raw < far_dev {
        mid_raw
    } else {
        0.5 * (far_dev + coarse_dev)
    };
    let mid = coarse_indices.len() * mid_needles.len();
    let mut level_indices = room(FAR.1 + SPARSE.1 + mid + coarse.len() + indices.len())?;
    let mut levels = Vec::with_capacity(5);

    let far_start = level_indices.len() as u32;
    let [sil_xy, sil_zy] = if far_dev > mid_dev && span_y > 1e-9 {
        [false, true].map(|z| projected_axis_silhouette(positions, indices, aabb_min, aabb_max, z))
    } else {
        [0.0; 2]
    };
    if far_dev > mid_dev && span_y > 1e-9 {
        let taper = 0.84;
        let quad_coeff = (1.0 + taper) * span_y;
        let sin60 = 0.5 * 3.0_f64.sqrt();
        let h_x_target = if sil_xy > 0.0 {
            sil_xy / quad_coeff
        } else {
            0.35 * span_x
        };
        let h_z_target = if sil_zy > 0.0 {
            sil_zy / (sin60 * quad_coeff)
        } else {
            0.35 * span_z / sin60
        };
        // Three tapered quads at 0°, 60°, and 120° (`6` tris total):
        // - 0° spans X to match `sil_xy` face-on (side view)
        // - 60° and 120° span Z*sin60 to match `sil_zy` (top view) and provide
        //   near-isotropic coverage at 45° oblique (`cos 15° = 0.966`).
        // The oblique planes also span half the X axis. Include that
        // share of the side silhouette when the top projection is narrow.
        let diagonal = h_z_target.max(0.5 * h_x_target + 0.5 * sin60 * h_z_target);
        let planes = [
            (1.0_f64, 0.0_f64, h_x_target),
            (0.5_f64, sin60, diagonal),
            (-0.5_f64, sin60, diagonal),
        ];
        for (dx, dz, target_h) in planes {
            let mut max_h = f64::INFINITY;
            if dx.abs() > 1e-9 {
                let bound_x = 0.48 * span_x / dx.abs();
                max_h = max_h.min(bound_x);
            }
            if dz.abs() > 1e-9 {
                let bound_z = 0.48 * span_z / dz.abs();
                max_h = max_h.min(bound_z);
            }
            if !max_h.is_finite() || max_h <= 1e-9 {
                continue;
            }
            let h0 = target_h.min(max_h);
            if h0 <= 1e-9 {
                continue;
            }
            let h1 = h0 * taper;
            let (hx0, hz0) = (h0 * dx, h0 * dz);
            let (hx1, hz1) = (h1 * dx, h1 * dz);
            let ex = hx0.abs();
            let ez = hz0.abs();
            let cx = 0.0_f64.clamp(aabb_min.x + ex, aabb_max.x - ex);
            let cz = 0.0_f64.clamp(aabb_min.z + ez, aabb_max.z - ez);
            append_far_quad(
                (cx, cz),
                (aabb_min.y, aabb_max.y),
                (hx0, hz0),
                (hx1, hz1),
                positions,
                has_coords.then_some(&mut *coords),
                &mut level_indices,
            );
        }
    }
    let far_end = level_indices.len() as u32;
    if far_end > far_start {
        levels.push(Level {
            indices: far_start..far_end,
            deviation: far_dev,
        });
    }

    let card = far_end > far_start;
    // A spike is a needle's shape, and from half round a section is a needle's.
    let needle = base.section_roundness >= 0.5;
    if card && needle && mid_dev > coarse_dev && mid > SPARSE.1 {
        let length = base.positions.iter().fold(0.0_f64, |l, p| l.max(p.y));
        let surface = slice_area(positions, indices) * closed_over_open(base);
        let fine = (surface, sil_xy + sil_zy);
        let spikes = sparse_shoot(mid_needles, length, fine, (aabb_min, aabb_max));
        if let Some((points, triangles)) = spikes {
            let start = level_indices.len() as u32;
            let first = positions.len() as u32;
            if has_coords {
                for _ in points.chunks_exact(4) {
                    coords.extend([0.0, -1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0]);
                }
            }
            positions.extend(points);
            let triangles: Vec<u32> = triangles.iter().map(|i| first + i).collect();
            keep_solid(positions, &triangles, &mut level_indices);
            levels.push(Level {
                indices: start..level_indices.len() as u32,
                // Chosen, not a measured error: it sets where the level takes
                // over, as many times nearer than the card as it is farther
                // than the clusters. Stills at those distances show no change.
                deviation: (mid_dev * far_dev).sqrt(),
            });
        }
    }

    let mid_start = level_indices.len() as u32;
    if mid_dev > coarse_dev && mid_dev < far_dev {
        let mut raw_mid = room(mid)?;
        for needle in mid_needles {
            let (long, wide) = needle.cluster;
            let v_start = positions.len();
            append_transformed_aniso(
                base,
                coarse_indices,
                needle.origin,
                needle.dir,
                needle.roll_up,
                needle.scale * long,
                needle.rad_scale * wide,
                positions,
                &mut raw_mid,
                coords,
                has_coords,
            );
            if stands_on_peg(base) {
                positions[v_start] = needle.origin;
            }
            for p in &mut positions[v_start..] {
                clamp_into(p, (aabb_min, aabb_max));
            }
        }
        keep_solid(positions, &raw_mid, &mut level_indices);
    }
    let mid_end = level_indices.len() as u32;
    if mid_end > mid_start {
        levels.push(Level {
            indices: mid_start..mid_end,
            deviation: mid_dev,
        });
    }

    if coarse_indices.len() < fine_indices.len() {
        let coarse_start = level_indices.len() as u32;
        level_indices.extend_from_slice(coarse);
        levels.push(Level {
            indices: coarse_start..level_indices.len() as u32,
            deviation: coarse_dev,
        });
    }
    let fine_start = level_indices.len() as u32;
    level_indices.extend_from_slice(indices);
    levels.push(Level {
        indices: fine_start..level_indices.len() as u32,
        deviation: 0.0,
    });
    Ok((level_indices, levels))
}
