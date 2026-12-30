/*
 * Telperion Native C99 ABI (telperion-ffi)
 *
 * Right-handed Y-up metres coordinate system (matching telperion-core).
 * All functions are zero-panic across the FFI boundary (Rust catch_unwind),
 * return explicit TelperionStatus codes, and record thread-local error messages
 * retrievable via telperion_last_error().
 */
#ifndef TELPERION_FFI_H
#define TELPERION_FFI_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Compare with telperion_abi_version() before any other call: a library of another
 * version has other functions and other structs than this header. */
#define TELPERION_ABI_VERSION 2u
#define TELPERION_LIMB_NONE 0xFFFFFFFFu
#define TELPERION_CUT_MAX_PLANES 8u
#define TELPERION_TWIG_SLOTS 8u

/* Organ flags on TelperionFoliageInstance::organ_flag */
#define TELPERION_ORGAN_LEAF 0u
#define TELPERION_ORGAN_FLOWER 1u
#define TELPERION_ORGAN_WITHERED_BIT 2u

typedef enum TelperionStatus {
    TELPERION_OK = 0,
    TELPERION_ERR_NULL_PTR = 1,
    TELPERION_ERR_INVALID_ARG = 2,
    TELPERION_ERR_OUT_OF_RANGE = 3,
    TELPERION_ERR_MEMORY = 4,
    TELPERION_ERR_INTERNAL = 5
} TelperionStatus;

typedef enum TelperionCutRegionKind {
    TELPERION_CUT_HALF_SPACE = 0,
    TELPERION_CUT_ORIENTED_BOX = 1,
    TELPERION_CUT_PLANES = 2
} TelperionCutRegionKind;

/* A named tool (telperion_cut_tool). */
typedef enum TelperionCutToolKind {
    TELPERION_CUT_TOOL_CHAINSAW = 0,
    TELPERION_CUT_TOOL_HANDSAW = 1,
    TELPERION_CUT_TOOL_AXE = 2,
    TELPERION_CUT_TOOL_BREAK = 3 /* wind, snow or a fall: no blade at all */
} TelperionCutToolKind;

typedef enum TelperionFractureKind {
    TELPERION_FRACTURE_BRANCH_SEVER = 0,
    TELPERION_FRACTURE_TRUNK_FELL = 1
} TelperionFractureKind;

/* Opaque heap-allocated handles (free with matching _free destructor). */
typedef struct TelperionSession TelperionSession;
typedef struct TelperionMesh TelperionMesh;
typedef struct TelperionWindSolver TelperionWindSolver;
typedef struct TelperionBakedMaps TelperionBakedMaps;

typedef struct TelperionPresetInfo {
    uint32_t abi_id;
    const char* id;
    const char* name;
    const char* scientific_note;
} TelperionPresetInfo;

/* Convex cuboid obstacle in tree-local Y-up metres (attenuation < 0 or INFINITY = opaque). */
typedef struct TelperionObstacle {
    float center[3];
    float half_extents[3];
    float yaw_rad;
    float attenuation;
} TelperionObstacle;

/* Convex cut region applied to GrowthSession (half-space, oriented box, or explicit planes). */
typedef struct TelperionCutRegion {
    uint32_t kind;                                      /* TelperionCutRegionKind */
    float origin[3];                                    /* Plane point (half-space) or center (oriented box), Y-up m */
    float normal[3];                                    /* Outward plane normal (half-space) or box axis U */
    float half_extents[3];                              /* Oriented box half-extents (along U, across V, across W) */
    uint32_t plane_count;                               /* Active half-space count for TELPERION_CUT_PLANES (1..=8) */
    float plane_points[TELPERION_CUT_MAX_PLANES][3];    /* World Y-up m point on each bounding plane */
    float plane_normals[TELPERION_CUT_MAX_PLANES][3];   /* Outward normal for each bounding plane */
} TelperionCutRegion;

/* The shape a tool leaves on wood, in metres unless it says otherwise. A number at zero
 * leaves no mark, so all zeros are a knife's cut. Fill it with telperion_cut_tool and
 * change what you like. */
typedef struct TelperionCutTool {
    double stroke;          /* depth of a saw's strokes, ... */
    double stroke_spacing;  /* how far apart they lie ... */
    double stroke_radius;   /* and the radius they bend along */
    double step;            /* step where the cut from the other side met the first */
    double hinge;           /* height of the fibres that tore between the two */
    double chip;            /* breadth of a chip an axe took ... */
    double chip_lean;       /* and the slope of its floor */
    double roof;            /* slope of the two sides an axe works down from the middle */
    double splinter;        /* length of a break's splinters, in radii of the limb ... */
    double splinter_width;  /* and the width of the narrowest */
    double torn_bark;       /* how far the bark is torn back from the edge */
} TelperionCutTool;

/* A cut that takes twigs and leaves alone severs no axis and removes no segment: its carbon tells it. */
typedef struct TelperionCutOutcome {
    uint32_t severed;
    uint32_t removed_segments;
    double removed_carbon;
    double removed_reserve;
} TelperionCutOutcome;

/* The crown as it stands in summer, in tree-local Y-up metres. */
typedef struct TelperionCrownSummary {
    double center[3];
    double radius;                 /* Of the round crown fitted to the leaves: single shoots reach further */
    double half_height;
    double leaf_area;
    double extinction_k;
} TelperionCrownSummary;

/* Continuous within-year phenology state for zero-rebuild GPU seasonal animation. */
typedef struct TelperionSeasonState {
    float leaf_phase[4];      /* [autumn_clock, 1 - leaf_scale, anthocyanin, persistent_share] */
    float leaf_scale;         /* [0.18, 1.0] spring budburst expansion scale */
    float leaf_keep;          /* [0.0, 1.0] retained leaf share (evergreens stay high) */
    float season_now;         /* [0, 1) annual clock phase */
    float bloom_opens;        /* [0, 1] flowering window open */
    float bloom_lasts;        /* [0, 1] flowering window duration (0 = no flowers) */
    float bloom_stagger;      /* [0, 1] floret opening stagger */
    float flower_presence;    /* max floret visibility envelope at season_now in [0, 1] */
} TelperionSeasonState;

