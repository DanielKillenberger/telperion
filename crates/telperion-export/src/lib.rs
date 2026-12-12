//! A grown tree as glTF 2.0 binary (`.glb`): the wood's CPU surface, the
//! leaves and flowers instanced (`EXT_mesh_gpu_instancing`), an optional
//! skin whose joints are the motion hierarchy's scaffold limbs, and the
//! fitted collision capsules as nodes with `extras`. Native only: the
//! browser's module never links it. Tree-local Y-up metres throughout,
//! which is glTF's own frame.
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
mod rig;
mod wood;

use doc::Doc;
use serde_json::json;
pub use telperion_core::colliders::Fit;
use telperion_core::{
    colliders::{self, Capsule},
    material::MaterialParams,
    mesh::{self, TreeMesh},
    motion::MotionHierarchy,
    presets::Family,
    Error, Result,
};

/// What an export carries past the wood and foliage.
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

/// What `write` reads: a mesh `mesh::build` or `mesh::rigged` made, with
/// its CPU wood, and what to hang on it.
pub struct Scene<'a> {
    pub mesh: &'a TreeMesh,
    pub material: &'a MaterialParams,
    /// The mesh's own motion hierarchy (`mesh::rigged`), to skin it by.
    pub rig: Option<&'a MotionHierarchy>,
    pub colliders: &'a [Capsule],
    /// The runs that carry joints where a rig is given.
    pub scaffold: Fit,
}

/// The family's tree grown once through the pipeline and written as GLB.
pub fn export(family: &Family, options: Options) -> Result<Vec<u8>> {
    options.scaffold.validate()?;
    let (mesh, rig) = match options.skin {
        true => mesh::rigged(family).map(|(m, r)| (m, Some(r)))?,
        false => (mesh::build(family)?, None),
    };
    let capsules = match options.colliders {
        true => colliders::fit(&mesh.curve, options.scaffold)?,
        false => Vec::new(),
    };
    write(&Scene {
        mesh: &mesh,
        material: &family.material,
        rig: rig.as_ref(),
        colliders: &capsules,
        scaffold: options.scaffold,
    })
}

/// The scene as GLB bytes.
pub fn write(scene: &Scene) -> Result<Vec<u8>> {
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
    doc.materials = materials(scene.material);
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
    foliage::foliage(&mut doc, root, mesh, scene.rig, joints.as_ref())?;
    capsules::capsules(&mut doc, root, scene.colliders, joints.as_ref());
    doc.finish(&roots)
}

/// Bark, leaf, dead leaf and bloom, from the family's colour rows. Every
/// one is drawn from both sides, as the renderer draws them: the wood
/// keeps small folds at its forks whose faces turn inward.
fn materials(m: &MaterialParams) -> Vec<serde_json::Value> {
    let pbr = |name: &str, rgb: [f64; 3], roughness: Option<f64>, two_sided: bool| {
        let mut pbr =
            json!({ "baseColorFactor": [rgb[0], rgb[1], rgb[2], 1.0], "metallicFactor": 0.0 });
        if let Some(r) = roughness {
            pbr["roughnessFactor"] = json!(r);
        }
        json!({ "name": name, "pbrMetallicRoughness": pbr, "doubleSided": two_sided })
    };
    vec![
        pbr(
            "bark",
            [m.bark_red, m.bark_green, m.bark_blue],
            Some(m.bark_roughness),
            true,
        ),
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
    ]
}

/// The materials' places in `materials`.
pub(crate) const BARK: usize = 0;
pub(crate) const LEAF: usize = 1;
pub(crate) const DEAD: usize = 2;
pub(crate) const BLOOM: usize = 3;
