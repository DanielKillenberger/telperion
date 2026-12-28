//! The wood buffers of an engine's mesh on either side of a cut. No vertex
//! moves: each keeps all it had, and where the cut goes through a triangle new
//! ones stand on its sides, between two of the old.

use crate::relief::OwnedWoodBuffers;
use std::collections::HashMap;
use telperion_core::{
    math::Vec3,
    surface::{BarkEdge, Between, Curve, CutEnd, Parted},
};

/// No vertex of the new mesh yet.
const NONE: u32 = u32::MAX;

/// One side's buffers in the making.
struct Side<'a> {
    from: &'a OwnedWoodBuffers,
    out: OwnedWoodBuffers,
    /// Where each old vertex went.
    at: Vec<u32>,
    /// The vertices between two old ones.
    between: HashMap<[u32; 2], u32>,
}

/// The values of one vertex, `N` to each, mixed from two.
fn mixed<const N: usize>(from: &[f32], p: &Between<u32>) -> [f32; N] {
    let [a, b] = [p.from, p.to].map(|v| &from[N * v as usize..][..N]);
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * p.share)
}

/// The same made a unit vector.
fn turned(from: &[f32], stride: usize, p: &Between<u32>) -> [f32; 3] {
    let [a, b] = [p.from, p.to].map(|v| &from[stride * v as usize..][..3]);
    let v: [f32; 3] = std::array::from_fn(|c| a[c] + (b[c] - a[c]) * p.share);
    let length = v.iter().map(|c| c * c).sum::<f32>().sqrt();
    if length > 1e-6 {
        v.map(|c| c / length)
    } else {
        [a[0], a[1], a[2]]
    }
}

impl<'a> Side<'a> {
    fn of(from: &'a OwnedWoodBuffers) -> Self {
        Self {
            from,
            out: OwnedWoodBuffers::default(),
            at: vec![NONE; from.positions.len() / 3],
            between: HashMap::new(),
        }
    }

    fn old(&mut self, v: u32) {
        if self.at[v as usize] == NONE {
            self.at[v as usize] = (self.out.positions.len() / 3) as u32;
            self.copy(v as usize);
        }
        self.out.indices.push(self.at[v as usize]);
    }

    fn copy(&mut self, v: usize) {
        fn row<const N: usize>(from: &[f32], v: usize, out: &mut Vec<f32>) {
            out.extend_from_slice(&from[N * v..][..N]);
        }
        let (from, out) = (self.from, &mut self.out);
        row::<3>(&from.positions, v, &mut out.positions);
        row::<3>(&from.normals, v, &mut out.normals);
        row::<4>(&from.tangents, v, &mut out.tangents);
        row::<2>(&from.uvs, v, &mut out.uvs);
        row::<4>(&from.colors, v, &mut out.colors);
        out.limb_ids.push(from.limb_ids[v]);
        out.bark_maturation.push(from.bark_maturation[v]);
        out.radii.push(from.radii[v]);
        out.sky_visibility.push(from.sky_visibility[v]);
        row::<4>(&from.parent_contacts, v, &mut out.parent_contacts);
        out.relief_shares.push(from.relief_shares[v]);
    }

    fn point(&mut self, p: &Between<u32>) {
        if p.from == p.to {
            return self.old(p.from);
        }
        // Two triangles share the side, and each goes along it its own way.
        let key = [p.from.min(p.to), p.from.max(p.to)];
        if let Some(&v) = self.between.get(&key) {
            return self.out.indices.push(v);
        }
        let v = (self.out.positions.len() / 3) as u32;
        self.between.insert(key, v);
        let (from, out) = (self.from, &mut self.out);
        let one = |from: &[f32]| mixed::<1>(from, p)[0];
        out.positions.extend(mixed::<3>(&from.positions, p));
        out.normals.extend(turned(&from.normals, 3, p));
        out.tangents.extend(turned(&from.tangents, 4, p));
        out.tangents.push(from.tangents[4 * p.from as usize + 3]);
        out.uvs.extend(mixed::<2>(&from.uvs, p));
        out.colors.extend(mixed::<4>(&from.colors, p));
        out.limb_ids.push(from.limb_ids[p.from as usize]);
        out.bark_maturation.push(one(&from.bark_maturation));
        out.radii.push(one(&from.radii));
        out.sky_visibility.push(one(&from.sky_visibility));
        out.parent_contacts
            .extend(mixed::<4>(&from.parent_contacts, p));
        out.relief_shares.push(one(&from.relief_shares));
        out.indices.push(v);
    }

