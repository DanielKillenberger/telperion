//! Tooling and Studio's check, never the generator. Dimensions use metres and Y-up geometry, never field occupancy.
// Each tool that includes this module uses a part of it.
#![allow(dead_code)]
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use telperion_core::{
    foliage::{transform_point, Element, FoliageUnit, Instances},
    pipeline::{self, Detail, Request},
    tree::{BudFate, NodeKind, Tree},
    Family,
};
mod form;
fn scalar(value: impl Into<Value>, status: &str) -> Value {
    json!({"status":status,"value":value.into()})
}
fn missing(reason: &str) -> Value {
    json!({"status":"unavailable","reason":reason})
}
fn distribution(mut values: Vec<f64>, status: &str) -> Value {
    if values.is_empty() {
        return missing("no retained foliage");
    }
    values.sort_by(f64::total_cmp);
    let n = values.len();
    json!({"status":status,"min":values[0],"max":values[n-1],"median":(values[(n-1)/2]+values[n/2])/2.})
}
/// The wood positions are the actual surface mesh, not swept-sphere bounds.
/// Authored biological subsets exclude connectors; generic prototypes remain estimates.
pub fn measure(
    tree: &Tree,
    wood: &[f32],
    element: &Element,
    pre_cull: usize,
    kept: &Instances,
) -> Result<Value, String> {
    measure_leaves(tree, wood, element, pre_cull, kept, 1)
}
/// `measure` with every `stride`th leaf measured for its own size, hang and
/// area; where the crown stands is read off every leaf all the same.
fn measure_leaves(
    tree: &Tree,
    wood: &[f32],
    element: &Element,
    pre_cull: usize,
    kept: &Instances,
    stride: usize,
) -> Result<Value, String> {
    if tree.nodes.iter().any(|n| {
        !n.position.is_finite()
            || ![n.radius, n.start_radius, n.base_radius]
                .iter()
                .all(|v| v.is_finite())
    }) || wood.iter().any(|v| !v.is_finite())
        || element.positions.iter().any(|v| !v.is_finite())
        || !kept.reference.is_finite()
    {
        return Err("non_finite: geometry or transform".into());
    }
    tree.validate_solved()
        .map_err(|e| format!("invalid: {e:?}"))?;
    element.validate().map_err(|e| format!("invalid: {e:?}"))?;
    kept.validate().map_err(|e| format!("invalid: {e:?}"))?;
    if !wood.len().is_multiple_of(3) || kept.len() > pre_cull {
        return Err("invalid: wood positions or retained accounting".into());
    }
    let mut m = json!({});
    let d = tree.diagnostics;
    // A tree that gave up twig detail to meet its node budget is whole and
    // judged as drawn; only a tree a limit left unfinished is incomplete.
    let status = if !d.complete() {
        "incomplete"
    } else if d.reduced() {
        "reduced"
    } else {
        "complete"
    };
    m["growth"] = json!({"status":status,"node_capped":d.node_capped,"level_capped":d.level_capped,
        "attraction_capped":d.attraction_capped,"reduced":d.reduced()});
    // A null reads as an overflow below, so an absent reading is left out.
    if let Some(detail) = d.twig_detail {
        m["growth"]["twig_detail"] = json!(detail);
    }
    if let Some(why) = d.incomplete() {
        m["growth"]["incomplete"] = json!(why);
    }
    m["nodes"] = scalar(tree.nodes.len(), "measured");
    let ground = tree.nodes.first().map_or(0., |n| n.position.y);
    let wood_top = wood
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| p[1] as f64 - ground)
        .reduce(f64::max);
    m["wood_height_m"] = wood_top.map_or_else(
        || missing("wood surface absent"),
        |v| scalar(v.max(0.), "measured"),
    );
    let bounds = kept
        .bounds(element)
        .map_err(|e| format!("invalid: {e:?}"))?;
    m["height_m"] = wood_top.map_or_else(
        || missing("wood surface absent"),
        |v| {
            scalar(
                v.max(bounds.map_or(0., |b| b.max.y - ground)).max(0.),
                "measured",
            )
        },
    );
    for key in [
        "crown_width_m",
        "crown_span_x_m",
        "crown_span_z_m",
        "crown_base_m",
        "crown_width_height_ratio",
    ] {
        m[key] = missing("no retained foliage");
    }
    if let Some(b) = bounds {
        let x = b.max.x - b.min.x;
        let z = b.max.z - b.min.z;
        for (key, v) in [
            ("crown_width_m", x.max(z)),
            ("crown_span_x_m", x),
            ("crown_span_z_m", z),
            ("crown_base_m", b.min.y - ground),
        ] {
            m[key] = scalar(v, "measured");
        }
        if let Some(h) = m["height_m"]["value"].as_f64().filter(|h| *h > 0.) {
            m["crown_width_height_ratio"] = scalar(x.max(z) / h, "measured");
        }
    }
    // Every node's continuation system, read from the roles the scaffold
    // recorded: a stem leaving the root, one that began as a side shoot at the
    // ground, or a codominant sibling leaving a fork on one, opens its own; any
    // other lateral opens none, and neither it nor anything it bears is read at
    // breast height; every other node carries its parent's on. Parents always
    // precede their children, so one forward pass names them.
    let mut stem = vec![None; tree.nodes.len()];
    for i in 1..tree.nodes.len() {
        let n = &tree.nodes[i];
        let parent = n.parent.unwrap() as usize;
        stem[i] = if tree.is_basal_reiter(i) {
            Some(i)
        } else if n.shoot.bud_fate == BudFate::Lateral {
            None
        } else if parent == 0 || (n.codominant.is_some() && stem[parent].is_some()) {
            Some(i)
        } else {
            stem[parent]
        };
    }
    // The widest structural edge each system crosses breast height on, up or
    // down, keyed by that system.
    let mut dbh = BTreeMap::<usize, f64>::new();
    let mut widest = 0_f64;
    for (i, n) in tree
        .nodes
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, n)| n.kind == NodeKind::Structural)
    {
        let p = &tree.nodes[n.parent.unwrap() as usize];
        let a = p.position.y - ground;
        let b = n.position.y - ground;
        if (a <= 1.3 && b > 1.3) || (b <= 1.3 && a > 1.3) {
            let d = 2. * (n.start_radius + (n.radius - n.start_radius) * (1.3 - a) / (b - a));
            widest = widest.max(d);
            if let Some(system) = stem[i] {
                let at = dbh.entry(system).or_default();
                *at = at.max(d);
            }
        }
    }
    // A multi-stemmed tree has no single diameter at breast height, and the
    // forester's convention is to record the largest stem and say how many
    // stems there were. One stem is that same rule with the count at one.
    let mut diameters: Vec<f64> = dbh.into_values().collect();
    // Where limbs alone reach breast height, the thickest is what is measured.
    if diameters.is_empty() && widest > 0. {
        diameters.push(widest);
    }
    m["dbh_m"] = if diameters.is_empty() {
        missing("no structural edge crosses breast height")
    } else {
        let mut v = scalar(
            diameters.iter().copied().fold(0., f64::max),
            "measured_proxy",
        );
        v["stems"] = json!(diameters.len());
        v["diameters_m"] = json!(diameters);
        v
    };
    m["dbh_measurement_height_m"] = scalar(1.3, "defined");
    let mut children = vec![Vec::new(); tree.nodes.len()];
    for (i, n) in tree.nodes.iter().enumerate().skip(1) {
        children[n.parent.unwrap() as usize].push(i);
    }
    let mut axis = vec![0; tree.nodes.len()];
    let mut order = vec![0usize; tree.nodes.len()];
    let mut lengths = vec![0.];
    let mut histogram = BTreeMap::<usize, usize>::new();
    let mut insertion = Vec::new();
    for (p, kids) in children.iter().enumerate() {
        // A codominant sibling carries its parent's order on as an axis of its
        // own; of the rest the thickest carries the parent's axis on.
        let sibling = |i: usize| tree.nodes[i].codominant.is_some();
        let dominant = kids
            .iter()
            .copied()
            .filter(|&i| !sibling(i))
            .max_by(|a, b| {
                tree.nodes[*a]
                    .start_radius
                    .total_cmp(&tree.nodes[*b].start_radius)
                    .then_with(|| b.cmp(a))
            });
        for &i in kids {
            let lateral = Some(i) != dominant && !sibling(i);
            order[i] = order[p] + usize::from(lateral);
            axis[i] = if sibling(i) {
                lengths.push(0.);
                lengths.len() - 1
            } else if lateral {
                lengths.push(0.);
                *histogram.entry(order[i]).or_default() += 1;
                if order[i] == 1 {
                    insertion.push(tree.nodes[p].position.y - ground);
                }
                lengths.len() - 1
            } else {
                axis[p]
            };
            lengths[axis[i]] += (tree.nodes[i].position - tree.nodes[p].position).length();
        }
    }
    m["equal_stems"] = match m["height_m"]["value"].as_f64().filter(|h| *h > 0.) {
        Some(height) => form::equal_stems(tree, &axis, ground, height),
        None => missing("no height"),
    };
    m["limb_angle_deg"] = match m["height_m"]["value"].as_f64().filter(|h| *h > 0.) {
        Some(height) => form::limb_angle(tree, &axis, &order, height),
        None => missing("no height"),
    };
    m["twig_hang_deg"] = form::twig_hang(tree);
    m["clear_trunk_m"] = form::clear_trunk(kept, ground);
    m["branch_count"] = scalar(lengths.len().saturating_sub(1), "estimated");
    m["branch_order"] = scalar(json!(histogram), "estimated");
    m["branch_lengths_m"] = scalar(json!(&lengths[1..]), "estimated");
    m["trunk_axis_length_m"] = scalar(lengths[0], "estimated");
    m["primary_insertion_m"] = scalar(json!(insertion), "estimated");
    m["stored_branch_runs"] = scalar(
        tree.nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Branch)
            .map(|n| n.branch)
            .collect::<BTreeSet<_>>()
            .len(),
        "measured",
    );
    m["twig_count"] = scalar(
        tree.nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Twig)
            .map(|n| n.branch)
            .collect::<BTreeSet<_>>()
            .len(),
        "measured",
    );
    for (key, n) in [
        ("units_per_instance", 1),
        ("pre_cull_instances", pre_cull),
        ("retained_instances", kept.len()),
        ("foliage_units", kept.len()),
        ("discarded_units", pre_cull - kept.len()),
    ] {
        m[key] = scalar(n, "measured");
    }
    let mut area = 0.;
    let mut projected = 0.;
    let mut projection_available = true;
    let mut lengths = Vec::new();
    let mut widths = Vec::new();
    let mut hangs = Vec::new();
    let extent = |component: fn(&telperion_core::math::Vec3) -> f64| {
        let lo = element
            .positions
            .iter()
            .map(component)
            .reduce(f64::min)
            .unwrap_or(0.);
        let hi = element
            .positions
            .iter()
            .map(component)
            .reduce(f64::max)
            .unwrap_or(0.);
        hi - lo
    };
    for (mat, &leaf) in kept.matrices().zip(&kept.leaves).step_by(stride) {
        // A leaf shrunk to nothing draws nothing, so it has no size to measure.
        if kept.reference.scale(leaf) == 0. {
            continue;
        }
        let scale = |c: usize| {
            ((mat[c] as f64).powi(2) + (mat[c + 1] as f64).powi(2) + (mat[c + 2] as f64).powi(2))
                .sqrt()
        };
        let column = |c| {
            telperion_core::math::Vec3::new(mat[c] as f64, mat[c + 1] as f64, mat[c + 2] as f64)
        };
        let view = column(8).normalized();
        let triangles = if let Some(anatomy) = &element.anatomy {
            let axis = column(4).normalized();
            if axis.length_squared() == 0.
                || column(0).length_squared() == 0.
                || column(8).length_squared() == 0.
            {
                return Err("degenerate: foliage transform".into());
            }
            let transformed: Vec<_> = element.positions[anatomy.vertices.clone()]
                .iter()
                .map(|v| transform_point(&mat, *v))
                .collect();
            // Those the leaf itself draws, not a far level's own.
            let mut drawn = vec![false; transformed.len()];
            for i in &element.indices[anatomy.indices.clone()] {
                drawn[*i as usize - anatomy.vertices.start] = true;
            }
            // The blade's own axis, not the instance's: in a spray or a compound
            // leaf the first blade leans away from the axis it stands on. Its
            // end sections are its base and tip; a divided pinna's side blades
            // follow them in the same vertices.
            let end = |s: &std::ops::Range<usize>| transformed[s.start - anatomy.vertices.start];
            let sections = &anatomy.sections;
            let origin = end(&sections[0]);
            let blade = (end(&sections[sections.len() - 1]) - origin).normalized();
            if blade.length_squared() == 0. {
                return Err("degenerate: foliage base and tip coincide".into());
            }
            let along = || {
                let each = transformed.iter().zip(&drawn).filter(|(_, d)| **d);
                each.map(|(v, _)| (*v - origin).dot(blade))
            };
            let lo = along().reduce(f64::min).unwrap();
            let hi = along().reduce(f64::max).unwrap();
            lengths.push(hi - lo);
            hangs.push(form::hang(blade));
            let mut width: f64 = 0.;
            for row in &anatomy.sections {
                let row = &transformed
                    [row.start - anatomy.vertices.start..row.end - anatomy.vertices.start];
                for (i, a) in row.iter().enumerate() {
                    for b in &row[i + 1..] {
                        width = width.max(a.distance(*b));
                    }
                }
            }
            widths.push(width);
            projection_available &= column(0).normalized().dot(axis).abs() < 1e-6
                && column(0).normalized().dot(view).abs() < 1e-6
                && axis.dot(view).abs() < 1e-6;
            &element.indices[anatomy.indices.clone()]
        } else {
            lengths.push(extent(|p| p.y) * scale(4));
            widths.push(extent(|p| p.x) * scale(0));
            hangs.push(form::hang(column(4).normalized()));
            &element.indices[..]
        };
        for tri in triangles.as_chunks::<3>().0.iter() {
            let a = transform_point(&mat, element.positions[tri[0] as usize]);
            let b = transform_point(&mat, element.positions[tri[1] as usize]);
            let c = transform_point(&mat, element.positions[tri[2] as usize]);
            let normal = (b - a).cross(c - a);
            projected += normal.dot(view).abs() / 4.;
            let triangle = normal.length() / 2.;
            if !triangle.is_finite() {
                return Err("non_finite: triangle area".into());
            }
            if triangle <= 0. {
                return Err("degenerate: foliage triangle".into());
            }
            area += triangle;
        }
    }
    area *= stride as f64;
    projected *= stride as f64;
    if !area.is_finite() {
        return Err("non_finite: total area".into());
    }
    let status = if element.anatomy.is_some() {
        "measured"
    } else {
        "estimated"
    };
    m["leaf_area_m2"] = if area > 0. {
        scalar(area, status)
    } else {
        missing("empty foliage geometry")
    };
    m["foliage_length_m"] = distribution(lengths, status);
    m["leaf_hang_deg"] = match distribution(hangs, status)["median"].as_f64() {
        Some(middle) => scalar(middle, status),
        None => missing("no retained foliage"),
    };
    m["crown_open_share"] = form::open_share(kept);
    m["foliage_width_m"] = distribution(widths, status);
    m["foliage_unit"] = json!(if element
        .anatomy
        .as_ref()
        .is_some_and(|a| a.unit == FoliageUnit::Needle)
    {
        "needle"
    } else {
        "leaf"
    });
    if element
        .anatomy
        .as_ref()
        .is_some_and(|a| a.unit == FoliageUnit::Needle)
    {
        m["needle_surface_area_m2"] = m["leaf_area_m2"].clone();
        m["projected_area_m2"] = if projection_available && area > 0. {
            scalar(projected, "measured")
        } else {
            missing("canonical projection unavailable for empty or sheared geometry")
        };
        m["foliage_geometry_note"] = json!(
            "One closed needle per instance. Dimensions and external surface use actual transformed needle subset, excluding peg. Projected area is the orthographic silhouette along transformed local +Z for orthogonal instance bases; not total surface area."
        );
    } else if element.anatomy.is_some() {
        m["foliage_geometry_note"] = json!(
            "One blade per instance. Dimensions use actual transformed blade sections, excluding petiole. Sheet triangle surface area counted once, not doubled for double-sided rendering; not projected area."
        );
    } else {
        m["foliage_geometry_note"] = json!(
            "Whole prototype estimates: connector exclusion unavailable. Generic element is not proof of species anatomy. Sheet triangles counted once; not projected area."
        );
    }
    fn has_null(v: &Value) -> bool {
        match v {
            Value::Null => true,
            Value::Array(a) => a.iter().any(has_null),
            Value::Object(o) => o.values().any(has_null),
            _ => false,
        }
    }
    if has_null(&m) {
        return Err("non_finite: derived metric overflow".into());
    }
    Ok(m)
}
pub fn compare(profile: &Value, metrics: &Value) -> Result<(bool, Value), String> {
    let targets = profile["metrics"]
        .as_object()
        .filter(|m| !m.is_empty())
        .ok_or("invalid profile metrics")?;
    let mut pass = metrics["growth"]["status"] != "incomplete";
    let mut checks = json!({});
    let mut gates = 0;
    for (key, target) in targets {
        let gating = match target["classification"].as_str() {
            Some("gating") => true,
            Some("contextual") => false,
            _ => return Err(format!("invalid classification: {key}")),
        };
        gates += usize::from(gating);
        let actual = &metrics[key];
        let range = if target["range"].is_null() {
            None
        } else {
            let a = target["range"]
                .as_array()
                .filter(|a| a.len() == 2)
                .ok_or_else(|| format!("invalid range: {key}"))?;
            let lo = a[0].as_f64().ok_or("invalid range lower bound")?;
            let hi = a[1].as_f64().ok_or("invalid range upper bound")?;
            if lo > hi {
                return Err(format!("reversed range: {key}"));
            }
            Some((lo, hi))
        };
        if gating && range.is_none() {
            return Err(format!("gating range missing: {key}"));
        }
        let measured = matches!(
            actual["status"].as_str(),
            Some("measured" | "measured_proxy")
        );
        let low = actual["min"].as_f64().or(actual["value"].as_f64());
        let high = actual["max"].as_f64().or(actual["value"].as_f64());
        let inside = match (range, low, high) {
            (Some((lo, hi)), Some(a), Some(b)) => a >= lo && b <= hi,
            _ => false,
        };
        let status = if !gating {
            "contextual"
        } else if !measured || low.is_none() || high.is_none() {
            "unassessed"
        } else if inside {
            "pass"
        } else {
            "fail"
        };
        if gating && status != "pass" {
            pass = false;
        }
        checks[key] = json!({"status":status,"target":target,"actual":actual,"reason":if !measured {"measurement missing, ambiguous or estimated"}else if !inside {"outside target or target unavailable"}else{"within range"}});
    }
    if gates == 0 {
        return Err("profile has no gating metrics".into());
    }
    Ok((pass, checks))
}

