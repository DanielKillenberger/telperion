//! The stages past the skeleton, each run only where the request asks.
#[cfg(feature = "geometry")]
use super::{counted::Counted, Inputs};
use super::{grow::foliage_pack::SprayAxis, PlanInput, Request, Structure};
#[cfg(feature = "geometry")]
use crate::pipeline::field::{self, Grid};
#[cfg(feature = "geometry")]
use crate::pipeline::foliage::Instances;
use crate::{
    pipeline::foliage::{self, plan, Element, Reference},
    tree::{NodeKind, Tree},
    Error, Result,
};

/// Stage 3's artifacts: what the leaves and the field read.
pub(super) struct Prepared {
    #[cfg_attr(not(feature = "geometry"), allow(dead_code))]
    pub(super) axis: SprayAxis,
    pub(super) element: Option<Element>,
    #[cfg(feature = "geometry")]
    pub(super) axils: Vec<crate::pipeline::foliage::Axil>,
    #[cfg(feature = "geometry")]
    pub(super) placement_element: Option<Element>,
    pub(super) leaf_plan: Option<plan::Plan>,
    /// The quantisation box, present exactly where leaves are placed.
    pub(super) reference: Option<Reference>,
    /// The leaf plan's time.
    pub(super) ms: f64,
}

/// Build the drawn leaf element for `tree`: composite spray when the tree carries
/// a closed-loop cauline crown (and no apical rosette), of compound leaves where
/// the canopy groups leaflets (`foliage::compound`), else the single element.
pub(super) fn leaf_element(
    tree: &Tree,
    input: &PlanInput,
    raw: Element,
) -> Result<(Element, SprayAxis, Option<Element>)> {
    use foliage::pinna;
    if pinna::frond(tree, &input.canopy, &input.element)? {
        let divided = pinna::divide(raw, &input.element, &input.canopy, 1)?;
        return Ok((divided, SprayAxis::default(), None));
    }
    // The plan has read the segments one by one, as light does; only the
    // drawing joins them.
    let mixed = foliage::by_shoot(&input.canopy) > 0.;
    if input.canopy.rosette_fronds > 0. && !mixed && foliage::joined::sheeted(&input.canopy) > 0. {
        foliage::canopy_rows(input.canopy, None)?;
        let sheet = foliage::joined::frond(raw, &input.element, &input.canopy)?;
        return Ok((sheet, SprayAxis::default(), None));
    }
    #[cfg(feature = "geometry")]
    if tree.carried.is_some() {
        use super::grow::{build_composite_spray, SHOOTLET_TARGET_AREA};
        // The rows on their rails before any is read: a build that asks
        // for the leaves alone meets them here first.
        foliage::canopy_rows(input.canopy, None)?;
        // A mixed crown shares one blade with its rosettes. It still
        // needs the petiole at every resolution, but no grouping.
        let hand = foliage::hand(&input.canopy, &input.element);
        let count = hand.map(|(rows, _)| rows.leaflet_count as usize);
        let (canopy, leaf) = hand.unwrap_or((input.canopy, input.element));
        let raw = match leaf.length == input.element.length {
            true => raw,
            false => foliage::build_element(leaf)?,
        };
        let target_area = if count.is_some() {
            SHOOTLET_TARGET_AREA
        } else {
            0.
        };
        // A shoot's own leaf is compound where the canopy groups leaflets:
        // the blade drawn once a leaflet, by the law a frond's are.
        let grouped = |leaf: Element, rows: &foliage::ElementParams| match count {
            Some(count) => foliage::compound(leaf, rows, &canopy, count),
            None => Ok(leaf),
        };
        // Cards declare `scaleAppress` dormant; keep it zero through composite
        // assembly too. For non-cards with nonzero `scaleAppress`, derive the
        // grouping ratio from the zero-appression element so fixed-seed walks
        // keep stable shootlet grouping and needle identities across 0 -> 1.
        let scale_appress = leaf.active_appression();
        let grouping_area = if scale_appress > 0.0 {
            let rows = foliage::ElementParams {
                scale_appress: 0.0,
                ..leaf
            };
            let free = foliage::build_element(rows).ok();
            let free = free.map(|e| grouped(e, &rows)).transpose()?;
            free.map(|e| super::grow::spray::element_optical_area(&e))
        } else {
            None
        };
        let areas = (target_area, grouping_area);
        let cover = Counted::new(leaf, canopy, input.traits, count, areas).cover()?;
        let spray = |base, area: Option<f64>| -> Result<_> {
            let area = area.unwrap_or_else(|| super::grow::spray::element_optical_area(&base));
            let (drawn, shoot) = build_composite_spray(
                base,
                target_area,
                &input.traits,
                &leaf,
                &canopy,
                Some(area),
            )?;
            let mut axis = SprayAxis::new(
                shoot,
                target_area / area,
                canopy.opposite_leaves,
                &leaf,
                &input.traits,
            );
            axis.cover = cover;
            Ok((drawn, axis))
        };
        let flush = foliage::flush(&canopy);
        let expand = flush > 0.;
        let divided = count.filter(|&n| n > 1 && pinna::active(&canopy, &leaf));
        if expand || divided.is_some() {
            // Both the grouping decision and the site allocator read the
            // undivided leaf, including its original reach along a twig.
            let whole = grouped(raw.clone(), &leaf)?;
            let area =
                grouping_area.unwrap_or_else(|| super::grow::spray::element_optical_area(&whole));
            let (reference, _) = spray(whole.clone(), Some(area))?;
            let mut drawn = match divided {
                Some(n) => pinna::divide(raw, &leaf, &canopy, n)?,
                None => whole,
            };
            if expand {
                // Use a canonical species seed for the shared spray element so
                // trees of the same species share one `ElementBucket` across seeds;
                // per-spray orientation diversity comes from each shoot's 3D frame.
                drawn = super::grow::spray::fascicle(drawn, flush, 0)?;
            }
            let (drawn, axis) = spray(drawn, Some(area))?;
            return Ok((drawn, axis, Some(reference)));
        }
        let (drawn, axis) = spray(grouped(raw, &leaf)?, grouping_area)?;
        return Ok((drawn, axis, None));
    }
    #[cfg(not(feature = "geometry"))]
    let _ = (tree, input);
    Ok((raw, SprayAxis::default(), None))
}

