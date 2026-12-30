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
//! - A sheet with several tips, a leaf whose segments stay joined part of the
//!   way, collapses along each segment's own columns (`forked`).
//! - A newly appearing component in a nested transition collapses to a single
//!   point on the nearest kept vertex of `levels[l - 1]`.
//! - When `levels[l]` and `levels[l - 1]` use completely disjoint vertex sets
//!   (e.g., coarse conifer spray envelopes vs mid/coarse needle sprays in
//!   `spray_lod.rs`), `levels[l]` packs both disjoint index slices and tags
//!   them in `MorphTarget::pos[3]` (`-1.0` fine partner, `+1.0` coarse partner)
//!   so `forest_foliage.wgsl` shrinks the one as the other grows
//!   (`handed_over`), so that the cover stays, and the surviving triangles match
//!   `levels[l]` identically at `lod_morph = 0.0` and `levels[l - 1]`
//!   identically at `lod_morph = 1.0`. Where only some components of the two
//!   levels are disjoint (a joined leaf's sheet beside the petiole both levels
//!   share), those alone are packed so and the rest collapse as nested.

use std::ops::Range;

use bytemuck::{Pod, Zeroable};
#[cfg(test)]
use telperion_core::foliage::Element;

use super::BucketLevel;

mod forked;
mod twins;
use twins::Twins;

/// Screen-error band (pixels) over which a finer `ElementBucket` level morphs
/// continuously from its coarser neighbour (`lod_morph = 1.0` at `GEOMORPH_LO_PX`)
/// to its own unmorphed vertices (`lod_morph = 0.0` at `GEOMORPH_HI_PX`).
pub(crate) const GEOMORPH_LO_PX: f32 = 0.35;
pub(crate) const GEOMORPH_HI_PX: f32 = 0.70;

/// How large the finer shape and the coarser one that takes its place are
/// drawn, `t` of the way over: `handed_over` in `forest_foliage.wgsl`.
pub(crate) fn handed_over(t: f32) -> [f32; 2] {
    if t >= 1.0 - 1e-6 {
        return [0.0, 1.0];
    }
    let (sin, cos) = (t * std::f32::consts::FRAC_PI_2).sin_cos();
    [cos.sqrt(), sin.sqrt()]
}

/// One `(level, vertex)` collapse target uploaded for `forest_foliage.wgsl`
/// (`32` bytes, 16-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct MorphTarget {
    /// Where it goes. The fourth is one of a partner handed over whole, 1 or
    /// -1, and else a quarter of how far along the leaf's outline it goes.
    pub pos: [f32; 4],
    /// The fourth is how far across the outline it goes.
    pub nrm: [f32; 4],
}

/// Morph targets plus rewritten per-level index ranges (identical to the input
/// on nested levels; carrying both disjoint partners on disjoint level pairs).
pub(crate) struct MorphBundle {
    pub(crate) targets: Vec<MorphTarget>,
    pub(crate) levels: Vec<BucketLevel>,
    pub(crate) indices: Vec<u32>,
    /// Bit `l` is set iff level `l` uses a disjoint partner transition.
    pub(crate) disjoint_mask: u32,
}

