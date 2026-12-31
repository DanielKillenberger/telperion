//! The wood surfaced from its curve on the GPU each frame (fn-208, host
//! decisions 2, 4, 14 and 16 to 21): the curve's points, clusters and cells
//! uploaded once, and for each view - the camera's, and the sun's for its map
//! - output budgets sized from its pixels that compute passes fill and two
//! indirect draws read. The only wood path the renderer has. The CPU
//! reference is telperion_core's `Curve::tessellate`.
use crate::buffer::Owned;
use crate::programs::Program;
use crate::{device::Gpu, Camera};
use telperion_core::{
    math::Vec3,
    surface::{
        Curve, CurvePoint, Demand, Joints, PackedPoint, TrunkCollar, Viewer, CLUSTER_WORDS,
        MAX_TRUNK_COLLARS, RIBBON, SECTION_FLOATS,
    },
};

/// The words of `Config` in `curve.wgsl`.
const CONFIG_WORDS: usize = 196;

pub(crate) mod cuts;
mod draw;
pub(crate) mod faces;
mod feedback;
mod static_wood;
mod target;
use cuts::Cuts;
pub(crate) use draw::CurveDraw;
use feedback::Feedback;
pub use target::{Budget, CurveReport};
use target::{Shared, Target};

/// Words of one cluster on the GPU: the core's packed cluster plus its `run` index.
pub(crate) const GPU_CLUSTER_WORDS: usize = CLUSTER_WORDS + 1;
/// Floats a vertex the passes write: position, normal, the bark's (along,
/// angle), the radius, and the run/limb index (bitcast u32).
pub const VERTEX_FLOATS: u64 = 10;
/// Words of one ring's record (22 core words + `run` at 22, padded to 24 for 256-byte slice alignment).
const RECORD_WORDS: u64 = 24;
/// The error the wood is surfaced at, in pixels (the spec's half pixel).
pub const ERROR: f64 = 0.5;
/// The most one storage binding holds: WebGPU's default
/// `maxStorageBufferBindingSize`, so the passes bind the same slices in a
/// browser as natively (host decision 21).
pub const BINDING: u64 = 128 << 20;

/// The passes, in order, and the bindings each reads.
const PASSES: [(&str, &[u32]); 11] = [
    ("measure", &[0, 1, 2, 3, 5, 8, 9, 12]),
    ("choose", &[0, 8, 15]),
    ("measure_coarse", &[0, 1, 2, 3, 8, 9, 12]),
    ("choose_coarse", &[0, 8]),
    ("count", &[0, 1, 2, 3, 5, 8, 9, 12]),
    ("scan_local", &[0, 5, 6, 7]),
    ("scan_blocks", &[0, 7, 8, 15]),
    ("scan_add", &[0, 6, 7]),
    ("rings", &[0, 1, 2, 3, 5, 6, 8, 9, 12]),
    ("emit", &[0, 4, 8, 9, 10, 11, 12, 13, 14]),
    ("draws", &[0, 8, 15]),
];

/// The surfacing programs' variants: no sites, sites, sites with burls, and
/// the same three for a tree a saw has been at.
pub(crate) const VARIANTS: usize = 6;

/// The passes' programs: made once per variant per device, on its first curve or when
/// the page's renderer is created, and shared by every tree's curve
/// (fn-243). In a browser they compile in the background.
pub(crate) fn passes(gpu: &Gpu, variant: usize) -> &[Program] {
    gpu.curve[variant].get_or_init(|| {
        let (sites, burls, cut) = (variant % 3 > 0, variant % 3 > 1, variant >= 3);
        let module = {
            let gpu = gpu.clone();
            crate::later::Module::from(move || {
                crate::shaders::module(&gpu, "curve", crate::shaders::curve(sites, burls, cut))
            })
        };
        PASSES
            .iter()
            .map(|(entry, _)| Program::make(gpu, &module, entry))
            .collect()
    })
}

