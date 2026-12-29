//! Canonical continuous input packing and deterministic cache hashing for Path B
//! bark and leaf procedural synthesis. Zero species branches or static texture IDs.

use std::hash::{DefaultHasher, Hash, Hasher};
use telperion_core::{foliage::Element, material::MaterialParams};

/// Default canonical resolution (1024×1024) matching WebGPU `material_atlas`.
pub const CANONICAL_EDGE: u32 = 1024;

/// `bark_papery.wgsl`: how far a bark is a thin papery skin.
#[inline]
pub(crate) fn bark_papery(peel: f32, pores: f32) -> f32 {
    use telperion_core::foliage::margin::smoothstep;
    1.0 - (1.0 - smoothstep(0.0, 0.08, peel)) * (1.0 - smoothstep(0.0, 0.35, pores))
}

/// `material_math.wgsl::bark_layer_share` where the tree's bark is furrowed the
/// most: how far the map holds fissures alone, for the layers they cut to be
/// drawn over it.
fn bark_layer_share(m: &MaterialParams) -> f32 {
    use telperion_core::foliage::margin::smoothstep;
    if [m.bark_shedding, m.plate_cell_scale, m.ridge_scale]
        .into_iter()
        .any(|v| v <= 0.0)
    {
        return 0.0;
    }
    // Bark that never ages never takes the furrows of old bark.
    let ages = m.mature_radius > 0.0 || m.upper_bark_height > 0.0;
    let old = if ages { m.mature_furrow_strength } else { 0.0 };
    let [furrow, shed, curl] =
        [m.furrow_strength.max(old), m.bark_shedding, m.peel_curl].map(|x| x as f32);
    smoothstep(0.14, 0.24, furrow)
        * smoothstep(0.0, 0.1, shed)
        * (1.0 - smoothstep(0.0, 0.08, curl))
}

/// 15 continuous `f32` inputs, padded to whole vectors, driving the 4-pass fracture bark synthesizer
/// (`bark_bake.wgsl` and `cpu::bake_bark_maps`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarkBakeInputs {
    pub values: [f32; 16],
}

impl BarkBakeInputs {
    pub fn from_material(m: &MaterialParams) -> Self {
        let pores = m.lenticel_strength * (m.lenticel_density * m.lenticel_length).min(1.0);
        let peel = m.peel_curl * (m.ridge_scale / 0.002).min(1.0);
        Self {
            values: [
                m.ridge_scale,
                m.plate_scale,
                pores,
                m.mature_furrow_strength,
                m.bark_roughness,
                m.roughness_detail,
                m.cavity_strength,
                m.bark_grain_scale,
                m.bark_grain_strength,
                m.lichen_scale,
                m.lichen_coverage,
                peel,
                (1.0 + m.plate_stretch) / 4.44,
                m.bark_fibre,
                f64::from(bark_layer_share(m)),
                0.0,
            ]
            .map(|x| x as f32),
        }
    }

    /// The long fibres that tear: none under a papery skin. The Studio's
    /// frame and the forest's row carry this, and `three_bark.wgsl` works it out.
    pub fn long_fibres(&self) -> f32 {
        self.values[13] * (1.0 - bark_papery(self.values[11], self.values[2]))
    }

    /// Deterministic 64-bit FNV-1a hash over canonical IEEE-754 float bits (normalizing `-0.0` to `+0.0`).
    pub fn param_hash(&self) -> u64 {
        fnv1a_f32_slice(&self.values, 0xB4A1_C0DE_5EED_0001)
    }
}

/// Blade dimensions in metres and 8-float SDF outline descriptor, independent
/// of the mesh simplification ladder.
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct LeafAnatomy {
    pub span: [f32; 4],
    pub outline: [f32; 11],
    pub geometry: u64,
}

impl LeafAnatomy {
    /// Extracts blade anatomy and geometry cache key from a `telperion_core::foliage::Element`.
    pub fn from_element(element: &Element) -> Result<Self, &'static str> {
        let mut key = DefaultHasher::new();
        let mut vertices = 0..element.positions.len();
        let mut indices = 0..element.indices.len();
        if let Some(a) = &element.anatomy {
            vertices = a.vertices.clone();
            indices = a.indices.clone();
            (a.unit as u8).hash(&mut key);
            a.sections.hash(&mut key);
        }
        let blade = element
            .positions
            .get(vertices.clone())
            .ok_or("leaf anatomy outside element")?;
        element
            .indices
            .get(indices)
            .ok_or("leaf anatomy outside element")?
            .hash(&mut key);
        if !element.coords.is_empty() {
            let coords = element
                .coords
                .get(2 * vertices.start..2 * vertices.end)
                .ok_or("leaf anatomy outside element")?;
            for &c in coords {
                c.to_bits().hash(&mut key);
            }
        }
        let mut span = [0.0f64; 3];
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
        Ok(Self {
            outline: element.anatomy.as_ref().map_or([0.0; 11], |a| a.outline),
            geometry: key.finish(),
            span: [span[0], span[1], span[2], element.section_roundness].map(|x| x as f32),
        })
    }
}

