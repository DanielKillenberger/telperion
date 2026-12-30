//! One engine-neutral mesh per parameter family. Renderers consume this and nothing else.
use crate::{
    foliage, pipeline,
    presets::Family,
    surface::{Bounds, SurfaceMesh},
    Error, Result,
};
pub use pipeline::growth::GrowthMetadata;
pub use pipeline::Detail;

/// One element mesh drawn once per instance matrix.
#[derive(Debug, Clone)]
pub struct Foliage {
    pub element: foliage::Element,
    pub instances: foliage::Instances,
}

/// The prickles on a tree's bark: a cone of cork, once for each place one
/// stands at. The surface coordinate runs along it from 0 at the bark, whose
/// colour it has there, to 1 at its point.
#[cfg(feature = "geometry")]
#[derive(Debug, Clone)]
pub struct Thorns {
    pub foliage: Foliage,
    /// How long one is where its placement's scale is 1, in metres.
    pub length: f64,
    /// How thick the limb under each is, in metres: how old its bark looks.
    pub radii: Vec<f32>,
    /// The run of the curve each stands on; empty where no curve was asked for.
    pub runs: Vec<u32>,
}

#[cfg(feature = "geometry")]
impl Thorns {
    /// The colour of its cork: linear red, green and blue.
    pub const CORK: [f32; 3] = [0.29, 0.255, 0.22];

    /// How wide one `length` metres long stands across a limb of `radius`, as a
    /// share of its form: its foot is as wide as it is long until the wood is
    /// too thin for that. A renderer narrows it along X by this.
    pub fn across(length: f64, radius: f64) -> f64 {
        let wide = length / (0.7 * radius);
        1.0 / (1.0 + wide * wide).sqrt()
    }

    /// The same of each that stands, in the order of its placements.
    pub fn widths(&self) -> impl Iterator<Item = f32> + '_ {
        let placed = &self.foliage.instances;
        let stood = placed.leaves.iter().zip(&self.radii);
        stood.map(|(&leaf, &radius)| {
            Self::across(placed.reference.scale(leaf) * self.length, radius.into()) as f32
        })
    }
}

/// Everything a renderer needs for one tree: the wood as curves, which the
/// renderer surfaces at the screen's error (fn-208), foliage as one element
/// plus its instances, and the union bounds. `wood` is the same wood as the
/// pipeline's CPU reference build, an indexed surface, for consumers without
/// a GPU: built by `build`, and none from `drawn`, the renderer's tree, which
/// surfaces the curve on the device instead (fn-351).
#[derive(Debug, Clone)]
pub struct TreeMesh {
    pub wood: Option<SurfaceMesh>,
    #[cfg(feature = "geometry")]
    pub curve: crate::surface::Curve,
    pub foliage: Foliage,
    /// The flowers, drawn as a second foliage with colours of their own;
    /// none where the tree flowers nowhere (fn-216).
    #[cfg(feature = "geometry")]
    pub organ: Option<Foliage>,
    /// The prickles on its bark; none where it bears none.
    #[cfg(feature = "geometry")]
    pub thorns: Option<Thorns>,
    /// The box round the buffers this mesh carries: the wood's, the leaves'
    /// and the flowers'. The wood's is the CPU surface's where `build` made
    /// one and the curve's where `drawn` made none, so `build` and `drawn`
    /// give different boxes for one tree.
    /// The surface is the curve cut into polygons and stored in float32, and
    /// that rounding steps outside the curve's analytic box, or stops inside
    /// it, by up to about 2e-5 m (measured on the shipped presets at seed 42,
    /// fn-351). Each box holds exactly what its own mesh draws.
    pub bounds: Bounds,
    /// Portable physical motion parameters for consumer-driven wind animation (`fn-388`).
    pub motion: crate::motion::MotionRig,
}
impl TreeMesh {
    /// The CPU surface's vertices; none where it was not built (`drawn`).
    pub fn wood_vertices(&self) -> Option<usize> {
        self.wood.as_ref().map(SurfaceMesh::vertices)
    }
    /// The CPU surface's triangles; none where it was not built (`drawn`).
    pub fn wood_triangles(&self) -> Option<usize> {
        self.wood.as_ref().map(SurfaceMesh::triangles)
    }
    pub fn foliage_instances(&self) -> usize {
        self.foliage.instances.len()
    }
    /// How tall the tree stands, in metres. The box leaves room over a cut for
    /// what its tool tore, and leaves beside it reach past it: where no wood
    /// has grown higher, the tree is as tall as it was cut. Wood counts by its
    /// middle: a bough lying beside the cut can stand over it by its flank.
    #[cfg(feature = "geometry")]
    pub fn height(&self) -> f64 {
        /// A cut limb's own end lies this close to its plane.
        const SAME: f64 = 0.005;
        if self.curve.saws.is_empty() {
            return self.bounds.max.y;
        }
        let ended = self.curve.saws.iter().filter(|saw| saw.years > 0);
        let cut = ended
            .map(|saw| self.curve.cut_top(saw))
            .fold(f64::MIN, f64::max);
        if self.curve.middles().any(|at| at.y > cut + SAME) {
            return self.bounds.max.y;
        }
        self.bounds.max.y.min(cut)
    }
}

