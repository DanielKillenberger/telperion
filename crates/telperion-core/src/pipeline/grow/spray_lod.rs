//! Far and mid LOD ladder builder for composite conifer shoots (`fn-391`).
//!
//! Prepends two geometric simplification levels ahead of the existing coarse
//! and fine needle levels, strictly enclosed within the fine shoot's AABB:
//! - Level 0 (far shoot envelope, <= 8 triangles): two crossed tapered planes
//!   along the shoot's Y axis conserving ~0.80 of lateral silhouette span.
//! - Level 1 (mid shoot): every 4th needle at coarse topology, widened 1.65x
//!   laterally and clamped inside the fine shoot AABB.

use super::spray::append_transformed_aniso;
use crate::math::Vec3;
use crate::pipeline::foliage::{Element, Level};

pub(super) struct ShootNeedle {
    pub origin: Vec3,
    pub dir: Vec3,
    pub roll_up: Vec3,
    pub scale: f64,
}

fn append_far_plane(
    (cx, cz): (f64, f64),
    y: [f64; 4],
    (hx0, hz0): (f64, f64),
    (hx1, hz1): (f64, f64),
    positions: &mut Vec<Vec3>,
    coords: Option<&mut Vec<f32>>,
    out: &mut Vec<u32>,
) {
    let b = positions.len() as u32;
    positions.extend_from_slice(&[
        Vec3::new(cx, y[0], cz),
        Vec3::new(cx + hx0, y[1], cz - hz0),
        Vec3::new(cx + hx1, y[2], cz - hz1),
        Vec3::new(cx, y[3], cz),
        Vec3::new(cx - hx1, y[2], cz + hz1),
        Vec3::new(cx - hx0, y[1], cz + hz0),
    ]);
    if let Some(coords) = coords {
        coords.extend_from_slice(&[
            0.0, 0.0, 0.12, 1.0, 0.85, 1.0, 1.0, 0.0, 0.85, 1.0, 0.12, 1.0,
        ]);
    }
    out.extend_from_slice(&[
        b,
        b + 1,
        b + 5,
        b + 5,
        b + 1,
        b + 2,
        b + 5,
        b + 2,
        b + 4,
        b + 4,
        b + 2,
        b + 3,
    ]);
}

fn fine_aabb(positions: &[Vec3]) -> (Vec3, Vec3) {
    let (mut min, mut max) = (positions[0], positions[0]);
    for &p in &positions[1..] {
        min = Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
        max = Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
    }
    (min, max)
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
) -> (Vec<u32>, Vec<Level>) {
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
    let far_dev = 0.5 * span_x.max(span_z);
    let mid_floor = coarse_dev * 2.5;
    let mid_cand = far_dev * 0.30;
    let mid_raw = if mid_cand > mid_floor {
        mid_cand
    } else {
        mid_floor
    };
    let mid_dev = if mid_raw < far_dev {
        mid_raw
    } else {
        0.5 * (far_dev + coarse_dev)
    };
    let mut level_indices = Vec::with_capacity(coarse.len() + indices.len());
    let mut levels = Vec::with_capacity(4);

    let far_start = level_indices.len() as u32;
    if far_dev > mid_dev && span_y > 1e-9 {
        let center = (
            0.5 * (aabb_min.x + aabb_max.x),
            0.5 * (aabb_min.z + aabb_max.z),
        );
        let y = [
            aabb_min.y,
            aabb_min.y + 0.12 * span_y,
            aabb_min.y + 0.85 * span_y,
            aabb_max.y,
        ];
        if span_x > 1e-9 {
            append_far_plane(
                center,
                y,
                (0.44 * span_x, 0.0),
                (0.36 * span_x, 0.0),
                positions,
                has_coords.then_some(&mut *coords),
                &mut level_indices,
            );
        }
        if span_z > 1e-9 {
            append_far_plane(
                center,
                y,
                (0.0, 0.44 * span_z),
                (0.0, 0.36 * span_z),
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

    let mid_start = level_indices.len() as u32;
    if mid_dev > coarse_dev && mid_dev < far_dev {
        let mut raw_mid = Vec::with_capacity(coarse_indices.len() * mid_needles.len());
        for needle in mid_needles {
            let v_start = positions.len();
            append_transformed_aniso(
                base,
                coarse_indices,
                needle.origin,
                needle.dir,
                needle.roll_up,
                needle.scale,
                needle.scale * 0.92 * 1.65,
                positions,
                &mut raw_mid,
                coords,
                has_coords,
            );
            if base.anatomy.is_some() {
                positions[v_start] = needle.origin;
            }
            for p in &mut positions[v_start..] {
                p.x = p.x.clamp(aabb_min.x, aabb_max.x);
                p.y = p.y.clamp(aabb_min.y, aabb_max.y);
                p.z = p.z.clamp(aabb_min.z, aabb_max.z);
            }
        }
        for tri in raw_mid.chunks_exact(3) {
            let [p, q, r] = [tri[0], tri[1], tri[2]].map(|i| positions[i as usize]);
            if (q - p).cross(r - p).length_squared() > 0.0 {
                level_indices.extend_from_slice(tri);
            }
        }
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
    (level_indices, levels)
}
