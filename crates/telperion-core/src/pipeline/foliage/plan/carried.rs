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
        grow::{foliage_pack::CarriedSpan, CarriedCrown, SHOOTLET_TARGET_AREA},
        surface::SurfaceParams,
    },
    tree::{NodeKind, Tree},
    Error, Result,
};

/// Target leaf-plan `(unit_area_m2, spray_reach_m, leaves)` matching composite
/// spray geometry: a shoot's leaf area, how far it reaches and the places it
/// takes, one a leaf on a broad shoot and one in all on a shoot of needles.
/// A compound leaf's `leaflets` are its blade drawn that many times along
/// `rachis` metres past its petiole (`foliage::compound`); a card carries no
/// petiole and so no rachis. A spray's copy scales the stalk with the blade,
/// and the stalk's own area can draw the leaf as the other kind of spray than
/// its blades alone plan, so a compound leaf's reach holds both.
fn plan_spray_metrics(element: ElementParams, leaflets: usize, rachis: f64) -> (f64, f64, u32) {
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
    if element.uses_frond(ratio) {
        let area = (0.10 * target_area).max(0.0007);
        (area, either(frond, grouped(5.)), 1)
    } else {
        let k = ratio.round().clamp(1.0, 5.0);
        (
            (k * base_est * 0.75).clamp(0.002, 0.005),
            either(grouped(k), frond),
            k as u32,
        )
    }
}

/// Direct chords follow the lateral pairs, only the last pair can be
/// partly retained. Preserve the field's original integer split within
/// each group, independently of individual twig internode weights.
fn allocations(spans: &[CarriedSpan], lateral: usize, total: u32) -> impl Iterator<Item = u32> {
    let stem = if lateral == 0 {
        total
    } else if lateral == spans.len() {
        0
    } else {
        (total as f64 * spans[lateral].weight).round() as u32
    };
    let side = total - stem;
    let full = spans[..lateral].partition_point(|s| s.pair_retention == 1.);
    let fading = if full == lateral {
        0
    } else {
        let weight = (lateral - full) as f64 * f64::from(spans[full].pair_retention);
        (side as f64 * weight / (full as f64 + weight)).round() as u32
    };
    [
        (full, side - fading),
        (lateral - full, fading),
        (spans.len() - lateral, stem),
    ]
    .into_iter()
    .flat_map(|(n, count)| {
        (0..n as u32).map(move |i| count / n as u32 + u32::from(i < count % n as u32))
    })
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
    let single = CanopyParams {
        leaflet_count: 1.,
        ..p
    };
    let (rows, element) = hand(&p, &element).unwrap_or((single, element));
    let count = rows.leaflet_count as usize;
    let (unit_area, spray_reach, leaves) = plan_spray_metrics(element, count, p.rachis_length);
    let spray_reach = if count > 1 && super::super::pinna::active(&rows, &element) {
        // Extra reach grows with the sag and the length of the pinnules.
        // Include the spray copy's scale and the blade's bend and cup.
        let extra = (element.curl.abs() + 0.12) * element.length + 1.5 * element.width;
        spray_reach + p.pinna_continuation.min(1.) * 1.15 * extra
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
        let shoots = (b.eff_leaf / unit_area).ceil().max(1.0) as u32;
        let b_count = shoots.saturating_mul(leaves);
        if b_count as usize > p.max_instances {
            return Err(Error::ResourceLimit("foliage instance budget"));
        }
        let sys = system.get(b.node_idx).copied().unwrap_or(0);
        let lateral = if p.cauline_stem_share > 0. {
            b.spans
                .partition_point(|sp| tree.nodes[sp.node as usize].kind == NodeKind::Twig)
        } else {
            n_sp
        };
        // A bare twig's leaves are gone, not shared out among the others.
        // What a cut took bore its share too, and has it no more.
        let (whole, lateral) = match b.whole() {
            Some(whole) => {
                let spans = whole.lengths.iter().map(|l| CarriedSpan {
                    node: l.span.map_or(u32::MAX, |at| b.spans[at as usize].node),
                    weight: l.weight,
                    pair_retention: l.pair_retention,
                });
                (Some(spans.collect::<Vec<_>>()), whole.twigs)
            }
            None => (None, lateral),
        };
        let spans = whole.as_ref().unwrap_or(&b.spans);
        for (at, (sp, mut c)) in spans
            .iter()
            .zip(allocations(spans, lateral, b_count))
            .enumerate()
        {
            if let Some(whole) = b.whole() {
                let stands = whole.lengths[at].stands;
                if stands == 0. {
                    continue;
                }
                c = (f64::from(c) * stands).round() as u32;
            }
            // Field spans estimate optical coverage without building an element.
            // Sample that estimate at evenly spaced strata on the same wood.
            if !super::bears(tree, &p, sp.node) {
                continue;
            }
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

#[test]
fn stem_field_preserves_counts_through_pair_fade() {
    let span = CarriedSpan {
        node: 1,
        pair_retention: 1.,
        weight: 0.25,
    };
    let mut spans = vec![span; 4];
    assert_eq!(allocations(&spans, 4, 11).collect::<Vec<_>>(), [3, 3, 3, 2]);
    spans.push(CarriedSpan {
        node: 5,
        pair_retention: 1.,
        weight: 1e-9,
    });
    assert_eq!(
        allocations(&spans, 4, 11).collect::<Vec<_>>(),
        [3, 3, 3, 2, 0]
    );
    spans[4].weight = 0.5;
    spans[2].pair_retention = 0.25;
    spans[3].pair_retention = 0.25;
    assert_eq!(
        allocations(&spans, 4, 20).collect::<Vec<_>>(),
        [4, 4, 1, 1, 10]
    );
    assert_eq!(allocations(&spans[4..], 0, 20).collect::<Vec<_>>(), [20]);
}

#[cfg(feature = "geometry")]
#[test]
fn tiny_flat_broad_leaves_keep_five_seats_without_needle_tiling() {
    use crate::pipeline::{
        foliage::build_element,
        grow::{
            foliage_pack::SprayAxis,
            spray::{build_composite_spray, element_optical_area},
        },
    };
    let traits = crate::presets::Preset::YoshinoCherry
        .parameters()
        .traits
        .to_traits();
    let blade = ElementParams {
        length: 0.010,
        width: 0.007,
        section_roundness: 0.,
        scale_appress: 0.,
        ..Default::default()
    };
    let base = build_element(blade).unwrap();
    let ratio = SHOOTLET_TARGET_AREA / element_optical_area(&base);
    assert!(ratio > 12.);
    let indices = base.indices.len();
    let (leaf, shoot) = build_composite_spray(
        base,
        SHOOTLET_TARGET_AREA,
        &traits,
        &blade,
        &CanopyParams {
            opposite_leaves: 1.,
            ..Default::default()
        },
        None,
    )
    .unwrap();
    leaf.validate().unwrap();
    assert_eq!((leaf.indices.len(), shoot.seats().count()), (indices, 5));
    assert!(shoot.length > 0.);
    assert_eq!(
        SprayAxis::new(shoot, ratio, 1., &blade, &traits).tile_share,
        0.
    );
    assert_eq!(
        plan_spray_metrics(blade, 1, 0.),
        (0.002, 0.032 * 5. + blade.length * 1.15, 5)
    );
}