/// Builds per-level morph targets and GPU index ranges from flattened
/// `positions` (`3 * V`), `normals` (`3 * V`), `coords` (`2 * V`, or empty),
/// optional `sections` (`Element::anatomy.sections`), `levels`, and `indices`.
pub(crate) fn build_morph_bundle(
    positions: &[f32],
    normals: &[f32],
    coords: &[f32],
    sections: &[Range<usize>],
    levels: &[BucketLevel],
    indices: &[u32],
) -> MorphBundle {
    let v_count = positions.len() / 3;
    if v_count == 0 || levels.is_empty() {
        return MorphBundle {
            targets: Vec::new(),
            levels: levels.to_vec(),
            indices: indices.to_vec(),
            disjoint_mask: 0,
        };
    }

    let mut targets = Vec::with_capacity(levels.len() * v_count);
    let mut out_levels = Vec::with_capacity(levels.len());
    let mut out_indices = Vec::with_capacity(indices.len());
    let mut disjoint_mask = 0u32;

    // Level 0 (coarsest): exact unmorphed identity.
    for v in 0..v_count {
        targets.push(target_of(positions, normals, v));
    }
    let l0_start = (levels[0].indices.start as usize).min(indices.len());
    let l0_end = (levels[0].indices.end as usize).min(indices.len());
    out_indices.extend_from_slice(&indices[l0_start..l0_end]);
    out_levels.push(BucketLevel {
        indices: 0..out_indices.len() as u32,
        deviation: levels[0].deviation,
    });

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

    let whole = levels.last().map_or(0..0, |l| {
        (l.indices.start as usize).min(indices.len())..(l.indices.end as usize).min(indices.len())
    });
    let whole = &indices[whole];
    let mut is_kept = vec![false; v_count];
    let mut kept_all = Vec::with_capacity(v_count);

    for l in 1..levels.len() {
        is_kept.fill(false);
        kept_all.clear();

        let prev = &levels[l - 1].indices;
        let p_start = (prev.start as usize).min(indices.len());
        let p_end = (prev.end as usize).min(indices.len());
        let cur = &levels[l].indices;
        let c_start = (cur.start as usize).min(indices.len());
        let c_end = (cur.end as usize).min(indices.len());
        let cur_slice = &indices[c_start..c_end];

        let prev_slice = &indices[p_start..p_end];
        // A leaf on corners of its own is nested by the ones they stand for.
        let coarse = Twins::of(positions, coords, prev_slice, whole);
        let fine = Twins::of(positions, coords, cur_slice, whole);
        for &idx in &coarse.indices {
            let vi = idx as usize;
            if vi < v_count && !is_kept[vi] {
                is_kept[vi] = true;
                kept_all.push(vi);
            }
        }

        let cur_has_kept = fine
            .indices
            .iter()
            .any(|&idx| (idx as usize) < v_count && is_kept[idx as usize]);

        let idx_start = out_indices.len() as u32;
        if !kept_all.is_empty() && !cur_slice.is_empty() && !cur_has_kept {
            // Disjoint vertex sets between `levels[l - 1]` and `levels[l]`
            // (e.g., coarse conifer envelope vs needle spray): include both
            // slices and shrink the one as the other grows (`handed_over`),
            // with exact discrete endpoints at lod_morph = 0 and lod_morph = 1.
            if l < 32 {
                disjoint_mask |= 1u32 << l;
            }
            out_indices.extend_from_slice(cur_slice);
            out_indices.extend_from_slice(prev_slice);
            out_levels.push(BucketLevel {
                indices: idx_start..out_indices.len() as u32,
                deviation: levels[l].deviation,
            });

            let mut level_targets: Vec<MorphTarget> = (0..v_count)
                .map(|v| target_of(positions, normals, v))
                .collect();
            for comp in connected_components(v_count, cur_slice) {
                let c = pivot(positions, coords, &comp);
                for &v in &comp {
                    let mut t = target_of(positions, normals, v);
                    t.pos = [c[0], c[1], c[2], -1.0];
                    level_targets[v] = t;
                }
            }
            for comp in connected_components(v_count, prev_slice) {
                let c = pivot(positions, coords, &comp);
                for &v in &comp {
                    let mut t = target_of(positions, normals, v);
                    t.pos = [c[0], c[1], c[2], 1.0];
                    level_targets[v] = t;
                }
            }
            targets.extend_from_slice(&level_targets);
            continue;
        }

        // Nested level transition: copy raw index range verbatim and build
        // exact section-coherent vertex collapse targets (`pos[3] = 0.0`).
        // Coarse components the fine level draws no vertex of come along as
        // disjoint partners of the fine ones it alone draws.
        out_indices.extend_from_slice(cur_slice);
        let mut in_cur = vec![false; v_count];
        for &idx in &fine.indices {
            if let Some(used) = in_cur.get_mut(idx as usize) {
                *used = true;
            }
        }
        let mut replaced = connected_components(v_count, &coarse.indices);
        replaced.retain(|comp| !comp.iter().any(|&v| in_cur[v]));
        let mut coarse_only = vec![false; v_count];
        for &v in replaced.iter().flatten() {
            coarse_only[v] = true;
        }
        let partners = prev_slice
            .chunks_exact(3)
            .zip(coarse.indices.chunks_exact(3));
        out_indices.extend(
            partners
                .filter(|(_, t)| coarse_only.get(t[0] as usize) == Some(&true))
                .flat_map(|(own, _)| own),
        );
        if !replaced.is_empty() && l < 32 {
            disjoint_mask |= 1u32 << l;
        }
        let mut partner = vec![None; v_count];
        for comp in &replaced {
            let c = pivot(positions, coords, comp);
            for &v in comp {
                partner[coarse.own(v)] = Some([c[0], c[1], c[2], 1.0]);
            }
        }
        out_levels.push(BucketLevel {
            indices: idx_start..out_indices.len() as u32,
            deviation: levels[l].deviation,
        });

        let mut map: Vec<usize> = (0..v_count).collect();
        let mut shrinks = vec![false; v_count];
        if !kept_all.is_empty() {
            let components = connected_components(v_count, &fine.indices);
            for comp in components {
                let comp_kept: Vec<usize> = comp.iter().copied().filter(|&v| is_kept[v]).collect();
                if comp_kept.is_empty() {
                    let c = component_centroid(positions, &comp);
                    if !replaced.is_empty() {
                        let c = pivot(positions, coords, &comp);
                        for &v in &comp {
                            partner[fine.own(v)] = Some([c[0], c[1], c[2], -1.0]);
                        }
                        continue;
                    }
                    let anchor = nearest_point(
                        positions,
                        &kept_all,
                        f64::from(c[0]),
                        f64::from(c[1]),
                        f64::from(c[2]),
                    );
                    for &v in &comp {
                        map[v] = anchor;
                        shrinks[v] = true;
                    }
                    continue;
                }

                if forked::collapse(positions, coords, &fine.indices, &comp, &is_kept, &mut map) {
                    continue;
                }

                let min_v = comp.iter().copied().min().unwrap_or(0);
                let shift = min_v.saturating_sub(base_sec_min);
                let has_blade_uv =
                    coords.len() < 2 * v_count || comp.iter().any(|&u| coords[u * 2].abs() > 1e-6);
                let fits_shifted = valid_base_sections
                    && has_blade_uv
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
                    collapse_component_exact_sections(
                        positions, &comp, &shifted, &is_kept, &mut map,
                    );
                } else {
                    collapse_component_inferred_sections(
                        positions,
                        normals,
                        coords,
                        &fine.indices,
                        &comp,
                        &is_kept,
                        &mut map,
                    );
                }
            }
        }
        for v in 0..v_count {
            let dst = map[fine.stands_for(v)];
            let mut t = target_of(positions, normals, coarse.own(dst));
            // Its place on the outline goes with it, or the leaf would be cut
            // out in the wrong place. One that shrinks to a point stays whole.
            if dst != v && !shrinks[fine.stands_for(v)] && coords.len() >= 2 * (v.max(dst) + 1) {
                t.pos[3] = 0.25 * (coords[2 * dst] - coords[2 * v]);
                t.nrm[3] = coords[2 * dst + 1] - coords[2 * v + 1];
            }
            if let Some(pos) = partner[v] {
                (t.pos, t.nrm[3]) = (pos, 0.0);
            }
            targets.push(t);
        }
    }

    MorphBundle {
        targets,
        levels: out_levels,
        indices: out_indices,
        disjoint_mask,
    }
}

