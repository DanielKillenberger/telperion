//! A uniform, leaf-area conserving spheroid for a neighbouring summer crown.
use super::{arena::Arena, light::CELL, rng::V3};
use crate::math::Transcendental;

/// Local, pre-render growth coordinates (metres, Z up). A grower point
/// [x, y, z] draws at [x, z, -y] before placement and ornamental effects.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct CrownSummary {
    /// Leaf-area weighted centre of the live shoots.
    pub center: [f64; 3],
    pub radius: f64,
    pub half_height: f64,
    /// One-sided leaf area in square metres.
    pub leaf_area: f64,
    pub extinction_k: f64,
}

impl CrownSummary {
    pub(super) fn measure(arena: &Arena, extinction_k: f64) -> Self {
        // Match the second moments of the current leaf carriers. The light
        // sweep's deposits still describe last summer, before this year's flush.
        let mut center = [0.; 3];
        let mut moment = [0.; 3];
        let mut leaf_area = 0.;
        for (i, segment) in arena.segs.iter().enumerate() {
            if !segment.alive() {
                continue;
            }
            let area = arena.seg_leaf_area(i);
            let p = segment.midpoint_v3();
            for a in 0..3 {
                center[a] += area * p[a];
                moment[a] += area * p[a] * p[a];
            }
            leaf_area += area;
        }
        if leaf_area == 0. {
            return Self::default();
        }
        // A solid ellipsoid has variance r²/5 on each axis. Include the
        // variance of a cell-wide uniform footprint even for a single shoot.
        for a in 0..3 {
            center[a] /= leaf_area;
            moment[a] =
                5. * ((moment[a] / leaf_area - center[a] * center[a]).max(0.) + CELL * CELL / 12.);
        }
        Self {
            center,
            radius: ((moment[0] + moment[1]) * 0.5).sqrt(),
            half_height: moment[2].sqrt(),
            leaf_area,
            extinction_k,
        }
    }
}

/// A neighbour transformed into the receiving tree's growth coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct ExternalCanopy(CrownSummary);

impl ExternalCanopy {
    /// Both roots are world [x, y, z] in metres, Y up. Both yaws are in
    /// radians, positive turning world +X towards -Z (forest_rotate_y).
    pub fn from_world(
        self_pos: [f64; 3],
        self_yaw: f64,
        neighbor_pos: [f64; 3],
        neighbor_yaw: f64,
        mut summary: CrownSummary,
    ) -> Self {
        let rotate = |x: f64, y: f64, yaw: f64| {
            let (s, c) = (yaw.sin_fixed(), yaw.cos_fixed());
            (x * c - y * s, x * s + y * c)
        };
        let (dx, dy) = rotate(
            neighbor_pos[0] - self_pos[0],
            self_pos[2] - neighbor_pos[2],
            -self_yaw,
        );
        let [x, y, z] = summary.center;
        let (cx, cy) = rotate(x, y, neighbor_yaw - self_yaw);
        summary.center = [dx + cx, dy + cy, z + (neighbor_pos[1] - self_pos[1])];
        Self(summary)
    }

    pub(super) fn validate(&self) -> crate::Result<()> {
        let c = self.0;
        if !c.center.iter().all(|v| v.is_finite())
            || [c.radius, c.half_height, c.leaf_area, c.extinction_k]
                .iter()
                .any(|v| !v.is_finite() || *v < 0.)
            || (c.leaf_area > 0. && (c.radius == 0. || c.half_height == 0.))
        {
            return Err(crate::Error::InvalidInput("external canopy"));
        }
        Ok(())
    }

    /// Horizontal bias toward open sky. Unlike a local light derivative,
    /// the neighbour's angular extent still matters in uniform shade.
    pub(super) fn gap(&self, tip: V3) -> V3 {
        let c = self.0;
        let dx = tip[0] - c.center[0];
        let dy = tip[1] - c.center[1];
        let dz = tip[2] - c.center[2];
        let area = c.extinction_k * c.leaf_area;
        let distance = (dx * dx + dy * dy + dz * dz + CELL * CELL).sqrt();
        let cover = area / (area + std::f64::consts::PI * distance * distance);
        let above = 0.5 * (1.0 - dz / distance);
        let weight = cover * above / distance;
        [dx * weight, dy * weight, 0.0]
    }

    /// For a horizontal lattice slice, clip work to the projection of the
    /// spheroid along the sky ray. No distance cutoff or shared world grid.
    pub(super) fn add_depth(&self, depth: &mut [f32], nx: usize, cell: f64, origin: V3, ray: V3) {
        let c = self.0;
        let dz = c.center[2] - origin[2];
        if dz <= -c.half_height || c.leaf_area == 0. || c.extinction_k == 0. {
            return;
        }
        let span = |axis: usize, n: usize| {
            let slope = ray[axis] / ray[2];
            let center = c.center[axis] - origin[axis] - dz * slope;
            let extent = c.radius + c.half_height * slope.abs();
            let lo = ((center - extent) / cell).ceil() as usize;
            let hi = (((center + extent) / cell).floor() + 1.) as usize;
            lo..hi.min(n)
        };
        let xs = span(0, nx);
        if xs.is_empty() {
            return;
        }
        let ys = span(1, depth.len() / nx);
        if ys.is_empty() {
            return;
        }

        // Scale the Z axis to turn the spheroid into a sphere. Solve
        // |delta - t * direction|² = radius², retaining only t >= 0.
        let r2 = c.radius * c.radius;
        let scale = c.radius / c.half_height;
        let z = dz * scale;
        let vz = ray[2] * scale;
        let inv_a = 1. / (ray[0] * ray[0] + ray[1] * ray[1] + vz * vz);
        let attenuation =
            c.extinction_k * c.leaf_area / (4. * std::f64::consts::PI / 3. * r2 * c.half_height);
        for j in ys {
            let y = c.center[1] - origin[1] - j as f64 * cell;
            let b = y * ray[1] + z * vz;
            let d = y * y + z * z - r2;
            for i in xs.clone() {
                let x = c.center[0] - origin[0] - i as f64 * cell;
                let mid = (x * ray[0] + b) * inv_a;
                let chord2 = mid * mid - (x * x + d) * inv_a;
                if chord2 > 0. {
                    let half = chord2.sqrt();
                    let path = (mid + half).max(0.) - (mid - half).max(0.);
                    depth[j * nx + i] += (attenuation * path) as f32;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn competition_world_frame_preserves_handedness_and_terrain_height() {
        let crown = CrownSummary {
            center: [2., 3., 5.],
            radius: 1.,
            half_height: 1.,
            leaf_area: 2.,
            extinction_k: 0.5,
        };
        let turn = std::f64::consts::FRAC_PI_2;
        // Neighbour offset in world is [4, 6, 8]. Its crown offset
        // [2, 5, -3] rotates to [-3, 5, -2], leaving [1, 11, 6].
        for (yaw, expected) in [(0., [1., -6., 11.]), (turn, [-6., -1., 11.])] {
            let local = ExternalCanopy::from_world([1., 2., 3.], yaw, [5., 8., 11.], turn, crown);
            for (a, b) in local.0.center.into_iter().zip(expected) {
                assert!((a - b).abs() < 1e-10);
            }
        }
        let wire = bincode::serialize(&crown).unwrap();
        assert!(wire.len() <= 256);
        assert_eq!(bincode::deserialize::<CrownSummary>(&wire).unwrap(), crown);
    }
}
