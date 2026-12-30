//! Consumer skeletons are parent-before-child with structural nodes before locals.
//! During a retained advance, slices may append structure after local nodes;
//! the specimen provides a cached packed layout when a consumer reads it.
//! Timeline nodes retain their birth identity and slot after their death year;
//! the legacy envelope builder still compacts. Consumer reads exclude dead nodes.
mod bloom;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WoodBloom {
    pub bloom: Bloom,
    pub key: u64,
    pub origin: crate::math::Vec3,
    pub seat: crate::math::Vec3,
    pub outward: crate::math::Vec3,
    pub radius: f64,
    /// The way its cluster sets out: straight from the bark, or as the frond
    /// whose axil it stands in lets it.
    pub heading: crate::math::Vec3,
    /// Where in the spread of openings all of it opens, in a frond's axil;
    /// none where each flower draws its own.
    pub opening: Option<f64>,
    /// How long its fruit has been there, on a limb's end.
    pub stay: Option<Stay>,
}
mod cluster;
mod identity;
mod leafing;
mod roots;
mod section;
mod shoot;
mod stood;
mod tool;
pub use tool::CutTool;

use crate::{math::Vec3, Error, Result};
pub use bloom::{Bloom, LimbEnd, Stay};
pub use cluster::{cluster_key, Cluster};
pub use identity::NodeIdentity;
pub use leafing::{keeps, kept_share, retention, Leafing, Unfolded, FALL, KEEP, LIFE};
pub use roots::{RootBearer, RootCollar, RootRun, RootSample};
pub use section::{Section, SectionRing};
pub use shoot::{BudFate, ShootState};
pub use stood::{Before, Coat, Stood};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub enum NodeKind {
    #[default]
    Structural,
    Branch,
    Twig,
}
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Node {
    /// Stable identity, never a storage index: the scaffold specimen's birth
    /// order, or the engine phytomer's lineage key (fn-220).
    pub identity: NodeIdentity,
    pub shoot: ShootState,
    pub position: Vec3,
    /// None only at the root; otherwise strictly earlier than this node.
    pub parent: Option<u32>,
    /// Solved distal and proximal edge radii; zero before radius solving.
    pub radius: f64,
    pub start_radius: f64,
    /// Allocation at the origin of this entire branch run, not this edge.
    pub base_radius: f64,
    /// First node of the branch run; structural nodes use their own index.
    /// The run's stable identity is the identity of this first node.
    pub branch: u32,
    pub kind: NodeKind,
    /// Wood of a stem, an order-zero axis: the one trunk of a tree on one
    /// stem, or any stem of a clump. It is how a fork of stems is told from a
    /// limb, so it is carried through every read, the shoot-less ones too,
    /// where the bud's fate is not. The root is every stem's base and none.
    pub stem: bool,
    /// On the first node of a codominant sibling, the wood a fork parts off
    /// beside the primary that carries its axis on, the sibling's weight: how
    /// far it has grown in, 0 to 1, from the rate that switched it on and the
    /// ways' fraction. None on every other node. Carried through every read,
    /// as `stem` is, so the radius solve and the surface read one recorded
    /// fact.
    pub codominant: Option<f64>,
    /// A cut ended the wood here: it shows a face, and no bud.
    #[cfg_attr(
        feature = "json",
        serde(default, skip_serializing_if = "std::ops::Not::not")
    )]
    pub cut: bool,
    /// Wood of a dead limb that still stands. Whatever reads the living tree
    /// passes it by.
    #[cfg_attr(
        feature = "json",
        serde(default, skip_serializing_if = "std::ops::Not::not")
    )]
    pub dead: bool,
}
impl Node {
    pub fn root() -> Self {
        Self {
            identity: NodeIdentity::default(),
            shoot: ShootState::default(),
            position: Vec3::ZERO,
            parent: None,
            radius: 0.0,
            start_radius: 0.0,
            base_radius: 0.0,
            branch: 0,
            kind: NodeKind::Structural,
            stem: false,
            codominant: None,
            cut: false,
            dead: false,
        }
    }
}
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Diagnostics {
    /// The node budget left the tree incomplete: its framework alone exceeds
    /// the budget, or not even the least twig detail fits (`incomplete`). A
    /// tree that gave up detail to fit is whole and not capped (`reduced`).
    pub node_capped: bool,
    pub level_capped: bool,
    pub attraction_capped: bool,
    /// The twig generations a direct build at its node budget kept, in
    /// sixteenths of a generation: whole generations grown from the scaffold
    /// outward, then the share of the next one's laterals still branching
    /// rather than ending as twigs (below one generation, the share of the
    /// first generation's twigs grown at all). None where the budget did not
    /// bind the twigs. Chosen per build and never stored: a snapshot or a JSON
    /// read of the diagnostics reads none; the browser gets it as `twigDetail`.
    #[cfg_attr(feature = "json", serde(skip))]
    pub twig_detail: Option<u16>,
}
impl Diagnostics {
    /// Every axis the build grew reaches its tips. A tree that gave up
    /// detail to meet its node budget is complete.
    pub fn complete(self) -> bool {
        !(self.node_capped || self.level_capped || self.attraction_capped)
    }
    /// The build gave up twig detail to finish inside its node budget, and is
    /// whole: judged as drawn.
    pub fn reduced(self) -> bool {
        !self.node_capped && self.twig_detail.is_some()
    }
    /// Why the node budget left the tree incomplete, or none where it did not.
    /// On the direct build only the framework can stop without twig detail.
    pub fn incomplete(self) -> Option<&'static str> {
        match (self.node_capped, self.twig_detail) {
            (false, _) => None,
            (true, None) => Some("the framework alone exceeds the node budget"),
            (true, Some(_)) => Some("no twig detail fits the node budget"),
        }
    }
}
/// What a cut took of a shoot, which its leaves stand by until the year is out.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Onward {
    /// The node the cut gave it.
    pub node: u32,
    /// The first node of the piece the saw met.
    pub from: u32,
    /// The joints the shoot had from there to its tip.
    pub joints: Vec<Vec3>,
}
#[derive(Debug, Default, Clone, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Tree {
    pub nodes: Vec<Node>,
    pub crossover: usize,
    pub diagnostics: Diagnostics,
    /// The runs drawn as a cell of their stem's lattice rather than round,
    /// ordered by the last node of each. Empty on every tree that shapes none.
    /// Drawn from the tree's own rows after it is grown and never stored: a
    /// specimen or a snapshot is the skeleton, and its bytes are the ones they
    /// always were.
    #[cfg_attr(feature = "json", serde(skip))]
    pub sections: Vec<Section>,
    /// The nodes of wood that is no living shoot however thin it is, a dead
    /// frond's stalk or a loose root: ranges in node order. Its bark never
    /// shows a young shoot's colour. Never stored, as `sections`.
    #[cfg_attr(feature = "json", serde(skip))]
    pub dead: Vec<std::ops::Range<u32>>,
    /// The nodes of loose fibre, among the dead ones: strands no eye asks to
    /// be round. Never stored, as `sections`.
    #[cfg_attr(feature = "json", serde(skip))]
    pub fibre: std::ops::Range<u32>,
    /// Each node's wood's frame as the engine laid it, its heading and the
    /// side its first bud faces (y up), where the engine grew the tree:
    /// what a run seeds its frame from at its socket (fn-212, host
    /// decision 2026-10-07; every run since fn-256). Never stored, as
    /// `sections`.
    #[cfg_attr(feature = "json", serde(skip))]
    pub frames: Vec<[f32; 6]>,
    /// Each node's key, from its axis's lineage and its phytomer's place
    /// along the axis (`node_key`): what a run's leaves draw their random
    /// values by, whatever order an executor walks the runs in (fn-212,
    /// host decision 2026-10-07). Empty on a tree no engine grew, whose
    /// nodes key by their index. Never stored, as `sections`.
    #[cfg_attr(feature = "json", serde(skip))]
    pub keys: Vec<u32>,
    /// Each node's wood as the engine grew it, in metres: the internodes
    /// of the phytomers it draws, each its PA's length at its scale,
    /// summed. Record data, the same on every executor, which a run's
    /// stations are counted and split by (fn-212 D2, host decision
    /// 2026-10-07). Empty on a tree no engine grew, whose wood is its
    /// chord. Never stored, as `sections`.
    #[cfg_attr(feature = "json", serde(skip))]
    pub grown: Vec<f64>,
    /// The nodes that may flower, in branch order (fn-216). Empty on every
    /// tree whose ages bear none, and never stored, as `sections` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub blooms: Vec<Bloom>,
    /// Old-wood seats share their bearing node and have distinct lineage keys.
    #[cfg_attr(feature = "json", serde(skip))]
    pub wood_blooms: Vec<WoodBloom>,
    /// The prickles on the bark, limb by limb. Empty on every tree whose bark
    /// bears none, and never stored, as `sections` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) prickles: crate::pipeline::grow::Prickles,
    /// Where fruit that stays for years may stand. Empty where none does.
    #[cfg_attr(feature = "json", serde(skip))]
    pub limb_ends: Vec<LimbEnd>,
    /// The short shoots' tips, in node order (fn-223). Empty on every tree
    /// whose ages state no cluster, and never stored, as `sections` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub clusters: Vec<Cluster>,
    /// Whether each node is a short shoot's wood, which bears no leaf along
    /// its length (fn-223). Empty where `clusters` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub clustered: Vec<bool>,
    /// Each node's leaf retention by its wood's age (fn-248). Empty on
    /// every tree whose ages bear for ever, and never stored, as
    /// `clusters` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub leafing: Vec<Leafing>,
    /// Each node's leaves drawn within its year (fn-270 R5, R5c). Empty
    /// on a tree drawn whole, and never stored, as `leafing` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub unfolding: Vec<Unfolded>,
    /// The year the engine grew the tree to and draws it in (fn-270 R5b),
    /// which ages a rosette's fronds; none on a tree no engine grew. Never
    /// stored, as `leafing` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub year: Option<Year>,
    /// The first node of the clothing's tail: the retained leaf bases and
    /// the frond axes appended after the radius solve (fn-283). Wood past it
    /// bears no leaf; none on a tree that carries no clothing. Never stored,
    /// as `leafing` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub clothing: Option<usize>,
    /// Carried cauline crown spans from Stage 2 closed-loop growth (`fn-384`),
    /// consumed by Stage 4 optical-area spray packing. None on hand-built trees
    /// or pure apical-rosette monocots (`caulineFrac == 0`).
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) carried: Option<crate::pipeline::grow::CarriedCrown>,
    /// The joints that bear twigs this tree was laid without: the tree a cut
    /// reads its limbs from. A run goes on into wood that bears.
    #[cfg_attr(feature = "json", serde(skip))]
    pub bearing: Vec<u32>,
    /// The nodes cuts gave twigs, and shoots still growing out, in node order:
    /// how many metres the wood went on from there to its next ring, and how
    /// thick it was at that.
    #[cfg_attr(feature = "json", serde(skip))]
    pub past: Vec<(u32, [f64; 2])>,
    /// What cuts of this year took of twigs and limbs, in node order.
    #[cfg_attr(feature = "json", serde(skip))]
    pub onward: Vec<Onward>,
    /// Free tips of bearing wood marked during expansion, before the sweep.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) leafy_ends: Vec<bool>,
    /// Collar-driven surface roots, flare ridges, and buttresses laid out in
    /// Stage 2 (`pipeline/roots.rs`). Stored outside `nodes` so clump, stem,
    /// flare, and foliage readers are unaffected; includes elevated roots even at zero plate.
    #[cfg_attr(feature = "json", serde(skip))]
    pub roots: Vec<RootRun>,
    /// Living branch apices, the first node above their last fork and
    /// the share at which each terminal crown has established.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) branch_crowns: Vec<(u32, u32, f64)>,
    /// Where stem wood stopped growing, its bud dead or cut away (fn-16):
    /// such an end bears no crown. Empty on a tree no engine grew, and
    /// never stored, as `leafing` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) ended: Vec<u32>,
    /// Volumetric sky visibility (`0..=255`, `0.0` = deep interior, `1.0` = open sky)
    /// per node from the mature conversion-time `LightField`. Empty on hand-built trees.
    #[cfg_attr(feature = "json", serde(skip))]
    pub sky_visibility: Vec<u8>,
    /// Mature conversion-time volumetric `LightField` (realized foliage + neighbors +
    /// occluders, reaching ground `z = 0`) used by Stage 3 wood/roots and Stage 4
    /// foliage/organs. Never stored in JSON.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) sky_light: Option<std::sync::Arc<crate::pipeline::grow::light::LightField>>,
    /// Supernatural scale dividing Y-up world positions back to `sky_light` growth coords (`0` -> `1.0`).
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) sky_scale: f64,
    /// Rosette stem lowering offset in unscaled growth metres so lowered crowns query `sky_light` coherently.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) sky_y_shift: f64,
    /// Sorted first-node indices of basal reiteration births (`basitony > 0`).
    /// Empty (zero allocation) whenever `basitony == 0.0` so elevated forks on
    /// single-stem or dormant presets keep their exact surface socket geometry.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) basal_reiters: Vec<u32>,
    /// Posed cane collars keyed by the first node of each new axis.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) basal_feet: Vec<(u32, Vec3)>,
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) stool_spread: f64,
    /// Where the joints of its shoots stand, in metres of the drawn tree;
    /// dormant on one that carries no leafy shoots.
    #[cfg(feature = "geometry")]
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) joints: crate::pipeline::Joints,
    /// Continuous basal-clump maturity `∈ [0, 1]` computed from spring-weighted
    /// basal stem radii relative to structural collar wood radius prior to
    /// supernatural scaling (`None` when dormant or on hand-built trees).
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) basal_maturity: Option<f64>,
    /// Structural wood collar radius `r_wood` (metres) when storage parenchyma
    /// widens the outer collar (`collar.wood_radius < 1.0`); `0.0` otherwise
    /// (meaning `nodes[0].radius` is used identically).
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) root_wood_radius: f64,
    /// Local storage fraction and relief sites reconstructed with the grown skeleton.
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) tissue: Vec<f32>,
    #[cfg_attr(feature = "json", serde(skip))]
    pub(crate) callus: Vec<Callus>,
    /// The faces cuts left, in node order. Empty on a tree never cut, and
    /// never stored, as `leafing` is.
    #[cfg_attr(feature = "json", serde(skip))]
    pub faces: Vec<CutFace>,
    /// The tree it was before a cut took wood from it, stored as little.
    #[cfg_attr(feature = "json", serde(skip))]
    pub stood: Before,
}