impl From<foliage::Bounds> for Bounds {
    fn from(b: foliage::Bounds) -> Self {
        Self {
            min: b.min,
            max: b.max,
        }
    }
}

fn refused(at: f64) -> Error {
    Error::InvalidValue {
        field: "age",
        value: format!("{at}"),
    }
}

pub(crate) fn union(a: Option<Bounds>, b: Option<Bounds>) -> Option<Bounds> {
    a.into_iter().chain(b).reduce(Bounds::with)
}

/// Grows the skeleton, plaits the wood surface and places the culled foliage.
pub fn build(family: &Family) -> Result<TreeMesh> {
    build_with_detail(family, pipeline::Detail::FULL, None)
}

fn validate_wood_radial_cap(cap: Option<u32>) -> Result<()> {
    if let Some(radial_segments) = cap {
        crate::surface::SurfaceParams {
            radial_segments,
            ..crate::surface::SurfaceParams::default()
        }
        .validate()?;
    }
    Ok(())
}

/// `build` at a generation-time level of detail with an optional CPU wood
/// radial tessellation cap, routed through the single private pipeline.
/// `Detail::FULL` with `None` matches `build`, byte for byte.
pub fn build_with_detail(
    family: &Family,
    detail: pipeline::Detail,
    wood_radial_cap: Option<u32>,
) -> Result<TreeMesh> {
    detail.validate()?;
    validate_wood_radial_cap(wood_radial_cap)?;
    let request = pipeline::Request {
        detail,
        wood_radial_cap,
        ..pipeline::Request::mesh()
    };
    assembled(pipeline::build(family, request)?.outputs)
}

/// `build` with its per-limb motion hierarchy from the same build
/// (`Request::motion`), for a consumer that rigs the wood and its leaves.
pub fn rigged(family: &Family) -> Result<(TreeMesh, crate::motion::MotionHierarchy)> {
    rigged_with_detail(family, pipeline::Detail::FULL, None)
}

/// `rigged` at a generation-time level of detail with an optional CPU wood
/// radial tessellation cap, routed through the single private pipeline.
/// `Detail::FULL` with `None` matches `rigged`, byte for byte.
pub fn rigged_with_detail(
    family: &Family,
    detail: pipeline::Detail,
    wood_radial_cap: Option<u32>,
) -> Result<(TreeMesh, crate::motion::MotionHierarchy)> {
    detail.validate()?;
    validate_wood_radial_cap(wood_radial_cap)?;
    let request = pipeline::Request {
        motion: true,
        detail,
        wood_radial_cap,
        ..pipeline::Request::mesh()
    };
    let mut outputs = pipeline::build(family, request)?.outputs;
    let missing = Error::InvalidInput("rigged mesh needs its motion hierarchy");
    let rig = outputs.motion.take().ok_or(missing)?;
    Ok((assembled(outputs)?, rig))
}

/// The tree a renderer draws: `build`'s curve, leaves, flowers and bounds,
/// with no CPU wood surface, which the renderer never reads (fn-351).
pub fn drawn(family: &Family) -> Result<TreeMesh> {
    drawn_with_detail(family, pipeline::Detail::FULL)
}

