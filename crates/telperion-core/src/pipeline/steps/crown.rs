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
    parts::{tissue, Mesh, Stage},
    solid::Solid,
    spread::Spread,
    StepFoliage,
};
use crate::{
    foliage::{enlarged, key, transform_point, Element, Instances, Level},
    math::Vec3,
    pipeline::foliage::margin::{Cut, Cutout},
};
use std::ops::Range;

mod balance;
mod join;
mod lie;

pub(super) use balance::{balance, Choice};
use join::{join, Held};
pub(super) use lie::Lie;

/// The share whose multiples lie evenly between nought and one.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// The mesh a step draws of an element, its coarsest: a level that strays past
/// the element itself has no shape left.
fn coarsest(element: &Element) -> Option<&Level> {
    let (low, high) = extent(element.corners().into_iter());
    let reach = (high - low).length() / 2.0;
    element.levels.iter().find(|l| l.deviation < reach)
}

/// The least a step's leaf spills past its outline, as a share of it, for the
/// outline to be cut from it. A game reads the outline once a pixel and a
/// mesh's edge several times, so a cut leaf a few pixels wide loses a little
/// of its rim, and an uncut one keeps what spills: here both err alike.
const SPILL: f64 = 0.05;

/// Whether the leaves of an element's steps are to be cut to its outline.
pub fn cuts_steps(element: &Element) -> bool {
    let cut = Cut::of(element).zip(coarsest(element));
    cut.is_some_and(|(cut, level)| {
        let drawn = level.indices.start as usize..level.indices.end as usize;
        cut.spill(element, &element.level_indices[drawn]) > SPILL
    })
}

/// Every leaf of a tree, or every flower.
pub(super) struct Crown<'a> {
    pub(super) element: &'a Element,
    instances: &'a Instances,
    /// Whether it is leaves, which are varied by their keys, or flowers.
    leaves: bool,
    /// A share of a crown stands for all of it, each leaf this much larger.
    grown: f32,
    /// Where its outline cuts the element's mesh.
    pub(super) cut: Option<Cut>,
    /// The placements that draw the element: a rachis bears no flower.
    drawn: Vec<u32>,
    /// The element at its coarsest, petals first and, where it bears fruit,
    /// skin first.
    meshes: Vec<Mesh>,
    /// How a leaf's coarsest mesh leans. A flower's petals lie as they are.
    facing: Option<Facing>,
    /// The box round the element: its middle and half its sides.
    held: (Vec3, Vec3),
    /// Where the coarsest mesh lies at each stage of growth there is, before
    /// it is placed; one stage where none is told.
    stages: Vec<(Stage, Spread)>,
    /// What the faces of its leaf look at, for `balance`.
    looks: Vec<Vec3>,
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

/// The first leaf of a group as large as its largest but for a key, and how
/// large that is.
#[derive(Clone, Copy)]
pub(super) struct Largest {
    pub(super) leaf: u32,
    most: f64,
}

impl<'a> Crown<'a> {
    /// `bare` marks, in a placement's third word, those that do not draw it.
    pub(super) fn new(element: &'a Element, instances: &'a Instances, bare: u32) -> Option<Self> {
        let (low, high) = extent(element.corners().into_iter());
        let coarsest = coarsest(element)?;
        let leaves = (0..).zip(&instances.leaves);
        let drawn: Vec<u32> = leaves
            .filter(|(_, leaf)| leaf[2] & bare == 0)
            .map(|(i, _)| i)
            .collect();
        if drawn.is_empty() {
            return None;
        }
        let fruit = element
            .level_indices
            .iter()
            .any(|&v| tissue(element, v) > 0);
        let orders = if fruit { &[false, true][..] } else { &[false] };
        let mesh = |&ripe: &bool| Mesh::of(element, coarsest, ripe);
        let mut crown = Self {
            element,
            instances,
            leaves: bare == 0,
            grown: enlarged(instances.source_prefix, instances.overlap),
            cut: (bare == 0).then(|| Cut::of(element)).flatten(),
            drawn,
            meshes: orders.iter().map(mesh).collect(),
            facing: None,
            held: (low.lerp(high, 0.5), (high - low) * 0.5),
            stages: Vec::new(),
            looks: Vec::new(),
        };
        // Each stage there is, once and in order: they are few.
        let mut stages = Vec::new();
        for &i in &crown.drawn {
            let stage = crown.stage(i as usize);
            if let Err(at) = stages.binary_search(&stage) {
                stages.insert(at, stage);
            }
        }
        let all = crown.meshes[0].len();
        let lies = |stage| (stage, Spread::of(&crown.piece(stage, all)));
        crown.stages = stages.into_iter().map(lies).collect();
        let whole = crown.piece([255; 4], all);
        crown.looks = crown.meshes[0].faces(&whole).collect();
        if bare == 0 {
            crown.facing = crown.faced();
        }
        Some(crown)
    }

