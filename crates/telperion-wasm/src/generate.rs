//! What the C-ABI makes of a build request: the core's pipeline runs the
//! stages, and this reads the request and hands the artifacts on as buffers
//! and metadata. A field request names its grid and reads the leaf plan; it
//! places no leaf, and a family the plan cannot describe is refused by name.
use crate::{clock, motion::Motion};
use serde_json::{json, Value};
use std::cell::RefCell;
use telperion_core::{
    field::Grid, foliage, math::Vec3, params, pipeline, steps, surface, Error, Result,
};
use telperion_materials::{
    cpu::bake_leaf_maps,
    frame,
    inputs::{bark_marks, bark_place, peel_inputs},
    outline::leaf_mask,
    BandShares, BarkBakeInputs, LeafBakeInputs,
};

#[derive(Default)]
pub(crate) struct Output {
    pub(crate) surface: Option<surface::SurfaceMesh>,
    pub(crate) element_positions: Vec<f32>,
    pub(crate) element_indices: Vec<u32>,
    pub(crate) element_coords: Vec<f32>,
    /// The indices of the element's own levels, coarsest first; the metadata
    /// says where each starts and ends and how far it strays.
    pub(crate) element_levels: Vec<u32>,
    /// How the blades its coarser levels alone draw show (`frame::flat`).
    pub(crate) element_blades: Vec<u8>,
    /// The leaf's outline (`leaf_mask`); empty where nothing cuts it.
    pub(crate) mask: Vec<u8>,
    pub(crate) instances: foliage::Instances,
    /// The flowers, a second foliage: their element's positions and
    /// indices and their florets, packed against their own reference; none
    /// where the tree flowers nowhere or no foliage was asked for.
    pub(crate) organ_positions: Vec<f32>,
    pub(crate) organ_indices: Vec<u32>,
    pub(crate) organ_coords: Vec<f32>,
    pub(crate) organ_levels: Vec<u32>,
    pub(crate) organ_hinges: Vec<[[f32; 3]; 2]>,
    pub(crate) organ: Option<foliage::Instances>,
    /// The prickles on its bark; none where it bears none.
    pub(crate) prickles: Option<Prickles>,
    pub(crate) structure: Vec<f64>,
    pub(crate) topology: Vec<u32>,
    pub(crate) roots: Vec<f64>,
    pub(crate) root_ends: Vec<u32>,
    pub(crate) field: FieldCells,
    /// The whole tree from coarse to fine, where steps were asked for.
    pub(crate) steps: Vec<steps::Step>,
    pub(crate) twigs: Option<steps::Twigs>,
    /// The tree's wind solver and limb ids, where motion was asked for.
    pub(crate) motion: Option<Motion>,
}
/// Prickles as the binding hands them on: their mesh, how far up it each of its
/// vertices is, its levels, where each stands and how wide across its limb.
pub(crate) struct Prickles {
    pub(crate) positions: Vec<f32>,
    pub(crate) up: Vec<f32>,
    pub(crate) levels: Vec<u32>,
    pub(crate) widths: Vec<f32>,
    pub(crate) instances: foliage::Instances,
}
/// The field's grid as the binding hands it on, one entry a cell in the
/// grid's order: the flags (wood 1, foliage 2, flowers 4), the leaf
/// estimate, the limb system (`u32::MAX` for none), the thickest wood
/// radius and the florets (fn-316).
#[derive(Default)]
pub(crate) struct FieldCells {
    pub(crate) occupancy: Vec<u8>,
    pub(crate) leaves: Vec<f32>,
    pub(crate) limbs: Vec<u32>,
    pub(crate) wood_radii: Vec<f32>,
    pub(crate) flowers: Vec<f32>,
}
impl FieldCells {
    fn of(grid: &Grid) -> Result<Self> {
        let n = grid.cells.len();
        let mut out = Self::default();
        for reserve in [
            out.occupancy.try_reserve_exact(n),
            out.leaves.try_reserve_exact(n),
            out.limbs.try_reserve_exact(n),
            out.wood_radii.try_reserve_exact(n),
            out.flowers.try_reserve_exact(n),
        ] {
            reserve.map_err(|_| Error::ResourceLimit("field output"))?;
        }
        for c in &grid.cells {
            let flowers = u8::from(c.flowers > 0.0) << 2;
            out.occupancy
                .push(u8::from(c.wood) | (u8::from(c.foliage) << 1) | flowers);
            out.leaves.push(c.leaves as f32);
            out.limbs.push(c.limb.unwrap_or(u32::MAX));
            out.wood_radii.push(c.wood_radius as f32);
            out.flowers.push(c.flowers as f32);
        }
        Ok(out)
    }
}
/// Texels a side of a leaf's maps where their mean alone is wanted.
const MEAN_EDGE: u32 = 32;

