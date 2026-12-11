//! Per-level vertex collapse targets for continuous `ElementBucket` geomorphing.
//!
//! `Element::levels` simplifies each element leaflet by collapsing dropped
//! transverse sections onto their nearest kept section (`levels.rs:237-258`).
//! For multi-leaflet shoots (`spray.rs`) and conifer sprays (`spray_lod.rs`),
//! each leaflet or needle is a separate connected component of `levels[l]`:
//! - A component that matches shifted `Element::anatomy.sections` uses the
//!   exact `(section, offset) -> (target[section], offset.min(row.len() - 1))`
//!   mapping so every surviving non-degenerate triangle of `levels[l]` at
//!   `lod_morph = 1.0` matches `levels[l - 1]` identically (same vertices,
//!   same diagonals, same normals).
//! - A hand-built component without `sections` collapses dropped transverse
//!   sections coherently so quad diagonals never invert.
//! - A newly appearing component with zero kept vertices in `levels[l - 1]`
//!   (e.g., needles added over a coarse conifer card) collapses to a single
//!   point on the nearest kept vertex of `levels[l - 1]`, producing zero
//!   non-degenerate triangles at `lod_morph = 1.0`.

use std::ops::Range;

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
/// targets from flattened `positions` (`3 * V`), `normals` (`3 * V`),
/// `coords` (`2 * V`, or empty), optional `sections` (`Element::anatomy.sections`),
/// `levels`, and `indices`.
pub(crate) fn build_morph_targets(
    positions: &[f32],
    normals: &[f32],
    coords: &[f32],
    sections: &[Range<usize>],
    levels: &[BucketLevel],
    indices: &[u32],
) -> Vec<MorphTarget> {
    let v_count = positions.len() / 3;
    if v_count == 0 || levels.is_empty() {
        return Vec::new();
    }
    let collapse = build_collapse_indices(positions, normals, coords, sections, levels, indices);
    let mut out = Vec::with_capacity(levels.len() * v_count);
    for &dst in &collapse {
        out.push(target_of(positions, normals, dst));
    }
    out
}

