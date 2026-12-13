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
    /// by `leaf_kept` while `sphere.w` stays the true bounding sphere radius
    /// for frustum culling; `.yzw` reserved.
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

/// The element's bounding sphere at the origin: the centre of its extent, and
/// the furthest vertex from that centre.
pub fn sphere(element: &Element) -> [f32; 4] {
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
    let centre = (min + max) * 0.5;
    let radius = element
        .positions
        .iter()
        .fold(0.0_f64, |far, p| far.max(p.distance_squared(centre)))
        .sqrt();
    point(centre, radius)
}

/// Characteristic radius used for area-preserving distance thinning
/// (`leaf_kept` in `leaf.wgsl`).
///
/// Compact elements whose middle AABB extent `e1 >= R` (aspect `2R / e1 <= 2`,
/// covering broadleaves such as oak, beech, Ordinary, Telperion and Laurelin)
/// keep their exact bounding-sphere radius `R`. Slender elements (`e1 < R`,
/// such as conifer needle shoots with ~5:1 aspect) track `e1` continuously
/// via `R * s * (0.60 + 0.40 * s)` (`s = (e1 / R).clamp(0, 1)`) so kept
/// silhouettes enlarge in area-preserving proportion before dropping deep
/// below 1 px into subpixel rasterization dropout. Clamped above `2.2 * d0`
/// (capped at `R`) when `levels[0]` has positive deviation `d0` so thinning
/// enlargement never bounces a coarsest-level leaf back to a finer LOD.
pub fn thin_radius(element: &Element) -> f32 {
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
        return 0.0;
    };
    let centre = (min + max) * 0.5;
    let r = element
        .positions
        .iter()
        .fold(0.0_f64, |far, p| far.max(p.distance_squared(centre)))
        .sqrt();
    if r <= 0.0 {
        return 0.0;
    }
    let mut exts = [max.x - min.x, max.y - min.y, max.z - min.z];
    exts.sort_by(f64::total_cmp);
    if exts[1] <= 0.0 {
        return r as f32;
    }
    let s = (exts[1] / r).clamp(0.0, 1.0);
    let mut tr = r * s * (0.60 + 0.40 * s);
    if let Some(coarsest) = element.levels.first() {
        if coarsest.deviation > 0.0 {
            tr = tr.max(2.2 * coarsest.deviation).min(r);
        }
    }
    tr as f32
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

        // Compact broadleaves (aspect 2R/e1 <= 2.0) keep exact bounding-sphere radius.
        for preset in [
            Preset::Ordinary,
            Preset::OregonWhiteOak,
            Preset::EuropeanBeech,
            Preset::Telperion,
            Preset::Laurelin,
        ] {
            let elem = build_elem(preset);
            let r_sphere = sphere(&elem)[3];
            let r_thin = thin_radius(&elem);
            assert!(
                (r_thin - r_sphere).abs() < 1e-6,
                "{preset:?}: compact broadleaf thin_radius {r_thin} drifted from sphere.w {r_sphere}"
            );
        }

        // SilverBirch & DatePalm stay unthinned at whole-tree distances (< 70 m).
        let ppm = pixels_per_metre(1080.0, 45.0) as f32;
        for preset in [Preset::SilverBirch, Preset::DatePalm] {
            let elem = build_elem(preset);
            let r_thin = thin_radius(&elem);
            let (_, kept_50, enlarge_50) = standalone_select(&elem, r_thin, ppm, 50.0);
            assert!(
                (kept_50 - 1.0).abs() < 1e-6 && (enlarge_50 - 1.0).abs() < 1e-6,
                "{preset:?}: unexpected thinning at 50 m (kept={kept_50}, enlarge={enlarge_50})"
            );
        }

        // NorwaySpruce: compare old `sphere.w` thinning vs new `thin_radius` across 5..300 m.
        let spruce = build_elem(Preset::NorwaySpruce);
        let r_sphere = sphere(&spruce)[3];
        let r_thin = thin_radius(&spruce);
        assert!(
            r_thin < r_sphere * 0.5,
            "slender spruce thin_radius {r_thin} should track minor axis below sphere.w {r_sphere}"
        );

        // Measure fine bounding-box minor width `e1` and Level 0 X-Y plane width.
        let (mut lo, mut hi) = (spruce.positions[0], spruce.positions[0]);
        for &idx in &spruce.indices {
            let p = spruce.positions[idx as usize];
            lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        let mut exts = [hi.x - lo.x, hi.y - lo.y, hi.z - lo.z];
        exts.sort_by(f64::total_cmp);
        let e1 = exts[1] as f32;

        let l0_slice = &spruce.level_indices
            [spruce.levels[0].indices.start as usize..spruce.levels[0].indices.end as usize];
        let (mut l0_xmin, mut l0_xmax) = (f64::INFINITY, f64::NEG_INFINITY);
        for &idx in l0_slice {
            let x = spruce.positions[idx as usize].x;
            l0_xmin = l0_xmin.min(x);
            l0_xmax = l0_xmax.max(x);
        }
        let l0_width_x = (l0_xmax - l0_xmin) as f32;

        println!("--- Standalone NorwaySpruce multi-distance thinning (1080p, 45 deg FOV) ---");
        let mut prev_level = usize::MAX;
        for &depth in &[5.0_f32, 15.0, 30.0, 50.0, 100.0, 200.0, 300.0] {
            let px = ppm / depth;
            let (old_lvl, old_kept, old_enlarge) = standalone_select(&spruce, r_sphere, ppm, depth);
            let (new_lvl, new_kept, new_enlarge) = standalone_select(&spruce, r_thin, ppm, depth);
            let old_e1_px = e1 * old_enlarge * px;
            let new_e1_px = e1 * new_enlarge * px;
            let old_l0_px = l0_width_x * old_enlarge * px;
            let new_l0_px = l0_width_x * new_enlarge * px;
            let area_product = new_kept * new_enlarge * new_enlarge;
            println!(
                "  d={depth:5.0} m: OLD L{old_lvl} kept={old_kept:.3} e1={old_e1_px:.2}px L0w={old_l0_px:.2}px | NEW L{new_lvl} kept={new_kept:.3} enl={new_enlarge:.2}x e1={new_e1_px:.2}px L0w={new_l0_px:.2}px area={area_product:.3}"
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
            // Continuous minor-axis coverage: never collapses to 0.39 px subpixel dropout!
            assert!(
                new_e1_px >= 1.25,
                "at {depth} m shoot minor width {new_e1_px:.2} px dropped below 1.25 px"
            );
            assert!(
                new_l0_px >= 0.85,
                "at {depth} m L0 silhouette width {new_l0_px:.2} px dropped below 0.85 px"
            );
            if depth >= 30.0 {
                assert_eq!(new_lvl, 0, "at {depth} m spruce should be on L0");
            }
        }
    }
}
