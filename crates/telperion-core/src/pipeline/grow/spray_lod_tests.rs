//! Deterministic optical-area, projected-silhouette, and multi-distance screen
//! coverage tests for composite conifer shoot LODs (`conifer-distance-lod-coverage`).

use super::spray::{cores, element_optical_area, SHOOTLET_TARGET_AREA};
use super::spray_lod::FAR;
use crate::math::Vec3;
use crate::pipeline::foliage::{build_element, Element};
use crate::pipeline::{self, Request};
use crate::presets::{Family, Preset};

/// The views a shoot's outline is measured in, by the axis across each.
pub(super) const VIEWS: [(&str, Vec3); 3] = {
    use std::f64::consts::FRAC_1_SQRT_2 as HALF;
    [
        ("side(+Z)", Vec3::new(1.0, 0.0, 0.0)),
        ("oblique(45)", Vec3::new(HALF, 0.0, HALF)),
        ("top(+X)", Vec3::new(0.0, 0.0, 1.0)),
    ]
};

pub(super) fn conifer_element(preset: Preset) -> Element {
    grown(preset.parameters())
}

pub(super) fn grown(mut f: Family) -> Element {
    f.age = 20.0;
    f.skeleton.seed = 1;
    pipeline::executor::own_element(&f)
}

/// One-sided triangle optical area of one LOD index slice.
pub(super) fn level_optical_area(elem: &Element, level_idx: usize) -> f64 {
    let lvl = &elem.levels[level_idx];
    let slice = &elem.level_indices[lvl.indices.start as usize..lvl.indices.end as usize];
    let mut tri_area = 0.0_f64;
    for tri in slice.chunks_exact(3) {
        let p0 = elem.positions[tri[0] as usize];
        let p1 = elem.positions[tri[1] as usize];
        let p2 = elem.positions[tri[2] as usize];
        tri_area += 0.5 * (p1 - p0).cross(p2 - p0).length();
    }
    let round_div = 1.0 + (std::f64::consts::PI - 1.0) * elem.section_roundness;
    tri_area / round_div
}

/// Raw triangle surface area (no roundness divisor) of one LOD index slice.
fn level_surface_area(elem: &Element, level_idx: usize) -> f64 {
    let lvl = &elem.levels[level_idx];
    let slice = &elem.level_indices[lvl.indices.start as usize..lvl.indices.end as usize];
    let mut tri_area = 0.0_f64;
    for tri in slice.chunks_exact(3) {
        let p0 = elem.positions[tri[0] as usize];
        let p1 = elem.positions[tri[1] as usize];
        let p2 = elem.positions[tri[2] as usize];
        tri_area += 0.5 * (p1 - p0).cross(p2 - p0).length();
    }
    tri_area
}

/// Fine-level AABB `(min, max)`.
pub(super) fn fine_aabb(elem: &Element) -> (Vec3, Vec3) {
    let first = elem.positions[elem.indices[0] as usize];
    let (mut lo, mut hi) = (first, first);
    for &i in &elem.indices {
        let p = elem.positions[i as usize];
        lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
    }
    (lo, hi)
}

