//! The mature build, written once. A request names the outputs it wants;
//! the pipeline runs the stages those outputs need, each once, in a fixed
//! dependency order:
//!
//! 1. Family: the parameter table the caller hands in.
//! 2. Skeleton: the solved tree, apical twigs cleared under a frond crown.
//! 3. Plan: the shed leaf bases hung on the stems of the solved tree, grown
//!    or handed in; then what is prepared before any triangle or leaf
//!    exists - the leaf element, the leaf plan a field reads, the
//!    quantisation box and the wood's rings, swept once for the wood and
//!    for leaves seated on it.
//! 4. Outputs: the wood surface, the leaves, the field and the structure.
//! 5. Tree mesh: the curve and leaves under their union bounds, with the CPU
//!    wood surface (`mesh::build`) or without it, as a renderer draws
//!    (`mesh::drawn`, fn-351).
//!
//! Wood and leaves read only the skeleton and the plan, so where the target
//! has threads they run concurrently, and the field beside the leaves.
//! The rings are swept once, by whichever of the wood and seated leaves
//! reaches them first; the other waits and reads them in place. Where no
//! wood is drawn, seated leaves sweep bare rings of their own. Every stage
//! keeps its own random stream and results join in a fixed order, so neither
//! the bytes nor the error depend on the schedule: where stages fail, the
//! answer is the error the build met first run in turn - the wood's, then
//! the Plan's, the leaves', the field's.
//! The rings' error is the wood's where the wood is drawn, else the leaves'.
use crate::{presets::Family, tree::Tree, Result};
#[cfg(feature = "geometry")]
use field::Grid;
use foliage::{plan, Element, Instances};
#[cfg(all(test, feature = "geometry"))]
pub(crate) use input::grown_envelope;
pub(crate) use input::{GrowInput, Inputs, PlanInput};
use surface::SurfaceMesh;
#[cfg(feature = "geometry")]
pub(crate) use surface::{distances, Joints};

/// How stages independent of each other are run. `Concurrent` falls back to
/// one stage at a time where the target has no threads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Schedule {
    #[default]
    Concurrent,
    Serial,
}

/// The outputs a caller wants. A stage nobody needs, directly or through a
/// stage that reads it, never runs.
#[derive(Debug, Clone, Copy)]
pub struct Request {
    pub wood: bool,
    /// The wood as curves, which the renderer surfaces (fn-208).
    pub curve: bool,
    /// Whether that curve carries its clusters and fillets, which drawing or
    /// cutting wood from it reads. Without them the wood, the steps and the
    /// motion are the same, and the build is shorter.
    pub curve_tables: bool,
    pub leaves: bool,
    /// Whether those leaves are drawn: their simplified copies, and the
    /// flowers among them. A measurement of the crown reads neither, and
    /// without them a finely divided leaf costs a tenth of its build.
    pub leaves_drawn: bool,
    /// The field read out to a grid (fn-257 R8).
    pub field: Option<FieldRequest>,
    pub structure: bool,
    /// Whether to export the per-limb `MotionHierarchy` rig for consumer-driven
    /// GPU/engine wind animation (`fn-388`); zero cost when false.
    pub motion: bool,
    /// Whether the leaves come with where each was laid before it was stored,
    /// a frond's with its apex (`Leaves::laid`), which a tree that is to be cut
    /// reads.
    pub laid: bool,
    /// The whole tree as plain meshes from coarse to fine. They are made from
    /// the curve and the leaves, which a request for them builds and returns.
    /// Beside the wood, its twigs come gathered too (`Outputs::twigs`).
    #[cfg(feature = "geometry")]
    pub steps: Option<steps::StepsRequest>,
    pub schedule: Schedule,
    /// The time of year flowers are drawn at, as a share of the year; none
    /// uses the family’s display phase plus its season advance.
    pub season: Option<f64>,
    /// The age drawn, in years, where the tree handed over is played through
    /// them; none is the tree's own.
    pub age: Option<f64>,
    /// Milliseconds from any fixed origin; stage timings are its differences.
    pub clock: fn() -> f64,
    /// How much of the grown tree is realized past its structure; full by
    /// default, which changes nothing.
    pub detail: Detail,
    /// Runs of a curve asked for alone whose widest ring is under this radius
    /// in metres come without clusters, unless every run is that thin.
    pub clustered: f64,
    /// Optional upper bound on CPU wood radial tessellation (`radial_segments`)
    /// applied after curve tracing so the scaffold and colliders stay exact.
    pub wood_radial_cap: Option<u32>,
    /// Each wood vertex's shares of mature bark and young shoot
    /// (`SurfaceChunk::ages`), for a consumer that colours the wood itself.
    pub bark_ages: bool,
    /// Emit every floret at full unscaled vigour alongside its canonical opening
    /// draw (`Instances::opening_draws`) so a GPU shader can evaluate the seasonal
    /// bloom window once without dropping staggered florets or double-scaling.
    pub full_bloom_phenology: bool,
}
impl Default for Request {
    fn default() -> Self {
        Self {
            wood: false,
            curve: false,
            curve_tables: true,
            leaves: false,
            leaves_drawn: true,
            field: None,
            structure: false,
            motion: false,
            laid: false,
            #[cfg(feature = "geometry")]
            steps: None,
            schedule: Schedule::default(),
            season: None,
            age: None,
            clock,
            detail: Detail::FULL,
            clustered: 0.0,
            wood_radial_cap: None,
            bark_ages: false,
            full_bloom_phenology: false,
        }
    }
}

