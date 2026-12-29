//! Which level every leaf is drawn at, decided on the GPU once per frame.
//!
//! One compute thread per placement projects the element's deviation at that
//! leaf's depth and takes the coarsest level that stays under half a pixel; a
//! leaf whose sphere is outside the frustum takes the unseen bucket instead.
//! Each level's list is compacted in placement-index order, so ties in depth
//! resolve identically on every draw, and the levels lie end to end in one
//! list, each from its own start. Its count drives one indexed indirect draw.
//!
//! Nothing survives the frame. There is no hysteresis and no previous-frame
//! state: the switch is below a pixel by construction, so there is nothing to
//! smooth, and a camera cut or a fresh tree needs nothing forgotten.
mod bind;
pub(crate) mod frame;
pub(crate) mod prefix;

use std::ops::Range;
use telperion_core::foliage::Develops;

use telperion_core::{
    foliage::{Instances, Reference},
    mesh,
};

use crate::{
    buffer::{self, Held, Region},
    device::Gpu,
    later::Later,
    Camera,
};

#[cfg(test)]
thread_local! {
    /// How many times nearer than they are flowers are chosen for, for a test
    /// that asks for every petal of them in a diagnostic view.
    pub(crate) static NEARER: std::cell::Cell<f64> = const { std::cell::Cell::new(1.0) };
}

/// Threads per workgroup, matching `select.wgsl`'s membership bitset.
const WORKGROUP: u32 = 256;

/// The most levels one element may be selected from. The per-workgroup tally
/// lives in workgroup memory, which is sized when the shader is compiled; the
/// core's ladder doubles, so sixteen levels would be an element of tens of
/// thousands of triangles and no leaf is that.
pub const MAX_LEVELS: usize = 16;

/// An indexed indirect draw is five words: index count, instance count, first
/// index, base vertex, first instance.
const ARGUMENT_WORDS: usize = 5;

/// Which level the crown is drawn at. `Chosen` is the per-frame decision this
/// module exists for; `Forced` holds every leaf the frame shows at one level,
/// which is how a measurement asks what a level costs. Forcing still runs the
/// pass, so what is measured includes deciding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Level {
    #[default]
    Chosen,
    Forced(u32),
}

/// What a crown is besides its arrays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CrownHead {
    pub reference: Reference,
    pub count: u32,
    pub overlap: f32,
    pub max_leaf_scale: f32,
    /// What its placements carry of their own; some of them as fruit.
    pub develops: Develops,
    pub fruiting: bool,
}

impl CrownHead {
    pub fn of(instances: &Instances) -> Self {
        let reference = instances.reference;
        let scales = instances.leaves.iter().map(|&leaf| reference.scale(leaf));
        Self {
            reference,
            count: instances.len() as u32,
            overlap: instances.overlap,
            max_leaf_scale: scales.fold(0.0_f64, f64::max) as f32,
            develops: match (&instances.development[..], &instances.scales[..]) {
                ([], _) => Develops::Not,
                (_, []) => Develops::Stage,
                _ => Develops::Cone,
            },
            fruiting: instances.development.iter().any(|state| state[1] != 0),
        }
    }
}

/// The sky each placement sees and its stage, as the shaders read them, in
/// whole words; empty where a crown has neither.
pub(crate) fn states(instances: &Instances) -> Vec<u8> {
    let (raw, development) = (&instances.sky_visibility, &instances.development);
    if development.is_empty() {
        let mut padded = raw.clone();
        padded.resize(raw.len().div_ceil(4) * 4, 255);
        return padded;
    }
    // The backing GPU buffers can retain capacity after a smaller submit.
    // Interleave active words so no offset relies on allocation size.
    let mut padded = Vec::with_capacity(development.len() * 8);
    for (i, state) in development.iter().enumerate() {
        padded.extend_from_slice(state);
        let sky = raw.get(i).copied().unwrap_or(255);
        let cone = instances.scales.get(i);
        padded.extend(cone.map_or([sky, 0, 0, 0], |&[size, open]| [sky, size, open, 255]));
    }
    padded
}

