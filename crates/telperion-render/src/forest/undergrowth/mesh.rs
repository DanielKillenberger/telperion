//! The four shared undergrowth meshes, built once in local metres with the
//! base at the origin and sunk a few centimetres, so a slope never shows a
//! gap under a tuft or a stone: arched grass strands, a rosette of keeled
//! fronds, slender reed stalks, and a faceted granite boulder.
use std::collections::HashMap;
use std::f32::consts::TAU;

use bytemuck::{Pod, Zeroable};

mod woodland;
pub(crate) use woodland::{woodland_edges, woodland_herb, woodland_tuft};

/// One shared mesh vertex (`32` bytes): its place, how far up the plant it
/// stands (0 at the root, 1 at the tip; a stone's height share), its normal
/// and a shade hint for variation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct UndergrowthVertex {
    pub pos: [f32; 3],
    pub height_frac: f32,
    pub normal: [f32; 3],
    pub color_hint: f32,
}

/// One mesh: its vertices and its triangles.
#[derive(Clone, Debug, Default)]
pub(crate) struct GrowthMesh {
    pub vertices: Vec<UndergrowthVertex>,
    pub indices: Vec<u32>,
}

impl GrowthMesh {
    #[cfg(test)]
    pub(crate) fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    fn push(&mut self, pos: [f32; 3], rise: f32, normal: [f32; 3], hint: f32) -> u32 {
        let index = self.vertices.len() as u32;
        self.vertices.push(UndergrowthVertex {
            pos,
            height_frac: rise,
            normal: normalize(normal),
            color_hint: hint,
        });
        index
    }
}

