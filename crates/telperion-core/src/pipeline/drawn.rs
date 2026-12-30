//! Stages 3 and 4 with the geometry compiled in: the rings, the wood, the
//! leaves placed and culled, and the field read out from the drawn tree.
use super::{
    input::{LeafInput, SurfaceInput},
    stage,
    stage::Prepared,
    Inputs, Leaves, Outputs, Request, Schedule, Stages,
};
use crate::memory::stage as tag;
use crate::{
    pipeline::field::Grid,
    pipeline::foliage::{self, Instances, TwigPlacement},
    pipeline::surface::{self, AttachmentSurface, Curve, Faces, Rings, Sweep},
    tree::Tree,
    Result,
};
use std::sync::OnceLock;

/// Flower cells use the same tucked leaf seats as the drawn organ mesh.
pub(super) fn needs_axils(tree: &Tree, inputs: &Inputs, request: Request) -> bool {
    inputs.bloom.axillary_share > 0.
        && tree.carried.is_some()
        && !tree.blooms.is_empty()
        && (request.leaves || request.field.is_some())
}

/// Whether the curve is to say which of its runs each node lies on: a limb's
/// motion reads it, and so does a prickle's.
fn tracks_nodes(tree: &Tree, request: Request) -> bool {
    request.motion || !tree.prickles.is_empty()
}