/// The clusters with the limb each sways with and, above the count of a sawn
/// one's points, one more than the place of its saw among pairs of `sections`.
fn pack_clusters(curve: &Curve, run_to_limb: &[u32], cuts: &Cuts) -> Vec<[u32; GPU_CLUSTER_WORDS]> {
    let packed = curve.packed_clusters().into_iter().zip(&curve.clusters);
    packed
        .map(|(core, c)| {
            let mut words = [0u32; GPU_CLUSTER_WORDS];
            words[..CLUSTER_WORDS].copy_from_slice(&core);
            words[CLUSTER_WORDS] = run_to_limb.get(c.run as usize).copied().unwrap_or(0);
            if let Ok(saw) = curve.saws.binary_search_by_key(&c.run, |saw| saw.run) {
                words[1] |= (cuts.first + saw as u32 + 1) << 6;
            }
            words
        })
        .collect()
}

fn has_burls(curve: &Curve) -> bool {
    curve.fillets.iter().any(|f| f.header[4] > 0.)
        || curve
            .sites
            .iter()
            .any(|s| !s.strand() && (0.005..=0.025).contains(&s.fold))
}

pub(crate) struct CurveGpu {
    pub(crate) burls: bool,
    points: Owned,
    /// Words of points the first binding holds, and the points' bytes.
    point_slice: u64,
    point_bytes: u64,
    clusters: Owned,
    sections: Owned,
    /// None on a tree never cut.
    pub(crate) faces: Option<faces::Faces>,
    cuts: Cuts,
    pub(crate) sites: bool,
    count: u32,
    /// What the most any view could ask of this tree rests on.
    demand: Demand,
    shape: [f32; 4],
    bark_relief: [f32; 7],
    /// The joints of its shoots (`Curve::joints`).
    joints: Joints,
    pub(crate) carving: [f32; 3],
    collars: Vec<TrunkCollar>,
    /// The buffers both views write in turn, and each view's own.
    shared: Option<Shared>,
    pub(crate) camera: Option<Target>,
    pub(crate) sun: Option<Target>,
    /// What each view is surfaced from this frame, camera then sun.
    views: Option<[Viewer; 2]>,
    /// The camera view currently sitting intact in `shared` (invalidated whenever
    /// `Side::Sun` overwrites `shared` or targets are remade).
    surfaced_camera: Option<Viewer>,
    /// What each view asked, camera then sun, and the capacity its
    /// budget is held to.
    feedback: [Feedback; 2],
}

/// The view a compute pass surfaces the wood for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Camera,
    Sun,
}

fn room(gpu: &Gpu, label: &str, bytes: u64) -> Owned {
    // Copied out as the device's own blocks are (the resident digest).
    let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC;
    target::buffer(gpu, label, bytes, usage)
}

fn filled(gpu: &Gpu, label: &str, data: &[u8]) -> Owned {
    let b = room(gpu, label, data.len() as u64);
    gpu.queue.write_buffer(&b, 0, data);
    b
}

fn point_bytes(curve: &Curve) -> u64 {
    (curve.points.len() * size_of::<PackedPoint>()) as u64
}

/// Points packed at a time: a large tree's, packed all at once, are a third
/// of the tree they stand beside.
const POINTS_AT_ONCE: usize = 1 << 15;

fn write_points(gpu: &Gpu, buffer: &wgpu::Buffer, curve: &Curve) {
    let mut packed = Vec::with_capacity(POINTS_AT_ONCE.min(curve.points.len()));
    let mut offset = 0;
    for points in curve.points.chunks(POINTS_AT_ONCE) {
        packed.clear();
        packed.extend(points.iter().map(CurvePoint::pack));
        let bytes = bytemuck::cast_slice(&packed);
        gpu.queue.write_buffer(buffer, offset, bytes);
        offset += bytes.len() as u64;
    }
}