/* Linear reflectance material palette extracted from the tree's parameter family. */
typedef struct TelperionMaterialInfo {
    float bark_rgb[3];
    float leaf_rgb[3];
    float autumn_rgb[3];
    float petal_rgb[3];
    float autumn_progress;
} TelperionMaterialInfo;

/* Continuous Path B procedural PBR material parameters extracted from MaterialParams. */
typedef struct TelperionProceduralPbrInfo {
    /* Continuous procedural bark PBR parameters (zero species switches). */
    float bark_fissure_depth;      /* [0, 1] effective furrow relief depth */
    float bark_furrow_freq;        /* integer circumferential ridge count (0 disables furrows) */
    float bark_plate_aspect;       /* axial plate elongation ratio */
    float bark_lenticel_strength;  /* [0, 1] horizontal lenticel dash intensity */
    float bark_lenticel_density;   /* horizontal lenticel rows per metre */
    float bark_lenticel_tint;      /* [-1, 1] signed lenticel contrast (-1 dark, +1 pale) */
    float bark_roughness_min;      /* [0, 1] minimum micro-roughness (ridges/young bark) */
    float bark_roughness_max;      /* [0, 1] maximum micro-roughness (matte fissures) */
    float bark_crevice_darken;     /* [0, 1] furrow crevice darkening & AO depth */
    float bark_crest_lighten;      /* [0, 1] ridge crest highlight intensity */
    float bark_moss_strength;      /* [0, 1] /material/barkMoss: 0 none, 0.5 a light green foot (default), 1 a thick cover.
                                    * Before 1.0: the larger of the orientation and lichen strengths. */
    float bark_grain_strength;     /* [0, 1] fine fibrous cork micro-grain relief */

    /* Continuous procedural foliage PBR parameters (zero species switches). */
    float leaf_vein_scale;         /* secondary vein pairs per blade in [0, 32] (0 disables veins) */
    float leaf_vein_contrast;      /* [0, 1] vein normal & albedo contrast */
    float leaf_transmission;       /* [0, 1] backlit subsurface scattering intensity */
    float leaf_transmission_rgb[3];/* linear subsurface transmission tint */
    float leaf_roughness;          /* [0, 1] base cuticle roughness */
    float leaf_hue_var;            /* per-instance hue variation amplitude */
    float leaf_value_var;          /* per-instance brightness variation amplitude */
} TelperionProceduralPbrInfo;

/* Borrowed view of flattened wood mesh buffers (valid until telperion_mesh_free). */
typedef struct TelperionWoodView {
    uint32_t vertex_count;
    uint32_t index_count;
    const float* positions;        /* 3 floats / vertex (x, y, z, Y-up m) */
    const float* normals;          /* 3 floats / vertex (unit normal) */
    const float* tangents;         /* 4 floats / vertex (tx, ty, tz, sign) */
    const float* uvs;              /* 2 floats / vertex (along_m, angle_turn), from where the seed starts the bark */
    const float* colors;           /* 4 floats / vertex (linear RGBA) */
    const uint32_t* limb_ids;      /* 1 uint32 / vertex (WindSolver limb index) */
    const float* bark_maturation;  /* 1 float / vertex in [0, 1] (1=mature base, 0=shoot) */
    const uint32_t* indices;       /* 3 uint32 / triangle */
    float bounds_min[3];
    float bounds_max[3];
} TelperionWoodView;

/* Borrowed view of a 3D leaf or flower element mesh (valid until telperion_mesh_free). */
typedef struct TelperionElementView {
    uint32_t vertex_count;
    uint32_t index_count;
    const float* positions;        /* 3 floats / vertex */
    const float* normals;          /* 3 floats / vertex */
    const float* uvs;              /* 2 floats / vertex */
    const uint32_t* indices;       /* 3 uint32 / triangle */
} TelperionElementView;

/* One nested LOD level of a foliage or flower element (finest-first, LOD0 = finest). */
typedef struct TelperionElementLod {
    uint32_t index_offset;
    uint32_t index_count;
    float deviation_m;
} TelperionElementLod;

/* Borrowed multi-LOD index table referencing the element's shared vertex arrays. */
typedef struct TelperionElementLodView {
    uint32_t level_count;
    const TelperionElementLod* levels;
    uint32_t total_index_count;
    const uint32_t* indices;
} TelperionElementLodView;

/* One 3D leaf or flower instance (column-major 4x4 matrix in tree-local Y-up m). */
typedef struct TelperionFoliageInstance {
    float transform[16];
    uint32_t limb_id;
    uint32_t organ_flag;           /* TELPERION_ORGAN_LEAF | FLOWER | WITHERED_BIT */
    float color[4];                /* Linear RGBA */
} TelperionFoliageInstance;

typedef struct TelperionFoliageView {
    uint32_t total_count;
    uint32_t leaf_count;
    uint32_t organ_count;
    const TelperionFoliageInstance* instances;
} TelperionFoliageView;

/* One collision capsule along a wood run, mapped to its WindSolver limb_id. */
typedef struct TelperionCapsule {
    float a[3];
    float b[3];
    float radius;
    uint32_t run_id;
    uint32_t limb_id;
    uint32_t parent_capsule;       /* TELPERION_LIMB_NONE for root capsule */
    uint32_t order;
} TelperionCapsule;

typedef struct TelperionColliderView {
    uint32_t count;
    const TelperionCapsule* capsules;
} TelperionColliderView;

/* Additive per-vertex wood attributes (radii in metres + volumetric 3D sky_visibility). */
typedef struct TelperionWoodAttributesView {
    uint32_t vertex_count;
    const float* radii;            /* 1 float / vertex (wood radius in metres) */
    const float* sky_visibility;   /* 1 float / vertex in [0, 1] (volumetric 3D sky visibility) */
    uint32_t has_volumetric_sky;   /* 1 if real volumetric sky_visibility was computed, 0 if uniform 1.0 */
} TelperionWoodAttributesView;