/// Continuous generation-time level of detail for the single pipeline.
/// `Detail::FULL` (`min_wood_radius = 0.0`, `foliage_prefix = 1.0`) is
/// dormant and produces byte-identical output to existing callers. The tree
/// is always grown in full; detail reads only what is realized from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Detail {
    /// Detail floor in metres for fine twigs and bare curve runs. Shoots
    /// below it retain a primary axis and its connection to the trunk.
    /// Zero realizes every fine twig and run.
    pub min_wood_radius: f64,
    /// Target fraction of full foliage instances to pack `(0.0..=1.0]`;
    /// `1.0` packs every instance.
    pub foliage_prefix: f64,
}
impl Detail {
    pub const FULL: Self = Self {
        min_wood_radius: 0.0,
        foliage_prefix: 1.0,
    };

    /// A finite radius of zero or more and a finite prefix in `(0, 1]`.
    pub fn validate(self) -> Result<()> {
        let r = self.min_wood_radius;
        if !r.is_finite() || r < 0.0 {
            return Err(crate::Error::InvalidValue {
                field: "detail.min_wood_radius",
                value: format!("{r}"),
            });
        }
        let p = self.foliage_prefix;
        if !p.is_finite() || p <= 0.0 || p > 1.0 {
            return Err(crate::Error::InvalidValue {
                field: "detail.foliage_prefix",
                value: format!("{p}"),
            });
        }
        Ok(())
    }
}
impl Default for Detail {
    fn default() -> Self {
        Self::FULL
    }
}
impl Request {
    /// Wood, its curve and leaves: what a tree mesh is made of.
    pub fn mesh() -> Self {
        Self {
            wood: true,
            curve: true,
            leaves: true,
            ..Self::default()
        }
    }

    /// A tree mesh without its CPU wood surface: what a renderer draws.
    pub fn drawn() -> Self {
        Self {
            wood: false,
            ..Self::mesh()
        }
    }
}

/// A field request names its grid: `n` cells a side over the tree's box
/// (`field::Frame`), its limb systems opened by laterals of `limb_order` or
/// less (the family's `clumpSystemOrder` where none is given).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldRequest {
    pub n: u32,
    pub limb_order: Option<u32>,
}

/// The monotonic clock native stages are timed by; zero where the target
/// has none, and a caller there passes its own.
pub fn clock() -> f64 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        static ORIGIN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        ORIGIN
            .get_or_init(std::time::Instant::now)
            .elapsed()
            .as_secs_f64()
            * 1000.0
    }
    #[cfg(target_arch = "wasm32")]
    {
        0.0
    }
}

/// Stage 2's artifact: the grown tree.
#[derive(Debug)]
pub struct Skeleton {
    pub tree: Tree,
}

/// The placed leaves after the cull.
#[derive(Debug)]
pub struct Leaves {
    pub instances: Instances,
    /// Leaves placed before the cull.
    pub placed: usize,
    /// Leaves the cull kept.
    pub retained: usize,
    /// The union of every retained leaf, where leaves were asked for.
    pub bounds: Option<foliage::Bounds>,
    /// Where each was laid, where that was asked for (`Request::laid`).
    #[cfg(feature = "geometry")]
    pub laid: Option<Vec<[f32; 3]>>,
}

/// Node records for a consumer that reads the skeleton itself: six floats a
/// node (position, radius, start radius, base radius) and three words (parent
/// or `u32::MAX`, branch, kind as structural 0, branch 1, twig 2). The roots
/// lie outside the nodes, as in the tree: five floats a station (position,
/// half-height, half-width), run after run.
#[derive(Debug, Default)]
pub struct Structure {
    pub nodes: Vec<f64>,
    pub topology: Vec<u32>,
    pub roots: Vec<f64>,
    /// One past each run's last station.
    pub root_ends: Vec<u32>,
}