/// `drawn`, with the skeleton it was drawn from, for a caller that measures
/// the very tree it shows.
pub fn drawn_with_tree(family: &Family) -> Result<(crate::tree::Tree, TreeMesh)> {
    let built = pipeline::build(family, pipeline::Request::drawn())?;
    Ok((built.skeleton.tree, assembled(built.outputs)?))
}

/// A fully grown tree at a generation-time level of detail. Wood below
/// `detail.min_wood_radius` is reduced while retaining the shoots and
/// connections supporting the `detail.foliage_prefix` share of its leaves.
/// `Detail::FULL` is `drawn`, byte for byte.
pub fn drawn_with_detail(family: &Family, detail: pipeline::Detail) -> Result<TreeMesh> {
    let request = pipeline::Request {
        detail,
        ..pipeline::Request::drawn()
    };
    assembled(pipeline::build(family, request)?.outputs)
}

/// Incremental annual growth session with within-year phenology unfolding
/// (autumn colouring, deciduous leaf fall, winter dormancy, spring shoot
/// elongation and leaf expansion) routed through the single pipeline (`fn-387`).
#[cfg_attr(test, derive(Clone))]
pub struct GrowthSession {
    family: Family,
    horizon: u32,
    inner: pipeline::grow::GrowthSession,
    /// The age it was last grown to, at which a cut finds its twigs.
    at: f64,
    /// The summer wood a pointer picks from, made on the first pick after
    /// a year or a cut and let go by the next (`pick_wood`).
    wood: Option<pick::DrawnWood>,
}

/// A session that waits between its years, as most of a growing forest does,
/// and is held small until `wake`. It is the same session after, bit for bit.
pub struct RestingSession {
    session: GrowthSession,
    small: Option<pipeline::grow::Small>,
}

impl RestingSession {
    pub fn new(session: GrowthSession) -> Self {
        let mut resting = Self {
            session,
            small: None,
        };
        resting.rest();
        resting
    }

    /// The session itself, until `rest`.
    pub fn wake(&mut self) -> Result<&mut GrowthSession> {
        if let Some(small) = &self.small {
            small.give(&mut self.session.inner)?;
            self.small = None;
        }
        Ok(&mut self.session)
    }

    /// What `job` reads from the session. Reading changes nothing, so the
    /// session is small again without being written anew.
    pub fn read<T>(&mut self, job: impl FnOnce(&GrowthSession) -> T) -> Result<T> {
        if let Some(small) = &self.small {
            small.give(&mut self.session.inner)?;
        }
        let read = job(&self.session);
        if self.small.is_some() {
            pipeline::grow::Small::leave(&mut self.session.inner);
        }
        Ok(read)
    }

    /// Holds the session small again. Where there is no room to write it, it
    /// waits as it is.
    pub fn rest(&mut self) {
        if self.small.is_none() {
            self.session.wood = None;
            self.small = pipeline::grow::Small::take(&mut self.session.inner).ok();
        }
    }

    /// Whole years grown so far.
    pub fn committed(&self) -> u32 {
        self.session.committed()
    }

    /// The whole age at which the tree is seen as it stands.
    pub fn age(&self) -> u32 {
        self.session.age()
    }

    /// Bytes the tree takes as it waits.
    pub fn held(&self) -> usize {
        self.session.inner.held() + self.small.as_ref().map_or(0, pipeline::grow::Small::held)
    }

    /// The whole tree as bytes, for `taken` to go on with elsewhere. It stays
    /// here too, also where it is refused.
    pub fn carried(&mut self) -> Result<Vec<u8>> {
        self.rest();
        let small = self.small.as_ref().ok_or(Error::Memory {
            store: "carried tree",
            needed: self.session.inner.held() as u64,
        })?;
        let mut state = pipeline::grow::carry::write(&self.session.inner, small)?;
        let at = self.session.at.to_le_bytes();
        state.try_reserve(at.len()).map_err(|_| Error::Memory {
            store: "carried tree",
            needed: at.len() as u64,
        })?;
        state.extend(at);
        Ok(state)
    }

