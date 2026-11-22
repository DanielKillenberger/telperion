//! 0.5 m Beer-Lambert 9-direction sky light lattice matching `telperion-space/src/light.rs`.

use crate::rng::V3;

pub const CELL: f64 = 0.5;
const INV_CELL_VOL: f32 = 8.0; // 1 / 0.5^3

/// Standard overcast sky directions (zenith + 60 deg ring + 30 deg ring, 9 rays summing to 1).
fn sky_directions() -> [(V3, f64); 9] {
    let std_cum = |deg: f64| -> f64 {
        let s = deg.to_radians().sin();
        (s * s * 0.5 + (2.0 / 3.0) * s * s * s) / (7.0 / 6.0)
    };
    let b0 = std_cum(90.0) - std_cum(75.0);
    let b1 = (std_cum(75.0) - std_cum(45.0)) * 0.25;
    let b2 = (std_cum(45.0) - std_cum(0.0)) * 0.25;

    let mut dirs = [([0.0, 0.0, 1.0], b0); 9];
    let rings = [(60.0_f64, 0.0_f64, b1), (30.0_f64, 45.0_f64, b2)];
    let mut idx = 1;
    for (elev_deg, turn_deg, share) in rings {
        let e = elev_deg.to_radians();
        for k in 0..4 {
            let a = (turn_deg + 90.0 * f64::from(k)).to_radians();
            dirs[idx] = ([e.cos() * a.cos(), e.cos() * a.sin(), e.sin()], share);
            idx += 1;
        }
    }
    dirs
}

pub struct LightField {
    low: [i32; 3],
    size: [usize; 3],
    light: Vec<f32>,
    pub node_count: usize,
}

impl LightField {
    /// Deposit leaf areas `(pos, area_m2)` trilinearly onto 0.5 m lattice and sweep 9 sky rays.
    pub fn build(deposits: &[(V3, f64)], extinction_k: f64) -> Self {
        if deposits.is_empty() || extinction_k <= 0.0 {
            return Self {
                low: [0; 3],
                size: [1, 1, 1],
                light: vec![1.0],
                node_count: 1,
            };
        }

        let mut low = [i32::MAX; 3];
        let mut high = [i32::MIN; 3];
        for &(p, area) in deposits {
            if area <= 0.0 {
                continue;
            }
            for a in 0..3 {
                let n = (p[a] / CELL).floor() as i32;
                low[a] = low[a].min(n);
                high[a] = high[a].max(n + 1);
            }
        }
        if low[0] > high[0] {
            return Self {
                low: [0; 3],
                size: [1, 1, 1],
                light: vec![1.0],
                node_count: 1,
            };
        }

        let size = [
            (high[0] - low[0] + 1) as usize,
            (high[1] - low[1] + 1) as usize,
            (high[2] - low[2] + 1) as usize,
        ];
        let [nx, ny, nz] = size;
        let nodes = nx * ny * nz;
        let mut density = vec![0.0f32; nodes];

        for &(p, area) in deposits {
            if area <= 0.0 {
                continue;
            }
            let sx = p[0] / CELL;
            let sy = p[1] / CELL;
            let sz = p[2] / CELL;
            let ix = sx.floor() as i32;
            let iy = sy.floor() as i32;
            let iz = sz.floor() as i32;
            let fx = (sx - f64::from(ix)) as f32;
            let fy = (sy - f64::from(iy)) as f32;
            let fz = (sz - f64::from(iz)) as f32;

            let base = ((iz - low[2]) as usize * ny + (iy - low[1]) as usize) * nx
                + (ix - low[0]) as usize;
            let a_rho = (area as f32) * INV_CELL_VOL;
            let wx = [1.0 - fx, fx];
            let wy = [1.0 - fy, fy];
            let wz = [1.0 - fz, fz];

            for dz in 0..2 {
                let bz = base + dz * nx * ny;
                for dy in 0..2 {
                    let by = bz + dy * nx;
                    let wyz = wy[dy] * wz[dz] * a_rho;
                    density[by] += wx[0] * wyz;
                    density[by + 1] += wx[1] * wyz;
                }
            }
        }

        let dirs = sky_directions();
        let layer = nx * ny;
        let mut light = vec![0.0f32; nodes];
        let mut above_depth = vec![0.0f32; layer];
        let mut depth = vec![0.0f32; layer];

        for (toward, share) in dirs {
            if share <= 0.0 {
                continue;
            }
            above_depth.fill(0.0);
            let ox = (toward[0] / toward[2]) as f32;
            let oy = (toward[1] / toward[2]) as f32;
            let half_k_path = (0.5 * extinction_k * (CELL / toward[2])) as f32;
            let share_f32 = share as f32;

            for k in (0..nz).rev() {
                let here = &density[k * layer..(k + 1) * layer];
                let has_above = k + 1 < nz;
                let above_rho = if has_above {
                    &density[(k + 1) * layer..(k + 2) * layer]
                } else {
                    &[]
                };

                for j in 0..ny {
                    let row = j * nx;
                    let y = j as f32 + oy;
                    for i in 0..nx {
                        let x = i as f32 + ox;
                        let (d0, rho0) = if has_above {
                            (
                                bilinear(&above_depth, nx, ny, x, y),
                                bilinear(above_rho, nx, ny, x, y),
                            )
                        } else {
                            (0.0, 0.0)
                        };
                        let d = d0 + half_k_path * (here[row + i] + rho0);
                        depth[row + i] = d;
                        light[k * layer + row + i] += share_f32 * (-d).exp();
                    }
                }
                std::mem::swap(&mut above_depth, &mut depth);
            }
        }

        Self {
            low,
            size,
            light,
            node_count: nodes,
        }
    }