/// Has `slot` hold `bytes`, in the buffer it has where that fits.
fn reuse(gpu: &Gpu, slot: &mut Owned, label: &str, bytes: u64, whole_binding: bool) {
    let needed = bytes.max(256).div_ceil(256) * 256;
    let limits = gpu.device.limits();
    let max_bytes = if whole_binding {
        limits
            .max_buffer_size
            .min(u64::from(limits.max_storage_buffer_binding_size))
    } else {
        limits.max_buffer_size
    };
    let limit = (max_bytes / 256) * 256;
    let cur = slot.size();
    if cur < needed || cur > limit || cur > needed.saturating_mul(4).max(1 << 20) {
        let grown = (((needed as f64) * 1.25).ceil() as u64)
            .div_ceil(256)
            .saturating_mul(256)
            .min(limit)
            .max(needed);
        *slot = room(gpu, label, grown);
    }
}

fn write_reused(gpu: &Gpu, slot: &mut Owned, label: &str, data: &[u8], whole_binding: bool) {
    reuse(gpu, slot, label, data.len() as u64, whole_binding);
    if !data.is_empty() {
        gpu.queue.write_buffer(slot, 0, data);
    }
}

fn pack_sections(curve: &Curve, cuts: &mut Cuts) -> Vec<[f32; SECTION_FLOATS]> {
    let mut sections: Vec<[f32; SECTION_FLOATS]> = curve.packed_sections();
    for run in curve.sites.chunk_by(|a, b| a.first == b.first) {
        // A ring searches once for its overlapping interval. Prefix maxima
        // cover earlier long shoulders underneath later narrow creases.
        let mut sorted = run.to_vec();
        sorted.sort_unstable_by(|a, b| a.lower().total_cmp(&b.lower()));
        let mut end = f32::NEG_INFINITY;
        for s in sorted {
            let mut row = [0.; SECTION_FLOATS];
            row[..8].copy_from_slice(&s.packed());
            row[8] = f32::from_bits(run.len() as u32);
            end = end.max(s.along + s.span);
            row[9] = end;
            row[10] = s.lower();
            sections.push(row);
        }
    }
    for f in &curve.fillets {
        let offset = curve.sites.partition_point(|s| s.first < f.first);
        let mut words = f.words().map(f32::from_bits);
        let start = sections.len();
        for _ in 0..telperion_core::surface::Fillet::SECTIONS {
            sections.push(std::array::from_fn(|_| words.next().unwrap_or(0.)));
        }
        // Hero uses header word 4 for its site address. Move the
        // tissue fraction just beyond the 520-word table into row padding.
        const WORDS: usize = telperion_core::surface::Fillet::WORDS;
        sections[start + WORDS / SECTION_FLOATS][WORDS % SECTION_FLOATS] = f.header[4];
        sections[start][5] = 0.;
        if curve.sites.get(offset).is_some_and(|s| s.first == f.first) {
            sections[start][5] =
                f32::from_bits(0x80000000 | ((curve.sections.len() + offset) as u32));
        }
    }
    cuts.pack(curve, &mut sections);
    if sections.is_empty() {
        sections.push([0.0; SECTION_FLOATS]);
    }
    sections
}