/// The element and the leaf plan, each only where read, and the box where
/// leaves are placed. The twig's error answers after the element's, as it
/// always did.
pub(super) fn prepare(
    tree: &Tree,
    input: &PlanInput,
    request: Request,
    places: bool,
) -> Result<Prepared> {
    #[cfg(feature = "geometry")]
    let direct_carried = tree.carried.is_some() && input.canopy.rosette_fronds <= 0.0;
    #[cfg(not(feature = "geometry"))]
    let direct_carried = false;

    let mut element = if request.leaves || (request.field.is_some() && !direct_carried) {
        Some(foliage::build_element(input.element)?)
    } else {
        None
    };
    let twig = input.twig.clone()?;
    // Frond boxes and ground rest use the very element that placement sees.
    let frond = element.is_some() && foliage::pinna::frond(tree, &input.canopy, &input.element)?;
    if frond {
        if let Some(raw) = element.take() {
            element = Some(foliage::pinna::divide(
                raw,
                &input.element,
                &input.canopy,
                1,
            )?);
        }
    }
    let (mut leaf_plan, mut ms) = (None, 0.0);
    if let Some(f) = request.field {
        let start = (request.clock)();
        #[cfg(feature = "geometry")]
        if let (true, Some(carried)) = (direct_carried, tree.carried.as_ref()) {
            leaf_plan = plan::plan_carried(
                tree,
                carried,
                input.envelope,
                input.canopy,
                Some(twig),
                &input.surface,
                input.element,
                f.limb_order,
            )?;
        } else if let Some(element) = element.as_ref() {
            leaf_plan = plan::plan_with_furrow(
                tree,
                input.envelope,
                input.canopy,
                Some(twig),
                &input.surface,
                input.furrow_depth,
                element,
                f.limb_order,
                input.seed,
                Reference::grown(tree, input.reach.clone()?).step(),
            )?;
        }
        #[cfg(not(feature = "geometry"))]
        if let Some(element) = element.as_ref() {
            leaf_plan = plan::plan_with_furrow(
                tree,
                input.envelope,
                input.canopy,
                Some(twig),
                &input.surface,
                input.furrow_depth,
                element,
                f.limb_order,
                input.seed,
                crate::math::Vec3::ZERO,
            )?;
        }
        ms = (request.clock)() - start;
    }
    let mut axis = SprayAxis::default();
    #[cfg(feature = "geometry")]
    let mut placement_element = None;
    if request.leaves && !frond {
        if let Some(raw) = element.take() {
            let (drawn, support, _reference) = leaf_element(tree, input, raw)?;
            #[cfg(feature = "geometry")]
            {
                placement_element = _reference;
            }
            element = Some(drawn);
            axis = support;
        }
    }
    // Leaves are placed only where the geometry is compiled in.
    #[cfg(feature = "geometry")]
    let reference = places
        .then(|| {
            input
                .reach
                .clone()
                .map(|reach| Reference::grown(tree, reach))
        })
        .transpose()?;
    #[cfg(not(feature = "geometry"))]
    let reference = places.then_some(Reference::default());
    Ok(Prepared {
        axis,
        #[cfg(feature = "geometry")]
        axils: Vec::new(),
        #[cfg(feature = "geometry")]
        placement_element,
        element,
        leaf_plan,
        reference,
        ms,
    })
}