/// Three f32 a point.
fn flat(points: &[Vec3]) -> Vec<f32> {
    let each = |p: &Vec3| [p.x as f32, p.y as f32, p.z as f32];
    points.iter().flat_map(each).collect()
}

thread_local! {
    /// The last leaf's outline and roundness, and its mask: a tree built
    /// again, a year older or with another seed, draws the same leaf.
    static MASK: RefCell<([f32; 13], Vec<u8>)> = const { RefCell::new(([0.0; 13], Vec::new())) };
}
/// An element's levels as the metadata names them.
fn ladder(element: &foliage::Element) -> Value {
    let level = |l: &foliage::Level| json!([l.indices.start, l.indices.end, l.deviation]);
    element.levels.iter().map(level).collect()
}

fn mask(outline: &[f32; 12], roundness: f32) -> Vec<u8> {
    let mut leaf = [roundness; 13];
    leaf[..12].copy_from_slice(outline);
    MASK.with(|held| {
        let mut held = held.borrow_mut();
        if held.0 != leaf {
            *held = (leaf, leaf_mask(outline, roundness).unwrap_or_default());
        }
        held.1.clone()
    })
}
fn bounds(min: Vec3, max: Vec3) -> Value {
    json!({"min":[min.x,min.y,min.z],"max":[max.x,max.y,max.z]})
}
/// The twig detail a build at its node budget kept, in sixteenths of a
/// generation; null where the budget took none, so a reduced tree reads apart
/// from a full one.
fn twig_detail(d: telperion_core::tree::Diagnostics) -> Option<u16> {
    d.reduced().then_some(d.twig_detail).flatten()
}

