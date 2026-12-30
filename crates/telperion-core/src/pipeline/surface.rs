//! Independent, closed swept shells over solved tree paths. Buffers are caller-owned.
//!
//! The value table and the buffer types are always built; the builder and
//! its helpers sit behind the `geometry` feature, so a plan-only build of the
//! crate carries no sweep.
use crate::{math::Vec3, Error, Result};
mod ages;
#[cfg(feature = "geometry")]
mod angular;
#[cfg(feature = "geometry")]
mod attachment;
#[cfg(feature = "geometry")]
mod build;
pub(crate) mod buttress;
#[cfg(feature = "geometry")]
mod chunks;
#[cfg(feature = "geometry")]
mod curve;
pub mod encode;
pub(crate) mod fluting;
#[cfg(feature = "geometry")]
mod frames;
#[cfg(feature = "geometry")]
mod joints;
#[cfg(feature = "geometry")]
mod limbs;
#[cfg(feature = "geometry")]
mod normals;
#[cfg(all(feature = "geometry", any(test, feature = "cuts")))]
mod outline;
#[cfg(all(feature = "geometry", target_os = "linux", target_arch = "x86_64"))]
mod parallel;
mod paths;
#[cfg(feature = "geometry")]
pub mod prepared;
#[cfg(feature = "geometry")]
mod rings;
#[cfg(feature = "geometry")]
mod samples;
#[cfg(feature = "geometry")]
mod section;
#[cfg(feature = "geometry")]
mod shoulders;
#[cfg(feature = "geometry")]
pub(crate) mod twig_joint;
#[cfg(feature = "geometry")]
mod vascular;
#[cfg(all(test, feature = "geometry"))]
mod vascular_tests;
#[cfg(feature = "geometry")]
pub use shoulders::CambialSite;
#[cfg(feature = "geometry")]
pub use twig_joint::Joints;
#[cfg(feature = "geometry")]
mod stool;
use crate::catalogue::{bounded, input, value, Blend, Bounds as Rail, Site};
pub use ages::BarkAges;
#[cfg(feature = "geometry")]
pub(crate) use attachment::AttachmentSurface;
#[cfg(feature = "geometry")]
#[allow(unused_imports)]
pub use build::build;
#[cfg(all(test, feature = "geometry"))]
pub use build::extent;
#[cfg(feature = "geometry")]
use build::*;
#[cfg(feature = "geometry")]
#[allow(unused_imports)]
pub(crate) use build::{
    build_with_extra, faces, faces_with_extra, segments, segments_with_extra, Faces,
};
#[cfg(feature = "geometry")]
pub use buttress::{TrunkCollar, MAX_TRUNK_COLLARS};
#[cfg(feature = "geometry")]
use chunks::{Layout, Piece};
#[cfg(all(test, feature = "geometry"))]
pub(crate) use curve::middle;
#[cfg(feature = "geometry")]
#[allow(unused_imports)]
pub(crate) use curve::{curve, curve_with_extra, traced_with, traced_with_extra};
#[cfg(feature = "geometry")]
pub use curve::{
    BarkEdge, Between, Budget, Bulk, CoarseWood, Curve, CurveCluster, CurvePoint, CurveRun, CutEnd,
    CutShape, Demand, FaceMaker, FaceMesh, FaceVertex, Fillet, LimbEnd, PackedPoint, Parted,
    PartedChunk, Parting, Saw, Stems, Tessellation, Viewer, CLUSTER, CLUSTER_WORDS, FACE_SPACING,
    LEVELS, POINT_WORDS, RIBBON, SCALES, SECTION_FLOATS, STROKE,
};
#[cfg(feature = "geometry")]
pub(crate) use fluting::SurfaceExtra;
#[cfg(all(feature = "geometry", any(test, feature = "cuts")))]
pub(crate) use outline::{entered, outline};
#[cfg(feature = "geometry")]
pub(crate) use paths::Paths;
#[cfg(feature = "geometry")]
use rings::Resweep;
#[cfg(all(feature = "geometry", target_os = "linux", target_arch = "x86_64"))]
use rings::Swept;
#[cfg(feature = "geometry")]
pub(crate) use rings::{distances, drawn_from_with_extra, rings_with_extra, Rings, Sweep};
#[cfg(all(test, feature = "geometry"))]
pub(crate) use section::root_oval_load;
#[cfg(feature = "geometry")]
use {
    crate::{math::Transcendental, tree::Tree},
    frames::{frames, seed},
    samples::sample_path,
    shoulders::paths,
};
/// A wood buffer of exactly `n` elements, laid out before it fills: the
/// machine's refusal is the wood's, named with the bytes it asked for.
fn reserved<T>(n: usize) -> Result<Vec<T>> {
    let mut out = Vec::new();
    crate::memory::reserve(&mut out, n, "wood")?;
    Ok(out)
}
fn filled<T: Clone>(n: usize, value: T) -> Result<Vec<T>> {
    let mut out = reserved(n)?;
    out.resize(n, value);
    Ok(out)
}
/// The most vertices a wood chunk holds, so every index into it fits a `u16`.
pub const CHUNK_VERTICES: usize = 1 << 16;

