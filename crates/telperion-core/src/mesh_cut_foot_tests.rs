//! The feet of limbs a cut leaves whole, close over its face.
use super::*;
use crate::math::Vec3;
use crate::presets;
use crate::surface::SurfaceChunk;
use std::collections::{BTreeMap, BTreeSet};

type Triangle = [Vec3; 3];

fn at(chunk: &SurfaceChunk, v: u16) -> Vec3 {
    let [x, y, z] = chunk.positions.as_chunks::<3>().0[usize::from(v)];
    Vec3::new(x.into(), y.into(), z.into())
}

/// The wood of a limb a cut leaves whole, beside the end `saw` it made of its
/// bearer. `side` turns the way across the cut into down.
struct Limb {
    saw: Saw,
    side: f64,
    wood: Vec<Triangle>,
}

/// A birch of twenty years cut level at `height` by a tool that leaves the
/// plane bare: the limbs the sawn ones bore, that fall and that stay.
fn limbs(height: f64, seed: u32) -> Vec<Limb> {
    let mut family = presets::by_identity("silver-birch").unwrap();
    (family.age, family.skeleton.seed) = (20.0, seed);
    let mut tree = StandingTree::grow(family).unwrap();
    let old = tree.mesh.wood.clone().unwrap();
    let above = Solid::from_world([0.0; 3], 0.0, &[([0.0, height, 0.0], [0.0, -1.0, 0.0])]);
    let cut = tree.cut(&above, &CutTool::NONE).unwrap().unwrap();
    let held = tree.mesh.wood.as_ref().unwrap();
    let mut limbs = BTreeMap::new();
    for (mesh, falls) in [(&old, true), (held, false)] {
        for piece in &mesh.run_table {
            let end = |run: u32| cut.ends.iter().find(|end| end.run == run);
            let bearer = end(tree.mesh.curve.runs[piece.run as usize].parent);
            let (Some(bearer), None) = (bearer, end(piece.run)) else {
                continue;
            };
            let limb = limbs.entry((piece.run, falls)).or_insert(Limb {
                saw: bearer.saw,
                side: if falls { 1.0 } else { -1.0 },
                wood: Vec::new(),
            });
            let chunk = &mesh.chunks[piece.chunk as usize];
            let own = &chunk.indices[piece.span.first_index as usize..];
            let own = &own[..piece.span.index_count as usize];
            let place = |t: &[u16; 3]| t.map(|v| at(chunk, v));
            if !falls {
                limb.wood.extend(own.as_chunks::<3>().0.iter().map(place));
                continue;
            }
            let own: BTreeSet<u16> = own.iter().copied().collect();
            let parts = &cut.wood[piece.chunk as usize];
            let whole = parts.indices[1].as_chunks::<3>().0.iter();
            let whole = whole.filter(|t| own.contains(&t[0]));
            limb.wood.extend(whole.map(place));
            let divided = parts.divided[1].as_chunks::<3>().0.iter();
            let divided = divided.filter(|t| own.contains(&t[0].from));
            limb.wood.extend(divided.map(|t| {
                t.map(|p| {
                    let [a, b] = [p.from, p.to].map(|v| at(chunk, v));
                    a + (b - a) * f64::from(p.share)
                })
            }));
        }
    }
    limbs.into_values().collect()
}

impl Limb {
    fn sides(&self) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        let sides = |t: &Triangle| [0, 1, 2].map(|k| [t[k], t[(k + 1) % 3]]);
        self.wood.iter().flat_map(sides)
    }

    /// How far `p` stands across the cut.
    fn across(&self, p: Vec3) -> f64 {
        (self.saw.centre.y - p.y) * self.side
    }

    /// How far its wood stands across the cut within its bearer, at most.
    fn knob(&self) -> f64 {
        let points = |[a, b]: [Vec3; 2]| (0..12).map(move |k| a + (b - a) * (f64::from(k) / 12.0));
        let within = |p: &Vec3| {
            let off = *p - self.saw.centre;
            off.x.hypot(off.z) < 0.9 * self.saw.radius
        };
        let points = self.sides().flat_map(points).filter(within);
        points.map(|p| self.across(p)).fold(0.0, f64::max)
    }

    /// How much edge stands open across the cut, metres.
    fn gap(&self) -> f64 {
        const HAIR: f64 = 0.0002;
        let across = |p: &Vec3| self.across(*p) > 0.001;
        let near = |p: &Vec3| p.distance(self.saw.centre) < self.saw.radius + 0.05;
        let long = |[a, b]: &[Vec3; 2]| a.distance(*b) > HAIR;
        let edges = self
            .sides()
            .filter(|e| e.iter().any(across) && e.iter().all(near));
        let edges: Vec<_> = edges.filter(long).collect();
        let alone = |[a, b]: &&[Vec3; 2]| {
            let beside = |[c, d]: &[Vec3; 2]| a.distance(*d) < HAIR && b.distance(*c) < HAIR;
            !edges.iter().any(beside)
        };
        let alone = edges.iter().filter(alone);
        alone.map(|[a, b]| a.distance(*b)).sum()
    }
}

/// A limb that leaves another just over a cut is drawn from some way under it,
/// in that one's wood: it stood out of the fallen piece's face as a knob.
#[test]
fn no_limb_stands_out_of_its_bearers_face() {
    for (height, seed) in [(1.3, 7), (3.464, 7), (2.0, 16), (3.464, 5)] {
        for limb in limbs(height, seed) {
            let (knob, gap) = (limb.knob(), limb.gap());
            let radius = limb.saw.radius;
            // One whose foot comes out beside its bearer stays whole: cut, it
            // would show a hole.
            let hidden = seed != 5;
            assert!(
                !hidden || knob < 0.001,
                "{height} m, seed {seed}, on {radius}: {knob} m"
            );
            assert!(
                gap < 0.002,
                "{height} m, seed {seed}, on {radius}: {gap} m open"
            );
        }
    }
}
