//! 0.5 m Beer-Lambert 9-direction sky light lattice based on `telperion-space/src/light.rs`,
//! cell-centered in `(x, y)` (`+0.5` cells) so a stem rooted at `(0, 0, z)` sits at a voxel
//! interior rather than a singular grid vertex (intentional departure from origin-anchored prod).

use super::rng::V3;
use super::wood::Wood;
use super::{ExternalCanopy, Occluder};
use crate::math::Transcendental;
use std::sync::Arc;

pub const CELL: f64 = 0.5;
const INV_CELL_VOL: f32 = 8.0; // 1 / 0.5^3

/// Fast inline `exp(-d)` for `d >= 0.0` accurate to `< 2e-7` (full f32 precision),
/// avoiding software `libm::expf` calls inside the 9-ray Wasm light sweep (`fn-385.3`).
#[inline(always)]
#[allow(clippy::approx_constant)]
fn fast_exp_neg(d: f32) -> f32 {
    if d == 0.0 {
        return 1.0;
    }
    if d > 87.0 {
        return 0.0;
    }
    let x = -d * std::f32::consts::LOG2_E;
    let n = (x - 0.5) as i32;
    let f = x - n as f32;
    let p = 1.0
        + f * (0.693_147_2
            + f * (0.240_226_5
                + f * (0.055_504_11
                    + f * (0.009_618_129 + f * (0.001_333_355_8 + f * 0.000_154_035_3)))));
    p * f32::from_bits(((n + 127) as u32) << 23)
}

/// Reusable scratch buffers across annual light-field sweeps (`fn-385.3`).
#[derive(Clone, Default)]
pub struct LightScratch {
    pub(super) density: Vec<f32>,
    above_depth: Vec<f32>,
    depth: Vec<f32>,
    external: Vec<f32>,
}

/// Standard overcast sky directions (zenith + 60 deg ring + 30 deg ring, 9 rays summing to 1).
pub(super) fn sky_directions() -> [(V3, f64); 9] {
    sky_directions_tilted(0.0, 0.0)
}

/// Overcast sky directions with optional zero-sum microsite directional weight modulation
/// (`1 + a_site * cos(az_ray - phi_site)` on non-zenith rings, renormalized so total weight == 1.0).
/// Strictly bit-identical to `sky_directions()` when `a_site == 0.0`.
pub(super) fn sky_directions_tilted(phi_site: f64, a_site: f64) -> [(V3, f64); 9] {
    let std_cum = |deg: f64| -> f64 {
        let s = deg.to_radians().sin_fixed();
        (s * s * 0.5 + (2.0 / 3.0) * s * s * s) / (7.0 / 6.0)
    };
    let b0 = std_cum(90.0) - std_cum(75.0);
    let b1 = (std_cum(75.0) - std_cum(45.0)) * 0.25;
    let b2 = (std_cum(45.0) - std_cum(0.0)) * 0.25;

    let mut dirs = [([0.0, 0.0, 1.0], b0); 9];
    let rings = [(60.0_f64, 0.0_f64, b1), (30.0_f64, 45.0_f64, b2)];
    let mut idx = 1;
    let mut sum = b0;
    for (elev_deg, turn_deg, share) in rings {
        let e = elev_deg.to_radians();
        for k in 0..4 {
            let a = (turn_deg + 90.0 * f64::from(k)).to_radians();
            let weight = if a_site != 0.0 {
                share * (1.0 + a_site * (a - phi_site).cos_fixed())
            } else {
                share
            };
            dirs[idx] = (
                [
                    e.cos_fixed() * a.cos_fixed(),
                    e.cos_fixed() * a.sin_fixed(),
                    e.sin_fixed(),
                ],
                weight,
            );
            sum += weight;
            idx += 1;
        }
    }
    if a_site != 0.0 && sum > 0.0 {
        let inv = 1.0 / sum;
        for (_, w) in &mut dirs {
            *w *= inv;
        }
    }
    dirs
}

