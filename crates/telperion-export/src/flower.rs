//! What an organ is drawn from: its flower's mesh, and where flowers become
//! cones, a cone's in each of the few states it is written in. A file holds no
//! shader to turn a scale or to ripen it, so each cone takes the nearest of
//! three openings and three ripenesses, and only those that a tree bears are
//! written.
use crate::{foliage::flower_triangles, stalk::Stalks, BLOOM, CONE};
use std::collections::BTreeMap;
use telperion_core::{
    foliage::{withered, Element, Instances},
    math::Vec3,
    mesh::Foliage,
};

/// A mesh with its material, and each organ that draws it at a share of the
/// size it is placed at.
pub(crate) struct Part {
    pub(crate) points: Vec<Vec3>,
    pub(crate) indices: Vec<u32>,
    pub(crate) material: usize,
    pub(crate) members: Vec<(usize, f32)>,
}

pub(crate) fn parts(organ: &Foliage, stalks: &Stalks) -> Vec<Part> {
    let (e, placed) = (&organ.element, &organ.instances);
    let flowers = |state: &dyn Fn(usize) -> u8| {
        let grown = |i| (i, f32::from(state(i)) / 255.);
        let all = (0..placed.len()).filter(|&i| !withered(placed.leaves[i]));
        all.map(grown).filter(|m| m.1 > 0.).collect::<Vec<_>>()
    };
    let state = |i: usize| placed.development.get(i).copied().unwrap_or([255; 4]);
    let part = |indices: Vec<u32>, members| Part {
        points: e.positions.clone(),
        indices,
        material: BLOOM,
        members,
    };
    let mut out = if placed.scales.is_empty() {
        let whole = flowers(&|i| state(i)[0].max(state(i)[1]));
        vec![part(flower_triangles(e, stalks), whole)]
    } else {
        let [petals, skin, scales] = tissues(e);
        let wood = [&[], &skin[..], &scales, &[&skin[..], &scales].concat()];
        let mut out = vec![part(petals, flowers(&|i| state(i)[0]))];
        let mut cones: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (i, _) in flowers(&|_| 255) {
            let (state, [size, open]) = (state(i), placed.scales[i]);
            // The scales stand on the fruit, in one piece where they are as
            // grown as it is, and go before it where they do not stay.
            let wood = material(placed, i);
            let parts = match size == state[1] {
                true => [(SKIN | SCALES, wood, size), (0, 0, 0)],
                false => [
                    (SKIN, CONE + third(state[2]), state[1]),
                    (SCALES, wood, size),
                ],
            };
            for (of, material, size) in parts {
                if size > 0 {
                    let turned = if of == SKIN { 0 } else { third(open) };
                    let key = (material, turned, of);
                    let member = (i, f32::from(size) / 255.);
                    cones.entry(key).or_default().push(member);
                }
            }
        }
        out.extend(cones.into_iter().map(|((material, open, of), members)| {
            Part {
                points: (0..e.positions.len())
                    .map(|k| e.posed(k, 0.5 * open as f64))
                    .collect(),
                indices: wood[of].to_vec(),
                material,
                members,
            }
        }));
        out
    };
    out.retain(|p| !p.indices.is_empty() && !p.members.is_empty());
    out
}

/// What of a cone a part draws.
const SKIN: usize = 1;
const SCALES: usize = 2;

/// The triangles of the petals that fall, of the fruit's skin and of the
/// scales that stand on it.
fn tissues(e: &Element) -> [Vec<u32>; 3] {
    let along = |t: &[u32]| e.coords[2 * t[0] as usize];
    let of = |t: &[u32]| match e.hinges[t[0] as usize][1] != [0.; 3] {
        true => SCALES,
        false if along(t) == 2. => SKIN,
        false => 0,
    };
    [0, SKIN, SCALES].map(|tissue| {
        let kept = e.indices.chunks_exact(3);
        let kept = kept.filter(|t| along(t) > -0.5 && of(t) == tissue);
        kept.flatten().copied().collect()
    })
}

/// Nought, one or two of the halves of a byte, whichever is nearest.
fn third(byte: u8) -> usize {
    (f32::from(byte) / 127.5).round() as usize
}

/// How much of organ `i` has turned from flower to cone.
pub(crate) fn wood(placed: &Instances, i: usize) -> f64 {
    let (Some(state), Some(scale)) = (placed.development.get(i), placed.scales.get(i)) else {
        return 0.;
    };
    1. - (f64::from(state[0]) / f64::from(scale[0].max(1))).min(1.)
}

/// A scale is a petal while its flower keeps the others, then green, then wood.
fn material(placed: &Instances, i: usize) -> usize {
    match wood(placed, i) > 0.5 {
        true => CONE + third(placed.development[i][2]),
        false => BLOOM,
    }
}