/* Additive per-instance foliage attributes (volumetric 3D sky_visibility). */
typedef struct TelperionFoliageAttributesView {
    uint32_t total_count;
    const float* sky_visibility;   /* 1 float / instance in [0, 1] (volumetric 3D sky visibility) */
    uint32_t has_volumetric_sky;   /* 1 if real volumetric sky_visibility was computed, 0 if uniform 1.0 */
} TelperionFoliageAttributesView;

/* Borrowed view of runtime-synthesized Path B linear RGBA8 atlas pair (valid until telperion_baked_maps_free). */
typedef struct TelperionBakedMapsView {
    uint32_t edge;                 /* Width & height of mip 0 in texels (power of two, e.g. 1024) */
    uint32_t mip_count;            /* Number of packed power-of-two mip levels (1 or log2(edge)+1) */
    uint64_t param_hash;           /* Deterministic 64-bit hash of continuous material/anatomy inputs */
    uint32_t total_bytes;          /* Byte length of atlas_a (and atlas_b) across all mip levels */
    const uint8_t* atlas_a;        /* Linear RGBA8 mip chain: bark=(nx,ny,height,cavity), leaf=(nx,ny,relief,depth) */
    const uint8_t* atlas_b;        /* Linear RGBA8 mip chain: bark=(rough,lichen,detail_z,detail_w), leaf=(grain,mottle,sdf_margin,var8x) */
} TelperionBakedMapsView;

/* Full continuous Path B material parameters + cache hashes for WebGPU <-> UE5 visual parity.
 * /material/barkFibre is not here: telperion_mesh_bark_rows gives it, in the last number of the last row. */
typedef struct TelperionUnifiedMaterialParams {
    uint64_t bark_param_hash;
    uint64_t leaf_param_hash;
    /* Bark relief, displacement & roughness */
    float ridge_scale;
    float plate_scale;
    float furrow_strength;
    float mature_furrow_strength;
    float mature_radius;
    float mature_span;
    float upper_bark_height;
    float upper_bark_span;
    float depth_strength;
    float directional_occlusion;
    float cavity_strength;
    float bark_roughness;
    float roughness_detail;
    float bark_grain_scale;
    float bark_grain_strength;
    float bark_mottle_scale;
    float bark_mottle_strength;
    float bark_sky_occlusion;
    float bark_reflectance;
    /* Smooth / papery / lichen / colour detail */
    float lenticel_strength;
    float lenticel_length;
    float lenticel_density;
    float lenticel_tint;
    float peel_curl;
    float lichen_rgb[3];
    float lichen_strength;
    float fissure_rgb[3];
    float fissure_strength;
    float crest_rgb[3];
    float crest_strength;
    float weathering_rgb[3];
    float weathering_strength;
    float orientation_rgb[3];
    float orientation_strength;
    /* Foliage & flower optical PBR parameters */
    float leaf_front_rgb[3];
    float leaf_back_rgb[3];
    float leaf_dead_rgb[3];
    float leaf_dead_progress;
    float leaf_transmission_rgb[3];
    float leaf_transmission_strength;
    float leaf_diffuse_transmission;
    float leaf_thickness;
    float leaf_cuticle_gloss;
    float leaf_sheen;
    float leaf_reflectance;
    float leaf_margin_rgb[3];
    float leaf_margin_width;
    float leaf_mottle_strength;
    float leaf_interior_darkening;
    float leaf_crown_shade;
    float leaf_hue_low;
    float leaf_hue_high;
    float leaf_brightness_low;
    float leaf_brightness_high;
    float petal_rgb[3];
} TelperionUnifiedMaterialParams;

/* Read-only geometry of one simulated limb in WindSolver. */
typedef struct TelperionLimbInfo {
    uint32_t limb_id;
    uint32_t parent;               /* TELPERION_LIMB_NONE at root */
    uint32_t order;
    uint32_t is_trunk;             /* 1 if trunk, 0 if branch */
    float pivot[3];
    float dir[3];
    float length;
    float radius;
} TelperionLimbInfo;

/* 80-byte per-limb deformed pose matching telperion_core::wind::LimbPose. */
typedef struct TelperionLimbPose {
    float base_rest[4];            /* Rest collar pivot (xyz) and 1/length (w) */
    float base_world[4];           /* Deformed collar pivot (xyz) and gust strength (w) */
    float base_quat[4];            /* Ancestor rotation quaternion (x, y, z, w) */
    float dir[4];                  /* Unit rest axis (xyz) and signed flex weight (w) */
    float bend[4];                 /* Bend rotvec in radians (xyz), prop pin blend height in metres (w, 0 off) */
} TelperionLimbPose;

/*
 * 32-byte per-limb twig state beside TelperionLimbPose (telperion_core::wind::TwigPose):
 * the wood too fine to be a limb bends from its foot on the limb's core as a cantilever,
 * an arc over the inner half of the limb's reach and straight beyond.
 */
typedef struct TelperionTwigPose {
    float whip[3];                 /* Lag rotvec behind the limb in radians, rest-limb space */
    float core;                    /* Radius of the limb's own wood about its chord (m): no flex within */
    float reach;                   /* How far past the core the limb's twigs reach (m) */
    float root;                    /* How far along the chord its root wood stands (m): none of it flexes; 0 without roots */
    float reserved[2];
} TelperionTwigPose;

/* 48-byte contact impulse ringing in the twigs (telperion_core::wind::TwigImpulseSlot); a free slot is all zero. */
typedef struct TelperionTwigImpulseSlot {
    float start[4];                /* Start of the stroke's axis (xyz, tree-local m) and its radius (w) */
    float span[4];                 /* Axis from start to end (xyz) and 1 / its squared length (w, 0 for a sphere) */
    float flex[4];                 /* Deflection the stroke turns a twig's lever by (xyz, radians) */
} TelperionTwigImpulseSlot;