/// 23 continuous `f32` inputs, and one that fills the last vector, driving the 1024² SDF palmate/serrated leaf
/// synthesizer (`leaf_bake.wgsl` and `cpu::bake_leaf_maps`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeafBakeInputs {
    pub values: [f32; 24],
    pub geometry: u64,
}

impl LeafBakeInputs {
    pub fn from_material_and_anatomy(m: &MaterialParams, anatomy: LeafAnatomy) -> Self {
        let mut values = [0.0f32; 24];
        values[..8].copy_from_slice(
            &[
                m.vein_scale,
                m.vein_contrast,
                m.thickness,
                0.0, // Gloss is applied to filtered roughness variation at draw time.
                m.blade_grain_scale,
                m.blade_grain_strength,
                m.margin_width,
                m.blade_mottle_scale,
            ]
            .map(|x| x as f32),
        );
        values[8..12].copy_from_slice(&anatomy.span);
        values[12..23].copy_from_slice(&anatomy.outline);
        Self {
            values,
            geometry: anatomy.geometry,
        }
    }

    pub fn from_material_and_element(
        m: &MaterialParams,
        element: &Element,
    ) -> Result<Self, &'static str> {
        Ok(Self::from_material_and_anatomy(
            m,
            LeafAnatomy::from_element(element)?,
        ))
    }

    /// Deterministic 64-bit FNV-1a hash over canonical IEEE-754 float bits.
    pub fn param_hash(&self) -> u64 {
        fnv1a_f32_slice(&self.values, 0x1EAF_C0DE_5EED_0002)
    }
}