    /// Leaf `i`'s own transform. A crown has hundreds of thousands: this and
    /// `spread` are worked out where they are read, and held for none.
    fn matrix(&self, i: u32) -> [f32; 16] {
        let mut m = self.instances.matrix(i as usize);
        m[..12].iter_mut().for_each(|v| *v *= self.grown);
        m
    }

    /// Where leaf `i`'s coarsest mesh lies, placed by its transform `m` and
    /// weighted by its area.
    fn spread(&self, i: u32, m: &[f32; 16]) -> Spread {
        let mut spread = self.own(i).carried(m);
        spread.amount = self.amount(i);
        spread
    }

    /// The area of leaf `i`, as a multiple of the element's.
    fn amount(&self, i: u32) -> f64 {
        let leaf = self.instances.leaves[i as usize];
        let scale = self.instances.reference.scale(leaf) * f64::from(self.grown);
        scale * scale
    }

    /// Where the coarsest mesh lies on leaf `i`, before it is placed.
    fn own(&self, i: u32) -> &Spread {
        let stage = self.stage(i as usize);
        let at = self.stages.binary_search_by_key(&stage, |s| s.0);
        &self.stages[at.expect("every stage is told")].1
    }

    /// How the blades of its coarsest mesh lean.
    fn faced(&self) -> Option<Facing> {
        let whole = self.piece([255; 4], self.meshes[0].len());
        let along = Spread::of(&whole).axes(Vec3::Y, Vec3::Z).0[0];
        Facing::of(self.element, along, &self.meshes[0], &whole)
    }

