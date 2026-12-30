//! What one frame decides against: the frustum a leaf has to fall inside, the
//! eye it is measured from, and how many pixels a metre spans there. All of it
//! is solved on the host once per frame and handed to the pass as one uniform.
use bytemuck::{Pod, Zeroable};
use telperion_core::{foliage::Element, math::Vec3};

/// The frame as `select.wgsl` reads it. Every vector is padded to four
/// components because a uniform is, so the fourth carries the scalar that
/// belongs with it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Uniforms {
    pub planes: [[f32; 4]; 6],
    /// The eye, and the pixels one metre spans at one metre of depth.
    pub eye: [f32; 4],
    /// The direction the eye looks, and the near plane.
    pub forward: [f32; 4],
    /// The element's bounding sphere at the origin: centre, then radius.
    pub sphere: [f32; 4],
    /// The box the core quantised every leaf position against.
    pub box_min: [f32; 4],
    pub box_extent: [f32; 4],
    pub instances: u32,
    pub levels: u32,
    /// Words between two levels' start words.
    pub slot: u32,
    pub forced: i32,
    /// The rachis's and the pedicel's lengths on the organ (fn-253), which
    /// size an inflorescence thinned as one, how many of the element's
    /// levels, coarsest first, are the rachis's, and the rachis's droop.
    /// Zero on the leaves.
    pub stalk: [f32; 4],
    /// Characteristic thinning radius (`thin_radius(element)`) in `.x`, used
    /// by `leaf_kept` while `sphere.w` stays the true bounding sphere radius;
    /// `.y` carries the conservative frustum-only cull radius when form
    /// variation is active (`0.0` when dormant); `.z` is
    /// `Instances::overlap` and `.w` how many levels, behind the rachis's,
    /// are a prickle's: below nought where the view draws those alone.
    pub thin: [f32; 4],
}

/// A vector and the scalar that travels beside it.
pub fn point(p: Vec3, w: f64) -> [f32; 4] {
    [p.x as f32, p.y as f32, p.z as f32, w as f32]
}

/// How many pixels a metre spans at a metre of depth: the vertical half-frame
/// in pixels over the tangent of the half angle it covers. A perspective
/// projection shrinks by depth alone, so the pass divides this by depth and
/// has its answer.
pub fn pixels_per_metre(height: f64, field_of_view: f64) -> f64 {
    (height / 2.0) / (field_of_view.to_radians() / 2.0).tan()
}

/// The element's bounding sphere at the origin: the centre of its finest
/// level's extent, and that level's furthest vertex from it. It says how large
/// the element is, so a coarser level's wider parts do not count.
pub fn sphere(element: &Element) -> [f32; 4] {
    let finest: std::collections::BTreeSet<u32> = element.indices.iter().copied().collect();
    let corners: Vec<Vec3> = match finest.is_empty() {
        true => element.positions.clone(),
        false => finest
            .iter()
            .map(|&i| element.positions[i as usize])
            .collect(),
    };
    let Some((min, max)) = corners.iter().fold(None, |bounds, &p| match bounds {
        None => Some((p, p)),
        Some((min, max)) => Some((
            Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z)),
            Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z)),
        )),
    }) else {
        return [0.0; 4];
    };
    let centre = (min + max) * 0.5;
    let radius = corners
        .iter()
        .fold(0.0_f64, |far, p| far.max(p.distance_squared(centre)))
        .sqrt();
    point(centre, radius)
}

/// Conservative frustum-culling bounding sphere for an element whose blades
/// expand, pose around their petioles, or mirror across spray X (`chirality`).
pub fn cull_sphere(element: &Element) -> [f32; 4] {
    let Some((min, max)) = element
        .positions
        .iter()
        .fold(None, |bounds, &p| match bounds {
            None => Some((p, p)),
            Some((min, max)) => Some((
                Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z)),
                Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z)),
            )),
        })
    else {
        return [0.0; 4];
    };
    let abs_x = min.x.abs().max(max.x.abs());
    let sym_min = Vec3::new(-abs_x, min.y, min.z);
    let sym_max = Vec3::new(abs_x, max.y, max.z);
    let centre = (sym_min + sym_max) * 0.5;
    let radius = element
        .positions
        .iter()
        .fold(0.0_f64, |far, p| {
            let m = Vec3::new(-p.x, p.y, p.z);
            far.max(p.distance_squared(centre))
                .max(m.distance_squared(centre))
        })
        .sqrt();
    let padded = if radius > 0.0 {
        let extent = (sym_max - sym_min).length();
        radius * 1.25 + extent * 0.15
    } else {
        0.0
    };
    point(centre, padded)
}

