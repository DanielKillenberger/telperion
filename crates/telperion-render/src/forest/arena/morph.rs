//! Per-level vertex collapse targets for continuous `ElementBucket` geomorphing.
//!
//! `Element::levels` simplifies an element by collapsing dropped transverse
//! sections onto the nearest kept section (`telperion-core/.../levels.rs`).
//! Given `(positions, normals, levels, level_indices)`, this module builds a
//! flat `[L * V]` table of [`MorphTarget`] entries mapping every vertex `v` of
//! level `l` to its collapsed `(position, normal)` on level `l - 1`. At
//! `lod_morph = 0.0` level `l` renders identically to discrete level `l`; at
//! `lod_morph = 1.0` every vertex lands on its collapsed level `l - 1` vertex
//! so transitions between adjacent `ElementBucket` levels have zero single-frame
//! silhouette snaps.

use bytemuck::{Pod, Zeroable};
#[cfg(test)]
use telperion_core::foliage::Element;

use super::BucketLevel;

/// Screen-error band (pixels) over which a finer `ElementBucket` level morphs
/// continuously from its coarser neighbour (`lod_morph = 1.0` at `GEOMORPH_LO_PX`)
/// to its own unmorphed vertices (`lod_morph = 0.0` at `GEOMORPH_HI_PX`).
pub(crate) const GEOMORPH_LO_PX: f32 = 0.35;
pub(crate) const GEOMORPH_HI_PX: f32 = 0.70;

/// One `(level, vertex)` collapse target uploaded for `forest_foliage.wgsl`
/// (`32` bytes, 16-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct MorphTarget {
    pub pos: [f32; 4],
    pub nrm: [f32; 4],
}

/// Builds the flat `levels.len() * vertex_count` table of vertex collapse
/// targets for `element` using the flattened float `positions` (`3 * V`),
/// `normals` (`3 * V`), `levels`, and `indices`.
///
/// - Level `0` (coarsest) maps every vertex to itself (identity).
/// - Level `l >= 1` keeps every vertex present in `levels[l - 1]` unchanged,
///   and collapses every vertex dropped between `l` and `l - 1` onto the
///   nearest kept vertex in `levels[l - 1]` on the matching lateral side.
pub(crate) fn build_morph_targets(
    positions: &[f32],
    normals: &[f32],
    levels: &[BucketLevel],
    indices: &[u32],
) -> Vec<MorphTarget> {
    let v_count = positions.len() / 3;
    if v_count == 0 || levels.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(levels.len() * v_count);

    // Level 0 has no coarser neighbour: identity targets.
    for v in 0..v_count {
        out.push(target_of(positions, normals, v));
    }

    let mut is_kept = vec![false; v_count];
    let mut kept_verts = Vec::with_capacity(v_count);

    for l in 1..levels.len() {
        is_kept.fill(false);
        kept_verts.clear();
        let prev = &levels[l - 1].indices;
        let start = (prev.start as usize).min(indices.len());
        let end = (prev.end as usize).min(indices.len());
        for &idx in &indices[start..end] {
            let vi = idx as usize;
            if vi < v_count && !is_kept[vi] {
                is_kept[vi] = true;
                kept_verts.push(vi);
            }
        }
        if kept_verts.is_empty() {
            for v in 0..v_count {
                out.push(target_of(positions, normals, v));
            }
            continue;
        }
        let has_centerline = kept_verts.iter().any(|&u| positions[u * 3].abs() <= 1e-5);
        for v in 0..v_count {
            let dst = if is_kept[v] {
                v
            } else {
                nearest_kept(positions, normals, &kept_verts, v, has_centerline)
            };
            out.push(target_of(positions, normals, dst));
        }
    }
    out
}

/// Convenience builder directly from an `Element` (used by unit tests).
#[cfg(test)]
pub(crate) fn build_morph_targets_for_element(
    element: &Element,
    levels: &[BucketLevel],
    indices: &[u32],
) -> Vec<MorphTarget> {
    let positions = crate::foliage::positions(element);
    let normals = crate::foliage::normals(element);
    build_morph_targets(&positions, &normals, levels, indices)
}

fn target_of(positions: &[f32], normals: &[f32], v: usize) -> MorphTarget {
    let p = &positions[v * 3..v * 3 + 3];
    let n = &normals[v * 3..v * 3 + 3];
    MorphTarget {
        pos: [p[0], p[1], p[2], 0.0],
        nrm: [n[0], n[1], n[2], 0.0],
    }
}