/// One complete surface run, in descending order of its largest sample radius.
/// The spans tile an index buffer; a caster can draw a single prefix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceRun {
    pub first_index: u32,
    pub index_count: u32,
    pub largest_radius: f64,
}

/// A run of the wood, or one piece of a run too long for a chunk: the chunk
/// it is drawn from and its span of that chunk's indices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WoodRun {
    pub chunk: u32,
    /// The `Curve::runs` index this piece draws; the pieces of a split run
    /// share it.
    pub run: u32,
    pub span: SurfaceRun,
}

/// The elements a tree's wood buffers hold once it is swept. `build` reserves
/// by the same layout and a prediction sizes the specimen by it, so the ring
/// arithmetic is written once and read twice.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WoodExtent {
    /// Floats in every chunk's `positions`: three a vertex.
    pub positions: usize,
    /// Components in every chunk's `coords`, two a vertex, and the same
    /// count again in `normals`.
    pub coords: usize,
    /// Indices in every chunk's `indices`.
    pub indices: usize,
    /// The chunks the wood is written in.
    pub chunks: usize,
}
impl WoodExtent {
    /// Bytes the five buffers keep, each count times the size of the type
    /// that holds it. `coords` is counted twice (`normals` is its equal) and
    /// `sky_visibility` keeps one `u8` per vertex (`coords / 2`).
    pub fn bytes(&self) -> usize {
        self.positions * size_of::<f32>()
            + (self.coords * 2 + self.indices) * size_of::<u16>()
            + (self.coords / 2) * size_of::<u8>()
    }
}

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct SurfaceParams in "/surface" {
        /// How many sides each piece of wood is drawn with. Raising it makes
        /// the wood rounder and smoother, and costs triangles.
        pub radial_segments: u32 = "radialSegments" "sides" Rail::closed(3.0, 64.0) => [Expand] {
            wire: 12,
            check: input(Site::Surface, 1, "surface parameters"),
            note: "Wood is drawn with at most `radialSegments` sides (grown pipelines raise the \
                floor to 20 sides, or 36 when `/surface/cambialFluting > 0`, unless capped by \
                export detail); a run whose widest ring stands within 0.2 mm of its circle with \
                fewer takes the fewest that do (fn-362).",
            blend: Blend::Count,
            dial: bounded("radial_segments", "how many sides each piece of wood is drawn with",
                [2.0, 4.0]).span([6.0, 18.0]),
        },
        /// Organic cambial fluting forms musclewood ridges like sinew along
        /// mature trunks and major boughs.
        /// Thickened ridges follow vascular strands from root sectors toward
        /// the scaffold branches they feed and fade above each fork. Zero
        /// leaves stems unfluted. Slender wood and surface roots stay smooth.
        #[cfg_attr(feature = "json", serde(default))]
        pub cambial_fluting: f64 = "cambialFluting" "share"
            Rail::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 404,
            check: value(Site::Surface, 2, "cambialFluting"),
            note: "Attenuates smoothly to zero on slender branches and twigs so fluting expresses \
                only on thickened trunks and major scaffolds; varies organically across specimen seeds.",
            dial: bounded("cambial_fluting", "organic cambial fluting and musclewood sinew on \
                mature trunks and major boughs", [0.1, 0.25]),
        },
        /// Natural helical spiral grain and twisted trunk vascular flow along the
        /// wood, in normalized turns over the tree's height (negative left-handed,
        /// positive right-handed; ±1 reaches ±2 full turns). Zero leaves grain
        /// straight. Grain twists the bark and bends vascular strands between their anchors.
        #[cfg_attr(feature = "json", serde(default))]
        pub spiral_grain: f64 = "spiralGrain" "turns / 2"
            Rail::closed(-1.0, 1.0) => [Expand] {
            wire: 405,
            check: value(Site::Surface, 3, "spiralGrain"),
            dial: bounded("spiral_grain", "helical spiral grain and twisted trunk vascular flow",
                [0.15, 0.35]),
        },
        /// How much wider the trunk is where it meets the ground, as a
        /// multiple of its own radius. Raising it gives a broader buttress.
        pub flare_radius: f64 = "flareRadius" "multiple of radius"
            Rail::closed(1.0, 8.0) => [Plan, Expand] {
            wire: 16,
            check: input(Site::Surface, 4, "surface parameters"),
            note: "Applies by height, to branches near the ground too; seats leaves where \
                surface contact is on.",
            dial: bounded("flare_radius", "how much wider the trunk is at the ground, as a \
                multiple of its radius", [0.2, 0.4]).span([1.2, 2.4]),
        },
        /// How far up the trunk that flare reaches, as a share of the
        /// height. Raising it carries the swelling further up the bole.
        pub flare_falloff: f64 = "flareFalloff" "share of height"
            Rail::closed(1e-4, 1.0) => [Expand] {
            wire: 17,
            check: input(Site::Surface, 5, "surface parameters"),
            applies: "`flareRadius` one",
            dial: bounded("flare_falloff", "how far up the bole that flare reaches, as a share \
                of the height", [0.15, 0.3]),
        },
        /// How deep the trunk's base is sunk below the ground, as a share
        /// of the height. Raising it buries more of the flare.
        pub flare_depth: f64 = "flareDepth" "share of height" Rail::closed(0.0, 1.0) => [Expand] {
            wire: 18,
            check: input(Site::Surface, 6, "surface parameters"),
            note: "Buries one ring per trunk run even with no flare.",
            dial: bounded("flare_depth", "how deep the trunk's base is sunk below the ground, as \
                a share of the height", [0.15, 0.3]),
        },
        /// How deeply a child branch is set into its parent at a fork.
        /// Raising it sinks the junction further in, so the two read as one
        /// piece of wood rather than two tubes meeting.
        pub fork_socket: f64 = "forkSocket" "share" Rail::closed(0.0, 0.9) => [Expand] {
            wire: 19,
            check: input(Site::Surface, 7, "surface parameters"),
            applies: "a stem that never forks",
            dial: bounded("fork_socket", "how deeply a child branch is set into its parent at a \
                fork", [0.15, 0.3]),
        },
        /// Fraction of the parent's inscribed radius available for a socket.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_socket_containment"))]
        pub socket_containment: f64 = "socketContainment" "share"
            Rail::closed(0.0, 1.0) => [Expand] {
            wire: 20,
            check: value(Site::Surface, 0, "socketContainment"),
            applies: "`forkSocket` zero",
            dial: bounded("socket_containment", "the share of the parent's inscribed radius a \
                socket may use", [0.15, 0.3]),
        },
        /// How much wood thickens at a fork. Raising it leaves a more
        /// pronounced collar where a branch leaves its parent.
        pub fork_swell: f64 = "forkSwell" "multiple of radius"
            Rail::closed(1.0, 4.0) => [Plan, Expand] {
            wire: 21,
            check: input(Site::Surface, 8, "surface parameters"),
            applies: "a stem that never forks",
            note: "Seats leaves and sizes the leaf box where surface contact is on.",
            dial: bounded("fork_swell", "how much wood thickens at a fork", [0.5, 1.0]),
        },
    }
}
impl Default for SurfaceParams {
    fn default() -> Self {
        Self {
            radial_segments: 12,
            cambial_fluting: 0.0,
            spiral_grain: 0.0,
            flare_radius: 2.1,
            flare_falloff: 0.022,
            flare_depth: 0.004,
            fork_socket: 0.5,
            socket_containment: crate::ranges::default_socket_containment(),
            fork_swell: 1.35,
        }
    }
}
/// The height a surface is swept against: a tree with no height has no wood.
pub(crate) fn height(height: f64) -> Result<()> {
    if !height.is_finite() || height <= 0.0 {
        return Err(Error::InvalidInput("surface height"));
    }
    Ok(())
}
impl SurfaceParams {
    pub fn validate(&self) -> Result<()> {
        crate::catalogue::check(Self::CHECKS, self, Site::Surface)
    }

