//! Wood with more points where a cut goes through it. A ring of bark has sides
//! up to a hand wide, and a tool's marks are millimetres: undivided, the bark's
//! end would go straight from corner to corner past all of them.
use crate::relief::OwnedWoodBuffers;
use std::{cell::Cell, collections::HashMap};
use telperion_core::{
    math::Vec3,
    surface::{Between, CutEnd},
};

pub(super) struct Finer<'a> {
    wood: &'a OwnedWoodBuffers,
    /// The new points, numbered on from the old.
    more: OwnedWoodBuffers,
    /// What the bark's first coordinate has over the metres along the wood.
    rise: f32,
}

/// One vertex.
pub(super) struct Point {
    position: [f32; 3],
    normal: [f32; 3],
    tangent: [f32; 3],
    hand: f32,
    uv: [f32; 2],
    color: [f32; 4],
    limb: u32,
    maturation: [f32; 1],
    radius: [f32; 1],
    sky: [f32; 1],
    contact: [f32; 4],
    relief: [f32; 1],
}

impl Point {
    pub fn add(self, out: &mut OwnedWoodBuffers) {
        out.positions.extend(self.position);
        out.normals.extend(self.normal);
        out.tangents.extend(self.tangent);
        out.tangents.push(self.hand);
        out.uvs.extend(self.uv);
        out.colors.extend(self.color);
        out.limb_ids.push(self.limb);
        out.bark_maturation.extend(self.maturation);
        out.radii.extend(self.radius);
        out.sky_visibility.extend(self.sky);
        out.parent_contacts.extend(self.contact);
        out.relief_shares.extend(self.relief);
    }
}

impl<'a> Finer<'a> {
    pub fn of(wood: &'a OwnedWoodBuffers, rise: f32) -> Self {
        Self {
            wood,
            more: OwnedWoodBuffers::default(),
            rise,
        }
    }

    pub fn len(&self) -> usize {
        self.wood.radii.len() + self.more.radii.len()
    }

    /// The values of one vertex, `N` to each.
    fn row<const N: usize>(&self, of: impl Fn(&OwnedWoodBuffers) -> &[f32], v: u32) -> [f32; N] {
        let (old, v) = (self.wood.radii.len(), v as usize);
        let row = if v < old {
            &of(self.wood)[N * v..]
        } else {
            &of(&self.more)[N * (v - old)..]
        };
        std::array::from_fn(|c| row[c])
    }

    /// The same, mixed from two.
    pub fn mixed<const N: usize>(
        &self,
        of: impl Fn(&OwnedWoodBuffers) -> &[f32],
        p: &Between<u32>,
    ) -> [f32; N] {
        let a: [f32; N] = self.row(&of, p.from);
        if p.from == p.to {
            return a;
        }
        let b: [f32; N] = self.row(&of, p.to);
        std::array::from_fn(|c| a[c] + (b[c] - a[c]) * p.share)
    }

    /// Where a vertex is, and how many metres along the wood.
    pub fn vertex(&self, v: u32) -> (Vec3, f64) {
        let [x, y, z] = self.row(|w| &w.positions, v).map(f64::from);
        let [along, _] = self.row(|w| &w.uvs, v);
        (Vec3::new(x, y, z), f64::from(along - self.rise))
    }