/// A value in 0..1 from an index and a salt, the same on every machine.
fn jitter(i: u32, salt: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
    [v[0] / len, v[1] / len, v[2] / len]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn add(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

/// One arched, tapering strand: where it leaves the root, which way it
/// leans, how tall it stands and how far it reaches out.
struct Strand {
    yaw: f32,
    offset: f32,
    reach: f32,
    height: f32,
    width: f32,
    embed: f32,
    hint: f32,
}

impl Strand {
    /// The centreline at `t` and its tangent.
    fn at(&self, t: f32) -> ([f32; 3], [f32; 3]) {
        let (dz, dx) = self.yaw.sin_cos();
        let r = self.offset + self.reach * t.powf(1.6);
        let dr = self.reach * 1.6 * t.max(1e-3).powf(0.6);
        let y = self.embed + self.height * (1.6 * t - 0.6 * t * t);
        let dy = self.height * (1.6 - 1.2 * t);
        ([dx * r, y, dz * r], [dx * dr, dy, dz * dr])
    }
}

/// Three segments a strand: two-vertex rows at a third and two thirds,
/// closed to a point at the tip (5 triangles).
fn push_strand(mesh: &mut GrowthMesh, s: &Strand) {
    let (dz, dx) = s.yaw.sin_cos();
    let side = [-dz, 0.0, dx];
    let mut rows = Vec::with_capacity(3);
    for k in 0..3 {
        let t = k as f32 / 3.0;
        let (c, tangent) = s.at(t);
        // Twist a folded ribbon progressively away from its basal plane.
        let side = add(
            side,
            normalize(cross(side, tangent)),
            (s.hint - 0.85) * 5.0 * t,
        );
        let normal = cross(side, tangent);
        let half = 0.5 * s.width * (1.0 - t).powf(0.8);
        let hint = s.hint * (0.8 + 0.3 * t);
        let left = mesh.push(add(c, side, -half), t, normal, hint);
        let right = mesh.push(add(c, side, half), t, normal, hint);
        rows.push((left, right));
    }
    let (tip, tangent) = s.at(1.0);
    let tip = mesh.push(tip, 1.0, cross(side, tangent), s.hint * 1.1);
    for k in 0..2 {
        let ((a0, a1), (b0, b1)) = (rows[k], rows[k + 1]);
        mesh.indices.extend_from_slice(&[a0, a1, b0, a1, b1, b0]);
    }
    let (l, r) = rows[2];
    mesh.indices.extend_from_slice(&[l, r, tip]);
}

/// A meadow tuft: five slender arched strands fanned round the root, 0.30 to
/// 0.50 m tall and reaching about 0.36 m out (25 triangles).
pub(crate) fn tuft() -> GrowthMesh {
    let mut mesh = GrowthMesh::default();
    for i in 0..5u32 {
        push_strand(
            &mut mesh,
            &Strand {
                yaw: TAU * (i as f32 + 0.65 * jitter(i, 1)) / 5.0,
                offset: 0.03 + 0.06 * jitter(i, 2),
                reach: 0.08 + 0.28 * jitter(i, 3),
                height: 0.24 + 0.31 * jitter(i, 4),
                width: 0.026 + 0.012 * jitter(i, 5),
                embed: -0.05,
                hint: 0.7 + 0.3 * jitter(i, 6),
            },
        );
    }
    mesh
}

/// A reed clump: three upright culms surrounded by two splayed basal leaves,
/// clustered within about 0.22 m (25 triangles).
pub(crate) fn reed() -> GrowthMesh {
    let mut mesh = GrowthMesh::default();
    for i in 0..5u32 {
        push_strand(
            &mut mesh,
            &Strand {
                yaw: TAU * (i as f32 + 0.8 * jitter(i, 11)) / 5.0,
                offset: 0.03 + 0.11 * jitter(i, 12),
                reach: if i < 3 { 0.08 } else { 0.32 } + 0.08 * jitter(i, 13),
                height: if i < 3 { 1.04 } else { 0.4 } + 0.33 * jitter(i, 14),
                width: 0.024 + 0.008 * jitter(i, 15),
                embed: -0.08,
                hint: 0.7 + 0.3 * jitter(i, 16),
            },
        );
    }
    mesh
}

/// A fern rosette: six wide fronds radiating from a low crown, arching to
/// about 0.48 m and out to about 0.68 m, each keeled along its midrib and
/// carrying two opposing pairs of swept pinnae (48 triangles).
pub(crate) fn frond() -> GrowthMesh {
    let mut mesh = GrowthMesh::default();
    let (length, height, width, embed) = (0.62, 0.48, 0.21, -0.05);
    for i in 0..6u32 {
        let yaw = TAU * (i as f32 + 0.5 * jitter(i, 21)) / 6.0;
        let (dz, dx) = yaw.sin_cos();
        let side = [-dz, 0.0, dx];
        let len = length * (0.85 + 0.3 * jitter(i, 22));
        let rise = height * (0.85 + 0.3 * jitter(i, 23));
        let hint = 0.7 + 0.3 * jitter(i, 24);
        let at = |t: f32| {
            let r = 0.04 + len * t;
            let y = embed + rise * (2.6 * t - 2.0 * t * t) / 0.845;
            let dy = rise * (2.6 - 4.0 * t) / 0.845;
            ([dx * r, y, dz * r], [dx * len, dy, dz * len])
        };
        let (base, tangent) = at(0.0);
        let base = mesh.push(base, 0.0, cross(side, tangent), hint * 0.8);
        let mut rows = Vec::with_capacity(2);
        for t in [0.32f32, 0.68] {
            let (c, tangent) = at(t);
            let up = normalize(cross(side, tangent));
            let mut row = [0; 4];
            for (k, sign) in [-1.0, 1.0].into_iter().enumerate() {
                let edge = add(c, side, sign * 0.033);
                row[k] = mesh.push(edge, t, up, hint);
                let (ahead, _) = at(t + 0.12);
                let leaflet = add(
                    add(ahead, side, sign * width * (0.7 - 0.23 * t)),
                    up,
                    -0.027,
                );
                row[k + 2] = mesh.push(leaflet, t + 0.12, add(up, side, sign * 0.38), hint * 1.1);
            }
            rows.push(row);
        }
        let (tip, tangent) = at(1.0);
        let tip = mesh.push(tip, 1.0, cross(side, tangent), hint * 1.1);
        let ([l, r, a, b], [u, v, c, d]) = (rows[0], rows[1]);
        mesh.indices
            .extend_from_slice(&[base, r, l, l, r, u, r, v, u, u, v, tip]);
        mesh.indices
            .extend_from_slice(&[l, u, a, r, b, v, u, tip, c, v, d, tip]);
    }
    mesh
}

/// The twenty-face solid every stone starts from, split twice into 320
/// triangles over 162 vertices on the unit sphere.
fn icosphere() -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let g = (1.0 + 5.0f32.sqrt()) / 2.0;
    let mut points: Vec<[f32; 3]> = [
        [-1.0, g, 0.0],
        [1.0, g, 0.0],
        [-1.0, -g, 0.0],
        [1.0, -g, 0.0],
        [0.0, -1.0, g],
        [0.0, 1.0, g],
        [0.0, -1.0, -g],
        [0.0, 1.0, -g],
        [g, 0.0, -1.0],
        [g, 0.0, 1.0],
        [-g, 0.0, -1.0],
        [-g, 0.0, 1.0],
    ]
    .map(normalize)
    .to_vec();
    let mut faces: Vec<[u32; 3]> = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    for _ in 0..2 {
        let mut middles: HashMap<(u32, u32), u32> = HashMap::new();
        let mut middle = |a: u32, b: u32, points: &mut Vec<[f32; 3]>| {
            *middles.entry((a.min(b), a.max(b))).or_insert_with(|| {
                let (p, q) = (points[a as usize], points[b as usize]);
                points.push(normalize(add(p, q, 1.0)));
                points.len() as u32 - 1
            })
        };
        let mut split = Vec::with_capacity(faces.len() * 4);
        for [a, b, c] in faces {
            let ab = middle(a, b, &mut points);
            let bc = middle(b, c, &mut points);
            let ca = middle(c, a, &mut points);
            split.extend_from_slice(&[[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
        }
        faces = split;
    }
    (points, faces)
}

/// How far the stone's surface stands out along a unit direction: broad
/// and fine swells, then flat cleavage planes cut across it, so it reads
/// as weathered granite rather than a pebble.
fn stone_radius(p: [f32; 3]) -> f32 {
    let swell = 0.12 * (3.1 * p[0] + 1.7 * p[1]).sin() * (2.3 * p[2] - 0.9 * p[0]).cos()
        + 0.06 * (6.3 * p[1] + 2.1 * p[2]).sin() * (5.1 * p[0] + 0.7).cos()
        + 0.03 * (11.0 * p[2] - 3.0 * p[1]).sin();
    let mut radius = 1.0 + swell;
    for k in 0..7u32 {
        let yaw = TAU * jitter(k, 31);
        let pitch = 0.9 * (jitter(k, 32) - 0.35);
        let (sy, cy) = yaw.sin_cos();
        let plane = [cy * pitch.cos(), pitch.sin(), sy * pitch.cos()];
        let facing = p[0] * plane[0] + p[1] * plane[1] + p[2] * plane[2];
        if facing > 0.2 {
            radius = radius.min((0.84 + 0.1 * jitter(k, 33)) / facing);
        }
    }
    // Sheared shoulder and an oblique fracture across the opposite end.
    for facing in [
        0.74 * p[0] + 0.61 * p[1] - 0.27 * p[2],
        -0.83 * p[0] + 0.4 * p[1] + 0.38 * p[2],
    ] {
        if facing > 0.0 {
            radius = radius.min(0.73 / facing);
        }
    }
    radius
}

/// A boulder of unit radius: the split solid swelled and cut into planes,
/// its underside pressed flat, stood on its base sunk 0.04 m, with normals
/// blended smooth across the facets (320 triangles).
pub(crate) fn stone() -> GrowthMesh {
    let (points, faces) = icosphere();
    let mut placed: Vec<[f32; 3]> = points
        .iter()
        .map(|&p| {
            let r = stone_radius(p);
            let mut q = [p[0] * r, p[1] * r, p[2] * r];
            // Offset slabs leave a sloping shelf and a chipped upper lip.
            let lip = 0.71 - 0.14 * q[0] + 0.09 * q[2];
            let step = ((q[2] + 0.3 * q[0] + 0.16) * 4.0).clamp(0.0, 1.0);
            q[1] = q[1].min(lip + 0.17 * step);
            if q[1] < -0.42 {
                q[1] = -0.42 + (q[1] + 0.42) * 0.25;
            }
            q
        })
        .collect();
    let low = placed.iter().map(|q| q[1]).fold(f32::MAX, f32::min);
    let high = placed.iter().map(|q| q[1]).fold(f32::MIN, f32::max);
    for q in &mut placed {
        q[1] -= low + 0.04;
    }
    let mut normals = vec![[0.0f32; 3]; placed.len()];
    let mut indices = Vec::with_capacity(faces.len() * 3);
    for [a, b, c] in faces {
        let (pa, pb, pc) = (placed[a as usize], placed[b as usize], placed[c as usize]);
        let face = cross(add(pb, pa, -1.0), add(pc, pa, -1.0));
        let centre = add(add(pa, pb, 1.0), pc, 1.0);
        let lifted = add(centre, [0.0, 3.0 * (low + 0.04), 0.0], 1.0);
        let outward = face[0] * lifted[0] + face[1] * lifted[1] + face[2] * lifted[2] >= 0.0;
        let tri = if outward { [a, b, c] } else { [a, c, b] };
        let sign = if outward { 1.0 } else { -1.0 };
        for v in tri {
            normals[v as usize] = add(normals[v as usize], face, sign);
        }
        indices.extend_from_slice(&tri);
    }
    let span = (high - low).max(1e-3);
    let mut mesh = GrowthMesh {
        vertices: Vec::with_capacity(placed.len()),
        indices,
    };
    for (i, (q, n)) in placed.iter().zip(&normals).enumerate() {
        let hint = 0.75 + 0.5 * jitter(i as u32, 41);
        mesh.push(*q, ((q[1] + 0.04) / span).clamp(0.0, 1.0), *n, hint);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(mesh: &GrowthMesh, base: f32) {
        assert!(!mesh.vertices.is_empty() && mesh.indices.len() % 3 == 0);
        assert!(mesh
            .indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len()));
        for v in &mesh.vertices {
            let all = v
                .pos
                .iter()
                .chain(&v.normal)
                .chain([&v.height_frac, &v.color_hint]);
            assert!(all.into_iter().all(|x| x.is_finite()), "{v:?}");
            let len = v.normal.iter().map(|x| x * x).sum::<f32>().sqrt();
            assert!((len - 1.0).abs() < 1e-3, "{v:?}");
            assert!((0.0..=1.0).contains(&v.height_frac), "{v:?}");
        }
        let low = mesh
            .vertices
            .iter()
            .map(|v| v.pos[1])
            .fold(f32::MAX, f32::min);
        assert!((low - base).abs() < 0.02, "base {low}, wanted {base}");
    }

    #[test]
    fn woodland_ribbons_are_whole_and_rooted() {
        let grass = woodland_tuft();
        sound(&grass, -0.05);
        sound(&woodland_herb(), -0.04);
        assert_eq!(grass.triangles(), tuft().triangles());
        assert!(grass
            .vertices
            .iter()
            .any(|v| v.color_hint < 0. && v.pos[1] > 0.6));
    }

    #[test]
    fn woodland_edges_recover_each_ribbon_centre_and_leave_tips_fixed() {
        let tuft = woodland_tuft();
        let edges = woodland_edges(&tuft);
        assert_eq!(edges.len(), tuft.vertices.len());
        for (i, vertex) in tuft.vertices.iter().enumerate() {
            if vertex.height_frac == 1. {
                assert_eq!(edges[i], [0.; 3]);
            } else {
                let opposite = if i > 0 && tuft.vertices[i - 1].height_frac == vertex.height_frac {
                    i - 1
                } else {
                    i + 1
                };
                assert_ne!(edges[i], [0.; 3]);
                let reflected = add(vertex.pos, edges[i], -2.);
                let diff = add(reflected, tuft.vertices[opposite].pos, -1.);
                assert!(diff.iter().all(|v| v.abs() < 1e-6));
            }
        }
    }

    #[test]
    fn every_mesh_is_whole_sunk_at_its_base_and_inside_its_budget() {
        let (tuft, reed, frond, stone) = (tuft(), reed(), frond(), stone());
        sound(&tuft, -0.05);
        sound(&reed, -0.08);
        sound(&frond, -0.05);
        sound(&stone, -0.04);
        assert!(stone
            .vertices
            .iter()
            .all(|v| v.pos[0].hypot(v.pos[2]) <= 1.21));
        assert_eq!(tuft.triangles(), 25);
        assert_eq!(reed.triangles(), 25);
        assert_eq!(frond.triangles(), 48);
        assert_eq!((stone.vertices.len(), stone.triangles()), (162, 320));
        let top = |m: &GrowthMesh| m.vertices.iter().map(|v| v.pos[1]).fold(f32::MIN, f32::max);
        assert!((0.3..0.6).contains(&top(&tuft)), "{}", top(&tuft));
        assert!((0.8..1.35).contains(&top(&reed)), "{}", top(&reed));
        assert!((0.35..0.62).contains(&top(&frond)), "{}", top(&frond));
        assert!((1.0..1.8).contains(&top(&stone)), "{}", top(&stone));
    }

    #[test]
    fn a_stone_faces_outward_and_its_top_is_highest() {
        let mesh = stone();
        let mut volume = 0.0;
        for tri in mesh.indices.chunks(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
            let n = cross(add(b.pos, a.pos, -1.0), add(c.pos, a.pos, -1.0));
            let blended = add(add(a.normal, b.normal, 1.0), c.normal, 1.0);
            assert!(n[0] * blended[0] + n[1] * blended[1] + n[2] * blended[2] > 0.0);
            let k = cross(b.pos, c.pos);
            volume += (a.pos[0] * k[0] + a.pos[1] * k[1] + a.pos[2] * k[2]) / 6.0;
        }
        assert!(volume > 1.0, "a boulder of {volume} m³ faces inward");
        let top = mesh
            .vertices
            .iter()
            .max_by(|a, b| a.pos[1].total_cmp(&b.pos[1]));
        assert!(top.is_some_and(|v| v.height_frac > 0.95));
    }
}
