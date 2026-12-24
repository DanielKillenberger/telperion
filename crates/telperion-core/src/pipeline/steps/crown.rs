//! The leaves or the flowers of a tree, and the fewer, larger ones a coarse
//! step draws in their place. A piece is the element's own coarsest mesh. It
//! takes the middle, the directions and the spread of the group it stands
//! for, so it lies where those leaves lie; one alone is that leaf itself.
use super::{
    boxes::{boxes, extent},
    cover::Cover,
    solid::Solid,
    spread::Spread,
    StepFoliage,
};
use crate::{
    foliage::{transform_point, Element, Instances, Level},
    math::Vec3,
};
use std::ops::Range;

/// One level of an element with only the vertices it draws.
struct Mesh {
    /// Which of the element's vertices each one is.
    sources: Vec<u32>,
    indices: Vec<u32>,
}

impl Mesh {
    fn of(element: &Element, level: &Level) -> Self {
        let drawn = level.indices.start as usize..level.indices.end as usize;
        let drawn = &element.level_indices[drawn];
        let mut own = vec![u32::MAX; element.positions.len()];
        let mut sources = Vec::new();
        let mut indices = Vec::new();
        for &v in drawn {
            let at = &mut own[v as usize];
            if *at == u32::MAX {
                *at = sources.len() as u32;
                sources.push(v);
            }
            indices.push(*at);
        }
        Self { sources, indices }
    }
}

/// Every leaf of a tree, or every flower.
pub(super) struct Crown<'a> {
    element: &'a Element,
    instances: &'a Instances,
    matrices: Vec<[f32; 16]>,
    /// The placements that draw the element: a rachis bears no flower.
    drawn: Vec<u32>,
    /// The element at its coarsest.
    mesh: Mesh,
    /// A ball round the element: its middle and radius.
    ball: (Vec3, f64),
    /// Where each one's coarsest mesh lies, weighted by its area.
    spreads: Vec<Spread>,
}

/// The pieces of one step: the placements each stands for.
pub(super) struct Pieces {
    order: Vec<u32>,
    groups: Vec<Range<usize>>,
}

impl Pieces {
    pub(super) fn len(&self) -> usize {
        self.groups.len()
    }
}

/// A piece before it is placed.
struct Own {
    points: Vec<Vec3>,
    spread: Spread,
    axes: [Vec3; 3],
    reach: [f64; 3],
    /// Where it ends along its first axis, from its middle.
    ends: [f64; 2],
}

impl Own {
    fn of(points: Vec<Vec3>) -> Self {
        let spread = Spread::of(&points);
        let (axes, reach) = spread.axes(Vec3::Y, Vec3::Z);
        let along = |p: &Vec3| (*p - spread.middle).dot(axes[0]);
        let low = points.iter().map(along).fold(-1e-9, f64::min);
        let high = points.iter().map(along).fold(1e-9, f64::max);
        Self {
            spread,
            axes,
            reach: [reach[0].max(1e-9), reach[1], reach[2]],
            ends: [low, high],
            points,
        }
    }
}

/// A piece in its place: `p` goes to `middle + Σ turn[k] · (own[k] · (p − from))`.
struct Fit {
    from: Vec3,
    middle: Vec3,
    own: [Vec3; 3],
    to: [Vec3; 3],
    by: [f64; 3],
}

impl Fit {
    fn point(&self, p: Vec3) -> Vec3 {
        let p = p - self.from;
        (0..3).fold(self.middle, |at, k| {
            at + self.to[k] * (self.by[k] * self.own[k].dot(p))
        })
    }

    fn normal(&self, n: Vec3) -> Vec3 {
        let turned = |at, k: usize| at + self.to[k] * (self.own[k].dot(n) / self.by[k].max(1e-9));
        (0..3).fold(Vec3::ZERO, turned).normalized()
    }
}