/// The face a saw left at the end of a limb: the wood as the years laid it.
#[derive(Debug, Clone, PartialEq)]
pub struct CutFace {
    /// The node it ends: in a `Curve`, the run.
    pub at: u32,
    /// The outer radius of each yearly ring, pith to bark, in metres: one for
    /// each year this part of the limb has lived. Equal edges are a year that
    /// laid no wood.
    pub rings: Vec<f32>,
    /// How many of them the saw went through. The rest grew since.
    pub sawn: usize,
    /// The radius of the heartwood when it was cut, in metres.
    pub heartwood: f32,
    /// The plane it lies on. In a `Curve`, where that stands on the wood.
    pub plane: SawPlane,
    /// What made it, and the number its own unevenness is drawn from.
    pub tool: CutTool,
    pub seed: u32,
    /// The number the wood itself is drawn from: its limb's own, whatever cuts
    /// it, where and when.
    pub wood: u32,
    pub grain: Grain,
    /// How the whole limb was drawn where the saw met it.
    pub drawn: Drawn,
}

impl CutFace {
    /// True where a blade left it flat, and no break its splinters.
    pub fn is_flat(&self) -> bool {
        self.tool.splinter == 0.0
    }
}

#[cfg(test)]
impl CutFace {
    /// A face at node `at` that looks along `normal`, and no more to it.
    pub(crate) fn plain(at: u32, normal: Vec3) -> Self {
        Self {
            at,
            rings: Vec::new(),
            sawn: 0,
            heartwood: 0.,
            plane: SawPlane { normal, offset: 0. },
            tool: CutTool::CHAINSAW,
            seed: 0,
            wood: 0,
            grain: Grain::default(),
            drawn: Drawn::default(),
        }
    }
}

