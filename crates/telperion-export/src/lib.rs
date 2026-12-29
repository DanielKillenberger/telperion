//! A grown tree as glTF 2.0 binary (`.glb`): the wood's CPU surface, the
//! leaves, flowers and flower stalks instanced (`EXT_mesh_gpu_instancing`), a lobed or
//! toothed leaf cut to its outline by an alpha texture, an optional
//! skin whose joints are the motion hierarchy's scaffold limbs, and the
//! fitted collision capsules as nodes with `extras`. Tree-local Y-up metres
//! throughout, which is glTF's own frame.
//!
//! Each capsule node's local +Y runs from its `a` to its `b`, and
//! `extras.telperion.collider` holds `shape` (`"capsule"`), `radius`,
//! `height` (the segment's length, caps excluded), `a`, `b` (tree-local),
//! `run`, `parent` (a capsule index, or null) and `order`. Each joint node's
//! `extras.telperion.limb` holds its curve `run`, `radius`, `compliance`
//! (metres at unit wind), `frequency` (rad/s), `phase` (radians) and `tip`.
mod capsules;
mod doc;
mod foliage;
mod prickle;
mod rig;
mod stalk;
mod wood;

use doc::{align4, Doc};
pub use doc::{check_glb_lengths, try_reserve_bytes, write_json_fallible};
use serde_json::json;
pub use telperion_core::colliders::Fit;
use telperion_core::{
    colliders::{self, Capsule},
    foliage::BloomParams,
    material::MaterialParams,
    mesh::{self, TreeMesh},
    motion::MotionHierarchy,
    presets::Family,
    Detail, Error, Result,
};

/// Radial tessellation preset for CPU wood export.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WoodDetail {
    /// Authored `surface.radial_segments`.
    #[default]
    Full,
    /// `min(authored, 12)`.
    Balanced,
    /// `min(authored, 6)`.
    Light,
}

impl WoodDetail {
    pub fn cap(self) -> Option<u32> {
        match self {
            Self::Full => None,
            Self::Balanced => Some(12),
            Self::Light => Some(6),
        }
    }

    pub fn apply(self, authored: u32) -> u32 {
        match self.cap() {
            Some(c) => authored.min(c),
            None => authored,
        }
    }
}

/// Foliage instance fraction preset for CPU export.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FoliageDetail {
    #[default]
    Full,
    Balanced,
    Light,
}

impl FoliageDetail {
    pub fn prefix(self) -> f64 {
        match self {
            Self::Full => 1.0,
            Self::Balanced => 0.5,
            Self::Light => 0.25,
        }
    }
}

/// What an export carries past the wood and foliage (original native API).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// A skin bound to the scaffold's limbs.
    pub skin: bool,
    /// The capsules `colliders::fit` gives for the scaffold.
    pub colliders: bool,
    /// The runs that carry joints and capsules.
    pub scaffold: Fit,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            skin: true,
            colliders: true,
            scaffold: Fit::default(),
        }
    }
}

/// Full export configuration shared by native and browser callers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExportOptions {
    /// A skin bound to the scaffold's limbs.
    pub skin: bool,
    /// Whether to write instanced leaves and flowers.
    pub foliage: bool,
    /// The capsules `colliders::fit` gives for the scaffold.
    pub colliders: bool,
    /// Radial tessellation cap for CPU wood.
    pub wood_detail: WoodDetail,
    /// Foliage instance share when `foliage` is enabled.
    pub foliage_detail: FoliageDetail,
    /// The runs that carry joints and capsules.
    pub scaffold: Fit,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            skin: true,
            foliage: true,
            colliders: true,
            wood_detail: WoodDetail::Full,
            foliage_detail: FoliageDetail::Full,
            scaffold: Fit::default(),
        }
    }
}

impl From<Options> for ExportOptions {
    fn from(o: Options) -> Self {
        Self {
            skin: o.skin,
            foliage: true,
            colliders: o.colliders,
            wood_detail: WoodDetail::Full,
            foliage_detail: FoliageDetail::Full,
            scaffold: o.scaffold,
        }
    }
}

