//! Small deposits of litter and colonies of moss, heaviest at the roots.
use super::super::ground::Shade;
use super::{
    fbm, mesh_height, smoothstep, unit, water, xyz, Blade, GrowthMesh, LandscapeTree,
    UndergrowthVertex, Vec3, TAU,
};

// Equal projected cover would let a large leaf displace several small
// ones. Bias the mix further toward the small blades that fill the gaps.
pub(super) fn fall<'a>(leaves: &'a [Blade]) -> impl Fn(f64) -> &'a Blade {
    let mut total = 0.;
    let cdf: Vec<_> = leaves
        .iter()
        .filter(|leaf| leaf.params.section_roundness < 0.5)
        .map(|leaf| {
            total += (leaf.params.length * leaf.params.width).powf(-1.3);
            (total, leaf)
        })
        .collect();
    move |u| cdf[cdf.partition_point(|&(end, _)| end < u * total)].1
}

// The old bed hides the underside and stalk. Keep every point on the
// margin and share a midrib station across three consecutive rows.
pub(super) fn pressed(e: &telperion_core::foliage::Element) -> (Vec<usize>, Vec<u32>) {
    let Some(a) = &e.anatomy else {
        return (
            (0..e.positions.len()).map(|i| 2 * i).collect(),
            e.indices.clone(),
        );
    };
    let mut top = Vec::new();
    let mut indices = Vec::new();
    let last = a.sections.len() - 1;
    let mut rib = 0;
    let mut from = 0;
    let mut edges = Vec::new();
    for (j, row) in a.sections.iter().enumerate() {
        let edge = top.len() as u32;
        top.push(2 * row.start);
        if row.len() > 1 {
            top.push(2 * (row.end - 1));
        }
        edges.push([edge, top.len() as u32 - 1]);
        if j != last && j % 3 != 2 {
            continue;
        }
        let next = if j == last {
            edge
        } else {
            top.push(2 * (row.start + 1));
            top.len() as u32 - 1
        };
        // A pointed tip can taper faster than its chord. Anchor the
        // final shoulder to the rib below, never across the tip.
        let pivot = if j == last { j - 1 } else { (from + j) / 2 };
        for side in 0..2 {
            let mut add = |a, b, c| {
                if a != b && a != c && b != c {
                    indices.extend(if side == 0 { [a, c, b] } else { [a, b, c] });
                }
            };
            for i in from..j {
                add(
                    if i < pivot { rib } else { next },
                    edges[i][side],
                    edges[i + 1][side],
                );
            }
            add(rib, edges[pivot][side], next);
        }
        rib = next;
        from = j;
    }
    (top, indices)
}

fn ground(x: f64, z: f64) -> Vec3 {
    Vec3::new(x, mesh_height(x, z), z)
}

fn direction(yaw: f64) -> Vec3 {
    Vec3::new(yaw.sin(), 0., yaw.cos())
}

// stone_fragment reads the whole part of -hint as material and the
// fractional part as relief within the material. Keep away from integers.
fn vertex(mesh: &mut GrowthMesh, p: Vec3, n: Vec3, tone: f32, hint: f32) {
    mesh.vertices.push(UndergrowthVertex {
        pos: xyz(p),
        normal: xyz(n.normalized()),
        height_frac: tone,
        color_hint: hint,
    });
}