/// How a limb was drawn where it was cut, beside the wood it has there.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Drawn {
    /// The radius it was drawn with, over the wood's own.
    pub girth: f64,
    /// Metres from the wood's middle to the drawn one, where the tree is drawn.
    pub aside: [f64; 3],
}

/// How a tree's wood holds together, which a break follows: its family's own
/// rows (`/material/woodRays`, `/material/cutBarkShare`, `/surface/spiralGrain`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Grain {
    /// How broad its rays are: wood parts along them.
    pub rays: f64,
    /// The bark's share of the radius.
    pub bark: f64,
    /// How far its grain winds round the stem.
    pub spiral: f64,
}

/// The plane a saw went along. The wood it took lay where
/// `normal · p > offset`; the face looks the same way.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SawPlane {
    pub normal: Vec3,
    pub offset: f64,
}

/// Where a cut meets a limb's wood: the share `share` of the way to `node` from
/// the node before, its middle at `wood`, on a face that looks along `normal`.
#[derive(Debug, Clone, Copy)]
#[cfg_attr(not(any(test, feature = "cuts")), allow(dead_code))]
pub(crate) struct CutPlace {
    pub node: u32,
    pub share: f64,
    pub wood: Vec3,
    pub normal: Vec3,
}

/// How a limb is drawn where a cut meets it, and the face it goes in by, which
/// may be another than its wood's. None where the drawn limb misses the cut.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seen {
    pub middle: Vec3,
    pub radius: f64,
    pub plane: Option<SawPlane>,
}