/// Stages 3 and 4 with the wood and the leaves compiled in.
pub(super) fn outputs(
    tree: &Tree,
    inputs: &Inputs,
    request: Request,
    tracking: Option<&mut crate::mesh::GrowthMetadata>,
) -> Result<Outputs> {
    let mut growth = tracking.filter(|_| !cfg!(target_arch = "wasm32"));
    let keys = growth.as_mut().map(|g| &mut g.leaf_keys);
    let (surface, leaf) = (&inputs.surface, &inputs.leaves);
    let twig = inputs.plan.twig.as_ref().ok().copied();
    // Leaves are placed for their own sake alone; placed with surface
    // contact, they sit on the rings.
    let places = request.leaves;
    let needs_cauline_rings = tree.carried.is_none() || leaf.canopy.rosette_fronds > 0.0;
    let seats = places && leaf.canopy.surface_contact > 0.0 && needs_cauline_rings;
    let rings = OnceLock::new();
    let sweep = || self::rings(tree, surface, request, seats);
    let shared = || rings.get_or_init(sweep).as_ref().map_err(Clone::clone);
    // A curve asked for without the wood (or needed for an opt-in motion rig)
    // is traced on its own, beside the leaves as the wood would be (fn-351).
    let needs_curve = request.curve || request.motion;
    let alone = needs_curve && !request.wood;
    let (wood, planned) = both(
        request.schedule == Schedule::Concurrent && (request.wood || alone) && places,
        || {
            let wood = |r: &(_, _, _)| self::wood(tree, surface, request, &r.0);
            let wood = request.wood.then(|| shared().and_then(wood)).transpose()?;
            let curve = alone.then(|| {
                let start = (request.clock)();
                tag::at(tag::CURVE);
                let floors = [request.detail.min_wood_radius, request.clustered];
                surface::traced_with_extra(
                    tree,
                    surface.height,
                    &surface.params,
                    surface.extra,
                    tracks_nodes(tree, request),
                    floors,
                    request.curve_tables,
                )
                .map(|t| ((t.curve, t.node_to_run), (request.clock)() - start))
            });
            Ok((wood, curve.transpose()?))
        },
        || {
            tag::at(tag::PREPARE);
            // Axils follow full shoot stations, even in a field-only request.
            let axillary = needs_axils(tree, inputs, request);
            let prepare = Request {
                leaves: places || axillary,
                ..request
            };
            let mut prepared = stage::prepare(tree, &inputs.plan, prepare, prepare.leaves)?;
            // Here the element is drawn; the taper before it only measures.
            let mates = prepared.axis.mates();
            let sheet = inputs.plan.canopy.leaflet_join > 0.;
            let drawn = |e| match request.leaves_drawn {
                true => super::foliage::complete(e, mates, sheet),
                false => e,
            };
            prepared.element = prepared.element.map(drawn);
            let seat = match (seats, request.wood) {
                (false, _) => Ok(Seat::Free),
                (true, false) => Ok(Seat::Own),
                (true, true) => shared().map(|r| Seat::Shared(&r.0)),
            };
            tag::at(tag::FOLIAGE);
            let made = match seat {
                Ok(seat) if axillary => {
                    let mut buds = Vec::new();
                    let placed = leaves(
                        tree,
                        inputs,
                        request,
                        &prepared,
                        twig,
                        seat,
                        Some(&mut buds),
                        keys,
                    );
                    prepared.axils = buds;
                    (placed, stage::field(tree, inputs, request, &prepared))
                }
                Ok(seat) => leaves_and_field(tree, inputs, request, &prepared, twig, seat, keys),
                Err(error) => (Err(error), Ok(None)),
            };
            Ok((prepared, made))
        },
    );
    // The wood's error answers first, as it did run in turn.
    let (wood, alone) = wood?;
    let (alone, alone_ms) = alone.unzip();
    let (prepared, (leaves, field)) = planned?;
    let (mut leaves, field) = (leaves?, field?);
    let rings = rings.into_inner().transpose()?;
    let mut stages = Stages {
        plan_ms: prepared.ms,
        curve_ms: alone_ms.unwrap_or(0.0),
        ..Stages::default()
    };
    if let Some((_, _, [curve, own])) = rings {
        [stages.curve_ms, stages.rings_ms] = [curve + stages.curve_ms, own];
    }
    if let Some((_, ms)) = wood {
        stages.wood_ms = ms;
    }
    if let Some((_, [own, placement, cull], _)) = leaves {
        stages.rings_ms += own;
        [stages.placement_ms, stages.cull_ms] = [placement, cull];
    }
    if let Some((_, ms, _)) = field {
        stages.field_ms = ms;
    }
    let (field, florets) = field.map(|(f, _, o)| (f, o)).unzip();
    if !request.leaves {
        for (l, _, owners) in leaves.iter_mut() {
            l.instances = Instances::new(l.instances.reference);
            owners.clear();
        }
    }
    tag::at(tag::STRUCTURE);
    let structure = request
        .structure
        .then(|| stage::structure(tree))
        .transpose()?;
    let (rings, drawn_from) = match rings {
        Some((rings, curve, _)) => (Some(rings), curve),
        None => (None, None),
    };
    #[cfg(test)]
    super::tests::count(|t| {
        let traces = needs_curve && drawn_from.is_none();
        let own = seats && !request.wood && leaves.is_some();
        t.sweeps += u32::from(rings.is_some()) + u32::from(own) + u32::from(traces);
        t.elements += u32::from(prepared.element.is_some());
    });
    let wood = wood
        .zip(rings)
        .map(|((faces, _), rings)| rings.into_mesh(faces));
    tag::at(tag::ORGAN);
    let (organ, clusters) = organ(tree, inputs, request, &prepared, florets.flatten())?;
    let traced_curve = drawn_from.or(alone);
    let bare = request.leaves && !request.leaves_drawn;
    let thorns = match (request.wood || request.leaves) && !bare {
        true => {
            let runs = traced_curve.as_ref().map(|(_, runs)| runs.as_slice());
            foliage::thorns(tree, surface, runs, request.detail.min_wood_radius)?
        }
        false => None,
    };
    let base_radius = traced_curve
        .as_ref()
        .and_then(|(c, _)| {
            c.runs
                .iter()
                .find(|r| r.trunk)
                .or_else(|| c.runs.first())
                .map(|r| r.largest_radius)
        })
        .or_else(|| tree.nodes.first().map(|n| n.radius))
        .unwrap_or(0.05);
    let tree_bounds = traced_curve
        .as_ref()
        .and_then(|(c, _)| c.bounds())
        .or_else(|| wood.as_ref().and_then(|w| w.bounds))
        .unwrap_or(crate::surface::Bounds {
            min: crate::math::Vec3::new(-0.5, 0.0, -0.5),
            max: crate::math::Vec3::new(0.5, inputs.surface.height, 0.5),
        });
    let section_roundness = prepared
        .element
        .as_ref()
        .map_or(inputs.plan.element.section_roundness, |e| {
            e.section_roundness
        });
    let motion_rig = crate::motion::MotionRig::compute(
        inputs.moe_gpa,
        section_roundness,
        tree_bounds,
        base_radius,
    );
    let leaf_owners = leaves
        .as_ref()
        .filter(|_| request.leaves)
        .map(|(_, _, owners)| owners.as_slice());
    if let (Some(g), Some((curve, runs)), Some((leaves, _, owners)), Some(mesh)) = (
        growth,
        traced_curve.as_ref(),
        leaves.as_ref(),
        wood.as_ref(),
    ) {
        g.finish(tree, curve, runs, &leaves.instances, owners, mesh.along);
    }
    let motion = if request.motion {
        match traced_curve.as_ref() {
            Some((c, node_to_run)) => Some(crate::motion::hierarchy_from_curve(
                c,
                leaf_owners,
                node_to_run,
                motion_rig,
                inputs.moe_gpa,
            )?),
            None => None,
        }
    } else {
        None
    };
    let curve = if request.curve {
        traced_curve.map(|(c, _)| c)
    } else {
        None
    };
    let start = (request.clock)();
    let steps = match (request.steps, &curve) {
        (Some(asked), Some(curve)) => {
            let placed = leaves.as_ref().map(|(l, ..)| &l.instances);
            let crown = prepared.element.as_ref().zip(placed);
            super::steps::build(curve, crown, organ.as_ref(), surface.ages, asked)?
        }
        _ => Vec::new(),
    };
    let near = curve
        .as_ref()
        .filter(|_| request.steps.is_some() && request.wood);
    let twigs = near
        .map(|c| super::steps::twigs(c, surface.ages))
        .transpose()?;
    stages.steps_ms = (request.clock)() - start;
    Ok(Outputs {
        steps,
        twigs,
        element: prepared.element,
        plan: prepared.leaf_plan,
        wood,
        curve,
        leaves: leaves.map(|(l, _, _)| l),
        organ,
        thorns,
        clusters,
        field,
        structure,
        motion_rig,
        motion,
        stages,
    })
}

