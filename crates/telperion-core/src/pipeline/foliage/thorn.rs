//! The prickles on a tree's bark as a mesh of their own and the places it
//! stands at, one placement each. They are no part of the wood's surface, so a
//! view draws those it is near enough to see and none of the others.
//!
//! A prickle stands out along +Y from the bark at the origin and bends toward
//! +Z. Its foot widens into a low cone that ends under the bark, so no edge
//! shows where it stands. The surface coordinate says how far up it a vertex
//! is, 0 at the bark and 1 at the point: a renderer runs from the bark's own
//! colour there to the cork's. On wood thinner than its foot it is drawn
//! narrower along X, across the limb (`Thorns::across`), as a rose's is.
use super::{bloom, packed::Reference, Element, Instances, Level};
use crate::{
    math::{Transcendental, Vec3},
    mesh::{Foliage, Thorns},
    pipeline::{
        grow::{left_by_the_saws, PRICKLE_FOOT},
        input::SurfaceInput,
        surface::AttachmentSurface,
    },
    support::contract::draw,
    tree::{Tree, WoodBloom},
    Error, Result,
};
use std::f64::consts::TAU;

/// How far up each ring stands and its radius, both in lengths, from the low
/// cone's edge under the bark to the last below the point. The edge lies so
/// deep that round bark hides it, and not so deep that the longest prickle
/// thin wood bears comes out behind.
const RINGS: [(f64, f64); 6] = [
    (-0.35, 0.64),
    (0.0, PRICKLE_FOOT),
    (0.12, 0.37),
    (0.35, 0.22),
    (0.62, 0.115),
    (0.85, 0.045),
];
/// The turn of a hook's point.
const HOOKED: f64 = 105.0;
/// How far a prickle leans off straight out, as a slope.
const LEANS: f64 = 0.16;
/// A level's sides, its rings, and how far it strays, in lengths.
const LEVELS: [(u32, &[usize], f64); 3] = [
    (4, &[0, 1], 0.15),
    (6, &[0, 1, 3], 0.05),
    (12, &[0, 1, 2, 3, 4, 5], 0.0),
];

/// The line a prickle bent by `hook` follows: where it is the share `up` of the
/// way along it and the way it heads there.
fn line(hook: f64, up: f64) -> (Vec3, Vec3) {
    let turned = HOOKED.to_radians() * hook;
    let toward = |up: f64| {
        let (sin, cos) = (turned * up.max(0.)).sin_cos_fixed();
        Vec3::new(0., cos, sin)
    };
    // The arc's own sum, in as many chords as leave no kink.
    const CHORDS: usize = 16;
    let step = up / CHORDS as f64;
    let at = (0..CHORDS).fold(Vec3::ZERO, |at, k| {
        at + toward((k as f64 + 0.5) * step) * step
    });
    (at, toward(up))
}

/// The mesh of a prickle `length` metres long.
fn element(length: f64, hook: f64) -> Result<Element> {
    let mut e = Element::default();
    let mut point = |at: Vec3, up: f64| {
        let first = e.positions.len() as u32;
        e.positions.push(at * length);
        e.coords.extend([up.max(0.) as f32, 0.]);
        first
    };
    let mut levels = Vec::new();
    let mut indices = Vec::new();
    for (sides, rings, strays) in LEVELS {
        let start = indices.len() as u32;
        let mut below: Option<Vec<u32>> = None;
        for (up, wide) in rings.iter().map(|&r| RINGS[r]) {
            let (at, along) = line(hook, up);
            let across = Vec3::X.cross(along);
            let ring: Vec<u32> = (0..sides)
                .map(|k| {
                    let (sin, cos) = (TAU * f64::from(k) / f64::from(sides)).sin_cos_fixed();
                    point(at + (Vec3::X * cos + across * sin) * wide, up)
                })
                .collect();
            for k in 0..sides as usize {
                let j = (k + 1) % sides as usize;
                if let Some(low) = &below {
                    indices.extend([low[k], ring[k], ring[j], low[k], ring[j], low[j]]);
                }
            }
            below = Some(ring);
        }
        let tip = point(line(hook, 1.).0, 1.);
        if let Some(low) = &below {
            for k in 0..sides as usize {
                indices.extend([low[k], tip, low[(k + 1) % sides as usize]]);
            }
        }
        levels.push(Level {
            indices: start..indices.len() as u32,
            deviation: strays * length,
        });
    }
    let finest = levels.last().map_or(0..0, |l| l.indices.clone());
    e.indices = indices[finest.start as usize..finest.end as usize].to_vec();
    (e.level_indices, e.levels) = (indices, levels);
    e.validate()?;
    Ok(e)
}