/* Rigid-body tree motion for tilting, felling, and ground-impact whip (R1). */
typedef struct TelperionBodyMotion {
    float world_to_local_quat[4];  /* Unit quaternion (x, y, z, w); default [0,0,0,1] */
    float linear_accel_local[3];   /* Tree root linear acceleration in local space (m/s^2) */
    float angular_vel_local[3];    /* Body angular velocity in local space (rad/s) */
    float angular_accel_local[3];  /* Body angular acceleration in local space (rad/s^2) */
} TelperionBodyMotion;

/* Spherical external contact pushing limbs in tree-local space (R2). */
typedef struct TelperionContact {
    float center[3];
    float radius;
    float push[3];
} TelperionContact;

/* Terrain or solid surface plane in tree-local Y-up metres (R2). */
typedef struct TelperionGroundPlane {
    float point[3];
    float normal[3];
    float stiffness;               /* > 0 (default 1.0) */
    float friction;                /* >= 0 (default 0.35) */
} TelperionGroundPlane;

typedef struct TelperionStrikeResult {
    uint32_t limb_id;
    float cut_depth;               /* Normalized [0, 1] */
    float stiffness_factor;        /* Remaining EI / EI_0 in [0.08, 1.0] */
    uint32_t fractured;            /* 1 if this strike caused fracture, 0 otherwise */
} TelperionStrikeResult;

typedef struct TelperionLimbDamage {
    uint32_t limb_id;
    float cut_depth;
    float cut_chord_s;
    float stiffness_factor;
    uint32_t severed;              /* 1 if severed, 0 if intact */
    float notch_dir[3];            /* Unit strike direction in tree-local space */
} TelperionLimbDamage;

typedef struct TelperionFractureEvent {
    uint32_t kind;                 /* TelperionFractureKind */
    uint32_t limb_id;
    float chord_s;
    float cut_point[3];
    float cut_normal[3];
    float cut_radius;
    float impulse_dir[3];
    uint32_t severed_limbs_offset; /* Start index into caller's severed_limbs buffer */
    uint32_t severed_limbs_count;  /* Number of limb IDs in severed_limbs buffer */
    TelperionCutRegion cut_region; /* Ready to pass straight to telperion_session_add_cut */
} TelperionFractureEvent;

/* ---- ABI & diagnostics ---- */
uint32_t telperion_abi_version(void);
const char* telperion_last_error(void);

/* ---- Families: a tree's parameters, by name ---- */
/*
 * A family is every parameter of a tree, and here it is text: the JSON object that the
 * Studio, npm and the Library use. docs/parameters.md lists the parameters by path. A
 * family that is passed in is that object: { "age": 40, "skeleton": { "seed": 7, ... }, ... }.
 * A parameter it leaves out has the "ordinary" preset's value, so a tree somebody saved
 * goes through telperion_family_open first, which knows what older trees left out.
 *
 * An unknown parameter, a value out of range or an empty family is refused with
 * TELPERION_ERR_INVALID_ARG, and telperion_last_error() names it. A refusal writes none
 * of the outputs.
 *
 * A family that is handed out is whole and bare. Free it with telperion_text_free.
 */
uint32_t telperion_preset_count(void);
TelperionStatus telperion_preset_info(uint32_t index, TelperionPresetInfo* out_info);
TelperionStatus telperion_preset_family(const char* preset_id, char** out_family);
/*
 * Opens a saved tree, as npm's `open` does: its family with today's parameters, its seed and
 * its age. Each output may be NULL. `document` is one of:
 *   - a bare family object
 *   - a Studio, tune or MCP export, or a Library submission, with the family
 *     object under "family"
 *   - a Library entry (GET /api/trees/:id), with the family object under "family_json"
 * A tree saved with 0.6.0 or later opens, and so do the Library's older ones. Refused by name:
 * a document that is not a whole tree, a newer one, an age that is not in whole years, and a
 * "seed" or "age" beside the family that differs from its own.
 */
TelperionStatus telperion_family_open(
    const char* document,
    char** out_family,
    uint32_t* out_seed,
    uint32_t* out_age
);
/*
 * `family` with some parameters changed, all of them at once. `rows` is a JSON object of
 * paths and values: { "/canopy/scatter": 40, "/bloom/florets": 3 }. A switch is true or
 * false, or 1 or 0. null leaves an optional parameter unset.
 */
TelperionStatus telperion_family_change(const char* family, const char* rows, char** out_family);
/*
 * The family `t` of the way from family_a to family_b, t in [0, 1], at family_a's seed.
 * Its age is theirs blended, to the nearest year.
 */
TelperionStatus telperion_family_blend(
    const char* family_a,
    const char* family_b,
    double t,
    char** out_family
);
void telperion_text_free(char* text);

/* ---- GrowthSession lifecycle ---- */
/*
 * A tree of no years yet, from a family or from a preset's name. `seed` and `max_age` stand
 * in for the family's own; max_age is the greatest age in years it can reach, at least 1.
 */
TelperionStatus telperion_session_create(
    const char* family,
    uint32_t seed,
    uint32_t max_age,
    TelperionSession** out_session
);
TelperionStatus telperion_session_create_preset(
    const char* preset_id,
    uint32_t seed,
    uint32_t max_age,
    TelperionSession** out_session
);
void telperion_session_free(TelperionSession* session);
TelperionStatus telperion_session_step_year(
    TelperionSession* session,
    uint32_t years,
    uint32_t* out_committed_age
);
uint32_t telperion_session_age(const TelperionSession* session);
TelperionStatus telperion_session_set_obstacles(
    TelperionSession* session,
    const TelperionObstacle* obstacles,
    uint32_t count
);
TelperionStatus telperion_session_add_cut(
    TelperionSession* session,
    const TelperionCutRegion* cut,
    TelperionCutOutcome* out_outcome
);
TelperionStatus telperion_cut_tool(uint32_t kind, TelperionCutTool* out_tool);
/* telperion_session_add_cut with a tool; NULL is a chainsaw. The tool changes how the cut
 * looks and nothing the tree does after. */
