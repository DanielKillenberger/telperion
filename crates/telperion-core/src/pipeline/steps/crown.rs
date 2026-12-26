//! The leaves or the flowers of a tree, and the fewer, larger ones a coarse
//! step draws in their place. A piece is the element's own coarsest mesh. It
//! takes the middle, the directions and the spread of the group it stands
//! for, so it lies where those leaves lie; one alone is that leaf itself.
use super::{
    boxes::{extent, Boxes},
    cover::Cover,
    facing::{normals, Facing},
    fit::{Fit, Own},
    levels::{CrownPiece, Stamp},
    parts::{skin, Mesh},
    solid::Solid,
    spread::Spread,
    StepFoliage,
};
use crate::{
    foliage::{enlarged, transform_point, Element, Instances},
    math::Vec3,
};
use std::ops::Range;

mod balance;

pub(super) use balance::balance;

/// The share whose multiples lie evenly between nought and one.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// Every leaf of a tree, or every flower.
pub(super) struct Crown<'a> {
    element: &'a Element,
    instances: &'a Instances,
    matrices: Vec<[f32; 16]>,
    /// The placements that draw the element: a rachis bears no flower.
    drawn: Vec<u32>,
    /// The element at its coarsest, petals first and, where it bears fruit,
    /// skin first.
    meshes: Vec<Mesh>,
    /// How a leaf's coarsest mesh leans. A flower's petals lie as they are.
    facing: Option<Facing>,
    /// The box round the element: its middle and half its sides.
    held: (Vec3, Vec3),
    /// Where each one's coarsest mesh lies, weighted by its area.
    spreads: Vec<Spread>,
    /// What the faces of its leaf look at, for `balance`.
    looks: Vec<Vec3>,
}

/// The leaves of a group together.
#[derive(Clone, Copy)]
pub(super) struct Sum {
    whole: Spread,
    /// Where their own long axes point, added up.
    along: Vec3,
    largest: u32,
}

/// How the leaves of a group lie together, whatever is drawn for them.
struct Lie {
    sum: Sum,
    /// The leaf whose face its piece takes.
    face: u32,
    /// The way it is longest, the way it is flattest, and its spread along
    /// the first.
    first: Vec3,
    third: Vec3,
    spread: f64,
    /// Where it begins along the first, and how many times longer than the
    /// element it is.
    low: f64,
    long: f64,
}

/// The pieces of one step: the placements each stands for.
pub(super) struct Pieces {
    pub(super) order: Vec<u32>,
    pub(super) groups: Vec<Range<usize>>,
    lies: Vec<Lie>,
}

impl Pieces {
    pub(super) fn len(&self) -> usize {
        self.groups.len()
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
        // A share of a crown stands for all of it, each leaf the larger.
        let grown = enlarged(instances.source_prefix, instances.overlap);
        let mut matrices: Vec<_> = instances.matrices().collect();
        for m in &mut matrices {
            m[..12].iter_mut().for_each(|v| *v *= grown);
        }
        let fruit = element.level_indices.iter().any(|&v| skin(element, v));
        let orders = if fruit { &[false, true][..] } else { &[false] };
        let mesh = |&ripe: &bool| Mesh::of(element, coarsest, ripe);
        let mut crown = Self {
            element,
            instances,
            matrices,
            drawn,
            meshes: orders.iter().map(mesh).collect(),
            facing: None,
            held: (low.lerp(high, 0.5), (high - low) * 0.5),
            spreads: Vec::new(),
            looks: Vec::new(),
        };
        let all = crown.meshes[0].len();
        let open = Spread::of(&crown.piece([255, 255], all));
        if bare == 0 {
            crown.facing = crown.faced();
        }
        crown.spreads = (0..crown.matrices.len())
            .map(|i| {
                let m = &crown.matrices[i];
                let own = match crown.instances.development.is_empty() {
                    true => open,
                    false => Spread::of(&crown.piece(crown.stage(i), all)),
                };
                let scale = instances.reference.scale(instances.leaves[i]) * f64::from(grown);
                let mut spread = own.carried(m);
                spread.amount = scale * scale;
                spread
            })
            .collect();
        Some(crown)
    }