impl<'a> Crown<'a> {
    /// `bare` marks, in a placement's third word, those that do not draw it.
    pub(super) fn new(element: &'a Element, instances: &'a Instances, bare: u32) -> Option<Self> {
        let (low, high) = extent(element.corners().into_iter());
        let reach = (high - low).length() / 2.0;
        // A level that strays past the element itself has no shape left.
        let coarsest = element.levels.iter().find(|l| l.deviation < reach)?;
        let leaves = (0..).zip(&instances.leaves);
        let drawn: Vec<u32> = leaves
            .filter(|(_, leaf)| leaf[2] & bare == 0)
            .map(|(i, _)| i)
            .collect();
        if drawn.is_empty() {
            return None;
        }
        let matrices: Vec<_> = instances.matrices().collect();
        let mut crown = Self {
            element,
            instances,
            matrices,
            drawn,
            mesh: Mesh::of(element, coarsest),
            ball: (low.lerp(high, 0.5), reach),
            spreads: Vec::new(),
        };
        let grown = Spread::of(&crown.piece([255, 255]));
        crown.spreads = (0..crown.matrices.len())
            .map(|i| {
                let m = &crown.matrices[i];
                let own = match crown.instances.development.is_empty() {
                    true => grown,
                    false => Spread::of(&crown.piece(crown.stage(i))),
                };
                let scale = instances.reference.scale(instances.leaves[i]);
                let mut spread = own.carried(m);
                spread.amount = scale * scale;
                spread
            })
            .collect();
        Some(crown)
    }

    pub(super) fn len(&self) -> usize {
        self.drawn.len()
    }

    /// The box round every one's middle.
    pub(super) fn middles(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.drawn.iter().map(|&i| self.spreads[i as usize].middle)
    }

    /// How far a flower's petals and its fruit's skin have grown.
    fn stage(&self, i: usize) -> [u8; 2] {
        let stage = self.instances.development.get(i);
        stage.map_or([255, 255], |s| [s[0], s[1]])
    }

    fn grown(&self, vertex: u32, stage: [u8; 2]) -> Vec3 {
        let (v, e) = (vertex as usize, self.element);
        let skin = stage[0] != stage[1] && e.coords[2 * v] == 2.0;
        e.positions[v] * (f64::from(stage[usize::from(skin)]) / 255.0)
    }

    /// The coarsest mesh's vertices at a stage of growth.
    fn piece(&self, stage: [u8; 2]) -> Vec<Vec3> {
        let of = |&v: &u32| self.grown(v, stage);
        self.mesh.sources.iter().map(of).collect()
    }

    /// Covers what all of them cover, each drawn in full.
    pub(super) fn cover(&self, cover: &mut Cover) {
        let mut solids: Vec<([u8; 2], Solid)> = Vec::new();
        for &i in &self.drawn {
            let i = i as usize;
            let m = &self.matrices[i];
            let stage = self.stage(i);
            let held = solids.binary_search_by_key(&stage, |s| s.0);
            let held = held.unwrap_or_else(|at| {
                let grown = |v| self.grown(v, stage);
                let vertices = 0..self.element.positions.len() as u32;
                let points: Vec<_> = vertices.map(grown).collect();
                solids.insert(at, (stage, Solid::new(&points, &self.element.indices)));
                at
            });
            let solid = &solids[held].1;
            let column = |c: usize| Vec3::new(m[c].into(), m[c + 1].into(), m[c + 2].into());
            let (sides, at) = ([0, 4, 8].map(column), column(12));
            let squared = sides[0].length_squared().max(1e-30);
            // Back to where the leaf's own mesh stands.
            let own = |v: Vec3| {
                let [x, y, z] = sides.map(|s| s.dot(v) / squared);
                Vec3::new(x, y, z)
            };
            let reach = self.ball.1 * squared.sqrt();
            cover.sights(transform_point(m, self.ball.0), reach, |from, to| {
                solid.meets(own(from - at), own(to))
            });
        }
    }

    /// Its groups at most `size` metres across.
    pub(super) fn pieces(&self, size: f64) -> Pieces {
        let at: Vec<Vec3> = self.middles().collect();
        let (mut order, groups) = boxes(&at, size);
        for i in &mut order {
            *i = self.drawn[*i as usize];
        }
        Pieces { order, groups }
    }

    /// The largest of a group, which the piece takes its colour from.
    fn largest(&self, group: &[u32]) -> u32 {
        let amount = |i: &u32| self.spreads[*i as usize].amount;
        let most = |a: &u32, b: &u32| if amount(b) > amount(a) { *b } else { *a };
        group
            .iter()
            .copied()
            .reduce(|a, b| most(&a, &b))
            .unwrap_or(0)
    }

