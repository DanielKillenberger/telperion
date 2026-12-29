//! Woodland plants share the meadow draw's vertex format and budget.
use super::{add, cross, jitter, normalize, GrowthMesh, TAU};

/// A ribbon with a point at its end. Each row gives radius, height, full
/// width and rise along the plant. Twist its edges about the tangent.
fn ribbon(mesh: &mut GrowthMesh, yaw: f32, twist: f32, hint: f32, rows: &[[f32; 4]]) {
    let (z, x) = yaw.sin_cos();
    let side = [-z, 0., x];
    let start = mesh.vertices.len() as u32;
    for (i, &[r, y, width, t]) in rows.iter().enumerate() {
        let a = rows[i.saturating_sub(1)];
        let b = rows[(i + 1).min(rows.len() - 1)];
        let tangent = [x * (b[0] - a[0]), b[1] - a[1], z * (b[0] - a[0])];
        let across = normalize(add(side, normalize(cross(side, tangent)), twist * t));
        let normal = normalize(cross(across, tangent));
        let centre = [x * r, y, z * r];
        let k = start + 2 * i as u32;
        if i + 1 == rows.len() {
            mesh.push(centre, t, normal, hint);
            mesh.indices.extend([k - 2, k - 1, k]);
        } else {
            // Opposing edge normals give the lamina a shallow fold.
            for sign in [-1., 1.] {
                mesh.push(
                    add(centre, across, sign * width * 0.5),
                    t,
                    add(normal, across, sign * 0.38),
                    hint,
                );
            }
            if i > 0 {
                mesh.indices.extend([k - 2, k - 1, k, k - 1, k + 1, k]);
            }
        }
    }
}

/// The outer blades have longer, nodding tips. The last upright culm
/// has a negative hint so the shader can bring it up as the tuft ripens.
pub(crate) fn woodland_tuft() -> GrowthMesh {
    let mut mesh = GrowthMesh::default();
    for i in 0..4 {
        let spread = (i as f32 + 0.5 * jitter(i, 71)) / 4.;
        let h = 0.45 - 0.19 * spread + 0.09 * jitter(i, 72);
        let r = 0.066 + 0.33 * spread;
        let w = 0.013 + 0.008 * jitter(i, 73);
        ribbon(
            &mut mesh,
            2.4 * i as f32,
            2.8 * (jitter(i, 74) - 0.5),
            0.68 + 0.37 * spread,
            &[
                [0.017, -0.05, w, 0.],
                [0.18 * r, h * 0.57, w, 0.36],
                [0.53 * r, h * 0.91, w * 0.78, 0.72],
                [r, h * (1. - 0.71 * spread * spread), 0., 1.],
            ],
        );
    }
    ribbon(
        &mut mesh,
        1.1,
        0.48,
        -1.,
        &[
            [0., -0.05, 0.004, 0.],
            [0.029, 0.545, 0.003, 0.83],
            [0.043, 0.59, 0.018, 0.91],
            [0.07, 0.645, 0., 1.],
        ],
    );
    mesh
}

/// Signed centre-to-edge offsets for the woodland tuft. Ribbon rows
/// have two vertices at equal rise except for the single pointed tip.
pub(crate) fn woodland_edges(mesh: &GrowthMesh) -> Vec<[f32; 3]> {
    let mut edges = Vec::with_capacity(mesh.vertices.len());
    for row in mesh
        .vertices
        .chunk_by(|a, b| a.height_frac == b.height_frac)
    {
        match row {
            [left, right] => {
                let offset = add(left.pos, right.pos, -1.).map(|v| v * 0.5);
                edges.extend([offset, offset.map(|v| -v)]);
            }
            [_] => edges.push([0.; 3]),
            _ => unreachable!("woodland ribbon row"),
        }
    }
    edges
}

/// A rosette with narrow petioles and broad blades arching back to earth.
pub(crate) fn woodland_herb() -> GrowthMesh {
    let mut mesh = GrowthMesh::default();
    for i in 0..6 {
        let length = 0.12 + 0.15 * jitter(i, 82);
        let h = 0.34 - 0.82 * length;
        let w = 0.057 + 0.046 * jitter(i, 83);
        ribbon(
            &mut mesh,
            i as f32 * TAU * 0.382,
            jitter(i, 84) - 0.5,
            0.65 + 0.48 * jitter(i, 85),
            &[
                [0., -0.04, 0.006, 0.],
                [0.32 * length, h * 0.74, 0.006, 0.36],
                [0.51 * length, h, w * 0.89, 0.57],
                [0.78 * length, h * 1.02, w, 0.8],
                [length, h * 0.79, 0., 1.],
            ],
        );
    }
    mesh
}
