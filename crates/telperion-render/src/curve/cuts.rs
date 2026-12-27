//! The cut faces' own meshes (`telperion_core::surface::CutShape`), each as
//! fine as the view needs: made when a view first comes that near and kept. The
//! coarsest is there at once, and finer ones are made a piece a frame.
//! The passes draw the bark up to a face's edge, so they are told which mesh
//! stands there this frame.
use super::{Curve, Viewer, SECTION_FLOATS, VERTEX_FLOATS};
use crate::{buffer::Owned, device::Gpu, forest::arena::pack_low};
use telperion_core::surface::{CutShape, FaceMaker, FaceMesh, FaceVertex, Saw};
use wgpu::util::DeviceExt;

/// Words of a vertex as the wood is drawn from it.
const WORDS: usize = VERTEX_FLOATS as usize;
/// How many pixels may lie between two points of torn wood where a coarser mesh
/// would do: closer ones flicker, and from further apart tufts lose their form.
const PIXELS: f64 = 2.0;
/// Looks at the torn wood a frame may take to make meshes of it
/// (`FaceMaker::advance`): 4 ms on an M3 Max, and 8 for a break.
const WORK: usize = 8_000;

/// What a face is drawn as: the mesh of that number, or its middle alone.
type Level = Option<usize>;

struct Mesh {
    vertices: Owned,
    indices: Owned,
    count: u32,
    /// The words of its edge, which the bark's end is joined to.
    ring: Vec<u32>,
}

struct Cut {
    shape: CutShape,
    /// The run it ends, by its first point, and the limb that sways it.
    name: u32,
    limb: u32,
    radius: f32,
    level: Level,
    meshes: Vec<Option<Mesh>>,
    /// The level being made.
    making: Option<(usize, FaceMaker)>,
    /// The words of its edge among the sections', and those of the clusters
    /// that say how many points it has.
    ring: usize,
    clusters: Vec<usize>,
}

/// Every face of a tree, and the pair of section rows of its first saw.
#[derive(Default)]
pub(crate) struct Cuts {
    pub first: u32,
    faces: Vec<Cut>,
    /// Every frame has the meshes its view asks for, however long they take:
    /// a still is one frame.
    pub at_once: bool,
    /// The view asked for a mesh that is still being made: the next frame has
    /// more of it.
    pub making: bool,
    /// Another mesh stands somewhere than when the sun's map was last drawn.
    stale: bool,
}

/// A saw's plane, its limb, and where its tool's marks are laid out from.
pub(super) fn place(saw: &Saw) -> [f32; 16] {
    let (n, axis, at, from) = (saw.plane.normal, saw.axis, saw.centre, saw.origin);
    let rows = [
        [n.x, n.y, n.z, saw.plane.offset],
        [axis.x, axis.y, axis.z, f64::from(saw.years)],
        [at.x, at.y, at.z, saw.radius],
        [from.x, from.y, from.z, saw.breadth],
    ];
    let mut out = [0.0; 16];
    for (to, from) in out.iter_mut().zip(rows.as_flattened()) {
        *to = *from as f32;
    }
    out
}

/// Section rows the saws take, their faces' edges with them.
pub(crate) fn rows(curve: &Curve) -> usize {
    let shapes = curve.saws.iter().filter_map(|saw| curve.cut_shape(saw));
    let edges = shapes.map(|shape| (words(&shape)).div_ceil(SECTION_FLOATS));
    usize::from(!curve.saws.is_empty()) + 2 * curve.saws.len() + edges.sum::<usize>()
}

/// Heights of the bark's end a row lists: every other point of the edge.
fn heights(shape: &CutShape) -> usize {
    shape.widest_ring() / 2
}

/// Bytes of the larger of the two buffers of `shape`'s `level`th mesh: an index
/// is a word, and there are two triangles to a point.
fn bytes(shape: &CutShape, level: usize) -> Option<u64> {
    Some((shape.most_points(level)? * WORDS.max(6) * size_of::<u32>()) as u64)
}

/// The most a buffer takes of a face's coarsest mesh, which every face has.
pub(crate) fn coarsest_bytes(curve: &Curve) -> u64 {
    let shapes = curve.saws.iter().filter_map(|saw| curve.cut_shape(saw));
    let least = |shape: CutShape| bytes(&shape, shape.coarsest()?);
    shapes.filter_map(least).max().unwrap_or(0)
}

fn words(shape: &CutShape) -> usize {
    heights(shape) + shape.widest_ring() * WORDS
}

impl Cut {
    /// A point of the face as `curve_emit.wgsl` writes one of the bark. It
    /// names its run by its first point, split so that floats hold it, with
    /// the share of the way out, and says so by an angle past any turn.
    fn vertex(&self, v: &FaceVertex) -> [u32; WORDS] {
        let share = |v: f32| (127.0 * v.clamp(0.0, 1.0)).round() as u32;
        let [x, y, z] = v.position.map(f32::to_bits);
        let [nx, ny, nz] = v.normal;
        [
            x,
            y,
            z,
            pack_low(nx, 0),
            pack_low(ny, share(v.sky)),
            pack_low(nz, share(v.past)),
            ((self.name >> 12) as f32 + v.share).to_bits(),
            (1_048_576.0 + (self.name & 4095) as f32).to_bits(),
            self.radius.to_bits(),
            self.limb,
        ]
    }