/// Runs `a` and `b`, `a` on a thread of its own where `concurrent` asks and
/// the target has threads, else `a` first. The pair comes back in that order
/// either way.
pub(super) fn both<A: Send, B>(
    concurrent: bool,
    a: impl FnOnce() -> A + Send,
    b: impl FnOnce() -> B,
) -> (A, B) {
    #[cfg(not(target_arch = "wasm32"))]
    if concurrent {
        #[cfg(test)]
        super::tests::count(|t| t.split = true);
        // The stage waits in a slot the thread takes it from, so a thread
        // the system refuses leaves it here to run in turn.
        let slot = std::sync::Mutex::new(Some(a));
        let take = || slot.lock().ok().and_then(|mut a| a.take());
        return std::thread::scope(|scope| {
            let spawned = std::thread::Builder::new()
                .stack_size(STACK)
                .spawn_scoped(scope, || take().map(|a| a()));
            let Ok(handle) = spawned else {
                let a = take().expect("a refused thread leaves its stage")();
                return (a, b());
            };
            let b = b();
            let a = handle
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
                .expect("the thread ran its stage");
            (a, b)
        });
    }
    #[cfg(target_arch = "wasm32")]
    let _ = concurrent;
    (a(), b())
}
#[cfg(not(target_arch = "wasm32"))]
const STACK: usize = 8 << 20;

/// The rows the drawn wood is swept with: the tree's own under the caller's
/// radial cap, with its bark ages where they are asked for.
fn wood_surface_params(
    input: &SurfaceInput,
    request: Request,
) -> (
    crate::surface::SurfaceParams,
    crate::pipeline::surface::fluting::SurfaceExtra,
) {
    let (mut out, mut out_extra) = (input.params, input.extra);
    out_extra.ages = request.bark_ages.then_some(input.ages);
    if let Some(limit) = request.wood_radial_cap {
        out.radial_segments = out.radial_segments.min(limit);
        out_extra.max_sides = Some(limit);
    }
    (out, out_extra)
}