/// Characteristic radius used for area-preserving distance thinning
/// (`leaf_kept` in `leaf.wgsl`).
///
/// Elements whose coarsest LOD is a nested simplification of their fine mesh
/// (every broadleaf blade, multi-leaf spray, palm leaflet, and flower) keep
/// their exact bounding-sphere radius `R` at every distance. Composite shoots
/// carrying a disjoint far volumetric envelope (`levels[0]` disjoint from
/// `indices`, matching `forest/arena/morph.rs`) blend continuously by
/// `section_roundness` toward their coarsest silhouette minor span `e1`
/// (`R * s * (0.75 + 0.25 * s)`, `s = (e1 / R).clamp(0, 1)`) so kept shoots
/// enlarge in area-preserving proportion before dropping into subpixel
/// rasterization dropout. Clamped above `2.15 * d0` (capped at `R`) when
/// `levels[0]` has positive deviation `d0` so thinning enlargement never
/// bounces a coarsest-level shoot back to a finer LOD.
pub fn thin_radius(element: &Element) -> f32 {
    let round = element.section_roundness.clamp(0.0, 1.0);
    if round <= 0.0 || !has_disjoint_far_envelope(element) {
        return sphere(element)[3];
    }
    let corners = element.corners();
    let Some((min, max)) = corners.iter().fold(None, |bounds, &p| match bounds {
        None => Some((p, p)),
        Some((min, max)) => Some((
            Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z)),
            Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z)),
        )),
    }) else {
        return 0.0;
    };
    let centre = (min + max) * 0.5;
    let r = corners
        .iter()
        .fold(0.0_f64, |far, p| far.max(p.distance_squared(centre)))
        .sqrt();
    if r <= 0.0 {
        return 0.0;
    }
    let e1 = coarsest_minor_extent(element).unwrap_or_else(|| {
        let mut exts = [max.x - min.x, max.y - min.y, max.z - min.z];
        exts.sort_by(f64::total_cmp);
        exts[1]
    });
    if e1 <= 0.0 {
        return r as f32;
    }
    let s = (e1 / r).clamp(0.0, 1.0);
    let slender_r = r * s * (0.75 + 0.25 * s);
    let mut tr = r + (slender_r - r) * round;
    if let Some(coarsest) = element.levels.first() {
        if coarsest.deviation > 0.0 {
            tr = tr.max(2.15 * coarsest.deviation).min(r);
        }
    }
    tr as f32
}

/// The indices of a composite shoot's far card, its three quads.
const FAR_CARD: usize = 18;

/// True iff `levels[0]` is a far card whose vertex indices are completely
/// disjoint from the finest level `element.indices`. A level of the shoot's
/// parts is no such envelope: they are thinned as the finest is.
fn has_disjoint_far_envelope(element: &Element) -> bool {
    if element.levels.len() < 2 || element.indices.is_empty() {
        return false;
    }
    let lvl = &element.levels[0];
    let Some(l0) = element
        .level_indices
        .get(lvl.indices.start as usize..lvl.indices.end as usize)
    else {
        return false;
    };
    if l0.is_empty() || l0.len() > FAR_CARD {
        return false;
    }
    let mut fine_used = vec![false; element.positions.len()];
    for &idx in &element.indices {
        if let Some(slot) = fine_used.get_mut(idx as usize) {
            *slot = true;
        }
    }
    l0.iter()
        .all(|&idx| !fine_used.get(idx as usize).copied().unwrap_or(false))
}

/// Middle AABB extent (`e1`, the minor face/silhouette span) of the coarsest
/// LOD level when present, falling back to `None` when empty.
fn coarsest_minor_extent(element: &Element) -> Option<f64> {
    let lvl = element.levels.first()?;
    let slice = element
        .level_indices
        .get(lvl.indices.start as usize..lvl.indices.end as usize)?;
    Some(face_spans(element, slice)?[1])
}

/// Sorted sides of the box around the actual drawn indices.
pub(crate) fn face_spans(element: &Element, slice: &[u32]) -> Option<[f64; 3]> {
    let (lo, hi) = slice
        .iter()
        .fold(None, |bounds: Option<(Vec3, Vec3)>, &idx| {
            let p = *element.positions.get(idx as usize)?;
            Some(match bounds {
                None => (p, p),
                Some((lo, hi)) => (
                    Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)),
                    Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)),
                ),
            })
        })?;
    let mut exts = [hi.x - lo.x, hi.y - lo.y, hi.z - lo.z];
    exts.sort_by(f64::total_cmp);
    Some(exts)
}