/// Exact deterministic 2D orthographic silhouette area (m^2) of `level_idx`
/// projected onto the `(u_axis, y)` plane, rasterized over a fine grid
/// covering the shoot's fine AABB.
/// Also returns the fraction of the central woody twig axis (`|u| <= twig_r`)
/// occluded by foliage along the shoot length.
pub(super) fn projected_silhouette_and_twig_cover(
    elem: &Element,
    level_idx: usize,
    u_axis: Vec3,
    twig_r: f64,
) -> (f64, f64) {
    let (lo, hi) = fine_aabb(elem);
    // Project all 8 AABB corners onto u_axis to get the exact common viewport.
    let mut u_min = f64::INFINITY;
    let mut u_max = f64::NEG_INFINITY;
    for &x in &[lo.x, hi.x] {
        for &z in &[lo.z, hi.z] {
            let u = x * u_axis.x + z * u_axis.z;
            u_min = u_min.min(u);
            u_max = u_max.max(u);
        }
    }
    let y_min = lo.y;
    let y_max = hi.y;
    let nu: usize = 96;
    let ny: usize = 256;
    let du = (u_max - u_min) / nu as f64;
    let dy = (y_max - y_min) / ny as f64;
    let mut covered = vec![false; nu * ny];

    let lvl = &elem.levels[level_idx];
    let slice = &elem.level_indices[lvl.indices.start as usize..lvl.indices.end as usize];
    for tri in slice.chunks_exact(3) {
        let pts = [tri[0], tri[1], tri[2]].map(|idx| {
            let p = elem.positions[idx as usize];
            (p.x * u_axis.x + p.z * u_axis.z, p.y)
        });
        let (ax, ay) = pts[0];
        let (bx, by) = pts[1];
        let (cx, cy) = pts[2];
        let area2 = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        if area2.abs() < 1e-18 {
            continue;
        }
        let inv_area2 = 1.0 / area2;
        let t_umin = ax.min(bx).min(cx);
        let t_umax = ax.max(bx).max(cx);
        let t_ymin = ay.min(by).min(cy);
        let t_ymax = ay.max(by).max(cy);

        let iu0 = (((t_umin - u_min) / du).floor() as isize).clamp(0, nu as isize - 1) as usize;
        let iu1 = (((t_umax - u_min) / du).ceil() as isize).clamp(0, nu as isize - 1) as usize;
        let iy0 = (((t_ymin - y_min) / dy).floor() as isize).clamp(0, ny as isize - 1) as usize;
        let iy1 = (((t_ymax - y_min) / dy).ceil() as isize).clamp(0, ny as isize - 1) as usize;

        for iy in iy0..=iy1 {
            let py = y_min + (iy as f64 + 0.5) * dy;
            for iu in iu0..=iu1 {
                if covered[iy * nu + iu] {
                    continue;
                }
                let pu = u_min + (iu as f64 + 0.5) * du;
                let w0 = ((bx - pu) * (cy - py) - (by - py) * (cx - pu)) * inv_area2;
                let w1 = ((cx - pu) * (ay - py) - (cy - py) * (ax - pu)) * inv_area2;
                let w2 = 1.0 - w0 - w1;
                if w0 >= -1e-9 && w1 >= -1e-9 && w2 >= -1e-9 {
                    covered[iy * nu + iu] = true;
                }
            }
        }
    }

    let total_hits = covered.iter().filter(|&&c| c).count();
    let area = total_hits as f64 * du * dy;

    let mut twig_cells = 0usize;
    let mut twig_hits = 0usize;
    for iy in 0..ny {
        for iu in 0..nu {
            let pu = u_min + (iu as f64 + 0.5) * du;
            if pu.abs() <= twig_r {
                twig_cells += 1;
                if covered[iy * nu + iu] {
                    twig_hits += 1;
                }
            }
        }
    }
    let twig_cover = if twig_cells > 0 {
        twig_hits as f64 / twig_cells as f64
    } else {
        0.0
    };
    (area, twig_cover)
}

/// Exact mirror of `smoothstep` in WGSL.
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Exact mirror of `ribbon.wgsl` half-width in pixels for a shoot twig
/// (physical radius `r_m`, at `px_per_m` pixels/metre, perpendicular to view).
/// `fine = true` matches standalone `ribbon.wgsl` (`smoothstep(25, 65)`);
/// `fine = false` matches forest `ribbon.wgsl` (`smoothstep(45, 105)`).
fn ribbon_half_width_px(r_m: f64, px_per_m: f64, fine: bool) -> f64 {
    let near = if fine {
        smoothstep(25.0, 65.0, px_per_m)
    } else {
        smoothstep(45.0, 105.0, px_per_m)
    };
    let weight = near * smoothstep(0.02, 0.048, r_m * px_per_m);
    let stroke_m = r_m.max(0.46 / px_per_m.max(1e-6));
    let world_half = r_m + (stroke_m - r_m) * weight;
    world_half * px_per_m
}

