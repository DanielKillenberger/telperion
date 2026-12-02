//! Generalized real-scale composite foliage spray builder (`--features stills`, `fn-381`).
//! Tiles needle-scale elements (`area < 5e-4 m^2`) into a flat 160-needle 3D conifer frond,
//! and groups broadleaf blades (`k = round(target_area / base_area)` in `1..=5`) at
//! `traits.phyllotaxis_rad` flattened by `twig_plagiotropy` so foliage renders at near-1x scale
//! inside the `<= 32,000` instance budget. Zero species branches.

#[cfg(feature = "stills")]
pub mod builder {
    use telperion_core::foliage::{Element, Level};
    use telperion_core::math::Vec3;

    use crate::traits::Traits;

    /// Compute one-sided optical area of a foliage element mesh.
    pub fn element_optical_area(element: &Element) -> f64 {
        let mut tri_area = 0.0_f64;
        for tri in element.indices.chunks_exact(3) {
            let (p0, p1, p2) = (
                element.positions[tri[0] as usize],
                element.positions[tri[1] as usize],
                element.positions[tri[2] as usize],
            );
            let (ax, ay, az) = (p1.x - p0.x, p1.y - p0.y, p1.z - p0.z);
            let (bx, by, bz) = (p2.x - p0.x, p2.y - p0.y, p2.z - p0.z);
            let (cx, cy, cz) = (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx);
            tri_area += 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
        }
        let round_div = 1.0 + (std::f64::consts::PI - 1.0) * element.section_roundness;
        (tri_area / round_div).max(1e-6)
    }

    fn append_transformed(
        base: &Element,
        src_indices: &[u32],
        origin: Vec3,
        dir: Vec3,
        roll_up: Vec3,
        sc: f64,
        positions: &mut Vec<Vec3>,
        indices: &mut Vec<u32>,
        coords: &mut Vec<f32>,
        has_coords: bool,
    ) {
        let dl = (dir.x * dir.x + dir.y * dir.y + dir.z * dir.z).sqrt().max(1e-9);
        let y = Vec3::new(dir.x / dl, dir.y / dl, dir.z / dl);
        let rx = y.y * roll_up.z - y.z * roll_up.y;
        let ry = y.z * roll_up.x - y.x * roll_up.z;
        let rz = y.x * roll_up.y - y.y * roll_up.x;
        let rl = (rx * rx + ry * ry + rz * rz).sqrt();
        let x = if rl > 1e-6 {
            Vec3::new(rx / rl, ry / rl, rz / rl)
        } else {
            let alt = Vec3::new(1.0, 0.0, 0.0);
            let ax = y.y * alt.z - y.z * alt.y;
            let ay = y.z * alt.x - y.x * alt.z;
            let az = y.x * alt.y - y.y * alt.x;
            let al = (ax * ax + ay * ay + az * az).sqrt().max(1e-9);
            Vec3::new(ax / al, ay / al, az / al)
        };
        let z = Vec3::new(
            x.y * y.z - x.z * y.y,
            x.z * y.x - x.x * y.z,
            x.x * y.y - x.y * y.x,
        );
        let v_off = positions.len() as u32;
        for p in &base.positions {
            let (px, py, pz) = (p.x * sc, p.y * sc, p.z * sc);
            positions.push(Vec3::new(
                origin.x + x.x * px + y.x * py + z.x * pz,
                origin.y + x.y * px + y.y * py + z.y * pz,
                origin.z + x.z * px + y.z * py + z.z * pz,
            ));
        }
        if has_coords {
            coords.extend_from_slice(&base.coords);
        }
        for &idx in src_indices {
            indices.push(v_off + idx);
        }
    }