/// Stage 3's rings and the time of the curve and of them: with their coords
/// where the wood is drawn, and their contacts where leaves are seated on
/// them. A wood drawn beside its curve is traced once and drawn from the
/// curve, which comes back with the rings.
pub(super) fn rings(
    tree: &Tree,
    input: &SurfaceInput,
    request: Request,
    seats: bool,
) -> Result<(Rings, Option<(Curve, Vec<u32>)>, [f64; 2])> {
    let start = (request.clock)();
    let mut traced_at = start;
    tag::at(tag::RINGS);
    let (height, params, extra) = (input.height, &input.params, input.extra);
    let (wood_params, wood_extra) = wood_surface_params(input, request);
    let (rings, curve) = if request.wood && (request.curve || request.motion) {
        // The CPU surface is drawn from every run, so a curve shared with it
        // is traced in full at authored params whatever the wood tessellation cap.
        let (nodes, tables) = (tracks_nodes(tree, request), request.curve_tables);
        let floors = [0.0; 2];
        let traced =
            surface::traced_with_extra(tree, height, params, extra, nodes, floors, tables)?;
        traced_at = (request.clock)();
        let rings =
            surface::drawn_from_with_extra(&traced, tree, height, &wood_params, wood_extra, seats)?;
        (rings, Some((traced.curve, traced.node_to_run)))
    } else {
        let sweep = Sweep {
            drawn: request.wood,
            edges: seats,
            distances: false,
        };
        let (sweep_params, sweep_extra) = if request.wood {
            (&wood_params, wood_extra)
        } else {
            (params, extra)
        };
        (
            surface::rings_with_extra(tree, height, sweep_params, sweep_extra, sweep)?,
            None,
        )
    };
    let ms = [traced_at - start, (request.clock)() - traced_at];
    Ok((rings, curve, ms))
}

/// The wood's mesh step around its rings, and its time.
pub(super) fn wood(
    tree: &Tree,
    input: &SurfaceInput,
    request: Request,
    rings: &Rings,
) -> Result<(Faces, f64)> {
    let start = (request.clock)();
    tag::at(tag::FACES);
    // A run is asked again at the sides it was swept with: the tree's own
    // where the wood is drawn from its curve, whatever the cap.
    let (params, extra) = match request.curve || request.motion {
        true => (input.params, input.extra),
        false => wood_surface_params(input, request),
    };
    let faces = surface::faces_with_extra(rings, tree, input.height, &params, extra)?;
    Ok((faces, (request.clock)() - start))
}

/// Where the leaves sit: free of the wood, on rings the wood shares, or on
/// rings they sweep themselves where no wood is drawn.
#[derive(Clone, Copy)]
pub(super) enum Seat<'r> {
    Free,
    Shared(&'r Rings),
    Own,
}

/// The leaves with the time of their own rings, placement and the cull, plus
/// opt-in per-instance bearing `Tree` node indices when `request.motion` is set.
pub(super) type TimedLeaves = Option<(Leaves, [f64; 3], Vec<u32>)>;

/// The leaves and the field, side by side where the schedule allows;
/// neither reads the other.
pub(super) fn leaves_and_field(
    tree: &Tree,
    inputs: &Inputs,
    request: Request,
    prepared: &Prepared,
    twig: Option<TwigPlacement>,
    seat: Seat,
    keys: Option<&mut Vec<u64>>,
) -> (
    Result<TimedLeaves>,
    Result<Option<(Grid, f64, Option<Instances>)>>,
) {
    let both_run = prepared.reference.is_some() && prepared.leaf_plan.is_some();
    both(
        request.schedule == Schedule::Concurrent && both_run,
        || leaves(tree, inputs, request, prepared, twig, seat, None, keys),
        || stage::field(tree, inputs, request, prepared),
    )
}

/// The terminal profile and final placement read exactly the same spray
/// geometry, including the undivided placement element of a pinnate leaf.
pub(super) fn carried_sprays(
    tree: &Tree,
    carried: &super::grow::CarriedCrown,
    input: &super::PlanInput,
    prepared: &Prepared,
    prefix: f64,
    owners: Option<&mut Vec<u32>>,
    coverage: Option<&mut [f32]>,
    axils: Option<&mut Vec<crate::pipeline::foliage::Axil>>,
    keys: Option<&mut Vec<u64>>,
    laid: Option<&mut Vec<[f32; 3]>>,
) -> Result<Instances> {
    super::grow::place_carried_sprays(
        tree,
        carried,
        prepared
            .placement_element
            .as_ref()
            .or(prepared.element.as_ref())
            .unwrap(),
        prepared.axis,
        (&input.canopy, input.envelope.height),
        prepared.reference.unwrap_or_default(),
        prefix,
        owners,
        coverage,
        axils,
        keys,
        laid,
    )
}