TelperionStatus telperion_session_cut(
    TelperionSession* session,
    const TelperionCutRegion* cut,
    const TelperionCutTool* tool,
    TelperionCutOutcome* out_outcome
);
TelperionStatus telperion_session_crown_summary(
    const TelperionSession* session,
    TelperionCrownSummary* out_summary
);
/* The tree as it stands at `season_age`, or at the session's own age for zero.
 * A year's shoots grow when its buds open: until then, through autumn and
 * winter, the tree of the summer before stands. A session that has grown past
 * that tree refuses the age; the seasonal mesh takes any time of its year. */
TelperionStatus telperion_session_build_mesh(
    const TelperionSession* session,
    double season_age,
    float min_wood_radius,
    float foliage_prefix,
    uint32_t wood_radial_cap,
    TelperionMesh** out_mesh
);
TelperionStatus telperion_session_season_state(
    const TelperionSession* session,
    double season_age,
    TelperionSeasonState* out_state
);
TelperionStatus telperion_session_build_seasonal_mesh(
    const TelperionSession* session,
    double season_age,
    float min_wood_radius,
    float foliage_prefix,
    uint32_t wood_radial_cap,
    TelperionMesh** out_mesh
);

/* Seasonal mesh sidecars borrowed for the mesh lifetime. Non-seasonal
 * builds return zero counts and null pointers. */
typedef struct TelperionFoliageGrowthView {
    uint32_t leaf_count;
    const uint64_t* keys;
    const float* bud_origins; /* xyz metres per leaf, in foliage view order */
    const uint8_t* is_new_flush;
    const float* emergence_order;
} TelperionFoliageGrowthView;

typedef struct TelperionWoodGrowthView {
    uint32_t vertex_count;
    const float* collapse_deltas; /* xyz metres per vertex in the matching view */
} TelperionWoodGrowthView;

TelperionStatus telperion_mesh_foliage_growth(const TelperionMesh* mesh, TelperionFoliageGrowthView* out_view);
TelperionStatus telperion_mesh_wood_growth(const TelperionMesh* mesh, TelperionWoodGrowthView* out_view);

/* ---- Mesh, foliage & collider buffer views ---- */
void telperion_mesh_free(TelperionMesh* mesh);
TelperionStatus telperion_mesh_wood(const TelperionMesh* mesh, TelperionWoodView* out_wood);
/*
 * Cuts a mesh that is drawn already: nothing grows and nothing left standing moves.
 * *out_standing keeps what stays, *out_piece gets what falls, both meshes of their own with
 * the limb ids of the old one, to be freed like it. Both are NULL where the cut meets no
 * wood. `session` is the one the mesh was built from, at the same year; it is only read.
 * Cut it too (telperion_session_cut), after this, for the years to come. Both arguments
 * may be read by other threads meanwhile. `tool` NULL is a chainsaw. A standing mesh can be
 * cut again, a piece cannot. A solver made of either half swings only the limbs it has.
 */
TelperionStatus telperion_mesh_cut(
    const TelperionMesh* mesh,
    const TelperionSession* session,
    const TelperionCutRegion* cut,
    const TelperionCutTool* tool,
    TelperionMesh** out_standing,
    TelperionMesh** out_piece
);
/*
 * Parts what one cut took off into the stems nothing joins any more: a plane through a tree lets
 * go of every limb beside the trunk that it goes through. Limbs whose wood touches at the cut are
 * one stem. Each of `least_kg` or more is a mesh of its own, the heaviest first and always one; 0
 * parts all. Lighter ones share a last mesh, and *out_loose gets how many it holds, 0 where there
 * is none. Each of those is a limb by itself and touches no other: `telperion_wind_create` makes of
 * that mesh a solver that lets them fall as it steps, each onto the ground plane of its own place in
 * the row, and `telperion_wind_lies` says when all lie. *out_count gets the number of meshes. Where
 * `out_stems` has room for that many it gets them, to be freed like any other, and else none: ask
 * with NULL first. `piece` stays as it is. A stem behaves as a piece does, but is not parted again.
 * One with a thin foot has capsules down to thinner wood than the piece, so that it can lie on them:
 * part a piece of one stem too before it falls.
 */
TelperionStatus telperion_mesh_stems(
    const TelperionMesh* piece,
    double least_kg,
    TelperionMesh** out_stems,
    uint32_t capacity,
    uint32_t* out_count,
    uint32_t* out_loose
);
/* The cut wood a mesh shows, borrowed for its lifetime. `places` has four floats a vertex:
 * where its face's row starts in `table`, the share of the way from the limb's middle to its
 * edge, which of two cuts it belongs to, and 1 on a stump or -1 on the end of a piece.
 * `table` is what the material reads of all faces, four floats to a texel. */
typedef struct TelperionCutFacesView {
    uint32_t vertex_count;
    uint32_t index_count;
    const float* positions;      /* xyz metres */
    const float* normals;
    const float* sky_visibility; /* one a vertex */
    const float* places;
    const float* colors;         /* linear rgba of the bark at the face's edge */
    const uint32_t* limb_ids;
    const uint32_t* indices;
    uint32_t table_count;
    const float* table;
} TelperionCutFacesView;
/* The faces that go with a level of the wood: 0 with telperion_mesh_wood, k with
 * telperion_mesh_wood_level k - 1. Also those of cuts made in earlier years. All counts are
 * 0 on a tree never cut. */
TelperionStatus telperion_mesh_cut_faces(
    const TelperionMesh* mesh,
    uint32_t level,
    TelperionCutFacesView* out_faces
);
/* Green wood, its roots with it, and without its leaves. */
typedef struct TelperionMeshMass {
    double volume_m3;
    double mass_kg;
    double center[3]; /* metres, in the mesh's own space */
} TelperionMeshMass;
TelperionStatus telperion_mesh_mass(const TelperionMesh* mesh, TelperionMeshMass* out_mass);
/* Four floats per shared template vertex, borrowed for the mesh lifetime. */
const float* telperion_mesh_leaf_frames(const TelperionMesh* mesh);
/* Four floats per shared template vertex (petiole pivot xyz in m, along-spray fraction), borrowed for the mesh lifetime. */
const float* telperion_mesh_leaf_pivots(const TelperionMesh* mesh);
TelperionStatus telperion_mesh_leaf_element(const TelperionMesh* mesh, TelperionElementView* out_elem);
TelperionStatus telperion_mesh_leaf_element_lods(const TelperionMesh* mesh, TelperionElementLodView* out_lods);
TelperionStatus telperion_mesh_organ_element(const TelperionMesh* mesh, TelperionElementView* out_elem);
TelperionStatus telperion_mesh_organ_element_lods(const TelperionMesh* mesh, TelperionElementLodView* out_lods);
/* Six floats a vertex of the organ element on a flower whose petals are a cone's scales, else null:
 * a scale's foot, and the turn about it that shuts the scale (axis times radians). Borrowed like the element. */