/// The field selection: absent or `false` asks for no field;
/// `{"n": n}` the grid of `n` cells a side at the family's limb order, and
/// `{"n": n, "limbOrder": k}` at order `k`.
fn field_request(v: Option<&Value>) -> Result<Option<pipeline::FieldRequest>> {
    let Some(v) = v else { return Ok(None) };
    if v.as_bool() == Some(false) {
        return Ok(None);
    }
    let refused = Error::InvalidInput("field request");
    let o = v.as_object().ok_or(refused.clone())?;
    if o.keys().any(|k| k != "n" && k != "limbOrder") {
        return Err(refused);
    }
    let whole = |key: &str| -> Result<Option<u32>> {
        o.get(key)
            .map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()))
            .map(|n| n.ok_or(refused.clone()))
            .transpose()
    };
    let n = whole("n")?.ok_or(refused.clone())?;
    Ok(Some(pipeline::FieldRequest {
        n,
        limb_order: whole("limbOrder")?,
    }))
}
/// The generation-time detail: absent is full detail; `{"minWoodRadius": r,
/// "foliagePrefix": p}`, either member optional, reduces wood below `r`
/// metres in radius while keeping supports for the `p` share of leaves.
fn detail_request(v: Option<&Value>) -> Result<pipeline::Detail> {
    let Some(v) = v else {
        return Ok(pipeline::Detail::FULL);
    };
    let refused = Error::InvalidInput("detail request");
    let o = v.as_object().ok_or(refused.clone())?;
    if o.keys()
        .any(|k| k != "minWoodRadius" && k != "foliagePrefix")
    {
        return Err(refused);
    }
    let number = |key: &str, full: f64| -> Result<f64> {
        o.get(key)
            .map_or(Some(full), Value::as_f64)
            .ok_or(refused.clone())
    };
    let detail = pipeline::Detail {
        min_wood_radius: number("minWoodRadius", 0.0)?,
        foliage_prefix: number("foliagePrefix", 1.0)?,
    };
    detail.validate()?;
    Ok(detail)
}
/// The steps of detail: absent or `false` asks for none, `true` for the
/// usual ones and `{"finest": metres}` for groups down to that size, with
/// `"wood": metres` for the wood alone down to that one.
fn steps_request(v: Option<&Value>) -> Result<Option<steps::StepsRequest>> {
    let refused = || Error::InvalidInput("steps request");
    match v {
        None | Some(Value::Bool(false)) => Ok(None),
        Some(Value::Bool(true)) => Ok(Some(steps::StepsRequest::default())),
        Some(Value::Object(o)) if o.keys().all(|k| k == "finest") => {
            let finest = o.get("finest").and_then(Value::as_f64);
            let finest = finest.ok_or_else(refused)?;
            Ok(Some(steps::StepsRequest { finest }))
        }
        _ => Err(refused()),
    }
}
pub(crate) fn generate(v: Value) -> Result<(Output, Value)> {
    let object = v
        .as_object()
        .ok_or(Error::InvalidInput("build request object"))?;
    if object
        .keys()
        .any(|k| !["family", "outputs", "detail"].contains(&k.as_str()))
    {
        return Err(Error::InvalidInput("unknown request member"));
    }
    let f = params::parse(
        v.get("family")
            .ok_or(Error::InvalidInput("family missing"))?,
    )?;
    let flags = v
        .get("outputs")
        .and_then(Value::as_object)
        .ok_or(Error::InvalidInput("outputs object"))?;
    for (k, v) in flags {
        match k.as_str() {
            "surface" | "foliage" | "mask" | "structure" | "motion" if v.is_boolean() => {}
            "field" | "steps" => {}
            "surface" if v == "limbs" => {}
            "motion" => {
                return Err(Error::InvalidInput(
                    "output selection: motion takes true or false",
                ))
            }
            _ => return Err(Error::InvalidInput("output selection")),
        }
    }
    let field = field_request(flags.get("field"))?;
    let steps = steps_request(flags.get("steps"))?;
    let detail = detail_request(v.get("detail"))?;
    let wants = |key: &str| flags.get(key).and_then(Value::as_bool).unwrap_or(false);
    // Motion reads the wood's curve and the run each leaf hangs on.
    let moves = wants("motion");
    // The wood beside the gathered twigs, which the steps bring.
    let limbs = flags.get("surface").is_some_and(|v| v == "limbs");
    if limbs && steps.is_none() {
        return Err(Error::InvalidInput(
            "output selection: limbs are what the twigs of `steps` leave; ask for steps too",
        ));
    }
    let wood = limbs || wants("surface");
    let built = pipeline::build(
        &f,
        pipeline::Request {
            wood,
            leaves: wants("foliage"),
            field,
            structure: wants("structure"),
            curve: moves,
            // The module hands out no curve, so nothing is drawn from one.
            curve_tables: false,
            motion: moves,
            steps,
            clock,
            detail,
            bark_ages: true,
            ..Default::default()
        },
    )?;
    telperion_core::memory::stage::at(telperion_core::memory::stage::HANDOUT);
    let (tree, mut o) = (&built.skeleton.tree, built.outputs);
    // The limbs as both entries name them (fn-317 R4c).
    if let Some(grid) = &mut o.field {
        grid.name_limbs();
    }
    if let (true, Some(wood), Some(twigs)) = (limbs, &mut o.wood, &o.twigs) {
        wood.keep_limbs(twigs.under)?;
    }
    let mut out = Output {
        surface: o.wood,
        steps: o.steps,
        twigs: o.twigs,
        field: o
            .field
            .as_ref()
            .map(FieldCells::of)
            .transpose()?
            .unwrap_or_default(),
        ..Output::default()
    };
    let grid = o.field.as_ref().map(|g| {
        let f = g.frame;
        json!({"n": f.n, "cell": f.cell, "origin": [f.origin.x, f.origin.y, f.origin.z]})
    });
    let mut anatomy = Value::Null;
    let mut leaf_bounds = Value::Null;
    let (mut levels, mut organ_levels) = (json!([]), json!([]));
    let (mut placed_count, mut retained_count) = (0, 0);
    let places = o.leaves.is_some();
    if let Some(leaves) = o.leaves {
        (placed_count, retained_count) = (leaves.placed, leaves.retained);
        leaf_bounds = leaves.bounds.map_or(Value::Null, |b| bounds(b.min, b.max));
        out.instances = leaves.instances;
    }
    let masked = flags.get("mask").and_then(Value::as_bool).unwrap_or(true);
    let drawn = o
        .element
        .as_ref()
        .filter(|_| wants("foliage") || steps.is_some());
    // What the steps' leaves need, whether or not the caller takes a mask.
    let cut = drawn.is_some_and(|b| !out.steps.is_empty() && steps::cuts_steps(b));
    let masked = masked && (cut || wants("foliage"));
    if let Some(a) = drawn.and_then(|b| b.anatomy.as_ref()).filter(|_| masked) {
        let roundness = drawn.map_or(0.0, |b| b.section_roundness);
        out.mask = mask(&a.outline, roundness as f32);
    }
    if let Some(blade) = o.element.as_ref().filter(|_| wants("foliage")) {
        anatomy = blade.anatomy.as_ref().map_or(Value::Null, |a| json!({
            "unit": match a.unit { foliage::FoliageUnit::Leaf => "leaf", foliage::FoliageUnit::Needle => "needle" },
            "outline": a.outline,
            "vertices": [a.vertices.start, a.vertices.end],
            "indices": [a.indices.start, a.indices.end],
            "sections": a.sections.iter().map(|r| [r.start, r.end]).collect::<Vec<_>>()
        }));
        out.element_positions = flat(&blade.positions);
        out.element_indices = blade.indices.clone();
        out.element_coords = blade.coords.clone();
        out.element_levels = blade.level_indices.clone();
        out.element_blades = frame::flat(
            &blade.positions,
            &blade.coords,
            &blade.indices,
            &blade.level_indices,
        );
        levels = ladder(blade);
    }
    // A window of no length flowers never: its organ has no floret and
    // crosses as none, not as an empty one.
    if let Some(organ) = o.organ.filter(|o| !o.instances.leaves.is_empty()) {
        out.organ_positions = flat(&organ.element.positions);
        organ_levels = ladder(&organ.element);
        // A species without a rachis has none to draw.
        let rachis = match f.applied().bloom.rachis > 0.0 {
            true => foliage::rachis_triangles(&organ.element),
            false => &[],
        };
        out.organ_indices = [&organ.element.indices, rachis].concat();
        out.organ_levels = organ.element.level_indices;
        out.organ_coords = organ.element.coords;
        out.organ_hinges = organ.element.hinges;
        out.organ = Some(organ.instances);
    }
    let mut prickle_levels = json!([]);
    let mut prickle_runs = Vec::new();
    if let Some(thorns) = o.thorns {
        let foliage::Element {
            positions,
            coords,
            level_indices,
            ..
        } = &thorns.foliage.element;
        prickle_levels = ladder(&thorns.foliage.element);
        let widths = thorns.widths().collect();
        prickle_runs = thorns.runs;
        out.prickles = Some(Prickles {
            positions: flat(positions),
            up: coords.chunks_exact(2).map(|c| c[0]).collect(),
            levels: level_indices.clone(),
            widths,
            instances: thorns.foliage.instances,
        });
    }
    if moves {
        let missing = Error::InvalidInput("motion needs the wood's curve and its limbs");
        let (Some(curve), Some(limbs)) = (o.curve.take(), o.motion.take()) else {
            return Err(missing);
        };
        let (wood, organ) = (out.surface.as_ref(), out.organ.as_ref());
        let hung = (&limbs, &prickle_runs[..]);
        out.motion = Some(Motion::of(&curve, o.motion_rig, hung, wood, organ)?);
    }
    let reference = out.instances.reference;
    let boxed = |o: &foliage::Instances| {
        let r = o.reference;
        json!({"min": [r.min.x, r.min.y, r.min.z], "extent": [r.extent.x, r.extent.y, r.extent.z]})
    };
    let organ_reference = out.organ.as_ref().map(boxed);
    let prickle_reference = out.prickles.as_ref().map(|p| boxed(&p.instances));
    let (bloom, material) = (&f.applied().bloom, f.drawn_material());
    let stalks = out.organ.as_ref().map(|_| {
        json!({
            "rows": [bloom.rachis, bloom.droop, 0.5 * bloom.pedicel_width, bloom.pedicel],
            "load": bloom.fruit_load(),
            "colours": material.stalk_colours(),
        })
    });
    if let Some(s) = o.structure {
        (out.structure, out.topology) = (s.nodes, s.topology);
        (out.roots, out.root_ends) = (s.roots, s.root_ends);
    }
    let t = o.stages;
    // The rings are the wood's where it is drawn, else the seated leaves'.
    let (wood_rings, leaf_rings) = if wood {
        (t.rings_ms, 0.0)
    } else {
        (0.0, t.rings_ms)
    };
    let leaf_plan = o.plan.as_ref();
    let leaf_maps = o
        .element
        .as_ref()
        .filter(|_| wants("foliage"))
        .map(|leaf| LeafBakeInputs::from_material_and_element(&material, leaf))
        .transpose()
        .map_err(Error::InvalidInput)?;
    // Beside the steps, whose leaves are too small to show their own maps: the
    // mean of each, and how much of a leaf's surface shows one side alone.
    let far_leaf = o.element.as_ref().filter(|_| !out.steps.is_empty());
    let far_leaf = far_leaf
        .map(|leaf| {
            let inputs = LeafBakeInputs::from_material_and_element(&material, leaf)?;
            let maps = bake_leaf_maps(&inputs, MEAN_EDGE, true);
            let mean = [maps.atlas_a, maps.atlas_b].map(|map| map[map.len() - 4..].to_vec());
            let sides = frame::sides(&leaf.positions, &leaf.coords, &leaf.indices);
            Ok([
                mean.concat().into_iter().map(f64::from).collect(),
                sides.to_vec(),
            ]
            .concat())
        })
        .transpose()
        .map_err(Error::InvalidInput)?;
    let margin = o
        .element
        .as_ref()
        .filter(|_| leaf_maps.is_some() || far_leaf.is_some())
        .map_or(0., |leaf| BandShares::of(leaf).at(material.margin_width));
    let marks = bark_marks(&material).then(|| peel_inputs(&material, f.skeleton.seed).concat());
    let meta = json!({
        "nodes":tree.nodes.len(),"crossover":tree.crossover,
        "capped":tree.diagnostics.node_capped,"levelCapped":tree.diagnostics.level_capped,
        "attractionCapped":tree.diagnostics.attraction_capped,"complete":tree.diagnostics.complete(),
        "twigDetail":twig_detail(tree.diagnostics),
        "leavesPlaced":placed_count,"instances":retained_count,
        // Stations the plan counts before any cull; zero without a plan.
        "leavesPlanned":leaf_plan.map_or(0,|p|p.total),
        "surfaceBounds":out.surface.as_ref().and_then(|s|s.bounds).map(|b|bounds(b.min,b.max)),
        // The wood's chunks, each read field by field through `chunk_ptr`.
        "surfaceAlong":out.surface.as_ref().map_or(0.,|s|s.along),
        // The turn and the metres the seed moves the bark by.
        "barkPlace":bark_place(f.skeleton.seed),
        "surfaceChunks":out.surface.as_ref().map_or(0,|s|s.chunks.len()),
        // Whether the mask cuts the steps' leaves too.
        "stepsCut":cut,
        "stepsLeaf":far_leaf,
        // Each step's size, whether it is for a tree a few pixels tall, and
        // the first of its vertices that is a flower's;
        // its buffers are read field by field through `step_ptr`.
        "twigs":out.twigs.as_ref().map(|t| json!({"error":t.error,"under":t.under})),
        "steps":out.steps.iter().map(|s| json!({"error":s.error,"far":s.far,"flowers":s.foliage.flowers})).collect::<Vec<_>>(),
        // What `bake` draws the bark's and the leaf's maps from.
        "maps":{"bark":BarkBakeInputs::from_material(&material).values,"leaf":leaf_maps.map(|m|m.values),"margin":margin,"marks":marks},
        "foliageBounds":leaf_bounds,
        // The box every leaf position is quantised against. A reader of the
        // placement buffer decodes its three words with nothing else.
        "foliageReference":{
            "min":[reference.min.x, reference.min.y, reference.min.z],
            "extent":[reference.extent.x, reference.extent.y, reference.extent.z]
        },
        "foliageAnatomy":anatomy,
        // Of each level of the leaf's mesh and of the flower's: its first
        // index, the one past its last and its error in metres.
        "foliageLevels":levels,
        "organLevels":organ_levels,
        // The share of the full-detail crown the placement buffer holds, each
        // leaf at its natural size; 1 at full detail.
        "foliageSourcePrefix":out.instances.source_prefix,
        // The box the flowers' florets are quantised against; null where
        // the tree grew none.
        "organReference":organ_reference,
        // The same of the prickles; null where the tree bears none.
        "prickleReference":prickle_reference,
        "prickleLevels":prickle_levels,
        // What the flowers' stalks are laid from (`stalk.wgsl`), and the
        // colours of the stalk and of the cup that ends it.
        "organStalks":stalks,
        "biologicalUnits": if places && o.element.as_ref().is_some_and(|e| e.anatomy.is_some()) { Some(retained_count) } else { None },
        // The field's grid: its side, its cell and its least corner.
        "field":grid,
        "timings":{"growthMs":t.skeleton_ms,"curveMs":t.curve_ms,"surfaceMs":wood_rings+t.wood_ms,"planMs":t.plan_ms,
            "foliageMs":leaf_rings+t.placement_ms+t.cull_ms,"fieldMs":t.field_ms,"stepsMs":t.steps_ms,"coreMs":t.total_ms},
        // Which stages ran: placement and the cull run together, the contact
        // surface only under placement with surface contact, the plan for a
        // field request.
        "stages":{"surface":wood,"foliage":places,"placement":places,"cull":places,
            "contacts":places && f.canopy.surface_contact > 0.0,"plan":leaf_plan.is_some(),"field":field.is_some()}
    });
    Ok((out, meta))
}

#[cfg(test)]
mod tests;
