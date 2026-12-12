use telperion_core::{foliage::Element, material::MaterialParams};

use crate::device::{RenderError, Result};
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub(crate) struct Anatomy {
    pub(crate) span: [f32; 4],
    pub(crate) geometry: u64,
}

/// Blade dimensions in metres, excluding the connector and independent of
/// the simplification ladder. Hand-authored elements may have no connector.
pub(crate) fn anatomy(element: &Element) -> Result<Anatomy> {
    let mut key = DefaultHasher::new();
    let mut vertices = 0..element.positions.len();
    let mut indices = 0..element.indices.len();
    if let Some(a) = &element.anatomy {
        vertices = a.vertices.clone();
        indices = a.indices.clone();
        (a.unit as u8).hash(&mut key);
        a.sections.hash(&mut key);
    }
    let invalid = || RenderError::InvalidInput("leaf anatomy outside element".into());
    let blade = element
        .positions
        .get(vertices.clone())
        .ok_or_else(invalid)?;
    element
        .indices
        .get(indices)
        .ok_or_else(invalid)?
        .hash(&mut key);
    if !element.coords.is_empty() {
        let coords = element
            .coords
            .get(2 * vertices.start..2 * vertices.end)
            .ok_or_else(invalid)?;
        bytemuck::cast_slice::<f32, u8>(coords).hash(&mut key);
    }
    let mut span = [0.; 3];
    if let Some(first) = blade.first() {
        let (mut lo, mut hi) = (*first, *first);
        for &p in blade {
            [p.x, p.y, p.z].map(f64::to_bits).hash(&mut key);
            lo.x = lo.x.min(p.x);
            lo.y = lo.y.min(p.y);
            lo.z = lo.z.min(p.z);
            hi.x = hi.x.max(p.x);
            hi.y = hi.y.max(p.y);
            hi.z = hi.z.max(p.z);
        }
        let size = hi - lo;
        span = [size.y, size.x, size.z];
    }
    Ok(Anatomy {
        geometry: key.finish(),
        span: [span[0], span[1], span[2], element.section_roundness].map(|x| x as f32),
    })
}

pub(super) fn inputs(m: &MaterialParams, anatomy: Anatomy) -> super::Inputs {
    let mut values = [0.; 12];
    values[..8].copy_from_slice(
        &[
            m.vein_scale,
            m.vein_contrast,
            m.thickness,
            m.cuticle_gloss,
            m.blade_grain_scale,
            m.blade_grain_strength,
            m.margin_width,
            m.blade_mottle_scale,
        ]
        .map(|x| x as f32),
    );
    values[8..].copy_from_slice(&anatomy.span);
    super::Inputs {
        values,
        geometry: anatomy.geometry,
    }
}