const float* telperion_mesh_organ_hinges(const TelperionMesh* mesh);
/* Borrowed per-organ opening draws in [0, 1) (-1.0 for rachis, up to 2 in the axil of a frond that flowers all year) for seasonal meshes; count is 0 on single-phase builds. */
TelperionStatus telperion_mesh_organ_opening_draws(
    const TelperionMesh* mesh,
    const float** out_draws,
    uint32_t* out_count
);
typedef struct TelperionFruit TelperionFruit;
/* What a flowering tree's flowers and fruit are drawn from through the year (docs/unreal-plugin.md),
 * on its own: it outlives the mesh, and a worker may lay it while the tree is cut or freed.
 * telperion_mesh_fruit gives null without flowers and on a single-phase build; free it
 * with telperion_fruit_free. Times are in years. On a tree that bears no fruit organ_count is 0,
 * for its flowers stay where they were built. A flower's or rachis's year, in the order of the
 * organs of telperion_mesh_foliage:
 *   opening   where in the spread of openings it opens (-1 on a rachis)
 *   along     where on its rachis its stalk leaves it, 0 to 1
 *   axis      the organ that is its rachis, UINT32_MAX without one
 *   sets      the size its fruit comes to, as a share of its flower's
 *   comes, gone  while anything stands on its stalk, since the tree began to flower
 *   age       how old its fruit is when the tree begins to flower
 *   table     the table that fruit is read in; 0 is one gone within its year
 *   before_years, before_table  how much older the fruit before it is, and its table
 *             (-1 without one): it hangs until this one's flower opens */
typedef struct TelperionOrganYear {
    float opening;
    float along;
    uint32_t axis;
    float sets;
    float comes;
    float gone;
    float age;
    int32_t table;
    float before_years;
    int32_t before_table;
} TelperionOrganYear;
/* `stages`: table_count tables of `stretches` rows of `samples` pairs of float4: petals,
 * fruit, ripeness, standing scales; how far those are open, the age the row begins at, how
 * long it lasts, 0. Between two samples it is linear. `scales_kept` is how far the inner
 * petals are scales of the fruit, `load` what a fruit of size one weighs,
 * `spread` how far apart the first and the last flower open, `lasts` how long all of them
 * flower: a flower's age is out_aged[0] less its opening times the spread, as a share of a year. */
typedef struct TelperionFruitView {
    uint32_t organ_count;
    const TelperionOrganYear* organs;
    const float* stages;
    uint32_t table_count;
    uint32_t stretches;
    uint32_t samples;
    float scales_kept;
    float load;
    float spread;
    float lasts;
    float skin_rgb[3];
    float skin_roughness;
} TelperionFruitView;
/* Where an organ stands on a day, in tree space (metres, Y up): the way its stalk runs, how
 * much of it has emerged, and its foot, which on a rachis is told from the point `along` it
 * as it is drawn. A rachis's own foot is its seat and its axis the way it sets out. */
typedef struct TelperionOrganPlace {
    float foot[3];
    float axis[3];
    float share;
} TelperionOrganPlace;
TelperionStatus telperion_mesh_fruit(const TelperionMesh* mesh, TelperionFruit** out_fruit);
void telperion_fruit_free(TelperionFruit* fruit);
/* Borrowed for the lifetime of `fruit`. */
TelperionStatus telperion_fruit_view(const TelperionFruit* fruit, TelperionFruitView* out_view);
/* out_aged[0]: the years since such a tree last began to flower, at season_now of the
 * calendar year. out_aged[1]: the same for this tree, under nothing between its buds'
 * opening and its flowers'; a fruit's age is that plus its organ's own. */
TelperionStatus telperion_fruit_age(const TelperionFruit* fruit, double season_now, float out_aged[2]);
/* Lays every organ as it stands at season_now into out_places, which holds `capacity`, the
 * organ_count. Any thread may ask. */
TelperionStatus telperion_fruit_places(
    const TelperionFruit* fruit,
    double season_now,
    TelperionOrganPlace* out_places,
    uint32_t capacity
);
/* What a renderer lays the flowers' stalks from (docs/unreal-plugin.md): lengths in
 * metres, a droop in [-1, 1] (above 0 hangs, below 0 stands) and the linear colours of the
 * stalk and of the cup it ends in under the flower. `forked` is 1 where stalks bear smaller
 * ones, else 0: a stalk then stands before its own flower opens and after it has faded. */
typedef struct TelperionStalkParams {
    float rachis_m;
    float droop;
    float radius_m;
    float pedicel_m;
    float stalk_rgb[3];
    float cup_rgb[3];
    float forked;
} TelperionStalkParams;
/* Per organ, in foliage view order: where its inflorescence is seated on the wood (xyz in
 * metres), the emerged share of its stalks, and the limb that carries the seat. */
typedef struct TelperionOrganSeatView {
    uint32_t organ_count;
    const float* seats; /* four floats per organ */
    const uint32_t* limb_ids;
} TelperionOrganSeatView;
TelperionStatus telperion_mesh_stalk_params(const TelperionMesh* mesh, TelperionStalkParams* out_params);
TelperionStatus telperion_mesh_organ_seats(const TelperionMesh* mesh, TelperionOrganSeatView* out_seats);
/* Borrowed per leaf, in foliage view order: the colouring clock (leaf_phase[0]) at which it falls,
 * infinity for a leaf that stays on through the winter. */