    /// Its outline over the element's own vertices.
    pub(super) fn cutout(&self) -> Option<Cutout<'_>> {
        let on = self.element.coords.as_chunks().0;
        self.cut.as_ref().map(|cut| (cut, on))
    }

    pub(super) fn len(&self) -> usize {
        self.drawn.len()
    }

    /// The box round every one's middle.
    pub(super) fn middles(&self) -> impl Iterator<Item = Vec3> + '_ {
        let middle = |&i: &u32| transform_point(&self.matrix(i), self.own(i).middle);
        self.drawn.iter().map(middle)
    }

    /// How far the organ `i` has grown.
    fn stage(&self, i: usize) -> Stage {
        let stage = self.instances.development.get(i);
        let [scales, open] = self.instances.scales.get(i).copied().unwrap_or_default();
        stage.map_or([255; 4], |s| [s[0], s[1], scales, open])
    }

    fn grown(&self, vertex: u32, stage: Stage) -> Vec3 {
        let (v, e) = (vertex as usize, self.element);
        let of = |byte: u8| f64::from(byte) / 255.0;
        e.posed(v, of(stage[3])) * of(stage[tissue(e, vertex)])
    }

    /// The coarsest mesh, led by what has grown the larger at `stage`: petals
    /// or skin. One yet to grow, or fallen, would leave a piece with nothing.
    fn mesh(&self, stage: Stage) -> &Mesh {
        let leads = |ripe: &&Mesh| ripe.share(stage, 1) > self.meshes[0].share(stage, 1);
        self.meshes.get(1).filter(leads).unwrap_or(&self.meshes[0])
    }

    /// The vertices of the coarsest mesh's first `parts` at a stage of growth.
    fn piece(&self, stage: Stage, parts: usize) -> Vec<Vec3> {
        let of = |&v: &u32| self.grown(v, stage);
        self.mesh(stage).first(parts).0.iter().map(of).collect()
    }

    /// Covers in each of `covers` what all of them cover, each drawn in full.
    pub(super) fn cover(&self, covers: &mut [Cover]) {
        self.cover_each(covers, self.cutout());
    }

    /// Covers what the meshes of all of them do, uncut.
    pub(super) fn cover_meshes(&self, cover: &mut Cover) {
        self.cover_each(std::slice::from_mut(cover), None);
    }

    fn cover_each(&self, covers: &mut [Cover], cut: Option<Cutout>) {
        let mut solids: Vec<(Stage, Solid)> = Vec::new();
        for &i in &self.drawn {
            let m = &self.matrix(i);
            let stage = self.stage(i as usize);
            let held = solids.binary_search_by_key(&stage, |s| s.0);
            let held = held.unwrap_or_else(|at| {
                let grown = |v| self.grown(v, stage);
                let vertices = 0..self.element.positions.len() as u32;
                let points: Vec<_> = vertices.map(grown).collect();
                solids.insert(at, (stage, Solid::new(&points, &self.element.indices, cut)));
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
            for cover in &mut *covers {
                let middle = transform_point(m, middle);
                cover.sights(middle, half, solid, &own, &|p| own(p - at));
            }
        }
    }

    /// Its places, whose middles are `at`, parted down to groups of `finest`
    /// metres, which are wider where they are `deep`.
    pub(super) fn boxes(&self, at: Vec<Vec3>, finest: f64) -> Boxes {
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

    /// Its groups at most `size` metres across, but for those that join one with
    /// less than `least` square metres.
    pub(super) fn pieces(&self, size: f64, least: f64) -> Pieces {
        let boxes = self.boxes(self.middles().collect(), size);
        let mut groups = boxes.groups(size);
        let mut order = boxes.order;
        if least > 0.0 {
            (order, groups) = self.joined(&order, &groups, least);
        }
        let mut pieces = Pieces {
            groups,
            order,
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

    /// `groups` of `order` once those of less than `least` square metres have
    /// joined another, and the order they lie in then.
    fn joined(
        &self,
        order: &[u32],
        groups: &[Range<usize>],
        least: f64,
    ) -> (Vec<u32>, Vec<Range<usize>>) {
        let own = self.looks.iter().map(|l| l.length()).sum::<f64>() / 2.0;
        let of = |group: &Range<usize>| {
            let mut held = Held::default();
            for &i in &order[group.clone()] {
                let leaf = self.amount(i) * own;
                held.leaves.push(i);
                held.area += leaf;
                held.at += transform_point(&self.matrix(i), self.own(i).middle) * leaf;
            }
            held
        };
        let mut held: Vec<Held> = groups.iter().map(of).collect();
        join(&mut held, least);
        let (mut order, mut groups) = (Vec::with_capacity(order.len()), Vec::new());
        for one in held.iter().filter(|h| !h.leaves.is_empty()) {
            let start = order.len();
            order.extend_from_slice(&one.leaves);
            groups.push(start..order.len());
        }
        (order, groups)
    }

    /// The largest of a group, which the piece takes its colour from.
    pub(super) fn largest(&self, group: &[u32]) -> u32 {
        let all = group.iter().map(|&i| self.alone(i));
        all.reduce(|a, b| self.larger(a, b)).map_or(0, |l| l.leaf)
    }

    pub(super) fn alone(&self, leaf: u32) -> Largest {
        let most = self.amount(leaf);
        Largest { leaf, most }
    }

    /// The larger of two, the first of two alike. A leaf is stored up to 1/128
    /// larger or smaller for its key, which shall not choose: of a crown of
    /// equal leaves the same few keys would lend every piece its colour and face.
    pub(super) fn larger(&self, a: Largest, b: Largest) -> Largest {
        const KEYED: f64 = (129.0 / 127.0) * (129.0 / 127.0);
        let more = if self.leaves { KEYED } else { 1.0 };
        let most = a.most.max(b.most);
        let leaf = match more * self.amount(a.leaf) < most {
            true => b.leaf,
            false => a.leaf,
        };
        Largest { leaf, most }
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
        let whole = |parts| Own::of(self.piece([255; 4], parts));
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
        each: &mut dyn FnMut(&[u32], (&[u32], &[u32]), &[Vec3], &Fit),
    ) {
        let largest = pieces.lies.iter().map(|l| l.sum.largest.leaf);
        self.each(pieces, largest, |k, group, (mesh, parts), share, own| {
            let fit = self.fit(&pieces.lies[k], own, share, wide);
            each(group, mesh.first(parts), &own.points, &fit);
        });
    }

    /// How far the largest element reaches from its middle.
    pub(super) fn reach(&self) -> f64 {
        let most = (0..self.instances.len() as u32).map(|i| self.amount(i));
        let most = most.fold(0.0, f64::max);
        self.held.1.length() * most.sqrt()
    }

    /// How each of `groups` of `order` lies, but for how far it reaches. They
    /// hold those of `finer`.
    pub(super) fn laid_groups(
        &self,
        order: &[u32],
        groups: Vec<Range<usize>>,
        finer: &[(Range<usize>, Lie)],
        stamp: &Stamp,
    ) -> Vec<(Range<usize>, Lie)> {
        let mut finer = finer.iter().peekable();
        let of = |g: Range<usize>| {
            let held = std::iter::from_fn(|| finer.next_if(|f| f.0.start < g.end));
            let all = held.map(|f| f.1.sum).reduce(|a, b| self.both(a, b));
            let sum = all.unwrap_or_else(|| self.sum(&order[g.clone()], stamp.own.axes[0]));
            (g, self.laid(sum, &stamp.own))
        };
        groups.into_iter().map(of).collect()
    }

    /// Asks every leaf once how far the groups of all `sizes` it is in reach.
    pub(super) fn reached(
        &self,
        order: &[u32],
        sizes: &mut [Vec<(Range<usize>, Lie)>],
        stamp: &Stamp,
    ) {
        let mut at = vec![0; sizes.len()];
        for (k, &i) in order.iter().enumerate() {
            let one = self.spread(i, &self.matrix(i));
            for (groups, at) in sizes.iter_mut().zip(&mut at) {
                *at += usize::from(groups[*at].0.end == k);
                groups[*at].1.reach(&one, &stamp.own);
            }
        }
    }

    /// Where a piece drawn with `stamp` stands for the group that lies so.
    pub(super) fn stood(&self, lie: &Lie, stamp: &Stamp) -> Fit {
        self.fit(lie, &stamp.own, 1.0, 1.0)
    }

    /// The piece for `group`, which lies at `leaves` in the crown's order.
    pub(super) fn stamped(
        &self,
        group: &[u32],
        (leaves, lie): &(Range<usize>, Lie),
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
            largest: lie.sum.largest.leaf,
            at: fit.point(Vec3::ZERO),
            turn: own.map(|v| fit.face(v)),
            by: own.map(by),
            leaf: (lie.sum.whole.amount / count as f64).sqrt(),
            sky: (group.iter().map(sky).sum::<u64>() / count as u64) as u8,
            lit: fit.lit(count),
        }
    }

    pub(super) fn cover_pieces(&self, pieces: &Pieces, wide: f64, cover: &mut Cover) {
        let (mut points, mut on) = (Vec::new(), Vec::new());
        self.fitted(pieces, wide, &mut |_, (sources, indices), own, fit| {
            points.clear();
            points.extend(own.iter().map(|&p| fit.point(p)));
            let cut = self.cutout().map(|(cut, all)| {
                on.clear();
                on.extend(sources.iter().map(|&v| all[v as usize]));
                (cut, &on[..])
            });
            cover.triangles(&points, indices, cut);
        });
    }

    /// The area of each piece, and the share of the sun behind it that its
    /// leaves would let through alone.
    pub(super) fn lit(&self, pieces: &Pieces, wide: f64) -> Vec<(f64, f64)> {
        let mut out = Vec::with_capacity(pieces.len());
        self.fitted(pieces, wide, &mut |group, _, _, fit| {
            out.push((fit.by[0] * fit.by[1], fit.lit(group.len())));
        });
        out
    }

    /// Writes the pieces after what `out` holds, with what `lit` makes of the
    /// share of the sun each lets through.
    pub(super) fn write(
        &self,
        pieces: &Pieces,
        wide: f64,
        lit: &dyn Fn(f64) -> f64,
        out: &mut StepFoliage,
    ) {
        let sky = &self.instances.sky_visibility;
        let mut blades = 0u32;
        self.fitted(pieces, wide, &mut |group, (sources, indices), own, fit| {
            let first = out.keys.len() as u32;
            let largest = self.largest(group);
            let varied = match self.leaves {
                true => key(self.instances.leaves[largest as usize]),
                false => largest,
            };
            let seen: u32 = group
                .iter()
                .map(|&i| u32::from(sky.get(i as usize).copied().unwrap_or(255)))
                .sum();
            let lit = lit(fit.lit(group.len()));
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
                    Some(f) => fit.face(f.at(v, next)),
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
            out.keys.extend(sources.iter().map(|_| varied));
            let seen = (f64::from(seen) / group.len() as f64).round() as u8;
            out.sky_visibility.extend(sources.iter().map(|_| seen));
            out.indices.extend(indices.iter().map(|i| first + i));
        });
    }
}