    /// How the blades of its coarsest mesh lean.
    fn faced(&self) -> Option<Facing> {
        let whole = self.piece([255, 255], self.meshes[0].len());
        let along = Spread::of(&whole).axes(Vec3::Y, Vec3::Z).0[0];
        Facing::of(self.element, along, self.meshes[0].looks(&whole))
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
        let skin = stage[0] != stage[1] && skin(e, vertex);
        e.positions[v] * (f64::from(stage[usize::from(skin)]) / 255.0)
    }

    /// The coarsest mesh, led by what has grown the larger at `stage`: petals
    /// or skin. One yet to grow, or fallen, would leave a piece with nothing.
    fn mesh(&self, stage: [u8; 2]) -> &Mesh {
        let leads = |ripe: &&Mesh| ripe.share(stage, 1) > self.meshes[0].share(stage, 1);
        self.meshes.get(1).filter(leads).unwrap_or(&self.meshes[0])
    }

    /// The vertices of the coarsest mesh's first `parts` at a stage of growth.
    fn piece(&self, stage: [u8; 2], parts: usize) -> Vec<Vec3> {
        let of = |&v: &u32| self.grown(v, stage);
        self.mesh(stage).first(parts).0.iter().map(of).collect()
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
            let (middle, half) = self.held;
            let half = [sides[0] * half.x, sides[1] * half.y, sides[2] * half.z];
            cover.sights(transform_point(m, middle), half, |from, to, past| {
                solid.meets(own(from - at), own(to), past)
            });
        }
    }

    /// Its places parted down to groups of `finest` metres, which are wider
    /// where they are `deep`.
    pub(super) fn boxes(&self, finest: f64) -> Boxes {
        let at: Vec<Vec3> = self.middles().collect();
        let sky = &self.instances.sky_visibility;
        let sky = |k: u32| {
            let i = self.drawn[k as usize] as usize;
            f64::from(sky.get(i).copied().unwrap_or(255)) / 255.0
        };
        let mut boxes = Boxes::new(&at, sky, finest);
        for i in &mut boxes.order {
            *i = self.drawn[*i as usize];
        }
        boxes
    }

    /// Its groups at most `size` metres across.
    pub(super) fn pieces(&self, size: f64) -> Pieces {
        let boxes = self.boxes(size);
        let mut pieces = Pieces {
            groups: boxes.groups(size),
            order: boxes.order,
            lies: Vec::new(),
        };
        let mut lies = Vec::with_capacity(pieces.len());
        let largest = pieces.groups.iter();
        let largest = largest.map(|g| self.largest(&pieces.order[g.clone()]));
        self.each(&pieces, largest, |_, group, _, _, own| {
            let sum = self.sum(group, own.axes[0]);
            lies.push(self.lie(group, sum, own));
        });
        pieces.lies = lies;
        pieces
    }

    /// All of a group's leaves together, whose own first axis is `long`.
    fn sum(&self, group: &[u32], long: Vec3) -> Sum {
        let one = |&i: &u32| {
            let m = &self.matrices[i as usize];
            Sum {
                whole: self.spreads[i as usize],
                along: transform_point(m, long) - transform_point(m, Vec3::ZERO),
                largest: i,
            }
        };
        let all = group.iter().map(one).reduce(|a, b| self.both(a, b));
        all.expect("a group holds a leaf")
    }

    fn both(&self, a: Sum, b: Sum) -> Sum {
        let amount = |s: &Sum| self.spreads[s.largest as usize].amount;
        Sum {
            whole: a.whole.with(&b.whole),
            along: a.along + b.along,
            largest: if amount(&b) > amount(&a) {
                b.largest
            } else {
                a.largest
            },
        }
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

    /// Where leaf `i` turns the direction `v` of the element.
    fn turned(&self, i: u32, v: Vec3) -> Vec3 {
        let m = &self.matrices[i as usize];
        transform_point(m, v) - transform_point(m, Vec3::ZERO)
    }

    /// How `group` lies, of that `sum`, for a piece of that `own` shape.
    fn lie(&self, group: &[u32], sum: Sum, own: &Own) -> Lie {
        let facing = self.turned(sum.largest, own.axes[2]);
        let ([first, _, third], [spread, ..]) = sum.whole.axes(sum.along, facing);
        let (mut low, mut high) = (f64::MAX, f64::MIN);
        for &i in group {
            let one = &self.spreads[i as usize];
            let at = (one.middle - sum.whole.middle).dot(first);
            let size = one.along(first) / own.reach[0];
            low = low.min(at + own.ends[0] * size);
            high = high.max(at + own.ends[1] * size);
        }
        Lie {
            sum,
            face: sum.largest,
            first,
            third,
            spread,
            low,
            long: (high - low) / (own.ends[1] - own.ends[0]),
        }
    }

    /// The piece that stands for a group: as long as the group from end to
    /// end, so a tip keeps its height, and `wide` times as wide as the leaves
    /// of it cover, at most as the group is. It has `share` of a leaf's area.
    fn fit(&self, lie: &Lie, own: &Own, share: f64, wide: f64) -> Fit {
        let (axes, reach, long) = (own.axes, own.reach, lie.long);
        let whole = &lie.sum.whole;
        let facing = self.turned(lie.face, axes[2]);
        let mut to = [lie.first, Vec3::ZERO, lie.third];
        // It lies as its leaves lie: the light falls on it as it does on them.
        let across = facing - to[0] * facing.dot(to[0]);
        if across.length() > 1e-3 * facing.length() {
            to[2] = across.normalized();
        }
        to[1] = to[2].cross(to[0]);
        let spread = [lie.spread, whole.along(to[1]), whole.along(to[2])];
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
            middle: whole.middle + to[0] * (lie.low - own.ends[0] * long),
            own: axes,
            to,
            by: [long, wide * by(1), wide * by(2).min(by(1))],
            layers: whole.amount / (share * long * wide * by(1)).max(1e-12),
        }
    }

    /// Calls `each` with every piece's number, its group, whose `largest` is
    /// given, its mesh, how many parts of that it has and what share they are,
    /// and its own shape.
    fn each(
        &self,
        pieces: &Pieces,
        largest: impl Iterator<Item = u32>,
        mut each: impl FnMut(usize, &[u32], (&Mesh, usize), f64, &Own),
    ) {
        let whole = |parts| Own::of(self.piece([255, 255], parts));
        let grown: Vec<Own> = (1..=self.meshes[0].len()).map(whole).collect();
        for (k, (group, largest)) in pieces.groups.iter().zip(largest).enumerate() {
            let group = &pieces.order[group.clone()];
            let stage = self.stage(largest as usize);
            let mesh = self.mesh(stage);
            let parts = mesh.parts(group.len()).max(1);
            let developed;
            let own = if self.instances.development.is_empty() {
                &grown[parts - 1]
            } else {
                developed = Own::of(self.piece(stage, parts));
                &developed
            };
            each(k, group, (mesh, parts), mesh.share(stage, parts), own);
        }
    }

    /// Calls `each` with every piece's group, its mesh, its points and its fit.
    fn fitted(
        &self,
        pieces: &Pieces,
        wide: f64,
        mut each: impl FnMut(&[u32], (&[u32], &[u32]), &[Vec3], &Fit),
    ) {
        let largest = pieces.lies.iter().map(|l| l.sum.largest);
        self.each(pieces, largest, |k, group, (mesh, parts), share, own| {
            let fit = self.fit(&pieces.lies[k], own, share, wide);
            each(group, mesh.first(parts), &own.points, &fit);
        });
    }

    /// How far the largest element reaches from its middle.
    pub(super) fn reach(&self) -> f64 {
        let most = self.spreads.iter().map(|s| s.amount).fold(0.0, f64::max);
        self.held.1.length() * most.sqrt()
    }

    /// Each of `groups` of `order` together. They hold those of `finer`.
    pub(super) fn sums(
        &self,
        order: &[u32],
        groups: &[Range<usize>],
        finer: &[(Range<usize>, Sum)],
        stamp: &Stamp,
    ) -> Vec<(Range<usize>, Sum)> {
        let mut finer = finer.iter().peekable();
        let mut of = |g: &Range<usize>| {
            let held = std::iter::from_fn(|| finer.next_if(|f| f.0.start < g.end));
            let all = held.map(|f| f.1).reduce(|a, b| self.both(a, b));
            all.unwrap_or_else(|| self.sum(&order[g.clone()], stamp.own.axes[0]))
        };
        groups.iter().map(|g| (g.clone(), of(g))).collect()
    }

    /// Where a piece drawn with `stamp` stands for the `group` of that `sum`.
    pub(super) fn stood(&self, group: &[u32], sum: &Sum, stamp: &Stamp) -> Fit {
        self.fit(&self.lie(group, *sum, &stamp.own), &stamp.own, 1.0, 1.0)
    }

    /// The piece for `group`, which lies at `leaves` in the crown's order.
    pub(super) fn stamped(
        &self,
        group: &[u32],
        (leaves, sum): &(Range<usize>, Sum),
        fit: &Fit,
    ) -> CrownPiece {
        let own = [Vec3::X, Vec3::Y, Vec3::Z];
        let by = |v: Vec3| (0..3).map(|k| fit.by[k] * fit.own[k].dot(v).abs()).sum();
        let sky = |&i: &u32| {
            self.instances
                .sky_visibility
                .get(i as usize)
                .map_or(255, |&s| u64::from(s))
        };
        let count = group.len().max(1);
        CrownPiece {
            leaves: leaves.clone(),
            largest: sum.largest,
            at: fit.point(Vec3::ZERO),
            turn: own.map(|v| fit.face(v)),
            by: own.map(by),
            leaf: (sum.whole.amount / count as f64).sqrt(),
            sky: (group.iter().map(sky).sum::<u64>() / count as u64) as u8,
            lit: fit.lit(count),
        }
    }

    pub(super) fn cover_pieces(&self, pieces: &Pieces, wide: f64, cover: &mut Cover) {
        let mut points = Vec::new();
        self.fitted(pieces, wide, |_, (_, indices), own, fit| {
            points.clear();
            points.extend(own.iter().map(|&p| fit.point(p)));
            cover.triangles(&points, indices);
        });
    }

    /// Writes the pieces after what `out` holds.
    pub(super) fn write(&self, pieces: &Pieces, wide: f64, out: &mut StepFoliage) {
        let sky = &self.instances.sky_visibility;
        let mut blades = 0u32;
        self.fitted(pieces, wide, |group, (sources, indices), own, fit| {
            let first = out.placements.len() as u32;
            let largest = self.largest(group);
            let seen: u32 = group
                .iter()
                .map(|&i| u32::from(sky.get(i as usize).copied().unwrap_or(255)))
                .sum();
            let lit = fit.lit(group.len());
            let parts = self.meshes[0].part(own.len() - 1) as u32 + 1;
            let smooth = match self.facing {
                Some(_) => Vec::new(),
                None => normals(own, indices),
            };
            for (v, p) in own.iter().enumerate() {
                super::push(&mut out.positions, fit.point(*p));
                // One blade after another takes its next face, evenly spread.
                let part = self.meshes[0].part(v);
                let next = (f64::from(blades + part as u32) * GOLDEN).fract();
                let n = match &self.facing {
                    Some(f) => fit.face(f.at(part, next)),
                    None => fit.normal(smooth[v]),
                };
                super::push_normal(&mut out.normals, n, lit);
            }
            blades += parts;
            for &v in sources {
                let at = 2 * v as usize;
                let coords = self.element.coords.get(at..at + 2);
                out.coords.extend(coords.unwrap_or(&[0.0; 2]));
            }
            out.placements.extend(sources.iter().map(|_| largest));
            let seen = (f64::from(seen) / group.len() as f64).round() as u8;
            out.sky_visibility.extend(sources.iter().map(|_| seen));
            out.indices.extend(indices.iter().map(|i| first + i));
        });
    }
}