pub(super) fn clumps(
    [cx, cz]: [f64; 2],
    trees: &[LandscapeTree],
    leaves: &[Blade],
    mesh: &mut GrowthMesh,
) {
    let shade = Shade::new(trees);
    let pick = fall(leaves);
    let needles = leaves.iter().any(|b| b.params.section_roundness >= 0.5);
    let blades = leaves.iter().any(|b| b.params.section_roundness < 0.5);
    for i in 0..2200 {
        let draw = |n: u64| unit(i, n + 904);
        let x = cx + 13. * (draw(0) - 0.5);
        let z = cz + 13. * (draw(1) - 0.5);
        let edge = 1. - smoothstep(5., 6.5, (x - cx).hypot(z - cz));
        if edge == 0. || water(x, z) > 0.43 {
            continue;
        }
        let root = 1. - smoothstep(-0.45, 0.85, shade.root_clearance(trees, x, z));
        let hollow = smoothstep(0.32, 0.69, fbm(x / 0.53, z / 0.83, 3, 471));
        if draw(2) >= edge * (0.12 + 0.29 * hollow + 0.55 * root) {
            continue;
        }
        let at = ground(x, z);
        let yaw = TAU * draw(3);
        let tone = draw(4) as f32;
        if draw(5) < 0.28 + 0.47 * root {
            let span = 0.07 + (0.14 + 0.1 * root) * draw(6);
            for j in 0..6 {
                let turn = yaw + j as f64 * 2.4 + draw(82 + j);
                let offset = direction(turn) * (span * (j as f64).sqrt() * 0.62);
                let r = span * (0.65 + 0.52 * draw(10 + j)) / (1. + j as f64 * 0.26);
                cushion(
                    mesh,
                    ground(x + offset.x, z + offset.z),
                    r,
                    turn,
                    tone,
                    i * 6 + j,
                );
            }
        }
        // Larger pieces stop at the edge of the cushion.
        let rim = at - direction(yaw) * (0.17 + 0.21 * draw(88));
        let rim = ground(rim.x, rim.z);
        if draw(7) < 0.42 + 0.25 * root {
            flake(mesh, rim, yaw, 0.043 + 0.11 * draw(8), tone, i);
        } else if needles && draw(8) < 0.2 {
            cone(mesh, rim, yaw, 0.038 + 0.045 * draw(9), tone);
        }
        if !blades {
            continue;
        }

        if draw(16) < 0.065 {
            seedling(mesh, at, yaw, pick(draw(17)), 0.09 + 0.15 * draw(18), tone);
        }
        // A fan of leaves gathers on the other side. Settle the newer
        // half on the older bed without stacking every curl in a column.
        let drift = at + direction(yaw) * 0.14;
        let count = 3 + (5. * root + 3. * draw(19)) as u64;
        let first = mesh.indices.len();
        let mut last = first;
        for j in 0..count {
            if j == count / 2 {
                last = mesh.indices.len();
            }
            let start = mesh.vertices.len();
            let k = 20 + 4 * j;
            let p = drift + direction(TAU * draw(k)) * (0.105 * draw(k + 1).sqrt());
            let leaf = pick(draw(k + 2));
            leaf.lay(
                mesh,
                ground(p.x, p.z),
                yaw + 4.8 * draw(k + 3),
                draw(k + 1),
                (0.15 + 0.07 * j as f32 + 0.28 * tone).min(1.),
                j < count / 2,
            );
            if last > first {
                settle(mesh, start, first..last, p);
            }
        }
    }
}

// Probe the underside near the centre. Compress a tall curl below it
// rather than balancing the whole blade on an upturned edge.
fn settle(mesh: &mut GrowthMesh, start: usize, bed: std::ops::Range<usize>, centre: Vec3) {
    let (lower, leaf) = mesh.vertices.split_at_mut(start);
    let mut lift = 0.0_f32;
    let distance = |v: &UndergrowthVertex| {
        (v.pos[0] - centre.x as f32).powi(2) + (v.pos[2] - centre.z as f32).powi(2)
    };
    let [x, y, z] = leaf
        .iter()
        .skip(1)
        .step_by(2)
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .unwrap()
        .pos;
    for tri in mesh.indices[bed].chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| lower[tri[i] as usize].pos);
        let edge = |p: [f32; 3], q: [f32; 3]| (p[2] - z) * (q[0] - x) - (p[0] - x) * (q[2] - z);
        let (u, v, w) = (edge(b, c), edge(c, a), edge(a, b));
        if u >= 0. && v >= 0. && w >= 0. && u + v + w > 1e-10 {
            let height = (u * a[1] + v * b[1] + w * c[1]) / (u + v + w);
            lift = lift.max(height - y);
        }
    }
    if lift > 0. {
        for v in leaf {
            v.pos[1] += lift.min(0.012);
        }
    }
}

// A ragged skirt sunk into the bank and two uneven rings of soft growth.
fn cushion(mesh: &mut GrowthMesh, at: Vec3, r: f64, yaw: f64, tone: f32, seed: u64) {
    let base = mesh.vertices.len() as u32;
    let axis = direction(yaw);
    let h = r * (0.32 + 0.32 * unit(seed, 35));
    // Follow the bank across the hummock, including its downhill edge.
    let dx = (mesh_height(at.x + r, at.z) - at.y) / r;
    let dz = (mesh_height(at.x, at.z + r) - at.y) / r;
    let up = Vec3::new(-dx, 1., -dz);
    vertex(mesh, at + Vec3::Y * h, up, tone, -1.87);
    for (j, (radius, height)) in [(0.48, 0.87), (0.85, 0.48), (1., -0.42)]
        .into_iter()
        .enumerate()
    {
        for k in 0..8 {
            let d = direction(yaw + TAU * k as f64 / 8.);
            let radial =
                (d + axis * (axis.dot(d) * 0.42)) * (r * radius * (0.72 + 0.5 * unit(seed, k)));
            let wobble = unit(seed, 10 + j as u64 * 8 + k);
            let mut p = at + radial;
            p.y = if j == 2 {
                mesh_height(p.x, p.z)
            } else {
                at.y - up.dot(radial)
            };
            p.y += h * (height + 0.26 * (wobble - 0.5));
            let n = d * radius + up * (height + 0.24 * wobble);
            vertex(
                mesh,
                p,
                n,
                tone,
                -1.08 - 0.65 * height.max(0.) as f32 - 0.18 * wobble as f32,
            );
            let a = base + 1 + j as u32 * 8 + k as u32;
            let b = if k == 7 { a - 7 } else { a + 1 };
            if j == 0 {
                mesh.indices.extend([base, a, b]);
            } else {
                mesh.indices.extend([a - 8, a, b, b, b - 8, a - 8]);
            }
        }
    }
}