/// Higher-angular-resolution CIE overcast sky directions (1 zenith + 6 at 58 deg +
/// 6 staggered at 24 deg, 13 rays summing to 1) for mature volumetric `sky_visibility`.
pub(super) fn sky_directions_13() -> [(V3, f64); 13] {
    let std_cum = |deg: f64| -> f64 {
        let s = deg.to_radians().sin_fixed();
        (s * s * 0.5 + (2.0 / 3.0) * s * s * s) / (7.0 / 6.0)
    };
    let b0 = std_cum(90.0) - std_cum(75.0);
    let b1 = (std_cum(75.0) - std_cum(42.0)) / 6.0;
    let b2 = (std_cum(42.0) - std_cum(0.0)) / 6.0;

    let mut dirs = [([0.0, 0.0, 1.0], b0); 13];
    let rings = [(58.0_f64, 0.0_f64, b1), (24.0_f64, 30.0_f64, b2)];
    let mut idx = 1;
    for (elev_deg, turn_deg, share) in rings {
        let e = elev_deg.to_radians();
        for k in 0..6 {
            let a = (turn_deg + 60.0 * f64::from(k)).to_radians();
            dirs[idx] = (
                [
                    e.cos_fixed() * a.cos_fixed(),
                    e.cos_fixed() * a.sin_fixed(),
                    e.sin_fixed(),
                ],
                share,
            );
            idx += 1;
        }
    }
    dirs
}

/// Quantize a sky-visibility fraction in `[0, 1]` to `0..=255`.
#[inline]
pub fn quantize_sky_visibility(v: f64) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

#[derive(Debug, Clone, PartialEq)]
pub struct LightField {
    pub(super) low: [i32; 3],
    pub(super) size: [usize; 3],
    pub(super) light: Vec<f32>,
    pub(super) density: Vec<f32>,
    pub node_count: usize,
    pub(super) external: Vec<ExternalCanopy>,
    pub(super) occluders: Arc<[Occluder]>,
    pub(super) wood: Option<Wood>,
    pub(super) rays13: bool,
}

impl LightField {
    /// Deposit leaf areas `(pos, area_m2)` trilinearly onto 0.5 m lattice and sweep 9 sky rays.
    pub fn build(deposits: &[(V3, f64)], extinction_k: f64) -> Self {
        let mut scratch = LightScratch::default();
        Self::build_with_scratch(deposits, extinction_k, &mut scratch)
    }

    /// Deposit leaf areas and sweep 9 sky rays reusing `scratch` buffers across years.
    pub fn build_with_scratch(
        deposits: &[(V3, f64)],
        extinction_k: f64,
        scratch: &mut LightScratch,
    ) -> Self {
        Self::try_build_with_scratch(deposits, extinction_k, scratch)
            .expect("native light field allocation")
    }

    /// Fallible light-field build returning `Error::Memory` on OOM instead of aborting.
    pub fn try_build_with_scratch(
        deposits: &[(V3, f64)],
        extinction_k: f64,
        scratch: &mut LightScratch,
    ) -> crate::Result<Self> {
        Self::try_build_with_neighbors(deposits, extinction_k, scratch, &[], &Arc::default())
    }

    /// Neighboring tree crowns that shade this light field.
    pub(super) fn external(&self) -> &[ExternalCanopy] {
        &self.external
    }

    /// Solid environment obstacles that shade this light field.
    pub(super) fn occluders(&self) -> &Arc<[Occluder]> {
        &self.occluders
    }

    /// The sweep under the neighbours' crowns and the solid obstacles, whose
    /// depth is added on every sky ray. The caller has checked the occluders.
    pub(super) fn try_build_with_neighbors(
        deposits: &[(V3, f64)],
        extinction_k: f64,
        scratch: &mut LightScratch,
        external: &[ExternalCanopy],
        occluders: &Arc<[Occluder]>,
    ) -> crate::Result<Self> {
        let dirs = sky_directions();
        Self::try_build_with_neighbors_and_sky(
            deposits,
            extinction_k,
            scratch,
            external,
            occluders,
            None,
            &dirs,
        )
    }