    fn add(&mut self, run: u32, whole: &[u32], divided: &[Between<u32>]) {
        if whole.is_empty() && divided.is_empty() {
            return;
        }
        self.out.runs.push([run, self.out.indices.len() as u32]);
        whole.iter().for_each(|&v| self.old(v));
        divided.iter().for_each(|p| self.point(p));
    }
}

/// Moves the last ring of each limb of `curve` that `ends` ended, in wood built
/// of a tree cut before, on past the plane it was cut at: such a limb is built
/// up to a flat end near there, and `part` then ends it where the tool went.
pub(crate) fn reach(wood: &mut OwnedWoodBuffers, curve: &Curve, ends: &[CutEnd], rise: f32) {
    /// Farther than a coordinate of a tall tree's bark is rounded.
    const LAST: f64 = 1e-4;
    let stops = wood.runs.iter().skip(1).map(|run| run[1] as usize);
    let stops = stops.chain([wood.indices.len()]).collect::<Vec<_>>();
    let mut moved = vec![false; wood.radii.len()];
    for (&[run, first], stop) in wood.runs.iter().zip(stops) {
        let Ok(k) = ends.binary_search_by_key(&run, |end| end.run) else {
            continue;
        };
        let last = curve.run_points(&curve.runs[run as usize]).last();
        let along = last.map_or(f64::INFINITY, |p| p.along) - LAST;
        let on = ends[k].saw.axis * ends[k].near();
        for &v in &wood.indices[first as usize..stop] {
            let v = v as usize;
            if moved[v] || f64::from(wood.uvs[2 * v] - rise) < along {
                continue;
            }
            moved[v] = true;
            for (at, on) in wood.positions[3 * v..].iter_mut().zip([on.x, on.y, on.z]) {
                *at += on as f32;
            }
            wood.uvs[2 * v] += ends[k].near() as f32;
        }
    }
}

/// `wood` on either side of a cut, what stays and what falls, and where the
/// bark ends at each of its `ends`, with its colour there. `kept` says how far
/// each limb stands, and `rise` is what the bark's first coordinate has over
/// the metres along the wood.
pub(crate) fn part(
    wood: &OwnedWoodBuffers,
    kept: &[f64],
    cut: &[CutEnd],
    rise: f32,
) -> ([OwnedWoodBuffers; 2], Vec<(BarkEdge, [f32; 4])>) {
    let place = |v: u32| {
        let p = &wood.positions[3 * v as usize..][..3];
        Vec3::new(p[0].into(), p[1].into(), p[2].into())
    };
    let vertex = |v: u32| (place(v), f64::from(wood.uvs[2 * v as usize] - rise));
    let mut sides = [Side::of(wood), Side::of(wood)];
    let mut edges = vec![(BarkEdge::default(), [0.0; 4]); cut.len()];
    let ends = wood.runs.iter().skip(1).map(|run| run[1] as usize);
    let ends = ends.chain([wood.indices.len()]);
    for (&[run, first], end) in wood.runs.iter().zip(ends) {
        let indices = &wood.indices[first as usize..end];
        let Ok(k) = cut.binary_search_by_key(&run, |end| end.run) else {
            let falls = kept[run as usize] == f64::NEG_INFINITY;
            sides[usize::from(falls)].add(run, indices, &[]);
            continue;
        };
        let mut parted = Parted::default();
        cut[k].part(indices, vertex, &mut parted, &mut edges[k].0);
        if let Some(p) = parted.divided[0].first() {
            edges[k].1 = mixed(&wood.colors, p);
        }
        for (s, side) in sides.iter_mut().enumerate() {
            side.add(run, &parted.indices[s], &parted.divided[s]);
        }
    }
    (sides.map(|side| side.out), edges)
}