    /// The tree of `family` that `carried` wrote. One written before it wrote
    /// the day too is cut as on the day of the family's age.
    pub fn taken(family: Family, mut state: &[u8]) -> Result<Self> {
        let mut session = GrowthSession::begin(family)?;
        let small = pipeline::grow::carry::read(&mut session.inner, &mut state)?;
        if let Some(at) = state.first_chunk() {
            session.at = f64::from_le_bytes(*at);
        }
        Ok(Self {
            session,
            small: Some(small),
        })
    }
}

impl GrowthSession {
    /// Start a validated incremental session at year 0 up to `family.age`.
    pub fn begin(family: Family) -> Result<Self> {
        family.validate()?;
        let age = family.age;
        if !age.is_finite() || age.fract() != 0.0 || age < 1.0 || age > f64::from(u32::MAX) {
            return Err(Error::InvalidValue {
                field: "age",
                value: format!("{age}"),
            });
        }
        let traits = family.traits.to_traits();
        let mc = pipeline::grow::ModelConstants::default();
        let inner =
            pipeline::grow::GrowthSession::begin(traits, mc, u64::from(family.skeleton.seed));
        Ok(Self {
            family,
            horizon: age as u32,
            inner,
            at: age,
            wood: None,
        })
    }

    /// Current committed summer crown in local grower coordinates.
    pub fn crown_summary(&self) -> crate::CrownSummary {
        self.inner.crown_summary()
    }

    /// Replace the neighbours for subsequent years, in stable order.
    /// Exchange committed summaries before advancing any tree in a wave.
    /// An empty vector leaves no neighbour, and the solid obstacles as they
    /// were. Invalid crowns fail on growth.
    pub fn set_external_canopies(&mut self, canopies: Vec<crate::ExternalCanopy>) {
        self.inner.set_external_canopies(canopies);
    }

    /// Replace the solid obstacles for subsequent years. An empty vector
    /// leaves none, and the neighbours as they were. An unsound occluder, or
    /// an opaque one around the root collar, fails the next growth call.
    pub fn set_occluders(&mut self, occluders: Vec<crate::Occluder>) {
        self.inner.set_occluders(occluders);
    }

    /// Remove every part of the tree inside `region`, as the committed year
    /// draws it in summer. An axis, down to the finest twig, is severed where
    /// it first enters the region and loses all it carried beyond; a cut twig
    /// stays a stub. The years that follow answer
    /// the wound by the family's own traits.
    #[cfg(any(test, feature = "cuts"))]
    pub fn cut(&mut self, region: &crate::Solid) -> Result<crate::CutOutcome> {
        self.cut_with(region, &crate::tree::CutTool::default())
    }

    /// The same with the tool that leaves its marks on the wood. It changes
    /// how the cut looks and nothing the tree does after.
    #[cfg(any(test, feature = "cuts"))]
    pub fn cut_with(
        &mut self,
        region: &crate::Solid,
        tool: &crate::tree::CutTool,
    ) -> Result<crate::CutOutcome> {
        self.wood = None;
        let grain = self.grain();
        let input = pipeline::GrowInput::of(&self.family)?;
        let mut setting = pipeline::grow::Setting::of(&input);
        setting.keeps = self.family.season(self.at).keeps;
        let family = &self.family;
        let outline = pipeline::DrawnLimbs { family, region };
        self.inner
            .cut_with(region, setting, (tool, grain), &outline)
    }

    fn grain(&self) -> crate::tree::Grain {
        crate::tree::Grain {
            rays: self.family.material.wood_rays,
            bark: self.family.material.cut_bark_share,
            spiral: self.family.surface.spiral_grain,
        }
    }

    /// Whole years simulated so far.
    pub fn committed(&self) -> u32 {
        self.inner.committed()
    }

    /// Maximum whole years this session can grow.
    pub fn horizon(&self) -> u32 {
        self.horizon
    }

    /// The family table this session grows.
    pub fn family(&self) -> &Family {
        &self.family
    }

    /// The whole age at which the tree is seen as it stands: its years grown,
    /// and one more where its birthday is in winter.
    pub fn age(&self) -> u32 {
        self.committed() + 1 - pipeline::grow::springs(1.0, &self.family.bloom)
    }