TelperionStatus telperion_mesh_leaf_fall_clocks(
    const TelperionMesh* mesh,
    const float** out_clocks,
    uint32_t* out_count
);
TelperionStatus telperion_mesh_foliage(const TelperionMesh* mesh, TelperionFoliageView* out_foliage);
TelperionStatus telperion_mesh_colliders(const TelperionMesh* mesh, TelperionColliderView* out_colliders);
TelperionStatus telperion_mesh_material(const TelperionMesh* mesh, TelperionMaterialInfo* out_material);
TelperionStatus telperion_mesh_procedural_pbr(
    const TelperionMesh* mesh,
    TelperionProceduralPbrInfo* out_pbr
);
TelperionStatus telperion_mesh_wood_attributes(
    const TelperionMesh* mesh,
    TelperionWoodAttributesView* out_attrs
);
/* A coarser level of the wood, borrowed for the mesh lifetime. It holds the twig under
 * every leaf, with fewer sides and rings, and none of the bark's relief. It stands within error_m metres of the wood
 * it is cut from, so show it from the distance where that is too small to see. */
typedef struct TelperionWoodLevel {
    TelperionWoodView wood;
    TelperionWoodAttributesView attributes;
    TelperionWoodGrowthView growth; /* no vertices on a mesh built without its season */
    float error_m;
} TelperionWoodLevel;
uint32_t telperion_mesh_wood_level_count(const TelperionMesh* mesh);
/* Level `index`, finest first. */
TelperionStatus telperion_mesh_wood_level(
    const TelperionMesh* mesh,
    uint32_t index,
    TelperionWoodLevel* out_level
);
/* Per-vertex dual-chart parent collar contact [parent_along, parent_angle_rad, parent_radius, parent_share]. */
TelperionStatus telperion_mesh_wood_contacts(
    const TelperionMesh* mesh,
    const float** out_ptr,
    uint32_t* out_vertex_count
);
/* Per vertex of telperion_mesh_wood, the share [0, 1] of the bark's relief that stands in the
 * positions: trace only the rest. The coarser levels carry none. */
TelperionStatus telperion_mesh_wood_relief_shares(
    const TelperionMesh* mesh,
    const float** out_ptr,
    uint32_t* out_vertex_count
);
TelperionStatus telperion_mesh_foliage_attributes(
    const TelperionMesh* mesh,
    TelperionFoliageAttributesView* out_attrs
);
/* Autumn clock, flush, anthocyanin propensity and persistent fraction, all in [0,1]. */
TelperionStatus telperion_mesh_leaf_phase(const TelperionMesh* mesh, float out[4]);
/* Two floats per material, blade expansion then pigment variation. */
TelperionStatus telperion_mesh_blade_variation(const TelperionMesh* mesh, float out[2]);
/* Per-blade pose inputs: normalized canopy scatter, petiole slenderness, reserved, reserved. */
TelperionStatus telperion_mesh_leaf_pose_params(const TelperionMesh* mesh, float out[4]);
TelperionStatus telperion_mesh_leaf_back_pubescence(const TelperionMesh* mesh, float* out);
/** Four linear vectors: fresh RGB/curl, early RGB/bark shedding, late RGB/specimen phase,
 * cell size (m)/plate stretch/edge lift/ridge scale (m). Bark sheds where bark shedding,
 * out[1][3], is above 0. The plate stretch, out[3][1], is set on every bark, since it
 * spaces the furrows; all others are zero when dormant. */
TelperionStatus telperion_mesh_exfoliation(const TelperionMesh* mesh, float out[4][4]);
/** Inner-periderm linear reflectance RGB and exposure in [0,1]. All zero when dormant. */
TelperionStatus telperion_mesh_inner_bark(const TelperionMesh* mesh, float out[4]);
/** The bark's twenty rows, linear and in metres, in the order `tree_bark` takes them: the first
 * five of its matrices, of which telperion_mesh_exfoliation gives the sixth. By name:
 * bark, relief, structure, mottle; fissure, crest, weathering, orientation; shoot, mature bark,
 * maturity, inner bark; lichen, lenticels, peel, reflectance; plates, plate edge, grain, moss
 * (`bark_rows` in crates/telperion-materials/src/inputs.rs names every number). */
TelperionStatus telperion_mesh_bark_rows(const TelperionMesh* mesh, float out[20][4]);

TelperionStatus telperion_mesh_material_params(
    const TelperionMesh* mesh,
    TelperionUnifiedMaterialParams* out_params
);

/* Baking and cutting share threads. Without this call the first of either starts one for each
 * logical core, which leaves none free for a game that runs meanwhile. Call it once, before
 * them; a later call is refused with TELPERION_ERR_INVALID_ARG. On Linux the threads take the
 * priority of the thread that calls. */
TelperionStatus telperion_start_threads(uint32_t count);

/* ---- Runtime Path B Procedural PBR Map Synthesis (zero static bitmaps) ---- */
/*
 * Synthesizes canonical Path B 4-pass fracture bark or 1024^2 SDF leaf linear RGBA8
 * atlas pairs deterministically on CPU. Pass `resolution == 0` for the canonical 1024^2
 * resolution (otherwise a power of two in [16, 2048]). Set `include_mips != 0` to
 * generate the full Toksvig / coverage-preserving power-of-two mip chain.
 */
TelperionStatus telperion_bake_bark_maps(
    const TelperionMesh* mesh,
    uint32_t resolution,
    uint32_t include_mips,
    TelperionBakedMaps** out_maps
);
TelperionStatus telperion_bake_leaf_maps(
    const TelperionMesh* mesh,
    uint32_t resolution,
    uint32_t include_mips,
    TelperionBakedMaps** out_maps
);
TelperionStatus telperion_baked_maps_view(
    const TelperionBakedMaps* maps,
    TelperionBakedMapsView* out_view
);
void telperion_baked_maps_free(TelperionBakedMaps* maps);

