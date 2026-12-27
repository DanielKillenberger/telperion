//! Exhaustive bit-identical output proof across all 12 shipped presets:
//! every field of `TreeMesh` (`curve`, `wood`, `foliage`, `organ`, `bounds`,
//! and `motion`) hashed byte-for-byte via exhaustive struct destructuring
//! against the zero-fluting baseline, taken since a shoot follows the exact course of its pull,
//! and for the five trees of cut leaves since a coarser leaf mesh keeps what its outline covers.
mod pins;
use telperion_core::{
    foliage::{AnatomyGeometry, Element, FoliageUnit, Instances, Level, Reference},
    math::Vec3,
    mesh::{self, Foliage, TreeMesh},
    motion::MotionRig,
    presets::Preset,
    surface::{
        Bounds, Curve, CurveCluster, CurvePoint, CurveRun, SurfaceChunk, SurfaceMesh, SurfaceRun,
        TrunkCollar, WoodRun,
    },
    tree::{Section, SectionRing},
};

struct Hasher(u64);
impl Hasher {
    fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    fn bytes(&mut self, data: &[u8]) {
        for &b in data {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    fn f64(&mut self, v: f64) {
        self.bytes(&v.to_bits().to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.bytes(&v.to_bits().to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.bytes(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
    fn usize(&mut self, v: usize) {
        self.u64(v as u64);
    }
    fn bool(&mut self, v: bool) {
        self.bytes(&[u8::from(v)]);
    }
    fn vec3(&mut self, v: Vec3) {
        let Vec3 { x, y, z } = v;
        self.f64(x);
        self.f64(y);
        self.f64(z);
    }
    fn bounds(&mut self, b: Bounds) {
        let Bounds { min, max } = b;
        self.vec3(min);
        self.vec3(max);
    }
    fn finish(self) -> u64 {
        self.0
    }
}

fn hash_curve(c: &Curve) -> u64 {
    let Curve {
        points,
        runs,
        clusters,
        unclustered,
        sections,
        collars,
        sites,
        fillets,
        cambial_fluting,
        spiral_grain,
        furrow_depth,
        bark_relief: _,
        flute_seed,
        height,
    } = c;
    // Dormant curves (`cambial_fluting == 0.0 && spiral_grain == 0.0`) correspond
    // bit-for-bit to legacy `(lobes = 5, lobe_depth = furrow_depth, twist_rate = 0.0)`.
    let mut h = Hasher::new();
    assert!(unclustered.is_none());
    assert!(sites.is_empty());
    assert!(fillets
        .iter()
        .all(|f| f.meridians.iter().all(|m| m[11] == 0.)));
    h.u32(*flute_seed);
    if *cambial_fluting == 0.0 && *spiral_grain == 0.0 {
        h.u32(5);
        h.f64(*furrow_depth);
        h.f64(0.0);
    } else {
        h.f64(*cambial_fluting);
        h.f64(*spiral_grain);
        h.f64(*furrow_depth);
    }
    h.f64(*height);
    h.usize(points.len());
    for &CurvePoint {
        centre,
        radius,
        along,
        normal,
        binormal,
        sky_visibility,
    } in points
    {
        h.vec3(centre);
        h.f64(radius);
        h.f64(along);
        h.vec3(normal);
        h.vec3(binormal);
        h.f32(sky_visibility);
    }
    h.usize(runs.len());
    for &CurveRun {
        first,
        count,
        trunk,
        root,
        aerial,
        cut,
        parent,
        section,
        largest_radius,
    } in runs
    {
        h.u32(first);
        h.u32(count);
        h.bool(trunk);
        h.bool(root);
        assert!(!aerial, "dormant fixture grew aerial roots");
        assert!(!cut, "the fixture was never cut");
        h.u32(parent);
        match section {
            Some(idx) => {
                h.bool(true);
                h.u32(idx);
            }
            None => h.bool(false),
        }
        h.f64(largest_radius);
    }
    h.usize(clusters.len());
    for &CurveCluster {
        run,
        first,
        count,
        centre,
        reach,
        bounds,
        largest_radius,
        smallest_radius,
        errors,
    } in clusters
    {
        h.u32(run);
        h.u32(first);
        h.u32(count);
        h.vec3(centre);
        h.f64(reach);
        h.bounds(bounds);
        h.f64(largest_radius);
        h.f64(smallest_radius);
        for e in errors {
            h.f32(e);
        }
    }
    h.usize(sections.len());
    for &Section {
        node,
        origin,
        axis,
        radial,
        across,
        corners,
        flatness,
        rings,
    } in sections
    {
        h.u32(node);
        h.vec3(origin);
        h.vec3(axis);
        h.vec3(radial);
        h.vec3(across);
        for pair in corners {
            for v in pair {
                h.f64(v);
            }
        }
        h.f64(flatness);
        for SectionRing { reach, rise, scale } in rings {
            h.f64(reach);
            h.f64(rise);
            h.f64(scale);
        }
    }
    h.usize(collars.len());
    for &TrunkCollar {
        dir_x,
        dir_z,
        sharpness,
        amplitude,
        rise,
    } in collars
    {
        h.f32(dir_x);
        h.f32(dir_z);
        h.f32(sharpness);
        h.f32(amplitude);
        h.f32(rise);
    }
    h.finish()
}

fn hash_wood(w: &SurfaceMesh) -> u64 {
    let SurfaceMesh {
        chunks,
        bounds,
        along,
        runs,
        run_table,
        dropped,
    } = w;
    let mut h = Hasher::new();
    match bounds {
        Some(b) => {
            h.bool(true);
            h.bounds(*b);
        }
        None => h.bool(false),
    }
    h.f64(*along);
    h.usize(*runs);
    h.usize(*dropped);
    h.usize(chunks.len());
    for SurfaceChunk {
        positions,
        normals,
        coords,
        sky_visibility,
        ages,
        girths,
        indices,
    } in chunks
    {
        // Only a request for them fills the ages and the girths, and none here asks.
        assert!(ages.is_empty() && girths.is_empty());
        h.usize(positions.len());
        for &v in positions {
            h.f32(v);
        }
        h.usize(normals.len());
        for &v in normals {
            h.bytes(&v.to_le_bytes());
        }
        h.usize(coords.len());
        for &v in coords {
            h.bytes(&v.to_le_bytes());
        }
        h.usize(sky_visibility.len());
        h.bytes(sky_visibility);
        h.usize(indices.len());
        for &v in indices {
            h.bytes(&v.to_le_bytes());
        }
    }
    h.usize(run_table.len());
    for &WoodRun {
        chunk,
        run,
        span:
            SurfaceRun {
                first_index,
                index_count,
                largest_radius,
            },
    } in run_table
    {
        h.u32(chunk);
        h.u32(run);
        h.u32(first_index);
        h.u32(index_count);
        h.f64(largest_radius);
    }
    h.finish()
}

fn hash_element(h: &mut Hasher, e: &Element) {
    let Element {
        section_roundness,
        positions,
        indices,
        coords,
        anatomy,
        level_indices,
        levels,
        stalk,
    } = e;
    h.f64(*section_roundness);
    h.f64(*stalk);
    h.usize(positions.len());
    for &p in positions {
        h.vec3(p);
    }
    h.usize(indices.len());
    for &i in indices {
        h.u32(i);
    }
    h.usize(coords.len());
    for &v in coords {
        h.f32(v);
    }
    match anatomy {
        Some(AnatomyGeometry {
            unit,
            outline,
            vertices,
            indices: a_indices,
            sections,
        }) => {
            h.bool(true);
            h.bytes(&[match unit {
                FoliageUnit::Leaf => 0,
                FoliageUnit::Needle => 1,
            }]);
            for &v in outline {
                h.f32(v);
            }
            h.usize(vertices.start);
            h.usize(vertices.end);
            h.usize(a_indices.start);
            h.usize(a_indices.end);
            h.usize(sections.len());
            for s in sections {
                h.usize(s.start);
                h.usize(s.end);
            }
        }
        None => h.bool(false),
    }
    h.usize(level_indices.len());
    for &i in level_indices {
        h.u32(i);
    }
    h.usize(levels.len());
    for Level {
        indices: l_indices,
        deviation,
    } in levels
    {
        h.u32(l_indices.start);
        h.u32(l_indices.end);
        h.f64(*deviation);
    }
}

fn hash_foliage(f: &Foliage) -> u64 {
    let Foliage { element, instances } = f;
    let Instances {
        leaves,
        reference: Reference { min, extent },
        thinned,
        source_prefix,
        sky_visibility,
        development,
        overlap,
    } = instances;
    let mut h = Hasher::new();
    h.usize(development.len());
    for state in development {
        h.bytes(state);
    }
    hash_element(&mut h, element);
    h.vec3(*min);
    h.vec3(*extent);
    h.usize(*thinned);
    h.f32(*source_prefix);
    h.f32(*overlap);
    h.usize(leaves.len());
    for leaf in leaves {
        for &w in leaf {
            h.u32(w);
        }
    }
    h.usize(sky_visibility.len());
    h.bytes(sky_visibility);
    h.finish()
}

fn hash_meta(bounds: Bounds, motion: MotionRig) -> u64 {
    let MotionRig {
        height,
        trunk_compliance,
        trunk_freq,
        branch_compliance,
        branch_freq,
        flutter_amp,
        flex_radius,
        gust_wavelength,
    } = motion;
    let mut h = Hasher::new();
    h.bounds(bounds);
    for v in [
        height,
        trunk_compliance,
        trunk_freq,
        branch_compliance,
        branch_freq,
        flutter_amp,
        flex_radius,
        gust_wavelength,
    ] {
        h.f32(v);
    }
    h.finish()
}

/// Exhaustive output hashes for every
/// shipped preset: `(id, curve, wood, foliage, organ, bounds+motion)`.
/// `wood` hashes (plus `scots-pine` after Phase 5 lower-bole calibration) updated by
/// `photorealistic-deep-furrow-bark-lod0-silhouette-relief-and-root-flare-flow` (Phase 4
/// buttress UV flow, elliptical root arc-length UVs, and primary-root fillets);
/// all 11 other `curve`, `foliage`, `organ`, `bounds+motion` hashes and `date-palm` remain bit-identical.
/// `norway-spruce` and `scots-pine` `foliage` updated by
/// `autumn-backlit-leaf-transmission-and-conifer-middle-lod` (the shoot's sparse level).
/// Every row but `date-palm` updated by `pine-limbs-drawn-as-one-piece` (limbs
/// run on through a bent shoot's tip and end at their last living bud).
/// `scots-pine` `foliage` and `bounds+motion` updated by
/// `round-needles-stay-open-at-two-columns`; the other 11 rows are untouched.
/// `foliage` and `bounds+motion` of seven rows updated by
/// `a-leaf-is-drawn-at-the-length-its-species-gives-it` (both leaves of a
/// two-leaf shoot at full size, needles centred on their set length); every
/// `curve` and `wood`, and the other five rows, are untouched.
/// The same seven `foliage` hashes hold `distant-crowns-keep-their-cover` too,
/// whose simpler shapes are wider and whose crowding is counted on these leaves.
/// `scots-pine` `foliage` updated by `needle-steps-take-the-same-light`: a shoot
/// has one step fewer, the one just under its finest.
/// `foliage` of every row, and `bounds+motion` of all but the palm, the cherry
/// and Laurelin, updated by `a-grown-tree-s-leaves-sit-the-way-its-species-says`
/// (each broad leaf is placed on its own and turned by the pose rows, the
/// shoot of needles is bent by them, and the leaf order reads a leaf's place
/// to a thousandth of the crown: the palm's leaves are the same in another
/// order); every `curve` and `wood` is untouched.
/// On these leaves the three changes above are counted anew: the wider simple
/// shapes, the crowding, the needles' set length and the pine's missing step.
/// Every row but `date-palm` updated by
/// `a-crown-s-inner-leaves-do-not-come-and-go-every-other-year` (leaves are
/// renewed by share and a limb in debt is shed, so each crown grows differently).
/// `japanese-maple` `curve` and `wood` updated by
/// `a-pine-a-hair-from-itself-still-grows` (a few shoots whose end would turn
/// over less than 0.1 mm stay straight); its leaves and the other 11 rows are
/// untouched.
/// The rows with a limb whose own tip is dead updated in `curve`, `wood` and what
/// follows from them, since a side shoot that carries such a limb on is drawn as
/// one piece with it.
/// Every row but `date-palm` updated by
/// `trees-lose-their-hidden-waves-and-walls` (a trunk's sine wave, the rules
/// that began in a set year and the second count of the bright side are gone).
const BASELINES: &[(&str, u64, u64, u64, u64, u64)] = &[
    (
        "ordinary",
        0xf899d431564d02ba,
        0xa1fb522559ee700a,
        0x6e4f754e63392d60,
        0x0000000000000000,
        0x777fe184686e8d67,
    ),
    (
        "oregon-white-oak",
        0x0faa49de8562d8b6,
        0x070986e44ca2ddf8,
        0x4f17032020edba0d,
        0x0000000000000000,
        0xf91734c7687b94b5,
    ),
    (
        "norway-spruce",
        0x96a7e9757478034b,
        0xd8a6c43d1a48fe16,
        0x7edee3dc2fa5c954,
        0x0000000000000000,
        0x3543f8c9b2fdc0c4,
    ),
    (
        "scots-pine",
        0x1029e044eb76d74f,
        0x7a9009fce046e95a,
        0x4dbbab6d47bebe82,
        0x0000000000000000,
        0x87ce054cedd31bf0,
    ),
    (
        "japanese-maple",
        0xbcc2e1637334ba75,
        0xc3624fb4b24da823,
        0x5477fb7d5f0d6084,
        0x0000000000000000,
        0x58bb6db722c405b3,
    ),
    (
        "european-beech",
        0x77d37da4ad71c7a3,
        0xb8d1ef11e227074e,
        0x97b44fe59b14714d,
        0x0000000000000000,
        0x2ed4b11eb90ba5ae,
    ),
    (
        "silver-birch",
        0xf387414d3e75d0d9,
        0x18980191c4d9006e,
        0xb490b4401cb92a2b,
        0x0000000000000000,
        0x3b585e91cbc36a46,
    ),
    (
        "weeping-willow",
        0xe4d5287be95f3024,
        0x098c280d5037b732,
        0x547bc51e229c2637,
        0x0000000000000000,
        0x8386236c92e2bea9,
    ),
    // rosette-collar-sweep: unfolded stem rings, aerial roots absent.
    (
        "date-palm",
        0x6e79a0a5664e473a,
        0xe54abe8dc9c76792,
        0xa80439c0d978f6cc,
        0x0000000000000000,
        0xaa05bec60d5e634a,
    ),
    // cherry-flowers-that-hold-up-close: the three flowering trees' organs
    // take smooth petals and stalks of their own width, and the bounds
    // hold them. The cherry's flowers stand along its shoots. Curve, wood and
    // foliage are untouched.
    (
        "yoshino-cherry",
        0x3ff836c5b4c3b083,
        0xfc0e5baa48934da2,
        0xb832a65668061c83,
        0x9f7167503dc73caa,
        0x73dd398aa3dbd519,
    ),
    (
        "telperion",
        0x0f67ce35b745292a,
        0x04a137dada94d347,
        0x8ad560477d93ae44,
        0x4e8f7c5c595189a9,
        0xa22084b2377ed75e,
    ),
    (
        "laurelin",
        0xbebcaeace4055866,
        0xad43026914014c98,
        0x0501ce01021f4173,
        0xb4640f8cc41dd6e7,
        0x15cb840c159e4496,
    ),
];

#[test]
fn all_12_presets_are_bit_identical_at_zero_fluting() {
    assert_eq!(telperion_core::presets::CATALOGUE.len(), BASELINES.len());
    let mut pins = Vec::new();
    for &(id, exp_curve, exp_wood, exp_foliage, exp_organ, exp_meta) in BASELINES {
        let preset = Preset::from_id(id).expect(id);
        let mut family = preset.parameters();
        family.surface.cambial_fluting = 0.;
        assert_eq!(family.traits.wood.storage_parenchyma, 0.0);
        let built = mesh::build(&family).expect(id);
        let TreeMesh {
            wood,
            curve,
            foliage,
            organ,
            bounds,
            motion,
        } = &built;
        let actual = [
            ("curve", hash_curve(curve), exp_curve),
            ("wood", hash_wood(wood.as_ref().expect("wood")), exp_wood),
            ("foliage", hash_foliage(foliage), exp_foliage),
            ("organ", organ.as_ref().map_or(0, hash_foliage), exp_organ),
            ("bounds/motion", hash_meta(*bounds, *motion), exp_meta),
        ];
        pins.extend(actual.map(|(what, now, was)| (format!("{id} {what}"), was, now)));
    }
    pins::hold(pins);
}