/// A specimen as `specimen` leaves it: its metrics with the shape's digest
/// under `geometry`, and what a caller measures further.
pub struct Specimen {
    pub metrics: Value,
    pub leaves: Instances,
    pub ground: f64,
    pub build_ms: f64,
}

/// `family` built through the pipeline as a mesh, and measured.
pub fn specimen(family: &Family) -> Result<Specimen, String> {
    let built = pipeline::build(family, Request::mesh()).map_err(|e| e.to_string())?;
    let (tree, o) = (built.skeleton.tree, built.outputs);
    let (Some(wood), Some(leaves), Some(element)) = (o.wood, o.leaves, o.element) else {
        return Err("the mesh request left an output out".into());
    };
    let wood = wood.flattened().positions;
    let mut metrics = measure(&tree, &wood, &element, leaves.placed, &leaves.instances)?;
    let mut organs = vec![(&element, &leaves.instances)];
    organs.extend(o.organ.iter().map(|f| (&f.element, &f.instances)));
    metrics["geometry"] = json!(geometry(&wood, &organs));
    let roots = &family.traits.roots;
    if roots.plate > 0. && roots.count > 0. && roots.reach > 0. {
        metrics["root_plate"] = root_plate(&tree, roots.plate * roots.count.min(1.).powi(3));
    }
    Ok(Specimen {
        metrics,
        ground: tree.nodes.first().map_or(0.0, |n| n.position.y),
        leaves: leaves.instances,
        build_ms: o.stages.total_ms,
    })
}