fn hit_any_tri(tris: &[[(f64, f64); 3]], pu: f64, py: f64) -> bool {
    for &[(ax, ay), (bx, by), (cx, cy)] in tris {
        if pu < ax.min(bx).min(cx)
            || pu > ax.max(bx).max(cx)
            || py < ay.min(by).min(cy)
            || py > ay.max(by).max(cy)
        {
            continue;
        }
        let area2 = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        if area2.abs() < 1e-12 {
            continue;
        }
        let inv = 1.0 / area2;
        let w0 = ((bx - pu) * (cy - py) - (by - py) * (cx - pu)) * inv;
        let w1 = ((cx - pu) * (ay - py) - (cy - py) * (ax - pu)) * inv;
        if w0 >= -1e-9 && w1 >= -1e-9 && (1.0 - w0 - w1) >= -1e-9 {
            return true;
        }
    }
    false
}

/// Deterministic screen-space raster coverage of a single shoot at `depth` m
/// (at 1080p, 45 deg FOV -> `ppm = 1303.7 px/m`) against the central woody
/// twig ribbon (`ribbon.wgsl`, 1.2 mm spruce twig radius).
/// Foliage hits are averaged over 8x8 subpixel phase shifts of the integer
/// pixel grid; exposed wood is integrated continuously over the full unscaled
/// twig ribbon so discarded shoots (`enlarge == 0`) and subpixel ribbons
/// (`< 0.0625 px`) are never clipped or missed by the pixel grid.
fn screen_green_vs_twig_coverage(
    elem: &Element,
    level_idx: usize,
    u_axis: Vec3,
    depth: f64,
    enlarge: f64,
    fine: bool,
) -> (f64, f64, f64) {
    let ppm = 540.0 / (22.5_f64.to_radians()).tan(); // 1080p, 45 deg FOV
    let px_per_m = ppm / depth;
    let (lo, hi) = fine_aabb(elem);
    let twig_half_px = ribbon_half_width_px(0.0012_f64, px_per_m, fine);
    let y_span_lo_px = lo.y * px_per_m;
    let y_span_hi_px = hi.y * px_per_m;
    let full_wood_px = (2.0 * twig_half_px) * (y_span_hi_px - y_span_lo_px).max(0.0);

    if enlarge <= 0.0 {
        return (0.0, full_wood_px, 0.0);
    }

    let mut u_min = f64::INFINITY;
    let mut u_max = f64::NEG_INFINITY;
    for &x in &[lo.x, hi.x] {
        for &z in &[lo.z, hi.z] {
            let u = (x * u_axis.x + z * u_axis.z) * enlarge;
            u_min = u_min.min(u);
            u_max = u_max.max(u);
        }
    }
    let y_min = lo.y * enlarge;
    let y_max = hi.y * enlarge;

    // Build screen-space projected triangles in pixel coordinates.
    let lvl = &elem.levels[level_idx];
    let slice = &elem.level_indices[lvl.indices.start as usize..lvl.indices.end as usize];
    let tris: Vec<[(f64, f64); 3]> = slice
        .chunks_exact(3)
        .map(|tri| {
            [tri[0], tri[1], tri[2]].map(|idx| {
                let p = elem.positions[idx as usize];
                let u = (p.x * u_axis.x + p.z * u_axis.z) * enlarge * px_per_m;
                let y = p.y * enlarge * px_per_m;
                (u, y)
            })
        })
        .collect();

    // Sample pixel centers on an integer pixel grid spanning the enlarged shoot,
    // averaged over 8x8 subpixel phase shifts for true pixel-center hit probability.
    let iu_start = (u_min * px_per_m - 1.0).floor() as i32;
    let iu_end = (u_max * px_per_m + 1.0).ceil() as i32;
    let iy_start = (y_min * px_per_m - 1.0).floor() as i32;
    let iy_end = (y_max * px_per_m + 1.0).ceil() as i32;

    let phases = 8;
    let mut green_px = 0.0_f64;
    for py_phase in 0..phases {
        let oy = (py_phase as f64 + 0.5) / phases as f64;
        for pu_phase in 0..phases {
            let ou = (pu_phase as f64 + 0.5) / phases as f64;
            for iy in iy_start..=iy_end {
                let py = iy as f64 + oy;
                for iu in iu_start..=iu_end {
                    let pu = iu as f64 + ou;
                    if hit_any_tri(&tris, pu, py) {
                        green_px += 1.0;
                    }
                }
            }
        }
    }
    let g = green_px / (phases * phases) as f64;

    // Continuous stratified integration strictly inside the unscaled twig ribbon
    // `[-twig_half_px, +twig_half_px] x [y_span_lo_px, y_span_hi_px]` so subpixel
    // wood coverage is exact at every distance (5 m through 300 m).
    let (wu, wy) = (16usize, 32usize);
    let mut uncovered = 0usize;
    for iy in 0..wy {
        let py = y_span_lo_px + (iy as f64 + 0.5) / wy as f64 * (y_span_hi_px - y_span_lo_px);
        for iu in 0..wu {
            let pu = -twig_half_px + (iu as f64 + 0.5) / wu as f64 * (2.0 * twig_half_px);
            if !hit_any_tri(&tris, pu, py) {
                uncovered += 1;
            }
        }
    }
    let w = full_wood_px * (uncovered as f64 / (wu * wy) as f64);
    let green_share = if g + w > 0.0 { g / (g + w) } else { 0.0 };
    (g, w, green_share)
}