/// The six planes of this view-projection's frustum, each pointing inward and
/// normalized, so `dot(n, p) + d` is a signed distance in metres and a sphere
/// is outside when that distance is under minus its radius. Clip space here
/// keeps depth in zero to w, so the near plane is the third row alone.
pub fn planes(view_projection: &[f32; 16]) -> [[f32; 4]; 6] {
    let row = |i: usize| {
        [
            view_projection[i],
            view_projection[4 + i],
            view_projection[8 + i],
            view_projection[12 + i],
        ]
    };
    let (x, y, z, w) = (row(0), row(1), row(2), row(3));
    let sum = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|i| a[i] + b[i]);
    let difference = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|i| a[i] - b[i]);
    [
        sum(w, x),
        difference(w, x),
        sum(w, y),
        difference(w, y),
        z,
        difference(w, z),
    ]
    .map(|plane| {
        let length = (plane[0] * plane[0] + plane[1] * plane[1] + plane[2] * plane[2]).sqrt();
        if length > 0.0 {
            plane.map(|term| term / length)
        } else {
            plane
        }
    })
}

#[cfg(test)]
mod tests {
    use telperion_core::foliage::ElementParams;
    use telperion_core::pipeline::executor;
    use telperion_core::surface::Bounds;

    use super::*;
    use crate::{hero_pose, GROUND_REACH};

    fn distance(plane: &[f32; 4], p: Vec3) -> f64 {
        f64::from(plane[0]) * p.x
            + f64::from(plane[1]) * p.y
            + f64::from(plane[2]) * p.z
            + f64::from(plane[3])
    }

    fn subject(height: f64) -> Bounds {
        Bounds {
            min: Vec3::new(-2.0, 0.0, -2.0),
            max: Vec3::new(2.0, height, 2.0),
        }
    }

    #[test]
    fn the_frustum_holds_what_the_camera_frames_and_nothing_behind_it() {
        let bounds = subject(8.0);
        let camera = hero_pose(bounds, 1.6, GROUND_REACH);
        let planes = planes(&camera.view_projection(1.6));
        let centre = (bounds.min + bounds.max) * 0.5;
        for plane in &planes {
            assert!(
                distance(plane, centre) > 0.0,
                "the subject the pose was solved for is outside {plane:?}"
            );
        }

        // Behind the eye, and far out to the side: each is outside at least
        // one plane, which is what puts a leaf in the unseen bucket.
        let back = camera.position + (camera.position - camera.target);
        let aside = centre
            + (camera.position - camera.target)
                .cross(Vec3::Y)
                .normalized()
                * 500.0;
        for outside in [back, aside] {
            assert!(
                planes.iter().any(|plane| distance(plane, outside) < 0.0),
                "{outside:?} is inside every plane of the frustum"
            );
        }
    }

    #[test]
    fn the_planes_measure_in_metres() {
        let camera = hero_pose(subject(4.0), 1.0, GROUND_REACH);
        // The near plane's own distance is what a normalized plane promises: a
        // point one metre in front of the eye is one metre inside it.
        let forward = (camera.target - camera.position).normalized();
        let near = planes(&camera.view_projection(1.0))[4];
        let at = camera.position + forward * (camera.near + 1.0);
        assert!(
            (distance(&near, at) - 1.0).abs() < 1e-3,
            "a metre past the near plane measured {}",
            distance(&near, at)
        );
    }

    #[test]
    fn a_metre_spans_the_frame_it_fills() {
        // A subject exactly as tall as the frame at one metre of depth spans
        // every pixel of it, and one twice as far spans half.
        let pixels = pixels_per_metre(1_000.0, 90.0);
        assert!((pixels - 500.0).abs() < 1e-9, "{pixels}");
        assert!((pixels / 2.0 - 250.0).abs() < 1e-9);
    }