/// The leaves whose own size is measured where a thousand trees are compared.
const SAMPLE: usize = 1500;

/// `specimen` for a search, which grows a tree to read a dozen numbers: the
/// wood is not meshed, so its height is its nodes', and a sample of the leaves
/// stands for all of them in size, hang and area. `detail` may leave out the
/// finest twigs of a heavy tree, which carry none of what is read.
pub fn outline(family: &Family, detail: Detail) -> Result<Specimen, String> {
    let request = Request {
        leaves: true,
        leaves_drawn: false,
        detail,
        ..Request::default()
    };
    let built = pipeline::build(family, request).map_err(|e| e.to_string())?;
    let (tree, o) = (built.skeleton.tree, built.outputs);
    let (Some(leaves), Some(element)) = (o.leaves, o.element) else {
        return Err("the request left an output out".into());
    };
    let node = |n: &telperion_core::tree::Node| [n.position.x, n.position.y, n.position.z];
    let nodes: Vec<f32> = tree.nodes.iter().flat_map(node).map(|v| v as f32).collect();
    let stride = leaves.instances.len().div_ceil(SAMPLE).max(1);
    let kept = &leaves.instances;
    let mut metrics = measure_leaves(&tree, &nodes, &element, leaves.placed, kept, stride)?;
    if let Some(area) = metrics["leaf_area_m2"]["value"].as_f64() {
        metrics["foliage_area_m2"] = scalar(area * blades(&element), "measured");
    }
    Ok(Specimen {
        metrics,
        ground: tree.nodes.first().map_or(0.0, |n| n.position.y),
        leaves: leaves.instances,
        build_ms: o.stages.total_ms,
    })
}