    /// Advance the session to the tree that stands at `age`. A year is grown
    /// when its buds open, so until then last summer's tree stands. Returns
    /// the whole years grown.
    pub fn grow_to(&mut self, age: f64) -> Result<u32> {
        let years = pipeline::grow::springs(age, &self.family.bloom);
        self.advance(age, years, true)
    }

    /// `grow_to` for a forest whose trees are drawn only at the ages they are
    /// grown to: it keeps of last summer what that day needs, and refuses to
    /// draw a spring day it keeps nothing for.
    pub fn step_to(&mut self, age: f64) -> Result<u32> {
        let years = pipeline::grow::springs(age, &self.family.bloom);
        self.advance(age, years, self.family.season(age).keeps)
    }

    /// Advance the session to `ceil(age)` whole years, for `drawn_growth`
    /// and the full phenology, which show a year's shoots all year long.
    pub fn unfold_to(&mut self, age: f64) -> Result<u32> {
        self.advance(age, age.ceil() as u32, true)
    }

    fn advance(&mut self, age: f64, years: u32, keep: bool) -> Result<u32> {
        let committed = self.inner.committed();
        let floor = f64::from(committed.saturating_sub(1));
        if !age.is_finite() || age <= 0.0 || age < floor || age > f64::from(self.horizon) {
            return Err(Error::InvalidValue {
                field: "age",
                value: format!("{age}"),
            });
        }
        self.wood = None;
        let remember = pipeline::grow::remember(&self.family);
        self.inner.grow_on(years, remember.filter(|_| keep))?;
        self.at = age;
        Ok(self.inner.committed())
    }

    #[cfg(test)]
    pub(crate) fn mark_pending_creep_for_test(&mut self) {
        self.inner.mark_pending_creep_for_test();
    }

    /// Whether the piece of living wood a face calls `wood` still stands.
    #[cfg(test)]
    pub(crate) fn has_living(&self, wood: u32) -> bool {
        let mut segs = self.inner.arena().segs.iter();
        segs.any(|s| s.alive() && crate::tree::node_key(s.key, 0) == wood)
    }

    /// Refuses an age at which the tree neither stands as it is nor is in
    /// the year it has grown last.
    fn validate_at(&self, at: f64) -> Result<u32> {
        let committed = self.inner.committed();
        let grown = f64::from(committed);
        let unfolds = at > grown - 1. && at <= grown;
        if !(at > 0. && at.is_finite()) || !(unfolds || self.stands(at)) {
            return Err(refused(at));
        }
        Ok(committed)
    }

    /// Whether the tree has the years that one of the age `at` has.
    fn stands(&self, at: f64) -> bool {
        pipeline::grow::springs(at, &self.family.bloom) == self.inner.committed()
    }

    fn season_at(&self, at: f64) -> Result<pipeline::grow::SeasonPose> {
        let committed = self.validate_at(at)?;
        let mut season = self.family.season(at);
        let springs = pipeline::grow::springs(at, &self.family.bloom);
        if springs != committed {
            // The year's shoots are grown and still in their buds.
            (season.shoot_elong, season.leaf_in, season.keeps) = (0., 0., true);
            season.passed = (season.passed + f64::from(springs) - f64::from(committed)).max(0.);
        }
        Ok(season)
    }

    /// The pose at `at` of the tree as it stands there.
    fn standing_at(&self, at: f64) -> Result<pipeline::grow::SeasonPose> {
        match at > 0. && at.is_finite() && self.stands(at) {
            true => Ok(self.family.season(at)),
            false => Err(refused(at)),
        }
    }

    /// Annual phenology pose (`shoot_elong`, `leaf_keep`, `leaf_scale`, `colouring`)
    /// at continuous age `at` within the committed year.
    pub fn season_pose(&self, at: f64) -> Result<pipeline::grow::SeasonPose> {
        self.season_at(at)
    }

    /// Autumn colouring progress in `[0, 1]` at `at` within the committed year.
    pub fn colouring(&self, at: f64) -> Result<f64> {
        Ok(self.season_at(at)?.colouring)
    }