/// What each stage cost. A stage that did not run reads zero; under
/// concurrency each time is that stage's own wall time.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Stages {
    pub skeleton_ms: f64,
    /// The leaf plan a field reads.
    pub plan_ms: f64,
    /// The curves the wood is drawn from, or its rings where both are asked for.
    pub curve_ms: f64,
    /// The rings the wood and seated leaves read, swept once.
    pub rings_ms: f64,
    /// The wood's mesh step around its rings.
    pub wood_ms: f64,
    /// Placement, with the leaves' contact bounds.
    pub placement_ms: f64,
    /// The cull and the retained leaves' bounds.
    pub cull_ms: f64,
    pub field_ms: f64,
    pub steps_ms: f64,
    /// The whole request from the family on; zero from `outputs` alone.
    pub total_ms: f64,
}

/// Everything a request produced past the skeleton.
#[derive(Default)]
pub struct Outputs {
    pub element: Option<Element>,
    pub plan: Option<plan::Plan>,
    pub wood: Option<SurfaceMesh>,
    #[cfg(feature = "geometry")]
    pub curve: Option<surface::Curve>,
    pub leaves: Option<Leaves>,
    /// The flowers, where the tree's ages flower and leaves were asked
    /// for: their element and their florets (fn-216). None on every tree
    /// that flowers nowhere.
    #[cfg(feature = "geometry")]
    pub organ: Option<crate::mesh::Foliage>,
    /// The prickles on its bark, where it bears any and leaves were asked for.
    #[cfg(feature = "geometry")]
    pub thorns: Option<crate::mesh::Thorns>,
    /// The flowers' clusters, each organ in the order of `organ.instances`,
    /// where `Request::full_bloom_phenology` is set.
    #[cfg(feature = "geometry")]
    pub clusters: Option<foliage::Clusters>,
    /// The field read out to the request's grid (fn-257 R8).
    #[cfg(feature = "geometry")]
    pub field: Option<Grid>,
    pub structure: Option<Structure>,
    /// Compact 32-byte physical motion rig derived from real wood mechanics (`fn-388`).
    pub motion_rig: crate::motion::MotionRig,
    /// Opt-in per-limb motion hierarchy (`Request::motion = true`, `fn-388`).
    #[cfg(feature = "geometry")]
    pub motion: Option<crate::motion::MotionHierarchy>,
    /// The tree's steps of detail, coarsest first; empty where none were
    /// asked for.
    #[cfg(feature = "geometry")]
    pub steps: Vec<steps::Step>,
    /// The tree's twigs for a view from close by, where both its steps and
    /// its wood were asked for.
    #[cfg(feature = "geometry")]
    pub twigs: Option<steps::Twigs>,
    pub stages: Stages,
}

pub struct Built {
    pub skeleton: Skeleton,
    pub outputs: Outputs,
}

/// Stage 2: the closed-loop grower grows the family's continuous traits to
/// its age (`grow::grow`, fn-384).
pub(crate) fn skeleton(input: GrowInput) -> Result<Skeleton> {
    Ok(Skeleton {
        tree: grow::grow(input)?,
    })
}

/// The first step of expansion, which every solved tree passes, grown here
/// or handed in: where the canopy keeps the bases of its shed fronds, they
/// are hung on every stem as wood of their own, and where its fronds draw a
/// rachis each frond's axis beside them, after the radius solve so neither
/// thickens the trunk. An axis's young stations read the leaf element's
/// length, built from its rows only where an axis is drawn.
pub(crate) fn clothe(tree: &mut Tree, inputs: &Inputs, _request: Request) -> Result<()> {
    let p = &inputs.plan.canopy;
    let blade = match foliage::draws_rachis(p) {
        true => foliage::blade(&foliage::build_element(inputs.plan.element)?),
        false => 0.0,
    };
    // The stem is drawn wider toward its foot, and its fibre lies on that.
    let drawn = inputs.plan.flare(tree);
    branching::clothe(tree, p, blade, &drawn)?;
    #[cfg(feature = "geometry")]
    if let (Some(crown), Ok(twig)) = (&tree.carried, &inputs.plan.twig) {
        tree.joints = grow::joints(crown, twig, &inputs.plan);
    }
    // Even a structure-only request reads this row, before leaf planning.
    if p.apical_tuft != 0. {
        foliage::canopy_rows(*p, None)?;
        tree.validate_solved()?;
        // A direct carried field needs the terminal profile only when
        // axillary flowers depend on tucked leaf seats.
        #[cfg(feature = "geometry")]
        if _request.wood
            || _request.curve
            || _request.structure
            || _request.motion
            || _request.leaves
            || drawn::needs_axils(tree, inputs, _request)
        {
            foliage::shoot::taper(tree, &inputs.plan)?;
        }
    }
    #[cfg(feature = "geometry")]
    seat_blooms(tree, inputs, _request)?;
    Ok(())
}