/// The point a component handed over whole shrinks to and grows from: where a
/// sheet with several tips is attached, so it never leaves its petiole, and
/// the centroid of any other.
fn pivot(positions: &[f32], coords: &[f32], comp: &[usize]) -> [f32; 3] {
    match forked::rows(coords, positions.len() / 3, comp) {
        Some(rows) => component_centroid(positions, &rows[0]),
        None => component_centroid(positions, comp),
    }
}

fn component_centroid(positions: &[f32], comp: &[usize]) -> [f32; 3] {
    let mut cx = 0.0_f64;
    let mut cy = 0.0_f64;
    let mut cz = 0.0_f64;
    for &v in comp {
        cx += f64::from(positions[v * 3]);
        cy += f64::from(positions[v * 3 + 1]);
        cz += f64::from(positions[v * 3 + 2]);
    }
    let inv = 1.0 / comp.len().max(1) as f64;
    [(cx * inv) as f32, (cy * inv) as f32, (cz * inv) as f32]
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
            let dst = row.start + home_off[i].min(row.len() - 1);
            map[v] = if is_kept[dst] {
                dst
            } else {
                // Interior vertex dropped from a kept transverse section (e.g. a
                // 2-triangle blade quad keeping only the section's outer edges):
                // collapse onto the first kept vertex of the section so adjacent
                // fan triangles turn degenerate and surviving ones match the quad.
                row.clone().find(|&u| is_kept[u]).unwrap_or(dst)
            };
        }
    }
}

