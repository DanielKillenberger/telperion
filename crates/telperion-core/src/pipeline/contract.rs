//! The data contracts the stages hand on, public as types: the parameter
//! groups a family is made of, and the artifacts a build returns. A function
//! that builds one is a stage and stays inside the pipeline; the crate's own
//! tests, and only they, reach the whole stage through the same path.

pub mod bias {
    pub use crate::pipeline::bias::{BiasParams, SupernaturalParams};
}

pub mod branching {
    #[cfg(test)]
    pub use crate::pipeline::branching::*;
    pub use crate::pipeline::branching::{LeafBase, SkeletonParams, MAX_LEAF_BASES};
}

pub mod field {
    #[cfg(all(test, feature = "geometry"))]
    pub use crate::pipeline::field::{bounds, read};
    pub use crate::pipeline::field::{florets_into, seat_bounds, seats, Frame, Grid, Occupancy};
}

pub mod foliage {
    #[cfg(test)]
    pub use crate::pipeline::foliage::*;
    pub use crate::pipeline::foliage::{
        blade, key, keyed, leaf_senescence, stalk_end, transform_point, withered, AnatomyGeometry,
        BloomParams, Bounds, CanopyParams, Crown, Element, ElementParams, FoliageUnit, Instances,
        Leaf, LeafShare, Level, Reference, Rosette, TwigPlacement, Wedge, MAX_FRONDS, MAX_LEAFLETS,
        WITHERED, WORDS,
    };
    #[cfg(feature = "geometry")]
    pub use crate::pipeline::foliage::{
        bloom_box, enlarged, pedicel_line, rachis_line, rachis_low, rachis_triangles, Clusters,
        Develops, OrganPlace, OrganYear, Section, Stage, Stages, Stretch, STAGE_SAMPLES,
    };
    pub mod margin {
        pub use crate::pipeline::foliage::margin::{
            clamp01, cuts, fract, margin, mesh_reach, mix, ray_frame, smoothstep, Outline,
        };
    }
    pub mod plan {
        #[cfg(test)]
        pub use crate::pipeline::foliage::plan::*;
        pub use crate::pipeline::foliage::plan::{Descriptor, Plan, Run};
    }
    #[cfg(feature = "geometry")]
    pub mod prepared {
        #[cfg(test)]
        pub use crate::pipeline::foliage::prepared::*;
        pub use crate::pipeline::foliage::prepared::{PreparedStations, StationSegment};
    }
}

#[cfg(all(test, feature = "geometry"))]
pub mod footprint {
    pub use crate::pipeline::footprint::*;
}

pub mod radius {
    pub use crate::pipeline::radius::RadiusParams;
}

#[cfg(feature = "geometry")]
pub mod steps {
    pub use crate::pipeline::steps::{
        blade_normals, crown_levels, cuts_steps, leaf_area, twig_levels, CrownLevel, CrownLevels,
        CrownPiece, CrownRequest, CrownWidths, Step, StepFoliage, StepWood, StepsRequest,
        TwigLevel, TwigStick, TwigWidths, Twigs, TWIG_LEVELS,
    };
}

pub mod surface {
    #[cfg(all(test, feature = "geometry"))]
    pub use crate::pipeline::surface::*;
    #[cfg(feature = "geometry")]
    pub use crate::pipeline::surface::{
        BarkAges, BarkEdge, Between, Budget, Bulk, CambialSite, CoarseWood, Curve, CurveCluster,
        CurvePoint, CurveRun, CutEnd, CutEnds, CutShape, Demand, FaceMaker, FaceMesh, FaceVertex,
        Fillet, Joints, LimbEnd, PackedPoint, Parted, PartedChunk, Parting, Saw, Stems,
        Tessellation, TrunkCollar, Viewer, CLUSTER, CLUSTER_WORDS, FACE_SPACING, LEVELS,
        MAX_TRUNK_COLLARS, POINT_WORDS, RIBBON, SCALES, SECTION_FLOATS, STROKE,
    };
    pub use crate::pipeline::surface::{
        Bounds, FlatWood, SurfaceChunk, SurfaceMesh, SurfaceParams, SurfaceRun, WoodExtent,
        WoodRun, CHUNK_VERTICES,
    };
    #[cfg(feature = "geometry")]
    pub mod prepared {
        pub use crate::pipeline::surface::prepared::Run;
    }
    /// How a chunk's normals are folded, for a consumer that reads them back.
    pub use crate::pipeline::surface::encode::unnormal;
}

pub mod twigs {
    pub use crate::pipeline::twigs::{TwigAnatomy, TwigParams};
}
