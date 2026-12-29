//! The mesh a piece is made of: an element at its coarsest, in parts.
use crate::{
    foliage::{Element, Level},
    math::{sort_by, Vec3},
};

/// One level of an element with only the vertices it draws, part after part
/// and the largest first. Parts share no vertex: a shoot's are its blades.
/// A flower's petals come before its fruit's skin and scales, or after them in
/// a `ripe` one.
pub(super) struct Mesh {
    /// Which of the element's vertices each one is.
    sources: Vec<u32>,
    indices: Vec<u32>,
    /// Where each part ends in the two.
    ends: Vec<[usize; 2]>,
    /// What the parts of each tissue cover up to the end of each, face on.
    areas: Vec<[f64; 3]>,
}

/// How far each of an organ's tissues has grown, its petals, its fruit's skin
/// and the scales of its cone, and how far those stand open.
pub(super) type Stage = [u8; 4];

/// Which of a `Stage`'s tissues a vertex is of.
pub(super) fn tissue(element: &Element, vertex: u32) -> usize {
    let vertex = vertex as usize;
    let hinge = element.hinges.get(vertex);
    match element.coords.get(2 * vertex) == Some(&2.0) {
        true => 1,
        false if hinge.is_some_and(|h| h[1] != [0.; 3]) => 2,
        false => 0,
    }
}

impl Mesh {
    pub(super) fn of(element: &Element, level: &Level, ripe: bool) -> Self {
        let drawn = level.indices.start as usize..level.indices.end as usize;
        Self::drawn(element, &element.level_indices[drawn], ripe)
    }

    /// The same mesh with no vertex but its outline's.
    pub(super) fn plain(&self, element: &Element, ripe: bool) -> Self {
        let whole = self.indices.iter().map(|&i| self.sources[i as usize]);
        let outer = outer(&element.positions, &whole.collect::<Vec<_>>());
        Self::drawn(element, &outer, ripe)
    }

    fn drawn(element: &Element, indices: &[u32], ripe: bool) -> Self {
        let mut drawn = parts(&element.positions, indices);
        let late = |part: &[u32]| (tissue(element, part[0]) > 0) != ripe;
        sort_by(&mut drawn, |a, b| late(&a.1).cmp(&late(&b.1)));
        let mut own = vec![u32::MAX; element.positions.len()];
        let mut sources = Vec::new();
        let mut indices = Vec::new();
        let mut ends = Vec::with_capacity(drawn.len());
        let mut areas = Vec::with_capacity(drawn.len());
        let mut area = [0.0; 3];
        for (own_area, part) in drawn {
            area[tissue(element, part[0])] += own_area;
            areas.push(area);
            for v in part {
                let at = &mut own[v as usize];
                if *at == u32::MAX {
                    *at = sources.len() as u32;
                    sources.push(v);
                }
                indices.push(*at);
            }
            ends.push([sources.len(), indices.len()]);
        }
        Self {
            sources,
            indices,
            ends,
            areas,
        }
    }

    /// The way each part looks: what its triangles face, together, as a share
    /// of what they would if all faced one way. A closed one looks nowhere.
    pub(super) fn looks<'a>(&'a self, points: &'a [Vec3]) -> impl Iterator<Item = Vec3> + 'a {
        let from = std::iter::once(0).chain(self.ends.iter().map(|e| e[1]));
        from.zip(&self.ends).map(|(from, &[_, to])| {
            let faces = faces(&self.indices[from..to], points);
            let (look, all) = faces.fold((Vec3::ZERO, 0.0), |(look, all), face| {
                (look + face, all + face.length())
            });
            look * (1.0 / all.max(1e-30))
        })
    }

    /// What each of its triangles faces, as long as twice its area.
    pub(super) fn faces<'a>(&'a self, points: &'a [Vec3]) -> impl Iterator<Item = Vec3> + 'a {
        faces(&self.indices, points)
    }

    /// The part a vertex is of.
    pub(super) fn part(&self, vertex: usize) -> usize {
        self.ends.partition_point(|e| e[0] <= vertex)
    }

    /// How many parts it has.
    pub(super) fn len(&self) -> usize {
        self.ends.len()
    }

    /// How many parts the piece for `count` elements has: one alone has all
    /// of its own, and of many together each lends its share.
    pub(super) fn parts(&self, count: usize) -> usize {
        (self.ends.len() + count / 2) / count.max(1)
    }