/* ---- Always-Physical WindSolver ---- */
TelperionStatus telperion_wind_create(const TelperionMesh* mesh, TelperionWindSolver** out_solver);
void telperion_wind_free(TelperionWindSolver* solver);
uint32_t telperion_wind_limb_count(const TelperionWindSolver* solver);
TelperionStatus telperion_wind_limb_info(
    const TelperionWindSolver* solver,
    uint32_t limb_id,
    TelperionLimbInfo* out_info
);
/* Samples the real curve centreline position, unit tangent, and radius at arc fraction s in [0, 1]. */
TelperionStatus telperion_wind_limb_sample(
    const TelperionWindSolver* solver,
    uint32_t limb_id,
    float s,
    float out_pos[3],
    float out_dir[3],
    float* out_radius
);
TelperionStatus telperion_wind_set_body_motion(
    TelperionWindSolver* solver,
    const TelperionBodyMotion* motion
);
TelperionStatus telperion_wind_set_contacts(
    TelperionWindSolver* solver,
    const TelperionContact* contacts,
    uint32_t count
);
/*
 * The ground bends what hangs on the tree's own stem, or on the stem of a piece that fell. The stem
 * itself lies as telperion_wind_set_body_motion says: keep it out of the ground yourself.
 */
TelperionStatus telperion_wind_apply_ground_planes(
    TelperionWindSolver* solver,
    const TelperionGroundPlane* planes,
    uint32_t count
);
TelperionStatus telperion_wind_apply_strike(
    TelperionWindSolver* solver,
    uint32_t limb_id,
    float chord_s,
    const float local_dir[3],
    float impulse_ns,
    float cut_depth_m,
    TelperionStrikeResult* out_result
);
/*
 * After telperion_mesh_cut: `solver`, made of one of the halves, goes on from how `whole` stands
 * and moves, the solver of the mesh that was cut. Step it on by the same clock. Draw a piece that
 * fell turned by out_turn (x, y, z, w) and then moved by out_shift, in metres: there the wood below
 * the cut held it. What still stands gets no turn and no shift. Refuses another tree's solver.
 */
TelperionStatus telperion_wind_go_on_from(
    TelperionWindSolver* solver,
    const TelperionWindSolver* whole,
    float out_shift[3],
    float out_turn[4]
);
/*
 * Moves the tree to `seconds`, a clock that runs on. The wind blows toward
 * direction_degrees: 0 is +X and 90 is +Z, as in npm. That is the world's X and Z where
 * telperion_wind_set_body_motion says how the tree is turned, and the tree's own before.
 * Strength and gust are tuned for 0 to 1; more blows harder.
 */
TelperionStatus telperion_wind_step(
    TelperionWindSolver* solver,
    float seconds,
    float strength,
    float direction_degrees,
    float gust
);
/* 1 once every twig of a mesh of loose ones lies still, and for any other solver. */
uint32_t telperion_wind_lies(const TelperionWindSolver* solver);
TelperionStatus telperion_wind_limb_poses(
    const TelperionWindSolver* solver,
    const TelperionLimbPose** out_poses,
    uint32_t* out_count
);
/*
 * Drains pending fracture events.
 * Call with out_events == NULL to query required counts without draining.
 * When out_events != NULL, capacities must cover all pending events and severed
 * limb IDs (returns TELPERION_ERR_OUT_OF_RANGE without draining if too small).
 */
TelperionStatus telperion_wind_take_fractures(
    TelperionWindSolver* solver,
    TelperionFractureEvent* out_events,
    uint32_t event_capacity,
    uint32_t* out_event_count,
    uint32_t* out_severed_limbs,
    uint32_t limb_capacity,
    uint32_t* out_limb_count
);
TelperionStatus telperion_wind_limb_damage(
    const TelperionWindSolver* solver,
    uint32_t limb_id,
    TelperionLimbDamage* out_damage
);
TelperionStatus telperion_wind_deform_point(
    const TelperionLimbPose* pose,
    const float rest_point[3],
    float out_pos[3],
    float out_quat[4]
);
/*
 * Borrowed per-limb twig poses, in limb order beside telperion_wind_limb_poses
 * (same count; valid until the solver is next stepped or freed).
 */
TelperionStatus telperion_wind_twig_poses(
    const TelperionWindSolver* solver,
    const TelperionTwigPose** out_twigs,
    uint32_t* out_count
);
/*
 * Borrowed TELPERION_TWIG_SLOTS contact impulses; out_active is how many of them,
 * from the first, can hold one (0 on a tree nothing has brushed).
 */
TelperionStatus telperion_wind_twig_slots(
    const TelperionWindSolver* solver,
    const TelperionTwigImpulseSlot** out_slots,
    uint32_t* out_active
);
/*
 * telperion_wind_deform_point for limb `limb_id`, then its twigs' flex: the lag
 * behind the limb and every contact impulse that reaches the point's lever.
 * Identical to telperion_wind_deform_point on a tree nothing has moved.
 */
TelperionStatus telperion_wind_deform_twig_point(
    const TelperionWindSolver* solver,
    uint32_t limb_id,
    const float rest_point[3],
    float out_pos[3],
    float out_quat[4]
);
/*
 * Isolates simulation to `limb_ids[0..count]` for a detached branch or felled trunk.
 * Pass `cut_limb_id != TELPERION_LIMB_NONE` and `cut_s` in [0, 1] to truncate the
 * struck root limb's simulated geometry at the cut plane so removed proximal wood
 * cannot receive contacts or transmit forces.
 */
TelperionStatus telperion_wind_isolate_limbs(
    TelperionWindSolver* solver,
    const uint32_t* limb_ids,
    uint32_t count,
    uint32_t cut_limb_id,
    float cut_s
);
/*
 * Finds the nearest simulated limb and exact arc fraction s in [0, 1] to
 * `local_point` by projecting onto every deformed segment of each limb's full
 * curve profile (ranked by signed bark-surface distance). Pass `allowed_limbs == NULL`
 * to search all limbs.
 */
TelperionStatus telperion_wind_pick_limb(
    const TelperionWindSolver* solver,
    const float local_point[3],
    const uint32_t* allowed_limbs,
    uint32_t allowed_count,
    uint32_t* out_limb_id,
    float* out_chord_s
);

#ifdef __cplusplus
}
#endif

#endif /* TELPERION_FFI_H */