#[test]
fn conifer_lod_conserves_optical_area_and_projected_silhouette() {
    let elem = conifer_element(Preset::NorwaySpruce);
    assert!(elem.levels.len() >= 4);

    let fine_idx = elem.levels.len() - 1;
    let fine_opt = level_optical_area(&elem, fine_idx);
    let mut fine_sil = [0.0_f64; 3];
    let mut fine_twig = [0.0_f64; 3];
    for (vi, &(name, axis)) in VIEWS.iter().enumerate() {
        let (sil, twig_cov) = projected_silhouette_and_twig_cover(&elem, fine_idx, axis, 0.0015);
        fine_sil[vi] = sil;
        fine_twig[vi] = twig_cov;
        println!(
            "Fine L{fine_idx} {name}: opt={:.2} cm^2, sil={:.2} cm^2, twig_cover={:.1}%",
            fine_opt * 1e4,
            sil * 1e4,
            twig_cov * 100.0
        );
    }

    for lvl in 0..elem.levels.len() {
        let tris = elem.levels[lvl].indices.len() / 3;
        let opt = level_optical_area(&elem, lvl);
        let surf = level_surface_area(&elem, lvl);
        let mut ratios = [0.0_f64; 3];
        let mut covers = [0.0_f64; 3];
        for (vi, &(_, axis)) in VIEWS.iter().enumerate() {
            let (sil, cov) = projected_silhouette_and_twig_cover(&elem, lvl, axis, 0.0015);
            ratios[vi] = sil / fine_sil[vi];
            covers[vi] = cov;
        }
        println!(
            "L{lvl} ({tris:4} tris, dev={:.6} m): opt_ratio={:.3} (surf={:.2} cm^2) | sil_ratio side={:.3} ob45={:.3} top={:.3} | twig_cov side={:.1}% ob45={:.1}% top={:.1}%",
            elem.levels[lvl].deviation,
            opt / fine_opt,
            surf * 1e4,
            ratios[0],
            ratios[1],
            ratios[2],
            covers[0] * 100.0,
            covers[1] * 100.0,
            covers[2] * 100.0,
        );
    }

    // R1: the mid level (mid_needles) must conserve optical area & projected
    // silhouette against the finest (no 59-71% mid-LOD hole!).
    let mid = fine_idx - 2;
    let mid_opt_ratio = level_optical_area(&elem, mid) / fine_opt;
    assert!(
        (0.85..=1.25).contains(&mid_opt_ratio),
        "mid optical area ratio {mid_opt_ratio:.3} must stay within [0.85, 1.25] of the finest"
    );
    for (vi, &(name, axis)) in VIEWS.iter().enumerate() {
        let (mid_sil, mid_twig) = projected_silhouette_and_twig_cover(&elem, mid, axis, 0.0015);
        let r1 = mid_sil / fine_sil[vi];
        assert!(
            (0.80..=1.25).contains(&r1),
            "mid {name} projected silhouette ratio {r1:.3} out of [0.80, 1.25]"
        );
        assert!(
            mid_twig >= fine_twig[vi] * 0.90,
            "mid {name} woody twig axis coverage {:.1}% < 90% of fine ({:.1}%)",
            mid_twig * 100.0,
            fine_twig[vi] * 100.0
        );

        // R1 & R3: Level 0 (far envelope) must match fine projected silhouette
        // tightly across side, 45 deg, and top views with smooth mid -> L0 parity
        // and full woody twig axis coverage.
        let (l0_sil, l0_twig) = projected_silhouette_and_twig_cover(&elem, 0, axis, 0.0015);
        let r0 = l0_sil / fine_sil[vi];
        let step_ratio = l0_sil / mid_sil;
        assert!(
            (0.80..=1.25).contains(&r0),
            "Level 0 {name} projected silhouette ratio {r0:.3} out of [0.80, 1.25]"
        );
        assert!(
            (0.80..=1.35).contains(&step_ratio),
            "mid -> L0 {name} transition ratio {step_ratio:.3} out of [0.80, 1.35] (mid={r1:.3}, L0={r0:.3})"
        );
        assert!(
            l0_twig >= 0.90,
            "Level 0 {name} woody twig axis coverage {:.1}% < 90%",
            l0_twig * 100.0
        );
    }
}