/// The way the drawn bark faces at `at`, where `seat` came to stand on it: a
/// flute or the curve of a limb turns it off straight out.
fn facing(bark: &AttachmentSurface, node: usize, seat: &WoodBloom, down: Vec3, at: Vec3) -> Vec3 {
    // As far to each side as a stout foot reaches.
    const ASIDE: f64 = 0.2;
    let out = seat.outward;
    let point = |origin, way| {
        let found: Option<Vec3> = bark.point(node, origin, way, seat.radius);
        found.unwrap_or(at)
    };
    let [left, right] = [ASIDE, -ASIDE].map(|turn| point(seat.origin, out.rotate(down, turn)));
    let step = down * (ASIDE * seat.radius);
    let [low, high] = [seat.origin + step, seat.origin - step].map(|origin| point(origin, out));
    let way = (left - right).cross(low - high);
    bloom::or(way * way.dot(out).signum(), out)
}

/// The prickles of `tree` on its bark as it is drawn, and by `node_to_run` the
/// run of its curve each stands on; none where its bark bears none. Wood
/// thinner than `least` is not drawn, and no prickle on it is.
pub(crate) fn thorns(
    tree: &Tree,
    surface: &SurfaceInput,
    node_to_run: Option<&[u32]>,
    least: f64,
) -> Result<Option<Thorns>> {
    let prickles = &tree.prickles;
    let mut stands = Vec::new();
    crate::memory::reserve(&mut stands, prickles.each.len(), "prickle seats")?;
    for p in &prickles.each {
        let unborne = Error::InvalidInput("a prickle has no limb to stand on");
        let seat = p.seat(tree).ok_or(unborne)?;
        if seat.radius >= least {
            stands.push((p, seat));
        }
    }
    if stands.is_empty() {
        return Ok(None);
    }
    let mut nodes = stands.iter().map(|(p, _)| p.node);
    let bark = AttachmentSurface::under(tree, surface, &mut nodes)?;
    let left = left_by_the_saws(tree);
    let (mut placed, mut radii, mut runs) = (Vec::new(), Vec::new(), Vec::new());
    crate::memory::reserve(&mut placed, stands.len(), "prickle placements")?;
    crate::memory::reserve(&mut radii, stands.len(), "prickle limbs")?;
    if node_to_run.is_some() {
        crate::memory::reserve(&mut runs, stands.len(), "prickle runs")?;
    }
    for (p, seat) in &stands {
        let node = p.node as usize;
        let at = bark
            .point(node, seat.origin, seat.outward, seat.radius)
            .ok_or(Error::InvalidInput("a prickle has no bark to stand on"))?;
        // Asked of the bark that is drawn: a flute lies far from a round limb.
        if !left(p.node, at) {
            continue;
        }
        let below = tree.nodes[node].parent.unwrap_or(p.node) as usize;
        let down = tree.nodes[below].position - tree.nodes[node].position;
        let down = bloom::or(down, -Vec3::Y);
        let outward = facing(&bark, node, seat, down, at);
        let own = draw(u64::from(p.turn.to_bits()));
        let lean = |bits: u32| LEANS * (((own >> bits) & 0xffff) as f64 / 65535. - 0.5);
        let round = outward.cross(down);
        let axis = bloom::or(outward + down * lean(0) + round * lean(16), outward);
        let face = bloom::or(down - axis * down.dot(axis), axis.perpendicular());
        placed.push(bloom::matrix(at, axis, face, f64::from(p.size))?);
        radii.push(seat.radius as f32);
        runs.extend(node_to_run.map(|runs| runs[node]));
    }
    if placed.is_empty() {
        return Ok(None);
    }
    let at = |m: &[f32; 16]| Vec3::new(m[12].into(), m[13].into(), m[14].into());
    let mut instances = Instances::new(Reference::round(&mut placed.iter().map(at), 0.));
    crate::memory::reserve(&mut instances.leaves, placed.len(), "prickle store")?;
    for m in &placed {
        match tree.has_sky_visibility() {
            true => instances.push_with_sky(m, tree.quantized_sky_visibility(at(m))),
            false => instances.push(m),
        }
    }
    Ok(Some(Thorns {
        length: prickles.length,
        radii,
        foliage: Foliage {
            element: element(prickles.length, prickles.hook)?,
            instances,
        },
        runs,
    }))
}

#[cfg(test)]
#[path = "thorn_tests.rs"]
mod tests;