/// Placement and the cull, timed apart, and the retained leaves' bounds
/// where leaves were asked for. Seated leaves read their rings in place and
/// free what they own of them once placed.
fn leaves(
    tree: &Tree,
    inputs: &Inputs,
    request: Request,
    prepared: &Prepared,
    twig: Option<TwigPlacement>,
    seat: Seat,
    axils: Option<&mut Vec<crate::pipeline::foliage::Axil>>,
    keys: Option<&mut Vec<u64>>,
) -> Result<TimedLeaves> {
    // Keep native key generation out of Wasm even when leaves is not inlined.
    let mut keys = keys.filter(|_| !cfg!(target_arch = "wasm32"));
    let (Some(reference), Some(element)) = (prepared.reference, prepared.element.as_ref()) else {
        return Ok(None);
    };
    let clock = request.clock;
    let input: &LeafInput = &inputs.leaves;
    let envelope = input.envelope;
    let start = clock();
    let own = match seat {
        Seat::Own => Some(rings(tree, &inputs.surface, request, true)?.0),
        _ => None,
    };
    let rung = clock();
    let rings = match seat {
        Seat::Shared(rings) => Some(rings),
        _ => own.as_ref(),
    };
    let contacts = rings.map(AttachmentSurface::on_wood).transpose()?;
    let wants_laid = request.laid && request.leaves;
    // A frond's leaflets are laid at the tip that bears them.
    let record_owners = (request.motion || request.laid) && request.leaves;
    let prefix = if request.leaves {
        request.detail.foliage_prefix
    } else {
        0.
    };
    let mut laid = wants_laid.then(Vec::new);
    let (mut placed, mut owners) = if let Some(carried) = &tree.carried {
        let mut cauline_owners = Vec::new();
        let cauline = if input.canopy.cauline > 0.0 && input.canopy.size > 0.0 {
            carried_sprays(
                tree,
                carried,
                &inputs.plan,
                prepared,
                prefix,
                record_owners.then_some(&mut cauline_owners),
                None,
                axils,
                keys.as_deref_mut(),
                laid.as_mut(),
            )?
        } else {
            Instances::new(reference)
        };
        if !request.leaves {
            return Ok(None);
        }
        if input.canopy.rosette_fronds > 0.0 {
            let mut ros_canopy = input.canopy;
            ros_canopy.cauline = 0.0;
            if foliage::by_shoot(&input.canopy) > 0.0 {
                // The one element is a shoot here: each leaflet of a frond is
                // drawn as one that holds a leaflet's leaf.
                let blade = foliage::build_element(inputs.plan.element)?;
                let [one, shoot] = [&blade, element].map(super::grow::spray::element_optical_area);
                ros_canopy.size *= (one / shoot).sqrt();
            }
            let mut ros_laid = wants_laid.then(Vec::new);
            let (mut rosette, mut ros_owners) = foliage::place_laid(
                tree,
                envelope,
                input.seed,
                ros_canopy,
                twig,
                contacts.as_ref(),
                (reference, element),
                record_owners,
                ros_laid.as_mut(),
            )?;
            if prefix < 1.0 {
                let ros_owned = record_owners.then_some(&mut ros_owners);
                let ros_laid = ros_laid.as_mut();
                foliage::order_with_keys(&mut rosette, element, ros_owned, None, ros_laid)?;
                let ros_owned = record_owners.then_some(&mut ros_owners);
                foliage::truncate_prefix(&mut rosette, ros_owned, prefix);
            }
            if let (Some(laid), Some(own)) = (&mut laid, &ros_laid) {
                let own = &own[..rosette.len()];
                crate::memory::reserve(laid, laid.len() + own.len(), "foliage places")?;
                laid.extend(own);
            }
            let merged = merge_instances(cauline, rosette);
            if record_owners {
                cauline_owners
                    .try_reserve_exact(ros_owners.len())
                    .map_err(|_| crate::Error::Memory {
                        store: "foliage motion owners",
                        needed: (ros_owners.len() as u64)
                            .saturating_mul(std::mem::size_of::<u32>() as u64),
                    })?;
                cauline_owners.extend_from_slice(&ros_owners);
            }
            (merged, cauline_owners)
        } else {
            (cauline, cauline_owners)
        }
    } else {
        foliage::place_laid(
            tree,
            envelope,
            input.seed,
            input.canopy,
            twig,
            contacts.as_ref(),
            (reference, element),
            record_owners,
            laid.as_mut(),
        )?
    };
    drop(contacts);
    drop(own);
    // Every prefix of the leaves covers the whole crown (fn-389 R2); the
    // organs keep their own order, which their rachises read.
    if let Some(k) = keys.as_mut() {
        crate::mesh::GrowthMetadata::extend_keys(tree, k, &owners);
    }
    foliage::order_with_keys(
        &mut placed,
        element,
        record_owners.then_some(&mut owners),
        keys,
        laid.as_mut(),
    )?;
    // A crown with no carried sprays keeps its detail's prefix of that order.
    if tree.carried.is_none() {
        foliage::truncate_prefix(&mut placed, record_owners.then_some(&mut owners), prefix);
        if let Some(laid) = &mut laid {
            laid.truncate(placed.len());
        }
    }
    let placed_at = clock();
    let placed_count = placed.len();
    foliage::admit(&placed, element)?;
    let instances = placed;
    let bounds = if request.leaves {
        instances.bounds_validated(element)?
    } else {
        None
    };
    let leaves = Leaves {
        retained: instances.len(),
        instances,
        placed: placed_count,
        bounds,
        laid,
    };
    let ms = [rung - start, placed_at - rung, clock() - placed_at];
    Ok(Some((leaves, ms, owners)))
}