/// The clusters keep the leaf area of a shoot at every stage of its forking,
/// also where hundreds of small new leaves stand among its own.
#[test]
fn clusters_keep_the_area_of_a_shoot_as_it_forks() {
    for (length, width) in [(0.003, 0.0005), (0.012, 0.0018)] {
        for (appress, opposite) in [(0.05, 1.), (0.05, 0.), (0.12, 0.5), (0.3, 0.), (1., 1.)] {
            let mut f = Preset::NorwaySpruce.parameters();
            (f.element.length, f.element.width) = (length, width);
            f.element.scale_appress = appress;
            f.canopy.opposite_leaves = opposite;
            let shoot = grown(f);
            let fine = shoot.levels.len() - 1;
            let kept = level_optical_area(&shoot, fine - 2) / level_optical_area(&shoot, fine);
            assert!(
                (0.85..=1.25).contains(&kept),
                "{kept} of the area at {length} m, {appress}, {opposite}"
            );
        }
    }
}

/// A blade nearly as wide as long, whose surface grows faster than its width.
#[test]
fn clusters_of_stout_scales_keep_their_area() {
    for appress in [0.25, 0.6, 1.] {
        let mut f = Preset::NorwaySpruce.parameters();
        let (e, c) = (&mut f.element, &mut f.canopy);
        (e.length, e.width, e.connector_length) = (0.003, 0.0023, 1e-6);
        (e.axial_segments, e.cross_segments) = (2, 4);
        (e.widest_at, e.base_fullness, e.tip_sharpness) = (0.5, 1., 1.);
        (e.section_roundness, e.curl, e.scale_appress) = (1., 0., appress);
        (c.opposite_leaves, c.leaf_splay, c.forward_lean) = (1., 0., 1.);
        (c.upward, c.outward, c.lean_rise) = (0., 0., 0.);
        let shoot = grown(f);
        // This blade has no simpler shape, so the clusters come next.
        let fine = shoot.levels.len() - 1;
        let kept = level_optical_area(&shoot, fine - 1) / level_optical_area(&shoot, fine);
        assert!((0.85..=1.25).contains(&kept), "{kept} at {appress}");
    }
}

/// A species is measured by the first leaf of its shoot.
#[test]
fn the_measured_leaf_keeps_its_size_as_the_shoot_forks() {
    let mut f = Preset::NorwaySpruce.parameters();
    (f.element.length, f.element.width) = (0.004, 0.0015);
    let mut long = |appress: f64| {
        f.element.scale_appress = appress;
        let shoot = grown(f.clone());
        let leaf = &shoot.anatomy.as_ref().unwrap().vertices;
        let leaf = &shoot.positions[leaf.start..leaf.end];
        let from = |a: &Vec3| leaf.iter().map(|b| a.distance(*b)).fold(0., f64::max);
        leaf.iter().map(from).fold(0., f64::max)
    };
    let mut last = long(0.);
    for step in 1..=60 {
        let now = long(f64::from(step) / 200.);
        assert!(
            (now / last - 1.).abs() < 0.03,
            "{last} to {now} m at {step}"
        );
        last = now;
    }
}