/// Accurate geometry counts and estimated byte size of a prepared export.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExportSummary {
    pub wood_triangles: u64,
    /// Rendered instanced foliage triangles (leaves, flowers and their stalks).
    pub foliage_triangles: u64,
    /// Stored element triangles before instancing.
    pub foliage_element_triangles: u64,
    /// Leaves and flowers, and the pieces their stalks are written in.
    pub foliage_instances: u64,
    pub capsule_count: usize,
    pub max_fit_error: Option<f64>,
    pub joint_count: usize,
    pub estimated_bin_bytes: u64,
    pub estimated_bytes: u64,
    /// Estimated peak concurrent bytes during encoding + browser transfer
    /// (BIN + JSON + final GLB + transfer copy).
    pub estimated_peak_bytes: u64,
}

/// A grown export owning its CPU mesh, optional rig, fitted capsules and material
/// so callers can inspect counts/estimates and write GLB bytes without regrowing.
pub struct Prepared {
    mesh: TreeMesh,
    material: MaterialParams,
    bloom: BloomParams,
    rig: Option<MotionHierarchy>,
    capsules: Vec<Capsule>,
    max_fit_error: Option<f64>,
    /// The leaf's outline texture, where its margin is cut.
    mask: Option<Vec<u8>>,
    foliage: bool,
    scaffold: Fit,
    summary: ExportSummary,
}

impl Prepared {
    /// Grows the family once through the single pipeline with the requested detail
    /// and prepares rig/collider metadata and size estimates.
    pub fn prepare(family: &Family, options: ExportOptions) -> Result<Self> {
        options.scaffold.validate()?;
        family.validate()?;
        let wood_cap = options.wood_detail.cap();
        let detail = Detail {
            min_wood_radius: 0.0,
            foliage_prefix: if options.foliage {
                options.foliage_detail.prefix()
            } else {
                1.0
            },
        };
        let (mesh, rig) = match options.skin {
            true => {
                mesh::rigged_with_detail(family, detail, wood_cap).map(|(m, r)| (m, Some(r)))?
            }
            false => (mesh::build_with_detail(family, detail, wood_cap)?, None),
        };
        let (capsules, max_fit_error) = match options.colliders {
            true => {
                let fit = colliders::fit_diagnosed(&mesh.curve, options.scaffold)?;
                (fit.capsules, fit.max_fit_error)
            }
            false => (Vec::new(), None),
        };
        let joint_count = match rig.as_ref() {
            Some(r) => rig::count_joints(&mesh, r, options.scaffold)?,
            None => 0,
        };
        let mask = match options.foliage {
            true => foliage::mask(&mesh.foliage.element)?,
            false => None,
        };
        let applied = family.applied();
        let summary = summarize(
            &mesh,
            &applied.bloom,
            options.foliage,
            mask.as_deref(),
            rig.is_some(),
            joint_count,
            &capsules,
            max_fit_error,
        )?;
        Ok(Self {
            mesh,
            material: applied.material,
            bloom: applied.bloom,
            rig,
            capsules,
            max_fit_error,
            mask,
            foliage: options.foliage,
            scaffold: options.scaffold,
            summary,
        })
    }

    pub fn summary(&self) -> ExportSummary {
        self.summary
    }

    pub fn capsules(&self) -> &[Capsule] {
        &self.capsules
    }

    pub fn max_fit_error(&self) -> Option<f64> {
        self.max_fit_error
    }

    /// Serializes the prepared scene as GLB bytes.
    pub fn to_glb(&self) -> Result<Vec<u8>> {
        write_scene(
            &Scene {
                mesh: &self.mesh,
                material: &self.material,
                bloom: &self.bloom,
                rig: self.rig.as_ref(),
                colliders: &self.capsules,
                scaffold: self.scaffold,
            },
            self.foliage,
            self.mask.as_deref(),
            Some(self.summary.estimated_bin_bytes),
        )
    }
}

/// What `write` reads: a mesh `mesh::build` or `mesh::rigged` made, with
/// its CPU wood, and what to hang on it.
pub struct Scene<'a> {
    pub mesh: &'a TreeMesh,
    /// The colours as the renderers draw them (`family.applied().material`).
    pub material: &'a MaterialParams,
    /// The flowers' rows as the mesh was grown with them
    /// (`family.applied().bloom`), which their stalks are laid from.
    pub bloom: &'a BloomParams,
    /// The mesh's own motion hierarchy (`mesh::rigged`), to skin it by.
    pub rig: Option<&'a MotionHierarchy>,
    pub colliders: &'a [Capsule],
    /// The runs that carry joints where a rig is given.
    pub scaffold: Fit,
}