    /// Trilinear irradiance sample in [0, 1]; outside the lattice returns 1.0 (unshaded sky).
    pub fn sample(&self, p: V3) -> f64 {
        let [nx, ny, nz] = self.size;
        let sx = p[0] / CELL;
        let sy = p[1] / CELL;
        let sz = p[2] / CELL;
        let ix = sx.floor() as i32;
        let iy = sy.floor() as i32;
        let iz = sz.floor() as i32;
        let fx = sx - f64::from(ix);
        let fy = sy - f64::from(iy);
        let fz = sz - f64::from(iz);

        let wx = [1.0 - fx, fx];
        let wy = [1.0 - fy, fy];
        let wz = [1.0 - fz, fz];

        let mut sum = 0.0;
        for dz in 0..2 {
            let kz = iz + dz as i32 - self.low[2];
            for dy in 0..2 {
                let ky = iy + dy as i32 - self.low[1];
                for dx in 0..2 {
                    let kx = ix + dx as i32 - self.low[0];
                    let val = if kx >= 0
                        && ky >= 0
                        && kz >= 0
                        && (kx as usize) < nx
                        && (ky as usize) < ny
                        && (kz as usize) < nz
                    {
                        f64::from(
                            self.light[((kz as usize) * ny + (ky as usize)) * nx + (kx as usize)],
                        )
                    } else {
                        1.0
                    };
                    sum += wx[dx] * wy[dy] * wz[dz] * val;
                }
            }
        }
        sum.clamp(0.0, 1.0)
    }

    /// Finite-difference 3D light gradient at `p` over +/- CELL.
    pub fn gradient(&self, p: V3) -> V3 {
        let gx = (self.sample([p[0] + CELL, p[1], p[2]])
            - self.sample([p[0] - CELL, p[1], p[2]]))
            / (2.0 * CELL);
        let gy = (self.sample([p[0], p[1] + CELL, p[2]])
            - self.sample([p[0], p[1] - CELL, p[2]]))
            / (2.0 * CELL);
        let gz = (self.sample([p[0], p[1], p[2] + CELL])
            - self.sample([p[0], p[1], p[2] - CELL]))
            / (2.0 * CELL);
        [gx, gy, gz]
    }
}

#[inline]
fn bilinear(layer: &[f32], nx: usize, ny: usize, x: f32, y: f32) -> f32 {
    let fx = x.floor();
    let fy = y.floor();
    let tx = x - fx;
    let ty = y - fy;
    let ix = fx as i32;
    let iy = fy as i32;
    let mut sum = 0.0f32;
    for (dx, wx) in [(0, 1.0 - tx), (1, tx)] {
        let xk = ix + dx;
        if xk < 0 || (xk as usize) >= nx {
            continue;
        }
        for (dy, wy) in [(0, 1.0 - ty), (1, ty)] {
            let yk = iy + dy;
            if yk < 0 || (yk as usize) >= ny {
                continue;
            }
            sum += wx * wy * layer[(yk as usize) * nx + (xk as usize)];
        }
    }
    sum
}