/// Exact mirror of `select::frame::thin_radius` in `telperion-render` so core
/// coverage sweeps exercise the real standalone thinning & enlargement math.
fn cpu_thin_radius(elem: &Element) -> f64 {
    let (lo, hi) = fine_aabb(elem);
    let centre = (lo + hi) * 0.5;
    let r = elem
        .positions
        .iter()
        .fold(0.0_f64, |acc, &p| acc.max(p.distance_squared(centre)))
        .sqrt();
    let round = elem.section_roundness.clamp(0.0, 1.0);
    if r <= 0.0 || round <= 0.0 {
        return r;
    }
    let l0 = &elem.levels[0];
    let slice = &elem.level_indices[l0.indices.start as usize..l0.indices.end as usize];
    let first = elem.positions[slice[0] as usize];
    let (mut c_lo, mut c_hi) = (first, first);
    for &idx in slice {
        let p = elem.positions[idx as usize];
        c_lo = Vec3::new(c_lo.x.min(p.x), c_lo.y.min(p.y), c_lo.z.min(p.z));
        c_hi = Vec3::new(c_hi.x.max(p.x), c_hi.y.max(p.y), c_hi.z.max(p.z));
    }
    let mut exts = [c_hi.x - c_lo.x, c_hi.y - c_lo.y, c_hi.z - c_lo.z];
    exts.sort_by(f64::total_cmp);
    let s = (exts[1] / r).clamp(0.0, 1.0);
    let slender_r = r * s * (0.75 + 0.25 * s);
    let mut tr = r + (slender_r - r) * round;
    if l0.deviation > 0.0 {
        tr = tr.max(2.15 * l0.deviation).min(r);
    }
    tr
}

/// A coarser step hides what the finest does from every side, not only on
/// average: blades that all lie one way thin the shoot seen edge on. The two
/// cheapest levels are the grower's own.
#[test]
fn a_shoots_steps_hide_as_much_from_every_side() {
    for preset in [Preset::NorwaySpruce, Preset::ScotsPine] {
        let elem = crate::pipeline::foliage::complete(conifer_element(preset), 1, false);
        let finest = elem.levels.len() - 1;
        for step in 2..finest {
            for side in 0..12 {
                let (z, x) = (15. * f64::from(side)).to_radians().sin_cos();
                let seen = |level| {
                    let axis = Vec3::new(x, 0., z);
                    projected_silhouette_and_twig_cover(&elem, level, axis, 0.0015).0
                };
                let share = seen(step) / seen(finest);
                assert!(
                    share > 0.93,
                    "{preset:?} level {step} from {}: {share:.3}",
                    15 * side
                );
            }
        }
    }
}

#[test]
fn conifer_distance_sweep_avoids_mid_lod_brown_cliff() {
    for preset in [Preset::NorwaySpruce, Preset::ScotsPine] {
        println!("{preset:?}");
        distance_sweep(conifer_element(preset));
    }
}