/// The year a tree is drawn in (fn-270 R5b): its age in years, whole or a
/// fraction into its last, how often its buds have opened by then, and its
/// stem's days from the whole age to budburst and of a shoot's elongation and
/// a leaf's expansion (`telperion_space::unfold::Season`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Year {
    pub age: f64,
    pub springs: u32,
    pub budburst: f64,
    pub elongation: f64,
    pub expansion: f64,
}

/// A 32-bit finaliser: the one the leaves' draws already use.
pub fn mix32(z: u32) -> u32 {
    crate::support::mix32(z)
}

/// A node's key: its axis's lineage and its phytomer's place along the
/// axis, mixed.
pub fn node_key(lineage: u64, place: usize) -> u32 {
    let low = mix32(lineage as u32);
    let high = mix32(low ^ (lineage >> 32) as u32);
    mix32(high ^ place as u32)
}

/// The random stream a run's leaves draw from: the family's seed and the
/// key of the run's first node (fn-212, host decision 2026-10-07).
pub fn leaf_stream(seed: u32, key: u32) -> u32 {
    mix32(seed ^ 0x2c9e_1a7f ^ key)
}

impl Tree {
    /// Share of the stem's bending capacity its surface roots carry: the plate
    /// the tree got, `Σ a b² / r_wood³` over its primary roots.
    pub fn root_plate(&self) -> f64 {
        let Some(root) = self.nodes.first() else {
            return 0.0;
        };
        let wood = if self.root_wood_radius > 0.0 {
            self.root_wood_radius
        } else {
            root.radius
        };
        let collars = self.roots.iter().filter_map(|r| r.collar);
        let modulus: f64 = collars.map(|c| c.width_a * c.height_b * c.height_b).sum();
        modulus / (wood * wood * wood)
    }