/// The flowers (fn-216): where leaves are asked for and the tree's ages
/// flower, the organ element and its florets, packed against the leaves'
/// box (`foliage::bloom_box`), or their own
/// where the tree has no leaf box; none where nothing flowers. The field's
/// florets use the same season and placement, including fruit.
fn organ(
    tree: &Tree,
    inputs: &Inputs,
    request: Request,
    prepared: &Prepared,
    field: Option<Instances>,
) -> Result<(Option<crate::mesh::Foliage>, Option<foliage::Clusters>)> {
    let wanted = request.leaves && request.leaves_drawn;
    if !wanted || (tree.blooms.is_empty() && tree.wood_blooms.is_empty()) {
        return Ok((None, None));
    }
    let element = foliage::bloom_element(&inputs.bloom)?;
    let p = &inputs.bloom;
    let whole = |(instances, clusters)| (instances, Some(clusters));
    let (instances, clusters) =
        match (prepared.reference, field) {
            (Some(leaf), Some(placed)) if !request.full_bloom_phenology => {
                debug_assert_eq!(placed.reference, foliage::bloom_box(leaf, p));
                (placed, None)
            }
            (Some(leaf), _) if request.full_bloom_phenology => {
                let within = foliage::bloom_box(leaf, p);
                let axils = &prepared.axils;
                whole(foliage::place_blooms_in_full_phenology(
                    tree,
                    p,
                    request.season,
                    within,
                    axils,
                )?)
            }
            (Some(leaf), _) => (
                foliage::place_blooms_in(
                    tree,
                    p,
                    request.season,
                    foliage::bloom_box(leaf, p),
                    &prepared.axils,
                )?,
                None,
            ),
            (None, _) if request.full_bloom_phenology => whole(
                foliage::place_blooms_full_phenology(tree, p, request.season)?,
            ),
            (None, _) => (foliage::place_blooms(tree, p, request.season)?, None),
        };
    Ok((Some(crate::mesh::Foliage { element, instances }), clusters))
}

/// Merge cauline spray instances and rosette frond instances into one quantized
/// `Instances`, whose `source_prefix` is the share both kept of their full crowns.
fn merge_instances(a: Instances, b: Instances) -> Instances {
    let full = |i: &Instances| i.len() as f64 / f64::from(i.source_prefix);
    let whole = full(&a) + full(&b);
    let kept = (a.len() + b.len()) as f64;
    let mut out = merged(a, b);
    if whole > 0.0 {
        out.source_prefix = ((kept / whole) as f32).clamp(1e-4, 1.0);
    }
    out
}

fn merged(mut a: Instances, b: Instances) -> Instances {
    if b.is_empty() {
        return a;
    }
    if a.is_empty() {
        return b;
    }
    let keep_sky = !a.sky_visibility.is_empty() || !b.sky_visibility.is_empty();
    if a.reference == b.reference {
        if keep_sky {
            if a.sky_visibility.is_empty() {
                a.sky_visibility.resize(a.leaves.len(), 255);
            }
            if b.sky_visibility.is_empty() {
                a.sky_visibility
                    .resize(a.leaves.len() + b.leaves.len(), 255);
            } else {
                a.sky_visibility.extend_from_slice(&b.sky_visibility);
            }
        }
        a.leaves.extend_from_slice(&b.leaves);
        return a;
    }
    let (ra, rb) = (a.reference, b.reference);
    let (ma, mb) = (ra.max(), rb.max());
    let min = crate::math::Vec3::new(
        ra.min.x.min(rb.min.x),
        ra.min.y.min(rb.min.y),
        ra.min.z.min(rb.min.z),
    );
    let max = crate::math::Vec3::new(ma.x.max(mb.x), ma.y.max(mb.y), ma.z.max(mb.z));
    let merged_ref = foliage::Reference::spanning(min, max);
    let mut out = Instances::new(merged_ref);
    for (src, r) in [(a, ra), (b, rb)] {
        for (idx, &lf) in src.leaves.iter().enumerate() {
            let packed = merged_ref.pack(&r.unpack(lf));
            let mut packed = foliage::keyed(packed, foliage::key(lf));
            if foliage::withered(lf) {
                packed[2] |= foliage::WITHERED;
            }
            out.leaves.push(packed);
            if keep_sky {
                out.sky_visibility
                    .push(src.sky_visibility.get(idx).copied().unwrap_or(255));
            }
        }
    }
    out
}