/// The family's tree grown once through the pipeline and written as GLB.
pub fn export(family: &Family, options: Options) -> Result<Vec<u8>> {
    Prepared::prepare(family, options.into())?.to_glb()
}

/// The family's tree grown once with full `ExportOptions` and written as GLB.
pub fn export_with(family: &Family, options: ExportOptions) -> Result<Vec<u8>> {
    Prepared::prepare(family, options)?.to_glb()
}

/// The scene as GLB bytes (including foliage).
pub fn write(scene: &Scene) -> Result<Vec<u8>> {
    let mask = foliage::mask(&scene.mesh.foliage.element)?;
    write_scene(scene, true, mask.as_deref(), None)
}

fn write_scene(
    scene: &Scene,
    include_foliage: bool,
    mask: Option<&[u8]>,
    bin_hint: Option<u64>,
) -> Result<Vec<u8>> {
    let mesh = scene.mesh;
    let wood = mesh.wood.as_ref().ok_or(Error::InvalidInput(
        "glb export needs the CPU wood surface (mesh::build)",
    ))?;
    scene.material.validate()?;
    let runs = mesh.curve.runs.len();
    if scene.colliders.iter().any(|c| c.run as usize >= runs) {
        return Err(Error::InvalidInput("capsule run outside the curve"));
    }
    let drawable =
        |c: &Capsule| c.a.is_finite() && c.b.is_finite() && c.radius.is_finite() && c.radius >= 0.0;
    if !scene.colliders.iter().all(drawable) {
        return Err(Error::InvalidInput("capsule geometry"));
    }
    let mut doc = Doc::default();
    if let Some(hint) = bin_hint {
        doc.reserve_bin(hint)?;
    }
    let stalks = match mesh.organ.as_ref().filter(|_| include_foliage) {
        Some(organ) => stalk::stalks(&organ.instances, scene.bloom)?,
        None => stalk::Stalks::default(),
    };
    doc.materials = materials(scene.material, include_foliage, !stalks.is_empty());
    let root = doc.node(json!({ "name": "tree" }));
    let joints = match scene.rig {
        Some(rig) => Some(rig::joints(&mut doc, root, mesh, rig, scene.scaffold)?),
        None => None,
    };
    let wood_mesh = wood::wood(&mut doc, wood, joints.as_ref())?;
    let mut roots = vec![root];
    match &joints {
        Some(j) => {
            let skinned = doc.node(json!({ "name": "wood", "mesh": wood_mesh, "skin": j.skin }));
            roots.insert(0, skinned);
        }
        None => {
            let node = doc.node(json!({ "name": "wood", "mesh": wood_mesh }));
            doc.adopt(root, node);
        }
    }
    if include_foliage {
        foliage::foliage(
            &mut doc,
            root,
            mesh,
            scene.rig,
            joints.as_ref(),
            mask,
            &stalks,
        )?;
        prickle::prickles(&mut doc, root, mesh, scene.material, joints.as_ref())?;
    }
    capsules::capsules(&mut doc, root, scene.colliders, joints.as_ref());
    doc.finish(&roots)
}

