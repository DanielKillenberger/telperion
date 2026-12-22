//! The stand written out for another renderer to draw: every tree's leaves and
//! wood as grown, the species' leaf shapes and colours, and the sums, all in
//! the stand's own frame (metres, Y up, the middle of the hectare at zero).
//!
//! Little-endian arrays, one file each, with a manifest that names them.
use super::{
    grid::Grid,
    scene::{self, Spec, NAMES, SPECIES},
    stand,
    summary::{outline_share, summarise, Cell, Summary},
};
use serde_json::{json, Value};
use std::{fs, path::Path, time::Instant};
use telperion_core::{foliage::Element, math::Vec3, mesh::TreeMesh, surface::Bounds};
use telperion_materials::{
    cpu::{bake_bark_maps, bake_leaf_maps},
    BarkBakeInputs, LeafBakeInputs,
};

/// Leaves drawn or dropped together: neighbours, in an order that is random
/// within the group, so that the first part of any length is a fair sample.
const GROUP: usize = 64;
/// Texels along the leaf's outline picture.
const OUTLINE: u32 = 256;
/// Texels along the bark's picture.
const BARK: u32 = 512;
/// Level of the grid whose cells are 1 m.
const METRE: usize = 1;

/// Neighbours drawn or dropped together: a sphere round them, where they lie
/// in their array, and the size of the largest.
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
struct Group {
    centre: [f32; 3],
    reach: f32,
    first: u32,
    count: u32,
    tree: u32,
    largest: f32,
}

fn write<T: bytemuck::Pod>(dir: &Path, name: &str, data: &[T]) -> Result<(), String> {
    fs::write(dir.join(name), bytemuck::cast_slice(data)).map_err(|e| format!("{name}: {e}"))
}

