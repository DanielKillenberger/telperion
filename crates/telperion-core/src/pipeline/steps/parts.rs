//! The mesh a piece is made of: an element at its coarsest, in parts.
use crate::{
    foliage::{Element, Level},
    math::Vec3,
};

/// One level of an element with only the vertices it draws, part after part
/// and the largest first. Parts share no vertex: a shoot's are its blades.
/// A flower's petals come before its fruit's skin, or after it in a `ripe` one.
pub(super) struct Mesh {
    /// Which of the element's vertices each one is.
    sources: Vec<u32>,
    indices: Vec<u32>,
    /// Where each part ends in the two.
    ends: Vec<[usize; 2]>,
    /// What the parts cover up to the end of each, face on: petals, then skin.
    areas: Vec<[f64; 2]>,
}

/// Whether a vertex is on a fruit's skin, which grows apart from the petals.
pub(super) fn skin(element: &Element, vertex: u32) -> bool {
    element.coords.get(2 * vertex as usize) == Some(&2.0)
}

impl Mesh {
    pub(super) fn of(element: &Element, level: &Level, ripe: bool) -> Self {
        let drawn = level.indices.start as usize..level.indices.end as usize;
        let mut drawn = parts(&element.positions, &element.level_indices[drawn]);
        drawn.sort_by_key(|(_, part)| skin(element, part[0]) != ripe);
        let mut own = vec![u32::MAX; element.positions.len()];
        let mut sources = Vec::new();
        let mut indices = Vec::new();
        let mut ends = Vec::with_capacity(drawn.len());
        let mut areas = Vec::with_capacity(drawn.len());
        let mut area = [0.0; 2];
        for (own_area, part) in drawn {
            area[usize::from(skin(element, part[0]))] += own_area;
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
            let faces = self.indices[from..to].as_chunks::<3>().0.iter();
            let (look, all) = faces.fold((Vec3::ZERO, 0.0), |(look, all), t| {
                let [a, b, c] = t.map(|i| points[i as usize]);
                let face = (b - a).cross(c - a);
                (look + face, all + face.length())
            });
            look * (1.0 / all.max(1e-30))
        })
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
    pub(super) fn share(&self, stage: [u8; 2], parts: usize) -> f64 {
        let of = |[petals, skin]: [f64; 2]| {
            let [p, s] = stage.map(|s| f64::from(s).powi(2));
            petals * p + skin * s
        };
        of(self.areas[parts - 1]) / of(self.areas[self.areas.len() - 1]).max(1e-30)
    }

    /// The vertices and the indices of the first `parts`, at least one.
    pub(super) fn first(&self, parts: usize) -> (&[u32], &[u32]) {
        let [vertices, indices] = self.ends[parts.max(1) - 1];
        (&self.sources[..vertices], &self.indices[..indices])
    }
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
    of.sort_by(|a, b| b.0.total_cmp(&a.0));
    of
}