fn summarize(
    mesh: &TreeMesh,
    bloom: &BloomParams,
    include_foliage: bool,
    mask: Option<&[u8]>,
    skinned: bool,
    joint_count: usize,
    capsules: &[Capsule],
    max_fit_error: Option<f64>,
) -> Result<ExportSummary> {
    let too_big = || Error::ResourceLimit("glb past the format's 4 GiB");
    let add = |a: u64, b: u64| a.checked_add(b).ok_or_else(too_big);
    let mul = |a: u64, b: u64| a.checked_mul(b).ok_or_else(too_big);

    let wood = mesh.wood.as_ref().ok_or(Error::InvalidInput(
        "glb export needs the CPU wood surface (mesh::build)",
    ))?;
    let mut wood_triangles = 0u64;
    let mut bin_bytes = 0u64;
    let mut non_empty_chunks = 0u64;
    for chunk in &wood.chunks {
        if chunk.indices.is_empty() {
            continue;
        }
        non_empty_chunks += 1;
        let vertices = (chunk.positions.len() / 3) as u64;
        let indices = chunk.indices.len() as u64;
        wood_triangles = add(wood_triangles, indices / 3)?;
        // POSITION (12) + NORMAL (12)
        bin_bytes = add(bin_bytes, align4(mul(vertices, 12)?)?)?;
        bin_bytes = add(bin_bytes, align4(mul(vertices, 12)?)?)?;
        if skinned {
            // JOINTS_0 (8) + WEIGHTS_0 (4)
            bin_bytes = add(bin_bytes, align4(mul(vertices, 8)?)?)?;
            bin_bytes = add(bin_bytes, align4(mul(vertices, 4)?)?)?;
        }
        let idx_stride = if chunk.indices.contains(&u16::MAX) {
            4
        } else {
            2
        };
        bin_bytes = add(bin_bytes, align4(mul(indices, idx_stride)?)?)?;
    }
    if skinned {
        bin_bytes = add(bin_bytes, align4(mul(joint_count as u64, 64)?)?)?;
    }

    let mut foliage_triangles = 0u64;
    let mut foliage_element_triangles = 0u64;
    let mut foliage_instances = 0u64;
    let mut foliage_groups_est = 0u64;
    if include_foliage {
        let leaves = &mesh.foliage;
        if !leaves.element.indices.is_empty() {
            let elem_tris = (leaves.element.indices.len() / 3) as u64;
            let inst = leaves.instances.len() as u64;
            if inst > 0 {
                foliage_element_triangles = add(foliage_element_triangles, elem_tris)?;
                foliage_instances = add(foliage_instances, inst)?;
                foliage_triangles = add(foliage_triangles, mul(elem_tris, inst)?)?;
                foliage_groups_est = add(
                    foliage_groups_est,
                    if skinned {
                        (joint_count as u64).max(1) * 2
                    } else {
                        2
                    },
                )?;
            }
            bin_bytes = add(
                bin_bytes,
                align4(mul(leaves.element.positions.len() as u64, 12)?)?,
            )?;
            bin_bytes = add(
                bin_bytes,
                align4(mul(leaves.element.indices.len() as u64, 4)?)?,
            )?;
            if let Some(png) = mask {
                // TEXCOORD_0 (8) and the outline's PNG
                let uv = mul(leaves.element.positions.len() as u64, 8)?;
                bin_bytes = add(bin_bytes, add(uv, align4(png.len() as u64)?)?)?;
            }
            // TRANSLATION (12) + ROTATION (16) + SCALE (12) = 40 bytes per instance
            bin_bytes = add(bin_bytes, align4(mul(inst, 40)?)?)?;
        }
        if let Some(organ) = &mesh.organ {
            let stalks = stalk::stalks(&organ.instances, bloom)?;
            let flower = foliage::flower_triangles(&organ.element, &stalks).len() as u64;
            if flower > 0 {
                let elem_tris = flower / 3;
                let florets = (0..organ.instances.len())
                    .filter(|&i| foliage::flower(&organ.instances, i))
                    .count() as u64;
                if florets > 0 {
                    foliage_element_triangles = add(foliage_element_triangles, elem_tris)?;
                    foliage_instances = add(foliage_instances, florets)?;
                    foliage_triangles = add(foliage_triangles, mul(elem_tris, florets)?)?;
                    foliage_groups_est = add(
                        foliage_groups_est,
                        if skinned {
                            (joint_count as u64).max(1)
                        } else {
                            1
                        },
                    )?;
                }
                bin_bytes = add(
                    bin_bytes,
                    align4(mul(organ.element.positions.len() as u64, 12)?)?,
                )?;
                bin_bytes = add(bin_bytes, align4(mul(flower, 4)?)?)?;
                bin_bytes = add(bin_bytes, align4(mul(florets, 40)?)?)?;
            }
            for ((points, indices), pieces) in
                [(stalk::stem(), &stalks.stems), (stalk::cup(), &stalks.cups)]
            {
                if pieces.is_empty() {
                    continue;
                }
                let (tris, n) = ((indices.len() / 3) as u64, pieces.len() as u64);
                foliage_element_triangles = add(foliage_element_triangles, tris)?;
                foliage_instances = add(foliage_instances, n)?;
                foliage_triangles = add(foliage_triangles, mul(tris, n)?)?;
                let groups = if skinned {
                    (joint_count as u64).max(1)
                } else {
                    1
                };
                foliage_groups_est = add(foliage_groups_est, groups)?;
                let mesh = 12 * points.len() as u64 + 4 * indices.len() as u64;
                bin_bytes = add(bin_bytes, add(mesh, mul(n, 40)?)?)?;
            }
        }
    }

    if let Some(thorns) = mesh.thorns.as_ref().filter(|_| include_foliage) {
        let e = &thorns.foliage.element;
        let tris = (e.indices.len() / 3) as u64;
        let n = thorns.foliage.instances.len() as u64;
        foliage_element_triangles = add(foliage_element_triangles, tris)?;
        foliage_instances = add(foliage_instances, n)?;
        foliage_triangles = add(foliage_triangles, mul(tris, n)?)?;
        let groups = match skinned {
            true => (joint_count as u64).max(1),
            false => 1,
        };
        foliage_groups_est = add(foliage_groups_est, groups)?;
        // POSITION (12) + COLOR_0 (12), the indices, and 40 a prickle.
        let mesh = 24 * e.positions.len() as u64 + 4 * e.indices.len() as u64;
        bin_bytes = add(bin_bytes, add(mesh, mul(n, 40)?)?)?;
    }

    let mut json_est = 900u64;
    json_est = add(
        json_est,
        mul(non_empty_chunks, if skinned { 720 } else { 440 })?,
    )?;
    json_est = add(json_est, mul(joint_count as u64, 340)?)?;
    json_est = add(json_est, mul(foliage_groups_est, 420)?)?;
    json_est = add(json_est, mul(capsules.len() as u64, 340)?)?;
    let total = u64::from(check_glb_lengths(json_est, bin_bytes)?);
    // Peak concurrent requirements during serialization + browser ArrayBuffer transfer:
    // staging BIN + JSON text + final GLB buffer + browser transfer copy.
    let estimated_peak_bytes = add(add(align4(bin_bytes)?, align4(json_est)?)?, mul(total, 2)?)?;

    Ok(ExportSummary {
        wood_triangles,
        foliage_triangles,
        foliage_element_triangles,
        foliage_instances,
        capsule_count: capsules.len(),
        max_fit_error,
        joint_count,
        estimated_bin_bytes: bin_bytes,
        estimated_bytes: total,
        estimated_peak_bytes,
    })
}