/// Seats what flowers on old wood and in the fronds' axils on the drawn bark.
#[cfg(feature = "geometry")]
fn seat_blooms(tree: &mut Tree, inputs: &Inputs, request: Request) -> Result<()> {
    if !request.leaves && request.field.is_none() {
        return Ok(());
    }
    let rows = (&inputs.bloom, &inputs.plan.canopy);
    let when = (request.season, request.age);
    foliage::frond_axils::place(tree, rows, inputs.flowering, when)?;
    foliage::place_stays(tree, &inputs.bloom, when, request.full_bloom_phenology)?;
    if tree.wood_blooms.is_empty() {
        return Ok(());
    }
    let surface = &inputs.surface;
    let mut nodes = tree.wood_blooms.iter().map(|b| b.bloom.node);
    let bark = surface::AttachmentSurface::under(tree, surface, &mut nodes)?;
    for bud in &mut tree.wood_blooms {
        bud.seat = bark
            .point(bud.bloom.node as usize, bud.origin, bud.outward, bud.radius)
            .ok_or(crate::Error::InvalidInput(
                "old wood bud has no bark contact",
            ))?;
    }
    Ok(())
}

/// Runs every stage the request needs, from the family on. The family is
/// read once, into each stage's own input. A field's grid is checked
/// before any stage runs.
pub fn build(family: &Family, request: Request) -> Result<Built> {
    build_at(family, request, None)
}

/// As `build`, seating spreading cane collars at the supplied terrain height
/// in tree-local metres. The central collar defines the origin. Aerial
/// roots on spreading shrubs follow the terrain. The root plate stays level.
pub fn build_on_ground(
    family: &Family,
    request: Request,
    ground: &(dyn Fn(f64, f64) -> f64 + Sync),
) -> Result<Built> {
    build_at(family, request, Some(ground))
}

fn build_at(
    family: &Family,
    request: Request,
    ground: Option<&(dyn Fn(f64, f64) -> f64 + Sync)>,
) -> Result<Built> {
    if let Some(f) = request.field {
        field::Frame::side(f.n)?;
    }
    request.detail.validate()?;
    let started = (request.clock)();
    let mut input = GrowInput::of(family)?;
    input.min_wood_radius = request.detail.min_wood_radius;
    input.ground = ground;
    let mut skeleton = skeleton(input)?;
    let tree = &mut skeleton.tree;
    let outputs = from_tree(family, tree, request, started)?;
    Ok(Built { skeleton, outputs })
}

/// Runs stages 3+ (clothe, fit, outputs) on an already-grown `Tree` through the single pipeline.
pub(crate) fn from_tree(
    family: &Family,
    tree: &mut Tree,
    request: Request,
    started: f64,
) -> Result<Outputs> {
    from_tree_tracking(
        family,
        tree,
        request,
        started,
        #[cfg(feature = "geometry")]
        None,
    )
}

/// Whether the crown's fronds may bear clusters in their axils, which are
/// seated only when the tree is drawn.
#[cfg(feature = "geometry")]
pub(crate) fn fronds_flower(family: &Family) -> bool {
    let share = grow::flowering_share(&family.supernatural, family.bloom.flowering);
    foliage::frond_axils::flowers(&family.bloom, &family.canopy, share)
}

pub(crate) fn from_tree_tracking(
    family: &Family,
    tree: &mut Tree,
    request: Request,
    started: f64,
    #[cfg(feature = "geometry")] growth: Option<&mut crate::mesh::GrowthMetadata>,
) -> Result<Outputs> {
    request.detail.validate()?;
    // The steps are gathered from the drawn tree, so asking for them asks for
    // it from here on: clothing already differs where leaves are wanted.
    #[cfg(feature = "geometry")]
    let request = Request {
        curve: request.curve || request.steps.is_some(),
        leaves: request.leaves || request.steps.is_some(),
        ..request
    };
    let inputs = dressed(family, tree, request)?;
    // The skeleton's time keeps the clothing it always held.
    let grown = (request.clock)();
    #[cfg(feature = "geometry")]
    let mut outputs = drawn::outputs(tree, &inputs, request, growth)?;
    #[cfg(not(feature = "geometry"))]
    let mut outputs = outputs(tree, &inputs, request)?;
    outputs.stages.skeleton_ms = grown - started;
    outputs.stages.total_ms = (request.clock)() - started;
    Ok(outputs)
}

