//! Last year's litter on a short stretch of woodland floor. Fixed world
//! positions and a feathered edge keep the bed still as the eye moves.
mod details;
use super::ground::{creek_x, fbm, mesh_height, smoothstep, unit, water, BED_HALF_WIDTH};
use super::LandscapeTree;
use crate::{
    device::{RenderError, Result},
    forest::{
        undergrowth::mesh::{GrowthMesh, UndergrowthVertex},
        ForestRenderer, UndergrowthData,
    },
};
use details::stick;
use std::f64::consts::TAU;
use telperion_core::{foliage::ElementParams, math::Vec3, pipeline::executor};

impl ForestRenderer {
    /// Set the valley undergrowth with a bed of last year's dry leaves,
    /// centred at [x, z] on the valley mesh. The blade comes from the
    /// canopy's element rows, independent of the current year's season.
    pub fn set_woodland_floor(
        &mut self,
        data: UndergrowthData,
        centre: [f64; 2],
        blade: ElementParams,
    ) -> Result<()> {
        self.set_woodland_floor_with_trees(data, centre, &[blade], &[])
    }

    /// Litter from the surrounding canopies. Catch drifts and moss at
    /// actual root collars, including trees outside the planted stands.
    pub fn set_woodland_floor_with_trees(
        &mut self,
        mut data: UndergrowthData,
        centre: [f64; 2],
        blades: &[ElementParams],
        trees: &[LandscapeTree],
    ) -> Result<()> {
        let mut leaves = Vec::new();
        for &blade in blades {
            leaves.extend(dried(blade)?);
        }
        if leaves.is_empty() {
            return Err(RenderError::Scene("empty litter palette".into()));
        }
        let mut pieces = bed(centre, &leaves)?;
        details::clumps(centre, trees, &leaves, &mut pieces);
        drift(centre, &leaves, &mut pieces, &mut data);
        super::floor::dress_bank(&mut data, centre, 1., trees);
        self.set_floor_layers(Some(&data), Some(&pieces))?;
        self.scene.bank_side = (centre[0] - creek_x(centre[1])).signum() as f32;
        Ok(())
    }
}

fn xyz(p: Vec3) -> [f32; 3] {
    [p.x as f32, p.y as f32, p.z as f32]
}

// The dry blade uses the longitudinal and transverse arcs of the shed
// leaf study. The ground only resolves the large folds and the midrib.
fn arc(a: f64) -> [f64; 2] {
    if a.abs() < 1e-4 {
        [1., a * 0.5]
    } else {
        [a.sin() / a, (1. - a.cos()) / a]
    }
}

struct Blade {
    params: ElementParams,
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    indices: Vec<u32>,
    tones: Vec<f32>,
}

