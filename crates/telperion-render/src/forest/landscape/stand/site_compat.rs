//! Temporary site queries for the pre-sculpted valley.
use super::super::{
    ground::{creek_x, fbm, smoothstep, terrain_height, trail_distance, BED_HALF_WIDTH},
    EXTENT_M, RESOLUTION,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Site {
    pub height: f64,
    pub normal: [f64; 3],
    pub slope: f64,
    pub moisture: f64,
    pub meadow: f64,
    pub rock: f64,
    pub exposure: f64,
}

pub(super) fn site(x: f64, z: f64) -> Site {
    let e = 0.6;
    let gx = (terrain_height(x + e, z) - terrain_height(x - e, z)) / (2.0 * e);
    let gz = (terrain_height(x, z + e) - terrain_height(x, z - e)) / (2.0 * e);
    let ny = (1.0 + gx * gx + gz * gz).sqrt().recip();
    let slope = 1.0 - ny;
    let height = terrain_height(x, z);
    let d = (x - creek_x(z)).abs();
    let exposure = smoothstep(6.0, 35.0, height);
    let moisture = (0.4 + 0.6 * (1.0 - smoothstep(5.0, 36.0, d)) - 0.3 * exposure + 0.3 * gz * ny)
        .clamp(0.0, 1.0);
    let drift = 0.6 + 0.8 * fbm(x / 30.0, z / 30.0, 2, 61);
    let meadow =
        ((1.0 - smoothstep(14.0, 60.0, d)) * drift * (1.0 - smoothstep(0.12, 0.35, slope)))
            .clamp(0.0, 1.0);
    let rock = smoothstep(30.0, 80.0, d) * smoothstep(0.62, 0.8, fbm(x / 22.0, z / 22.0, 2, 97));
    Site {
        height,
        normal: [-gx * ny, ny, -gz * ny],
        slope,
        moisture,
        meadow,
        rock,
        exposure,
    }
}

pub(super) fn mesh_height(x: f64, z: f64) -> f64 {
    let step = EXTENT_M / (RESOLUTION - 1) as f64;
    let coords = |v: f64| {
        let q = (v + EXTENT_M / 2.0) / step;
        (q.floor() * step - EXTENT_M / 2.0, q - q.floor())
    };
    let (x0, u) = coords(x);
    let (z0, v) = coords(z);
    let b = terrain_height(x0 + step, z0);
    let c = terrain_height(x0, z0 + step);
    if u + v <= 1.0 {
        (1.0 - u - v) * terrain_height(x0, z0) + u * b + v * c
    } else {
        (u + v - 1.0) * terrain_height(x0 + step, z0 + step) + (1.0 - v) * b + (1.0 - u) * c
    }
}

pub(super) fn shore_clearance(x: f64, z: f64) -> f64 {
    (x - creek_x(z)).abs() - (BED_HALF_WIDTH + 0.6)
}

pub(super) fn trail_clearance(x: f64, z: f64) -> f64 {
    trail_distance(x, z) - 1.8 + 4.8 * smoothstep(205.0, 250.0, z.abs())
}