/// How many times the area of the one blade `leaf_area_m2` counts a placement
/// draws: a spray holds many needles and a frond many leaflets.
fn blades(element: &Element) -> f64 {
    let area = |indices: &[u32]| -> f64 {
        let at = |i: u32| element.positions[i as usize];
        let each = indices.as_chunks::<3>().0.iter();
        each.map(|[a, b, c]| (at(*b) - at(*a)).cross(at(*c) - at(*a)).length())
            .sum()
    };
    let Some(anatomy) = &element.anatomy else {
        return 1.;
    };
    let one = area(&element.indices[anatomy.indices.clone()]);
    if one > 0. {
        area(&element.indices) / one
    } else {
        1.
    }
}

/// The share of the stem's bending its roots carry, and by how much that is less
/// than the species strives for; zero where the wood pays for all of it.
fn root_plate(tree: &Tree, strives_for: f64) -> Value {
    let got = tree.root_plate();
    let short = got < strives_for * (1. - 1e-9);
    let mut plate = scalar(got, "measured");
    plate["strives_for"] = json!(strives_for);
    plate["short_by"] = json!(if short { strives_for - got } else { 0. });
    plate
}

/// FNV-1a over the vertices of the wood and of every leaf and flower where it
/// is placed: two trees of one shape give one string. A row whose extremes
/// give the same string changes nothing here but, at most, shading.
fn geometry(wood: &[f32], organs: &[(&Element, &Instances)]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |bits: u32| {
        for byte in bits.to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    wood.iter().for_each(|v| add(v.to_bits()));
    for (element, placed) in organs {
        for at in &element.positions {
            for v in [at.x, at.y, at.z] {
                add((v as f32).to_bits());
            }
        }
        placed.matrices().flatten().for_each(|v| add(v.to_bits()));
        let grown = &placed.development;
        grown.iter().for_each(|d| add(u32::from_le_bytes(*d)));
    }
    format!("{hash:016x}")
}