impl CurveGpu {
    /// Consume the camera's completed demand before an idle canvas or still
    /// settles. Only a larger learned capacity can recover a missing cluster.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn camera_grew(&mut self) -> bool {
        self.feedback[0].grew()
    }

    /// The camera's wood of the frame just drawn, or the sun's, as `drawn`
    /// says, where it is coarser than asked or lacks some for room that the
    /// next frame has. A view past what the device holds stays coarse.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn short(&mut self, drawn: [Option<CurveReport>; 2]) -> Option<CurveReport> {
        let views = self.feedback.iter_mut().zip(drawn);
        let short = views.filter_map(|(feedback, wood)| {
            let wood = wood.filter(|w| w.scale > 1. || w.overrun != 0)?;
            let grew = feedback.grew();
            let held = feedback.capacity().into_iter().zip(wood.demand);
            let unread = held.into_iter().any(|(has, asked)| has < u64::from(asked));
            (grew || unread).then_some(wood)
        });
        // Both views' readings are taken, whichever is short.
        short.fold(None, |first, wood| first.or(Some(wood)))
    }

    /// Whether the next frame has more of its cut faces to show.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn making_faces(&self) -> bool {
        self.cuts.making
    }

    /// Whether each frame has its cut faces whole, however long they take.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn whole_faces(&mut self, whole: bool) {
        self.cuts.at_once = whole;
    }

    /// Uploads `curve` and builds its passes; each view's budget is made at
    /// its first frame, from its pixels.
    pub(crate) fn new(gpu: &Gpu, curve: &Curve, run_to_limb: &[u32]) -> Self {
        let mut cuts = Cuts::of(curve, run_to_limb);
        let sections = pack_sections(curve, &mut cuts);
        let clusters = pack_clusters(curve, run_to_limb, &cuts);
        let points = room(gpu, "curve points", point_bytes(curve));
        write_points(gpu, &points, curve);
        // A slice of whole points, on a 256-byte boundary.
        let per_slice = (BINDING / 256) * 256 / 4;
        let words = point_bytes(curve) / 4;
        Self {
            points,
            point_slice: per_slice.min(words),
            point_bytes: words * 4,
            clusters: filled(gpu, "curve clusters", bytemuck::cast_slice(&clusters)),
            sections: filled(gpu, "curve sections", bytemuck::cast_slice(&sections)),
            faces: None,
            cuts,
            burls: has_burls(curve),
            sites: !curve.sites.is_empty() || !curve.fillets.is_empty(),
            count: curve.clusters.len() as u32,
            demand: curve.demand(),
            carving: [0.; 3],
            shape: [
                curve.cambial_fluting as f32,
                curve.spiral_grain as f32,
                curve.height as f32,
                curve.furrow_depth as f32,
            ],
            bark_relief: curve.bark_relief,
            joints: curve.joints,
            collars: curve
                .collars
                .iter()
                .copied()
                .take(MAX_TRUNK_COLLARS)
                .collect(),
            shared: None,
            camera: None,
            sun: None,
            views: None,
            surfaced_camera: None,
            feedback: [Feedback::new(gpu), Feedback::new(gpu)],
        }
    }

    /// Replaces the uploaded curve in place, reusing GPU storage buffers
    /// (`points`, `clusters`, `sections`, and `Shared`) whenever capacity allows.
    pub(crate) fn update(&mut self, gpu: &Gpu, curve: &Curve, run_to_limb: &[u32]) {
        let mut cuts = Cuts::of(curve, run_to_limb);
        let sections = pack_sections(curve, &mut cuts);
        let clusters = pack_clusters(curve, run_to_limb, &cuts);
        reuse(
            gpu,
            &mut self.points,
            "curve points",
            point_bytes(curve),
            false,
        );
        write_points(gpu, &self.points, curve);
        write_reused(
            gpu,
            &mut self.clusters,
            "curve clusters",
            bytemuck::cast_slice(&clusters),
            true,
        );
        write_reused(
            gpu,
            &mut self.sections,
            "curve sections",
            bytemuck::cast_slice(&sections),
            true,
        );
        let per_slice = (BINDING / 256) * 256 / 4;
        let words = point_bytes(curve) / 4;
        self.point_slice = per_slice.min(words);
        self.point_bytes = words * 4;
        self.count = clusters.len() as u32;
        cuts.keep(std::mem::take(&mut self.cuts));
        self.cuts = cuts;
        self.burls = has_burls(curve);
        self.sites = !curve.sites.is_empty() || !curve.fillets.is_empty();
        self.demand = curve.demand();
        self.shape = [
            curve.cambial_fluting as f32,
            curve.spiral_grain as f32,
            curve.height as f32,
            curve.furrow_depth as f32,
        ];
        self.bark_relief = curve.bark_relief;
        self.joints = curve.joints;
        self.collars.clear();
        self.collars
            .extend(curve.collars.iter().copied().take(MAX_TRUNK_COLLARS));
        // Rebuild lightweight target bind groups for the updated curve slices
        // while retaining `self.shared` whenever its capacity still fits.
        self.camera = None;
        self.sun = None;
        self.views = None;
        self.surfaced_camera = None;
        self.feedback = [Feedback::new(gpu), Feedback::new(gpu)];
    }

    /// Bytes on the device: the curve, the views' shared buffers, each
    /// view's own and the two views' demand readbacks.
    pub(crate) fn bytes(&self) -> u64 {
        let views = [&self.camera, &self.sun]
            .into_iter()
            .flatten()
            .map(Target::bytes)
            .sum::<u64>();
        let shared = self.shared.as_ref().map_or(0, Shared::bytes);
        let feedback = self.feedback.iter().map(Feedback::bytes).sum::<u64>();
        self.points.size()
            + self.clusters.size()
            + self.sections.size()
            + self.faces.as_ref().map_or(0, faces::Faces::bytes)
            + self.cuts.bytes()
            + shared
            + views
            + feedback
    }

    /// Whether a saw has been at the tree, and whether it carries burls.
    pub(crate) fn form(&self) -> (bool, bool) {
        (self.faces.is_some(), self.burls)
    }

    /// The surfacing programs it is made by (`VARIANTS`).
    pub(crate) fn variant(&self) -> usize {
        usize::from(self.sites) + usize::from(self.burls) + 3 * usize::from(self.faces.is_some())
    }

    /// The views' buffers let go, to be made again at the next frame.
    pub(crate) fn forget(&mut self) {
        (
            self.shared,
            self.camera,
            self.sun,
            self.views,
            self.surfaced_camera,
        ) = (None, None, None, None, None);
    }

    /// True when `shared` already holds the surfaced camera wood for `(camera, viewport)`.
    #[allow(dead_code)]
    pub(crate) fn camera_is_current(&self, camera: &Camera, viewport: (u32, u32)) -> bool {
        self.camera.is_some() && self.surfaced_camera == Some(viewer(camera, viewport))
    }

    /// True when `shared` already holds the surfaced camera wood for the current
    /// view AND the entire tree's `bounds` stand inside the camera frustum (so no
    /// shadow-casting branch was frustum-culled out of the camera mesh).
    pub(crate) fn camera_holds_whole(
        &self,
        bounds: Option<telperion_core::surface::Bounds>,
    ) -> bool {
        let (Some(_), Some(views), Some(prev)) = (&self.camera, &self.views, &self.surfaced_camera)
        else {
            return false;
        };
        let cur = &views[0];
        if cur != prev {
            return false;
        }
        let (Some(planes), Some(b)) = (cur.planes, bounds) else {
            return true;
        };
        // Test the tree's inscribed bounding ellipsoid (the same ellipsoid
        // `hero_pose` frames), so wide crowns like Laurelin don't fail on empty
        // outer AABB corners while close-ups still trigger full sun surfacing.
        let cx = 0.5 * (b.min.x + b.max.x);
        let cy = 0.5 * (b.min.y + b.max.y);
        let cz = 0.5 * (b.min.z + b.max.z);
        let ex = 0.5 * (b.max.x - b.min.x);
        let ey = 0.5 * (b.max.y - b.min.y);
        let ez = 0.5 * (b.max.z - b.min.z);
        for p in planes {
            let d = p[0] * cx + p[1] * cy + p[2] * cz + p[3];
            let support = ((p[0] * ex).powi(2) + (p[1] * ey).powi(2) + (p[2] * ez).powi(2)).sqrt();
            if d < support * 0.95 {
                return false;
            }
        }
        true
    }

    /// Fits both views to this frame: the camera's budget from its screen
    /// and the sun's from its map, the buffers they share as large as the
    /// larger asks. `None` until the passes can run: until the browser has
    /// compiled them the wood is not surfaced, and a frame draws none
    /// (fn-243). Otherwise whether the sun's view was made again, and so
    /// holds nothing until it is surfaced again with its map, or the cut faces
    /// in that map are other meshes now.
    pub(crate) fn fit(
        &mut self,
        gpu: &Gpu,
        camera: &Camera,
        viewport: (u32, u32),
        light: &crate::shadow::Light,
    ) -> Option<bool> {
        self.fit_sides(gpu, camera, viewport, light, true)
    }

    /// Fits the camera view and, when `need_sun` is true, the sun view as well.
    /// Passing `need_sun = false` (e.g. on wide forest shadow maps where Hero
    /// trees cast static `Mid` wood) drops `self.sun` and sizes `Shared`
    /// strictly to the camera view's feedback budget.
    pub(crate) fn fit_sides(
        &mut self,
        gpu: &Gpu,
        camera: &Camera,
        viewport: (u32, u32),
        light: &crate::shadow::Light,
        need_sun: bool,
    ) -> Option<bool> {
        let Some(pipelines) = compiled(gpu, self.variant()) else {
            self.views = None;
            return None;
        };
        let pixels = u64::from(viewport.0.max(1)) * u64::from(viewport.1.max(1));
        // The sun's map is fitted to the tree, so the tree covers most of its
        // texels: the spruce asks 2.23 rings, 6.71 vertices and 18.94 ribbon
        // indices a texel of the whole map (STEP5.md).
        let texels = u64::from(crate::shadow::RESOLUTION).pow(2);
        // Each view's budget is the lesser of its screen's and the most the
        // tree could ask of a view that sees none of it nearer than its own
        // nearest pixels a metre (host decision 23).
        let camera_view = viewer(camera, viewport);
        let blocks = [&self.sections, &self.clusters];
        let faces = self.cuts.fit(gpu, blocks, &camera_view);
        if faces {
            self.surfaced_camera = None;
        }
        let nearest = [
            camera_view.pixels_per_metre / camera_view.near.max(1e-6),
            1.0 / light.texel_size,
        ];
        let (demand, limits) = (self.demand, gpu.device.limits());
        let budget =
            |p: u64, near: f64| Budget::for_pixels(p, &limits).within(demand.at(near, ERROR));
        // Each held to the capacity its own demand grew to, once read.
        for f in &mut self.feedback {
            f.read();
        }
        let held = |b: Budget, f: &Feedback| {
            // A sixty-fourth of the budget stands whatever a view asked, a
            // whole tree's worth, so a step back from a view of bare trunk
            // finds room for the twigs.
            let floor = [b.rings, b.vertices, b.tube_indices, b.ribbon_indices];
            let mut capacity = f.capacity();
            for (cap, whole) in capacity.iter_mut().zip(floor) {
                *cap = (*cap).max(u64::from(whole / 64));
            }
            // Leave room for the newly subdivided band on its first frame.
            if self.carving[2] > 0.0 {
                for (cap, extra) in capacity.iter_mut().zip([512, 100_000, 600_000, 0]) {
                    *cap = cap.saturating_add(extra);
                }
            }
            b.within(capacity)
        };
        let wanted = [
            held(budget(pixels, nearest[0]), &self.feedback[0]),
            if need_sun {
                held(budget(texels, nearest[1]), &self.feedback[1])
            } else {
                Budget::ZERO
            },
        ];
        if self
            .shared
            .as_ref()
            .is_none_or(|s| !s.fits(self.count, wanted))
        {
            self.forget();
            self.shared = Some(Shared::new(gpu, self, wanted));
        }
        let shared = self.shared.as_ref().expect("made above");
        let made = |t: &Option<Target>, label, budget| {
            let current = t.as_ref().is_some_and(|t| t.budget == budget);
            (!current).then(|| Target::new(gpu, label, budget, (self, shared), &pipelines))
        };
        let camera_target = made(&self.camera, "curve camera", wanted[0]);
        let sun_target = need_sun
            .then(|| made(&self.sun, "curve sun", wanted[1]))
            .flatten();
        if camera_target.is_some() {
            self.surfaced_camera = None;
        }
        self.camera = camera_target.or(self.camera.take());
        let remade = sun_target.is_some();
        self.sun = if need_sun {
            sun_target.or(self.sun.take())
        } else {
            None
        };
        let d = light.direction;
        let sun_view = Viewer {
            eye: Vec3::ZERO,
            forward: -Vec3::new(f64::from(d[0]), f64::from(d[1]), f64::from(d[2])),
            pixels_per_metre: 1.0 / light.texel_size,
            near: 1e-3,
            orthographic: true,
            planes: Some(wide(crate::select::frame::planes(&light.view_projection))),
        };
        self.views = Some([camera_view, sun_view]);
        Some(remade || faces)
    }

    /// Writes surfacing config and clears totals before opening a shared compute
    /// pass. Returns true when pipelines and fitted views are ready.
    pub(crate) fn prepare_surface(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        side: Side,
    ) -> bool {
        let (Some(_), Some(views)) = (compiled(gpu, self.variant()), &self.views) else {
            return false;
        };
        let (target, view) = match side {
            Side::Camera => (&self.camera, &views[0]),
            Side::Sun => (&self.sun, &views[1]),
        };
        let Some(t) = target.as_ref() else {
            return false;
        };
        gpu.queue
            .write_buffer(&t.config, 0, bytemuck::cast_slice(&self.config(t, view)));
        encoder.clear_buffer(&t.totals, 0, None);
        true
    }

    /// Dispatches all eleven curve surfacing passes into an already-open pass.
    pub(crate) fn surface_into_pass(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::ComputePass<'_>,
        side: Side,
    ) {
        let (Some(pipelines), Some(_)) = (compiled(gpu, self.variant()), &self.views) else {
            return;
        };
        let target = match side {
            Side::Camera => &self.camera,
            Side::Sun => &self.sun,
        };
        let Some(t) = target.as_ref() else {
            return;
        };
        let groups = self.count.div_ceil(256).max(1);
        let row = groups.min(gpu.device.limits().max_compute_workgroups_per_dimension);
        for (k, pipeline) in pipelines.iter().enumerate() {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &t.groups[k], &[]);
            match PASSES[k].0 {
                "choose" | "choose_coarse" | "draws" | "scan_blocks" => {
                    pass.dispatch_workgroups(1, 1, 1)
                }
                "emit" => pass.dispatch_workgroups_indirect(&t.args, 40),
                "measure_coarse" => pass.dispatch_workgroups_indirect(&t.args, 52),
                _ => pass.dispatch_workgroups(row, groups.div_ceil(row), 1),
            }
        }
    }

    /// Copies demand totals for feedback after the compute pass closes and
    /// records whether the camera surface sits intact in `shared`. False
    /// where an earlier copy was still in flight, so this demand goes unread.
    fn finish_surface(&mut self, encoder: &mut wgpu::CommandEncoder, side: Side) -> bool {
        let Some(views) = &self.views else {
            return true;
        };
        let (target, view, k) = match side {
            Side::Camera => (&self.camera, views[0], 0),
            Side::Sun => (&self.sun, views[1], 1),
        };
        let Some(t) = target.as_ref() else {
            return true;
        };
        let totals = (*t.totals).clone();
        let copied = self.feedback[k].copy(encoder, &totals);
        match side {
            // Only cache the surfaced camera mesh when its demand readback was
            // queued; if an earlier readback was still in flight, retry on the
            // next frame so higher-demand views still grow capacity.
            Side::Camera => self.surfaced_camera = copied.then_some(view),
            Side::Sun => self.surfaced_camera = None,
        }
        copied
    }

    /// Surfaces the wood for `side` in one compute pass, which `timestamps`
    /// stand around, as the frame's last `fit` sized it. A frame surfaces
    /// the sun's view, draws its map, and only then the camera's: the two
    /// write the same buffers. False where this demand goes unread, and what
    /// was surfaced is not to be kept.
    pub(crate) fn surface(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        side: Side,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) -> bool {
        if !self.prepare_surface(gpu, encoder, side) {
            return true;
        }
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("curve"),
                timestamp_writes: timestamps,
            });
            self.surface_into_pass(gpu, &mut pass, side);
        }
        self.finish_surface(encoder, side)
    }

    /// Maps the demand each view's passes copied, once the frame that
    /// copied it is submitted.
    pub(crate) fn submitted(&mut self) {
        for f in &mut self.feedback {
            f.map();
        }
    }

    fn config(&self, t: &Target, v: &Viewer) -> [u32; CONFIG_WORDS] {
        let f = |x: f64| (x as f32).to_bits();
        let mut c = [0u32; CONFIG_WORDS];
        c[..4].copy_from_slice(&[f(v.eye.x), f(v.eye.y), f(v.eye.z), f(v.near)]);
        let d = v.forward;
        c[4..8].copy_from_slice(&[f(d.x), f(d.y), f(d.z), f(v.pixels_per_metre)]);
        if let Some(planes) = &v.planes {
            for (k, p) in planes.iter().enumerate() {
                c[8 + 4 * k..12 + 4 * k].copy_from_slice(&p.map(f));
            }
        }
        let s = self.shape;
        c[32..36].copy_from_slice(&[f(ERROR), s[0].to_bits(), s[1].to_bits(), s[2].to_bits()]);
        let culling = u32::from(v.planes.is_some());
        let share = f(v.depth_share());
        c[36..40].copy_from_slice(&[share, u32::from(v.orthographic), culling, self.count]);
        let b = t.budget;
        c[40..44].copy_from_slice(&[b.vertices, b.tube_indices, b.ribbon_indices, b.rings]);
        let groups = self.count.div_ceil(256).max(1);
        let row = groups.min(65535);
        c[44..48].copy_from_slice(&[row, groups, f(RIBBON), self.point_slice as u32]);
        let collar_count = self.collars.len().min(MAX_TRUNK_COLLARS);
        c[48..52].copy_from_slice(&[
            t.vertex_slice as u32,
            t.index_slice as u32,
            t.record_slice as u32,
            collar_count as u32,
        ]);
        for (k, col) in self.collars.iter().take(MAX_TRUNK_COLLARS).enumerate() {
            let base = 52 + 4 * k;
            c[base] = col.dir_x.to_bits();
            c[base + 1] = col.dir_z.to_bits();
            c[base + 2] = col.sharpness.to_bits();
            c[base + 3] = col.amplitude.to_bits();
            c[116 + 4 * k] = col.rise.to_bits();
        }
        c[180] = s[3].to_bits();
        c[181..184].copy_from_slice(&self.carving.map(f32::to_bits));
        let br = self.bark_relief;
        c[184..188].copy_from_slice(&[
            br[0].to_bits(),
            br[1].to_bits(),
            br[2].to_bits(),
            br[3].to_bits(),
        ]);
        c[188..192].copy_from_slice(&[
            br[4].to_bits(),
            br[5].to_bits(),
            br[6].to_bits(),
            f(self.joints.high),
        ]);
        let j = self.joints;
        c[192..].copy_from_slice(&[j.apart, j.year, j.turn, j.paired].map(f));
        c
    }
}

/// The passes' pipelines, where every one has compiled.
fn compiled(gpu: &Gpu, variant: usize) -> Option<Vec<&wgpu::ComputePipeline>> {
    passes(gpu, variant).iter().map(Program::compiled).collect()
}

/// The camera's view as the passes and the CPU reference both read it: its
/// eye and direction, pixels a metre at one metre for this viewport's
/// height, its near plane and its frustum's planes.
pub fn viewer(camera: &Camera, viewport: (u32, u32)) -> Viewer {
    let aspect = f64::from(viewport.0.max(1)) / f64::from(viewport.1.max(1));
    let pixels =
        crate::select::frame::pixels_per_metre(f64::from(viewport.1), camera.field_of_view);
    Viewer {
        eye: camera.position,
        forward: (camera.target - camera.position).normalized(),
        pixels_per_metre: pixels,
        near: camera.near,
        orthographic: false,
        planes: Some(wide(crate::select::frame::planes(
            &camera.view_projection(aspect),
        ))),
    }
}

fn wide(planes: [[f32; 4]; 6]) -> [[f64; 4]; 6] {
    planes.map(|p| p.map(f64::from))
}