    /// Maximum ring sides used by grown-tree CPU sweeps for these parameters.
    pub fn grown_segments(&self) -> usize {
        fluting::grown_segments(self)
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}
impl Bounds {
    /// The box round this one and `other`.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub(crate) fn with(self, other: Self) -> Self {
        let (a, b) = (self, other);
        Self {
            min: Vec3::new(
                a.min.x.min(b.min.x),
                a.min.y.min(b.min.y),
                a.min.z.min(b.min.z),
            ),
            max: Vec3::new(
                a.max.x.max(b.max.x),
                a.max.y.max(b.max.y),
                a.max.z.max(b.max.z),
            ),
        }
    }
}
/// One chunk of the wood: at most `CHUNK_VERTICES` vertices, each buffer
/// reserved on its own at its exact size, and indices local to the chunk.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SurfaceChunk {
    pub positions: Vec<f32>,
    /// Two snorm16 a vertex: its unit normal folded onto the octahedron
    /// (`encode::unnormal`).
    pub normals: Vec<i16>,
    /// Two unorm16 a vertex: metres along the branch from the root over the
    /// mesh's `along`, and the angle around it over a turn
    /// (`encode::uncoord`). Bark is drawn along them; no geometry here reads
    /// them back.
    pub coords: Vec<u16>,
    /// Per-vertex quantized volumetric sky visibility (`0..=255`, `0` = deep
    /// sheltered interior, `255` = open sky). Empty when unpopulated (treated as `255`).
    pub sky_visibility: Vec<u8>,
    /// Two unorm8 a vertex: its share of mature bark and of young shoot
    /// (`BarkAges::codes`). Empty unless `Request::bark_ages` asked for them.
    pub ages: Vec<u8>,
    /// One unorm16 a vertex: the wood's radius there (`encode::girth`), which
    /// bark drawn along `coords` is scaled by. Asked for as `ages` is.
    pub girths: Vec<u16>,
    pub indices: Vec<u16>,
}
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SurfaceMesh {
    /// The runs in table order, each chunk filled until the next run does not
    /// fit; a run longer than a chunk is split across chunks.
    pub chunks: Vec<SurfaceChunk>,
    pub bounds: Option<Bounds>,
    /// The longest distance along the wood from the root, in metres: the
    /// range every chunk's first coord is quantised over.
    pub along: f64,
    pub runs: usize,
    pub run_table: Vec<WoodRun>,
    /// Triangles dropped because their float32 corners span no area, but for
    /// wood set down on the soil and wood under a tenth of a millimetre thick;
    /// each run's span in its chunk already leaves them all out.
    pub dropped: usize,
}
impl SurfaceMesh {
    /// Vertices over every chunk.
    pub fn vertices(&self) -> usize {
        self.chunks.iter().map(|c| c.positions.len() / 3).sum()
    }
    /// Triangles over every chunk.
    pub fn triangles(&self) -> usize {
        self.chunks.iter().map(|c| c.indices.len() / 3).sum()
    }
    /// The chunks laid end to end, indices made absolute and normals and
    /// coords decoded to floats: the flat buffers the chunks exist to avoid,
    /// for tests and evidence tooling only.
    #[doc(hidden)]
    pub fn flattened(&self) -> FlatWood {
        let mut flat = FlatWood::default();
        for chunk in &self.chunks {
            let base = (flat.positions.len() / 3) as u32;
            flat.indices
                .extend(chunk.indices.iter().map(|&i| base + u32::from(i)));
            flat.positions.extend(&chunk.positions);
            for &n in chunk.normals.as_chunks::<2>().0 {
                let n = encode::unnormal(n);
                flat.normals.extend([n.x as f32, n.y as f32, n.z as f32]);
            }
            for &c in chunk.coords.as_chunks::<2>().0 {
                flat.coords
                    .extend(encode::uncoord(c, self.along).map(|v| v as f32));
            }
            if !chunk.sky_visibility.is_empty() {
                flat.sky_visibility.extend(&chunk.sky_visibility);
            }
        }
        flat
    }
}
/// The wood as one buffer a field, indices absolute (`SurfaceMesh::flattened`).
#[doc(hidden)]
#[derive(Debug, Default, PartialEq)]
pub struct FlatWood {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub coords: Vec<f32>,
    pub sky_visibility: Vec<u8>,
    pub indices: Vec<u32>,
}
#[cfg(all(test, feature = "geometry"))]
mod ease_tests;
#[cfg(all(test, feature = "geometry"))]
mod fluting_dormancy_tests;
#[cfg(all(test, feature = "geometry"))]
mod fluting_tests;
#[cfg(all(test, feature = "geometry"))]
mod fork_tests;
#[cfg(all(test, feature = "geometry"))]
mod past_tests;
#[cfg(all(test, feature = "geometry"))]
mod section_tests;
#[cfg(all(test, feature = "geometry"))]
mod shoulder_tests;
#[cfg(all(test, feature = "geometry"))]
mod sides_tests;

#[cfg(test)]
mod tests {
    #[test]
    fn a_wood_the_machine_cannot_hold_is_refused_with_its_bytes() {
        let n = usize::MAX / 8;
        let refused = super::reserved::<f32>(n).unwrap_err();
        let needed = n as u64 * 4;
        assert_eq!(
            refused,
            crate::Error::Memory {
                store: "wood",
                needed
            }
        );
        let said = refused.to_string();
        assert_eq!(
            said,
            format!("the wood needs {needed} bytes and the machine did not give them")
        );
    }
}