fn fnv1a_f32_slice(values: &[f32], seed: u64) -> u64 {
    let mut h = 0xcbf29ce484222325u64 ^ seed;
    for &v in values {
        let bits = if v == 0.0 { 0u32 } else { v.to_bits() };
        for b in bits.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

/// Whether some of the tree's bark is a stack of layers that its furrows cut
/// through, at some age.
pub fn bark_layered(m: &MaterialParams) -> bool {
    bark_layer_share(m) > 0.0
}

/// Whether a bark carries marks of its own over its relief: pores, curling
/// plates or bark that is shed.
pub fn bark_marks(m: &MaterialParams) -> bool {
    m.lenticel_strength > 0.0 && m.lenticel_length > 0.0
        || m.peel_curl > 0.0
        || peel_inputs(m, 0)[1][3] > 0.0
}

/// The bark's rows as `tree_bark` (`three_bark.wgsl`) takes them, a row of its
/// matrices each; `peel_inputs` gives its last matrix.
pub fn bark_rows(m: &MaterialParams) -> [[f32; 4]; 20] {
    [
        [m.bark_red, m.bark_green, m.bark_blue, m.bark_roughness],
        [
            m.ridge_scale,
            m.plate_scale,
            m.roughness_detail,
            m.furrow_strength,
        ],
        [
            m.plate_identity,
            m.directional_occlusion,
            m.depth_strength,
            m.plate_furrow_width,
        ],
        [
            m.bark_mottle_scale,
            m.bark_mottle_strength,
            m.cavity_strength,
            m.sky_occlusion_strength,
        ],
        [
            m.fissure_red,
            m.fissure_green,
            m.fissure_blue,
            m.fissure_strength,
        ],
        [m.crest_red, m.crest_green, m.crest_blue, m.crest_strength],
        [
            m.weathering_red,
            m.weathering_green,
            m.weathering_blue,
            m.weathering_strength,
        ],
        [
            m.orientation_red,
            m.orientation_green,
            m.orientation_blue,
            m.orientation_strength,
        ],
        [m.shoot_red, m.shoot_green, m.shoot_blue, m.shoot_radius],
        [
            m.mature_red,
            m.mature_green,
            m.mature_blue,
            m.mature_furrow_strength,
        ],
        [
            m.mature_radius,
            m.mature_span,
            m.upper_bark_height,
            m.upper_bark_span,
        ],
        [
            m.inner_bark_red,
            m.inner_bark_green,
            m.inner_bark_blue,
            m.inner_bark_exposure,
        ],
        [
            m.lichen_red,
            m.lichen_green,
            m.lichen_blue,
            m.lichen_strength,
        ],
        [
            m.lenticel_density,
            m.lenticel_length,
            m.lenticel_strength,
            m.lenticel_tint,
        ],
        [m.peel_red, m.peel_green, m.peel_blue, m.peel_curl],
        [
            m.bark_reflectance,
            m.leaf_reflectance,
            m.leaf_reflectance,
            m.leaf_reflectance,
        ],
        [
            m.plate_cell_scale,
            m.plate_stretch,
            m.plate_dome,
            m.plate_edge_lift,
        ],
        [
            m.plate_edge_shape,
            m.plate_edge_shape,
            m.plate_edge_shape,
            m.plate_edge_shape,
        ],
        [
            m.bark_grain_scale,
            m.bark_grain_strength,
            m.blade_grain_scale,
            m.blade_grain_strength,
        ],
        [m.bark_moss, m.bark_moss, m.bark_moss, m.bark_fibre],
    ]
    .map(|row| row.map(|v| v as f32))
}

/// Draw-only pigment and fracture vectors shared by both renderers and the C ABI.
/// Of these the atlas reads the shedding alone, where furrows cut layered bark.
pub fn peel_inputs(m: &MaterialParams, seed: u32) -> [[f32; 4]; 4] {
    if [m.bark_shedding, m.plate_cell_scale, m.ridge_scale]
        .into_iter()
        .any(|v| (v as f32) < f32::MIN_POSITIVE)
    {
        // Only the plates' own length is read on bark that sheds nothing.
        return [
            [0.0; 4],
            [0.0; 4],
            [0.0; 4],
            [0.0, m.plate_stretch as f32, 0.0, 0.0],
        ];
    }
    // Centre each specimen in a different part of the rest-space field. Use
    // 24 bits so the phase survives f32 transport through Unreal and WebGPU.
    let phase = f64::from(seed.wrapping_mul(0x9e37_79b9) >> 8) / 16_777_216.0;
    [
        [m.peel_red, m.peel_green, m.peel_blue, m.peel_curl],
        [
            m.peel_early_red,
            m.peel_early_green,
            m.peel_early_blue,
            m.bark_shedding,
        ],
        [m.peel_late_red, m.peel_late_green, m.peel_late_blue, phase],
        [
            m.plate_cell_scale,
            m.plate_stretch,
            m.plate_edge_lift,
            m.ridge_scale,
        ],
    ]
    .map(|row| row.map(|v| v as f32))
}

/// Canonical PCG hash matching WGSL `vary(id)` (`material_math.wgsl:420-426`).
#[inline]
pub fn vary_u32(id: u32) -> [f32; 2] {
    let mut h = id.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    h = ((h >> ((h >> 28) + 4)) ^ h).wrapping_mul(277_803_737);
    h ^= h >> 22;
    let second = (h ^ 61).wrapping_mul(2_654_435_761);
    [
        (h >> 8) as f32 / 16_777_216.0,
        (second >> 8) as f32 / 16_777_216.0,
    ]
}

/// Canonical decorrelated channel hash matching WGSL `vary_ch(id, ch)`.
#[inline]
pub fn vary_ch_u32(id: u32, ch: u32) -> [f32; 2] {
    vary_u32(id ^ ch.wrapping_mul(0x9e37_79b9))
}

/// Where a tree's bark starts on its species' map: the share of a turn round
/// the wood and the metres along it that its seed adds to every place on it,
/// each one of 4,096 steps, so that a forest's row carries both in one lane.
#[inline]
pub fn bark_place(seed: u32) -> [f32; 2] {
    let [turn, rise] = vary_ch_u32(seed, 11);
    let step = |x: f32| (x * 4096.0).floor() / 4096.0;
    [step(turn), BARK_RISE_M * step(rise)]
}

/// The most metres `bark_place` moves a tree's bark along its wood: many
/// times the height of a species' map.
pub const BARK_RISE_M: f32 = 8.0;

/// Canonical 50/50 spray chirality flip bit matching `leaf_chirality(vary_ch(id, 5).x, _) < 0`.
#[inline]
pub fn leaf_chirality_flip(seed_id: u32) -> bool {
    vary_ch_u32(seed_id, 5)[0] < 0.5
}

/// Canonical per-blade petiole pose parameters shared across Studio, Forest,
/// FFI, and UE5: `(scatter_norm, petiole_slenderness, 0, 0)`.
#[inline]
pub fn leaf_pose_params(scatter_deg: f64, connector_length: f64, leaf_length: f64) -> [f32; 4] {
    let scatter_norm = (scatter_deg / 45.0).clamp(0.0, 1.0) as f32;
    let petiole = (connector_length / leaf_length.max(1e-4) / 0.35).clamp(0.0, 1.0) as f32;
    [scatter_norm, petiole, 0.0, 0.0]
}