    fn build_conifer_frond(base: &Element, density: f64) -> Element {
        let src_indices: &[u32] = if let Some(lvl) = base.levels.first() {
            let s = lvl.indices.start as usize;
            let e = lvl.indices.end as usize;
            if e <= base.level_indices.len() && s < e {
                &base.level_indices[s..e]
            } else {
                &base.indices
            }
        } else {
            &base.indices
        };
        let d_c = density.clamp(0.0, 1.0);
        let n_central = (4.0 + 12.0 * d_c).round() as usize;
        let n_lat_br = (6.0 * d_c).round() as usize;
        let n_lat_pairs = (4.0 + 14.0 * d_c).round() as usize;
        let n_base_v = base.positions.len();
        let has_coords = base.coords.len() == 2 * n_base_v;
        let est = 2 * n_central + 2 * n_lat_br * n_lat_pairs;
        let mut positions = Vec::with_capacity(n_base_v * est);
        let mut indices = Vec::with_capacity(src_indices.len() * est);
        let mut coords = Vec::with_capacity(if has_coords { 2 * n_base_v * est } else { 0 });
        let up = Vec3::new(0.0, 0.0, 1.0);

        // Central shoot axis (4..=16 herringbone pairs).
        for i in 0..n_central {
            let f = (i as f64) / ((n_central - 1).max(1) as f64);
            let y_pos = 0.01 + f * (0.12 + 0.15 * d_c);
            let sc = 1.05 - 0.30 * f;
            for &sgn in &[-1.0_f64, 1.0_f64] {
                let lift = if (i % 2) == 0 { 0.24 } else { -0.06 };
                append_transformed(
                    base,
                    src_indices,
                    Vec3::new(0.0, y_pos, 0.0),
                    Vec3::new(sgn * 0.64, 0.74, lift),
                    up,
                    sc,
                    &mut positions,
                    &mut indices,
                    &mut coords,
                    has_coords,
                );
            }
        }
        // Up to 6 alternating left/right lateral shoots (up to 18 pairs each -> 248 total at d=1).
        let branches = [
            (0.03, -1.0_f64, 0.16),
            (0.06, 1.0_f64, 0.15),
            (0.10, -1.0_f64, 0.13),
            (0.14, 1.0_f64, 0.12),
            (0.18, -1.0_f64, 0.10),
            (0.22, 1.0_f64, 0.08),
        ];
        for &(by, side, blen) in branches.iter().take(n_lat_br) {
            for j in 0..n_lat_pairs {
                let fj = (j as f64) / ((n_lat_pairs - 1).max(1) as f64);
                let dist = 0.008 + fj * blen;
                let orig = Vec3::new(side * dist * 0.72, by + dist * 0.69, 0.0);
                let sc = 1.00 - 0.25 * fj;
                for &ns in &[-1.0_f64, 1.0_f64] {
                    let lift = if (j % 2) == 0 { 0.20 } else { -0.04 };
                    append_transformed(
                        base,
                        src_indices,
                        orig,
                        Vec3::new(side * 0.48 + ns * 0.42, 0.72, lift),
                        up,
                        sc,
                        &mut positions,
                        &mut indices,
                        &mut coords,
                        has_coords,
                    );
                }
            }
        }
        let level_indices = indices.clone();
        let levels = vec![Level { indices: 0..indices.len() as u32, deviation: 0.0 }];
        Element {
            section_roundness: base.section_roundness,
            positions,
            indices,
            coords,
            anatomy: None,
            level_indices,
            levels,
            stalk: 0.0,
        }
    }

    /// Build a real-scale composite spray from `base` given target per-instance optical area.
    pub fn build_composite_spray(base: Element, target_area: f64, traits: &Traits) -> Element {
        if base.positions.is_empty() || traits.rosette_leaf_cap > 0.0 {
            return base;
        }
        let base_area = element_optical_area(&base);
        let ratio = target_area / base_area;
        if ratio > 7.5 {
            let density = ((ratio.ln() - 7.5_f64.ln()) / (120.0_f64.ln() - 7.5_f64.ln())).clamp(0.0, 1.0);
            return build_conifer_frond(&base, density);
        }
        let k = ratio.round().clamp(1.0, 5.0) as usize;
        if k <= 1 {
            return base;
        }
        let n_base_v = base.positions.len();
        let has_coords = base.coords.len() == 2 * n_base_v;
        let mut positions = Vec::with_capacity(n_base_v * k);
        let mut indices = Vec::with_capacity(base.indices.len() * k);
        let mut coords = Vec::with_capacity(if has_coords { 2 * n_base_v * k } else { 0 });
        let planarity = traits.lateral_planarity.max(traits.twig_plagiotropy).clamp(0.0, 1.0);
        let stem_len = 0.032 * (k as f64);

        for i in 0..k {
            let f = (i as f64) / ((k - 1).max(1) as f64);
            let y_pos = f * stem_len;
            let phi_raw = (i as f64) * traits.phyllotaxis_rad;
            // Flatten azimuth into left/right alternating blade fans as planarity -> 1.
            let side = if (i % 2) == 0 { 1.0 } else { -1.0 };
            let dir = if i + 1 == k {
                Vec3::new(0.0, 1.0, 0.12 * (1.0 - planarity))
            } else {
                let px = side * (0.68 + 0.12 * planarity) + (1.0 - planarity) * (0.55 * phi_raw.cos() - side * 0.68);
                let pz = (1.0 - planarity) * 0.55 * phi_raw.sin() + 0.14 * planarity;
                Vec3::new(px, 0.68, pz)
            };
            let sc = 0.88 + 0.22 * (1.0 - (f - 0.5).abs() * 2.0);
            append_transformed(
                &base,
                &base.indices,
                Vec3::new(0.0, y_pos, 0.0),
                dir,
                Vec3::new(0.0, 0.0, 1.0),
                sc,
                &mut positions,
                &mut indices,
                &mut coords,
                has_coords,
            );
        }
        let level_indices = indices.clone();
        let levels = vec![Level { indices: 0..indices.len() as u32, deviation: 0.0 }];
        Element {
            section_roundness: base.section_roundness,
            positions,
            indices,
            coords,
            anatomy: None,
            level_indices,
            levels,
            stalk: 0.0,
        }
    }
}
