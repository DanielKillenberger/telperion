//! The wood buffers of an engine's mesh on either side of a cut. No vertex
//! moves: each keeps all it had, and where the cut goes through a triangle new
//! ones stand on its sides, between two of the old.

mod finer;

use crate::relief::OwnedWoodBuffers;
use finer::Finer;
use std::collections::HashMap;
use telperion_core::surface::{BarkEdge, Between, Curve, CutEnd, CutEnds, Parted};

/// No vertex of the new mesh yet.
const NONE: u32 = u32::MAX;

/// One side's buffers in the making.
struct Side<'a> {
    from: &'a Finer<'a>,
    out: OwnedWoodBuffers,
    /// Where each old vertex went.
    at: Vec<u32>,
    /// The vertices between two old ones.
    between: HashMap<[u32; 2], u32>,
}

impl<'a> Side<'a> {
    fn of(from: &'a Finer<'a>) -> Self {
        Self {
            from,
            out: OwnedWoodBuffers::default(),
            at: vec![NONE; from.len()],
            between: HashMap::new(),
        }
    }

    fn old(&mut self, v: u32) {
        if self.at[v as usize] == NONE {
            self.at[v as usize] = (self.out.positions.len() / 3) as u32;
            let own = Between {
                from: v,
                to: v,
                share: 0.0,
            };
            self.from.point(&own).add(&mut self.out);
        }
        self.out.indices.push(self.at[v as usize]);
    }

    fn point(&mut self, p: &Between<u32>) {
        if p.from == p.to {
            return self.old(p.from);
        }
        // Two triangles share the side, and each goes along it its own way.
        let key = [p.from.min(p.to), p.from.max(p.to)];
        let v = *self.between.entry(key).or_insert_with(|| {
            self.from.point(p).add(&mut self.out);
            (self.out.positions.len() / 3) as u32 - 1
        });
        self.out.indices.push(v);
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
/// bark ends at each end that shows a face, with its colour there. `kept` says how far
/// each limb stands, `apart` how close the points of an end's bark stand, and
/// `rise` is what the bark's first coordinate has over the metres along the wood.
pub(crate) fn part(
    wood: &OwnedWoodBuffers,
    kept: &[f64],
    cut: &CutEnds,
    apart: impl Fn(&CutEnd) -> f64,
    rise: f32,
) -> ([OwnedWoodBuffers; 2], Vec<(BarkEdge, [f32; 4])>) {
    let stops = wood.runs.iter().skip(1).map(|run| run[1] as usize);
    let stops = stops.chain([wood.indices.len()]);
    let mut finer = Finer::of(wood, rise);
    let runs = wood.runs.iter().zip(stops).map(|(&[run, first], stop)| {
        let indices = &wood.indices[first as usize..stop];
        let end = cut.of(run);
        let fine = end.map(|(k, end)| (k, end, finer.divided(indices, end, apart(end))));
        (run, indices, fine)
    });
    let runs: Vec<_> = runs.collect();
    let mut sides = [Side::of(&finer), Side::of(&finer)];
    let mut edges = vec![(BarkEdge::default(), [0.0; 4]); cut.shown.len()];
    for (run, indices, fine) in &runs {
        let Some((k, end, indices)) = fine else {
            let falls = kept[*run as usize] == f64::NEG_INFINITY;
            sides[usize::from(falls)].add(*run, indices, &[]);
            continue;
        };
        let (mut parted, mut hidden) = (Parted::default(), Default::default());
        let edge = k.map_or(&mut hidden, |k| &mut edges[k]);
        end.part(indices, |v| finer.vertex(v), &mut parted, &mut edge.0);
        if let Some(p) = parted.divided[0].first() {
            edge.1 = finer.mixed(|w| &w.colors, p);
        }
        for (s, side) in sides.iter_mut().enumerate() {
            side.add(*run, &parted.indices[s], &parted.divided[s]);
        }
    }
    (sides.map(|side| side.out), edges)
}

/// `wood` by the part each of its limbs is `of`, of so many.
pub(crate) fn sorted(
    wood: &OwnedWoodBuffers,
    of: impl Fn(u32) -> u32,
    count: usize,
) -> Vec<OwnedWoodBuffers> {
    let stops = wood.runs.iter().skip(1).map(|run| run[1] as usize);
    let stops = stops.chain([wood.indices.len()]);
    let mut runs = vec![Vec::new(); count];
    for (&[run, first], stop) in wood.runs.iter().zip(stops) {
        runs[of(run) as usize].push((run, &wood.indices[first as usize..stop]));
    }
    let finer = Finer::of(wood, 0.0);
    let mut side = Side::of(&finer);
    let part = |runs: Vec<(u32, &[u32])>| {
        for &(run, indices) in &runs {
            side.add(run, indices, &[]);
        }
        // Two parts share no vertex, though they may share a place.
        let gone = runs.iter().flat_map(|(_, indices)| *indices);
        gone.for_each(|&v| side.at[v as usize] = NONE);
        std::mem::take(&mut side.out)
    };
    runs.into_iter().map(part).collect()
}
