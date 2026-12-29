//! Resolved centimetre scales must survive the distance-series footprints.
use crate::common;
use crate::resolution;
use telperion_core::{math::Vec3, mesh, presets::Preset, surface::Curve};
use telperion_render::{render, Camera, Renderer, View, STILL_FORMAT};

/// The oaks whose trunks are read together.
const OAKS: u32 = 12;

/// The prefiltered bark's bound on the mean (see the test's last assertion).
fn bound(distance: usize) -> f64 {
    if distance == 2 {
        7.25
    } else {
        6.46
    }
}

/// The middle of the trunk so high. Trunks lean: oak 12 stands half a metre
/// beside its foot there, out of a strip about the axis (28 Dec 2026).
fn trunk_at(curve: &Curve, height: f64) -> Vec3 {
    let trunk = curve.runs.iter().find(|run| run.trunk).unwrap();
    let points = &curve.points[trunk.first as usize..(trunk.first + trunk.count) as usize];
    let above = points.iter().find(|point| point.centre.y >= height);
    Vec3 {
        y: height,
        ..above.expect("the trunk is as high").centre
    }
}

#[test]
fn resolved_scales_survive_until_the_two_pixel_boundary() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut rows = Vec::new();
    // The oak alone: the spruce's bare crown throws twig shadows over its
    // trunk at every height the series can frame, and a strip through them
    // measures shadow edges, not bark (fn-71: plain wood reads 6.2 at 2x).
    // Many oaks, their pixels taken together: one oak's trunk is thick or thin,
    // lit or shaded at the strip by chance, and of 36 alone 12 passed a bound
    // before the trunk lost its hidden rules and 16 since, with the same mean
    // at 4x, 5.75 and 5.76 (27 Dec 2026). None may stray past twice the bound.
    let preset = Preset::OregonWhiteOak;
    let mut errors = [Vec::new(), Vec::new()];
    for seed in 1..=OAKS {
        let mut family = preset.parameters();
        family.skeleton.seed = seed;
        let tree = mesh::drawn(&family).unwrap();
        renderer.submit(&tree).unwrap();
        renderer.set_material(family.material);
        for (distance, errors) in [2, 4].into_iter().zip(&mut errors) {
            let target = trunk_at(&tree.curve, 2.0);
            let camera = Camera {
                target,
                position: target
                    + Vec3::new(1.7307636095778745, 0.2967023330704928, -1.7307636095778745)
                        * distance as f64,
                field_of_view: 38.0,
                near: 0.01,
                far: 1000.0,
            };
            // A fixed physical trunk strip about the target, on the wood the clay
            // room paints there and clear of silhouette and ground, so a
            // thinner trunk than the oak's is measured on its own pixels.
            renderer.set_view(View::Clay);
            let clay = render(&mut renderer, &camera, 800, 500).unwrap();
            let strip = 400 - 100 / distance..400 + 100 / distance;
            let mask = resolution::wood_mask(&clay)
                .into_iter()
                .filter(|&(x, y)| (200..300).contains(&y) && strip.contains(&x))
                .collect::<Vec<_>>();
            assert!(
                mask.len() > 1000,
                "oak {seed} {distance}x: too little trunk: {}",
                mask.len()
            );
            renderer.set_view(View::Bare);
            let high = render(&mut renderer, &camera, 1600, 1000).unwrap();
            let low = render(&mut renderer, &camera, 800, 500).unwrap();
            let own = resolution::masked_errors(&high, &low, &mask);
            let (mean, p95) = resolution::agreement(own.clone());
            eprintln!(
                "oak {seed} {distance}x: {} pixels, mean {mean:.6}/255, p95 {p95:.2}/255",
                mask.len()
            );
            assert!(
                mean <= 2.0 * bound(distance),
                "oak {seed} {distance}x: {mean}"
            );
            errors.extend(own);
        }
    }
    for (distance, errors) in [2, 4].into_iter().zip(errors) {
        let (mean, p95) = resolution::agreement(errors);
        eprintln!("{preset:?} {distance}x together: mean {mean:.6}/255, p95 {p95:.2}/255");
        rows.push((
            format!("{preset:?} {distance}x"),
            mean,
            p95,
            bound(distance),
        ));
    }
    resolution::record("bark_distance", &rows);
    // Three code values mean at every distance again. Between fn-55 and
    // fn-71 the 4x bound stood at 3.25 (owner, 2026-09-18): the old sheen had
    // put 15% of the sun on the lit trunk and sat the frame on the tone
    // curve's shoulder, where the relief's cross-resolution error compressed
    // into fewer code values; base read 2.904, fn-55's physical highlight
    // 3.134, no highlight at all 3.167. fn-71 found the error a bias, the far
    // draw lighter than the near one reduced, and gave the far draw the shade
    // of the slopes its footprint lost; the oak reads 2.53 at 4x since.
    // Re-pinned for the prefiltered bark (owner, fn-246 FPS.md "Owner
    // decision", 2026-10-09): one shading cell a pixel, bands faded to their
    // means. Bounds are the prefilter's measured value here plus 0.5 mean
    // (p95 plus 2 where it passed the old 12). Distance to the present
    // shader's 4x truth (examples/bark_truth), present / prefilter:
    // oak 2x 2.54 / 5.70, oak 4x 4.90 / 7.14. Here the prefilter reads
    // 4.68 / 12.0 at 2x and 5.29 / 13.25 at 4x (present under 3.0 / 12).
    // On 14 Nov 2026 the 4x bounds were re-pinned by the same rule (host,
    // approved on the frames, fn-351 BARK-DISTANCE.md): no bark shader had
    // changed, but the oak's trunk at the strip thinned from 71 to 28 pixels
    // (fn-354), so the strip holds the curved stem edge to edge and reads
    // 6.00 / 16.25, its frame-to-frame shimmer within 0.5 of the full-size
    // reference's and below the 11 Nov base's. Later on 14 Nov 2026 both
    // distances were re-pinned by the same rule: the oak's sapwood rows
    // followed tree height (fn-351), the trunk at the strip widened from 55
    // to 64 pixels at 2x and from 28 to 33 at 4x, and it reads 5.20 / 13.50
    // and 6.53 / 17.25, its shimmer within 0.4 of the full-size reference's.
    // On 23 Dec 2026 they were re-pinned by the same rule, on settled stills,
    // when the oak's furrows kept their depth past 3 m instead of turning to
    // paint, and its preset took them to their whole depth: 6.73 / 24.25 at 2x
    // (3.63 / 10.25 before) and 5.44 / 16.5 at 4x (3.52 / 9.0). It is light
    // and shade, not crawl: sliding the camera, the strip shimmers 1.80 and
    // 0.99, less than its full-size reference (2.49 and 1.61) at both
    // (examples/bark_distance_frames).
    // On 27 Dec 2026 the 4x mean was re-pinned by the same rule: the oak's
    // patches of tone got as long as its plates, and it reads 5.96 (5.92
    // before). The owner accepted this bark on 27 Dec 2026. That was seed 7
    // alone; the bound now holds the twelve oaks together.
    for (fixture, mean, p95, bound) in &rows {
        let tail = if fixture.ends_with("2x") { 26.25 } else { 18.5 };
        assert!(
            mean <= bound && *p95 <= tail,
            "distance series aliases on the {fixture}: mean {mean:.4}, p95 {p95:.2}"
        );
    }
}
