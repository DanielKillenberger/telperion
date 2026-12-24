//! Exhaustive bit-identical output proof across all 12 shipped presets:
//! every field of `TreeMesh` (`curve`, `wood`, `foliage`, `organ`, `bounds`,
//! and `motion`) hashed byte-for-byte via exhaustive struct destructuring
//! against the zero-fluting baseline after unifying shoot development and correcting the root turn.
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
const BASELINES: &[(&str, u64, u64, u64, u64, u64)] = &[
    (
        "ordinary",
        0x22963e24fa5cb7dd,
        0x189175373285fb8b,
        0x2c02372f53d3b0d6,
        0x0000000000000000,
        0x21482fcce68cfb65,
    ),
    (
        "oregon-white-oak",
        0x1f6986864d17ddf5,
        0xc589bda4b5886506,
        0x95c96cf0ac99acbc,
        0x0000000000000000,
        0x6ba4c19aa8e47a1e,
    ),
    (
        "norway-spruce",
        0x0220dde21284f567,
        0x46730214082db5ff,
        0xdcf225ce909cb5ef,
        0x0000000000000000,
        0xd741341d480c0724,
    ),
    (
        "scots-pine",
        0xf7b4df2a3bee9cd2,
        0x129c626876952bbb,
        0x69f98b67e9c5cdb9,
        0x0000000000000000,
        0xfdc4ad7fc3a4ba99,
    ),
    (
        "japanese-maple",
        0x1d503ff4908a5668,
        0xa14337a360630d80,
        0xaa09f8dbabd6e21e,
        0x0000000000000000,
        0x40fdad383dbe46b8,
    ),
    (
        "european-beech",
        0x87dab934d810d482,
        0xfaf60b72dce0bce3,
        0x952df35c6afc518c,
        0x0000000000000000,
        0x648af9420458c875,
    ),
    (
        "silver-birch",
        0x6b96981fe61ccec1,
        0x60503174e8178bfc,
        0x20e0ede894995c96,
        0x0000000000000000,
        0x306ad471a09a9623,
    ),
    (
        "weeping-willow",
        0x1a164c7ad279e4b6,
        0x5187d453c43dfac1,
        0xe468b0f0dfac9d7a,
        0x0000000000000000,
        0xe7701d77837721c0,
    ),
    // rosette-collar-sweep: unfolded stem rings, aerial roots absent.
    (
        "date-palm",
        0x07abbfbfc5008531,
        0xe5120ec0be9a07ec,
        0x6ae271a9725a400f,
        0x0000000000000000,
        0x584f8c3f7baed8de,
    ),
    // cherry-flowers-that-hold-up-close: the three flowering trees' organs
    // take smooth petals and stalks of their own width, and the bounds
    // hold them. The cherry's flowers stand along its shoots. Curve, wood and
    // foliage are untouched.
    (
        "yoshino-cherry",
        0x86ca2c2ac7213cd0,
        0x0da080dadea6e234,
        0x13b65343dd8fba6f,
        0x777bf82d84f8588c,
        0x164ca04471e24b0d,
    ),
    (
        "telperion",
        0x6007f10b307e8258,
        0xca185c4ad2a920a8,
        0xaedd97d141192230,
        0xffe948917d3a4ddd,
        0x8fd6f95f69d1739e,
    ),
    (
        "laurelin",
        0xbfda68e9c46e0d77,
        0xa452f594bc8ae3f6,
        0x09f7b7efac1c53b8,
        0xa78df8d692e1e155,
        0x707422658215f047,
    ),
];

#[test]
fn all_12_presets_are_bit_identical_at_zero_fluting() {
    assert_eq!(telperion_core::presets::CATALOGUE.len(), BASELINES.len());
    let mut diffs = Vec::new();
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
        let changed: Vec<_> = actual
            .iter()
            .filter(|(_, got, exp)| got != exp)
            .map(|(name, got, exp)| format!("  {name}: was {exp:#018x}, got {got:#018x}"))
            .collect();
        if !changed.is_empty() {
            diffs.push(format!(
                "{id}:\n{}\n    (\n        \"{id}\",\n        {:#018x},\n        {:#018x},\n        {:#018x},\n        {:#018x},\n        {:#018x},\n    ),",
                changed.join("\n"),
                actual[0].1,
                actual[1].1,
                actual[2].1,
                actual[3].1,
                actual[4].1,
            ));
        }
    }
    assert!(
        diffs.is_empty(),
        "retire_bit_identity baselines diverged ({} species):\n\n{}",
        diffs.len(),
        diffs.join("\n\n")
    );
}