// Bent, torn strips with a dark split down the grain.
fn flake(mesh: &mut GrowthMesh, at: Vec3, yaw: f64, len: f64, tone: f32, seed: u64) {
    let base = mesh.vertices.len() as u32;
    let along = direction(yaw);
    let side = Vec3::Y.cross(along);
    for j in 0..4 {
        for k in 0..3 {
            let u = k as f64 - 1.;
            let t = (j as f64 + 0.42 * unit(seed, j * 3 + k)) / 3.;
            let p = at + along * (t * len) + side * (len * u * (0.06 + 0.15 * unit(seed, j + 32)));
            let h = len * (0.06 * u * u + 0.13 * (t - 0.45).powi(2) + 0.08 * t * u - 0.003);
            vertex(
                mesh,
                ground(p.x, p.z) + Vec3::Y * h,
                Vec3::Y - side * (u * 0.72),
                tone,
                -3.22 - 0.52 * u.abs() as f32,
            );
            let a = base + (j * 3 + k) as u32;
            if j > 0 && k > 0 {
                mesh.indices.extend([a - 4, a - 1, a, a, a - 3, a - 4]);
            }
        }
    }
}

// Successive whorls overlap like shingles. The shoulders flare out
// from a dark seed pocket before turning toward the point.
fn cone(mesh: &mut GrowthMesh, at: Vec3, yaw: f64, len: f64, tone: f32) {
    let end = at + direction(yaw) * len;
    let tip = ground(end.x, end.z);
    let axis = (tip - at).normalized();
    let side = Vec3::Y.cross(axis).normalized();
    let up = axis.cross(side);
    let radial = |angle: f64| side * angle.sin() + up * angle.cos();
    let centre = |t: f64| at.lerp(tip, t) + up * ((0.27 - 0.12 * t) * len);
    for j in 0..6 {
        let t = j as f64 / 6.;
        let r = len * (0.28 - 0.14 * t) * (1. - (t - 0.33).powi(2) * 1.8);
        for k in 0..7 {
            let angle = (k as f64 + 0.46 * j as f64) * TAU / 7.;
            let out = radial(angle);
            let base = mesh.vertices.len() as u32;
            let shoulder = centre(t + 0.14);
            let n = out - axis * 0.36;
            vertex(mesh, centre(t) + out * (r * 0.42), n, tone, -4.08);
            vertex(mesh, shoulder + radial(angle - 0.53) * r, n, tone, -4.49);
            vertex(mesh, shoulder + out * (r * 1.16), out, tone, -4.90);
            vertex(mesh, shoulder + radial(angle + 0.53) * r, n, tone, -4.46);
            vertex(
                mesh,
                centre(t + 0.21) + out * (r * 0.81),
                out + axis,
                tone,
                -4.69,
            );
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3, 1, 4, 2, 2, 4, 3].map(|i| base + i));
        }
    }
}

// The first leaves share one element and rise alternately up a short stem.
fn seedling(mesh: &mut GrowthMesh, at: Vec3, yaw: f64, leaf: &Blade, h: f64, tone: f32) {
    let axis = Vec3::Y + direction(yaw) * 0.14;
    let base = mesh.vertices.len() as u32;
    for j in 0..=1 {
        for k in 0..4 {
            let n = direction(k as f64 * TAU / 4.);
            vertex(
                mesh,
                at + axis * (h * j as f64) + n * (0.002 - 0.001 * j as f64),
                n,
                tone,
                -2.26,
            );
            if j == 0 {
                let a = base + k;
                let b = base + (k + 1) % 4;
                mesh.indices.extend([a, b, a + 4, a + 4, b, b + 4]);
            }
        }
    }
    let end = leaf.points.len();
    let origin = (leaf.points[end - 4] + leaf.points[end - 2]) * 0.5;
    for j in 0..4 {
        let t = j as f64 / 3.;
        let bud = at + axis * (h * (0.52 + 0.48 * t));
        let turn = |v: Vec3| {
            v.rotate(Vec3::X, -0.16 - 0.58 * t)
                .rotate(Vec3::Y, yaw + 2.4 * j as f64)
        };
        let base = mesh.vertices.len() as u32;
        for ((p, n), [s, side]) in leaf.points.iter().zip(&leaf.normals).zip(&leaf.uv) {
            let light = 0.8 + 0.25 * s + 0.19 * (1. - side.abs());
            let p = bud + turn(*p - origin) * (0.77 - 0.29 * t);
            vertex(mesh, p, turn(*n), tone, -2.08 - 0.64 * light);
        }
        mesh.indices.extend(leaf.indices.iter().map(|i| base + i));
    }
}