    /// All that the vertex at `p` has.
    pub fn point(&self, p: &Between<u32>) -> Point {
        // Made a unit vector again, unless it is an old one.
        let turned = |v: [f32; 3], from: [f32; 3]| {
            let length = v.iter().map(|c| c * c).sum::<f32>().sqrt();
            match length > 1e-6 {
                _ if p.from == p.to => v,
                true => v.map(|c| c / length),
                false => from,
            }
        };
        let [x, y, z, _] = self.mixed(|w| &w.tangents, p);
        let [a, b, c, hand] = self.row(|w| &w.tangents, p.from);
        let normal = self.row(|w| &w.normals, p.from);
        let (old, from) = (self.wood.limb_ids.len(), p.from as usize);
        let limb = self.wood.limb_ids.get(from);
        Point {
            position: self.mixed(|w| &w.positions, p),
            normal: turned(self.mixed(|w| &w.normals, p), normal),
            tangent: turned([x, y, z], [a, b, c]),
            hand,
            uv: self.mixed(|w| &w.uvs, p),
            color: self.mixed(|w| &w.colors, p),
            limb: *limb.unwrap_or_else(|| &self.more.limb_ids[from - old]),
            maturation: self.mixed(|w| &w.bark_maturation, p),
            radius: self.mixed(|w| &w.radii, p),
            sky: self.mixed(|w| &w.sky_visibility, p),
            contact: self.mixed(|w| &w.parent_contacts, p),
            relief: self.mixed(|w| &w.relief_shares, p),
        }
    }

    /// The triangles `indices` of a limb that `end` ends, divided until those
    /// the cut goes through have sides no longer than `apart`. Whether a side
    /// is halved is asked of the side alone, so two triangles agree on it. It
    /// is asked as often as the longest needs: where a mark is steeper than
    /// `STEEP` slivers would be halved for ever.
    pub fn divided(&mut self, indices: &[u32], end: &CutEnd, apart: f64) -> Vec<u32> {
        /// So many times as fast as they go along do a tool's marks rise.
        const STEEP: f64 = 2.0;
        let near = end.near();
        let mut known: HashMap<u32, (Vec3, f64)> = HashMap::new();
        let mut halves: HashMap<[u32; 2], Option<u32>> = HashMap::new();
        let longest = Cell::new(apart);
        let mut half = |a: u32, b: u32| {
            let key = [a.min(b), a.max(b)];
            if let Some(&half) = halves.get(&key) {
                return half;
            }
            let [p, q] = key.map(|v| {
                *known.entry(v).or_insert_with(|| {
                    let (at, along) = self.vertex(v);
                    (at, end.beyond(at, along, near))
                })
            });
            let long = p.0.distance(q.0);
            let through = (p.1 > 0.0) != (q.1 > 0.0);
            let close = through || p.1.abs().min(q.1.abs()) < STEEP * long;
            let half = (long > apart && close).then(|| {
                longest.set(longest.get().max(long));
                let v = self.len() as u32;
                let middle = Between {
                    from: key[0],
                    to: key[1],
                    share: 0.5,
                };
                self.point(&middle).add(&mut self.more);
                v
            });
            halves.insert(key, half);
            half
        };
        let mut whole = indices.to_vec();
        for pass in 1.. {
            let finer = halved(&whole, &mut half);
            let done = finer.len() == whole.len();
            whole = finer;
            if done || f64::from(pass) >= (longest.get() / apart).log2() {
                break;
            }
        }
        whole
    }
}

/// `indices` with each side halved that `half` names a middle for.
fn halved(indices: &[u32], half: &mut impl FnMut(u32, u32) -> Option<u32>) -> Vec<u32> {
    let mut out = Vec::with_capacity(indices.len());
    for corners in indices.as_chunks::<3>().0 {
        let half = [0, 1, 2].map(|k| half(corners[k], corners[(k + 1) % 3]));
        // From a side that is halved, after one that is not.
        let first = (0..3).find(|&k| half[k].is_some() && half[(k + 2) % 3].is_none());
        let k = first.unwrap_or(0);
        let [a, b, c] = [0, 1, 2].map(|i| corners[(k + i) % 3]);
        match [0, 1, 2].map(|i| half[(k + i) % 3]) {
            [Some(d), Some(e), Some(f)] => {
                out.extend([a, d, f, d, b, e, f, e, c, d, e, f]);
            }
            [Some(d), Some(e), None] => out.extend([a, d, c, d, b, e, d, e, c]),
            [Some(d), ..] => out.extend([a, d, c, d, b, c]),
            _ => out.extend(corners),
        }
    }
    out
}