fn nearest_kept(
    positions: &[f32],
    normals: &[f32],
    kept: &[usize],
    v: usize,
    has_centerline: bool,
) -> usize {
    let px = positions[v * 3];
    let py = positions[v * 3 + 1];
    let pz = positions[v * 3 + 2];
    let nx = normals[v * 3];
    let ny = normals[v * 3 + 1];
    let nz = normals[v * 3 + 2];
    let v_center = px.abs() <= 1e-5;

    let score = |u: usize, restrict_side: bool| -> Option<f32> {
        let ux = positions[u * 3];
        if restrict_side {
            if v_center && has_centerline {
                if ux.abs() > 1e-5 {
                    return None;
                }
            } else if !v_center && ux * px < -1e-6 {
                return None;
            }
        }
        let dx = ux - px;
        let dy = positions[u * 3 + 1] - py;
        let dz = positions[u * 3 + 2] - pz;
        let dist2 = dx * dx + dy * dy + dz * dz;
        let dot = (normals[u * 3] * nx + normals[u * 3 + 1] * ny + normals[u * 3 + 2] * nz)
            .clamp(-1.0, 1.0);
        // Tiny tie-breaker prefers matching surface orientation (e.g., faces of
        // a 4-sided needle or front/back vertices) without overriding spatial proximity.
        let nrm_tie = 1e-6 * (1.0 - dot);
        Some(dist2 + nrm_tie)
    };

    let mut best_u = kept[0];
    let mut best_s = f32::INFINITY;
    for &u in kept {
        if let Some(s) = score(u, true) {
            if s < best_s {
                best_s = s;
                best_u = u;
            }
        }
    }
    if best_s.is_finite() {
        return best_u;
    }
    for &u in kept {
        if let Some(s) = score(u, false) {
            if s < best_s {
                best_s = s;
                best_u = u;
            }
        }
    }
    best_u
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use telperion_core::{mesh, presets::Preset};

    #[test]
    fn geomorph_endpoints_match_discrete_levels_across_presets() {
        let presets = [
            Preset::OregonWhiteOak,
            Preset::SilverBirch,
            Preset::EuropeanBeech,
            Preset::NorwaySpruce,
            Preset::DatePalm,
            Preset::Telperion,
        ];
        for preset in presets {
            let mut family = preset.parameters();
            family.age = 12.0;
            let built = mesh::drawn(&family).expect("preset built");
            let element = &built.foliage.element;
            assert!(!element.levels.is_empty(), "{preset:?} missing levels");
            let levels: Vec<BucketLevel> = element
                .levels
                .iter()
                .map(|l| BucketLevel {
                    indices: l.indices.clone(),
                    deviation: l.deviation as f32,
                })
                .collect();
            let indices = &element.level_indices;
            let positions = crate::foliage::positions(element);
            let normals = crate::foliage::normals(element);
            let v_count = element.positions.len();
            let targets = build_morph_targets_for_element(element, &levels, indices);
            assert_eq!(targets.len(), levels.len() * v_count);

            // Every target is finite with unit-length normal.
            for (i, t) in targets.iter().enumerate() {
                assert!(t.pos.iter().all(|v| v.is_finite()), "non-finite pos at {i}");
                assert!(t.nrm.iter().all(|v| v.is_finite()), "non-finite nrm at {i}");
                let nlen = (t.nrm[0] * t.nrm[0] + t.nrm[1] * t.nrm[1] + t.nrm[2] * t.nrm[2]).sqrt();
                assert!(
                    (nlen - 1.0).abs() < 1e-3,
                    "{preset:?} non-unit morph normal at {i}: {nlen}"
                );
            }

            // Level 0 is exact identity.
            for v in 0..v_count {
                let t = targets[v];
                assert_eq!(&t.pos[..3], &positions[v * 3..v * 3 + 3]);
                assert_eq!(&t.nrm[..3], &normals[v * 3..v * 3 + 3]);
            }

            // For every level l >= 1:
            // 1) Every vertex kept in level l-1 maps identically to itself.
            // 2) At lod_morph = 1.0, every vertex of level l lands on an exact
            //    position & normal of a vertex in level l-1 (zero new silhouette
            //    extrema outside level l-1's vertex set).
            for l in 1..levels.len() {
                let prev = &levels[l - 1].indices;
                let kept_set: HashSet<usize> = indices[prev.start as usize..prev.end as usize]
                    .iter()
                    .map(|&i| i as usize)
                    .collect();
                let mut prev_positions = Vec::with_capacity(kept_set.len());
                for &u in &kept_set {
                    let t = targets[l * v_count + u];
                    assert_eq!(
                        &t.pos[..3],
                        &positions[u * 3..u * 3 + 3],
                        "{preset:?} L{l} kept vertex {u} drifted"
                    );
                    assert_eq!(
                        &t.nrm[..3],
                        &normals[u * 3..u * 3 + 3],
                        "{preset:?} L{l} kept normal {u} drifted"
                    );
                    prev_positions.push([
                        positions[u * 3],
                        positions[u * 3 + 1],
                        positions[u * 3 + 2],
                    ]);
                }
                let cur = &levels[l].indices;
                for &vi in &indices[cur.start as usize..cur.end as usize] {
                    let t = targets[l * v_count + vi as usize];
                    let landed = prev_positions.iter().any(|p| {
                        (p[0] - t.pos[0]).abs() < 1e-6
                            && (p[1] - t.pos[1]).abs() < 1e-6
                            && (p[2] - t.pos[2]).abs() < 1e-6
                    });
                    assert!(
                        landed,
                        "{preset:?} L{l} vertex {vi} morphed to {:?} outside L{} vertex set",
                        t.pos,
                        l - 1
                    );
                }
            }
        }
    }
}