    /// The piece that stands for `group`: as long as the group from end to
    /// end, so a tip keeps its height, and `wide` times as wide as the leaves
    /// of it cover, at most as the group is.
    fn fit(&self, group: &[u32], own: &Own, wide: f64) -> Fit {
        let (axes, reach) = (own.axes, own.reach);
        let mut whole = Spread::default();
        let (mut along, mut facing) = (Vec3::ZERO, Vec3::ZERO);
        for &i in group {
            whole = whole.with(&self.spreads[i as usize]);
            let m = &self.matrices[i as usize];
            let turned = |v| transform_point(m, v) - transform_point(m, Vec3::ZERO);
            along += turned(axes[0]);
        }
        let m = &self.matrices[self.largest(group) as usize];
        facing += transform_point(m, axes[2]) - transform_point(m, Vec3::ZERO);
        let (mut to, mut spread) = whole.axes(along, facing);
        // It lies as its leaves lie: the light falls on it as it does on them.
        let across = facing - to[0] * facing.dot(to[0]);
        if across.length() > 1e-3 * facing.length() {
            to[2] = across.normalized();
        }
        to[1] = to[2].cross(to[0]);
        (spread[1], spread[2]) = (whole.along(to[1]), whole.along(to[2]));
        let (mut low, mut high) = (f64::MAX, f64::MIN);
        for &i in group {
            let one = &self.spreads[i as usize];
            let at = (one.middle - whole.middle).dot(to[0]);
            let size = one.along(to[0]) / reach[0];
            low = low.min(at + own.ends[0] * size);
            high = high.max(at + own.ends[1] * size);
        }
        let long = (high - low) / (own.ends[1] - own.ends[0]);
        // A flat leaf has no depth to stretch: it keeps its length's measure.
        let by = |k: usize| match reach[k] > 0.02 * reach[0] {
            true => spread[k] / reach[k],
            false => spread[0] / reach[0],
        };
        // A few leaves far apart cover little of the group they span, and the
        // piece no more: it is as wide as their area makes it.
        let wide = wide * (whole.amount / (long * by(1)).max(1e-12)).min(1.0);
        Fit {
            from: own.spread.middle,
            middle: whole.middle + to[0] * (low - own.ends[0] * long),
            own: axes,
            to,
            by: [long, wide * by(1), wide * by(2).min(by(1))],
        }
    }

    /// Calls `each` with every piece's group, its points and its fit.
    fn fitted(&self, pieces: &Pieces, wide: f64, mut each: impl FnMut(&[u32], &[Vec3], &Fit)) {
        let grown = Own::of(self.piece([255, 255]));
        for group in &pieces.groups {
            let group = &pieces.order[group.clone()];
            if self.instances.development.is_empty() {
                each(group, &grown.points, &self.fit(group, &grown, wide));
            } else {
                let largest = self.largest(group) as usize;
                let own = Own::of(self.piece(self.stage(largest)));
                each(group, &own.points, &self.fit(group, &own, wide));
            }
        }
    }

    pub(super) fn cover_pieces(&self, pieces: &Pieces, wide: f64, cover: &mut Cover) {
        let mut points = Vec::new();
        self.fitted(pieces, wide, |_, own, fit| {
            points.clear();
            points.extend(own.iter().map(|&p| fit.point(p)));
            cover.triangles(&points, &self.mesh.indices);
        });
    }

    /// Writes the pieces after what `out` holds.
    pub(super) fn write(&self, pieces: &Pieces, wide: f64, out: &mut StepFoliage) {
        let mesh = &self.mesh;
        let sky = &self.instances.sky_visibility;
        self.fitted(pieces, wide, |group, own, fit| {
            let first = out.placements.len() as u32;
            let largest = self.largest(group);
            let seen: u32 = group
                .iter()
                .map(|&i| u32::from(sky.get(i as usize).copied().unwrap_or(255)))
                .sum();
            for (p, n) in own.iter().zip(normals(own, &mesh.indices)) {
                super::push(&mut out.positions, fit.point(*p));
                super::push_normal(&mut out.normals, fit.normal(n));
            }
            for &v in &mesh.sources {
                let at = 2 * v as usize;
                let coords = self.element.coords.get(at..at + 2);
                out.coords.extend(coords.unwrap_or(&[0.0; 2]));
            }
            out.placements.extend(mesh.sources.iter().map(|_| largest));
            let seen = (f64::from(seen) / group.len() as f64).round() as u8;
            out.sky_visibility.extend(mesh.sources.iter().map(|_| seen));
            out.indices.extend(mesh.indices.iter().map(|i| first + i));
        });
    }
}

/// Smooth normals, each triangle counting by its area.
fn normals(points: &[Vec3], indices: &[u32]) -> Vec<Vec3> {
    let mut out = vec![Vec3::ZERO; points.len()];
    for t in indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| points[i as usize]);
        let face = (b - a).cross(c - a);
        t.iter().for_each(|&i| out[i as usize] += face);
    }
    out.into_iter().map(Vec3::normalized).collect()
}