/// Returns the flat `[L * V]` collapsed vertex index for each `(level, vertex)`.
fn build_collapse_indices(
    positions: &[f32],
    normals: &[f32],
    coords: &[f32],
    sections: &[Range<usize>],
    levels: &[BucketLevel],
    indices: &[u32],
) -> Vec<usize> {
    let v_count = positions.len() / 3;
    let mut out = Vec::with_capacity(levels.len() * v_count);

    // Level 0 (coarsest) maps every vertex to itself.
    for v in 0..v_count {
        out.push(v);
    }

    let valid_base_sections = !sections.is_empty()
        && sections
            .iter()
            .all(|r| !r.is_empty() && r.start < r.end && r.end <= v_count);
    let base_sec_min = valid_base_sections
        .then(|| sections.iter().map(|r| r.start).min().unwrap_or(0))
        .unwrap_or(0);
    let base_sec_max = valid_base_sections
        .then(|| sections.iter().map(|r| r.end).max().unwrap_or(0))
        .unwrap_or(0);

    let mut is_kept = vec![false; v_count];
    let mut kept_all = Vec::with_capacity(v_count);

    for l in 1..levels.len() {
        is_kept.fill(false);
        kept_all.clear();

        let prev = &levels[l - 1].indices;
        let p_start = (prev.start as usize).min(indices.len());
        let p_end = (prev.end as usize).min(indices.len());
        for &idx in &indices[p_start..p_end] {
            let vi = idx as usize;
            if vi < v_count && !is_kept[vi] {
                is_kept[vi] = true;
                kept_all.push(vi);
            }
        }

        let mut map: Vec<usize> = (0..v_count).collect();
        if kept_all.is_empty() {
            out.extend_from_slice(&map);
            continue;
        }

        let cur = &levels[l].indices;
        let c_start = (cur.start as usize).min(indices.len());
        let c_end = (cur.end as usize).min(indices.len());
        let components = connected_components(v_count, &indices[c_start..c_end]);

        for comp in components {
            let comp_kept: Vec<usize> = comp.iter().copied().filter(|&v| is_kept[v]).collect();
            if comp_kept.is_empty() {
                // Newly added component (e.g., needle appearing over a coarse
                // card): collapse every vertex in the component to ONE point
                // on `levels[l - 1]` so all its triangles have zero area at t=1.
                let mut cx = 0.0_f64;
                let mut cy = 0.0_f64;
                let mut cz = 0.0_f64;
                for &v in &comp {
                    cx += f64::from(positions[v * 3]);
                    cy += f64::from(positions[v * 3 + 1]);
                    cz += f64::from(positions[v * 3 + 2]);
                }
                let inv = 1.0 / comp.len().max(1) as f64;
                let anchor = nearest_point(positions, &kept_all, cx * inv, cy * inv, cz * inv);
                for &v in &comp {
                    map[v] = anchor;
                }
                continue;
            }

            let min_v = comp.iter().copied().min().unwrap_or(0);
            let shift = min_v.saturating_sub(base_sec_min);
            // `levels::anchors` always retains section 0 (base) and the tip
            // section in every level, so every leaflet component's `min_v` is
            // anchored at `base_sec_min + shift` even when intermediate
            // sections are absent from `comp` on coarse-to-mid levels.
            let fits_shifted = valid_base_sections
                && min_v >= base_sec_min
                && base_sec_max + shift <= v_count
                && comp_kept
                    .iter()
                    .all(|&u| u >= base_sec_min + shift && u < base_sec_max + shift)
                && sections
                    .iter()
                    .filter(|r| {
                        let s = r.start + shift;
                        let e = r.end + shift;
                        (s..e).any(|u| is_kept[u])
                    })
                    .count()
                    >= 2;

            if fits_shifted {
                let shifted: Vec<Range<usize>> = sections
                    .iter()
                    .map(|r| (r.start + shift)..(r.end + shift))
                    .collect();
                collapse_component_exact_sections(positions, &comp, &shifted, &is_kept, &mut map);
            } else {
                collapse_component_inferred_sections(
                    positions, normals, coords, &comp, &is_kept, &mut map,
                );
            }
        }

        out.extend_from_slice(&map);
    }
    out
}

/// Connected components of vertices referenced by `tris`, each sorted ascending.
fn connected_components(v_count: usize, tris: &[u32]) -> Vec<Vec<usize>> {
    let mut parent: Vec<usize> = (0..v_count).collect();
    let mut used = vec![false; v_count];

    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    fn union(parent: &mut [usize], a: usize, b: usize) {
        let ra = find(parent, a);
        let rb = find(parent, b);
        if ra != rb {
            parent[rb] = ra;
        }
    }

    for tri in tris.chunks_exact(3) {
        let a = tri[0] as usize;
        let b = tri[1] as usize;
        let c = tri[2] as usize;
        if a < v_count && b < v_count && c < v_count {
            used[a] = true;
            used[b] = true;
            used[c] = true;
            union(&mut parent, a, b);
            union(&mut parent, b, c);
        }
    }

    let mut root_slot = vec![usize::MAX; v_count];
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for v in 0..v_count {
        if !used[v] {
            continue;
        }
        let r = find(&mut parent, v);
        let slot = if root_slot[r] == usize::MAX {
            let idx = groups.len();
            root_slot[r] = idx;
            groups.push(Vec::new());
            idx
        } else {
            root_slot[r]
        };
        groups[slot].push(v);
    }
    groups
}