/// Makes a grown tree the one its wood and leaves are built from: the first
/// half of `from_tree`, which goes on to build them.
pub(crate) fn dressed(family: &Family, tree: &mut Tree, request: Request) -> Result<Inputs> {
    crate::memory::stage::at(crate::memory::stage::CLOTHE);
    let inputs = Inputs::grown(family, tree);
    clothe(tree, &inputs, request)?;
    grow::go_with_the_bark(tree);
    fitted(tree);
    Ok(inputs)
}

/// Gives back what growth reserved past the tree's own length before the
/// wood reserves its buffers (fn-291 R2a): a node buffer doubled while it
/// grew keeps up to twice its nodes, and 32-bit Wasm holds the spare through
/// the build.
fn fitted(tree: &mut Tree) {
    tree.nodes.shrink_to_fit();
    tree.sections.shrink_to_fit();
    tree.dead.shrink_to_fit();
    tree.frames.shrink_to_fit();
    tree.keys.shrink_to_fit();
    tree.grown.shrink_to_fit();
    tree.blooms.shrink_to_fit();
    tree.prickles.each.shrink_to_fit();
    tree.limb_ends.shrink_to_fit();
    tree.clusters.shrink_to_fit();
    tree.clustered.shrink_to_fit();
    tree.leafing.shrink_to_fit();
    tree.unfolding.shrink_to_fit();
    tree.roots.shrink_to_fit();
    tree.sky_visibility.shrink_to_fit();
}

/// Runs stages 3 and 4 on a skeleton already grown. Without the `geometry`
/// feature only the structure is built: wood, leaves and the field, which
/// reads the drawn tree, are refused there by name.
pub(crate) fn outputs(tree: &Tree, inputs: &Inputs, request: Request) -> Result<Outputs> {
    #[cfg(feature = "geometry")]
    return drawn::outputs(tree, inputs, request, None);
    #[cfg(not(feature = "geometry"))]
    planned::outputs(tree, inputs, request)
}

mod bias;
mod branching;
pub mod contract;
mod field;
mod foliage;
// Reached only by the suite, which holds a prediction to the specimen.
#[cfg(all(test, feature = "geometry"))]
mod footprint;
pub(crate) mod grow;
/// Thinnest resolved wood radius in metres (shared by surface and leaflet bounds).
pub(crate) const FINEST: f64 = 2e-4;
/// The least length and breadth a piece of wood is built at, in metres. A
/// length on its way to nothing goes with its last tenth of a millimetre, so
/// no two rings stand nearer than a 32-bit number tells apart: one 100 m out
/// resolves 8 µm. A cut leaves no shorter end or stub either.
pub(crate) const SLIVER_M: f64 = 1e-4;

mod radius;
pub(crate) mod roots;
mod surface;
mod twigs;
/// What the rest of the crate reads of the stages: the family's own checks.
pub(crate) use {
    branching::validate_skeleton,
    foliage::{build_element, canopy_rows},
};

#[cfg(feature = "geometry")]
mod counted;
#[cfg(feature = "geometry")]
mod drawn;
#[cfg(feature = "geometry")]
pub mod executor;
#[cfg(feature = "geometry")]
pub(crate) mod growth;
mod input;
pub mod measures;
#[cfg(not(feature = "geometry"))]
mod planned;
mod stage;
#[cfg(feature = "geometry")]
mod steps;
#[cfg(all(test, feature = "geometry"))]
mod tests;

/// How `family` draws the limbs of a tree where `region` cuts them.
#[cfg(all(feature = "geometry", any(test, feature = "cuts")))]
pub(crate) struct DrawnLimbs<'a> {
    pub family: &'a Family,
    pub region: &'a grow::Solid,
}

#[cfg(all(feature = "geometry", any(test, feature = "cuts")))]
impl grow::Outline for DrawnLimbs<'_> {
    fn seen(
        &self,
        tree: &Tree,
        places: &[crate::tree::CutPlace],
    ) -> Result<Vec<crate::tree::Seen>> {
        let s = Inputs::grown(self.family, tree).surface;
        surface::outline(tree, s.height, &s.params, s.extra, (self.region, places))
    }

    fn entered(&self, tree: &Tree, near: &[u32]) -> Result<Option<Vec<(u32, f64)>>> {
        let s = Inputs::grown(self.family, tree).surface;
        let into = (self.region, near);
        surface::entered(tree, s.height, &s.params, s.extra, into).map(Some)
    }
}
