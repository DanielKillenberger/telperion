//! Direct grower-to-field leaf plan reading `Tree::carried` (`fn-385` R3).
//! Bypasses legacy `bearing_runs` traversal and `build_element` on woody trees
//! while preserving exact limb-system attribution, count conservation, and
//! unsupported-feature refusal by name.
use super::{clumping, supports, Descriptor, Plan};
use crate::{
    envelope::Envelope,
    math::Vec3,
    pipeline::{
        foliage::{canopy, hand, CanopyParams, ElementParams, TwigPlacement},
        grow::{CarriedCrown, SHOOTLET_TARGET_AREA},
        surface::SurfaceParams,
    },
    tree::Tree,
    Error, Result,
};

/// Target leaf-plan `(unit_area_m2, spray_reach_m)` matching composite spray
/// geometry, a compound leaf's `leaflets` its blade drawn that many times
/// along `rachis` metres past its petiole (`foliage::compound`); a card
/// carries no petiole and so no rachis. A spray's copy scales the stalk with
/// the blade, and the stalk's own area can draw the leaf as the other kind
/// of spray than its blades alone plan, so a compound leaf's reach holds both.
fn plan_spray_metrics(element: ElementParams, leaflets: usize, rachis: f64) -> (f64, f64) {
    let target_area = SHOOTLET_TARGET_AREA;
    let base_est = (element.length * element.width * 0.65).max(1e-5) * leaflets as f64;
    let ratio = target_area / base_est;
    let petiole = match leaflets > 1 && !element.card {
        true => element.connector_length + rachis,
        false => 0.,
    };
    let (frond, grouped) = (0.22 + element.length, |k: f64| {
        0.032 * k + element.length * 1.15
    });
    let either = |own: f64, other: f64| match petiole > 0. {
        true => own.max(other) + petiole * 1.15,
        false => own,
    };
    if ratio > 7.5 {
        ((0.10 * target_area).max(0.0007), either(frond, grouped(5.)))
    } else {
        let k = ratio.round().clamp(1.0, 5.0);
        (
            (k * base_est * 0.75).clamp(0.002, 0.005),
            either(grouped(k), frond),
        )
    }
}

/// Build a `Plan` directly from `carried`, skipping legacy twig-run traversal
/// and `build_element`. Returns `None` when `canopy` uses features the field
/// does not read (such as `limb_clumping > 0`), preserving refusal by name.
#[allow(clippy::too_many_arguments)]
pub fn plan_carried(
    tree: &Tree,
    carried: &CarriedCrown,
    envelope: Envelope,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
    surface: &SurfaceParams,
    element: ElementParams,
    limb_order: Option<u32>,
) -> Result<Option<Plan>> {
    surface.validate()?;
    canopy::validate(tree, envelope, p, twig)?;
    if !supports(p, twig) {
        return Ok(None);
    }
    if tree.nodes.len() < 2
        || p.size == 0.0
        || p.cauline == 0.0
        || carried.bearers.is_empty()
        || carried.total_leaf <= 0.0
    {
        return Ok(Some(Plan {
            descriptors: Vec::new(),
            total: 0,
            blade: 0.0,
            seat: 1.0,
            rachis: 0.0,
        }));
    }

    let system = clumping::systems(tree, limb_order.unwrap_or(p.clump_system_order));
    let sc = carried.scale;
    let count = hand(&p, carried.traits.rosette_leaf_cap).unwrap_or(1);
    let (unit_area, spray_reach) = plan_spray_metrics(element, count, p.rachis_length);
    let spray_reach = if count > 1 && super::super::pinna::active(&p, &element) {
        // Extra reach grows with the sag and the length of the pinnules.
        // Include the spray copy's scale and the blade's bend and cup.
        let extra = (element.curl.abs() + 0.12) * element.length + 1.5 * element.width;
        spray_reach + p.pinna_continuation * 1.15 * extra
    } else {
        spray_reach
    };
    let span_cap: usize = carried.bearers.iter().map(|b| b.spans.len()).sum();
    let mut descriptors = Vec::new();
    descriptors
        .try_reserve(span_cap)
        .map_err(|_| Error::ResourceLimit("foliage plan allocation"))?;
    let mut total = 0u32;

    for b in &carried.bearers {
        let n_sp = b.spans.len();
        if n_sp == 0 || b.eff_leaf <= 0.0 {
            continue;
        }
        // The count is the natural tree's at every scale (S1); `blade`
        // carries the enlargement.
        let b_count = (b.eff_leaf / unit_area).ceil().max(1.0) as u32;
        if b_count as usize > p.max_instances {
            return Err(Error::ResourceLimit("foliage instance budget"));
        }
        let sys = system.get(b.node_idx).copied().unwrap_or(0);
        let base = b_count / (n_sp as u32);
        let rem = (b_count % (n_sp as u32)) as usize;
        for (idx, sp) in b.spans.iter().enumerate() {
            let mut c = base + u32::from(idx < rem);
            // Field spans estimate optical coverage without building an element.
            // Sample that estimate at evenly spaced strata on the same wood.
            let zone = envelope.height * p.basal_shedding;
            if zone > 0. && c > 0 {
                let [a, z] = sp.endpoints(tree);
                if a.y.min(z.y) < zone {
                    c = (0..c)
                        .filter(|&k| {
                            let y = a.lerp(z, (k as f64 + 0.5) / c as f64).y;
                            super::super::shoot::basal(zone, y, tree.key(sp.node as usize), k) > 0.
                        })
                        .count() as u32;
                }
            }
            total = total
                .checked_add(c)
                .filter(|&n| n as usize <= p.max_instances)
                .ok_or(Error::ResourceLimit("foliage instance budget"))?;
            if c == 0 {
                continue;
            }
            let r = tree.nodes[sp.node as usize].radius;
            descriptors.push(Descriptor {
                endpoints: sp.endpoints(tree),
                radii: [r, r],
                count: c,
                system: sys,
                side: Vec3::ZERO,
            });
        }
    }

    let blade = (spray_reach * sc).max(element.length * p.size * (1.0 + p.size_variation));
    Ok(Some(Plan {
        descriptors,
        total,
        blade,
        seat: 1.0,
        rachis: 0.0,
    }))
}