fn distance_sweep(elem: Element) {
    let ppm = 540.0 / (22.5_f64.to_radians()).tan(); // 1080p, 45 deg FOV
    let axis = Vec3::new(
        std::f64::consts::FRAC_1_SQRT_2,
        0.0,
        std::f64::consts::FRAC_1_SQRT_2,
    );
    let r_thin = cpu_thin_radius(&elem);

    let select_level = |depth: f64, threshold_px: f64, enlarge: f64| -> usize {
        let px = ppm / depth;
        for (idx, lvl) in elem.levels.iter().enumerate() {
            if lvl.deviation * enlarge * px < threshold_px {
                return idx;
            }
        }
        elem.levels.len() - 1
    };

    // Baseline fine-shoot (L3) reference green coverage at each distance.
    let fine_idx = elem.levels.len() - 1;
    let (fine_area, _) = projected_silhouette_and_twig_cover(&elem, fine_idx, axis, 0.0015);
    let mut failures = Vec::new();
    for &(mode, threshold_px, apply_thin) in &[
        ("standalone(0.50px)", 0.50, true),
        ("forest(0.35px)", 0.35, false),
    ] {
        println!("--- Distance sweep ({mode}) ---");
        for &depth in &[5.0, 15.0, 30.0, 50.0, 100.0, 200.0] {
            let px = ppm / depth;
            // Standalone applies continuous area-preserving thinning (`kept * enlarge^2 == 1`);
            // Forest Mid/Far uses resident prefix compensation (`0.30` -> `1.83x`) plus
            // Morton spatial clustering (`L2(16)` at 100 m, `L3(64)` at 200 m; verified
            // directly against `build_morton_clusters` + `build_morph_bundle` in `telperion-render`).
            let (kept, enlarge) = if apply_thin {
                let k = ((2.0 * r_thin * px) / 2.0)
                    .clamp(0.0, 1.0)
                    .powi(2)
                    .max(1e-4);
                (k, 1.0 / k.sqrt())
            } else {
                let cluster_fanout = if depth >= 150.0 {
                    64.0
                } else if depth >= 80.0 {
                    16.0
                } else {
                    1.0
                };
                let k = 0.30_f64 / cluster_fanout;
                (k, 1.0 / k.sqrt())
            };
            let lvl = select_level(depth, threshold_px, if apply_thin { enlarge } else { 1.0 });
            let (g_raw, w_kept, _) =
                screen_green_vs_twig_coverage(&elem, lvl, axis, depth, enlarge, apply_thin);
            // Account for BOTH retained shoots (`kept`) and discarded shoots (`1 - kept`,
            // whose woody twig still sits on the branch at exact continuous ribbon area):
            let (_, w_dropped, _) =
                screen_green_vs_twig_coverage(&elem, lvl, axis, depth, 0.0, apply_thin);
            let exp_green = kept * g_raw;
            let exp_wood = kept * w_kept + (1.0 - kept) * w_dropped;
            let green_share = if exp_green + exp_wood > 0.0 {
                exp_green / (exp_green + exp_wood)
            } else {
                0.0
            };
            let (fine_g_raw, _, _) =
                screen_green_vs_twig_coverage(&elem, fine_idx, axis, depth, 1.0, apply_thin);
            // Analytic projected area of L3 at this depth in pixels^2 (no raster dropout):
            let fine_analytic_px = fine_area * px * px;
            println!(
                "  d={depth:5.0} m -> L{lvl} (kept={kept:.3}, enl={enlarge:.2}x): exp_green={exp_green:6.3} px (L3_raster={fine_g_raw:6.3}, L3_ideal={fine_analytic_px:6.3}), exp_wood={exp_wood:5.3} px, green_share={:.1}%",
                green_share * 100.0
            );
            // Green-vs-wood share remains green-dominant at every distance (5..200 m),
            // even under exact continuous wood integration for discarded shoots where
            // `ribbon.wgsl` holds the 0.46 px minimum twig stroke (`>= 50%` when thinned
            // inside the ribbon near-band, `>= 60%` near/mid, `>= 70%` at 50..200 m).
            let min_share = if depth >= 50.0 {
                0.70
            } else if kept < 0.99 && (depth >= 15.0) {
                0.50
            } else {
                0.60
            };
            if green_share < min_share {
                failures.push(format!(
                    "{mode} at {depth} m (L{lvl}): green share dropped to {:.1}% (< {:.0}%)",
                    green_share * 100.0,
                    min_share * 100.0
                ));
            }
            if depth <= 50.0 {
                let min_ratio = if lvl <= 1 { 0.80 } else { 0.70 };
                if exp_green < fine_g_raw * min_ratio {
                    failures.push(format!(
                        "{mode} at {depth} m (L{lvl}): expected green {exp_green:.3} px < {:.0}% of L3 ({fine_g_raw:.3} px)",
                        min_ratio * 100.0
                    ));
                }
            } else if exp_green < fine_analytic_px * 0.50 {
                failures.push(format!(
                    "{mode} at {depth} m (L{lvl}): expected green {exp_green:.3} px < 50% of ideal projected area ({fine_analytic_px:.3} px)"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn broadleaf_presets_stay_below_conifer_ratio_and_keep_shapes() {
    for preset in [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::DatePalm,
        Preset::Telperion,
        Preset::Laurelin,
        Preset::NorwaySpruce,
    ] {
        let mut f = preset.parameters();
        f.age = 20.0;
        f.skeleton.seed = 1;
        let base = build_element(f.element).expect("base element");
        let base_area = element_optical_area(&base);
        let ratio = SHOOTLET_TARGET_AREA / base_area;
        let built = pipeline::build(
            &f,
            Request {
                leaves: true,
                ..Request::default()
            },
        )
        .expect("builds");
        let elem = built.outputs.element.expect("element");
        let (lo, hi) = fine_aabb(&elem);
        let mut exts = [hi.x - lo.x, hi.y - lo.y, hi.z - lo.z];
        exts.sort_by(f64::total_cmp);
        let centre = (lo + hi) * 0.5;
        let r_sphere = elem
            .positions
            .iter()
            .fold(0.0_f64, |acc, &p| acc.max(p.distance(centre)));
        let aspect = (2.0 * r_sphere) / exts[1].max(1e-9);
        println!(
            "{preset:?}: ratio={ratio:6.2}, levels={}, v={}, fine_tris={}, e=[{:.4}, {:.4}, {:.4}], 2R={:.4}, aspect(2R/e1)={:.2}",
            elem.levels.len(),
            elem.positions.len(),
            elem.indices.len() / 3,
            exts[0],
            exts[1],
            exts[2],
            2.0 * r_sphere,
            aspect
        );
        if preset != Preset::NorwaySpruce {
            assert!(
                !f.element.uses_frond(ratio) || f.traits.form.cauline_frac <= 0.0,
                "{preset:?} unexpectedly entered conifer frond path with ratio={ratio}"
            );
        }
    }
}

#[test]
fn far_shoot_quads_span_both_sides_of_the_blade_atlas() {
    for preset in [Preset::NorwaySpruce, Preset::ScotsPine] {
        let e = conifer_element(preset);
        let far = &e.levels[0].indices;
        let indices = &e.level_indices[far.start as usize..far.end as usize];
        assert_eq!(indices.len(), 18);
        for quad in indices.chunks_exact(6) {
            let across = |i: usize| e.coords[2 * quad[i] as usize + 1];
            assert_eq!(
                [across(0), across(1), across(2), across(5)],
                [-1., 1., 1., -1.]
            );
        }
    }
}

/// A scale spray's cores are counted in its reserve (palmate-compound-and-
/// fan-fronds R10, review round 11): a store that outgrew its reserve was
/// grown again by the allocator, unrefused, to at least twice it, so its
/// spare room is then nearly its length. A store inside its reserve spares
/// only what was not drawn: the far quads, cores, a skipped mid level and
/// the triangles too thin to keep.
#[test]
fn a_scale_sprays_cores_are_inside_its_reserve() {
    for (appress, flatten) in [(0.0, 0.0), (0.5, 0.0), (1.0, 1.0)] {
        let mut f = Preset::NorwaySpruce.parameters();
        (f.age, f.skeleton.seed) = (20.0, 1);
        (f.element.scale_appress, f.canopy.spray_flatten) = (appress, flatten);
        let e = pipeline::executor::own_element(&f);
        let sheath = cores();
        let spare = |capacity: usize, len: usize| capacity - len;
        let vertices = spare(e.positions.capacity(), e.positions.len());
        assert!(
            vertices <= e.positions.len() / 3 + FAR.0 + sheath.0,
            "{vertices} vertices spare of {} at {appress}",
            e.positions.len()
        );
        let indices = spare(e.indices.capacity(), e.indices.len());
        assert!(
            indices <= e.indices.len() / 3 + sheath.1,
            "{indices} indices spare of {} at {appress}",
            e.indices.len()
        );
    }
}