/// Exact mirror of `telperion-core/.../levels.rs` (`homes` + `simplify`) on one
/// connected leaflet component.
fn collapse_component_exact_sections(
    positions: &[f32],
    comp: &[usize],
    sections: &[Range<usize>],
    is_kept: &[bool],
    map: &mut [usize],
) {
    let mut home_s = vec![usize::MAX; comp.len()];
    let mut home_off = vec![0usize; comp.len()];

    for (s, row) in sections.iter().enumerate() {
        for (offset, u) in row.clone().enumerate() {
            if let Ok(pos) = comp.binary_search(&u) {
                home_s[pos] = s;
                home_off[pos] = offset;
            }
        }
    }
    for (i, &v) in comp.iter().enumerate() {
        if home_s[i] != usize::MAX {
            continue;
        }
        let px = f64::from(positions[v * 3]);
        let py = f64::from(positions[v * 3 + 1]);
        let pz = f64::from(positions[v * 3 + 2]);
        let mut best = (0usize, 0usize);
        let mut best_d2 = f64::INFINITY;
        for (s, row) in sections.iter().enumerate() {
            for (offset, u) in row.clone().enumerate() {
                let dx = f64::from(positions[u * 3]) - px;
                let dy = f64::from(positions[u * 3 + 1]) - py;
                let dz = f64::from(positions[u * 3 + 2]) - pz;
                let d2 = dx * dx + dy * dy + dz * dz;
                if d2 < best_d2 {
                    best_d2 = d2;
                    best = (s, offset);
                }
            }
        }
        home_s[i] = best.0;
        home_off[i] = best.1;
    }

    let mut kept_sections = Vec::with_capacity(sections.len());
    for (s, row) in sections.iter().enumerate() {
        if row.clone().any(|u| is_kept[u]) {
            kept_sections.push(s);
        }
    }
    if kept_sections.is_empty() {
        return;
    }
    let target: Vec<usize> = (0..sections.len())
        .map(|s| {
            *kept_sections
                .iter()
                .min_by_key(|&&k| (k.abs_diff(s), k))
                .expect("at least one kept section")
        })
        .collect();

    for (i, &v) in comp.iter().enumerate() {
        if is_kept[v] {
            map[v] = v;
        } else {
            let row = &sections[target[home_s[i]]];
            map[v] = row.start + home_off[i].min(row.len() - 1);
        }
    }
}

/// Section-coherent fallback for hand-built elements without `sections`.
fn collapse_component_inferred_sections(
    positions: &[f32],
    normals: &[f32],
    coords: &[f32],
    comp: &[usize],
    is_kept: &[bool],
    map: &mut [usize],
) {
    let has_coords = coords.len() >= (comp.iter().copied().max().unwrap_or(0) + 1) * 2
        && comp
            .iter()
            .any(|&v| coords[v * 2].is_finite() && coords[v * 2].abs() > 1e-6);
    let axial_q = |v: usize| -> i64 {
        let a = if has_coords {
            coords[v * 2]
        } else {
            positions[v * 3 + 1]
        };
        if a.is_finite() {
            (f64::from(a) * 100_000.0).round() as i64
        } else {
            0
        }
    };
    let mut keys: Vec<(i64, usize)> = comp.iter().map(|&v| (axial_q(v), v)).collect();
    keys.sort_unstable();

    let mut sections: Vec<Vec<usize>> = Vec::new();
    let mut comp_sec = vec![0usize; comp.len()];
    for (q, v) in keys {
        if sections.is_empty()
            || sections
                .last()
                .is_some_and(|row| (q - axial_q(row[0])).abs() > 1)
        {
            sections.push(Vec::new());
        }
        let s = sections.len() - 1;
        sections[s].push(v);
        if let Ok(pos) = comp.binary_search(&v) {
            comp_sec[pos] = s;
        }
    }

    let section_kept: Vec<Vec<usize>> = sections
        .iter()
        .map(|row| row.iter().copied().filter(|&u| is_kept[u]).collect())
        .collect();
    let kept_sections: Vec<usize> = section_kept
        .iter()
        .enumerate()
        .filter_map(|(s, row)| (!row.is_empty()).then_some(s))
        .collect();
    if kept_sections.is_empty() {
        return;
    }
    let target: Vec<usize> = (0..sections.len())
        .map(|s| {
            *kept_sections
                .iter()
                .min_by_key(|&&k| (k.abs_diff(s), k))
                .expect("at least one kept section")
        })
        .collect();

    for (i, &v) in comp.iter().enumerate() {
        if is_kept[v] {
            map[v] = v;
        } else {
            map[v] = nearest_in_section(positions, normals, &section_kept[target[comp_sec[i]]], v);
        }
    }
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
    let coords = crate::buffer::attributes(&element.coords, element.positions.len() * 2);
    let sections = element.anatomy.as_ref().map_or(&[][..], |a| &a.sections);
    build_morph_targets(&positions, &normals, &coords, sections, levels, indices)
}