    /// The Studio packet carries mutually exclusive flush (negative) and autumn (positive).
    pub fn seasonal_tint(&self, at: f64) -> Result<f64> {
        let pose = self.season_at(at)?;
        Ok(pose.colouring - (1. - pose.leaf_scale))
    }

    pub(crate) fn tree_at_season(
        &self,
        season: pipeline::grow::SeasonPose,
        detail: pipeline::Detail,
        owners: Option<&mut Vec<(u32, f64)>>,
    ) -> Result<(Family, crate::tree::Tree)> {
        // Before its first spring it has no summer to remember.
        let forgot = self.inner.committed() > 0 && self.inner.arena().autumn.is_none();
        if season.keeps && forgot && pipeline::grow::remember(&self.family).is_some() {
            return Err(Error::InvalidInput(
                "a spring day of a tree stepped past it",
            ));
        }
        let committed = self.inner.committed();
        let mut family_at = self.family.clone();
        family_at.age = f64::from(committed);
        let mut grow_in = pipeline::GrowInput::of(&family_at)?;
        grow_in.min_wood_radius = detail.min_wood_radius;
        let sagged = self.inner.try_sag_at(season.load)?;
        let tree = pipeline::grow::tree_from_parts_with_env(
            self.inner.arena(),
            self.inner.last_light(),
            &sagged,
            committed,
            self.inner.traits(),
            &grow_in,
            season,
            self.inner.committed_external_canopies(),
            self.inner.committed_occluders(),
            owners,
        )?;
        Ok((family_at, tree))
    }

    fn drawn_with_season(
        &self,
        at: f64,
        season: pipeline::grow::SeasonPose,
        detail: pipeline::Detail,
        clustered: f64,
    ) -> Result<TreeMesh> {
        assembled(self.placed(at, season, detail, clustered)?.1)
    }

    /// The tree at `at` with all it bears in its place, and what is drawn of it.
    pub(crate) fn placed(
        &self,
        at: f64,
        season: pipeline::grow::SeasonPose,
        detail: pipeline::Detail,
        clustered: f64,
    ) -> Result<(crate::tree::Tree, pipeline::Outputs)> {
        let (family_at, mut tree) = self.tree_at_season(season, detail, None)?;
        let request = pipeline::Request {
            detail,
            clustered,
            ..drawn_at(&family_at, at)
        };
        let outputs = pipeline::from_tree(&family_at, &mut tree, request, 0.0)?;
        Ok((tree, outputs))
    }

    /// Build a full CPU wood `TreeMesh` and per-limb `MotionHierarchy` at continuous age `at`,
    /// routed through the single pipeline for native FFI and external-engine consumers.
    pub fn mesh_with_detail(
        &self,
        at: f64,
        detail: pipeline::Detail,
        wood_radial_cap: Option<u32>,
    ) -> Result<(TreeMesh, crate::motion::MotionHierarchy)> {
        detail.validate()?;
        validate_wood_radial_cap(wood_radial_cap)?;
        let season = self.standing_at(at)?;
        let (family_at, mut tree) = self.tree_at_season(season, detail, None)?;
        let request = pipeline::Request {
            season: Some(family_at.bloom.phase(at)),
            age: Some(at),
            motion: true,
            detail,
            wood_radial_cap,
            ..pipeline::Request::mesh()
        };
        let mut outputs = pipeline::from_tree(&family_at, &mut tree, request, 0.0)?;
        let missing = Error::InvalidInput("rigged mesh needs its motion hierarchy");
        let rig = outputs.motion.take().ok_or(missing)?;
        Ok((assembled(outputs)?, rig))
    }

    /// Build a full-phenology rigged `TreeMesh` for zero-rebuild GPU seasonal animation:
    /// keeps the full summer leaf cohort (`SeasonPose::summer()`) alongside peak-bloom
    /// flowers (midpoint of `[opens, opens + lasts]` when the species blooms) so a GPU
    /// shader can sweep spring bloom, summer flush, and autumn senescence without
    /// rebuilding the mesh on CPU. Its twigs stand as they do at `at`.
    pub fn mesh_with_detail_full_phenology(
        &self,
        at: f64,
        detail: pipeline::Detail,
        wood_radial_cap: Option<u32>,
    ) -> Result<(
        TreeMesh,
        crate::motion::MotionHierarchy,
        Option<crate::foliage::Clusters>,
    )> {
        self.full_phenology(at, detail, wood_radial_cap, None)
    }