fn dried(p: ElementParams) -> Result<Vec<Blade>> {
    // Resolve the large folds here. Fine margin roll on the crown
    // would expand every fallen blade to sixteen columns.
    let mut e = executor::element(ElementParams {
        axial_segments: (2 * p.lobe_count.min(5) + 2).max(5),
        cross_segments: 2,
        margin_roll: 0.,
        ..p
    })?;
    // A dry leaf has no atlas to cut away the carrier outside its
    // lobes. Pull the two outer vertices of each row to the same margin
    // the crown uses. A few samples cannot resolve every tooth.
    if let Some(a) = &e.anatomy {
        use telperion_core::foliage::margin::{margin, ray_frame};
        let mut outline = [p.section_roundness as f32; 9];
        outline[1..].copy_from_slice(&a.outline);
        for i in a.vertices.clone() {
            let (s, side) = (e.coords[i * 2], e.coords[i * 2 + 1]);
            if side == 0. {
                continue;
            }
            let (mut lo, mut hi) = (0., 1.);
            for _ in 0..7 {
                let mid = 0.5 * (lo + hi);
                let u = side * mid;
                if margin(s, u, ray_frame(s, u), &outline)[1] >= 0. {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            e.positions[i].x *= f64::from(lo);
        }
        // Shell one tapered petiole strip instead of doubling a closed peg.
        e.positions.truncate(a.vertices.end);
        e.indices.truncate(a.indices.end);
        let start = e.positions.len() as u32;
        let r = 0.018 * p.width;
        e.positions.extend([Vec3::X * -r, Vec3::X * r]);
        e.indices.extend([start, start + 1, 0]);
    }
    let mut edges = std::collections::BTreeSet::new();
    let mut indices = Vec::new();
    for t in e.indices.chunks_exact(3) {
        let [a, b, c] = [t[0] * 2, t[1] * 2, t[2] * 2];
        indices.extend([a, b, c, c + 1, b + 1, a + 1]);
        for (i, j) in [(a, b), (b, c), (c, a)] {
            if !edges.remove(&(j, i)) {
                edges.insert((i, j));
            }
        }
    }
    for (a, b) in edges {
        indices.extend([b, a, a + 1, b, a + 1, b + 1]);
    }
    let shape = |k: u64| {
        let draw = |c| unit(k, c);
        let far = 0.12 + 1.1 * (k as f64 / 7.).powf(1.2);
        let toward = |v: f64| if v < 0.7 { 1. } else { -0.7 };
        let along = far * (0.3 + 1.1 * draw(1)) * toward(draw(2));
        let across = far * (0.5 + 1.2 * draw(3)) * toward(draw(4));
        let twist = far * 2. * (draw(5) - 0.5);
        let mut points = Vec::new();
        let mut tones = Vec::new();
        for v in &e.positions {
            let s = ((v.y - p.connector_length) / p.length).clamp(0., 1.);
            let x = v.x + 0.16 * (draw(8) - 0.5) * s * s * p.length;
            let cup = across * (0.35 + 0.9 * s) * x / (0.5 * p.width);
            let [out, up] = arc(cup);
            let [on, off] = arc(along * s);
            let h = x * up + v.z + x * (twist * s).sin() + s * p.length * off;
            let z = v.y + s * p.length * (on - 1.);
            // Element +Z is the upper face. Give the margin a real edge.
            for depth in [0.00045, -0.00045] {
                points.push(Vec3::new(-x * out, h + depth, z));
                tones.push((0.8 + 0.25 * s + 0.19 * (1. - (v.x / p.width * 2.).abs())) as f32);
            }
        }
        // The old bed supports a leaf on opposite sides of its middle.
        // Tip it down before placing it on the local tangent plane.
        let centre = points.iter().fold(Vec3::ZERO, |s, v| s + *v) / points.len() as f64;
        points.iter_mut().for_each(|v| *v -= centre);
        let axis = support(&points);
        if axis.y < 1. {
            let turn = axis.cross(Vec3::Y).normalized();
            let angle = axis.y.acos();
            for face in points.chunks_exact_mut(2) {
                // Settle the underside, then keep the full edge height
                // above it, even where the folded blade tipped steeply.
                face[1] = face[1].rotate(turn, angle);
                face[0] = face[1] + Vec3::Y * 0.0009;
            }
        }
        let mut normals = vec![Vec3::ZERO; points.len()];
        for t in e.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| t[i] as usize * 2);
            let normal = (points[b] - points[a]).cross(points[c] - points[a]);
            for i in [a, b, c] {
                normals[i] += normal;
                normals[i + 1] -= normal;
            }
        }
        Blade {
            params: p,
            points,
            normals,
            indices: indices.clone(),
            tones,
        }
    };
    Ok((0..8).map(shape).collect())
}

/// The support triangle of the shed-leaf study. Only eight shapes need
/// settling here, so test their lower faces directly. A stable face
/// surrounds the centre in plan and leaves the other corners above it.
fn support(points: &[Vec3]) -> Vec3 {
    for (i, &a) in points.iter().enumerate() {
        for (j, &b) in points[..i].iter().enumerate() {
            for &c in &points[..j] {
                let edges = [a.cross(b).y, b.cross(c).y, c.cross(a).y];
                if edges.iter().any(|&v| v < -1e-12) && edges.iter().any(|&v| v > 1e-12) {
                    continue;
                }
                let n = (b - a).cross(c - a);
                if n.y.abs() < 1e-10 {
                    continue;
                }
                let up = (n * n.y.signum()).normalized();
                if up.y > 0.5 && points.iter().all(|v| (*v - a).dot(up) >= -1e-6) {
                    return up;
                }
            }
        }
    }
    Vec3::Y
}