    #[test]
    fn a_leaf_stands_in_a_sphere_that_holds_all_of_it() {
        let element = executor::element(ElementParams::default()).expect("the core built a leaf");
        let bounding = sphere(&element);
        let centre = Vec3::new(
            f64::from(bounding[0]),
            f64::from(bounding[1]),
            f64::from(bounding[2]),
        );
        assert!(bounding[3] > 0.0, "a leaf with no radius");
        for p in &element.positions {
            assert!(
                p.distance(centre) <= f64::from(bounding[3]) * (1.0 + 1e-6),
                "{p:?} is outside the element's own sphere"
            );
        }
        assert_eq!(
            sphere(&Element::default()),
            [0.0; 4],
            "nothing bounds itself"
        );
        assert_eq!(thin_radius(&Element::default()), 0.0);
        // Degenerate 1D line element (`e1 == 0`) falls back to bounding-sphere radius
        // so `select.wgsl` and `foliage.wgsl` stay in lockstep.
        let line = Element {
            positions: vec![Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.2, 0.0)],
            ..Element::default()
        };
        assert!((thin_radius(&line) - sphere(&line)[3]).abs() < 1e-6);
    }

    /// Exact CPU mirror of `leaf_kept` in `shaders/leaf.wgsl`.
    fn cpu_leaf_kept(across: f32) -> f32 {
        let r = (across / 2.0).clamp(0.0, 1.0);
        r * r
    }

    /// Exact CPU mirror of standalone `select.wgsl` level choice and enlargement
    /// at depth `d` for a leaf at scale `1.0` (`emerge_coeff = 0.0`, `prefix = 1.0`).
    fn standalone_select(
        elem: &Element,
        radius_for_thin: f32,
        ppm: f32,
        depth: f32,
    ) -> (usize, f32, f32) {
        let px = ppm / depth;
        let kept = cpu_leaf_kept(2.0 * radius_for_thin * px);
        let enlarge = 1.0 / kept.max(1e-4).sqrt();
        let mut chosen = elem.levels.len().saturating_sub(1);
        for (i, lvl) in elem.levels.iter().enumerate() {
            if (lvl.deviation as f32) * enlarge * px < 0.5 {
                chosen = i;
                break;
            }
        }
        (chosen, kept, enlarge)
    }

    #[test]
    fn thin_radius_keeps_broadleaves_exact_and_prevents_conifer_subpixel_dropout() {
        use telperion_core::pipeline::{self, Request};
        use telperion_core::presets::Preset;

        let build_elem = |preset: Preset| {
            let mut f = preset.parameters();
            f.age = 20.0;
            f.skeleton.seed = 1;
            pipeline::build(
                &f,
                Request {
                    leaves: true,
                    ..Request::default()
                },
            )
            .expect("preset builds")
            .outputs
            .element
            .expect("preset element")
        };

        // ALL 7 non-needle broadleaf & palm presets (`section_roundness == 0`)
        // must keep `thin_radius == sphere.w` and identical `(level, kept, enlarge)`
        // across the entire 5..300 m sweep.
        let ppm = pixels_per_metre(1080.0, 45.0) as f32;
        for preset in [
            Preset::Ordinary,
            Preset::OregonWhiteOak,
            Preset::EuropeanBeech,
            Preset::SilverBirch,
            Preset::DatePalm,
            Preset::Telperion,
            Preset::Laurelin,
        ] {
            let elem = build_elem(preset);
            let r_sphere = sphere(&elem)[3];
            let r_thin = thin_radius(&elem);
            assert!(
                (r_thin - r_sphere).abs() < 1e-6,
                "{preset:?}: protected broadleaf/palm thin_radius {r_thin} drifted from sphere.w {r_sphere}"
            );
            for &depth in &[5.0_f32, 15.0, 30.0, 50.0, 100.0, 200.0, 300.0] {
                let old = standalone_select(&elem, r_sphere, ppm, depth);
                let new = standalone_select(&elem, r_thin, ppm, depth);
                assert_eq!(
                    old, new,
                    "{preset:?} at {depth} m: selection/thinning changed ({old:?} -> {new:?})"
                );
            }
        }

        // NorwaySpruce: compare old `sphere.w` thinning vs new `thin_radius` across 5..300 m,
        // including phase-averaged screen-space raster coverage against the woody twig axis.
        let spruce = build_elem(Preset::NorwaySpruce);
        let r_sphere = sphere(&spruce)[3];
        let r_thin = thin_radius(&spruce);
        assert!(
            r_thin < r_sphere * 0.5,
            "slender spruce thin_radius {r_thin} should track minor axis below sphere.w {r_sphere}"
        );

        let l0_slice = &spruce.level_indices
            [spruce.levels[0].indices.start as usize..spruce.levels[0].indices.end as usize];
        let (mut l0_xmin, mut l0_xmax) = (f64::INFINITY, f64::NEG_INFINITY);
        for &idx in l0_slice {
            let x = spruce.positions[idx as usize].x;
            l0_xmin = l0_xmin.min(x);
            l0_xmax = l0_xmax.max(x);
        }
        let l0_width_x = (l0_xmax - l0_xmin) as f32;

        // True fine-shoot Y span for the central woody twig ribbon.
        let (twig_y0_m, twig_y1_m) =
            spruce
                .indices
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &idx| {
                    let y = spruce.positions[idx as usize].y;
                    (lo.min(y), hi.max(y))
                });
        // Rasterize the actual selected + enlarged standalone shoot geometry against
        // the `ribbon.wgsl` 1.2 mm woody twig ribbon (45 deg oblique view), using
        // continuous stratified integration over the unscaled twig ribbon so
        // discarded shoots (`enlarge == 0`) and subpixel ribbons are exact.
        let raster_green_and_wood = |lvl: usize, depth: f32, enlarge: f32| -> (f64, f64) {
            let px_per_m = f64::from(ppm / depth);
            // Exact `ribbon.wgsl` half-width for a 1.2 mm twig (`fine = true`).
            let near = {
                let t = ((px_per_m - 25.0) / 40.0).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            let w_rad = {
                let t = ((0.0012 * px_per_m - 0.02) / 0.028).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            let weight = near * w_rad;
            let twig_half_px =
                (0.0012 + (0.0012_f64.max(0.46 / px_per_m) - 0.0012) * weight) * px_per_m;
            let y0_wood = twig_y0_m * px_per_m;
            let y1_wood = twig_y1_m * px_per_m;
            let full_wood = (2.0 * twig_half_px) * (y1_wood - y0_wood).max(0.0);
            if enlarge <= 0.0 {
                return (0.0, full_wood);
            }

            let slice = &spruce.level_indices[spruce.levels[lvl].indices.start as usize
                ..spruce.levels[lvl].indices.end as usize];
            let inv_sqrt2 = std::f64::consts::FRAC_1_SQRT_2;
            let mut u_min = f64::INFINITY;
            let mut u_max = f64::NEG_INFINITY;
            let mut y_min = f64::INFINITY;
            let mut y_max = f64::NEG_INFINITY;
            let tris: Vec<[(f64, f64); 3]> = slice
                .chunks_exact(3)
                .map(|tri| {
                    [tri[0], tri[1], tri[2]].map(|idx| {
                        let p = spruce.positions[idx as usize];
                        let u = (p.x + p.z) * inv_sqrt2 * f64::from(enlarge) * px_per_m;
                        let y = p.y * f64::from(enlarge) * px_per_m;
                        u_min = u_min.min(u);
                        u_max = u_max.max(u);
                        y_min = y_min.min(y);
                        y_max = y_max.max(y);
                        (u, y)
                    })
                })
                .collect();
            let hit_tri = |pu: f64, py: f64| -> bool {
                for &[(ax, ay), (bx, by), (cx, cy)] in &tris {
                    if pu < ax.min(bx).min(cx)
                        || pu > ax.max(bx).max(cx)
                        || py < ay.min(by).min(cy)
                        || py > ay.max(by).max(cy)
                    {
                        continue;
                    }
                    let a2 = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
                    if a2.abs() < 1e-12 {
                        continue;
                    }
                    let inv = 1.0 / a2;
                    let w0 = ((bx - pu) * (cy - py) - (by - py) * (cx - pu)) * inv;
                    let w1 = ((cx - pu) * (ay - py) - (cy - py) * (ax - pu)) * inv;
                    if w0 >= -1e-9 && w1 >= -1e-9 && (1.0 - w0 - w1) >= -1e-9 {
                        return true;
                    }
                }
                false
            };

            let iu0 = (u_min - 1.0).floor() as i32;
            let iu1 = (u_max + 1.0).ceil() as i32;
            let iy0 = (y_min - 1.0).floor() as i32;
            let iy1 = (y_max + 1.0).ceil() as i32;
            let phases = 8;
            let mut g_hits = 0.0_f64;
            for py_p in 0..phases {
                let oy = (py_p as f64 + 0.5) / phases as f64;
                for pu_p in 0..phases {
                    let ou = (pu_p as f64 + 0.5) / phases as f64;
                    for iy in iy0..=iy1 {
                        let py = iy as f64 + oy;
                        for iu in iu0..=iu1 {
                            let pu = iu as f64 + ou;
                            if hit_tri(pu, py) {
                                g_hits += 1.0;
                            }
                        }
                    }
                }
            }
            let g_px = g_hits / (phases * phases) as f64;

            let (wu, wy) = (16usize, 32usize);
            let mut uncovered = 0usize;
            for iy in 0..wy {
                let py = y0_wood + (iy as f64 + 0.5) / wy as f64 * (y1_wood - y0_wood);
                for iu in 0..wu {
                    let pu = -twig_half_px + (iu as f64 + 0.5) / wu as f64 * (2.0 * twig_half_px);
                    if !hit_tri(pu, py) {
                        uncovered += 1;
                    }
                }
            }
            let w_px = full_wood * (uncovered as f64 / (wu * wy) as f64);
            (g_px, w_px)
        };

        println!("--- Standalone NorwaySpruce multi-distance thinning & raster coverage (1080p, 45 deg FOV) ---");
        let mut prev_level = usize::MAX;
        for &depth in &[5.0_f32, 15.0, 30.0, 50.0, 100.0, 200.0, 300.0] {
            let px = ppm / depth;
            let (old_lvl, old_kept, old_enlarge) = standalone_select(&spruce, r_sphere, ppm, depth);
            let (new_lvl, new_kept, new_enlarge) = standalone_select(&spruce, r_thin, ppm, depth);
            let old_l0_px = l0_width_x * old_enlarge * px;
            let new_l0_px = l0_width_x * new_enlarge * px;
            let area_product = new_kept * new_enlarge * new_enlarge;
            let (g_kept, w_kept) = raster_green_and_wood(new_lvl, depth, new_enlarge);
            let (_, w_drop) = raster_green_and_wood(new_lvl, depth, 0.0);
            let exp_green = f64::from(new_kept) * g_kept;
            let exp_wood = f64::from(new_kept) * w_kept + f64::from(1.0 - new_kept) * w_drop;
            let green_share = if exp_green + exp_wood > 0.0 {
                exp_green / (exp_green + exp_wood)
            } else {
                0.0
            };
            let ideal_px = 0.001568 * f64::from(px) * f64::from(px);
            println!(
                "  d={depth:5.0} m: OLD L{old_lvl} kept={old_kept:.3} L0w={old_l0_px:.2}px | NEW L{new_lvl} kept={new_kept:.3} enl={new_enlarge:.2}x L0w={new_l0_px:.2}px exp_green={exp_green:.4}px (ideal={ideal_px:.4}px) exp_wood={exp_wood:.4}px share={:.1}% area={area_product:.3}",
                green_share * 100.0
            );
            // Level selection must be monotonically non-increasing (never bounce back L0 -> L1).
            assert!(
                new_lvl <= prev_level,
                "at {depth} m LOD bounced upward from L{prev_level} to L{new_lvl}"
            );
            prev_level = new_lvl;
            // Exact optical-area conservation (`kept * enlarge^2 == 1.0`).
            assert!(
                (area_product - 1.0).abs() < 1e-4,
                "at {depth} m crown optical area drifted: {area_product}"
            );
            // Surviving L0 silhouette width stays well above subpixel dropout across 5..300 m.
            assert!(
                new_l0_px >= 0.75,
                "at {depth} m L0 silhouette width {new_l0_px:.2} px dropped below 0.75 px"
            );
            // Expected retained green pixel coverage stays well above 50% of ideal projected area
            // through 200 m and 300 m (no subpixel blackout!).
            assert!(
                exp_green >= ideal_px * 0.50,
                "at {depth} m expected green {exp_green:.4} px < 50% of ideal ({ideal_px:.4} px)"
            );
            // Green-vs-wood share remains green-dominant at every distance (5..300 m),
            // including continuous subpixel wood integration for discarded shoots.
            let min_share = if (depth - 30.0).abs() < 1.0 {
                0.50
            } else if depth >= 50.0 {
                0.70
            } else {
                0.60
            };
            assert!(
                green_share >= min_share,
                "at {depth} m standalone green share {:.1}% < {:.0}% (exp_green={exp_green:.4}, exp_wood={exp_wood:.4})",
                green_share * 100.0,
                min_share * 100.0
            );
            if depth >= 30.0 {
                assert_eq!(new_lvl, 0, "at {depth} m spruce should be on L0");
            }
        }
    }

    #[test]
    fn flower_lod_levels_state_their_triangles_and_draw_distances() {
        use telperion_core::foliage::WITHERED;
        use telperion_core::pipeline::{self, Request};
        use telperion_core::presets::Preset;

        // Keep the CPU distance rule locked to `select.wgsl`'s `THRESHOLD` and
        // `drawn = scale / sqrt(kept)` (`select.wgsl:93-95, 130-168`).
        const DEVIATION_THRESHOLD: f64 = 0.5;
        assert!(
            include_str!("../shaders/select.wgsl").contains("const THRESHOLD: f32 = 0.5;"),
            "select.wgsl THRESHOLD changed; update DEVIATION_THRESHOLD"
        );
        let height = 1080.0;
        let fov = crate::FIELD_OF_VIEW;
        let ppm = pixels_per_metre(height, fov);

        // Exact mirror of `select.wgsl`'s drawn scale at depth `d`:
        // - unit (`rachis > 0`): `reach = rachis + pedicel + sphere.w`,
        //   `kept = leaf_kept(2 * reach * ppm / d)`, `drawn = scale / sqrt(kept)`
        // - !unit (`rachis == 0`): `thin_r = thin_radius(elem) * scale`,
        //   `kept = leaf_kept(2 * thin_r * ppm / d)`, `drawn = scale / sqrt(kept)`
        let drawn_at = |elem: &Element, rachis: f64, pedicel: f64, scale: f64, depth: f64| -> f64 {
            let px = ppm / depth;
            let across = if rachis > 0.0 {
                let reach = rachis + pedicel + f64::from(sphere(elem)[3]);
                2.0 * reach * px
            } else {
                let thin_r = f64::from(thin_radius(elem)) * scale;
                2.0 * thin_r * px
            };
            let kept = f64::from(cpu_leaf_kept(across as f32));
            if kept <= 0.0 {
                f64::INFINITY
            } else {
                scale / kept.sqrt()
            }
        };

        // Minimum depth where `deviation * drawn(depth) * (ppm / depth) < THRESHOLD`.
        // When `kept == 1.0`, `drawn == scale` so the crossing is `deviation * scale * ppm / THRESHOLD`.
        // Once `kept < 1.0`, thinning enlargement cancels `1 / depth`, leaving a constant
        // screen error: if that floor reaches `THRESHOLD`, this level is never chosen.
        let level_from_distance =
            |elem: &Element, rachis: f64, pedicel: f64, deviation: f64, scale: f64| -> f64 {
                if deviation == 0.0 {
                    return 0.0;
                }
                let thinning_floor = if rachis > 0.0 {
                    let reach = rachis + pedicel + f64::from(sphere(elem)[3]);
                    deviation * scale / reach
                } else {
                    deviation / f64::from(thin_radius(elem))
                };
                if thinning_floor >= DEVIATION_THRESHOLD {
                    return f64::INFINITY;
                }
                deviation * scale * ppm / DEVIATION_THRESHOLD
            };

        // Each flowering shipped preset's floret levels (coarsest first, skipping
        // the rachis levels at deviation >= 1e20): (exact triangles, max metres
        // from which that level is drawn at 1080p, 38 deg FOV, at unit scale and
        // at the preset's largest placed floret scale). Raising any level's
        // deviation or enlarging placed florets pushes heavier levels farther out.
        let expected: &[(Preset, &str, f64, &[(usize, f64)])] = &[
            (
                Preset::YoshinoCherry,
                "yoshino-cherry",
                1.08,
                &[
                    (27, 8.9),
                    (37, 7.1),
                    (47, 4.8),
                    (63, 2.4),
                    (182, 0.95),
                    (692, 0.0),
                ],
            ),
            (
                Preset::Telperion,
                "telperion",
                1.21,
                &[(27, 184.0), (47, 42.0), (63, 21.2), (180, 10.8), (690, 0.0)],
            ),
            (
                Preset::Laurelin,
                "laurelin",
                1.43,
                &[(29, 187.0), (53, 95.0), (71, 49.0), (184, 28.0), (796, 0.0)],
            ),
        ];

        let mut reports = Vec::new();
        for &(preset, id, max_scale_bound, spec) in expected {
            let mut f = preset.parameters();
            f.age = 2.0;
            f.skeleton.seed = 1;
            f.bloom.flowering = 1.0;
            let bloom = f.applied().bloom;
            let organ = pipeline::build(&f, Request::drawn())
                .expect(id)
                .outputs
                .organ
                .expect(id);
            let max_scale = organ
                .instances
                .leaves
                .iter()
                .filter(|leaf| leaf[2] & WITHERED == 0)
                .map(|leaf| organ.instances.reference.scale(*leaf))
                .fold(0.0_f64, f64::max);
            assert!(max_scale > 0.0, "{id}: no placed florets");
            let floret_levels: Vec<(usize, f64)> = organ
                .element
                .levels
                .iter()
                .filter(|l| l.deviation < 1e20)
                .map(|l| ((l.indices.end - l.indices.start) as usize / 3, l.deviation))
                .collect();

            let mut faults = Vec::new();
            if max_scale > max_scale_bound {
                faults.push(format!(
                    "{id}: max placed floret scale {max_scale:.3}x past {max_scale_bound:.2}x"
                ));
            }
            if floret_levels.len() != spec.len() {
                faults.push(format!(
                    "{id}: expected {} floret levels, got {}",
                    spec.len(),
                    floret_levels.len()
                ));
            }

            let levels: Vec<(usize, f64, f64)> = floret_levels
                .iter()
                .map(|&(tris, dev)| {
                    let unit_m =
                        level_from_distance(&organ.element, bloom.rachis, bloom.pedicel, dev, 1.0);
                    let placed_m = level_from_distance(
                        &organ.element,
                        bloom.rachis,
                        bloom.pedicel,
                        dev,
                        max_scale,
                    );
                    (tris, unit_m, placed_m)
                })
                .collect();

            let table: Vec<String> = levels
                .iter()
                .enumerate()
                .map(|(i, &(tris, unit_m, placed_m))| {
                    let until = if i == 0 {
                        "inf".to_owned()
                    } else {
                        format!("{:.2} m", levels[i - 1].1)
                    };
                    format!(
                        "  L{i}: {tris} tris, unit {unit_m:.2} m..{until}, max-placed ({max_scale:.2}x) from {placed_m:.2} m"
                    )
                })
                .collect();

            for (i, (&(got_tris, unit_m, placed_m), &(exp_tris, max_unit_m))) in
                levels.iter().zip(spec.iter()).enumerate()
            {
                if got_tris != exp_tris {
                    faults.push(format!(
                        "{id} L{i}: triangle count {got_tris} != expected {exp_tris}"
                    ));
                }
                if unit_m > max_unit_m {
                    let heavier = levels
                        .get(i + 1)
                        .map(|(t, _, _)| {
                            format!(" (draws {t}-tri L{} out to {unit_m:.2} m)", i + 1)
                        })
                        .unwrap_or_default();
                    faults.push(format!(
                        "{id} L{i} ({got_tris} tris): drawn from {unit_m:.2} m, past {max_unit_m:.2} m{heavier}"
                    ));
                }
                let max_placed_m = max_unit_m * max_scale_bound;
                if placed_m > max_placed_m {
                    faults.push(format!(
                        "{id} L{i} ({got_tris} tris, {max_scale:.2}x placed): drawn from {placed_m:.2} m, past {max_placed_m:.2} m"
                    ));
                }
                // Cross-check the shader mirror on both sides of the non-unit switch distance.
                if placed_m > 0.0 && placed_m.is_finite() {
                    let dev = floret_levels[i].1;
                    let near_err =
                        dev * drawn_at(
                            &organ.element,
                            bloom.rachis,
                            bloom.pedicel,
                            max_scale,
                            placed_m * 0.99,
                        ) * (ppm / (placed_m * 0.99));
                    let far_err =
                        dev * drawn_at(
                            &organ.element,
                            bloom.rachis,
                            bloom.pedicel,
                            max_scale,
                            placed_m * 1.01,
                        ) * (ppm / (placed_m * 1.01));
                    assert!(
                        near_err >= DEVIATION_THRESHOLD && far_err < DEVIATION_THRESHOLD,
                        "{id} L{i} ({max_scale:.2}x): shader mirror did not switch at {placed_m:.2} m (near={near_err:.4}, far={far_err:.4})"
                    );
                }
            }
            if !faults.is_empty() {
                reports.push(format!(
                    "{id} flower LOD table failed:\n{}\nActual ladder (1080p, {fov} deg FOV):\n{}",
                    faults.join("\n"),
                    table.join("\n"),
                ));
            }
        }
        assert!(reports.is_empty(), "{}", reports.join("\n\n"));
    }
}
