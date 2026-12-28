//! The collapse of one sheet with several tips: a leaf whose segments stay
//! joined part of the way (`leafletJoin`).
//!
//! Its segments lie beside and over one another, so the nearest kept vertex
//! may belong to a neighbour. A dropped vertex therefore keeps its own place
//! across the blade, and of the kept vertices that share it takes the one the
//! fewest edges away. Segments of unlike width write that place a little
//! differently each, so it is shared by degree (`BESIDE`).
use std::collections::BTreeMap;

/// How far two places across may differ and be one, in ten thousandths of the
/// widest: less than from a segment's rib to its margin.
const BESIDE: i64 = 3_000;

/// Axial coordinate, quantised as a section's key.
fn along(coords: &[f32], v: usize) -> i64 {
    (f64::from(coords[2 * v]) * 100_000.0).round() as i64
}

/// The component's sections from base to tip where it ends in several tips,
/// None for any other.
pub(super) fn rows(coords: &[f32], count: usize, comp: &[usize]) -> Option<Vec<Vec<usize>>> {
    if coords.len() < 2 * count {
        return None;
    }
    let mut sections: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for &v in comp {
        sections.entry(along(coords, v)).or_default().push(v);
    }
    let rows: Vec<Vec<usize>> = sections.into_values().collect();
    let tips = rows.last()?;
    let several = tips.len() > 1 && tips.iter().all(|&v| coords[2 * v + 1] == 0.0);
    (rows.len() > 2 && several).then_some(rows)
}

/// Maps every dropped vertex of `comp` onto a kept one where the component
/// ends in several tips. False, and `map` untouched, for any other.
pub(super) fn collapse(
    positions: &[f32],
    coords: &[f32],
    triangles: &[u32],
    comp: &[usize],
    is_kept: &[bool],
    map: &mut [usize],
) -> bool {
    let count = positions.len() / 3;
    let Some(rows) = rows(coords, count, comp) else {
        return false;
    };
    let kept: Vec<usize> = (0..rows.len())
        .filter(|&r| rows[r].iter().any(|&v| is_kept[v]))
        .collect();
    let edges = edges(count, triangles);
    let mut hops = vec![u32::MAX; count];
    // A place across is a share of the widest its section draws: a seam is
    // written nearer the rib than a free margin.
    let widest: Vec<f32> = rows
        .iter()
        .map(|r| r.iter().fold(0.0, |w, &v| coords[2 * v + 1].abs().max(w)))
        .collect();
    let across = |r: usize, v: usize| match widest[r] > 0.0 {
        true => (coords[2 * v + 1] / widest[r] * 10_000.0).round() as i64,
        false => 0,
    };
    for (r, row) in rows.iter().enumerate() {
        let Some(&to) = kept.iter().min_by_key(|k| (k.abs_diff(r), **k)) else {
            return false;
        };
        let onto: Vec<usize> = rows[to].iter().copied().filter(|&u| is_kept[u]).collect();
        for &v in row.iter().filter(|&&v| !is_kept[v]) {
            let own = across(r, v);
            let place = |u: usize| ((across(to, u) - own).abs(), across(to, u).abs());
            let best = onto.iter().map(|&u| place(u)).min().unwrap_or_default();
            let shares = |&u: &usize| place(u) == best || place(u).0 < BESIDE;
            let same: Vec<_> = onto.iter().copied().filter(shares).collect();
            map[v] = nearest(positions, &edges, &mut hops, v, &same);
        }
    }
    true
}

/// The vertices each one shares a triangle with.
fn edges(count: usize, triangles: &[u32]) -> Vec<Vec<u32>> {
    let mut edges = vec![Vec::new(); count];
    for t in triangles.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            edges[a as usize].push(b);
            edges[b as usize].push(a);
        }
    }
    edges
}

/// Of `among`, the vertex the fewest edges from `v`, the nearest of several.
/// `hops` is scratch, `u32::MAX` everywhere on entry and on return.
fn nearest(
    positions: &[f32],
    edges: &[Vec<u32>],
    hops: &mut [u32],
    v: usize,
    among: &[usize],
) -> usize {
    let mut seen = vec![v];
    hops[v] = 0;
    let (mut next, mut reach) = (0, u32::MAX);
    while next < seen.len() && hops[seen[next]] < reach {
        let at = seen[next];
        next += 1;
        for &u in &edges[at] {
            let u = u as usize;
            if hops[u] == u32::MAX {
                hops[u] = hops[at] + 1;
                seen.push(u);
                if among.contains(&u) {
                    reach = reach.min(hops[u]);
                }
            }
        }
    }
    let apart = |u: usize| -> f32 {
        let each = (0..3).map(|k| positions[3 * u + k] - positions[3 * v + k]);
        each.map(|d| d * d).sum()
    };
    let nearer = |a: &&usize, b: &&usize| {
        let far = apart(**a).total_cmp(&apart(**b));
        hops[**a].cmp(&hops[**b]).then(far)
    };
    let best = among.iter().min_by(nearer).copied().unwrap_or(v);
    for u in seen {
        hops[u] = u32::MAX;
    }
    best
}

#[cfg(test)]
mod tests {
    use telperion_core::{math::Vec3, mesh, presets::Preset};

    use super::super::{build_morph_bundle_for_element, BucketLevel};

    /// The small blades of a leaflet that divides twice are of unlike width. In
    /// every step between them a corner stays by its own blade, and none of the
    /// leaflet is handed over whole.
    #[test]
    fn a_step_moves_no_corner_onto_another_blade() {
        let mut family = Preset::DatePalm.parameters();
        family.age = 3.;
        (family.element.length, family.element.width) = (1.5, 0.26);
        (family.element.axial_segments, family.element.cross_segments) = (13, 2);
        family.canopy.acanthophylls = 0.;
        family.canopy.frond_establishment = 0.;
        family.canopy.pinna_continuation = 2.;
        family.canopy.leaflet_join = 0.1;
        let element = mesh::drawn(&family).unwrap().foliage.element;
        assert!(element.anatomy.as_ref().unwrap().blades > 20.);
        let levels: Vec<_> = (element.levels.iter())
            .map(|l| BucketLevel {
                indices: l.indices.clone(),
                deviation: l.deviation as f32,
            })
            .collect();
        let bundle = build_morph_bundle_for_element(&element, &levels, &element.level_indices);
        let count = element.positions.len();
        let steps = levels.len() - 3..levels.len();
        let length = element.positions.iter().fold(0., |l: f64, p| p.y.max(l));
        for l in steps {
            assert_eq!(bundle.disjoint_mask >> l & 1, 0, "level {l} is handed over");
            let range = &levels[l].indices;
            let drawn = &element.level_indices[range.start as usize..range.end as usize];
            // The axis has corners at the surface's origin, which go along it.
            let blades = drawn.iter().map(|&v| v as usize);
            for v in blades.filter(|&v| element.coords[2 * v] > 0.) {
                let to = bundle.targets[l * count + v].pos;
                let to = Vec3::new(to[0].into(), to[1].into(), to[2].into());
                let far = element.positions[v].distance(to);
                assert!(far < 0.05 * length, "level {l}: corner {v} goes {far} m");
            }
        }
    }
}
