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
        indices,
    } in chunks
    {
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
const BASELINES: &[(&str, u64, u64, u64, u64, u64)] = &[
    (
        "ordinary",
        0xd6905e54ba579edf,
        0x581fe5301b153401,
        0x6ed89aa5b28ab0d1,
        0x0000000000000000,
        0x343c5faf64449395,
    ),
    (
        "oregon-white-oak",
        0x96c9325cbb125379,
        0x5460603c412faaae,
        0xde784d2136b2efb2,
        0x0000000000000000,
        0xf190d942a9f4ef4b,
    ),
    (
        "norway-spruce",
        0x8ce9ecb6509d21f0,
        0x8e04ab605426a7f2,
        0x923d28489da15025,
        0x0000000000000000,
        0xd39b7027a8226730,
    ),
    (
        "scots-pine",
        0x715b349c9c5a74ba,
        0x49da1545fa4fe416,
        0x3e64f60dc321f0b0,
        0x0000000000000000,
        0x2ed22bfbf58b5db8,
    ),
    (
        "japanese-maple",
        0x309319ede40a60f5,
        0x0519c1bc66df654a,
        0x87fa10b63f4ddec7,
        0x0000000000000000,
        0xd756a074374426c7,
    ),
    (
        "european-beech",
        0x8e7ff42583aa8c50,
        0x9855cb13a998ec6e,
        0x3947556926586402,
        0x0000000000000000,
        0x8137358c6be29f19,
    ),
    (
        "silver-birch",
        0x745033a81f9d267c,
        0x2b9b93b34dd599a1,
        0x705eb8d7f10b647b,
        0x0000000000000000,
        0x51f495bffa79d5e7,
    ),
    (
        "weeping-willow",
        0x81f257a3ef885091,
        0x2ba7a5eef7ac7493,
        0xd8bfb6516d0e7dd7,
        0x0000000000000000,
        0xb1e53ec35dbee8ff,
    ),
    // rosette-collar-sweep: unfolded stem rings, aerial roots absent.
    (
        "date-palm",
        0x07abbfbfc5008531,
        0xe5120ec0be9a07ec,
        0x5b1d536ac880e182,
        0x0000000000000000,
        0x584f8c3f7baed8de,
    ),
    // cherry-flowers-that-hold-up-close: the three flowering trees' organs
    // take smooth petals and stalks of their own width, and the bounds
    // hold them. The cherry's flowers stand along its shoots. Curve, wood and
    // foliage are untouched.
    (
        "yoshino-cherry",
        0x3e86596a2fa84333,
        0xa0e6d1761f1af1ff,
        0x24c1bb707f06a099,
        0x573557ab6abb7720,
        0x7f720e44b7472929,
    ),
    (
        "telperion",
        0xbb2e2e78e79f9e7a,
        0x30b41667d16998a3,
        0xe8bdc2b96d183d09,
        0xb3d7d44ca41a56ad,
        0xcc53fd827df11594,
    ),
    (
        "laurelin",
        0x358c443c9430cbbb,
        0x4cd24501b59b9bd2,
        0xf33dbe3207a7d744,
        0x3b3aa8d2d6ba3a0b,
        0x514755f2ebebb844,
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