    /// The sweep with custom zero-sum sky ray weights (microsite directional sky bias)
    /// under neighbours' crowns, solid obstacles and the wood the tree grew up in.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn try_build_with_neighbors_and_sky(
        deposits: &[(V3, f64)],
        extinction_k: f64,
        scratch: &mut LightScratch,
        external: &[ExternalCanopy],
        occluders: &Arc<[Occluder]>,
        wood: Option<Wood>,
        dirs: &[(V3, f64); 9],
    ) -> crate::Result<Self> {
        Self::try_build_inner(
            deposits,
            extinction_k,
            scratch,
            external,
            occluders,
            wood,
            dirs,
            false,
            false,
        )
    }

    /// Conversion-time volumetric `sky_visibility` sweep extending down to ground (`z = 0`)
    /// with 1-cell horizontal padding so trunks and sheltered interior boughs beneath raised
    /// crowns receive full overhead canopy, neighbor, and occluder attenuation.
    pub(super) fn try_build_sky_visibility(
        deposits: &[(V3, f64)],
        extinction_k: f64,
        scratch: &mut LightScratch,
        external: &[ExternalCanopy],
        occluders: &Arc<[Occluder]>,
        use_13_rays: bool,
    ) -> crate::Result<Self> {
        if use_13_rays {
            let dirs = sky_directions_13();
            Self::try_build_inner(
                deposits,
                extinction_k,
                scratch,
                external,
                occluders,
                None,
                &dirs,
                true,
                true,
            )
        } else {
            let dirs = sky_directions();
            Self::try_build_inner(
                deposits,
                extinction_k,
                scratch,
                external,
                occluders,
                None,
                &dirs,
                true,
                false,
            )
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn try_build_inner(
        deposits: &[(V3, f64)],
        extinction_k: f64,
        scratch: &mut LightScratch,
        external: &[ExternalCanopy],
        occluders: &Arc<[Occluder]>,
        wood: Option<Wood>,
        dirs: &[(V3, f64)],
        ground_reach: bool,
        rays13: bool,
    ) -> crate::Result<Self> {
        let open_sky = external.is_empty() && occluders.is_empty() && wood.is_none();
        for crown in external {
            crown.validate()?;
        }
        let mut canopies = Vec::new();
        canopies
            .try_reserve_exact(external.len())
            .map_err(|_| crate::Error::Memory {
                store: "external canopies",
                needed: std::mem::size_of_val(external) as u64,
            })?;
        canopies.extend_from_slice(external);

        let mut low = [i32::MAX; 3];
        let mut high = [i32::MIN; 3];
        for &(p, area) in deposits {
            if area <= 0.0 {
                continue;
            }
            for a in 0..3 {
                let shift = if a < 2 { 0.5 } else { 0.0 };
                let n = (p[a] / CELL + shift).floor() as i32;
                low[a] = low[a].min(n);
                high[a] = high[a].max(n + 1);
            }
        }
        if low[0] > high[0] || (extinction_k <= 0.0 && open_sky) {
            return Ok(Self {
                low: [0; 3],
                // With no deposits, evaluate the external sky at every query.
                size: [usize::from(open_sky); 3],
                light: vec![1.0],
                density: vec![0.0],
                external: canopies,
                occluders: Arc::clone(occluders),
                wood,
                node_count: 1,
                rays13,
            });
        }
        if ground_reach {
            low[0] = low[0].saturating_sub(1);
            high[0] = high[0].saturating_add(1);
            low[1] = low[1].saturating_sub(1);
            high[1] = high[1].saturating_add(1);
        }
        // Down to the ground: what hangs below the lowest leaf still stands in
        // the shade of the crown.
        low[2] = low[2].min(0);

        let size = [
            (high[0] - low[0] + 1) as usize,
            (high[1] - low[1] + 1) as usize,
            (high[2] - low[2] + 1) as usize,
        ];
        let [nx, ny, nz] = size;
        let nodes =
            nx.checked_mul(ny)
                .and_then(|v| v.checked_mul(nz))
                .ok_or(crate::Error::Memory {
                    store: "light field",
                    needed: u64::MAX,
                })?;
        let refused = |_| crate::Error::Memory {
            store: "light field",
            needed: (nodes as u64).saturating_mul(12),
        };
        scratch.density.clear();
        scratch.density.try_reserve_exact(nodes).map_err(refused)?;
        scratch.density.resize(nodes, 0.0f32);
        let density = &mut scratch.density;

        for &(p, area) in deposits {
            if area <= 0.0 {
                continue;
            }
            let sx = p[0] / CELL + 0.5;
            let sy = p[1] / CELL + 0.5;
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

        let layer = nx * ny;
        let mut light = Vec::new();
        light.try_reserve_exact(nodes).map_err(refused)?;
        light.resize(nodes, 0.0f32);
        scratch.above_depth.clear();
        scratch
            .above_depth
            .try_reserve_exact(layer)
            .map_err(refused)?;
        scratch.above_depth.resize(layer, 0.0f32);
        scratch.depth.clear();
        scratch.depth.try_reserve_exact(layer).map_err(refused)?;
        scratch.depth.resize(layer, 0.0f32);
        let mut above_depth = &mut scratch.above_depth[..layer];
        let mut depth = &mut scratch.depth[..layer];

        let shade = &mut scratch.external;
        shade.clear();
        if !open_sky {
            shade.try_reserve_exact(layer).map_err(refused)?;
            shade.resize(layer, 0.);
        }
        for &(toward, share) in dirs {
            if share <= 0.0 {
                continue;
            }
            above_depth.fill(0.0);
            let ox = (toward[0] / toward[2]) as f32;
            let oy = (toward[1] / toward[2]) as f32;
            let half_k_path = (0.5 * extinction_k * (CELL / toward[2])) as f32;
            let share_f32 = share as f32;
            let is_zenith = ox == 0.0 && oy == 0.0;

            let dx_i = ox.floor() as i32;
            let dy_i = oy.floor() as i32;
            let tx = ox - dx_i as f32;
            let ty = oy - dy_i as f32;
            let w00 = (1.0 - tx) * (1.0 - ty);
            let w10 = tx * (1.0 - ty);
            let w01 = (1.0 - tx) * ty;
            let w11 = tx * ty;
            let i_lo = (-dx_i).max(0) as usize;
            let i_hi = (nx as i32 - 1 - dx_i).clamp(0, nx as i32) as usize;
            let j_lo = (-dy_i).max(0) as usize;
            let j_hi = (ny as i32 - 1 - dy_i).clamp(0, ny as i32) as usize;

            for k in (0..nz).rev() {
                let k_off = k * layer;
                let here = &density[k_off..k_off + layer];
                let l_slice = &mut light[k_off..k_off + layer];
                // The local sweep propagates only self-depth. A neighbour's
                // or an obstacle's chord already covers the whole forward
                // ray, even beyond the top and sides of this grid, so add
                // it only at sampling.
                if !open_sky {
                    shade.fill(0.);
                    let origin = [
                        (low[0] as f64 - 0.5) * CELL,
                        (low[1] as f64 - 0.5) * CELL,
                        (low[2] as f64 + k as f64) * CELL,
                    ];
                    for crown in external {
                        crown.add_depth(shade, nx, origin, toward);
                    }
                    for solid in occluders.iter() {
                        solid.add_depth(shade, nx, origin, toward);
                    }
                    if let Some(wood) = wood {
                        wood.darken(shade, nx, origin, toward);
                    }
                }
                let flux = |idx: usize, d: f32| {
                    share_f32 * fast_exp_neg(if shade.is_empty() { d } else { d + shade[idx] })
                };
                if k + 1 == nz {
                    for idx in 0..layer {
                        let d = half_k_path * here[idx];
                        depth[idx] = d;
                        l_slice[idx] += flux(idx, d);
                    }
                    std::mem::swap(&mut above_depth, &mut depth);
                    continue;
                }

                let above_rho = &density[(k + 1) * layer..(k + 2) * layer];
                if is_zenith {
                    for idx in 0..layer {
                        let d = above_depth[idx] + half_k_path * (here[idx] + above_rho[idx]);
                        depth[idx] = d;
                        l_slice[idx] += flux(idx, d);
                    }
                } else {
                    for j in 0..ny {
                        let row = j * nx;
                        if j >= j_lo && j < j_hi && i_lo < i_hi {
                            let y0 = (j as i32 + dy_i) as usize;
                            let r0 = y0 * nx;
                            let r1 = (y0 + 1) * nx;
                            let yf = j as f32 + oy;
                            for i in 0..i_lo {
                                let xf = i as f32 + ox;
                                let d = bilinear(&above_depth, nx, ny, xf, yf)
                                    + half_k_path
                                        * (here[row + i] + bilinear(above_rho, nx, ny, xf, yf));
                                depth[row + i] = d;
                                l_slice[row + i] += flux(row + i, d);
                            }
                            for i in i_lo..i_hi {
                                let x0 = (i as i32 + dx_i) as usize;
                                let a00 = r0 + x0;
                                let a10 = a00 + 1;
                                let a01 = r1 + x0;
                                let a11 = a01 + 1;
                                let d0 = w00 * above_depth[a00]
                                    + w10 * above_depth[a10]
                                    + w01 * above_depth[a01]
                                    + w11 * above_depth[a11];
                                let rho0 = w00 * above_rho[a00]
                                    + w10 * above_rho[a10]
                                    + w01 * above_rho[a01]
                                    + w11 * above_rho[a11];
                                let d = d0 + half_k_path * (here[row + i] + rho0);
                                depth[row + i] = d;
                                l_slice[row + i] += flux(row + i, d);
                            }
                            for i in i_hi..nx {
                                let xf = i as f32 + ox;
                                let d = bilinear(&above_depth, nx, ny, xf, yf)
                                    + half_k_path
                                        * (here[row + i] + bilinear(above_rho, nx, ny, xf, yf));
                                depth[row + i] = d;
                                l_slice[row + i] += flux(row + i, d);
                            }
                        } else {
                            let yf = j as f32 + oy;
                            for i in 0..nx {
                                let xf = i as f32 + ox;
                                let d = bilinear(&above_depth, nx, ny, xf, yf)
                                    + half_k_path
                                        * (here[row + i] + bilinear(above_rho, nx, ny, xf, yf));
                                depth[row + i] = d;
                                l_slice[row + i] += flux(row + i, d);
                            }
                        }
                    }
                }
                std::mem::swap(&mut above_depth, &mut depth);
            }
        }

        let mut density_out = Vec::new();
        density_out.try_reserve_exact(nodes).map_err(refused)?;
        density_out.extend_from_slice(density);
        Ok(Self {
            low,
            size,
            light,
            density: density_out,
            node_count: nodes,
            external: canopies,
            occluders: Arc::clone(occluders),
            wood,
            rays13,
        })
    }

    #[inline]
    fn sample_field(&self, field: &[f32], outside: f64, p: V3) -> f64 {
        let [nx, ny, nz] = self.size;
        let sx = p[0] * (1.0 / CELL) + 0.5;
        let sy = p[1] * (1.0 / CELL) + 0.5;
        let sz = p[2] * (1.0 / CELL);
        let ix = sx.floor() as i32;
        let iy = sy.floor() as i32;
        let iz = sz.floor() as i32;
        let fx = sx - f64::from(ix);
        let fy = sy - f64::from(iy);
        let fz = sz - f64::from(iz);

        let kx0 = ix - self.low[0];
        let ky0 = iy - self.low[1];
        let kz0 = iz - self.low[2];
        // Interior fast path: all 8 trilinear corners are in-bounds (99%+ of crown samples).
        if kx0 >= 0
            && ky0 >= 0
            && kz0 >= 0
            && (kx0 as usize) + 1 < nx
            && (ky0 as usize) + 1 < ny
            && (kz0 as usize) + 1 < nz
        {
            let layer = nx * ny;
            let b000 = (kz0 as usize) * layer + (ky0 as usize) * nx + (kx0 as usize);
            let b010 = b000 + nx;
            let b100 = b000 + layer;
            let b110 = b100 + nx;
            let wx0 = 1.0 - fx;
            let wy0 = 1.0 - fy;
            let z0 = wy0 * (wx0 * f64::from(field[b000]) + fx * f64::from(field[b000 + 1]))
                + fy * (wx0 * f64::from(field[b010]) + fx * f64::from(field[b010 + 1]));
            let z1 = wy0 * (wx0 * f64::from(field[b100]) + fx * f64::from(field[b100 + 1]))
                + fy * (wx0 * f64::from(field[b110]) + fx * f64::from(field[b110 + 1]));
            return (1.0 - fz) * z0 + fz * z1;
        }

        let (outside, _) = self.sky_beyond(outside, p);
        self.sample_edge(field, outside, [kx0, ky0, kz0], [fx, fy, fz])
    }

    /// What the sky sends to `p` past everything that stands outside the
    /// tree: its light, and along X and Y the light one side lacks against
    /// the other. `outside` is the field's value in the open; only full
    /// light has a sky to cast.
    fn sky_beyond(&self, outside: f64, p: V3) -> (f64, [f64; 2]) {
        // A bud or gradient probe can reach beyond the focal leaf lattice.
        // There is no local density there, but the same neighbour sky remains.
        let open_sky = self.external.is_empty() && self.occluders.is_empty() && self.wood.is_none();
        let outside = if outside == 1. && !open_sky {
            static SKY9: std::sync::LazyLock<[(V3, f64); 9]> =
                std::sync::LazyLock::new(sky_directions);
            static SKY13: std::sync::LazyLock<[(V3, f64); 13]> =
                std::sync::LazyLock::new(sky_directions_13);
            let sky: &[(V3, f64)] = if self.rays13 { &*SKY13 } else { &*SKY9 };
            sky.iter()
                .map(|&(ray, share)| {
                    let mut depth = [0.];
                    for crown in &self.external {
                        crown.add_depth(&mut depth, 1, p, ray);
                    }
                    for solid in self.occluders.iter() {
                        solid.add_depth(&mut depth, 1, p, ray);
                    }
                    if let Some(wood) = self.wood {
                        wood.darken(&mut depth, 1, p, ray);
                    }
                    share * f64::from(fast_exp_neg(depth[0]))
                })
                .zip(sky.iter())
                .fold([0.0; 3], |sum, (lit, &(ray, share))| {
                    // What a ray lost leans the sum away from its side.
                    let lost = share - lit;
                    [sum[0] + lit, sum[1] - lost * ray[0], sum[2] - lost * ray[1]]
                })
        } else {
            [outside, 0.0, 0.0]
        };
        (outside[0], [outside[1], outside[2]])
    }

    /// The trilinear sample where a corner lies beyond the lattice and
    /// takes `outside`.
    fn sample_edge(
        &self,
        field: &[f32],
        outside: f64,
        [kx0, ky0, kz0]: [i32; 3],
        [fx, fy, fz]: [f64; 3],
    ) -> f64 {
        let [nx, ny, nz] = self.size;
        let wx = [1.0 - fx, fx];
        let wy = [1.0 - fy, fy];
        let wz = [1.0 - fz, fz];

        let mut sum = 0.0;
        for dz in 0..2 {
            let kz = kz0 + dz as i32;
            for dy in 0..2 {
                let ky = ky0 + dy as i32;
                for dx in 0..2 {
                    let kx = kx0 + dx as i32;
                    let val = if kx >= 0
                        && ky >= 0
                        && kz >= 0
                        && (kx as usize) < nx
                        && (ky as usize) < ny
                        && (kz as usize) < nz
                    {
                        f64::from(field[((kz as usize) * ny + (ky as usize)) * nx + (kx as usize)])
                    } else {
                        outside
                    };
                    sum += wx[dx] * wy[dy] * wz[dz] * val;
                }
            }
        }
        sum
    }

    /// Trilinear irradiance sample in [0, 1]; outside the lattice only neighbours
    /// and obstacles shade, and inside an opaque obstacle there is no light.
    pub fn sample(&self, p: V3) -> f64 {
        if self.occluders.iter().any(|solid| solid.blocks(p)) {
            return 0.0;
        }
        self.sample_field(&self.light, 1.0, p).clamp(0.0, 1.0)
    }

    pub fn canopy_gap(&self, p: V3) -> V3 {
        self.external
            .iter()
            .fold([0.0; 3], |sum, c| super::rng::add(sum, c.gap(p)))
    }

    /// The sky light one side of `p` lacks against the other, on the sweep's
    /// nine rays: each ray's loss to what stands outside the tree, summed
    /// along the ray's horizontal direction and divided by what one open
    /// half of the sky sends sideways. `[1, 0]` where everything towards -X
    /// is shut and +X is open; exactly zero under an open sky, however the
    /// tree's own leaves shade it, which the gradient reads instead.
    pub fn side_light(&self, p: V3) -> [f64; 2] {
        static HALF: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| {
            let sky = sky_directions();
            let lit = sky.iter().filter(|(ray, _)| ray[0] > 0.0);
            lit.map(|(ray, share)| share * ray[0]).sum()
        });
        let (_, side) = self.sky_beyond(1.0, p);
        [side[0] / *HALF, side[1] / *HALF]
    }

    /// The share of the sky that what stands outside the tree takes from its
    /// stem, `height` tall: the mean of five points along it. Exactly zero in
    /// the open.
    pub(super) fn taken_from_stem(&self, height: f64) -> f64 {
        const POINTS: u8 = 5;
        let taken = (0..POINTS).map(|n| {
            let z = height * (f64::from(n) + 0.5) / f64::from(POINTS);
            1.0 - self.sky_beyond(1.0, [0.0, 0.0, z]).0
        });
        (taken.sum::<f64>() / f64::from(POINTS)).clamp(0.0, 1.0)
    }

    /// Finite-difference 3D light gradient at `p` over +/- CELL.
    pub fn gradient(&self, p: V3) -> V3 {
        let gx = (self.sample([p[0] + CELL, p[1], p[2]]) - self.sample([p[0] - CELL, p[1], p[2]]))
            / (2.0 * CELL);
        let gy = (self.sample([p[0], p[1] + CELL, p[2]]) - self.sample([p[0], p[1] - CELL, p[2]]))
            / (2.0 * CELL);
        let gz = (self.sample([p[0], p[1], p[2] + CELL]) - self.sample([p[0], p[1], p[2] - CELL]))
            / (2.0 * CELL);
        [gx, gy, gz]
    }

    /// Local 3D crowding-avoidance vector (`-grad(density)` / `(1 + density)`) pointing
    /// away from occupied neighbouring foliage into open crown space.
    pub fn crowding_avoidance(&self, p: V3) -> V3 {
        let rho = self.sample_field(&self.density, 0.0, p);
        let denom = (2.0 * CELL) * (1.0 + rho);
        let gx = (self.sample_field(&self.density, 0.0, [p[0] - CELL, p[1], p[2]])
            - self.sample_field(&self.density, 0.0, [p[0] + CELL, p[1], p[2]]))
            / denom;
        let gy = (self.sample_field(&self.density, 0.0, [p[0], p[1] - CELL, p[2]])
            - self.sample_field(&self.density, 0.0, [p[0], p[1] + CELL, p[2]]))
            / denom;
        let gz = (self.sample_field(&self.density, 0.0, [p[0], p[1], p[2] - CELL])
            - self.sample_field(&self.density, 0.0, [p[0], p[1], p[2] + CELL]))
            / denom;
        [gx, gy, gz]
    }

    #[cfg(test)]
    pub fn raw_nodes(&self) -> &[f32] {
        &self.light
    }

    /// Test-only unoptimized `bilinear()` sweep reference pinning the hoisted fast sweep.
    #[cfg(test)]
    pub fn build_naive_reference(deposits: &[(V3, f64)], extinction_k: f64) -> Self {
        if deposits.is_empty() || extinction_k <= 0.0 {
            return Self {
                low: [0; 3],
                size: [1, 1, 1],
                light: vec![1.0],
                density: vec![0.0],
                external: Vec::new(),
                occluders: Arc::default(),
                wood: None,
                node_count: 1,
                rays13: false,
            };
        }
        let mut low = [i32::MAX; 3];
        let mut high = [i32::MIN; 3];
        for &(p, area) in deposits {
            if area <= 0.0 {
                continue;
            }
            for a in 0..3 {
                let n = (p[a] / CELL + if a < 2 { 0.5 } else { 0.0 }).floor() as i32;
                low[a] = low[a].min(n);
                high[a] = high[a].max(n + 1);
            }
        }
        if low[0] > high[0] {
            return Self {
                low: [0; 3],
                size: [1, 1, 1],
                light: vec![1.0],
                density: vec![0.0],
                external: Vec::new(),
                occluders: Arc::default(),
                wood: None,
                node_count: 1,
                rays13: false,
            };
        }
        low[2] = low[2].min(0);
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
            let (sx, sy, sz) = (p[0] / CELL + 0.5, p[1] / CELL + 0.5, p[2] / CELL);
            let (ix, iy, iz) = (sx.floor() as i32, sy.floor() as i32, sz.floor() as i32);
            let (fx, fy, fz) = (
                (sx - f64::from(ix)) as f32,
                (sy - f64::from(iy)) as f32,
                (sz - f64::from(iz)) as f32,
            );
            let base = ((iz - low[2]) as usize * ny + (iy - low[1]) as usize) * nx
                + (ix - low[0]) as usize;
            let a_rho = (area as f32) * INV_CELL_VOL;
            for (dz, wz) in [(0, 1.0 - fz), (1, fz)] {
                for (dy, wy) in [(0, 1.0 - fy), (1, fy)] {
                    let by = base + dz * nx * ny + dy * nx;
                    let wyz = wy * wz * a_rho;
                    density[by] += (1.0 - fx) * wyz;
                    density[by + 1] += fx * wyz;
                }
            }
        }
        let layer = nx * ny;
        let (mut light, mut above_depth, mut depth) = (
            vec![0.0f32; nodes],
            vec![0.0f32; layer],
            vec![0.0f32; layer],
        );
        for (toward, share) in sky_directions() {
            if share <= 0.0 {
                continue;
            }
            above_depth.fill(0.0);
            let (ox, oy) = (
                (toward[0] / toward[2]) as f32,
                (toward[1] / toward[2]) as f32,
            );
            let half_k_path = (0.5 * extinction_k * (CELL / toward[2])) as f32;
            let share_f32 = share as f32;
            for k in (0..nz).rev() {
                let k_off = k * layer;
                let here = &density[k_off..k_off + layer];
                for j in 0..ny {
                    for i in 0..nx {
                        let idx = j * nx + i;
                        let d = if k + 1 == nz {
                            half_k_path * here[idx]
                        } else {
                            let above_rho = &density[(k + 1) * layer..(k + 2) * layer];
                            let (xf, yf) = (i as f32 + ox, j as f32 + oy);
                            bilinear(&above_depth, nx, ny, xf, yf)
                                + half_k_path * (here[idx] + bilinear(above_rho, nx, ny, xf, yf))
                        };
                        depth[idx] = d;
                        light[k_off + idx] += share_f32 * (-d).exp();
                    }
                }
                std::mem::swap(&mut above_depth, &mut depth);
            }
        }
        Self {
            low,
            size,
            light,
            density,
            node_count: nodes,
            external: Vec::new(),
            occluders: Arc::default(),
            wood: None,
            rays13: false,
        }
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