/// What the selection buffers cost for a crown of this shape. Shared with the
/// fit check, so what is judged before the upload is what the upload takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sizes {
    /// Bytes between two levels' start words, so each can be bound at a
    /// dynamic offset (`slot_alignment`).
    pub slot: u64,
    /// Every level's list end to end: each leaf is in at most one level, so
    /// the crown fills it once.
    pub lists: u64,
    pub starts: u64,
    pub counts: u64,
    pub arguments: u64,
    pub scratch: u64,
}

/// The spacing every start word can be bound at: the selection writes the
/// starts as storage and the draw reads its level's as a uniform, a broadcast
/// load where a storage word cost the vertex-bound spruce 17% of its draw.
pub fn slot_alignment(limits: &wgpu::Limits) -> u64 {
    u64::from(
        (limits.min_uniform_buffer_offset_alignment)
            .max(64)
            .max(limits.min_storage_buffer_offset_alignment),
    )
}

/// The bytes each selection buffer needs for this many placements at this many
/// levels. The unseen bucket is a counter like any other, so there is one more
/// counter than there are levels.
pub fn sizes(instances: usize, levels: usize, alignment: u64) -> Sizes {
    let slot = alignment.max(1);
    Sizes {
        slot,
        lists: ((instances * size_of::<u32>()) as u64).div_ceil(slot) * slot,
        starts: slot * levels as u64,
        counts: ((levels + 1) * size_of::<u32>()) as u64,
        arguments: (levels * ARGUMENT_WORDS * size_of::<u32>()) as u64,
        scratch: ((instances + (levels + 1) * instances.div_ceil(WORKGROUP as usize))
            * size_of::<u32>()) as u64,
    }
}

/// Compiled selection compute pipelines and bind group layouts shared across
/// multiple crowns so adding trees compiles zero new pipelines.
#[derive(Clone)]
pub(crate) struct SelectPipelines {
    pub(crate) pipelines: [Later<wgpu::ComputePipeline>; 3],
    pub(crate) compute_layout: wgpu::BindGroupLayout,
    pub(crate) draw_layout: wgpu::BindGroupLayout,
}

impl SelectPipelines {
    pub(crate) fn new(gpu: &Gpu) -> Self {
        let compute_layout = bind::compute_layout(gpu);
        let draw_layout = bind::draw_layout(gpu);
        let pipelines = bind::pipelines(gpu, &compute_layout);
        Self {
            pipelines,
            compute_layout,
            draw_layout,
        }
    }
}

/// The compute pipeline, the buffers it fills, and the bind groups the foliage
/// pass reads them back through.
pub struct Select {
    pipelines: [Later<wgpu::ComputePipeline>; 3],
    compute_layout: wgpu::BindGroupLayout,
    draw_layout: wgpu::BindGroupLayout,
    uniforms: crate::buffer::Owned,
    /// The leaf view: one placement at identity and a list of one, bound
    /// through the same layout as the crown.
    leaf: Option<wgpu::BindGroup>,
    /// The element's vertices' sheets, which the crown's fragments read.
    sheets: Option<wgpu::Buffer>,
    /// Dummy `[0u32]` limb map bound while calm (zero allocation until wind turns on).
    dummy_limbs: crate::buffer::Owned,
    /// Dummy `[0xFFFF_FFFFu32]` sky-visibility buffer bound when no volumetric sky_visibility is present.
    dummy_sky_vis: crate::buffer::Owned,
    limbs: Option<Held>,
    has_limbs: bool,
    sky_vis: Option<Held>,
    has_sky_vis: bool,
    placements: Option<Held>,
    masses: Option<Held>,
    deviations: Option<Held>,
    lists: Option<Held>,
    starts: Option<Held>,
    counts: Option<Held>,
    arguments: Option<Held>,
    scratch: Option<Held>,
    compute: Option<wgpu::BindGroup>,
    draw: Option<wgpu::BindGroup>,
    /// The indirect blocks as each frame starts them: the level's own index
    /// range, and no instances until the pass counts them.
    reset: Vec<u32>,
    /// Each level's range in the element's shared index buffer, coarsest first.
    levels: Vec<Range<u32>>,
    instances: u32,
    /// Bytes between two levels' start words (`Sizes::slot`).
    slot: u32,
    pub(crate) inspecting: bool,
    forced: Level,
    /// The element's bounding sphere at the origin: centre, then radius.
    sphere: [f32; 4],
    /// Conservative frustum-only radius about `sphere.xyz` when form variation
    /// is active (bounds mirrored and posed sheets without shifting LOD/thinning).
    cull_radius: f32,
    /// Active material form variation (`0` = dormant).
    form_variation: f32,
    /// Characteristic thinning radius (`frame::thin_radius`) for `leaf_kept`.
    thin_radius: f32,
    /// The box the submitted crown's positions were quantised against.
    reference: telperion_core::foliage::Reference,
    /// The organ's rachis and pedicel lengths and the rachis's droop
    /// (`frame::Uniforms::stalk`); zero on leaves.
    stalk: [f32; 3],
    /// How many of the element's levels, coarsest first, are the rachis's and
    /// how many after them a prickle's.
    stem_levels: [usize; 2],
    /// Whether the view leaves all but the prickles out.
    pub(crate) prickles_alone: bool,
    /// Whole-crown prefix state and realized share from the last dispatch.
    prefix: prefix::Prefix,
    /// Smooth leaf-emergence rank band coefficient (`0` dormant for standalone
    /// `Renderer`, `0.45` for forest Hero crowns).
    emerge_coeff: f32,
}