/// Bark, leaf, dead leaf and bloom, then a stalk and its cup where there are
/// stalks, from the family's colour rows. Every
/// one is drawn from both sides, as the renderer draws them: the wood
/// keeps small folds at its forks whose faces turn inward.
fn materials(m: &MaterialParams, include_foliage: bool, stalks: bool) -> Vec<serde_json::Value> {
    let pbr = |name: &str, rgb: [f64; 3], roughness: Option<f64>, two_sided: bool| {
        let mut pbr =
            json!({ "baseColorFactor": [rgb[0], rgb[1], rgb[2], 1.0], "metallicFactor": 0.0 });
        if let Some(r) = roughness {
            pbr["roughnessFactor"] = json!(r);
        }
        json!({ "name": name, "pbrMetallicRoughness": pbr, "doubleSided": two_sided })
    };
    let bark = pbr(
        "bark",
        [m.bark_red, m.bark_green, m.bark_blue],
        Some(m.bark_roughness),
        true,
    );
    if !include_foliage {
        return vec![bark];
    }
    let mut all = vec![
        bark,
        pbr(
            "leaf",
            [m.leaf_front_red, m.leaf_front_green, m.leaf_front_blue],
            None,
            true,
        ),
        pbr(
            "leaf.dead",
            [m.leaf_dead_red, m.leaf_dead_green, m.leaf_dead_blue],
            None,
            true,
        ),
        pbr(
            "bloom",
            [m.bloom_front_red, m.bloom_front_green, m.bloom_front_blue],
            None,
            true,
        ),
    ];
    if stalks {
        let [stalk, cup] = m.stalk_colours();
        all.push(pbr("stalk", stalk, None, true));
        all.push(pbr("cup", cup, None, true));
    }
    all
}

/// The materials' places in `materials`.
pub(crate) const BARK: usize = 0;
pub(crate) const LEAF: usize = 1;
pub(crate) const DEAD: usize = 2;
pub(crate) const BLOOM: usize = 3;
pub(crate) const STALK: usize = 4;
pub(crate) const CUP: usize = 5;
