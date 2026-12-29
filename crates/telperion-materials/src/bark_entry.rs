//! The Studio's bark at one fragment (`shaders/three_bark.wgsl`), as three.js
//! and Unreal are both given it.
use crate::wgsl::{BARK, BARK_PAPERY, CROWN_LIGHT, LENTICEL, MATERIAL_MATH, PLATES, SKIN, SMOOTH};

const ENTRY: &str = include_str!("shaders/three_bark.wgsl");

/// `tree_bark` with all it reads, `layers` being the shader of layered bark.
/// Every line of every engine is still in it (`ALONE`, `BEARER`).
pub(crate) fn source(layers: &str) -> String {
    format!(
        "{MATERIAL_MATH}\n{CROWN_LIGHT}\n{ENTRY}\n{LENTICEL}\n{BARK}\n{layers}\n{PLATES}\n{SMOOTH}\n{SKIN}\n{BARK_PAPERY}"
    )
}

/// Makes a plain texture of each texture array: an engine's material holds one
/// family's maps.
pub(crate) fn flatten(module: &mut naga::Module) {
    use naga::{Expression, TypeInner};
    let images: Vec<_> = module
        .types
        .iter()
        .map(|(handle, ty)| (handle, ty.clone()))
        .collect();
    for (handle, mut ty) in images {
        if let TypeInner::Image {
            arrayed: arrayed @ true,
            ..
        } = &mut ty.inner
        {
            *arrayed = false;
            module.types.replace(handle, ty);
        }
    }
    for (_, function) in module.functions.iter_mut() {
        for (_, expression) in function.expressions.iter_mut() {
            if let Expression::ImageSample { array_index, .. }
            | Expression::ImageLoad { array_index, .. } = expression
            {
                *array_index = None;
            }
        }
    }
}