    fn upload(&self, gpu: &Gpu, mesh: &FaceMesh) -> Mesh {
        let vertices: Vec<_> = mesh.vertices.iter().map(|v| self.vertex(v)).collect();
        let buffer = |label, contents, usage| {
            let descriptor = wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            };
            Owned::new(gpu, gpu.device.create_buffer_init(&descriptor))
        };
        Mesh {
            vertices: buffer(
                "cut face vertices",
                bytemuck::cast_slice(&vertices),
                wgpu::BufferUsages::VERTEX,
            ),
            indices: buffer(
                "cut face indices",
                bytemuck::cast_slice(&mesh.indices),
                wgpu::BufferUsages::INDEX,
            ),
            count: mesh.indices.len() as u32,
            ring: vertices[..mesh.ring].as_flattened().to_vec(),
        }
    }

    /// The coarsest mesh `view` cannot tell from a finer one, or the finest a
    /// buffer of `limit` bytes holds.
    fn wanted(&self, view: &Viewer, limit: u64) -> Level {
        let pixels = view.pixels_at(self.shape.centre());
        let mut level = 0;
        while self.shape.finest(level + 1) * pixels <= PIXELS {
            level += 1;
        }
        while bytes(&self.shape, level)? > limit {
            level += 1;
        }
        Some(level)
    }

    fn made(&self, level: usize) -> bool {
        self.meshes.get(level).is_some_and(Option::is_some)
    }

    /// The mesh to make next where `wanted` is not there yet: the coarsest
    /// first, so that something stands there soon.
    fn next(&self, wanted: Level) -> Level {
        let wanted = wanted.filter(|&level| !self.made(level))?;
        let levels = wanted..=self.shape.coarsest()?;
        levels.rev().find(|&level| !self.made(level))
    }

    /// What there is nearest to `wanted`, the finer first.
    fn there(&self, wanted: Level) -> Level {
        let wanted = wanted?;
        let mut levels = (0..=wanted).rev().chain(wanted + 1..self.meshes.len());
        levels.find(|&level| self.made(level))
    }

    /// Goes on with the `level`th mesh while there is work `left`.
    fn make(&mut self, gpu: &Gpu, level: usize, left: &mut usize) {
        if self.making.as_ref().is_none_or(|(at, _)| *at != level) {
            self.making = self.shape.maker(level).map(|maker| (level, maker));
        }
        let made = self.making.as_mut().and_then(|(_, m)| m.advance(left));
        if let Some(mesh) = made {
            self.making = None;
            if self.meshes.len() <= level {
                self.meshes.resize_with(level + 1, || None);
            }
            self.meshes[level] = Some(self.upload(gpu, &mesh));
        }
    }

    fn mesh(&self) -> Option<&Mesh> {
        self.meshes.get(self.level?)?.as_ref()
    }

    /// The top byte of its clusters' limb: how often six doubled is its ring.
    fn doublings(&self) -> u32 {
        self.mesh()
            .map_or(0, |mesh| (mesh.ring.len() / WORDS / 6).ilog2())
    }
}

impl Cuts {
    pub(super) fn of(curve: &Curve, run_to_limb: &[u32]) -> Self {
        let face = |saw: &Saw| {
            let run = &curve.runs[saw.run as usize];
            let end = &curve.points[(run.first + run.count - 1) as usize];
            let sky = (end.sky_visibility.clamp(0.0, 1.0) * 255.0).round() as u32;
            let limb = run_to_limb.get(saw.run as usize).copied().unwrap_or(0);
            let of_run = |c: &telperion_core::surface::CurveCluster| c.run == saw.run;
            let clusters = curve.clusters.iter().enumerate();
            Some(Cut {
                shape: curve.cut_shape(saw)?,
                name: run.first,
                limb: limb & 0x00FF_FFFF | sky << 24,
                radius: end.radius as f32,
                level: None,
                meshes: Vec::new(),
                making: None,
                ring: 0,
                clusters: clusters
                    .filter(|(_, c)| of_run(c))
                    .map(|(k, _)| k)
                    .collect(),
            })
        };
        Self {
            faces: curve.saws.iter().filter_map(face).collect(),
            ..Self::default()
        }
    }