    /// Distal node of each realized edge that carries a foliage spray.
    /// A surface sweep and its occupancy audit use the same joints.
    pub fn bearing_edges(&self) -> impl Iterator<Item = usize> + '_ {
        self.carried
            .iter()
            .flat_map(|c| &c.bearers)
            .flat_map(|b| &b.spans)
            .map(|s| s.node as usize)
    }

    /// Fraction of a socket's bark and support still shared with its parent.
    pub(crate) fn socket_share(&self, node: usize) -> f64 {
        if self.cane_foot(node).is_some() {
            1. - crate::math::smoothstep(0., 0.5, self.stool_spread)
        } else {
            1.
        }
    }

    pub(crate) fn grounded_cane(&self, node: usize) -> bool {
        self.stool_spread >= 0.5 && self.cane_foot(node).is_some()
    }

    /// Ground attachment of a spreading basal shoot, in tree coordinates.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn cane_foot(&self, node: usize) -> Option<Vec3> {
        if self.basal_feet.is_empty() {
            return None;
        }
        let k = self
            .basal_feet
            .binary_search_by_key(&u32::try_from(node).ok()?, |pair| pair.0)
            .ok()?;
        Some(self.basal_feet[k].1)
    }

    /// Whether `node` is the first node of a basal reiteration birth (`basitony > 0`).
    /// O(1) `false` on every dormant (`basitony == 0.0`) or hand-built tree.
    #[inline]
    pub fn is_basal_reiter(&self, node: usize) -> bool {
        !self.basal_reiters.is_empty()
            && u32::try_from(node).is_ok_and(|id| self.basal_reiters.binary_search(&id).is_ok())
    }

    /// Whether node `i` is a short shoot's wood (`clustered`).
    /// Whether node `i` is the clothing's wood (`clothing`), which bears
    /// no leaf.
    pub fn in_clothing(&self, i: usize) -> bool {
        self.clothing.is_some_and(|first| i >= first)
    }
    pub fn is_clustered(&self, i: usize) -> bool {
        self.clustered.get(i).copied().unwrap_or(false)
    }
    /// Node `i`'s leaf retention (`leafing`): every station kept where the
    /// tree records none.
    pub fn leafing(&self, i: usize) -> Leafing {
        self.leafing.get(i).copied().unwrap_or(Leafing::ALL)
    }
    /// Node `i`'s leaves drawn within its year (`unfolding`): whole where
    /// the tree records none.
    pub fn unfolding(&self, i: usize) -> Unfolded {
        self.unfolding.get(i).copied().unwrap_or(Unfolded::WHOLE)
    }
    /// Node `i`'s key (`keys`), or its index where no engine grew it.
    pub fn key(&self, i: usize) -> u32 {
        self.keys.get(i).copied().unwrap_or(i as u32)
    }
    /// True when this tree carries a volumetric sky-visibility field or per-node values.
    pub fn has_sky_visibility(&self) -> bool {
        self.sky_light.is_some() || !self.sky_visibility.is_empty()
    }
    /// Sample volumetric sky visibility in `[0, 1]` at a Y-up tree-space point.
    /// Returns `1.0` on trees without a volumetric `sky_light` field.
    pub fn sample_sky_visibility(&self, pos_yup: Vec3) -> f64 {
        let Some(field) = self.sky_light.as_deref() else {
            return 1.0;
        };
        let inv = if self.sky_scale > 1e-9 {
            1.0 / self.sky_scale
        } else {
            1.0
        };
        let z = (pos_yup.y * inv + self.sky_y_shift).max(0.0);
        field.sample([pos_yup.x * inv, -pos_yup.z * inv, z])
    }
    /// Quantized (`0..=255`) volumetric sky visibility at a Y-up tree-space point.
    pub fn quantized_sky_visibility(&self, pos_yup: Vec3) -> u8 {
        crate::pipeline::grow::light::quantize_sky_visibility(self.sample_sky_visibility(pos_yup))
    }
    /// Volumetric sky visibility in `[0, 1]` at wood node `i`.
    pub fn node_sky_visibility(&self, i: usize) -> f64 {
        if let Some(&v) = self.sky_visibility.get(i) {
            return f64::from(v) * (1.0 / 255.0);
        }
        if self.sky_light.is_some() {
            return self.sample_sky_visibility(self.nodes[i].position);
        }
        1.0
    }
    /// Node `i`'s grown wood (`grown`), or its chord from its parent where
    /// no engine grew it.
    pub fn grown_length(&self, i: usize) -> f64 {
        self.grown.get(i).copied().unwrap_or_else(|| {
            let n = &self.nodes[i];
            n.parent.map_or(0.0, |p| {
                self.nodes[p as usize].position.distance(n.position)
            })
        })
    }
    /// The side a run seeds its frame from: its attachment's laid side,
    /// where the engine laid the tree's frames.
    pub(crate) fn seed_side(&self, attach: usize) -> Option<crate::math::Vec3> {
        let f = self.frames.get(attach)?.map(f64::from);
        Some(crate::math::Vec3::new(f[3], f[4], f[5]))
    }
    /// The wood a canopy or a twig layer measures itself against: the thickest
    /// stem leaving the root, read through whatever radius the caller trusts.
    /// The root carries every stem's pipe together, so a clump has to measure
    /// one stem rather than the combined trunk none of its shoots would ever
    /// read as slender beside; a tree on one stem measures the root itself,
    /// which IS that stem's own base, and so is left exactly where it was.
    /// A clump that parts above the ground is measured the same way, at the
    /// fork: the node two stems leave, which a limb never is, so a single stem
    /// still has no fork to find.
    pub(crate) fn stem_radius(&self, radius: impl Fn(usize) -> f64) -> f64 {
        if self.nodes.is_empty() {
            return 0.0;
        }
        // What each node parts into: every child of the root, as a clump born
        // there has always been counted, and stems above it.
        let parts = |i: usize, n: &Node| i == 0 || n.stem;
        let mut runs = vec![0_u8; self.nodes.len()];
        for n in self.nodes.iter().skip(1) {
            let p = n.parent.unwrap() as usize;
            if parts(p, n) {
                runs[p] = runs[p].saturating_add(1);
            }
        }
        let Some(fork) = runs.iter().position(|&r| r > 1) else {
            return radius(0);
        };
        let parted = || {
            self.nodes
                .iter()
                .enumerate()
                .skip(1)
                .filter(move |(_, n)| n.parent == Some(fork as u32) && parts(fork, n))
        };
        let widest = parted().map(|(i, _)| radius(i)).fold(0.0, f64::max);
        // A fork growing in moves the measure from the root to the fork by as
        // much as its siblings have grown; stems no fork recorded part whole.
        let grown = parted()
            .filter_map(|(_, n)| n.codominant)
            .fold(None, |most: Option<f64>, w| {
                Some(most.map_or(w, |m| m.max(w)))
            })
            .unwrap_or(1.0);
        widest - (widest - radius(0)) * (1.0 - grown)
    }
    /// Conversion records only live bearing tips, in node emission order.
    pub(crate) fn branch_crown(&self, apex: usize) -> Option<(usize, f64)> {
        let i = self
            .branch_crowns
            .binary_search_by_key(&(apex as u32), |c| c.0)
            .ok()?;
        let (_, first, share) = self.branch_crowns[i];
        Some((first as usize, share))
    }

    /// The distal node of every order-zero axis, in birth order: where a stem
    /// stops carrying itself further. A stem apex may still bear laterals and
    /// a twig layer, so it is the last node of the stem run rather than a
    /// childless node.
    pub fn stem_apices(&self) -> Vec<usize> {
        let mut carried = vec![false; self.nodes.len()];
        for n in self.nodes.iter().skip(1) {
            if n.stem {
                carried[n.parent.unwrap() as usize] = true;
            }
        }
        let mut found: Vec<usize> = (1..self.nodes.len())
            .filter(|&i| self.nodes[i].stem && !carried[i])
            .collect();
        // One apex a stem, so a handful: an insertion sort on the unique
        // identity gives the library sort's order in a fraction of its code,
        // which the slim field binding carries.
        for i in 1..found.len() {
            let mut j = i;
            while j > 0 && self.nodes[found[j - 1]].identity > self.nodes[found[j]].identity {
                found.swap(j - 1, j);
                j -= 1;
            }
        }
        found
    }
    pub fn validate(&self) -> Result<()> {
        if self.nodes.len() > u32::MAX as usize || self.crossover > self.nodes.len() {
            return Err(Error::InvalidInput("tree length"));
        }
        self.validate_range(0..self.nodes.len(), false)
    }
    pub(crate) fn validate_range(&self, range: std::ops::Range<usize>, solved: bool) -> Result<()> {
        for i in range {
            let n = &self.nodes[i];
            if solved && n.radius <= 0.0 {
                return Err(Error::InvalidInput("unsolved radii"));
            }
            if !n.position.is_finite()
                || ![n.radius, n.start_radius, n.base_radius]
                    .iter()
                    .all(|r| r.is_finite() && *r >= 0.0)
                || n.start_radius < n.radius
            {
                return Err(Error::InvalidInput("node position or radius"));
            }
            if (i == 0 && n.parent.is_some())
                || (i > 0 && !n.parent.is_some_and(|p| (p as usize) < i))
            {
                return Err(Error::InvalidInput("parent order"));
            }
            if n.branch as usize > i {
                return Err(Error::InvalidInput("branch index"));
            }
        }
        Ok(())
    }
    pub fn validate_solved(&self) -> Result<()> {
        self.validate()?;
        if self.nodes.iter().any(|n| n.radius <= 0.0) {
            return Err(Error::InvalidInput("unsolved radii"));
        }
        let ordered = self.sections.windows(2).all(|w| w[0].node < w[1].node);
        let held = self
            .sections
            .iter()
            .all(|s| (s.node as usize) < self.nodes.len() && s.is_finite());
        if !ordered || !held {
            return Err(Error::InvalidInput("run sections"));
        }
        if !self.roots.iter().enumerate().all(|(i, r)| {
            r.is_valid(i)
                && r.bearer.is_none_or(|b| {
                    b.node > 0
                        && (b.node as usize) < self.nodes.len()
                        && (0.0..=1.0).contains(&b.fraction)
                        && r.collar.is_none()
                        && r.parent.is_none()
                })
        }) {
            return Err(Error::InvalidInput("root runs"));
        }
        Ok(())
    }
    /// Whether `node` is of dead wood (`dead`).
    pub fn is_dead(&self, node: usize) -> bool {
        if self.nodes[node].dead {
            return true;
        }
        let at = self.dead.partition_point(|r| r.end as usize <= node);
        self.dead.get(at).is_some_and(|r| r.start as usize <= node)
    }
    /// Its nodes but those of dead limbs.
    pub fn living(&self) -> impl Iterator<Item = &Node> + Clone {
        self.nodes.iter().filter(|n| !n.dead)
    }
    /// Whether `node` is where a dead limb meets the living wood it stands on.
    pub fn is_dead_foot(&self, node: usize) -> bool {
        let on = |p: u32| !self.nodes[p as usize].dead;
        self.nodes[node].dead && self.nodes[node].parent.is_some_and(on)
    }
    /// The section the run ending at `node` is drawn as, if it is shaped.
    pub fn section(&self, node: usize) -> Option<&Section> {
        if self.sections.is_empty() {
            return None;
        }
        self.sections
            .binary_search_by_key(&node, |s| s.node as usize)
            .ok()
            .map(|i| &self.sections[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A trunk from the root to `fork` metres, two runs above it, the second
    /// of them a stem if `second` and a limb if not, and a second stem at the
    /// root if `clump`.
    fn tree(fork: f64, second: bool, clump: bool) -> Tree {
        let node = |y: f64, parent: Option<u32>, radius: f64| Node {
            position: Vec3::new(0.0, y, 0.0),
            parent,
            radius,
            stem: true,
            ..Node::root()
        };
        let mut nodes = vec![
            node(0.0, None, 0.3),
            node(fork, Some(0), 0.28),
            node(4.0, Some(1), 0.2),
            node(4.0, Some(1), 0.15),
        ];
        nodes[3].stem = second;
        if clump {
            nodes.push(node(3.0, Some(0), 0.25));
        }
        Tree {
            crossover: nodes.len(),
            nodes,
            ..Tree::default()
        }
    }

    #[test]
    fn a_fork_growing_in_moves_the_measure_from_the_root_by_its_weight() {
        let radius = |t: &Tree| t.stem_radius(|i| t.nodes[i].radius);
        let grown = |weight: f64| {
            let mut t = tree(1.0, true, false);
            t.nodes[3].codominant = Some(weight);
            radius(&t)
        };
        // A sibling of next to no weight leaves the root's measure, a whole
        // one the fork's, and the ones between walk from one to the other.
        assert!((grown(1e-9) - 0.3).abs() < 1e-9);
        assert_eq!(grown(1.0), 0.2);
        assert!((grown(0.5) - 0.25).abs() < 1e-12);
    }

    #[test]
    fn a_clump_is_measured_by_its_largest_stem_wherever_it_parts() {
        let radius = |t: &Tree| t.stem_radius(|i| t.nodes[i].radius);
        // One stem with a limb: the root, as it always was.
        assert_eq!(radius(&tree(1.0, false, false)), 0.3);
        // Two stems at the root: the larger of them, as fn-38 measured it.
        assert_eq!(radius(&tree(1.0, false, true)), 0.28);
        assert_eq!(radius(&tree(1.0, true, true)), 0.28);
        // Two stems parting at a metre: the larger of them, not the trunk.
        assert_eq!(radius(&tree(1.0, true, false)), 0.2);
        // A read that dropped every bud's fate still tells them apart.
        let mut shootless = tree(1.0, false, false);
        for n in &mut shootless.nodes {
            n.shoot = ShootState::default();
        }
        assert_eq!(radius(&shootless), 0.3);
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Callus {
    pub node: u32,
    pub direction: Vec3,
    pub radius: f64,
    pub healing: f64,
}