fn three(v: Vec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

/// The share of the leaf's triangles that its outline keeps, read from the
/// outline picture itself.
fn drawn_share(e: &Element, indices: &[u32], outline: &[u8]) -> f64 {
    let (mut kept, mut whole) = (0.0, 0.0);
    for t in indices.chunks_exact(3) {
        let [p, q, r] = [t[0], t[1], t[2]].map(|i| e.positions[i as usize]);
        let area = (q - p).cross(r - p).length() * 0.5;
        let uv =
            [t[0], t[1], t[2]].map(|i| [e.coords[2 * i as usize], e.coords[2 * i as usize + 1]]);
        const N: usize = 12;
        let mut inside = 0;
        for i in 0..N * N {
            let (a, b) = ((i % N) as f32 + 0.5, (i / N) as f32 + 0.5);
            let (mut a, mut b) = (a / N as f32, b / N as f32);
            if a + b > 1.0 {
                (a, b) = (1.0 - a, 1.0 - b);
            }
            let at: [f32; 2] = std::array::from_fn(|k| {
                uv[0][k] + (uv[1][k] - uv[0][k]) * a + (uv[2][k] - uv[0][k]) * b
            });
            inside += usize::from(at[0] <= 0.0 || field(outline, at) >= 0.5);
        }
        kept += area * inside as f64 / (N * N) as f64;
        whole += area;
    }
    kept / whole
}

fn field(outline: &[u8], [along, across]: [f32; 2]) -> f32 {
    let texel = |v: f32| ((v * OUTLINE as f32) as i64).clamp(0, i64::from(OUTLINE) - 1) as usize;
    f32::from(outline[texel(0.5 + 0.5 * across) * OUTLINE as usize + texel(along)]) / 255.0
}

fn area(e: &Element, indices: &[u32]) -> f64 {
    let corner = |i: u32| e.positions[i as usize];
    (indices.chunks_exact(3))
        .map(|t| {
            (corner(t[1]) - corner(t[0]))
                .cross(corner(t[2]) - corner(t[0]))
                .length()
                * 0.5
        })
        .sum()
}

/// A species' leaf as drawn: corners with their normals, the levels of
/// triangles, the outline, and the colours the sums are painted with.
fn species(dir: &Path, index: usize, e: &Element) -> Result<Value, String> {
    let name = NAMES[index];
    let mut normals = vec![Vec3::ZERO; e.positions.len()];
    for t in e.indices.chunks_exact(3) {
        let [p, q, r] = [t[0], t[1], t[2]].map(|i| e.positions[i as usize]);
        let n = (q - p).cross(r - p);
        t.iter()
            .for_each(|&i| normals[i as usize] = normals[i as usize] + n);
    }
    let corners: Vec<[f32; 8]> = (0..e.positions.len())
        .map(|i| {
            let (p, n) = (three(e.positions[i]), three(normals[i].normalized()));
            [
                p[0],
                p[1],
                p[2],
                e.coords[2 * i],
                n[0],
                n[1],
                n[2],
                e.coords[2 * i + 1],
            ]
        })
        .collect();
    let family = SPECIES[index].parameters();
    let m = family.drawn_material();
    let inputs = LeafBakeInputs::from_material_and_element(&m, e)?;
    let maps = bake_leaf_maps(&inputs, OUTLINE, false);
    let outline: Vec<u8> = maps.atlas_b.chunks_exact(4).map(|p| p[2]).collect();
    write(dir, &format!("{name}.corners"), &corners)?;
    write(dir, &format!("{name}.triangles"), &e.level_indices)?;
    write(dir, &format!("{name}.outline"), &outline)?;
    // The bark's relief: normal, height and how open its cracks lie. The mean of
    // what darkens it goes along, so that relief never changes a stem's colour.
    let bark = bake_bark_maps(&BarkBakeInputs::from_material(&m), BARK, false).atlas_a;
    write(dir, &format!("{name}.relief"), &bark)?;
    let dark = |p: &[u8]| f64::from(p[3]) / 255.0 * (0.5 + f64::from(p[2]) / 255.0);
    let relief = bark.chunks_exact(4).map(dark).sum::<f64>() / f64::from(BARK * BARK);
    let closed = e.section_roundness > 0.5;
    let levels: Vec<Value> = (e.levels.iter())
        .map(|l| {
            let own = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
            json!({
                "first": l.indices.start, "count": l.indices.len(), "deviation": l.deviation,
                "area": area(e, own), "kept": if closed { 1.0 } else { drawn_share(e, own, &outline) },
            })
        })
        .collect();
    let paint = stand::paint();
    let peak = m
        .transmission_red
        .max(m.transmission_green)
        .max(m.transmission_blue);
    let shoulder = 0.12 * (1.0 - peak);
    // The renderer's scatter sends 0.43 of a matt sheet's light through on the
    // mean of all views, and all of it where the family's sheets are matt.
    let lobe = 0.43 + 0.57 * m.diffuse_transmission;
    let strength = lobe * m.transmission_strength * (-m.thickness).exp() / peak.hypot(shoulder);
    let through = [
        m.transmission_red,
        m.transmission_green,
        m.transmission_blue,
    ]
    .map(|c| c * strength);
    Ok(json!({
        "name": name, "closed": closed, "levels": levels, "summedShare": outline_share(e),
        "front": paint.front[index], "back": paint.back[index], "bark": paint.bark[index],
        "through": through, "relief": relief, "ridge": m.ridge_scale,

        "reach": e.positions.iter().map(|p| p.length()).fold(0.0, f64::max),
    }))
}

/// Ten bits an axis woven together: neighbours in space are near in number.
fn woven(p: [f32; 3]) -> u32 {
    let spread =
        |v: f32| (0..10).fold(0u32, |a, b| a | (((v * 1023.0) as u32 >> b) & 1) << (3 * b));
    spread(p[0]) | spread(p[1]) << 1 | spread(p[2]) << 2
}

fn leaves(mesh: &TreeMesh, tree: u32, reach: f64) -> (Vec<[u32; 3]>, Vec<Group>) {
    let all = &mesh.foliage.instances;
    let (low, size) = (all.reference.min, all.reference.extent);
    let share = |v: f64, of: f64| (v / of.max(1e-9)).clamp(0.0, 1.0) as f32;
    let mut order: Vec<(u32, usize)> = (0..all.len())
        .map(|i| {
            let p = all.position(i) - low;
            (
                woven([share(p.x, size.x), share(p.y, size.y), share(p.z, size.z)]),
                i,
            )
        })
        .collect();
    order.sort_unstable();
    let mut groups = Vec::new();
    let mut out = Vec::with_capacity(all.len());
    for chunk in order.chunks_mut(GROUP) {
        chunk.sort_unstable_by_key(|&(_, i)| scene::splitmix64(i as u64 + 77));
        let at: Vec<Vec3> = chunk.iter().map(|&(_, i)| all.position(i)).collect();
        let centre = at.iter().fold(Vec3::ZERO, |a, &p| a + p) / at.len() as f64;
        let scale = |i: usize| {
            let m = all.matrix(i);
            f64::from(m[0]).hypot(m[1].into()).hypot(m[2].into())
        };
        let largest = chunk.iter().map(|&(_, i)| scale(i)).fold(0.0, f64::max) * reach;
        let spread = at
            .iter()
            .map(|&p| (p - centre).length())
            .fold(0.0, f64::max);
        groups.push(Group {
            centre: three(centre),
            reach: (spread + largest) as f32,
            first: out.len() as u32,
            count: chunk.len() as u32,
            tree,
            largest: largest as f32,
        });
        out.extend(chunk.iter().map(|&(_, i)| all.leaves[i]));
    }
    (out, groups)
}

/// The wood's points in twelve bytes each: place over the tree's own box,
/// radius as a half float whose sign ends a run, the way its bark's seam
/// faces, and metres along the wood.
struct Wood {
    points: Vec<[u32; 3]>,
    groups: Vec<Group>,
    low: Vec3,
    size: Vec3,
    along: f64,
}

fn half(v: f32) -> u32 {
    let bits = v.to_bits();
    let power = ((bits >> 23) & 255) as i32 - 112;
    let part = (bits >> 13) & 1023;
    let round = (bits >> 12) & 1;
    if power <= 0 {
        return ((v * 16_777_216.0) + 0.5) as u32;
    }
    ((power as u32) << 10 | part) + round
}

fn wood(mesh: &TreeMesh, tree: u32) -> Wood {
    let c = &mesh.curve;
    let far = Vec3::new(f64::MAX, f64::MAX, f64::MAX);
    let (mut low, mut high) = (far, far * -1.0);
    for p in &c.points {
        low = Vec3::new(
            low.x.min(p.centre.x),
            low.y.min(p.centre.y),
            low.z.min(p.centre.z),
        );
        high = Vec3::new(
            high.x.max(p.centre.x),
            high.y.max(p.centre.y),
            high.z.max(p.centre.z),
        );
    }
    let size = high - low;
    let along = c.points.iter().map(|p| p.along).fold(1e-6, f64::max);
    let share = |v: f64, of: f64| (v / of.max(1e-9) * 65535.0).round().clamp(0.0, 65535.0) as u32;
    let mut points = Vec::with_capacity(c.points.len());
    for run in &c.runs {
        for i in run.first..run.first + run.count {
            let p = &c.points[i as usize];
            let at = p.centre - low;
            let last = u32::from(i + 1 == run.first + run.count) << 15;
            let n = p.normal;
            let whole = n.x.abs() + n.y.abs() + n.z.abs();
            let (mut a, mut b) = (n.x / whole, n.y / whole);
            if n.z < 0.0 {
                let sign = |v: f64| if v >= 0.0 { 1.0 } else { -1.0 };
                (a, b) = ((1.0 - b.abs()) * sign(a), (1.0 - a.abs()) * sign(b));
            }
            let byte = |v: f64| ((v * 0.5 + 0.5) * 255.0).round() as u32;
            points.push([
                share(at.x, size.x) | share(at.y, size.y) << 16,
                share(at.z, size.z) | (half(p.radius as f32) | last) << 16,
                byte(a) | byte(b) << 8 | share(p.along, along) << 16,
            ]);
        }
    }
    let groups = (c.clusters.iter())
        .map(|k| Group {
            centre: three(k.centre),
            reach: k.reach as f32,
            first: k.first,
            count: k.count - 1,
            tree,
            largest: k.largest_radius as f32,
        })
        .collect();
    Wood {
        points,
        groups,
        low,
        size,
        along,
    }
}

/// Where the ground is under each tree: metres over the stand's middle.
fn roots(path: &str, count: usize) -> Result<Vec<f64>, String> {
    if path == "-" {
        return Ok(vec![0.0; count]);
    }
    let text = fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let all: Vec<f64> = serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
    match all.len() == count {
        true => Ok(all),
        false => Err(format!(
            "{path} has {} heights for {count} trees",
            all.len()
        )),
    }
}

fn box_of(b: &Bounds) -> Value {
    json!([three(b.min), three(b.max)])
}

/// The sums over 1 m cells: every filled cell's place and its numbers.
fn sums(dir: &Path, name: &str, trees: &[Summary]) -> Result<Value, String> {
    let grid = &Grid::levels(trees)[METRE];
    let places: Vec<[u32; 4]> = (grid.at.iter())
        .map(|a| [a[0] as u32, a[1] as u32, a[2] as u32, 0])
        .collect();
    write(dir, &format!("{name}.cells"), &grid.cells)?;
    write(dir, &format!("{name}.places"), &places)?;
    Ok(json!({
        "name": name, "side": grid.side, "origin": three(grid.origin()), "dims": grid.dims,
        "count": grid.cells.len(), "cellBytes": size_of::<Cell>(),
    }))
}

/// Writes trees `from..to` of the hectare, the species' leaves and the sums
/// of exactly those trees.
pub fn run(dir: &Path, ground: &str, from: usize, to: usize) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut specs: Vec<Spec> = scene::specs(20, 20);
    let heights = roots(ground, specs.len())?;
    specs
        .iter_mut()
        .zip(&heights)
        .for_each(|(s, &h)| s.pos.y = h);
    let start = Instant::now();
    let mut kinds: Vec<Value> = vec![Value::Null; SPECIES.len()];
    for (i, kind) in kinds.iter_mut().enumerate() {
        let young = Spec {
            species: i,
            seed: 1,
            age: 6.0,
            pos: Vec3::ZERO,
            yaw: 0.0,
        };
        *kind = species(dir, i, &scene::grow(&young)?.1.foliage.element)?;
    }
    let mut trees = Vec::new();
    let mut summaries = Vec::new();
    let mut totals = [0usize; 4];
    for (own, spec) in specs[from..to].iter().enumerate() {
        let (_, mesh) = scene::grow(spec)?;
        let reach = kinds[spec.species]["reach"].as_f64().unwrap_or(0.2);
        let (leaf, leaf_groups) = leaves(&mesh, own as u32, reach);
        let w = wood(&mesh, own as u32);
        let name = format!("tree-{}", from + own);
        write(dir, &format!("{name}.leaves"), &leaf)?;
        write(dir, &format!("{name}.leafgroups"), &leaf_groups)?;
        write(dir, &format!("{name}.wood"), &w.points)?;
        write(dir, &format!("{name}.woodgroups"), &w.groups)?;
        let r = &mesh.foliage.instances.reference;
        let (sin, cos) = spec.yaw.sin_cos();
        trees.push(json!({
            "name": name, "species": spec.species, "seed": spec.seed, "age": spec.age,
            "pos": three(spec.pos), "turn": [sin, cos],
            "leafLow": three(r.min), "leafSize": three(r.extent),
            "woodLow": three(w.low), "woodSize": three(w.size), "along": w.along,
            "leaves": leaf.len(), "points": w.points.len(),
            "leafGroups": leaf_groups.len(), "woodGroups": w.groups.len(),
            "bounds": box_of(&mesh.bounds),
        }));
        let counts = [
            leaf.len(),
            w.points.len(),
            leaf_groups.len(),
            w.groups.len(),
        ];
        totals.iter_mut().zip(counts).for_each(|(t, c)| *t += c);
        summaries.push(summarise(&mesh, spec.species, spec.pos, spec.yaw));
    }
    let whole = sums(dir, "sums", &summaries)?;
    let manifest = json!({ "species": kinds, "trees": trees, "sums": whole });
    fs::write(dir.join("stand.json"), manifest.to_string()).map_err(|e| e.to_string())?;
    println!(
        "{} trees, {} leaves, {} wood points, {} and {} groups, {:.1} s",
        trees.len(),
        totals[0],
        totals[1],
        totals[2],
        totals[3],
        start.elapsed().as_secs_f64(),
    );
    for k in &kinds {
        println!(
            "{} closed {} summed share {} levels {}",
            k["name"], k["closed"], k["summedShare"], k["levels"]
        );
    }
    Ok(())
}

/// Where the hectare's trees stand, so that the ground under each can be
/// measured before they are written out.
pub fn places(path: &Path) -> Result<(), String> {
    let at: Vec<[f64; 2]> = scene::specs(20, 20)
        .iter()
        .map(|s| [s.pos.x, s.pos.z])
        .collect();
    fs::write(path, json!(at).to_string()).map_err(|e| e.to_string())
}