#[cfg(test)]
mod motion_provenance_tests {
    use super::*;
    use crate::math::Vec3;
    use crate::motion::{hierarchy_from_curve, MotionRig};
    use crate::pipeline::surface::SurfaceParams;
    use crate::tree::Node;

    /// A potential bearing span need not win a slot, and even a fitted slot
    /// may have shed its foliage. Audit against the owners actually packed.
    #[test]
    fn evergreen_bare_ends_keep_their_solved_radius() {
        use crate::pipeline::{clothe, skeleton, GrowInput};
        let mut f = crate::presets::Preset::EuropeanBeech.parameters();
        f.age = 8.;
        f.canopy.apical_tuft = 1.;
        f.canopy.axillary_flush = 0.85;
        f.canopy.basal_shedding = 0.35;
        let original = skeleton(GrowInput::of(&f).unwrap()).unwrap().tree;
        let inputs = Inputs::grown(&f, &original);
        let request = Request {
            motion: true,
            ..Request::drawn()
        };
        for keep in [1., 0.1, 0.] {
            let mut tree = original.clone();
            tree.carried.as_mut().unwrap().season_leaf_keep = keep;
            clothe(&mut tree, &inputs, request).unwrap();
            let plan = stage::prepare(&tree, &inputs.plan, request, true).unwrap();
            let (_, _, owners) =
                leaves(&tree, &inputs, request, &plan, None, Seat::Free, None, None)
                    .unwrap()
                    .unwrap();
            let mut seated = vec![false; tree.nodes.len()];
            for i in owners {
                seated[i as usize] = true;
            }
            let mut tapered = 0;
            let mut bare = 0;
            for (i, node) in tree.nodes.iter().enumerate() {
                if node.radius == original.nodes[i].radius {
                    continue;
                }
                let parent = node.parent.unwrap() as usize;
                let bent = tree.nodes[parent].branch == node.branch && tree.leafy_ends[parent];
                if !seated[i] && !(bent && seated[parent]) {
                    bare += 1;
                }
                if node.radius < original.nodes[i].radius * 0.1 {
                    tapered += 1;
                }
            }
            assert_eq!(bare, 0, "tapered bare terminals at retention {keep}");
            assert_eq!(tapered > 0, keep > 0.);
        }
    }