    /// The share of the whole mesh's area the first `parts` have at a stage of
    /// growth.
    pub(super) fn share(&self, stage: Stage, parts: usize) -> f64 {
        let of = |areas: [f64; 3]| -> f64 {
            let grown = stage.iter().map(|s| f64::from(*s).powi(2));
            areas
                .iter()
                .zip(grown)
                .map(|(area, grown)| area * grown)
                .sum()
        };
        of(self.areas[parts - 1]) / of(self.areas[self.areas.len() - 1]).max(1e-30)
    }

    /// The vertices and the indices of the first `parts`, at least one.
    pub(super) fn first(&self, parts: usize) -> (&[u32], &[u32]) {
        let [vertices, indices] = self.ends[parts.max(1) - 1];
        (&self.sources[..vertices], &self.indices[..indices])
    }
}

fn faces<'a>(indices: &'a [u32], points: &'a [Vec3]) -> impl Iterator<Item = Vec3> + 'a {
    indices.as_chunks::<3>().0.iter().map(|t| {
        let [a, b, c] = t.map(|i| points[i as usize]);
        (b - a).cross(c - a)
    })
}

/// `indices` without the vertices inside the outline. Each goes to the first
/// neighbour on it that turns no triangle over, and what lies between is gone:
/// a leaf's midrib becomes one fold from its foot to its tip. A fruit's skin is
/// closed, so it has no outline and stays as it is.
fn outer(positions: &[Vec3], indices: &[u32]) -> Vec<u32> {
    let face = |t: [u32; 3]| {
        let [a, b, c] = t.map(|v| positions[v as usize]);
        (b - a).cross(c - a)
    };
    let mut held = indices.as_chunks::<3>().0.to_vec();
    let mut edges: Vec<_> = held
        .iter()
        .flat_map(|&[a, b, c]| [[a, b], [b, c], [c, a]])
        .map(|[a, b]| [a.min(b), a.max(b)])
        .collect();
    sort_by(&mut edges, <[u32; 2]>::cmp);
    let single = edges.chunk_by(|a, b| a == b).filter(|same| same.len() == 1);
    let outline: Vec<u32> = single.flat_map(|edge| edge[0]).collect();
    let mut inside: Vec<u32> = indices.to_vec();
    sort_by(&mut inside, u32::cmp);
    inside.dedup();
    inside.retain(|v| !outline.contains(v));
    for v in inside {
        let (round, rest): (Vec<[u32; 3]>, Vec<_>) = held.iter().partition(|t| t.contains(&v));
        let moved = |to: u32| -> Option<Vec<[u32; 3]>> {
            let kept = round.iter().filter(|t| !t.contains(&to));
            let turned = |t: &[u32; 3]| {
                let new = t.map(|u| if u == v { to } else { u });
                (face(*t).dot(face(new)) > 0.0).then_some(new)
            };
            kept.map(turned).collect()
        };
        let mut near = round.iter().flatten().filter(|u| outline.contains(u));
        if let Some(new) = near.find_map(|&to| moved(to)) {
            held = rest;
            held.extend(new);
        }
    }
    held.into_flattened()
}

/// The triangles of a mesh by the parts that share no vertex, each with its
/// area, the largest first.
fn parts(positions: &[Vec3], indices: &[u32]) -> Vec<(f64, Vec<u32>)> {
    let triangles = indices.as_chunks::<3>().0;
    let mut part: Vec<usize> = (0..positions.len()).collect();
    let mut joined = true;
    while joined {
        joined = false;
        for t in triangles {
            let all = t.map(|v| part[v as usize]);
            let least = all.into_iter().fold(usize::MAX, usize::min);
            joined |= all != [least; 3];
            t.iter().for_each(|&v| part[v as usize] = least);
        }
    }
    let mut of = vec![(0.0, Vec::new()); positions.len()];
    for t in triangles {
        let [a, b, c] = t.map(|v| positions[v as usize]);
        let (area, held) = &mut of[part[t[0] as usize]];
        *area += (b - a).cross(c - a).length() / 2.0;
        held.extend(t);
    }
    of.retain(|(_, held)| !held.is_empty());
    sort_by(&mut of, |a, b| b.0.total_cmp(&a.0));
    of
}