/// A tapered, slightly bent stick. Needles use the same section at a
/// smaller scale. The centre rises off the ground between the ends.
pub(super) fn stick(mesh: &mut GrowthMesh, at: Vec3, yaw: f64, len: f64, r: f64, tone: f32) {
    let (s, c) = yaw.sin_cos();
    let side = Vec3::new(c, 0., -s);
    let end = at + Vec3::new(s, 0., c) * len;
    let end = Vec3::new(end.x, mesh_height(end.x, end.z), end.z);
    let base = mesh.vertices.len() as u32;
    for j in 0..=2 {
        let t = j as f64 * 0.5;
        let bend = if j == 1 { 1. } else { 0. };
        let p = at.lerp(end, t) + side * (bend * len * 0.047) + Vec3::Y * (r * (0.85 + bend));
        for k in 0..5 {
            let (u, v) = (TAU * k as f64 / 5.).sin_cos();
            let n = side * u + Vec3::Y * v;
            mesh.vertices.push(UndergrowthVertex {
                pos: xyz(p + n * (r * (1. - 0.62 * t))),
                normal: xyz(n),
                height_frac: tone,
                color_hint: 0.8 + 0.1 * k as f32,
            });
            if j > 0 {
                let a = base + (j - 1) * 5 + k;
                let b = base + (j - 1) * 5 + (k + 1) % 5;
                mesh.indices.extend([a, a + 5, b, b, a + 5, b + 5]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::Stand;
    use super::super::dried;
    use super::*;
    use telperion_core::presets::Preset;

    #[test]
    fn upper_leaf_rests_on_the_older_blade() {
        let mut mesh = GrowthMesh::default();
        for p in [-Vec3::X - Vec3::Z, Vec3::Z, Vec3::X - Vec3::Z] {
            vertex(&mut mesh, p + Vec3::Y * 0.007, Vec3::Y, 0., 1.);
        }
        mesh.indices.extend([0, 1, 2]);
        vertex(&mut mesh, Vec3::Y * 0.001, Vec3::Y, 0., 1.);
        vertex(&mut mesh, Vec3::ZERO, -Vec3::Y, 0., 1.);
        settle(&mut mesh, 3, 0..3, Vec3::ZERO);
        assert!((mesh.vertices[4].pos[1] - 0.007).abs() < 1e-6);
        assert!((mesh.vertices[3].pos[1] - 0.008).abs() < 1e-6);
    }

    #[test]
    fn clumps_gather_at_roots_with_distinct_materials() {
        let mut leaves = dried(Preset::EuropeanBeech.parameters().element).unwrap();
        leaves.extend(dried(Preset::ScotsPine.parameters().element).unwrap());
        let tree = LandscapeTree {
            position: ground(29., 54.),
            age: 68.,
            seed: 7,
            stand: Stand::Shade,
            hero: false,
            yaw: 0.,
        };
        let deposit = |trees: &[LandscapeTree]| {
            let mut mesh = GrowthMesh::default();
            clumps([29., 54.], trees, &leaves, &mut mesh);
            mesh
        };
        let mesh = deposit(&[tree]);
        let near = |m: &GrowthMesh| {
            m.vertices
                .iter()
                .filter(|v| (v.pos[0] - 29.).hypot(v.pos[2] - 54.) < 1.5)
                .count()
        };
        assert!(near(&mesh) > near(&deposit(&[])));
        let mut counts = [0; 5];
        for tri in mesh.indices.chunks_exact(3) {
            let ids = [0, 1, 2].map(|i| {
                let v = &mesh.vertices[tri[i] as usize];
                assert!(v.pos.iter().chain(&v.normal).all(|x| x.is_finite()));
                (-v.color_hint).max(0.) as usize
            });
            assert_eq!(ids, [ids[0]; 3]);
            counts[ids[0]] += 1;
        }
        assert!(counts.iter().all(|&n| n > 0));
        let bytes =
            mesh.vertices.len() * std::mem::size_of::<UndergrowthVertex>() + mesh.indices.len() * 4;
        assert!(bytes < 10_000_000, "clumps added {bytes} bytes");
    }
}
