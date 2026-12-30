//! A frond crown in the plan. Fronds are placements at the bearing apices, not
//! wood, so no run describes them: every leaflet of every frond, living or
//! dead, is described by its own oriented box. Each is drawn on the frond's
//! stream exactly as placement draws it (`rosette::fronds`,
//! `leaflet::leaflets`, `leaflet::drawn`) and rested on the ground as
//! placement rests it (`rest::leaf`), so the planned leaflet stands where
//! the placed one does.
use super::Descriptor;
use crate::{
    math::Vec3,
    pipeline::foliage::{
        leaflet::{self, Leaflet},
        rest::{self, Wedge},
        rosette::{self, frame},
        CanopyParams, Element,
    },
    rng::Rng,
    tree::Tree,
    Error, Result,
};

/// What packing a leaf into twelve bytes may move a corner by: a millimetre
/// for its position and scale, and half a percent of the corner's distance
/// from the attachment for the rotation's ten-bit codes.
const MARGIN: (f64, f64) = (0.001, 0.005);
/// How far its key may move it, in steps of the box it is stored in, and how
/// much larger or smaller make it (`packed::keyed`).
const KEYED: (f64, f64) = (2.0, 1.0 / 128.0);

/// Appends a box for every leaflet of every rosette and returns how many,
/// before any cull: each apex its own whole fronds and each frond its own
/// leaflets (fn-277), as placement draws them. `system` names each node's
/// limb system, a leaflet taking its apex's. Over the instance budget is an
/// error, as placement's count is. `step` is the position code's of the box
/// the leaves are stored in.
pub(super) fn describe(
    tree: &Tree,
    p: CanopyParams,
    element: &Element,
    seed: u32,
    system: &[u32],
    step: Vec3,
    out: &mut Vec<Descriptor>,
) -> Result<u32> {
    if tree.nodes.len() < 2 || p.size == 0.0 || !rosette::bearing(&p) {
        return Ok(0);
    }
    let budget = || Error::ResourceLimit("foliage instance budget");
    let shape = Shape::of(element, step);
    let mut total = 0usize;
    for placed in rosette::placed(tree, &p, super::super::blade(element)) {
        let rosette::Placed {
            rosette: apex,
            stem,
            frond,
            count: per,
            table: c,
            stalk,
            ..
        } = placed;
        let system = system[apex.apex];
        total = total
            .checked_add(per)
            .filter(|t| *t <= p.max_instances && *t <= u32::MAX as usize)
            .ok_or_else(budget)?;
        out.try_reserve(per)
            .map_err(|_| Error::ResourceLimit("foliage plan allocation"))?;
        let mut rng = rosette::stream(seed, stem, &frond);
        if per == 1 {
            // One blade at the station, turned as `fan` turns it.
            let blade = Leaflet {
                at: frond.at,
                axis: frond.heading,
                run: frond.radial,
                sky: Vec3::Y,
                surface: Vec3::Y,
                share: frond.split.map(|s| rosette::lone(&s, &c)),
            };
            out.push(shape.boxed(&blade, apex.axis, &c, &mut rng, system));
            continue;
        }
        let (_, side) = frame(frond.heading);
        for leaf in leaflet::leaflets(frond.at, frond.heading, (c, Some(stalk)), per, frond.split) {
            out.push(shape.boxed(&leaf, side, &c, &mut rng, system));
        }
    }
    Ok(total as u32)
}

/// The leaf element's box in its own frame: its centre and half extents,
/// the wedge it rests on the ground by, and the step its place is stored in.
struct Shape {
    centre: Vec3,
    half: Vec3,
    wedge: Wedge,
    step: Vec3,
}
impl Shape {
    fn of(element: &Element, step: Vec3) -> Self {
        let first = element.positions.first().copied().unwrap_or(Vec3::ZERO);
        let (lo, hi) = element
            .positions
            .iter()
            .fold((first, first), |(lo, hi), v| {
                (
                    Vec3::new(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z)),
                    Vec3::new(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z)),
                )
            });
        Self {
            centre: (lo + hi) * 0.5,
            half: (hi - lo) * 0.5,
            wedge: Wedge::of(element),
            step,
        }
    }
    /// The oriented box one drawn leaflet stands in, with the packing margin:
    /// its run along the leaf's axis, its side along its flank and its
    /// radius across its face, in the frame it rests in.
    fn boxed(
        &self,
        leaf: &Leaflet,
        normal: Vec3,
        c: &CanopyParams,
        rng: &mut Rng,
        system: u32,
    ) -> Descriptor {
        let (frame, scale) = leaflet::drawn(leaf.axis, [leaf.sky, leaf.run, normal], c, rng);
        let k = scale * leaf.share.unwrap_or(1.0);
        let [flank, axis, face] = rested(frame, k, leaf.at, (&self.wedge, self.step.y));
        let (centre, half) = (self.centre * k, self.half * k);
        let grown = |centre: f64, half: f64| half + (centre.abs() + half) * KEYED.1;
        let reach =
            (centre.length() + half.length()) * MARGIN.1 + MARGIN.0 + KEYED.0 * self.step.length();
        let at = leaf.at + flank * centre.x + axis * centre.y + face * centre.z;
        let run = axis * (grown(centre.y, half.y) + reach);
        Descriptor {
            endpoints: [at - run, at + run],
            radii: [grown(centre.z, half.z) + reach; 2],
            count: 1,
            system,
            side: flank * (grown(centre.x, half.x) + reach),
        }
    }
}

/// The unit frame a leaflet drawn on `frame` at scale `k` from `at` rests
/// in (`rest::leaf`).
fn rested(frame: [Vec3; 3], k: f64, at: Vec3, (wedge, step): (&Wedge, f64)) -> [Vec3; 3] {
    let mut m = [0f32; 16];
    for (c, v) in frame.iter().enumerate() {
        m[c * 4] = (v.x * k) as f32;
        m[c * 4 + 1] = (v.y * k) as f32;
        m[c * 4 + 2] = (v.z * k) as f32;
    }
    (m[12], m[13], m[14], m[15]) = (at.x as f32, at.y as f32, at.z as f32, 1.0);
    let r = rest::leaf(m, wedge, step);
    if r == m {
        return frame;
    }
    std::array::from_fn(|c| {
        Vec3::new(r[c * 4].into(), r[c * 4 + 1].into(), r[c * 4 + 2].into()).normalized()
    })
}