    /// As full phenology, with stable leaf identities and new shoot origins.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn mesh_with_growth(
        &self,
        at: f64,
        detail: pipeline::Detail,
        wood_radial_cap: Option<u32>,
    ) -> Result<(
        TreeMesh,
        crate::motion::MotionHierarchy,
        Option<crate::foliage::Clusters>,
        GrowthMetadata,
    )> {
        let mut growth = GrowthMetadata::default();
        let (mesh, rig, clusters) =
            self.full_phenology(at, detail, wood_radial_cap, Some(&mut growth))?;
        Ok((mesh, rig, clusters, growth))
    }

    fn full_phenology(
        &self,
        at: f64,
        detail: pipeline::Detail,
        wood_radial_cap: Option<u32>,
        mut growth: Option<&mut GrowthMetadata>,
    ) -> Result<(
        TreeMesh,
        crate::motion::MotionHierarchy,
        Option<crate::foliage::Clusters>,
    )> {
        detail.validate()?;
        validate_wood_radial_cap(wood_radial_cap)?;
        let pipeline::grow::SeasonPose { passed, keeps, .. } = self.season_at(at)?;
        let mut owners = Vec::new();
        let summer = pipeline::grow::SeasonPose {
            passed,
            keeps,
            ..pipeline::grow::SeasonPose::summer()
        };
        let (family_at, mut tree) =
            self.tree_at_season(summer, detail, growth.is_some().then_some(&mut owners))?;
        if let Some(g) = growth.as_mut() {
            let segs = &self.inner.arena().segs;
            g.new_nodes = owners
                .iter()
                .map(|&(i, _)| {
                    let new = segs.get(i as usize).is_some_and(|s| {
                        s.parent != u32::MAX && u32::from(s.birth_year) == self.committed()
                    });
                    (i != u32::MAX).then_some(new)
                })
                .collect();
        }
        // The rows the flowers are placed by, the overrides laid over them.
        let applied = family_at.applied();
        let bloom = applied.bloom;
        let has_bloom = (!tree.blooms.is_empty()
            || !tree.wood_blooms.is_empty()
            || !tree.limb_ends.is_empty()
            || pipeline::fronds_flower(&applied))
            && bloom.lasts > 0.0;
        let bloom_season = if has_bloom {
            (bloom.opens + 0.5 * bloom.lasts).rem_euclid(1.0)
        } else {
            bloom.phase(at)
        };
        let request = pipeline::Request {
            season: Some(bloom_season),
            age: Some(at),
            motion: true,
            detail,
            wood_radial_cap,
            full_bloom_phenology: has_bloom,
            ..pipeline::Request::mesh()
        };
        let mut outputs =
            pipeline::from_tree_tracking(&family_at, &mut tree, request, 0.0, growth)?;
        let missing = Error::InvalidInput("rigged mesh needs its motion hierarchy");
        let rig = outputs.motion.take().ok_or(missing)?;
        let clusters = outputs.clusters.take();
        Ok((assembled(outputs)?, rig, clusters))
    }

    /// Build the renderer's `TreeMesh` at continuous age `at` with full four-season
    /// phenology (autumn colouring, deciduous leaf fall, bare winter, spring budburst).
    pub fn drawn(&self, at: f64) -> Result<TreeMesh> {
        self.drawn_with_detail(at, pipeline::Detail::FULL)
    }

    /// The tree whose wood, leaves and flowers `drawn(at)` returns, its cuts
    /// among them, for a caller that draws its own. It builds none of the
    /// tree's meshes, and refuses the dates `drawn` refuses.
    pub fn tree(&self, at: f64) -> Result<crate::tree::Tree> {
        let season = self.standing_at(at)?;
        let (family_at, mut tree) = self.tree_at_season(season, pipeline::Detail::FULL, None)?;
        pipeline::dressed(&family_at, &mut tree, drawn_at(&family_at, at))?;
        Ok(tree)
    }

    /// `drawn` at a generation-time level of detail, read off the grown
    /// skeleton this session holds: refining a coarse tree to full detail
    /// grows nothing again (R2), and the trunk and limbs are the same wood.
    pub fn drawn_with_detail(&self, at: f64, detail: pipeline::Detail) -> Result<TreeMesh> {
        self.drawn_to_pack(at, detail, 0.0)
    }

    /// The same for a reader of the clusters of no run under `clustered`
    /// metres (`pipeline::Request::clustered`).
    pub fn drawn_to_pack(
        &self,
        at: f64,
        detail: pipeline::Detail,
        clustered: f64,
    ) -> Result<TreeMesh> {
        detail.validate()?;
        let season = self.standing_at(at)?;
        self.drawn_with_season(at, season, detail, clustered)
    }

    /// Build the renderer's `TreeMesh` at continuous age `at` for smooth multi-year
    /// `grow in` time-lapse playback (extending new shoots without seasonal leaf strobing).
    pub fn drawn_growth(&self, at: f64) -> Result<TreeMesh> {
        let committed = self.inner.committed();
        if committed == 0 || at.ceil() != f64::from(committed) {
            return Err(refused(at));
        }
        let season = pipeline::grow::SeasonPose::growth_unfold(at, committed);
        self.drawn_with_season(f64::from(committed), season, pipeline::Detail::FULL, 0.0)
    }
}

