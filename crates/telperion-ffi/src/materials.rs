//! Runtime Path B procedural PBR map synthesis and unified material parameters
//! for `telperion-ffi` (backed by `telperion-materials`).

use crate::{ffi_guard, ffi_value, mesh::TelperionMesh, TelperionStatus};
use telperion_core::material::MaterialParams;
use telperion_materials::{
    cpu::{bake_bark_maps, bake_leaf_maps, BakedMapPair},
    CANONICAL_EDGE,
};

pub struct TelperionBakedMaps {
    pair: BakedMapPair,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionBakedMapsView {
    pub edge: u32,
    pub mip_count: u32,
    pub param_hash: u64,
    pub total_bytes: u32,
    pub atlas_a: *const u8,
    pub atlas_b: *const u8,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionUnifiedMaterialParams {
    pub bark_param_hash: u64,
    pub leaf_param_hash: u64,
    pub ridge_scale: f32,
    pub plate_scale: f32,
    pub furrow_strength: f32,
    pub mature_furrow_strength: f32,
    pub mature_radius: f32,
    pub mature_span: f32,
    pub upper_bark_height: f32,
    pub upper_bark_span: f32,
    pub depth_strength: f32,
    pub directional_occlusion: f32,
    pub cavity_strength: f32,
    pub bark_roughness: f32,
    pub roughness_detail: f32,
    pub bark_grain_scale: f32,
    pub bark_grain_strength: f32,
    pub bark_mottle_scale: f32,
    pub bark_mottle_strength: f32,
    pub bark_sky_occlusion: f32,
    pub bark_reflectance: f32,
    pub lenticel_strength: f32,
    pub lenticel_length: f32,
    pub lenticel_density: f32,
    pub lenticel_tint: f32,
    pub peel_curl: f32,
    pub lichen_rgb: [f32; 3],
    pub lichen_strength: f32,
    pub fissure_rgb: [f32; 3],
    pub fissure_strength: f32,
    pub crest_rgb: [f32; 3],
    pub crest_strength: f32,
    pub weathering_rgb: [f32; 3],
    pub weathering_strength: f32,
    pub orientation_rgb: [f32; 3],
    pub orientation_strength: f32,
    pub leaf_front_rgb: [f32; 3],
    pub leaf_back_rgb: [f32; 3],
    pub leaf_dead_rgb: [f32; 3],
    pub leaf_dead_progress: f32,
    pub leaf_transmission_rgb: [f32; 3],
    pub leaf_transmission_strength: f32,
    pub leaf_diffuse_transmission: f32,
    pub leaf_thickness: f32,
    pub leaf_cuticle_gloss: f32,
    pub leaf_sheen: f32,
    pub leaf_reflectance: f32,
    pub leaf_margin_rgb: [f32; 3],
    pub leaf_margin_width: f32,
    pub leaf_mottle_strength: f32,
    pub leaf_interior_darkening: f32,
    pub leaf_crown_shade: f32,
    pub leaf_hue_low: f32,
    pub leaf_hue_high: f32,
    pub leaf_brightness_low: f32,
    pub leaf_brightness_high: f32,
    pub petal_rgb: [f32; 3],
}

impl TelperionUnifiedMaterialParams {
    pub(crate) fn from_material(
        m: &MaterialParams,
        autumn_progress: f32,
        bark_param_hash: u64,
        leaf_param_hash: u64,
    ) -> Self {
        Self {
            bark_param_hash,
            leaf_param_hash,
            ridge_scale: m.ridge_scale as f32,
            plate_scale: m.plate_scale as f32,
            furrow_strength: m.furrow_strength as f32,
            mature_furrow_strength: m.mature_furrow_strength as f32,
            mature_radius: m.mature_radius as f32,
            mature_span: m.mature_span as f32,
            upper_bark_height: m.upper_bark_height as f32,
            upper_bark_span: m.upper_bark_span as f32,
            depth_strength: m.depth_strength as f32,
            directional_occlusion: m.directional_occlusion as f32,
            cavity_strength: m.cavity_strength as f32,
            bark_roughness: m.bark_roughness as f32,
            roughness_detail: m.roughness_detail as f32,
            bark_grain_scale: m.bark_grain_scale as f32,
            bark_grain_strength: m.bark_grain_strength as f32,
            bark_mottle_scale: m.bark_mottle_scale as f32,
            bark_mottle_strength: m.bark_mottle_strength as f32,
            bark_sky_occlusion: m.sky_occlusion_strength as f32,
            bark_reflectance: m.bark_reflectance as f32,
            lenticel_strength: m.lenticel_strength as f32,
            lenticel_length: m.lenticel_length as f32,
            lenticel_density: m.lenticel_density as f32,
            lenticel_tint: m.lenticel_tint as f32,
            peel_curl: m.peel_curl as f32,
            lichen_rgb: [
                m.lichen_red as f32,
                m.lichen_green as f32,
                m.lichen_blue as f32,
            ],
            lichen_strength: m.lichen_strength as f32,
            fissure_rgb: [
                m.fissure_red as f32,
                m.fissure_green as f32,
                m.fissure_blue as f32,
            ],
            fissure_strength: m.fissure_strength as f32,
            crest_rgb: [
                m.crest_red as f32,
                m.crest_green as f32,
                m.crest_blue as f32,
            ],
            crest_strength: m.crest_strength as f32,
            weathering_rgb: [
                m.weathering_red as f32,
                m.weathering_green as f32,
                m.weathering_blue as f32,
            ],
            weathering_strength: m.weathering_strength as f32,
            orientation_rgb: [
                m.orientation_red as f32,
                m.orientation_green as f32,
                m.orientation_blue as f32,
            ],
            orientation_strength: m.orientation_strength as f32,
            leaf_front_rgb: [
                m.leaf_front_red as f32,
                m.leaf_front_green as f32,
                m.leaf_front_blue as f32,
            ],
            leaf_back_rgb: [
                m.leaf_back_red as f32,
                m.leaf_back_green as f32,
                m.leaf_back_blue as f32,
            ],
            leaf_dead_rgb: [
                m.leaf_dead_red as f32,
                m.leaf_dead_green as f32,
                m.leaf_dead_blue as f32,
            ],
            leaf_dead_progress: autumn_progress.clamp(0.0, 1.0),
            leaf_transmission_rgb: [
                m.transmission_red as f32,
                m.transmission_green as f32,
                m.transmission_blue as f32,
            ],
            leaf_transmission_strength: m.transmission_strength as f32,
            leaf_diffuse_transmission: m.diffuse_transmission as f32,
            leaf_thickness: m.thickness as f32,
            leaf_cuticle_gloss: m.cuticle_gloss as f32,
            leaf_sheen: m.leaf_sheen as f32,
            leaf_reflectance: m.leaf_reflectance as f32,
            leaf_margin_rgb: [
                m.margin_red as f32,
                m.margin_green as f32,
                m.margin_blue as f32,
            ],
            leaf_margin_width: m.margin_width as f32,
            leaf_mottle_strength: m.blade_mottle_strength as f32,
            leaf_interior_darkening: m.interior_darkening as f32,
            leaf_crown_shade: m.crown_shade as f32,
            leaf_hue_low: m.hue_range_low as f32,
            leaf_hue_high: m.hue_range_high as f32,
            leaf_brightness_low: m.brightness_range_low as f32,
            leaf_brightness_high: m.brightness_range_high as f32,
            petal_rgb: [
                m.bloom_front_red as f32,
                m.bloom_front_green as f32,
                m.bloom_front_blue as f32,
            ],
        }
    }
}

fn resolve_edge(resolution: u32) -> crate::FfiResult<u32> {
    let edge = if resolution == 0 {
        CANONICAL_EDGE
    } else {
        resolution
    };
    if !edge.is_power_of_two() || !(16..=2048).contains(&edge) {
        return Err((
            TelperionStatus::ErrInvalidArg,
            format!("resolution must be 0 or a power of two in [16, 2048], got {resolution}"),
        ));
    }
    Ok(edge)
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_params` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_material_params(
    mesh: *const TelperionMesh,
    out_params: *mut TelperionUnifiedMaterialParams,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_params.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_params is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_params = m.unified_material;
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_maps` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_bake_bark_maps(
    mesh: *const TelperionMesh,
    resolution: u32,
    include_mips: u32,
    out_maps: *mut *mut TelperionBakedMaps,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_maps.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_maps is null".into(),
            ));
        }
        let edge = resolve_edge(resolution)?;
        let m = unsafe { &*mesh };
        let pair = bake_bark_maps(&m.bark_bake_inputs, edge, include_mips != 0);
        let handle = Box::into_raw(Box::new(TelperionBakedMaps { pair }));
        unsafe {
            *out_maps = handle;
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_maps` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_bake_leaf_maps(
    mesh: *const TelperionMesh,
    resolution: u32,
    include_mips: u32,
    out_maps: *mut *mut TelperionBakedMaps,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_maps.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_maps is null".into(),
            ));
        }
        let edge = resolve_edge(resolution)?;
        let m = unsafe { &*mesh };
        let pair = bake_leaf_maps(&m.leaf_bake_inputs, edge, include_mips != 0);
        let handle = Box::into_raw(Box::new(TelperionBakedMaps { pair }));
        unsafe {
            *out_maps = handle;
        }
        Ok(())
    })
}

/// # Safety
/// `maps` must be null or a valid `TelperionBakedMaps` handle; `out_view` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_baked_maps_view(
    maps: *const TelperionBakedMaps,
    out_view: *mut TelperionBakedMapsView,
) -> TelperionStatus {
    ffi_guard(|| {
        if maps.is_null() || out_view.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "maps or out_view is null".into(),
            ));
        }
        let m = unsafe { &*maps };
        unsafe {
            *out_view = TelperionBakedMapsView {
                edge: m.pair.edge,
                mip_count: m.pair.mip_count,
                param_hash: m.pair.param_hash,
                total_bytes: m.pair.atlas_a.len() as u32,
                atlas_a: m.pair.atlas_a.as_ptr(),
                atlas_b: m.pair.atlas_b.as_ptr(),
            };
        }
        Ok(())
    })
}

/// # Safety
/// `maps` must be null or a live handle returned by `telperion_bake_*_maps` and not freed twice.
#[no_mangle]
pub unsafe extern "C" fn telperion_baked_maps_free(maps: *mut TelperionBakedMaps) {
    let _ = ffi_value((), || {
        if !maps.is_null() {
            unsafe {
                drop(Box::from_raw(maps));
            }
        }
    });
}

/// Separate query to preserve the material v2 output size.
/// # Safety
/// `mesh` must be null or a valid handle and `out` null or writable for one float.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_leaf_back_pubescence(
    mesh: *const TelperionMesh,
    out: *mut f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "mesh or out is null".into()));
        }
        unsafe { *out = (*mesh).leaf_back_pubescence };
        Ok(())
    })
}

/// Separate query to preserve the material v2 output size.
/// # Safety
/// `mesh` must be null or a valid handle and `out` null or writable for four floats.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_leaf_phase(
    mesh: *const TelperionMesh,
    out: *mut [f32; 4],
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "mesh or out is null".into()));
        }
        unsafe { *out = (*mesh).leaf_phase };
        Ok(())
    })
}

/// Separate query to preserve the material v2 output size.
/// # Safety
/// `mesh` must be null or a valid handle and `out` null or writable for two floats.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_blade_variation(
    mesh: *const TelperionMesh,
    out: *mut [f32; 2],
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "mesh or out is null".into()));
        }
        unsafe { *out = (*mesh).blade_variation };
        Ok(())
    })
}

/// Separate query to preserve the material v2 output size.
/// # Safety
/// `mesh` must be null or a valid handle and `out` null or writable for four floats.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_leaf_pose_params(
    mesh: *const TelperionMesh,
    out: *mut [f32; 4],
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "mesh or out is null".into()));
        }
        unsafe { *out = (*mesh).leaf_pose_params };
        Ok(())
    })
}

/// Separate query to preserve the material v2 output size.
/// # Safety
/// `mesh` must be null or a valid handle and `out` null or writable for sixteen floats.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_exfoliation(
    mesh: *const TelperionMesh,
    out: *mut [[f32; 4]; 4],
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "mesh or out is null".into()));
        }
        unsafe { *out = (*mesh).shedding };
        Ok(())
    })
}

/// Separate query to preserve the material v2 output size.
/// # Safety
/// `mesh` must be null or a valid handle and `out` null or writable for four floats.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_inner_bark(
    mesh: *const TelperionMesh,
    out: *mut [f32; 4],
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "mesh or out is null".into()));
        }
        unsafe { *out = (*mesh).inner_bark };
        Ok(())
    })
}

/// Separate query to preserve the material v2 output size.
/// # Safety
/// `mesh` must be null or a valid handle and `out` null or writable for eighty floats.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_bark_rows(
    mesh: *const TelperionMesh,
    out: *mut [[f32; 4]; 20],
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "mesh or out is null".into()));
        }
        unsafe { *out = (*mesh).bark_rows };
        Ok(())
    })
}