    /// The saws' rows after `sections`, two each from an even one, and behind
    /// them how high each bark's end stands and room for the face's edge.
    pub(super) fn pack(&mut self, curve: &Curve, sections: &mut Vec<[f32; SECTION_FLOATS]>) {
        if curve.saws.is_empty() {
            return;
        }
        if sections.len() % 2 == 1 {
            sections.push([0.0; SECTION_FLOATS]);
        }
        let first = sections.len();
        self.first = (first / 2) as u32;
        let mut at = (first + 2 * curve.saws.len()) * SECTION_FLOATS;
        let mut lists = Vec::new();
        let mut faces = self.faces.iter_mut();
        for (k, saw) in curve.saws.iter().enumerate() {
            let own = (first + 2 * k) * SECTION_FLOATS;
            let mut row = [0.0; SECTION_FLOATS];
            row[..16].copy_from_slice(&place(saw));
            if saw.years > 0 {
                let face = faces.next().expect("a face for every limb that ends");
                let heights = heights(&face.shape);
                row[16] = saw.turn() as f32;
                row[17] = saw.splay() as f32;
                row[18] = (at - own) as f32;
                row[19] = heights as f32;
                row[20] = (at - own + heights) as f32;
                face.ring = at + heights;
                let mut list = face.shape.rim(heights);
                let middle = face.vertex(&face.shape.middle());
                list.extend(middle.map(f32::from_bits));
                let rows = words(&face.shape).div_ceil(SECTION_FLOATS);
                list.resize(rows * SECTION_FLOATS, 0.0);
                at += list.len();
                lists.extend(list);
            }
            sections.extend([row, [0.0; SECTION_FLOATS]]);
        }
        sections.extend(lists.as_chunks::<SECTION_FLOATS>().0);
    }

    /// Takes over the meshes of faces that are as they were.
    pub(super) fn keep(&mut self, before: Self) {
        for old in before.faces {
            let same = |new: &&mut Cut| {
                (new.name, new.limb, new.radius) == (old.name, old.limb, old.radius)
                    && new.shape == old.shape
            };
            if let Some(new) = self.faces.iter_mut().find(same) {
                (new.meshes, new.making) = (old.meshes, old.making);
            }
        }
    }

    /// Goes on with the meshes `wanted` that are not there, those of the
    /// coarsest level first; whether any is still to be made.
    fn make(&mut self, gpu: &Gpu, wanted: &[Level]) -> bool {
        let mut left = if self.at_once { usize::MAX } else { WORK };
        loop {
            let missing = self.faces.iter().zip(wanted).enumerate();
            let next = missing.filter_map(|(k, (face, &wanted))| Some((k, face.next(wanted)?)));
            // The first of them.
            let Some((k, level)) = next.min_by_key(|&(_, level)| std::cmp::Reverse(level)) else {
                return false;
            };
            if left == 0 {
                return true;
            }
            self.faces[k].make(gpu, level, &mut left);
        }
    }

    /// Picks each face's mesh for this view and tells the passes, which read
    /// `sections` and `clusters`; whether any is another than before.
    pub(super) fn fit(
        &mut self,
        gpu: &Gpu,
        [sections, clusters]: [&Owned; 2],
        view: &Viewer,
    ) -> bool {
        let limit = gpu.device.limits().max_buffer_size;
        let faces = self.faces.iter();
        let wanted: Vec<_> = faces.map(|face| face.wanted(view, limit)).collect();
        self.making = self.make(gpu, &wanted);
        let mut changed = false;
        for (face, wanted) in self.faces.iter_mut().zip(wanted) {
            let level = face.there(wanted);
            if level == face.level {
                continue;
            }
            face.level = level;
            changed = true;
            let middle;
            let edge: &[u32] = match face.mesh() {
                Some(mesh) => &mesh.ring,
                None => {
                    middle = face.vertex(&face.shape.middle());
                    &middle
                }
            };
            let at = 4 * face.ring as u64;
            gpu.queue
                .write_buffer(sections, at, bytemuck::cast_slice(edge));
            let limb = face.limb & 0x00FF_FFFF | face.doublings() << 24;
            for &k in &face.clusters {
                let word = (k + 1) * super::GPU_CLUSTER_WORDS - 1;
                gpu.queue
                    .write_buffer(clusters, 4 * word as u64, bytemuck::bytes_of(&limb));
            }
        }
        self.stale |= changed;
        changed
    }

    /// Whether the sun's map shows meshes no longer there, asked once all are
    /// made: a map for every one of them would cost more than they do.
    pub(super) fn recast(&mut self) -> bool {
        !self.making && std::mem::take(&mut self.stale)
    }

    /// The faces' own triangles, through whichever pipeline is set.
    pub(super) fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        for mesh in self.faces.iter().filter_map(Cut::mesh) {
            pass.set_vertex_buffer(0, mesh.vertices.slice(..));
            pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..mesh.count, 0, 0..1);
        }
    }

    /// How many draws `draw` makes.
    pub(super) fn draws(&self) -> u32 {
        self.faces.iter().filter_map(Cut::mesh).count() as u32
    }

    pub(super) fn triangles(&self) -> u32 {
        let meshes = self.faces.iter().filter_map(Cut::mesh);
        meshes.map(|mesh| mesh.count / 3).sum()
    }

    pub(super) fn bytes(&self) -> u64 {
        let meshes = self
            .faces
            .iter()
            .flat_map(|face| face.meshes.iter().flatten());
        meshes
            .map(|mesh| mesh.vertices.size() + mesh.indices.size())
            .sum()
    }
}