fn target_of(positions: &[f32], normals: &[f32], v: usize) -> MorphTarget {
    let p = &positions[v * 3..v * 3 + 3];
    let n = &normals[v * 3..v * 3 + 3];
    MorphTarget {
        pos: [p[0], p[1], p[2], 0.0],
        nrm: [n[0], n[1], n[2], 0.0],
    }
}

fn nearest_point(positions: &[f32], candidates: &[usize], x: f64, y: f64, z: f64) -> usize {
    let mut best_u = candidates[0];
    let mut best_d2 = f64::INFINITY;
    for &u in candidates {
        let dx = f64::from(positions[u * 3]) - x;
        let dy = f64::from(positions[u * 3 + 1]) - y;
        let dz = f64::from(positions[u * 3 + 2]) - z;
        let d2 = dx * dx + dy * dy + dz * dz;
        if d2 < best_d2 {
            best_d2 = d2;
            best_u = u;
        }
    }
    best_u
}

fn nearest_in_section(positions: &[f32], normals: &[f32], kept_row: &[usize], v: usize) -> usize {
    let px = positions[v * 3];
    let py = positions[v * 3 + 1];
    let pz = positions[v * 3 + 2];
    let nx = normals[v * 3];
    let ny = normals[v * 3 + 1];
    let nz = normals[v * 3 + 2];
    let v_center = px.abs() <= 1e-5;
    let has_centerline = kept_row.iter().any(|&u| positions[u * 3].abs() <= 1e-5);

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
        Some(dist2 + 1e-6 * (1.0 - dot))
    };

    let mut best_u = kept_row[0];
    let mut best_s = f32::INFINITY;
    for &u in kept_row {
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
    for &u in kept_row {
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

    fn canonical_tri(tri: [usize; 3]) -> Option<[usize; 3]> {
        if tri[0] == tri[1] || tri[1] == tri[2] || tri[2] == tri[0] {
            return None;
        }
        let mut s = tri;
        s.sort_unstable();
        Some(s)
    }

    #[test]
    fn geomorph_endpoints_match_discrete_levels_and_triangles_across_all_presets() {
        let presets = [
            Preset::Ordinary,
            Preset::OregonWhiteOak,
            Preset::NorwaySpruce,
            Preset::EuropeanBeech,
            Preset::SilverBirch,
            Preset::DatePalm,
            Preset::Telperion,
            Preset::Laurelin,
        ];
        for preset in presets {
            let mut family = preset.parameters();
            family.age = 10.0;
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
            let coords = crate::buffer::attributes(&element.coords, element.positions.len() * 2);
            let sections = element.anatomy.as_ref().map_or(&[][..], |a| &a.sections);
            let v_count = element.positions.len();
            let collapse =
                build_collapse_indices(&positions, &normals, &coords, sections, &levels, indices);
            let targets = build_morph_targets_for_element(element, &levels, indices);
            assert_eq!(targets.len(), levels.len() * v_count);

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

            // For every l >= 1:
            // - Every surviving non-degenerate collapsed triangle of levels[l]
            //   must belong to levels[l - 1]'s exact discrete triangle set
            //   (zero inverted diagonals, zero stray stretched triangles).
            // - For section-nested transitions (where levels[l - 1] vertices are
            //   a subset of levels[l] vertices), the collapsed triangle set must
            //   equal levels[l - 1] identically.
            for l in 1..levels.len() {
                let prev = &levels[l - 1].indices;
                let cur = &levels[l].indices;
                let prev_verts: HashSet<usize> = indices[prev.start as usize..prev.end as usize]
                    .iter()
                    .map(|&i| i as usize)
                    .collect();
                let cur_verts: HashSet<usize> = indices[cur.start as usize..cur.end as usize]
                    .iter()
                    .map(|&i| i as usize)
                    .collect();
                let prev_tris: HashSet<[usize; 3]> = indices
                    [prev.start as usize..prev.end as usize]
                    .chunks_exact(3)
                    .filter_map(|t| canonical_tri([t[0] as usize, t[1] as usize, t[2] as usize]))
                    .collect();
                let collapsed_tris: HashSet<[usize; 3]> = indices
                    [cur.start as usize..cur.end as usize]
                    .chunks_exact(3)
                    .filter_map(|t| {
                        let map = |idx: u32| collapse[l * v_count + idx as usize];
                        canonical_tri([map(t[0]), map(t[1]), map(t[2])])
                    })
                    .collect();
                if !collapsed_tris.is_subset(&prev_tris) {
                    let stray: Vec<_> = collapsed_tris.difference(&prev_tris).collect();
                    let sources: Vec<_> = indices[cur.start as usize..cur.end as usize]
                        .chunks_exact(3)
                        .filter(|t| {
                            let map = |idx: u32| collapse[l * v_count + idx as usize];
                            canonical_tri([map(t[0]), map(t[1]), map(t[2])])
                                .is_some_and(|ct| stray.contains(&&ct))
                        })
                        .map(|t| {
                            let map = |idx: u32| collapse[l * v_count + idx as usize];
                            ([t[0], t[1], t[2]], [map(t[0]), map(t[1]), map(t[2])])
                        })
                        .collect();
                    panic!(
                        "{preset:?} L{l} -> L{} stray={stray:?} sources={sources:?}",
                        l - 1
                    );
                }
                if prev_verts.is_subset(&cur_verts) {
                    assert_eq!(
                        collapsed_tris, prev_tris,
                        "{preset:?} L{l} -> L{} collapsed triangle set diverged from discrete coarse mesh",
                        l - 1
                    );
                }
                for &u in &prev_verts {
                    let t = targets[l * v_count + u];
                    assert_eq!(&t.pos[..3], &positions[u * 3..u * 3 + 3]);
                    assert_eq!(&t.nrm[..3], &normals[u * 3..u * 3 + 3]);
                }
            }
        }
    }

    #[test]
    fn noncoplanar_three_section_strip_preserves_exact_coarse_diagonal() {
        let positions: Vec<f32> = vec![
            -0.5, 0.0, 0.0, // v0 (s0, L)
            0.5, 0.0, 0.4, // v1 (s0, R)
            -0.5, 0.5, -0.3, // v2 (s1, L) - closer in 3D to v4 than v0
            0.5, 0.5, 0.3, // v3 (s1, R) - closer in 3D to v1 than v5
            -0.5, 1.0, -0.4, // v4 (s2, L)
            0.5, 1.0, 0.0, // v5 (s2, R)
        ];
        let normals: Vec<f32> = vec![
            0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0,
            1.0,
        ];
        let coords: Vec<f32> = vec![0.0, 1.0, 0.0, 1.0, 0.5, 1.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0];
        let level0: Vec<u32> = vec![0, 1, 5, 0, 5, 4];
        let level1: Vec<u32> = vec![0, 1, 3, 0, 3, 2, 2, 3, 5, 2, 5, 4];
        let mut indices = level0.clone();
        let l1_start = indices.len() as u32;
        indices.extend_from_slice(&level1);
        let levels = vec![
            BucketLevel {
                indices: 0..l1_start,
                deviation: 0.1,
            },
            BucketLevel {
                indices: l1_start..indices.len() as u32,
                deviation: 0.0,
            },
        ];

        for sections in [&[0..2, 2..4, 4..6][..], &[][..]] {
            let collapse =
                build_collapse_indices(&positions, &normals, &coords, sections, &levels, &indices);
            let v_count = 6;
            assert_eq!(collapse[v_count + 2], 0);
            assert_eq!(collapse[v_count + 3], 1);

            let expected: HashSet<[usize; 3]> = level0
                .chunks_exact(3)
                .filter_map(|t| canonical_tri([t[0] as usize, t[1] as usize, t[2] as usize]))
                .collect();
            let collapsed: HashSet<[usize; 3]> = level1
                .chunks_exact(3)
                .filter_map(|t| {
                    canonical_tri([
                        collapse[v_count + t[0] as usize],
                        collapse[v_count + t[1] as usize],
                        collapse[v_count + t[2] as usize],
                    ])
                })
                .collect();
            assert_eq!(
                collapsed, expected,
                "collapsed twisted strip must match discrete coarse diagonal exactly"
            );
        }
    }
}