    #[test]
    fn foliage_limb_provenance_distinguishes_crossing_branches() {
        // Trunk (0 -> 1 -> 2) with two lateral branches (3 -> 4 and 5 -> 6)
        // whose segments cross at the exact same 3D coordinate (1.0, 2.0, 0.0).
        let mk = |parent: u32, x: f64, y: f64, z: f64, r: f64| Node {
            parent: Some(parent),
            position: Vec3::new(x, y, z),
            radius: r,
            start_radius: r,
            ..Node::root()
        };
        let nodes = vec![
            Node {
                radius: 0.25,
                start_radius: 0.25,
                ..Node::root()
            },
            mk(0, 0.0, 1.5, 0.0, 0.20),
            mk(1, 0.0, 3.0, 0.0, 0.15),
            mk(2, 0.0, 4.0, 0.0, 0.12),
            // Branch A leaves node 1, rises through (1.0, 2.0, 0.0) to (2.0, 2.5, 0.0).
            mk(1, 1.0, 2.0, 0.0, 0.06),
            mk(4, 2.0, 2.5, 0.0, 0.04),
            // Branch B leaves node 2, drops through the exact same (1.0, 2.0, 0.0) to (2.0, 1.0, 0.0).
            mk(2, 1.0, 2.0, 0.0, 0.05),
            mk(6, 2.0, 1.0, 0.0, 0.03),
        ];
        let tree = Tree {
            crossover: nodes.len(),
            nodes,
            ..Tree::default()
        };
        let traced =
            surface::traced_with(&tree, 4.0, &SurfaceParams::default(), true, 0.0).unwrap();
        let owners = [4u32, 5u32, 6u32, 7u32];
        let hier = hierarchy_from_curve(
            &traced.curve,
            Some(&owners),
            &traced.node_to_run,
            MotionRig::default(),
            10.0,
        )
        .unwrap();
        assert_eq!(hier.limbs.len(), 3, "trunk + branch A + branch B");
        assert_eq!(hier.foliage_limbs.len(), 4);
        assert_eq!(
            hier.foliage_limbs[0], hier.foliage_limbs[1],
            "nodes 3 and 4 belong to branch A's single limb"
        );
        assert_eq!(
            hier.foliage_limbs[2], hier.foliage_limbs[3],
            "nodes 5 and 6 belong to branch B's single limb"
        );
        assert_ne!(
            hier.foliage_limbs[0], hier.foliage_limbs[2],
            "coincident crossing nodes 3 and 5 must resolve to their distinct topological limbs"
        );

        // Zero-cost provenance gate: traced_with(..., false) allocates no node_to_run map.
        let untracked =
            surface::traced_with(&tree, 4.0, &SurfaceParams::default(), false, 0.0).unwrap();
        assert!(untracked.node_to_run.is_empty());
    }

    #[test]
    fn place_on_tracked_records_per_station_owner_across_codominant_fork() {
        use crate::envelope::Envelope;
        use crate::pipeline::foliage::{build_element, CanopyParams, ElementParams, Reference};
        // A shoot where node 1 forks into a thinner primary (2) and a thicker
        // codominant sibling (3): `shoots()` follows the widest child (0->1->3),
        // while `surface::paths` splits codominant node 3 onto its own CurveRun!
        // Per-station ownership must assign leaves on 0->1 to node 1's limb and
        // leaves on 1->3 to node 3's distinct limb.
        let mk = |parent: u32, x: f64, y: f64, r: f64| Node {
            parent: Some(parent),
            position: Vec3::new(x, y, 0.0),
            radius: r,
            start_radius: r,
            ..Node::root()
        };
        let mut nodes = vec![
            Node {
                radius: 0.015,
                start_radius: 0.015,
                ..Node::root()
            },
            mk(0, 0.0, 1.0, 0.014),
            mk(1, -0.5, 2.0, 0.010),
            mk(1, 0.5, 2.0, 0.013),
        ];
        nodes[3].codominant = Some(1.0);
        let tree = Tree {
            crossover: nodes.len(),
            nodes,
            ..Tree::default()
        };
        let traced =
            surface::traced_with(&tree, 2.0, &SurfaceParams::default(), true, 0.0).unwrap();
        let run1 = traced.node_to_run[1];
        let run3 = traced.node_to_run[3];
        assert_ne!(
            run1, run3,
            "codominant sibling must live on a distinct CurveRun"
        );
        let element = build_element(ElementParams::default()).unwrap();
        let oak = crate::presets::Preset::OregonWhiteOak.parameters();
        let envelope = Envelope {
            height: 2.0,
            crown_base: 0.0,
            ..Envelope::default()
        };
        let canopy = CanopyParams {
            cauline: 1.0,
            spacing: 0.12,
            shoot_radius: 1.0,
            surface_contact: 0.0,
            size: 0.10,
            ..oak.canopy
        };
        let reference = Reference::spanning(Vec3::new(-2.0, -1.0, -2.0), Vec3::new(2.0, 3.0, 2.0));
        let (instances, owners) = foliage::place_on_tracked(
            &tree, envelope, 7, canopy, None, None, reference, &element, true,
        )
        .unwrap();
        assert_eq!(owners.len(), instances.leaves.len());
        assert!(!owners.is_empty());
        let hier = hierarchy_from_curve(
            &traced.curve,
            Some(&owners),
            &traced.node_to_run,
            MotionRig::default(),
            10.0,
        )
        .unwrap();
        assert!(
            hier.foliage_limbs.contains(&run1) && hier.foliage_limbs.contains(&run3),
            "per-station provenance must preserve both limbs across a codominant fork (run1={run1}, run3={run3}, got={:?})",
            hier.foliage_limbs
        );
    }
}