/// The field read out from the drawn tree (fn-257 R8): its wood and its
/// leaf plan's records, to the request's grid, and where the tree flowers
/// its florets at the sampled season, packed against the bloom box
/// (fn-316), which it hands on so the organ output need not place them
/// again. A family the plan cannot describe is refused by name; no leaf is
/// placed for a field.
#[cfg(feature = "geometry")]
pub(super) fn field(
    tree: &Tree,
    inputs: &Inputs,
    request: Request,
    prepared: &Prepared,
) -> Result<Option<(Grid, f64, Option<Instances>)>> {
    let Some(f) = request.field else {
        return Ok(None);
    };
    let plan = prepared.leaf_plan.as_ref().ok_or(Error::InvalidInput(
        "a field reads the leaf plan, which does not describe this family",
    ))?;
    let start = (request.clock)();
    let organ = match tree.blooms.is_empty() && tree.wood_blooms.is_empty() {
        true => None,
        false => {
            let leaf = Reference::grown(tree, inputs.plan.reach.clone()?);
            let within = foliage::bloom_box(leaf, &inputs.bloom);
            Some(foliage::place_blooms_in(
                tree,
                &inputs.bloom,
                request.season,
                within,
                &prepared.axils,
            )?)
        }
    };
    let grid = field::field(tree, plan, organ.as_ref(), f.n)?;
    Ok(Some((grid, (request.clock)() - start, organ)))
}

/// The structure export: every node's record, in node order.
pub(super) fn structure(tree: &Tree) -> Result<Structure> {
    let mut out = Structure::default();
    out.nodes
        .try_reserve(tree.nodes.len() * 6)
        .map_err(|_| Error::ResourceLimit("structure transfer"))?;
    out.topology
        .try_reserve(tree.nodes.len() * 3)
        .map_err(|_| Error::ResourceLimit("topology transfer"))?;
    for n in &tree.nodes {
        out.nodes.extend([
            n.position.x,
            n.position.y,
            n.position.z,
            n.radius,
            n.start_radius,
            n.base_radius,
        ]);
        out.topology.extend([
            n.parent.unwrap_or(u32::MAX),
            n.branch,
            match n.kind {
                NodeKind::Structural => 0,
                NodeKind::Branch => 1,
                NodeKind::Twig => 2,
            },
        ]);
    }
    let stations = tree.roots.iter().map(|r| r.samples.len()).sum::<usize>();
    let short = |_| Error::ResourceLimit("root transfer");
    out.roots.try_reserve(stations * 5).map_err(short)?;
    out.root_ends.try_reserve(tree.roots.len()).map_err(short)?;
    for run in &tree.roots {
        for s in &run.samples {
            let p = s.position;
            out.roots
                .extend([p.x, p.y, p.z, s.radius, run.half_width(s, p.y)]);
        }
        out.root_ends.push((out.roots.len() / 5) as u32);
    }
    Ok(out)
}