impl Select {
    #[cfg(test)]
    pub fn new(gpu: &Gpu) -> Self {
        let shared = SelectPipelines::new(gpu);
        Self::with_shared(gpu, &shared)
    }

    pub(crate) fn with_shared(gpu: &Gpu, shared: &SelectPipelines) -> Self {
        let dummy_limbs = crate::buffer::Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("foliage dummy limbs"),
                size: size_of::<u32>() as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        gpu.queue
            .write_buffer(&dummy_limbs, 0, bytemuck::cast_slice(&[0u32]));
        let dummy_sky_vis = crate::buffer::Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("foliage dummy sky vis"),
                size: size_of::<u32>() as u64,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        gpu.queue
            .write_buffer(&dummy_sky_vis, 0, bytemuck::cast_slice(&[0xFFFF_FFFFu32]));
        Self {
            pipelines: shared.pipelines.clone(),
            uniforms: crate::buffer::Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("selection"),
                    size: size_of::<frame::Uniforms>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                },
            ),
            leaf: None,
            sheets: None,
            dummy_limbs,
            dummy_sky_vis,
            limbs: None,
            has_limbs: false,
            sky_vis: None,
            has_sky_vis: false,
            compute_layout: shared.compute_layout.clone(),
            draw_layout: shared.draw_layout.clone(),
            placements: None,
            masses: None,
            deviations: None,
            lists: None,
            starts: None,
            counts: None,
            arguments: None,
            scratch: None,
            compute: None,
            draw: None,
            reset: Vec::new(),
            levels: Vec::new(),
            instances: 0,
            slot: 0,
            inspecting: false,
            forced: Level::default(),
            sphere: [0.0; 4],
            cull_radius: 0.0,
            form_variation: 0.0,
            thin_radius: 0.0,
            stalk: [0.0; 3],
            stem_levels: [0; 2],
            prickles_alone: false,
            reference: telperion_core::foliage::Reference::default(),
            prefix: prefix::Prefix::default(),
            emerge_coeff: 0.0,
        }
    }

    /// Overrides the leaf prefix share (`Some(s)` clamped to
    /// `[prefix::MIN_PREFIX_SHARE, 1.0]`), or returns to automatic lossless
    /// distance prefix when `None`, non-finite, or `<= 0.0`.
    pub(crate) fn set_prefix(&mut self, share: Option<f32>) {
        self.prefix.set(share);
    }

    /// Sets the smooth leaf-emergence rank transition band coefficient (`0` = dormant).
    pub(crate) fn set_emerge_coeff(&mut self, coeff: f32) {
        self.emerge_coeff = coeff.clamp(0.0, 1.0);
    }

    /// Sets the active form variation (`0` = dormant, no extra frustum pad).
    pub(crate) fn set_form_variation(&mut self, value: f32) {
        self.form_variation = value.max(0.0);
    }

    /// The organ's rachis and pedicel lengths, which size its
    /// inflorescences, and the rachis's droop, which lays it (fn-253); zero
    /// on the leaves, where no instance is a rachis.
    pub(crate) fn set_stalk(&mut self, rachis: f32, pedicel: f32, droop: f32) {
        self.stalk = [rachis, pedicel, droop];
    }

    /// Lets the crown's buffers go, back to the state before any crown.
    pub(crate) fn release(&mut self) {
        for held in [
            &mut self.limbs,
            &mut self.sky_vis,
            &mut self.placements,
            &mut self.masses,
            &mut self.deviations,
            &mut self.lists,
            &mut self.starts,
            &mut self.counts,
            &mut self.arguments,
            &mut self.scratch,
        ] {
            *held = None;
        }
        self.has_limbs = false;
        self.has_sky_vis = false;
        (self.compute, self.draw) = (None, None);
        (self.leaf, self.sheets) = (None, None);
        (self.reset, self.levels, self.instances) = (Vec::new(), Vec::new(), 0);
        self.prefix.release();
    }

    /// Takes the crown: the placements as a storage buffer, the levels'
    /// deviations, and room for the lists, counters and indirect blocks one
    /// frame fills. A crown with no leaves, or an element with no levels,
    /// takes nothing at all and selects nothing.
    /// `element` is the one drawn, which is the foliage's own or the floret
    /// with its card in front (`card.rs`).
    #[cfg(test)]
    pub fn submit(
        &mut self,
        gpu: &Gpu,
        foliage: &mesh::Foliage,
        element: &telperion_core::foliage::Element,
        level: Level,
    ) -> Option<telperion_core::surface::Bounds> {
        self.submit_with_prepared(gpu, foliage, element, level, None, None)
    }

    pub(crate) fn submit_with_prepared(
        &mut self,
        gpu: &Gpu,
        foliage: &mesh::Foliage,
        element: &telperion_core::foliage::Element,
        level: Level,
        precomputed_masses: Option<&[f32]>,
        precomputed_limbs: Option<&[u32]>,
    ) -> Option<telperion_core::surface::Bounds> {
        let crown = crate::submit::crown_of(foliage);
        self.has_limbs = false;
        self.has_sky_vis = false;
        self.prefix.submit(&CrownHead::of(&foliage.instances));
        if !foliage.instances.is_empty() && !element.levels.is_empty() {
            buffer::write(
                gpu,
                &mut self.placements,
                "foliage placements",
                wgpu::BufferUsages::STORAGE,
                bytemuck::cast_slice(&foliage.instances.leaves),
            );
            let states = states(&foliage.instances);
            if !states.is_empty() {
                buffer::write(
                    gpu,
                    &mut self.sky_vis,
                    "foliage sky visibility",
                    wgpu::BufferUsages::STORAGE,
                    &states,
                );
                self.has_sky_vis = true;
            }
            if let Some(limbs) = precomputed_limbs.filter(|l| !l.is_empty()) {
                buffer::write(
                    gpu,
                    &mut self.limbs,
                    "foliage limbs",
                    wgpu::BufferUsages::STORAGE,
                    bytemuck::cast_slice(limbs),
                );
                self.has_limbs = true;
            }
            let computed;
            let masses = match precomputed_masses {
                Some(m) => m,
                None => {
                    computed = crate::mass::grid(&foliage.instances, crown);
                    &computed
                }
            };
            buffer::write(
                gpu,
                &mut self.masses,
                "foliage masses",
                wgpu::BufferUsages::STORAGE,
                bytemuck::cast_slice(masses),
            );
        }
        self.setup(
            gpu,
            element,
            foliage.instances.reference,
            foliage.instances.len() as u32,
            level,
        );
        crown
    }

    /// `submit` for a crown whose arrays follow piece by piece into
    /// `crown_buffers`: `sizes` says how many bytes each takes.
    pub(crate) fn reserve_crown(
        &mut self,
        gpu: &Gpu,
        element: &telperion_core::foliage::Element,
        crown: &CrownHead,
        sizes: [u64; 4],
        level: Level,
    ) {
        self.prefix.submit(crown);
        let slots = [
            (&mut self.placements, "foliage placements"),
            (&mut self.sky_vis, "foliage sky visibility"),
            (&mut self.limbs, "foliage limbs"),
            (&mut self.masses, "foliage masses"),
        ];
        for ((slot, label), bytes) in slots.into_iter().zip(sizes) {
            buffer::reserve(gpu, slot, label, wgpu::BufferUsages::STORAGE, bytes);
        }
        self.has_sky_vis = sizes[1] > 0;
        self.has_limbs = sizes[2] > 0;
        self.setup(gpu, element, crown.reference, crown.count, level);
    }

    /// Where a crown's placements, states, limbs and masses go.
    pub(crate) fn crown_buffers(&self) -> [Option<&wgpu::Buffer>; 4] {
        [&self.placements, &self.sky_vis, &self.limbs, &self.masses]
            .map(|slot| slot.as_ref().map(Held::buffer))
    }

    fn setup(
        &mut self,
        gpu: &Gpu,
        element: &telperion_core::foliage::Element,
        reference: telperion_core::foliage::Reference,
        instances: u32,
        level: Level,
    ) {
        self.forced = level;
        self.instances = instances;
        self.prefix.reset_counts(instances);
        self.reference = reference;
        self.levels = element.levels.iter().map(|l| l.indices.clone()).collect();
        let sphere = frame::sphere(element);
        let cull = frame::cull_sphere(element);
        self.sphere = sphere;
        self.cull_radius = if cull[3] > 0.0 {
            cull[3] + (sphere[0] - cull[0]).abs()
        } else {
            0.0
        };
        self.thin_radius = frame::thin_radius(element);
        self.stem_levels = crate::thorn::levels(element);
        let sizes = sizes(
            self.instances as usize,
            self.levels.len(),
            slot_alignment(&gpu.device.limits()),
        );
        self.slot = sizes.slot as u32;
        if self.instances == 0 || self.levels.is_empty() {
            self.has_limbs = false;
            self.has_sky_vis = false;
            (self.compute, self.draw) = (None, None);
            return;
        }
        self.reset = self
            .levels
            .iter()
            .flat_map(|range| [range.len() as u32, 0, range.start, 0, 0])
            .collect();
        let deviations: Vec<f32> = element.levels.iter().map(|l| l.deviation as f32).collect();
        let storage = wgpu::BufferUsages::STORAGE;
        buffer::write(
            gpu,
            &mut self.deviations,
            "foliage level deviations",
            storage,
            bytemuck::cast_slice(&deviations),
        );
        buffer::reserve(
            gpu,
            &mut self.lists,
            "foliage level lists",
            storage | wgpu::BufferUsages::COPY_SRC,
            sizes.lists,
        );
        buffer::reserve(
            gpu,
            &mut self.starts,
            "foliage level starts",
            storage | wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_SRC,
            sizes.starts,
        );
        buffer::reserve(
            gpu,
            &mut self.counts,
            "foliage level counters",
            storage | wgpu::BufferUsages::COPY_SRC,
            sizes.counts,
        );
        buffer::reserve(
            gpu,
            &mut self.arguments,
            "foliage indirect arguments",
            storage | wgpu::BufferUsages::INDIRECT,
            sizes.arguments,
        );
        buffer::reserve(
            gpu,
            &mut self.scratch,
            "foliage selection scratch",
            storage,
            sizes.scratch,
        );
        self.rebind(gpu);
    }

    /// Lazily uploads per-placement limb indices once wind turns on.
    pub(crate) fn set_limbs(&mut self, gpu: &Gpu, limbs: &[u32]) {
        if limbs.is_empty() {
            return;
        }
        buffer::write(
            gpu,
            &mut self.limbs,
            "foliage limbs",
            wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(limbs),
        );
        self.has_limbs = true;
        self.rebind(gpu);
    }

    /// The buffer the element's surface coordinates, sheets and pivots were
    /// just written to.
    pub(crate) fn set_sheets(&mut self, gpu: &Gpu, sheets: &wgpu::Buffer) {
        self.leaf = Some(bind::leaf_group(gpu, &self.draw_layout, sheets));
        self.sheets = Some(sheets.clone());
        self.rebind(gpu);
    }

    /// The bind groups the buffers were just allocated for. Every submit
    /// builds them again: a buffer that outgrew its headroom is a new buffer,
    /// and a group holding the old one would bind what is no longer there.
    fn rebind(&mut self, gpu: &Gpu) {
        let (
            Some(placements),
            Some(masses),
            Some(deviations),
            Some(lists),
            Some(starts),
            Some(counts),
            Some(arguments),
            Some(scratch),
        ) = (
            &self.placements,
            &self.masses,
            &self.deviations,
            &self.lists,
            &self.starts,
            &self.counts,
            &self.arguments,
            &self.scratch,
        )
        else {
            self.has_limbs = false;
            self.has_sky_vis = false;
            (self.compute, self.draw) = (None, None);
            return;
        };
        self.compute = Some(bind::compute_group(
            gpu,
            &self.compute_layout,
            &self.uniforms,
            [
                placements, deviations, lists, counts, arguments, scratch, starts,
            ],
        ));
        let limbs_buf: &wgpu::Buffer = match (&self.limbs, self.has_limbs) {
            (Some(held), true) => held.buffer(),
            _ => &self.dummy_limbs,
        };
        let sky_vis_buf: &wgpu::Buffer = match (&self.sky_vis, self.has_sky_vis) {
            (Some(held), true) => held.buffer(),
            _ => &self.dummy_sky_vis,
        };
        self.draw = Some(bind::draw_group(
            gpu,
            &self.draw_layout,
            [placements, lists, masses],
            starts,
            [
                limbs_buf,
                sky_vis_buf,
                self.sheets.as_ref().unwrap_or(&self.dummy_limbs),
            ],
        ));
    }

    /// Whether any of what it chooses among are prickles.
    pub(crate) fn bears_prickles(&self) -> bool {
        self.stem_levels[1] > 0
    }

    /// Computes `(active_instances, realized_prefix_share)` for this frame.
    /// Inflorescences (`stalk[0] > 0.0`) are never sliced mid-unit.
    pub(crate) fn resolve_prefix(&self, camera: &Camera, viewport: (u32, u32)) -> (u32, f32) {
        // Prickles stand behind the flowers, and none is cut off with a slice.
        if self.bears_prickles() {
            return (self.instances, 1.0);
        }
        self.prefix.resolve(
            self.instances,
            self.stalk[0],
            self.thin_radius,
            camera,
            viewport,
        )
    }

    /// Active placement count and realized share for shadow casting. Explicit
    /// prefix slices casters to `0..active`; automatic camera-distance prefix
    /// leaves the sun map camera-independent so camera motion stays cached.
    pub(crate) fn shadow_prefix(&self) -> (u32, f32) {
        self.prefix.shadow(self.instances, self.stalk[0])
    }

    /// Writes frame uniforms and resets counters/indirect args before a shared
    /// compute pass. Returns the active placement count when ready to dispatch.
    pub(crate) fn prepare_dispatch(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        viewport: (u32, u32),
        crown: bool,
    ) -> Option<u32> {
        let ready =
            crown && self.compute.is_some() && self.counts.is_some() && self.arguments.is_some();
        if !ready {
            return None;
        }
        let (active, realized) = self.resolve_prefix(camera, viewport);
        self.prefix.active_instances = active;
        self.prefix.realized_share = realized;
        let uniforms = self.frame(camera, viewport, active, realized);
        // Selection owns word zero. The rest of the aligned uniform slot
        // is unused on normal draws. Only inspection needs the level and
        // selection camera to scale the retained leaves from a second eye.
        if self.inspecting {
            let starts = self.starts.as_ref()?.buffer();
            for level in 0..self.levels.len() {
                let mut words = [0.0f32; 11];
                words[0] = level as f32;
                words[3..7].copy_from_slice(&uniforms.eye);
                words[7..].copy_from_slice(&uniforms.forward);
                gpu.queue.write_buffer(
                    starts,
                    level as u64 * u64::from(self.slot) + 4,
                    bytemuck::cast_slice(&words),
                );
            }
        }
        gpu.queue
            .write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));
        let counts = self.counts.as_ref().unwrap();
        let arguments = self.arguments.as_ref().unwrap();
        encoder.clear_buffer(counts.buffer(), 0, Some(counts.region().used()));
        gpu.queue
            .write_buffer(arguments.buffer(), 0, bytemuck::cast_slice(&self.reset));
        Some(active)
    }

    /// Records the three selection compute dispatches into an already-open pass.
    /// The programs a crown's levels are chosen by.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn programs(&self) -> impl Iterator<Item = &dyn crate::later::Needed> {
        self.pipelines.iter().map(|p| p as _)
    }

    pub(crate) fn dispatch_into_pass(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::ComputePass<'_>,
        active: u32,
    ) {
        let Some(compute) = &self.compute else {
            return;
        };
        pass.set_bind_group(0, compute, &[]);
        let maximum = gpu.device.limits().max_compute_workgroups_per_dimension;
        let leaves = grid(active.div_ceil(WORKGROUP), maximum);
        let levels = (self.levels.len() as u32 + 1, 1);
        for (pipeline, (x, y)) in self.pipelines.iter().zip([leaves, levels, leaves]) {
            pass.set_pipeline(pipeline);
            pass.dispatch_workgroups(x, y, 1);
        }
    }

    /// Starts the counters and the indirect blocks at nothing and runs the
    /// pass. `crown` is false for a view with no crown to select from, and a
    /// crown of no leaves has nothing to run; a timed frame opens the pass
    /// anyway, empty, so its timestamp pair is written and no resolve is left
    /// waiting on the device for a query that no pass wrote.
    pub fn dispatch(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        viewport: (u32, u32),
        crown: bool,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) {
        let active = self.prepare_dispatch(gpu, encoder, camera, viewport, crown);
        if active.is_none() && timestamps.is_none() {
            return;
        }
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: Some("select"),
            timestamp_writes: timestamps,
        });
        if let Some(active) = active {
            self.dispatch_into_pass(gpu, &mut pass, active);
        }
    }

    /// What this frame decides against: the frustum a leaf must fall inside,
    /// the eye it is measured from, and the pixels a metre spans at it.
    fn frame(
        &self,
        camera: &Camera,
        viewport: (u32, u32),
        active: u32,
        realized: f32,
    ) -> frame::Uniforms {
        let (width, height) = (f64::from(viewport.0.max(1)), f64::from(viewport.1.max(1)));
        let forward = (camera.target - camera.position).normalized();
        let metre = frame::pixels_per_metre(height, camera.field_of_view);
        #[cfg(test)]
        let metre = metre * NEARER.get();
        frame::Uniforms {
            planes: frame::planes(&camera.view_projection(width / height)),
            eye: frame::point(camera.position, metre),
            forward: frame::point(forward, camera.near),
            sphere: self.sphere,
            box_min: frame::point(self.reference.min, f64::from(self.emerge_coeff)),
            box_extent: frame::point(self.reference.extent, f64::from(realized)),
            instances: active,
            levels: self.levels.len() as u32,
            slot: self.slot / size_of::<u32>() as u32,
            forced: match self.forced {
                Level::Chosen => -1,
                Level::Forced(level) => level as i32,
            },
            stalk: [
                self.stalk[0],
                self.stalk[1],
                self.stem_levels[0] as f32,
                self.stalk[2],
            ],
            thin: [
                self.thin_radius,
                if self.form_variation > 0.0 {
                    self.cull_radius
                } else {
                    0.0
                },
                self.prefix.overlap,
                match self.prickles_alone {
                    true => -(self.stem_levels[1] as f32),
                    false => self.stem_levels[1] as f32,
                },
            ],
        }
    }

    /// Binds the crown's placements and the lists with one level's start,
    /// for the indirect draw of that level.
    pub fn bind_level(&self, pass: &mut wgpu::RenderPass<'_>, level: usize) -> bool {
        let Some(draw) = &self.draw else {
            return false;
        };
        pass.set_bind_group(1, draw, &[self.slot * level as u32]);
        true
    }

    /// Binds the leaf view's single placement at identity.
    pub fn bind_leaf(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(1, self.leaf.as_ref(), &[0]);
    }

    /// The indirect block one level's draw reads its instance count from.
    pub fn arguments(&self, level: usize) -> Option<(&wgpu::Buffer, u64)> {
        let arguments = self.arguments.as_ref()?;
        let words = (level * ARGUMENT_WORDS * size_of::<u32>()) as u64;
        (words < arguments.region().used()).then(|| (arguments.buffer(), words))
    }

    /// Each level's range in the element's shared index buffer, coarsest
    /// first; the last is the element itself.
    pub fn levels(&self) -> &[Range<u32>] {
        &self.levels
    }

    /// The placements the pass classifies, which is the crown as it was
    /// submitted and not what any one frame drew of it.
    pub fn instances(&self) -> u32 {
        self.instances
    }

    /// Placements evaluated by the last selection dispatch (`<= instances`).
    pub fn active_instances(&self) -> u32 {
        self.prefix.active_instances
    }

    /// Realized prefix share from the last selection dispatch (`(0, 1]`).
    pub fn prefix_share(&self) -> f32 {
        self.prefix.realized_share
    }

    /// Total GPU buffer bytes held by this selection instance.
    pub(crate) fn bytes(&self) -> u64 {
        let held = [
            &self.limbs,
            &self.placements,
            &self.masses,
            &self.deviations,
            &self.lists,
            &self.starts,
            &self.counts,
            &self.arguments,
            &self.scratch,
        ]
        .into_iter()
        .flatten()
        .map(|h| h.buffer().size())
        .sum::<u64>();
        self.uniforms.size() + self.dummy_limbs.size() + held
    }

    /// The live placement range, for a caller that wants to see what went up.
    pub fn region(&self) -> Option<Region> {
        Some(self.placements.as_ref()?.region())
    }

    /// Each instance's level as the last dispatch chose it, or `None` for
    /// one it gave to the unseen bucket: the lists read back (fn-253).
    #[cfg(test)]
    pub(crate) fn chosen(&self, gpu: &Gpu) -> Vec<Option<u32>> {
        let mut out = vec![None; self.instances as usize];
        for (level, ids) in self.level_lists(gpu).iter().enumerate() {
            for &id in ids {
                out[id as usize] = Some(level as u32);
            }
        }
        out
    }

    /// Each level's list as the last dispatch left it, in the order its draw
    /// reads it: level *k* is `counts[k]` words from the level's start word.
    #[cfg(test)]
    pub(crate) fn level_lists(&self, gpu: &Gpu) -> Vec<Vec<u32>> {
        let (Some(lists), Some(starts), Some(counts)) =
            (&self.lists, self.starts(gpu), self.counted(gpu))
        else {
            return Vec::new();
        };
        let words = words(&buffer::read(gpu, lists).expect("lists read back"));
        (counts.iter().zip(starts))
            .map(|(&count, start)| words[start as usize..(start + count) as usize].to_vec())
            .collect()
    }

    /// Each level's start word as the last dispatch wrote it, coarsest first.
    #[cfg(test)]
    pub(crate) fn starts(&self, gpu: &Gpu) -> Option<Vec<u32>> {
        let words = words(&buffer::read(gpu, self.starts.as_ref()?)?);
        let slot = self.slot as usize / size_of::<u32>();
        Some(
            (0..self.levels.len())
                .map(|level| words[level * slot])
                .collect(),
        )
    }

    /// What the last frame's pass counted: one entry per level, coarsest
    /// first, and the leaves no level drew. Reading it stalls on the device,
    /// so it is a check and a record, never a per-frame call.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn counted(&self, gpu: &Gpu) -> Option<Vec<u32>> {
        let mut counts = words(&buffer::read(gpu, self.counts.as_ref()?)?);
        if let Some(unseen) = counts.last_mut() {
            *unseen += self.instances.saturating_sub(self.prefix.active_instances);
        }
        Some(counts)
    }
}

/// A buffer read back as the words it holds.
#[cfg(not(target_arch = "wasm32"))]
fn words(bytes: &[u8]) -> Vec<u32> {
    (bytes.as_chunks::<4>().0.iter())
        .map(|word| u32::from_ne_bytes(*word))
        .collect()
}

/// The groups a per-leaf pass dispatches, folded into a second dimension once
/// the first runs out, as generation does: a crown of more than 65,535 groups
/// of 256 leaves would otherwise be refused (fn-194). The shader rebuilds the
/// flat index and the last row's overhang returns past the last leaf.
fn grid(groups: u32, maximum: u32) -> (u32, u32) {
    (groups.min(maximum), groups.div_ceil(maximum).max(1))
}

#[cfg(test)]
mod tests;