/// What the renderer's tree at `at` is asked for with.
fn drawn_at(family: &Family, at: f64) -> pipeline::Request {
    pipeline::Request {
        season: Some(family.bloom.phase(at)),
        age: Some(at),
        ..pipeline::Request::drawn()
    }
}

#[cfg(feature = "geometry")]
#[path = "mesh_cut.rs"]
mod cut;
#[cfg(feature = "geometry")]
pub use cut::{LimbCut, Severed, StandingTree};

#[path = "mesh_pick.rs"]
mod pick;
pub use pick::{WoodHit, WoodPickPiece, WoodPickSnapshot};

#[cfg(test)]
#[path = "mesh_detail_tests.rs"]
mod detail_tests;
#[cfg(test)]
#[path = "mesh_rigged_tests.rs"]
mod rigged_tests;
#[cfg(test)]
#[path = "mesh_tree_tests.rs"]
mod tree_tests;

// A retained session moves to the worker thread that refines it.
const _: fn() = || {
    fn send<T: Send>() {}
    send::<GrowthSession>();
};

/// The pipeline's last stage: the curve and leaves under their union
/// bounds, with the wood surface where the request built one.
pub(crate) fn assembled(outputs: pipeline::Outputs) -> Result<TreeMesh> {
    let missing = Error::InvalidInput("mesh needs leaves");
    let (Some(leaves), Some(element)) = (outputs.leaves, outputs.element) else {
        return Err(missing);
    };
    let wood = outputs.wood;
    #[cfg(feature = "geometry")]
    let curve = outputs
        .curve
        .ok_or(Error::InvalidInput("mesh needs the wood's curve"))?;
    // The wood's part of the box: the surface's where one was built, as
    // before fn-351, else the curve's.
    let woods = match &wood {
        Some(w) => w.bounds,
        None => curve.bounds(),
    };
    let bounds = union(woods, leaves.bounds.map(Bounds::from));
    #[cfg(feature = "geometry")]
    let bounds = match &outputs.organ {
        Some(o) => union(bounds, o.instances.bounds(&o.element)?.map(Bounds::from)),
        None => bounds,
    };
    #[cfg(feature = "geometry")]
    let bounds = match outputs.thorns.as_ref().map(|t| &t.foliage) {
        Some(t) => union(bounds, t.instances.bounds(&t.element)?.map(Bounds::from)),
        None => bounds,
    };
    let bounds = bounds.ok_or(Error::InvalidInput("mesh has no geometry"))?;
    Ok(TreeMesh {
        wood,
        #[cfg(feature = "geometry")]
        curve,
        foliage: Foliage {
            element,
            instances: leaves.instances,
        },
        #[cfg(feature = "geometry")]
        organ: outputs.organ,
        #[cfg(feature = "geometry")]
        thorns: outputs.thorns,
        bounds,
        motion: outputs.motion_rig,
    })
}