/// Section-coherent fallback for hand-built elements without `sections`.
fn collapse_component_inferred_sections(
    positions: &[f32],
    normals: &[f32],
    coords: &[f32],
    cur_slice: &[u32],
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
            // If `v` is a true degree-1 ear vertex (incident to exactly one
            // fine triangle whose opposite edge is kept, e.g. a pruned
            // connector cap ear), collapse `v` onto its nearest kept 1-ring
            // neighbor so that ear triangle turns degenerate at `lod_morph = 1.0`
            // regardless of 3D tilt. Interior blade midrib vertices have
            // `incident_tris >= 2` and stay on the transverse-section path.
            let mut ear_neighbors: Vec<usize> = Vec::new();
            let mut incident_tris = 0usize;
            let mut all_incident_kept = true;
            for tri in cur_slice.chunks_exact(3) {
                let (a, b, c) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                let others = if a == v {
                    Some((b, c))
                } else if b == v {
                    Some((a, c))
                } else if c == v {
                    Some((a, b))
                } else {
                    None
                };
                if let Some((o0, o1)) = others {
                    incident_tris += 1;
                    if incident_tris > 1 || !is_kept[o0] || !is_kept[o1] {
                        all_incident_kept = false;
                        break;
                    }
                    ear_neighbors.push(o0);
                    ear_neighbors.push(o1);
                }
            }
            if incident_tris == 1 && all_incident_kept && !ear_neighbors.is_empty() {
                ear_neighbors.sort_unstable();
                ear_neighbors.dedup();
                map[v] = nearest_in_section(positions, normals, &ear_neighbors, v);
            } else {
                map[v] =
                    nearest_in_section(positions, normals, &section_kept[target[comp_sec[i]]], v);
            }
        }
    }
}

