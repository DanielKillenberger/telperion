//! The outline of one leaf, matching `boundary` in `leaf_bake.wgsl`: the one
//! CPU description of it. `cpu::leaf` bakes it into the renderers' maps, and
//! `leaf_mask` draws it as the alpha a standard cutout material tests, for
//! `telperion/three`, the raw arrays and an exported GLB.
//!
//! `v` holds the leaf bake's twenty inputs (`LeafBakeInputs::values`): the
//! section's roundness at 11 and the outline from 12.

/// Texels along each side of a `leaf_mask`.
pub const MASK_EDGE: usize = 512;
/// Samples along each side of a texel the margin crosses.
const SAMPLES: usize = 4;

#[inline]
pub(crate) fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
pub(crate) fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub(crate) fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp01((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub(crate) fn fract(x: f32) -> f32 {
    x - x.floor()
}

#[inline]
pub(crate) fn ray_frame(s: f32, side: f32) -> [f32; 4] {
    let x = s - 0.085;
    let qx = x;
    let qy = side * 0.61 + 0.011 * (7.5 * x).sin() + 0.004 * (17.0 * x + side).sin();
    let index = (qy.atan2(qx.max(0.00001)) / 0.47).round().clamp(-3.0, 3.0);
    let angle = index * 0.47;
    let ax = angle.cos();
    let ay = angle.sin();
    let reach = 0.91 - 0.038 * index.abs() - 0.033 * index * index + 0.008 * index;
    [(qx * ax + qy * ay) / reach, qx * (-ay) + qy * ax, ax, ay]
}

#[inline]
fn tooth(along: f32, across: f32, count: f32) -> f32 {
    let phase = fract(
        along * count - 1.9 * across
            + 0.21 * (19.0 * along + across).sin()
            + 0.09 * (45.0 * along).sin(),
    );
    (phase / 0.86).min((1.0 - phase) / 0.14) * smoothstep(0.0, 1.0, count)
}

/// Lobe, ray and tooth depth, each dormant without its count, and how far
/// they cut the blade together: zero leaves it whole.
#[inline]
fn cuts(v: &[f32; 20]) -> [f32; 4] {
    let lobes = v[16] * v[15].min(1.0);
    let fan = v[17];
    let teeth = v[18] * v[19].min(1.0);
    let carrier = (10.0 * fan.max(lobes.max(teeth))).min(1.0) * (1.0 - 2.0 * v[11]).max(0.0);
    [lobes, fan, teeth, carrier]
}

/// The blade's width at `s` before lobes and teeth, one at its widest.
#[inline]
fn blade_envelope(s: f32, v: &[f32; 20]) -> f32 {
    let widest = v[12].clamp(0.05, 0.95);
    let t = (s / widest).min((1.0 - s) / (1.0 - widest));
    let exp_p = if s < widest { v[13] } else { v[14] };
    (1.5707963 * t).sin().max(0.0).powf(exp_p)
}

/// How far out the mesh under a cut blade reaches: `half_width` in the core's
/// `outline.rs`. A whole blade's coordinate is one at its own edge.
#[inline]
#[cfg(any(feature = "bake", test))]
pub(crate) fn mesh_reach(s: f32, v: &[f32; 20]) -> f32 {
    let [_, fan, _, carrier] = cuts(v);
    let axial = (1.07 * blade_envelope(s, v) + 0.025).min(1.0);
    mix(1.0, mix(axial, (4.6 * (1.0 - s)).min(1.0), fan), carrier)
}

#[inline]
fn boundary(s: f32, side: f32, ray: [f32; 4], v: &[f32; 20]) -> f32 {
    let n = v[15]; // profile.w
    let [lobes, fan, teeth, carrier] = cuts(v);
    let r = side.abs();
    if carrier == 0.0 {
        return 1.0 - s.max(r);
    }
    let envelope = blade_envelope(s, v);
    let phase = n * (s - 0.04 * r + 0.015 * (10.0 * s + side).sin() + 0.014 * side) - 0.5;
    let wave = 0.5 + 0.5 * (6.2831853 * phase).cos();
    let rounded = (1.0 - (1.0 - wave).powf(1.42) + 0.006).sqrt() - 0.077;
    let tip = 1.0 - smoothstep(0.80, 0.98, s);
    let bulb = (1.0 - (2.0 * s - 1.0).abs().powi(2)).max(0.0).sqrt();
    let contour = mix(envelope, bulb, 0.72 * lobes);
    let width = contour * (1.0 - lobes * mix(0.15, 0.84 - 0.88 * rounded, tip));
    let axial = width * (1.0 - 0.115 * teeth * tooth(s, r, v[19])) - r;
    let a = clamp01(ray[0]);
    let breadth = (0.047 + 0.106 * (3.14159265 * a.powf(0.85)).sin()) * (1.0 - 0.57 * a);
    let taper = (3.3 * (1.0 - ray[0])).min(1.0);
    let saw = tooth(a, ray[1].abs() * 3.0, v[19]);
    let finger = breadth * taper * (1.0 - 0.35 * teeth * saw) - ray[1].abs();
    let bx = s - 0.102;
    let by = 0.55 * side;
    let base = 0.102 - (bx * bx + by * by).sqrt();
    let palm = base.max(finger.min((ray[0] * 0.25).min(s - 0.055 + 0.012 * (side * 6.0).sin())));
    mix(1.0 - s.max(r), mix(axial, 3.0 * palm, fan), carrier)
}

/// How near the margin a point of the blade lies, one at the margin, and its
/// signed distance inside the drawn outline: the leaf is cut where that is
/// negative.
#[inline]
pub(crate) fn margin(s: f32, side: f32, ray: [f32; 4], v: &[f32; 20]) -> [f32; 2] {
    let edge = 1.0 - boundary(s, side, ray, v);
    [edge, 1.0 - edge + 0.1 * smoothstep(0.0, 0.5, v[11])]
}

/// The outline as one byte of alpha a texel, `MASK_EDGE` a side: `u` runs
/// along the blade from its base and `v` across it from the left margin,
/// which are an element's coordinates `(x, 0.5 + 0.5 y)`. A cutout at half
/// draws the leaf. None where nothing cuts the margin, as on a plain blade
/// or a needle: the mesh is then the outline.
///
/// A texture's coarser levels average the leaf with what is outside it. A
/// leaf that fills under half the square would average below the half and
/// vanish from afar, so the alpha outside it is not zero but the floor that
/// holds the whole square's average at the half.
pub fn leaf_mask(outline: &[f32; 8], roundness: f32) -> Option<Vec<u8>> {
    let mut v = [0.0; 20];
    v[11] = roundness;
    v[12..].copy_from_slice(outline);
    if cuts(&v)[3] == 0.0 {
        return None;
    }
    let step = 1.0 / MASK_EDGE as f32;
    let inside = |x: f32, y: f32| {
        let (s, side) = (x * step, 2.0 * y * step - 1.0);
        margin(s, side, ray_frame(s, side), &v)[1] >= 0.0
    };
    let centres: Vec<bool> = (0..MASK_EDGE * MASK_EDGE)
        .map(|i| {
            let (x, y) = (i % MASK_EDGE, i / MASK_EDGE);
            inside(x as f32 + 0.5, y as f32 + 0.5)
        })
        .collect();
    let mut share: Vec<f32> = (0..centres.len())
        .map(|i| {
            let (x, y) = (i % MASK_EDGE, i / MASK_EDGE);
            let near = |k: usize| k.saturating_sub(1)..(k + 2).min(MASK_EDGE);
            let whole = near(y).all(|b| near(x).all(|a| centres[b * MASK_EDGE + a] == centres[i]));
            if whole {
                return f32::from(u8::from(centres[i]));
            }
            let at = |k: usize| (k as f32 + 0.5) / SAMPLES as f32;
            let hits = (0..SAMPLES * SAMPLES)
                .filter(|k| inside(x as f32 + at(k % SAMPLES), y as f32 + at(k / SAMPLES)))
                .count();
            hits as f32 / (SAMPLES * SAMPLES) as f32
        })
        .collect();
    let mean = (share.iter().sum::<f32>() / share.len() as f32).min(0.5);
    let floor = ((0.5 - mean) / (1.0 - mean) * 255.0).ceil();
    // The petiole's coordinate is the base's, (0, 0), and it is never cut.
    for row in [MASK_EDGE / 2 - 1, MASK_EDGE / 2] {
        share[row * MASK_EDGE] = 1.0;
    }
    let alpha = |c: f32| (floor + (255.0 - floor) * c + 0.5) as u8;
    Some(share.into_iter().map(alpha).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{cpu::bake_leaf_maps, LeafBakeInputs};
    use telperion_core::{pipeline::executor, presets::Preset};

    /// The mask and the renderers' map of one preset's leaf, as built.
    fn drawn(p: Preset) -> (Option<Vec<u8>>, Vec<bool>) {
        let family = p.parameters();
        let e = executor::element(family.element).unwrap();
        let outline = &e.anatomy.as_ref().unwrap().outline;
        let mask = leaf_mask(outline, e.section_roundness as f32);
        let inputs = LeafBakeInputs::from_material_and_element(&family.material, &e).unwrap();
        let map = bake_leaf_maps(&inputs, MASK_EDGE as u32, false);
        let inside = map.atlas_b.chunks_exact(4).map(|t| t[2] >= 128).collect();
        (mask, inside)
    }

    #[test]
    fn the_mask_cuts_the_leaf_the_studio_draws() {
        for p in [Preset::OregonWhiteOak, Preset::JapaneseMaple] {
            let (mask, map) = drawn(p);
            let mask = mask.expect("a cut margin");
            let wrong = mask.iter().zip(&map).filter(|(a, b)| (**a >= 128) != **b);
            // A texel the margin crosses is judged by its share, the map by
            // its centre: a few of those differ, and none away from it.
            let wrong = wrong.count();
            assert!(wrong * 500 < map.len(), "{p:?}: {wrong} texels differ");
            assert!(map.iter().any(|i| !i) && map.iter().any(|i| *i));
            // The petiole reads the base's texel, and the leaf its last level.
            assert_eq!(mask[MASK_EDGE / 2 * MASK_EDGE], 255);
            let mean = mask.iter().map(|&a| f64::from(a)).sum::<f64>() / mask.len() as f64;
            assert!(mean >= 127.5, "{p:?} vanishes from afar at {mean}");
        }
        for p in [Preset::Ordinary, Preset::NorwaySpruce] {
            let (mask, map) = drawn(p);
            assert!(mask.is_none() && map.iter().all(|i| *i), "{p:?} is whole");
        }
    }

    #[test]
    fn a_margin_is_cut_by_degree() {
        let area = |depth: f32| {
            leaf_mask(&[0.5, 0.7, 0.8, 5.0, depth, 0.0, 0.0, 0.0], 0.0).map_or(1.0, |m| {
                m.iter().filter(|&&a| a >= 128).count() as f64 / m.len() as f64
            })
        };
        assert_eq!(area(0.0), 1.0);
        let steps = [0.0, 0.001, 0.05, 0.1, 0.4, 0.7, 1.0].map(area);
        assert!(steps[1] > 0.98, "{steps:?}");
        assert!(steps.is_sorted_by(|a, b| a >= b), "{steps:?}");
    }
}
