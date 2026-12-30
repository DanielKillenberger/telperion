//! The outline of one leaf (`telperion_core::foliage::margin`) as the alpha a
//! standard cutout material tests, for `telperion/three`, the raw arrays and an
//! exported GLB. `cpu::leaf` bakes the same outline into the renderers' maps.
use telperion_core::foliage::margin::{cuts, margin, ray_frame};

/// Texels along each side of a `leaf_mask`.
pub const MASK_EDGE: usize = 512;
/// Samples along each side of a texel the margin crosses.
const SAMPLES: usize = 4;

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
pub fn leaf_mask(outline: &[f32; 12], roundness: f32) -> Option<Vec<u8>> {
    let mut v = [roundness; 13];
    v[1..].copy_from_slice(outline);
    if cuts(&v)[3] == 0.0 {
        return None;
    }
    let step = 1.0 / MASK_EDGE as f32;
    let inside = |x: f32, y: f32| {
        let (s, side) = (x * step, 2.0 * y * step - 1.0);
        margin(s, side, &ray_frame(s, side, &v), &v)[1] >= 0.0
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
            leaf_mask(
                &[0.5, 0.7, 0.8, 5.0, depth, 0.0, 0.0, 0.0, 7.0, 1.0, 0.0, 0.0],
                0.0,
            )
            .map_or(1.0, |m| {
                m.iter().filter(|&&a| a >= 128).count() as f64 / m.len() as f64
            })
        };
        assert_eq!(area(0.0), 1.0);
        let steps = [0.0, 0.001, 0.05, 0.1, 0.4, 0.7, 1.0].map(area);
        assert!(steps[1] > 0.98, "{steps:?}");
        assert!(steps.is_sorted_by(|a, b| a >= b), "{steps:?}");
    }
}
