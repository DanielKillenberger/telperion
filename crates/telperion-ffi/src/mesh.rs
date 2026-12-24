//! Owned flattened wood, 3D foliage/flower elements, per-instance transforms,
//! per-vertex `limb_id` / bark maturation attributes, and collider capsules.

use crate::{
    ffi_guard, map_core_error, materials::TelperionUnifiedMaterialParams, stalk::Stalks, FfiResult,
    TelperionStatus, TELPERION_ORGAN_FLOWER, TELPERION_ORGAN_LEAF, TELPERION_ORGAN_WITHERED_BIT,
};
use telperion_core::{
    colliders,
    foliage::{enlarged, withered, BloomParams, Element, Instances},
    material::MaterialParams,
    math::Vec3,
    mesh::TreeMesh,
    motion::{MotionHierarchy, MotionRig},
    surface::{Bounds, Curve, SurfaceMesh},
    wind::WindSolver,
};
use telperion_materials::{BarkBakeInputs, LeafAnatomy, LeafBakeInputs};

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionMaterialInfo {
    pub bark_rgb: [f32; 3],
    pub leaf_rgb: [f32; 3],
    pub autumn_rgb: [f32; 3],
    pub petal_rgb: [f32; 3],
    pub autumn_progress: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionProceduralPbrInfo {
    pub bark_fissure_depth: f32,
    pub bark_furrow_freq: f32,
    pub bark_plate_aspect: f32,
    pub bark_lenticel_strength: f32,
    pub bark_lenticel_density: f32,
    pub bark_lenticel_tint: f32,
    pub bark_roughness_min: f32,
    pub bark_roughness_max: f32,
    pub bark_crevice_darken: f32,
    pub bark_crest_lighten: f32,
    pub bark_moss_strength: f32,
    pub bark_grain_strength: f32,
    pub leaf_vein_scale: f32,
    pub leaf_vein_contrast: f32,
    pub leaf_transmission: f32,
    pub leaf_transmission_rgb: [f32; 3],
    pub leaf_roughness: f32,
    pub leaf_hue_var: f32,
    pub leaf_value_var: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionWoodView {
    pub vertex_count: u32,
    pub index_count: u32,
    pub positions: *const f32,
    pub normals: *const f32,
    pub tangents: *const f32,
    pub uvs: *const f32,
    pub colors: *const f32,
    pub limb_ids: *const u32,
    pub bark_maturation: *const f32,
    pub indices: *const u32,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionElementView {
    pub vertex_count: u32,
    pub index_count: u32,
    pub positions: *const f32,
    pub normals: *const f32,
    pub uvs: *const f32,
    pub indices: *const u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionElementLod {
    pub index_offset: u32,
    pub index_count: u32,
    pub deviation_m: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionElementLodView {
    pub level_count: u32,
    pub levels: *const TelperionElementLod,
    pub total_index_count: u32,
    pub indices: *const u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionFoliageInstance {
    pub transform: [f32; 16],
    pub limb_id: u32,
    pub organ_flag: u32,
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionFoliageView {
    pub total_count: u32,
    pub leaf_count: u32,
    pub organ_count: u32,
    pub instances: *const TelperionFoliageInstance,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionCapsule {
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub radius: f32,
    pub run_id: u32,
    pub limb_id: u32,
    pub parent_capsule: u32,
    pub order: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionColliderView {
    pub count: u32,
    pub capsules: *const TelperionCapsule,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionWoodAttributesView {
    pub vertex_count: u32,
    pub radii: *const f32,
    pub sky_visibility: *const f32,
    pub has_volumetric_sky: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionFoliageAttributesView {
    pub total_count: u32,
    pub sky_visibility: *const f32,
    pub has_volumetric_sky: u32,
}

pub(crate) struct OwnedElement {
    positions: Vec<f32>,
    pub(crate) normals: Vec<f32>,
    uvs: Vec<f32>,
    indices: Vec<u32>,
    levels: Vec<TelperionElementLod>,
    level_indices: Vec<u32>,
}

pub(crate) fn ptr_or_null<T>(v: &[T]) -> *const T {
    if v.is_empty() {
        std::ptr::null()
    } else {
        v.as_ptr()
    }
}

impl OwnedElement {
    pub(crate) fn from_element(elem: &Element) -> Self {
        let vcount = elem.positions.len();
        let mut positions = Vec::with_capacity(vcount * 3);
        for p in &elem.positions {
            positions.extend_from_slice(&[p.x as f32, p.y as f32, p.z as f32]);
        }
        let mut normals_f64 = vec![0.0f64; vcount * 3];
        let accumulate = |tris: &[u32], accum: &mut [f64]| {
            for tri in tris.chunks_exact(3) {
                let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                if i0 >= vcount || i1 >= vcount || i2 >= vcount {
                    continue;
                }
                let p0 = elem.positions[i0];
                let p1 = elem.positions[i1];
                let p2 = elem.positions[i2];
                let n = (p1 - p0).cross(p2 - p0);
                for idx in [i0, i1, i2] {
                    accum[idx * 3] += n.x;
                    accum[idx * 3 + 1] += n.y;
                    accum[idx * 3 + 2] += n.z;
                }
            }
        };
        accumulate(&elem.indices, &mut normals_f64);
        if !elem.level_indices.is_empty() {
            // Coarse conifer spray ribbon cards live in `level_indices` on disjoint vertices.
            let mut coarse_normals = vec![0.0f64; vcount * 3];
            accumulate(&elem.level_indices, &mut coarse_normals);
            for idx in 0..vcount {
                let b = idx * 3;
                let l2 = normals_f64[b] * normals_f64[b]
                    + normals_f64[b + 1] * normals_f64[b + 1]
                    + normals_f64[b + 2] * normals_f64[b + 2];
                if l2 <= 1e-24 {
                    normals_f64[b] = coarse_normals[b];
                    normals_f64[b + 1] = coarse_normals[b + 1];
                    normals_f64[b + 2] = coarse_normals[b + 2];
                }
            }
        }
        // A coarser blade's edges turn out as far as the finest faces do.
        let turns = telperion_materials::frame::turns(
            &elem.positions,
            &elem.coords,
            &elem.indices,
            &elem.level_indices,
        );
        let mut normals = vec![0.0f32; vcount * 3];
        let each = normals_f64.as_chunks::<3>().0.iter().zip(turns);
        for ((src, turn), dst) in each.zip(normals.chunks_exact_mut(3)) {
            let face = Vec3::new(src[0], src[1], src[2]);
            if face.length() > 1e-12 {
                let n = (face.normalized() + turn).normalized();
                dst.copy_from_slice(&[n.x as f32, n.y as f32, n.z as f32]);
            } else {
                dst[0] = 0.0;
                dst[1] = 0.0;
                dst[2] = 1.0;
            }
        }
        let uvs = if elem.coords.len() == vcount * 2 {
            elem.coords.clone()
        } else {
            vec![0.0f32; vcount * 2]
        };
        // Expose nested LOD levels finest-first (LOD0 = finest) matching UE5 StaticMesh LOD ordering.
        let mut levels = Vec::new();
        let mut level_indices = Vec::new();
        if !elem.levels.is_empty() && !elem.level_indices.is_empty() {
            for lvl in elem.levels.iter().rev() {
                let start = lvl.indices.start as usize;
                let end = (lvl.indices.end as usize).min(elem.level_indices.len());
                if end > start && (end - start).is_multiple_of(3) {
                    let offset = level_indices.len() as u32;
                    level_indices.extend_from_slice(&elem.level_indices[start..end]);
                    levels.push(TelperionElementLod {
                        index_offset: offset,
                        index_count: (end - start) as u32,
                        deviation_m: lvl.deviation as f32,
                    });
                }
            }
        }
        if levels.is_empty() && !elem.indices.is_empty() {
            level_indices.extend_from_slice(&elem.indices);
            levels.push(TelperionElementLod {
                index_offset: 0,
                index_count: elem.indices.len() as u32,
                deviation_m: 0.0,
            });
        }
        Self {
            positions,
            normals,
            uvs,
            indices: elem.indices.clone(),
            levels,
            level_indices,
        }
    }

    fn empty() -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            indices: Vec::new(),
            levels: Vec::new(),
            level_indices: Vec::new(),
        }
    }

    fn view(&self) -> TelperionElementView {
        TelperionElementView {
            vertex_count: (self.positions.len() / 3) as u32,
            index_count: self.indices.len() as u32,
            positions: ptr_or_null(&self.positions),
            normals: ptr_or_null(&self.normals),
            uvs: ptr_or_null(&self.uvs),
            indices: ptr_or_null(&self.indices),
        }
    }

    fn lod_view(&self) -> TelperionElementLodView {
        TelperionElementLodView {
            level_count: self.levels.len() as u32,
            levels: ptr_or_null(&self.levels),
            total_index_count: self.level_indices.len() as u32,
            indices: ptr_or_null(&self.level_indices),
        }
    }
}

pub struct TelperionMesh {
    growth: Option<telperion_core::mesh::GrowthMetadata>,
    collapse_deltas: Vec<[f32; 3]>,
    // Retained for deterministic WindSolver construction matching wood/foliage limb_ids.
    pub(crate) curve: Curve,
    pub(crate) motion_rig: MotionRig,
    pub(crate) bounds: Bounds,
    // Flattened wood buffers.
    wood_positions: Vec<f32>,
    wood_normals: Vec<f32>,
    wood_tangents: Vec<f32>,
    wood_uvs: Vec<f32>,
    wood_colors: Vec<f32>,
    wood_limb_ids: Vec<u32>,
    wood_bark_maturation: Vec<f32>,
    wood_radii: Vec<f32>,
    wood_sky_visibility: Vec<f32>,
    wood_parent_contacts: Vec<f32>,
    wood_relief_shares: Vec<f32>,
    has_wood_volumetric_sky: bool,
    wood_indices: Vec<u32>,
    // Optional un-subdivided coarse wood buffers for LOD1/LOD2 when LOD0 carries
    // rest-pose baked macro bark relief (None for smooth bark / young / thin trees).
    wood_coarse: Option<crate::relief::OwnedWoodBuffers>,
    // Foliage & flower meshes + unified per-instance array.
    leaf_element: OwnedElement,
    leaf_frames: Vec<[f32; 4]>,
    leaf_pivots: Vec<[f32; 4]>,
    organ_element: OwnedElement,
    foliage_instances: Vec<TelperionFoliageInstance>,
    foliage_sky_visibility: Vec<f32>,
    has_foliage_volumetric_sky: bool,
    organ_opening_draws: Vec<f32>,
    pub(crate) stalks: Stalks,
    pub(crate) leaf_fall_clocks: Vec<f32>,
    leaf_count: u32,
    organ_count: u32,
    // Colliders.
    capsules: Vec<TelperionCapsule>,
    material: TelperionMaterialInfo,
    procedural_pbr: TelperionProceduralPbrInfo,
    pub(crate) bark_bake_inputs: BarkBakeInputs,
    pub(crate) leaf_bake_inputs: LeafBakeInputs,
    pub(crate) shedding: [[f32; 4]; 4],
    pub(crate) inner_bark: [f32; 4],
    pub(crate) leaf_back_pubescence: f32,
    pub(crate) leaf_phase: [f32; 4],
    pub(crate) blade_variation: [f32; 2],
    pub(crate) leaf_pose_params: [f32; 4],
    pub(crate) unified_material: TelperionUnifiedMaterialParams,
}

impl TelperionMesh {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn build(
        built: TreeMesh,
        hierarchy: MotionHierarchy,
        mat: &MaterialParams,
        bloom: &BloomParams,
        bark_seed: u32,
        leaf_phase: [f32; 4],
        leaf_pose_params: [f32; 4],
        organ_opening_draws: &[f32],
        growth: Option<telperion_core::mesh::GrowthMetadata>,
    ) -> FfiResult<Self> {
        let autumn_progress = leaf_phase[0];
        let wood = built.wood.as_ref().ok_or_else(|| {
            (
                TelperionStatus::ErrInternal,
                "mesh build produced no wood surface".into(),
            )
        })?;
        let mut solver = WindSolver::default();
        solver.set_tree(
            &built.curve,
            built.motion,
            built.bounds,
            None,
            built.organ.as_ref().map(|o| &o.instances),
        );
        let run_to_limb = solver.run_to_limb().to_vec();
        let limb_of = |run: u32| run_to_limb.get(run as usize).copied().unwrap_or(0);

        let flat = wood.flattened();
        let raw_vcount = flat.positions.len() / 3;
        let has_wood_volumetric_sky =
            flat.sky_visibility.len() == raw_vcount && flat.sky_visibility.iter().any(|&v| v < 255);
        let wood_sky_raw: Vec<f32> = if flat.sky_visibility.len() == raw_vcount {
            flat.sky_visibility
                .iter()
                .map(|&v| f32::from(v) * (1.0 / 255.0))
                .collect()
        } else {
            vec![1.0f32; raw_vcount]
        };
        let (run_ids_raw, limb_ids_raw) = compute_wood_run_and_limb_ids(wood, raw_vcount, &limb_of);
        let along_max = (wood.along as f32).max(1e-3);
        let bark_bake_inputs = BarkBakeInputs::from_material(mat);

        let lod0_relief = crate::relief::build_lod0_relief_wood(
            &built.curve,
            &flat,
            &run_ids_raw,
            &limb_ids_raw,
            &wood_sky_raw,
            &limb_of,
            mat,
            &bark_bake_inputs,
            along_max,
            growth.as_ref(),
        );
        let coarse_buffers = crate::relief::finalize_wood_buffers(
            flat.positions,
            flat.normals,
            flat.coords,
            run_ids_raw,
            limb_ids_raw,
            wood_sky_raw,
            None,
            None,
            None,
            flat.indices,
            &built.curve,
            along_max,
            mat,
            growth.as_ref(),
            &|_, _, _| 0.0,
        );
        let (primary_wood, wood_coarse) = match lod0_relief {
            Some(lod0) => (lod0, Some(coarse_buffers)),
            None => (coarse_buffers, None),
        };
        let bark_rgb = [
            mat.bark_red as f32,
            mat.bark_green as f32,
            mat.bark_blue as f32,
        ];
        let smoothstep = |edge0: f64, edge1: f64, x: f64| -> f64 {
            let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };

        let element = &built.foliage.element;
        let sheets = telperion_materials::frame::sheets(
            &element.positions,
            &element.coords,
            &element.indices,
            &element.level_indices,
        );
        let leaf_element = OwnedElement::from_element(element);
        let organ_element = built.organ.as_ref().map_or_else(OwnedElement::empty, |o| {
            OwnedElement::from_element(&o.element)
        });

        let leaf_rgb = [
            mat.leaf_front_red as f32,
            mat.leaf_front_green as f32,
            mat.leaf_front_blue as f32,
        ];
        let autumn_rgb = [
            mat.leaf_dead_red as f32,
            mat.leaf_dead_green as f32,
            mat.leaf_dead_blue as f32,
        ];
        let petal_rgb = [
            mat.bloom_front_red as f32,
            mat.bloom_front_green as f32,
            mat.bloom_front_blue as f32,
        ];

        let leaf_count = built.foliage.instances.len() as u32;
        let organ_limbs = solver.take_lazy_maps().1.unwrap_or_default();
        let organ_count = built.organ.as_ref().map_or(0, |o| o.instances.len() as u32);
        let mut foliage_instances = Vec::with_capacity(leaf_count as usize + organ_count as usize);
        let mut foliage_sky_visibility =
            Vec::with_capacity(leaf_count as usize + organ_count as usize);
        let has_foliage_volumetric_sky = !built.foliage.instances.sky_visibility.is_empty()
            || built
                .organ
                .as_ref()
                .is_some_and(|o| !o.instances.sky_visibility.is_empty());

        push_foliage_instances(
            &built.foliage.instances,
            &hierarchy.foliage_limbs,
            &limb_of,
            false,
            leaf_rgb,
            autumn_rgb,
            leaf_phase,
            &mut foliage_instances,
            &mut foliage_sky_visibility,
        );
        if let Some(org) = &built.organ {
            push_organ_instances(
                &org.instances,
                &organ_limbs,
                petal_rgb,
                &mut foliage_instances,
                &mut foliage_sky_visibility,
            );
        }

        let stalks = Stalks::of(
            built.organ.as_ref().map(|o| &o.instances),
            bloom,
            mat,
            (&built.curve, built.bounds, &run_to_limb),
        );

        let leaf_fall_clocks =
            crate::shedding::fall_clocks(&built.foliage.instances, leaf_phase[3]);

        let leaf_anatomy = LeafAnatomy::from_element(&built.foliage.element).unwrap_or_default();
        let leaf_bake_inputs = LeafBakeInputs::from_material_and_anatomy(mat, leaf_anatomy);
        let unified_material = TelperionUnifiedMaterialParams::from_material(
            mat,
            autumn_progress,
            bark_bake_inputs.param_hash(),
            leaf_bake_inputs.param_hash(),
        );

        let fitted =
            colliders::fit(&built.curve, colliders::Fit::default()).map_err(map_core_error)?;
        let capsules = fitted
            .into_iter()
            .map(|c| TelperionCapsule {
                a: [c.a.x as f32, c.a.y as f32, c.a.z as f32],
                b: [c.b.x as f32, c.b.y as f32, c.b.z as f32],
                radius: c.radius as f32,
                run_id: c.run,
                limb_id: limb_of(c.run),
                parent_capsule: c.parent,
                order: c.order,
            })
            .collect();

        let has_mature_bark = mat.mature_radius > 0.0 || mat.upper_bark_height > 0.0;
        let has_relief = mat.ridge_scale > 1e-4;
        let base_radius = built
            .curve
            .runs
            .first()
            .and_then(|r| built.curve.points.get(r.first as usize))
            .map_or(0.0, |p| p.radius);
        let base_height = built
            .curve
            .runs
            .first()
            .and_then(|r| built.curve.points.get(r.first as usize))
            .map_or(0.0, |p| p.centre.y.max(0.0));
        let base_r_age = if mat.mature_radius > 0.0 {
            smoothstep(
                mat.mature_radius,
                mat.mature_radius + mat.mature_span,
                base_radius,
            )
        } else {
            0.0
        };
        let base_mature = if mat.upper_bark_height > 0.0 {
            let h_age = 1.0
                - smoothstep(
                    mat.upper_bark_height,
                    mat.upper_bark_height + mat.upper_bark_span,
                    base_height,
                );
            if mat.mature_radius > 0.0 {
                base_r_age * h_age
            } else {
                h_age
            }
        } else {
            base_r_age
        };
        let effective_furrow = if has_mature_bark {
            mat.furrow_strength + base_mature * (mat.mature_furrow_strength - mat.furrow_strength)
        } else {
            mat.furrow_strength
        } as f32;
        let bark_fissure_depth = if has_relief {
            (effective_furrow * (0.65 + 0.35 * (mat.depth_strength as f32).clamp(0.0, 1.0)))
                .clamp(0.0, 1.0)
        } else {
            0.0
        };
        let bark_furrow_freq = if has_relief && bark_fissure_depth > 1e-4 {
            (1.2 / mat.ridge_scale.max(0.015)).round().clamp(10.0, 64.0) as f32
        } else {
            0.0
        };
        let bark_plate_aspect = if has_relief && mat.plate_scale > 1e-4 {
            (mat.plate_scale / mat.ridge_scale.max(0.01)).clamp(1.2, 8.0) as f32
        } else {
            2.5
        };
        let bark_lenticel_strength = if mat.lenticel_length > 1e-4 {
            (mat.lenticel_strength as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let bark_lenticel_density = (mat.lenticel_density as f32).clamp(0.0, 120.0);
        let bark_lenticel_tint = (mat.lenticel_tint as f32).clamp(-1.0, 1.0);
        let base_rough = (mat.bark_roughness as f32).clamp(0.25, 0.98);
        let rough_detail = (mat.roughness_detail as f32).clamp(0.0, 0.5).max(0.08);
        let bark_roughness_min =
            (base_rough - rough_detail * 1.4 - 0.10 * (1.0 - bark_fissure_depth)).clamp(0.35, 0.90);
        let bark_roughness_max =
            (base_rough + rough_detail * 0.6).clamp(bark_roughness_min + 0.06, 0.98);
        let bark_crevice_darken =
            (mat.fissure_strength.max(mat.cavity_strength) as f32).clamp(0.0, 1.0);
        let bark_crest_lighten = (mat.crest_strength as f32).clamp(0.0, 1.0);
        let bark_moss_strength = mat.bark_moss as f32;
        let bark_grain_strength = (mat.bark_grain_strength as f32)
            .clamp(0.0, 1.0)
            .max(if has_relief { 0.18 } else { 0.10 });

        let leaf_vein_scale = (mat.vein_scale as f32).clamp(0.0, 32.0);
        let leaf_vein_contrast = (mat.vein_contrast as f32).clamp(0.0, 1.0);
        let leaf_transmission = (mat.transmission_strength as f32).clamp(0.0, 1.0);
        let leaf_transmission_rgb = [
            (mat.transmission_red as f32).clamp(0.0, 1.0),
            (mat.transmission_green as f32).clamp(0.0, 1.0),
            (mat.transmission_blue as f32).clamp(0.0, 1.0),
        ];
        let leaf_roughness =
            (0.60 - 0.32 * (mat.cuticle_gloss as f32).clamp(0.0, 1.0)).clamp(0.28, 0.72);
        let leaf_hue_var =
            ((mat.hue_range_high - mat.hue_range_low).abs() as f32 * 0.5).clamp(0.0, 0.15);
        let leaf_value_var = ((mat.brightness_range_high - mat.brightness_range_low).abs() as f32
            * 0.5)
            .clamp(0.0, 0.35);

        Ok(Self {
            growth,
            collapse_deltas: primary_wood.collapse_deltas,
            curve: built.curve,
            motion_rig: built.motion,
            bounds: built.bounds,
            wood_positions: primary_wood.positions,
            wood_normals: primary_wood.normals,
            wood_tangents: primary_wood.tangents,
            wood_uvs: primary_wood.uvs,
            wood_colors: primary_wood.colors,
            wood_limb_ids: primary_wood.limb_ids,
            wood_bark_maturation: primary_wood.bark_maturation,
            wood_radii: primary_wood.radii,
            wood_sky_visibility: primary_wood.sky_visibility,
            wood_parent_contacts: primary_wood.parent_contacts,
            wood_relief_shares: primary_wood.relief_shares,
            has_wood_volumetric_sky,
            wood_indices: primary_wood.indices,
            wood_coarse,
            leaf_element,
            leaf_frames: sheets.frames,
            leaf_pivots: sheets.pivots,
            organ_element,
            foliage_instances,
            foliage_sky_visibility,
            has_foliage_volumetric_sky,
            organ_opening_draws: organ_opening_draws.to_vec(),
            stalks,
            leaf_fall_clocks,
            leaf_count,
            organ_count,
            capsules,
            material: TelperionMaterialInfo {
                bark_rgb,
                leaf_rgb,
                autumn_rgb,
                petal_rgb,
                autumn_progress,
            },
            procedural_pbr: TelperionProceduralPbrInfo {
                bark_fissure_depth,
                bark_furrow_freq,
                bark_plate_aspect,
                bark_lenticel_strength,
                bark_lenticel_density,
                bark_lenticel_tint,
                bark_roughness_min,
                bark_roughness_max,
                bark_crevice_darken,
                bark_crest_lighten,
                bark_moss_strength,
                bark_grain_strength,
                leaf_vein_scale,
                leaf_vein_contrast,
                leaf_transmission,
                leaf_transmission_rgb,
                leaf_roughness,
                leaf_hue_var,
                leaf_value_var,
            },
            bark_bake_inputs,
            leaf_bake_inputs,
            shedding: telperion_materials::inputs::peel_inputs(mat, bark_seed),
            inner_bark: [
                mat.inner_bark_red as f32,
                mat.inner_bark_green as f32,
                mat.inner_bark_blue as f32,
                mat.inner_bark_exposure as f32,
            ],
            leaf_back_pubescence: mat.leaf_back_pubescence as f32,
            leaf_phase,
            blade_variation: [
                mat.leaf_form_variation as f32,
                mat.leaf_chroma_variation as f32,
            ],
            leaf_pose_params,
            unified_material,
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn split_wood_uv_seam(
    positions: &mut Vec<f32>,
    normals: &mut Vec<f32>,
    coords: &mut Vec<f32>,
    run_ids: &mut Vec<u32>,
    limb_ids: &mut Vec<u32>,
    sky_visibility: &mut Vec<f32>,
    radii: &mut Vec<f32>,
    valleys: &mut Vec<f32>,
    parent_contacts: &mut Vec<f32>,
    indices: &mut [u32],
) {
    use std::collections::HashMap;
    let mut seam_dup: HashMap<u32, u32> = HashMap::new();
    for tri in indices.chunks_exact_mut(3) {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        let vcount = coords.len() / 2;
        if i0 >= vcount || i1 >= vcount || i2 >= vcount {
            continue;
        }
        let v0 = coords[i0 * 2 + 1];
        let v1 = coords[i1 * 2 + 1];
        let v2 = coords[i2 * 2 + 1];
        let old_span = v0.max(v1).max(v2) - v0.min(v1).min(v2);
        if old_span <= 0.5 {
            continue;
        }
        let s0 = if v0 < 0.5 { v0 + 1.0 } else { v0 };
        let s1 = if v1 < 0.5 { v1 + 1.0 } else { v1 };
        let s2 = if v2 < 0.5 { v2 + 1.0 } else { v2 };
        let new_span = s0.max(s1).max(s2) - s0.min(s1).min(s2);
        if new_span >= old_span - 1e-4 {
            continue;
        }
        for corner in tri.iter_mut() {
            let idx = *corner as usize;
            if coords[idx * 2 + 1] < 0.5 {
                let dup = *seam_dup.entry(*corner).or_insert_with(|| {
                    let new_idx = (positions.len() / 3) as u32;
                    positions.extend_from_slice(&[
                        positions[idx * 3],
                        positions[idx * 3 + 1],
                        positions[idx * 3 + 2],
                    ]);
                    normals.extend_from_slice(&[
                        normals[idx * 3],
                        normals[idx * 3 + 1],
                        normals[idx * 3 + 2],
                    ]);
                    coords.extend_from_slice(&[coords[idx * 2], coords[idx * 2 + 1] + 1.0]);
                    run_ids.push(run_ids[idx]);
                    limb_ids.push(limb_ids[idx]);
                    sky_visibility.push(sky_visibility[idx]);
                    radii.push(radii[idx]);
                    valleys.push(valleys[idx]);
                    parent_contacts.extend_from_slice(&[
                        parent_contacts[idx * 4],
                        parent_contacts[idx * 4 + 1],
                        parent_contacts[idx * 4 + 2],
                        parent_contacts[idx * 4 + 3],
                    ]);
                    new_idx
                });
                *corner = dup;
            }
        }
    }
}

pub(crate) fn sample_curve_radius(curve: &Curve, run_id: u32, along: f64) -> f64 {
    let Some(run) = curve.runs.get(run_id as usize) else {
        return 0.0;
    };
    let start = run.first as usize;
    let count = run.count as usize;
    let Some(pts) = curve.points.get(start..start + count) else {
        return run.largest_radius;
    };
    if pts.is_empty() {
        return run.largest_radius;
    }
    if pts.len() == 1 || along <= pts[0].along {
        return pts[0].radius;
    }
    let last = pts.len() - 1;
    if along >= pts[last].along {
        return pts[last].radius;
    }
    let idx = pts.partition_point(|p| p.along < along).clamp(1, last);
    let a = &pts[idx - 1];
    let b = &pts[idx];
    let span = (b.along - a.along).max(1e-9);
    let t = ((along - a.along) / span).clamp(0.0, 1.0);
    a.radius + t * (b.radius - a.radius)
}

fn compute_wood_run_and_limb_ids(
    wood: &SurfaceMesh,
    vcount: usize,
    limb_of: &impl Fn(u32) -> u32,
) -> (Vec<u32>, Vec<u32>) {
    let mut run_ids = vec![0u32; vcount];
    let mut limb_ids = vec![0u32; vcount];
    let mut chunk_offsets = Vec::with_capacity(wood.chunks.len());
    let mut offset = 0usize;
    for c in &wood.chunks {
        chunk_offsets.push(offset);
        offset += c.positions.len() / 3;
    }
    for piece in &wood.run_table {
        let ci = piece.chunk as usize;
        let Some(chunk) = wood.chunks.get(ci) else {
            continue;
        };
        let base = chunk_offsets[ci];
        let lid = limb_of(piece.run);
        let start = piece.span.first_index as usize;
        let end = (start + piece.span.index_count as usize).min(chunk.indices.len());
        for &idx in &chunk.indices[start..end] {
            let g = base + usize::from(idx);
            if g < vcount {
                run_ids[g] = piece.run;
                limb_ids[g] = lid;
            }
        }
    }
    (run_ids, limb_ids)
}

pub(crate) fn compute_tangents(
    positions: &[f32],
    normals: &[f32],
    uvs: &[f32],
    indices: &[u32],
) -> Vec<f32> {
    let vcount = positions.len() / 3;
    let mut tan1 = vec![0.0f32; vcount * 3];
    let mut tan2 = vec![0.0f32; vcount * 3];
    for tri in indices.chunks_exact(3) {
        let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if i0 >= vcount || i1 >= vcount || i2 >= vcount {
            continue;
        }
        let x1 = positions[i1 * 3] - positions[i0 * 3];
        let y1 = positions[i1 * 3 + 1] - positions[i0 * 3 + 1];
        let z1 = positions[i1 * 3 + 2] - positions[i0 * 3 + 2];
        let x2 = positions[i2 * 3] - positions[i0 * 3];
        let y2 = positions[i2 * 3 + 1] - positions[i0 * 3 + 1];
        let z2 = positions[i2 * 3 + 2] - positions[i0 * 3 + 2];
        let s1 = uvs[i1 * 2] - uvs[i0 * 2];
        let t1 = uvs[i1 * 2 + 1] - uvs[i0 * 2 + 1];
        let s2 = uvs[i2 * 2] - uvs[i0 * 2];
        let t2 = uvs[i2 * 2 + 1] - uvs[i0 * 2 + 1];
        let denom = s1 * t2 - s2 * t1;
        if denom.abs() < 1e-8 {
            continue;
        }
        let r = 1.0 / denom;
        let sx = (t2 * x1 - t1 * x2) * r;
        let sy = (t2 * y1 - t1 * y2) * r;
        let sz = (t2 * z1 - t1 * z2) * r;
        let tx = (s1 * x2 - s2 * x1) * r;
        let ty = (s1 * y2 - s2 * y1) * r;
        let tz = (s1 * z2 - s2 * z1) * r;
        for idx in [i0, i1, i2] {
            tan1[idx * 3] += sx;
            tan1[idx * 3 + 1] += sy;
            tan1[idx * 3 + 2] += sz;
            tan2[idx * 3] += tx;
            tan2[idx * 3 + 1] += ty;
            tan2[idx * 3 + 2] += tz;
        }
    }
    let mut out = vec![0.0f32; vcount * 4];
    for i in 0..vcount {
        let nx = normals[i * 3];
        let ny = normals[i * 3 + 1];
        let nz = normals[i * 3 + 2];
        let mut tx = tan1[i * 3];
        let mut ty = tan1[i * 3 + 1];
        let mut tz = tan1[i * 3 + 2];
        // Gram-Schmidt orthogonalize T against N.
        let dot = nx * tx + ny * ty + nz * tz;
        tx -= nx * dot;
        ty -= ny * dot;
        tz -= nz * dot;
        let len = (tx * tx + ty * ty + tz * tz).sqrt();
        if len > 1e-6 {
            tx /= len;
            ty /= len;
            tz /= len;
        } else {
            // Deterministic orthogonal tangent when UV gradient is degenerate.
            let (ax, ay, az) = if ny.abs() < 0.9 {
                (0.0, 1.0, 0.0)
            } else {
                (1.0, 0.0, 0.0)
            };
            tx = ay * nz - az * ny;
            ty = az * nx - ax * nz;
            tz = ax * ny - ay * nx;
            let fl = (tx * tx + ty * ty + tz * tz).sqrt().max(1e-6);
            tx /= fl;
            ty /= fl;
            tz /= fl;
        }
        let cx = ny * tz - nz * ty;
        let cy = nz * tx - nx * tz;
        let cz = nx * ty - ny * tx;
        let handedness = if cx * tan2[i * 3] + cy * tan2[i * 3 + 1] + cz * tan2[i * 3 + 2] < 0.0 {
            -1.0
        } else {
            1.0
        };
        out[i * 4] = tx;
        out[i * 4 + 1] = ty;
        out[i * 4 + 2] = tz;
        out[i * 4 + 3] = handedness;
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn push_foliage_instances(
    inst: &Instances,
    foliage_runs: &[u32],
    limb_of: &impl Fn(u32) -> u32,
    is_organ: bool,
    leaf_rgb: [f32; 3],
    autumn_rgb: [f32; 3],
    leaf_phase: [f32; 4],
    out: &mut Vec<TelperionFoliageInstance>,
    out_sky: &mut Vec<f32>,
) {
    let base_flag = if is_organ {
        TELPERION_ORGAN_FLOWER
    } else {
        TELPERION_ORGAN_LEAF
    };

    // A share of the crown covers what all of it would.
    let grown = enlarged(inst.source_prefix, inst.overlap);
    for (i, &leaf) in inst.leaves.iter().enumerate() {
        let mut m = inst.reference.unpack(leaf);
        let is_withered = withered(leaf);
        let scale = inst.reference.scale(leaf) as f32;
        let axis_x = if scale > 0. { m[4] / scale } else { 0. };
        let ap = telperion_core::foliage::leaf_senescence(
            leaf_phase[0],
            inst.sky_visibility_at(i),
            axis_x,
            leaf_phase[3],
        );
        let run = foliage_runs.get(i).copied().unwrap_or(0);
        let limb_id = limb_of(run);
        let flag = if is_withered {
            base_flag | TELPERION_ORGAN_WITHERED_BIT
        } else {
            base_flag
        };
        let jitter = 0.90 + 0.20 * (((i as u32).wrapping_mul(2654435761) >> 24) as f32 / 255.0);
        let color = if is_withered {
            [0.24 * jitter, 0.16 * jitter, 0.07 * jitter, 1.0]
        } else {
            [
                (leaf_rgb[0] * (1.0 - ap) + autumn_rgb[0] * ap) * jitter,
                (leaf_rgb[1] * (1.0 - ap) + autumn_rgb[1] * ap) * jitter,
                (leaf_rgb[2] * (1.0 - ap) + autumn_rgb[2] * ap) * jitter,
                1.0,
            ]
        };
        m[..12].iter_mut().for_each(|c| *c *= grown);
        out.push(TelperionFoliageInstance {
            transform: m,
            limb_id,
            organ_flag: flag,
            color,
        });
        out_sky.push(inst.sky_visibility_at(i));
    }
}

fn push_organ_instances(
    inst: &Instances,
    organ_limbs: &[u32],
    petal_rgb: [f32; 3],
    out: &mut Vec<TelperionFoliageInstance>,
    out_sky: &mut Vec<f32>,
) {
    for (i, &leaf) in inst.leaves.iter().enumerate() {
        let m = inst.reference.unpack(leaf);
        let limb_id = organ_limbs.get(i).copied().unwrap_or(0);
        let jitter = 0.94 + 0.12 * (((i as u32).wrapping_mul(2246822519) >> 24) as f32 / 255.0);
        out.push(TelperionFoliageInstance {
            transform: m,
            limb_id,
            organ_flag: TELPERION_ORGAN_FLOWER,
            color: [
                petal_rgb[0] * jitter,
                petal_rgb[1] * jitter,
                petal_rgb[2] * jitter,
                1.0,
            ],
        });
        out_sky.push(inst.sky_visibility_at(i));
    }
}

/// # Safety
/// `mesh` must be null or a live handle returned by `telperion_session_build_mesh`,
/// and must not be freed more than once.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_free(mesh: *mut TelperionMesh) {
    let _ = crate::ffi_value((), || {
        if !mesh.is_null() {
            unsafe {
                drop(Box::from_raw(mesh));
            }
        }
    });
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_wood` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood(
    mesh: *const TelperionMesh,
    out_wood: *mut TelperionWoodView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_wood.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_wood is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        let b = m.bounds;
        unsafe {
            *out_wood = TelperionWoodView {
                vertex_count: (m.wood_positions.len() / 3) as u32,
                index_count: m.wood_indices.len() as u32,
                positions: ptr_or_null(&m.wood_positions),
                normals: ptr_or_null(&m.wood_normals),
                tangents: ptr_or_null(&m.wood_tangents),
                uvs: ptr_or_null(&m.wood_uvs),
                colors: ptr_or_null(&m.wood_colors),
                limb_ids: ptr_or_null(&m.wood_limb_ids),
                bark_maturation: ptr_or_null(&m.wood_bark_maturation),
                indices: ptr_or_null(&m.wood_indices),
                bounds_min: [b.min.x as f32, b.min.y as f32, b.min.z as f32],
                bounds_max: [b.max.x as f32, b.max.y as f32, b.max.z as f32],
            };
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_elem` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_leaf_element(
    mesh: *const TelperionMesh,
    out_elem: *mut TelperionElementView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_elem.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_elem is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_elem = m.leaf_element.view();
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_elem` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_organ_element(
    mesh: *const TelperionMesh,
    out_elem: *mut TelperionElementView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_elem.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_elem is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_elem = m.organ_element.view();
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_foliage` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_foliage(
    mesh: *const TelperionMesh,
    out_foliage: *mut TelperionFoliageView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_foliage.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_foliage is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_foliage = TelperionFoliageView {
                total_count: m.foliage_instances.len() as u32,
                leaf_count: m.leaf_count,
                organ_count: m.organ_count,
                instances: ptr_or_null(&m.foliage_instances),
            };
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_colliders` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_colliders(
    mesh: *const TelperionMesh,
    out_colliders: *mut TelperionColliderView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_colliders.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_colliders is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_colliders = TelperionColliderView {
                count: m.capsules.len() as u32,
                capsules: ptr_or_null(&m.capsules),
            };
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_material` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_material(
    mesh: *const TelperionMesh,
    out_material: *mut TelperionMaterialInfo,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_material.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_material is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_material = m.material;
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_pbr` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_procedural_pbr(
    mesh: *const TelperionMesh,
    out_pbr: *mut TelperionProceduralPbrInfo,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_pbr.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_pbr is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_pbr = m.procedural_pbr;
        }
        Ok(())
    })
}

/// Returns the un-subdivided coarse wood mesh for LOD1/LOD2 when LOD0 carries rest-pose
/// macro bark relief (`vertex_count == 0` when LOD0 was not subdivided).
///
/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_wood` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_coarse(
    mesh: *const TelperionMesh,
    out_wood: *mut TelperionWoodView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_wood.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_wood is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        let b = m.bounds;
        unsafe {
            *out_wood = if let Some(c) = &m.wood_coarse {
                TelperionWoodView {
                    vertex_count: (c.positions.len() / 3) as u32,
                    index_count: c.indices.len() as u32,
                    positions: ptr_or_null(&c.positions),
                    normals: ptr_or_null(&c.normals),
                    tangents: ptr_or_null(&c.tangents),
                    uvs: ptr_or_null(&c.uvs),
                    colors: ptr_or_null(&c.colors),
                    limb_ids: ptr_or_null(&c.limb_ids),
                    bark_maturation: ptr_or_null(&c.bark_maturation),
                    indices: ptr_or_null(&c.indices),
                    bounds_min: [b.min.x as f32, b.min.y as f32, b.min.z as f32],
                    bounds_max: [b.max.x as f32, b.max.y as f32, b.max.z as f32],
                }
            } else {
                TelperionWoodView {
                    vertex_count: 0,
                    index_count: 0,
                    positions: std::ptr::null(),
                    normals: std::ptr::null(),
                    tangents: std::ptr::null(),
                    uvs: std::ptr::null(),
                    colors: std::ptr::null(),
                    limb_ids: std::ptr::null(),
                    bark_maturation: std::ptr::null(),
                    indices: std::ptr::null(),
                    bounds_min: [b.min.x as f32, b.min.y as f32, b.min.z as f32],
                    bounds_max: [b.max.x as f32, b.max.y as f32, b.max.z as f32],
                }
            };
        }
        Ok(())
    })
}

/// Returns per-vertex dual-chart parent collar contacts for `telperion_mesh_wood`
/// (`4 * vertex_count` floats: `[parent_along, parent_angle_rad, parent_radius, parent_share]`).
///
/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_ptr` and `out_count` must be writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_contacts(
    mesh: *const TelperionMesh,
    out_ptr: *mut *const f32,
    out_count: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_ptr.is_null() || out_count.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh, out_ptr, or out_count is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_ptr = ptr_or_null(&m.wood_parent_contacts);
            *out_count = (m.wood_parent_contacts.len() / 4) as u32;
        }
        Ok(())
    })
}

/// Returns, per vertex of `telperion_mesh_wood`, the share 0 to 1 of the bark's relief that
/// stands in the positions: a material traces only the rest. `telperion_mesh_wood_coarse`
/// carries none.
///
/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_ptr` and `out_count` must be writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_relief_shares(
    mesh: *const TelperionMesh,
    out_ptr: *mut *const f32,
    out_count: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_ptr.is_null() || out_count.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh, out_ptr, or out_count is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_ptr = ptr_or_null(&m.wood_relief_shares);
            *out_count = m.wood_relief_shares.len() as u32;
        }
        Ok(())
    })
}

/// Returns per-vertex attributes for `telperion_mesh_wood_coarse` (`vertex_count == 0` when none).
///
/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_attrs` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_coarse_attributes(
    mesh: *const TelperionMesh,
    out_attrs: *mut TelperionWoodAttributesView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_attrs.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_attrs is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_attrs = if let Some(c) = &m.wood_coarse {
                TelperionWoodAttributesView {
                    vertex_count: c.radii.len() as u32,
                    radii: ptr_or_null(&c.radii),
                    sky_visibility: ptr_or_null(&c.sky_visibility),
                    has_volumetric_sky: u32::from(m.has_wood_volumetric_sky),
                }
            } else {
                TelperionWoodAttributesView {
                    vertex_count: 0,
                    radii: std::ptr::null(),
                    sky_visibility: std::ptr::null(),
                    has_volumetric_sky: u32::from(m.has_wood_volumetric_sky),
                }
            };
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_attrs` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_attributes(
    mesh: *const TelperionMesh,
    out_attrs: *mut TelperionWoodAttributesView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_attrs.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_attrs is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_attrs = TelperionWoodAttributesView {
                vertex_count: m.wood_radii.len() as u32,
                radii: ptr_or_null(&m.wood_radii),
                sky_visibility: ptr_or_null(&m.wood_sky_visibility),
                has_volumetric_sky: u32::from(m.has_wood_volumetric_sky),
            };
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_attrs` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_foliage_attributes(
    mesh: *const TelperionMesh,
    out_attrs: *mut TelperionFoliageAttributesView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_attrs.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_attrs is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_attrs = TelperionFoliageAttributesView {
                total_count: m.foliage_sky_visibility.len() as u32,
                sky_visibility: ptr_or_null(&m.foliage_sky_visibility),
                has_volumetric_sky: u32::from(m.has_foliage_volumetric_sky),
            };
        }
        Ok(())
    })
}

/// Borrow the shared leaf template's local frames, one float4 per vertex.
///
/// # Safety
/// `mesh` must be live until the caller finishes reading the returned array.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_leaf_frames(mesh: *const TelperionMesh) -> *const f32 {
    if mesh.is_null() {
        return std::ptr::null();
    }
    ptr_or_null(unsafe { &(*mesh).leaf_frames }).cast()
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_lods` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_leaf_element_lods(
    mesh: *const TelperionMesh,
    out_lods: *mut TelperionElementLodView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_lods.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_lods is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_lods = m.leaf_element.lod_view();
        }
        Ok(())
    })
}

/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_lods` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_organ_element_lods(
    mesh: *const TelperionMesh,
    out_lods: *mut TelperionElementLodView,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_lods.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_lods is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_lods = m.organ_element.lod_view();
        }
        Ok(())
    })
}

/// Borrow per-organ canonical opening draws in `[0, 1)` (`-1.0` for rachis stalks)
/// in lockstep with the organ subset of `telperion_mesh_foliage` when built with
/// `telperion_session_build_seasonal_mesh`. Returns `out_count = 0` for single-phase builds.
///
/// # Safety
/// `mesh` must be null or valid; `out_draws` and `out_count` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_organ_opening_draws(
    mesh: *const TelperionMesh,
    out_draws: *mut *const f32,
    out_count: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_draws.is_null() || out_count.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh, out_draws, or out_count is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        unsafe {
            *out_draws = ptr_or_null(&m.organ_opening_draws);
            *out_count = m.organ_opening_draws.len() as u32;
        }
        Ok(())
    })
}

/// Borrow the shared leaf template's petiole pivots, one float4 per vertex.
///
/// # Safety
/// `mesh` must be live until the caller finishes reading the returned array.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_leaf_pivots(mesh: *const TelperionMesh) -> *const f32 {
    if mesh.is_null() {
        return std::ptr::null();
    }
    ptr_or_null(unsafe { &(*mesh).leaf_pivots }).cast()
}

#[repr(C)]
#[derive(Default)]
pub struct TelperionFoliageGrowthView {
    pub leaf_count: u32,
    pub keys: *const u64,
    pub bud_origins: *const f32,
    pub is_new_flush: *const u8,
    pub emergence_order: *const f32,
}

#[repr(C)]
pub struct TelperionWoodGrowthView {
    pub vertex_count: u32,
    pub collapse_deltas: *const f32,
}

/// # Safety
/// Mesh must be valid and out writable, or null. Borrowed until mesh free.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_foliage_growth(
    mesh: *const TelperionMesh,
    out: *mut TelperionFoliageGrowthView,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(m), Some(view)) = (unsafe { mesh.as_ref() }, unsafe { out.as_mut() }) else {
            return Err((
                TelperionStatus::ErrNullPtr,
                "null foliage growth argument".into(),
            ));
        };
        *view = m
            .growth
            .as_ref()
            .map_or_else(Default::default, |g| TelperionFoliageGrowthView {
                leaf_count: g.leaf_keys.len() as u32,
                keys: ptr_or_null(&g.leaf_keys),
                bud_origins: ptr_or_null(&g.leaf_bud_origins).cast(),
                is_new_flush: ptr_or_null(&g.leaf_is_new_flush),
                emergence_order: ptr_or_null(&g.leaf_emergence_order),
            });
        Ok(())
    })
}

unsafe fn wood_growth(
    mesh: *const TelperionMesh,
    out: *mut TelperionWoodGrowthView,
    coarse: bool,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(m), Some(view)) = (unsafe { mesh.as_ref() }, unsafe { out.as_mut() }) else {
            return Err((
                TelperionStatus::ErrNullPtr,
                "null wood growth argument".into(),
            ));
        };
        let deltas = if coarse {
            m.wood_coarse
                .as_ref()
                .map_or(&[][..], |c| c.collapse_deltas.as_slice())
        } else {
            &m.collapse_deltas
        };
        *view = TelperionWoodGrowthView {
            vertex_count: deltas.len() as u32,
            collapse_deltas: ptr_or_null(deltas).cast(),
        };
        Ok(())
    })
}

/// # Safety
/// Mesh must be valid and out writable, or null. Borrowed until mesh free.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_growth(
    mesh: *const TelperionMesh,
    out: *mut TelperionWoodGrowthView,
) -> TelperionStatus {
    unsafe { wood_growth(mesh, out, false) }
}

/// # Safety
/// Mesh must be valid and out writable, or null. Borrowed until mesh free.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_coarse_growth(
    mesh: *const TelperionMesh,
    out: *mut TelperionWoodGrowthView,
) -> TelperionStatus {
    unsafe { wood_growth(mesh, out, true) }
}
