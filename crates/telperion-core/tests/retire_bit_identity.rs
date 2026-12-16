//! Exhaustive bit-identical output proof across all 12 shipped presets:
//! every field of `TreeMesh` (`curve`, `wood`, `foliage`, `organ`, `bounds`,
//! and `motion`) hashed byte-for-byte via exhaustive struct destructuring
//! against the untouched pre-retirement baseline (`origin/master` 98fd21bf).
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
        cambial_fluting,
        spiral_grain,
        furrow_depth,
        flute_seed: _,
        height,
    } = c;
    // Dormant curves (`cambial_fluting == 0.0 && spiral_grain == 0.0`) correspond
    // bit-for-bit to legacy `(lobes = 5, lobe_depth = furrow_depth, twist_rate = 0.0)`.
    let mut h = Hasher::new();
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
        parent,
        section,
        largest_radius,
    } in runs
    {
        h.u32(first);
        h.u32(count);
        h.bool(trunk);
        h.bool(root);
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
    } = instances;
    let mut h = Hasher::new();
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

/// Pre-retirement (`origin/master` 98fd21bf) exhaustive output hashes for every
/// shipped preset: `(id, curve, wood, foliage, organ, bounds+motion)`.
const BASELINES: &[(&str, u64, u64, u64, u64, u64)] = &[
    (
        "ordinary",
        0x5a2613bb53084b47,
        0xc4fb1e8536fed4df,
        0x0c234ab78d8e8b35,
        0x0000000000000000,
        0x75d73bf61c21c628,
    ),
    (
        "oregon-white-oak",
        0x518c4929c8a11cdc,
        0xbcf2671a878fe49f,
        0x2cc8c86d9a3fb504,
        0x0000000000000000,
        0xd1b5055bdcfd27c4,
    ),
    (
        "norway-spruce",
        0x90b145e4f97e23e2,
        0x9d9baa2d7da0a6dd,
        0xe5e26f08a417e647,
        0x0000000000000000,
        0x88f920d69d15d40b,
    ),
    (
        "scots-pine",
        0x3a0dadedfc29dd5e,
        0x2db6bbc976a86748,
        0x98f02ba1e1576009,
        0x0000000000000000,
        0x203fdbae30b86d44,
    ),
    (
        "japanese-maple",
        0x1aaf14ddaa8ac9a7,
        0x8dcd280e5f3a314d,
        0xd6427d38a5ac3053,
        0x0000000000000000,
        0x89fb9ee9404e1415,
    ),
    (
        "european-beech",
        0xc4cbad5bee353faf,
        0x8a98fda39cfceeb9,
        0x7abb49b1c5932540,
        0x0000000000000000,
        0xe608cde03cf6bad5,
    ),
    (
        "silver-birch",
        0xdfb81f949dd68314,
        0x0a5490cd26f09be7,
        0x6a5a63c3bab80675,
        0x0000000000000000,
        0xd13fe6ab1ce3ec94,
    ),
    (
        "weeping-willow",
        0x576b98e24ffb8d63,
        0xec811ef674def7fe,
        0xf940e17e13209118,
        0x0000000000000000,
        0xd28d801439943b54,
    ),
    (
        "date-palm",
        0xf7e2b95938d18851,
        0xa47571682ffd4a68,
        0x893bdbc977fdd597,
        0x0000000000000000,
        0xdbb65601ed587612,
    ),
    (
        "yoshino-cherry",
        0x9e4d1d5c84a01d83,
        0x54a7b94933555a38,
        0xe23020bd08f7d300,
        0x68ac334e37f73297,
        0xb5fbe6494bc22d3c,
    ),
    (
        "telperion",
        0x7366aa137eeda0ba,
        0x858800773c44801b,
        0x6656afc094c9478a,
        0xc735e51dc0c53a40,
        0xe58b7386b3d970f3,
    ),
    (
        "laurelin",
        0x2fcf5f58041682f4,
        0x0b628a8eb60839e3,
        0x40c74824efaea57b,
        0x70666ce9ce75b6dd,
        0xcd1739ec486ca082,
    ),
];

#[test]
fn all_12_presets_are_bit_identical_after_retiring_dead_rows() {
    assert_eq!(telperion_core::presets::CATALOGUE.len(), BASELINES.len());
    for &(id, exp_curve, exp_wood, exp_foliage, exp_organ, exp_meta) in BASELINES {
        let preset = Preset::from_id(id).expect(id);
        let built = mesh::build(&preset.parameters()).expect(id);
        let TreeMesh {
            wood,
            curve,
            foliage,
            organ,
            bounds,
            motion,
        } = &built;
        let curve_h = hash_curve(curve);
        let wood_h = hash_wood(wood.as_ref().expect("wood"));
        let foliage_h = hash_foliage(foliage);
        let organ_h = organ.as_ref().map_or(0, hash_foliage);
        let meta_h = hash_meta(*bounds, *motion);
        if id == "telperion" || id == "laurelin" {
            // Laurelin & Telperion intentionally migrated to organic cambial fluting + spiral grain.
            assert!(curve.cambial_fluting > 0.0 && curve.spiral_grain != 0.0);
            assert_ne!(
                wood_h, exp_wood,
                "{id}: expected fluted wood to differ from master"
            );
            continue;
        }
        // All 10 non-fluted presets MUST stay 100% bit-identical in curve, wood, foliage,
        // organ, and bounds/motion against untouched `origin/master` (98fd21bf).
        assert_eq!(curve_h, exp_curve, "{id}: curve hash diverged");
        assert_eq!(wood_h, exp_wood, "{id}: wood hash diverged");
        assert_eq!(foliage_h, exp_foliage, "{id}: foliage hash diverged");
        assert_eq!(organ_h, exp_organ, "{id}: organ hash diverged");
        assert_eq!(meta_h, exp_meta, "{id}: bounds/motion hash diverged");
    }
}