impl Blade {
    fn lay(&self, mesh: &mut GrowthMesh, at: Vec3, yaw: f64, scale: f64, tone: f32) {
        let (s, c) = yaw.sin_cos();
        let turn = |v: Vec3| Vec3::new(v.x * c + v.z * s, v.y, v.z * c - v.x * s);
        // Lower the curled sheet until its underside touches the bank.
        // Fit the slope over the width of the piece, including at cell edges.
        let dx = (mesh_height(at.x + 0.05, at.z) - at.y) * 20.;
        let dz = (mesh_height(at.x, at.z + 0.05) - at.y) * 20.;
        let low = self.points.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let base = mesh.vertices.len() as u32;
        for ((p, n), hint) in self.points.iter().zip(&self.normals).zip(&self.tones) {
            let v = turn(*p) * scale;
            let h = dx * v.x + dz * v.z - low * scale + 0.0006;
            let n = turn(*n);
            let normal = Vec3::new(n.x - dx * n.y, n.y, n.z - dz * n.y);
            mesh.vertices.push(UndergrowthVertex {
                pos: xyz(at + v + Vec3::Y * h),
                height_frac: tone,
                normal: xyz(if normal.length_squared() > 1e-24 {
                    normal.normalized()
                } else {
                    Vec3::Y
                }),
                color_hint: *hint,
            });
        }
        mesh.indices.extend(self.indices.iter().map(|i| base + i));
    }
}

fn bed([cx, cz]: [f64; 2], leaves: &[Blade]) -> Result<GrowthMesh> {
    if !cx.is_finite() || !cz.is_finite() || cx.hypot(cz) > super::EXTENT_M / 2. - 10. {
        return Err(RenderError::Scene("litter bed outside the valley".into()));
    }
    let mut mesh = GrowthMesh::default();
    for i in 0..31000 {
        let draw = |n| unit(i, n);
        let x = cx + 18. * (draw(20) - 0.5);
        let z = cz + 18. * (draw(21) - 0.5);
        let edge = 1. - smoothstep(3.5, 9., (x - cx).hypot(z - cz));
        let drift = fbm(x / 0.68, z / 0.94, 3, 471);
        if draw(22) >= edge * (0.21 + 0.79 * smoothstep(0.32, 0.67, drift)) || water(x, z) > 0.39 {
            continue;
        }
        let at = Vec3::new(x, mesh_height(x, z), z);
        let yaw = TAU * draw(23);
        let tone = draw(24) as f32;
        let leaf = &leaves[(draw(27) * leaves.len() as f64) as usize];
        if draw(25) < 0.06 {
            stick(
                &mut mesh,
                at,
                yaw,
                0.12 + 0.29 * draw(26),
                0.003 + 0.006 * draw(27),
                0.22 * tone,
            );
        } else if leaf.params.section_roundness >= 0.5 {
            for turn in [yaw, yaw + 0.18 + 0.6 * draw(27)] {
                stick(
                    &mut mesh,
                    at,
                    turn,
                    leaf.params.length * (0.78 + 0.55 * draw(26)),
                    leaf.params.width * 0.5,
                    0.25 + 0.35 * tone,
                );
            }
        } else {
            leaf.lay(
                &mut mesh,
                at,
                yaw,
                0.58 + 0.77 * draw(26),
                0.24 + 0.76 * tone,
            );
        }
    }
    Ok(mesh)
}