/// Convenience builder directly from an `Element` (used by unit tests).
#[cfg(test)]
pub(crate) fn build_morph_bundle_for_element(
    element: &Element,
    levels: &[BucketLevel],
    indices: &[u32],
) -> MorphBundle {
    let positions = crate::foliage::positions(element);
    let normals = crate::foliage::normals(element);
    let coords = crate::foliage::places(&crate::foliage::coordinates(element));
    let sections = element.anatomy.as_ref().map_or(&[][..], |a| &a.sections);
    build_morph_bundle(&positions, &normals, &coords, sections, levels, indices)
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
    use super::super::foliage::ElementBucket;
    use super::*;
    use std::collections::HashSet;
    use telperion_core::{mesh, presets::Preset};

    fn eval_gpu_morph_pos(p: [f32; 3], mt: MorphTarget, t: f32) -> [f32; 3] {
        // WGSL mix is a*(1-s) + b*s. Subtracting before adding
        // loses a bit even at s=1 on shallow cupped leaves.
        let mix3 =
            |a: [f32; 3], b: [f32; 3], s: f32| std::array::from_fn(|i| a[i] * (1.0 - s) + b[i] * s);
        let mt_p = [mt.pos[0], mt.pos[1], mt.pos[2]];
        if mt.pos[3] > 0.5 {
            let s = handed_over(t)[1];
            mix3(mt_p, p, s)
        } else if mt.pos[3] < -0.5 {
            let s = handed_over(t)[0];
            mix3(mt_p, p, s)
        } else {
            mix3(p, mt_p, t)
        }
    }

    /// A leaf is cut out by where its corners lie on its outline: at the end of
    /// their way they lie where the coarser level's do, as both are uploaded. On
    /// a notched one the foot lies off nought, and what ends there with it.
    #[test]
    fn a_leaf_ends_its_change_with_the_outline_of_the_coarser_one() {
        let presets = [
            Preset::JapaneseMaple,
            Preset::OregonWhiteOak,
            Preset::EuropeanBeech,
            Preset::SilverBirch,
        ];
        let grown = [(0., 0.), (0.3, 0.), (0.1, 0.3)];
        let leaves = presets.into_iter().flat_map(|p| grown.map(|g| (p, g)));
        for (preset, (cordation, acumination)) in leaves {
            let mut family = preset.parameters();
            family.age = 10.0;
            family.element.cordation = cordation;
            family.element.acumination = acumination;
            let element = mesh::drawn(&family).unwrap().foliage.element;
            let bucket = ElementBucket::from_element(&element, false).unwrap();
            assert_eq!(bucket.disjoint_mask, 0, "{preset:?}");
            let (levels, count) = (&bucket.levels, element.positions.len());
            let staged = bucket.staging.as_ref().unwrap();
            let own = |v: usize| {
                (
                    [0, 1, 2].map(|k| staged.positions[3 * v + k]),
                    [0, 1].map(|k| staged.coords[crate::foliage::COORD_FLOATS * v + k]),
                )
            };
            let ended = |l: usize, v: usize| {
                let (t, on) = (staged.morph_targets[l * count + v], own(v).1);
                (
                    [t.pos[0], t.pos[1], t.pos[2]],
                    [on[0] + 4.0 * t.pos[3], on[1] + t.nrm[3]],
                )
            };
            let drawn = |l: usize, at: &dyn Fn(usize) -> ([f32; 3], [f32; 2])| {
                let range = &levels[l].indices;
                let drawn = &staged.indices[range.start as usize..range.end as usize];
                let all = drawn.chunks_exact(3);
                let corner = |&v: &u32| {
                    let (p, on) = at(v as usize);
                    (qpos(p), on.map(|c| (c * 10_000.0).round() as i32))
                };
                let kept = all.filter(|t| {
                    let [a, b, c] = [0, 1, 2].map(|k| at(t[k] as usize).0);
                    canonical_pos_tri(a, b, c).is_some()
                });
                kept.map(|t| {
                    let mut t: Vec<_> = t.iter().map(corner).collect();
                    t.sort_unstable();
                    t
                })
                .collect::<HashSet<_>>()
            };
            for l in 1..levels.len() {
                let (last, coarse) = (drawn(l, &|v| ended(l, v)), drawn(l - 1, &own));
                assert_eq!(
                    last, coarse,
                    "{preset:?} {cordation} {acumination}, level {l}"
                );
            }
        }
    }

    fn qpos(p: [f32; 3]) -> [i32; 3] {
        [
            (p[0] * 100_000.0).round() as i32,
            (p[1] * 100_000.0).round() as i32,
            (p[2] * 100_000.0).round() as i32,
        ]
    }

    fn tri_area(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cx = ab[1] * ac[2] - ab[2] * ac[1];
        let cy = ab[2] * ac[0] - ab[0] * ac[2];
        let cz = ab[0] * ac[1] - ab[1] * ac[0];
        0.5 * (cx * cx + cy * cy + cz * cz).sqrt()
    }

    fn canonical_pos_tri(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> Option<[[i32; 3]; 3]> {
        if tri_area(a, b, c) <= 1e-10 {
            return None;
        }
        let mut s = [qpos(a), qpos(b), qpos(c)];
        s.sort_unstable();
        if s[0] == s[1] || s[1] == s[2] {
            return None;
        }
        Some(s)
    }

    fn raw_tri_set(positions: &[f32], indices: &[u32]) -> HashSet<[[i32; 3]; 3]> {
        indices
            .chunks_exact(3)
            .filter_map(|t| {
                let p = |idx: u32| {
                    let i = idx as usize * 3;
                    [positions[i], positions[i + 1], positions[i + 2]]
                };
                canonical_pos_tri(p(t[0]), p(t[1]), p(t[2]))
            })
            .collect()
    }

    fn tri_set_area(set: &HashSet<[[i32; 3]; 3]>) -> f32 {
        let at = |p: [i32; 3]| p.map(|k| k as f32 / 100_000.0);
        set.iter()
            .map(|&[a, b, c]| tri_area(at(a), at(b), at(c)))
            .sum()
    }

    fn morphed_tri_set_and_area(
        positions: &[f32],
        indices: &[u32],
        targets: &[MorphTarget],
        level_offset: usize,
        t: f32,
    ) -> (HashSet<[[i32; 3]; 3]>, f32) {
        let mut set = HashSet::new();
        let mut area = 0.0_f32;
        for tri in indices.chunks_exact(3) {
            let p = |idx: u32| {
                let v = idx as usize;
                let base = [positions[v * 3], positions[v * 3 + 1], positions[v * 3 + 2]];
                eval_gpu_morph_pos(base, targets[level_offset + v], t)
            };
            let (a, b, c) = (p(tri[0]), p(tri[1]), p(tri[2]));
            let ta = tri_area(a, b, c);
            if let Some(key) = canonical_pos_tri(a, b, c) {
                set.insert(key);
                area += ta;
            }
        }
        (set, area)
    }

    #[test]
    fn geomorph_endpoints_match_discrete_levels_and_triangles_across_all_presets() {
        let presets = [
            Preset::Ordinary,
            Preset::OregonWhiteOak,
            Preset::NorwaySpruce,
            Preset::ScotsPine,
            Preset::JapaneseMaple,
            Preset::EuropeanBeech,
            Preset::SilverBirch,
            Preset::WeepingWillow,
            Preset::YoshinoCherry,
            Preset::DatePalm,
            Preset::Telperion,
            Preset::Laurelin,
        ];
        let mut saw_disjoint_spruce = false;
        for preset in presets {
            let mut family = preset.parameters();
            family.age = 10.0;
            let built = mesh::drawn(&family).expect("preset built");
            let element = &built.foliage.element;
            assert!(!element.levels.is_empty(), "{preset:?} missing levels");
            let raw_levels: Vec<BucketLevel> = element
                .levels
                .iter()
                .map(|l| BucketLevel {
                    indices: l.indices.clone(),
                    deviation: l.deviation as f32,
                })
                .collect();
            let raw_indices = &element.level_indices;
            let positions = crate::foliage::positions(element);
            let normals = crate::foliage::normals(element);
            let v_count = element.positions.len();
            let bundle = build_morph_bundle_for_element(element, &raw_levels, raw_indices);
            assert_eq!(bundle.targets.len(), raw_levels.len() * v_count);
            assert_eq!(bundle.levels.len(), raw_levels.len());

            for (i, t) in bundle.targets.iter().enumerate() {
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
                let t = bundle.targets[v];
                assert_eq!(&t.pos[..3], &positions[v * 3..v * 3 + 3]);
                assert_eq!(&t.nrm[..3], &normals[v * 3..v * 3 + 3]);
            }

            // For EVERY l >= 1 across all presets (nested AND disjoint, including
            // NorwaySpruce's far envelope <-> mid needles <-> coarse needles):
            // - At lod_morph = 0.0: surviving triangles equal raw levels[l] identically.
            // - At lod_morph = 1.0: surviving triangles equal raw levels[l - 1] identically.
            // - At lod_morph = 0.5: total area stays strictly positive (zero hole/blink).
            for l in 1..raw_levels.len() {
                let prev_r = &raw_levels[l - 1].indices;
                let cur_r = &raw_levels[l].indices;
                let out_r = &bundle.levels[l].indices;
                let prev_tris = raw_tri_set(
                    &positions,
                    &raw_indices[prev_r.start as usize..prev_r.end as usize],
                );
                let cur_tris = raw_tri_set(
                    &positions,
                    &raw_indices[cur_r.start as usize..cur_r.end as usize],
                );
                let out_slice = &bundle.indices[out_r.start as usize..out_r.end as usize];

                let (tris_t0, area_t0) = morphed_tri_set_and_area(
                    &positions,
                    out_slice,
                    &bundle.targets,
                    l * v_count,
                    0.0,
                );
                let (tris_t1, area_t1) = morphed_tri_set_and_area(
                    &positions,
                    out_slice,
                    &bundle.targets,
                    l * v_count,
                    1.0,
                );
                let (_tris_mid, area_mid) = morphed_tri_set_and_area(
                    &positions,
                    out_slice,
                    &bundle.targets,
                    l * v_count,
                    0.5,
                );

                assert_eq!(
                    tris_t0, cur_tris,
                    "{preset:?} L{l} at lod_morph=0.0 diverged from discrete fine mesh"
                );
                assert_eq!(
                    tris_t1,
                    prev_tris,
                    "{preset:?} L{l} at lod_morph=1.0 diverged from discrete coarse mesh L{}",
                    l - 1
                );
                assert!(
                    area_mid > 0.25 * area_t0.min(area_t1),
                    "{preset:?} L{l} dipped at midpoint t=0.5 (area_mid={area_mid}, t0={area_t0}, t1={area_t1})"
                );
                if preset == Preset::NorwaySpruce && (bundle.disjoint_mask & (1u32 << l)) != 0 {
                    saw_disjoint_spruce = true;
                    // Half way over each shape keeps cos(45 degrees) of its
                    // area, so the two cover what one does.
                    let expected_mid = std::f32::consts::FRAC_1_SQRT_2 * (area_t0 + area_t1);
                    assert!(
                        (area_mid - expected_mid).abs() <= 1e-4 * expected_mid.max(1e-6),
                        "spruce disjoint L{l} midpoint area drifted: {area_mid} vs {expected_mid}"
                    );
                }
            }
        }
        assert!(
            saw_disjoint_spruce,
            "NorwaySpruce must exercise disjoint envelope/needle partner transitions"
        );
    }

    /// A joined fan leaf, a rosette's own and a shoot's with its petiole: every
    /// level hands over to the next with no finger folded back to its fork.
    #[test]
    fn a_joined_leaf_morphs_onto_each_coarser_level() {
        for (preset, cross, spread) in [
            (Preset::DatePalm, 2, 1.0),
            (Preset::DatePalm, 6, 1.0),
            (Preset::DatePalm, 2, 0.7),
            (Preset::DatePalm, 2, 0.3),
            (Preset::Ordinary, 2, 1.0),
        ] {
            let mut family = preset.parameters();
            family.age = 10.0;
            let c = &mut family.canopy;
            (c.leaflet_count, c.leaflet_join, c.acanthophylls) = (28.0, 0.5, 0.0);
            (c.leaflet_fan_spread, c.leaflet_fan_arc) = (spread, 220.0);
            c.rachis_length = c.rachis_length.max(0.05);
            (family.element.width, family.element.cup) = (0.1 * family.element.length, 0.36);
            family.element.axial_segments = 13;
            family.element.cross_segments = cross;
            let element = mesh::drawn(&family).unwrap().foliage.element;
            let raw: Vec<_> = element
                .levels
                .iter()
                .map(|l| BucketLevel {
                    indices: l.indices.clone(),
                    deviation: l.deviation as f32,
                })
                .collect();
            assert!(raw.len() >= 3, "{preset:?}: {} levels", raw.len());
            let bundle = build_morph_bundle_for_element(&element, &raw, &element.level_indices);
            assert_ne!(
                bundle.disjoint_mask, 0,
                "{preset:?} hands no level over whole"
            );
            let positions = crate::foliage::positions(&element);
            let count = element.positions.len();
            // The petiole's own collapse is every compound leaf's, not judged
            // here. Its corners all have the base's coordinates.
            let blade = |v: u32| element.coords[2 * v as usize..][..2] != [0.0; 2];
            let slice = |all: &[u32], l: &BucketLevel| {
                let own = &all[l.indices.start as usize..l.indices.end as usize];
                let sheet = |t: &&[u32]| t.iter().any(|&v| blade(v));
                own.chunks_exact(3)
                    .filter(sheet)
                    .flatten()
                    .copied()
                    .collect::<Vec<_>>()
            };
            for l in 1..raw.len() {
                let what = format!("{preset:?}, {cross} across, spread {spread}, level {l}");
                let out = slice(&bundle.indices, &bundle.levels[l]);
                let at = |t: f32| {
                    morphed_tri_set_and_area(&positions, &out, &bundle.targets, l * count, t)
                };
                let level =
                    |k: usize| raw_tri_set(&positions, &slice(&element.level_indices, &raw[k]));
                assert_eq!(at(0.0).0, level(l), "{what} at 0");
                // Along a costa two segments part from bases of their own and
                // their seam folds back to one of them, a base's spacing off.
                let (last, coarse) = (at(1.0), level(l - 1));
                if spread == 1.0 {
                    assert_eq!(last.0, coarse, "{what} at 1");
                } else {
                    let own = tri_set_area(&coarse);
                    let more = last.1 / own - 1.0;
                    println!("{what}: {more:.4} more area at 1");
                    assert!(more.abs() < 0.02, "{what}: {} {own}", last.1);
                }
                // Half way over, both sheets still stand on the petiole, and
                // the bases along a costa about a pixel from where they were
                // at the distance the hand-over is seen from.
                let pixels = 0.5 * (GEOMORPH_LO_PX + GEOMORPH_HI_PX) / raw[l - 1].deviation;
                let base = |v: &&u32| element.coords[2 * **v as usize] == 0.0;
                let moved = out.iter().filter(base).map(|&v| {
                    let v = v as usize;
                    let own = [0, 1, 2].map(|k| positions[3 * v + k]);
                    let half = eval_gpu_morph_pos(own, bundle.targets[l * count + v], 0.5);
                    let apart = (0..3).map(|k| (half[k] - own[k]).powi(2));
                    apart.sum::<f32>().sqrt() * pixels
                });
                let moved = moved.fold(0.0, f32::max);
                println!("{what}: a base moves {moved:.3} pixels");
                let most = if spread == 1.0 { 1e-4 } else { 1.25 };
                assert!(moved < most, "{what}: a base moves {moved} pixels");
                let (from, half, to) = (at(0.0).1, at(0.5).1, at(1.0).1);
                assert!(half > 0.85 * from.min(to), "{what}: {from} {half} {to}");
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

        let expected = raw_tri_set(&positions, &level0);
        for sections in [&[0..2, 2..4, 4..6][..], &[][..]] {
            let bundle =
                build_morph_bundle(&positions, &normals, &coords, sections, &levels, &indices);
            let v_count = 6;
            assert_eq!(bundle.disjoint_mask, 0);
            assert_eq!(&bundle.targets[v_count + 2].pos[..3], &positions[0..3]);
            assert_eq!(&bundle.targets[v_count + 3].pos[..3], &positions[3..6]);
            let r1 = &bundle.levels[1].indices;
            let (collapsed, _) = morphed_tri_set_and_area(
                &positions,
                &bundle.indices[r1.start as usize..r1.end as usize],
                &bundle.targets,
                v_count,
                1.0,
            );
            assert_eq!(
                collapsed, expected,
                "collapsed twisted strip must match discrete coarse diagonal exactly"
            );
        }
    }
}