// Sparse drifts along the bank beyond the dense bed. At a grazing angle
// the raised edges still show when a whole flat leaf fits in a pixel.
fn drift([cx, cz]: [f64; 2], leaves: &[Blade], mesh: &mut GrowthMesh, data: &mut UndergrowthData) {
    let side = (cx - creek_x(cz)).signum();
    for i in 0..14000 {
        let draw = |n: u64| unit(i, n + 601);
        let z = cz + 54. * (draw(0) - 0.5);
        let bank = 6. * draw(1);
        let x = creek_x(z) + side * (BED_HALF_WIDTH + 0.6 + bank);
        let distance = (x - cx).hypot(z - cz);
        if distance >= 27. || z.abs().max(x.abs()) >= super::EXTENT_M / 2. - 1. {
            continue;
        }
        let edge = (1. - smoothstep(16., 27., distance)) * (1. - smoothstep(4., 6., bank));
        let patch = smoothstep(0.32, 0.65, fbm(x / 0.49, z / 0.79, 3, 517));
        let gravel = 1. - smoothstep(0.28, 1.78, bank);
        let yaw = TAU * draw(2);
        if draw(3) < gravel * edge * (0.12 + 0.51 * patch) {
            let size = 0.018 + 0.055 * draw(4).powi(3);
            let turn = [yaw, 0.49 + 0.27 * draw(5), 0.32, draw(6)];
            data.stones
                .push(super::floor::stone(x, z, size, 0.34, turn));
            continue;
        }
        let beyond = smoothstep(4., 9., distance).max(gravel);
        let density = edge * beyond * smoothstep(0.25, 1.2, bank) * (0.06 + 0.56 * patch);
        if draw(7) >= density {
            continue;
        }
        let at = Vec3::new(x, mesh_height(x, z), z);
        let tone = draw(8) as f32;
        let leaf = &leaves[(draw(10) * leaves.len() as f64) as usize];
        if draw(9) < 0.13 {
            stick(
                mesh,
                at,
                yaw,
                0.14 + 0.31 * draw(10),
                0.005 + 0.009 * draw(11),
                tone * 0.24,
            );
        } else if leaf.params.section_roundness < 0.5 {
            leaf.lay(mesh, at, yaw, 0.86 + 0.62 * draw(11), 0.16 + 0.81 * tone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::presets::Preset;
    #[test]
    fn litter_has_thickness_and_thins_out_on_the_bank() {
        let blade = Preset::EuropeanBeech.parameters().element;
        let parts = bed([29., 54.], &dried(blade).unwrap()).unwrap();
        let mut rings = [0; 3];
        for v in &parts.vertices {
            let [x, y, z] = v.pos.map(f64::from);
            assert!(y.is_finite() && v.normal.iter().all(|n| n.is_finite()));
            assert!(water(x, z) < 0.46);
            let distance = (x - 29.).hypot(z - 54.);
            assert!(distance < 9.5);
            if distance < 9. {
                rings[(distance / 3.) as usize] += 1;
            }
        }
        assert!(rings[0] > 1000 && rings[0] * 5 > rings[2] * 2);
        assert!(parts
            .indices
            .iter()
            .all(|&i| (i as usize) < parts.vertices.len()));
        let leaf = &dried(blade).unwrap()[4];
        assert!(leaf
            .points
            .chunks_exact(2)
            .all(|pair| (pair[0].y - pair[1].y) > 0.0008));
        assert!(leaf.points.iter().any(|p| p.y > 0.003));
    }

    #[test]
    fn bank_drift_reaches_the_bend_with_sunk_pebbles_and_raised_edges() {
        let leaves = dried(Preset::EuropeanBeech.parameters().element).unwrap();
        let mut mesh = GrowthMesh::default();
        let mut data = UndergrowthData::default();
        drift([29.12, 54.], &leaves, &mut mesh, &mut data);
        data.validate().unwrap();
        let bend = |z: f32| (34.0..44.0).contains(&z);
        assert!(data.stones.iter().any(|s| bend(s.pos_scale[2])));
        for s in &data.stones {
            let [x, y, z, size] = s.pos_scale.map(f64::from);
            assert!(y < mesh_height(x, z) - 0.25 * size);
            assert!((0.35..=0.5).contains(&water(x, z)));
        }
        let mut raised = [0; 2];
        for v in &mesh.vertices {
            let [x, y, z] = v.pos.map(f64::from);
            if bend(v.pos[2]) && y - mesh_height(x, z) > 0.01 {
                raised[usize::from(v.height_frac > 0.24)] += 1;
            }
        }
        assert!(raised.iter().all(|&n| n > 100));
    }
}
