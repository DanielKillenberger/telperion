//! Bit-identical output proof across all 12 shipped presets: curve, wood,
//! foliage, and flower (`organ`) outputs hashed byte-for-byte against the
//! pre-retirement baseline (`origin/master` 98fd21bf).
use telperion_core::{
    foliage::Element,
    mesh::{self, Foliage},
    presets::Preset,
    surface::{Curve, SurfaceMesh},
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
    fn bool(&mut self, v: bool) {
        self.bytes(&[u8::from(v)]);
    }
    fn finish(self) -> u64 {
        self.0
    }
}

fn hash_curve(c: &Curve) -> u64 {
    let mut h = Hasher::new();
    h.u32(c.lobes);
    h.f64(c.lobe_depth);
    h.f64(c.twist_rate);
    h.f64(c.height);
    h.u64(c.points.len() as u64);
    for p in &c.points {
        for v in [
            p.centre.x,
            p.centre.y,
            p.centre.z,
            p.radius,
            p.along,
            p.normal.x,
            p.normal.y,
            p.normal.z,
            p.binormal.x,
            p.binormal.y,
            p.binormal.z,
        ] {
            h.f64(v);
        }
        h.f32(p.sky_visibility);
    }
    h.u64(c.runs.len() as u64);
    for r in &c.runs {
        h.u32(r.first);
        h.u32(r.count);
        h.bool(r.trunk);
        h.bool(r.root);
        h.u32(r.parent);
        h.u32(r.section.unwrap_or(u32::MAX));
        h.f64(r.largest_radius);
    }
    h.u64(c.clusters.len() as u64);
    for cl in &c.clusters {
        h.u32(cl.run);
        h.u32(cl.first);
        h.u32(cl.count);
        for v in [
            cl.centre.x,
            cl.centre.y,
            cl.centre.z,
            cl.reach,
            cl.bounds.min.x,
            cl.bounds.min.y,
            cl.bounds.min.z,
            cl.bounds.max.x,
            cl.bounds.max.y,
            cl.bounds.max.z,
            cl.largest_radius,
            cl.smallest_radius,
        ] {
            h.f64(v);
        }
        for e in cl.errors {
            h.f32(e);
        }
    }
    h.finish()
}

fn hash_wood(w: &SurfaceMesh) -> u64 {
    let mut h = Hasher::new();
    h.f64(w.along);
    h.u64(w.runs as u64);
    h.u64(w.dropped as u64);
    h.u64(w.chunks.len() as u64);
    for c in &w.chunks {
        h.u64(c.positions.len() as u64);
        for &v in &c.positions {
            h.f32(v);
        }
        h.u64(c.normals.len() as u64);
        for &v in &c.normals {
            h.bytes(&v.to_le_bytes());
        }
        h.u64(c.coords.len() as u64);
        for &v in &c.coords {
            h.bytes(&v.to_le_bytes());
        }
        h.u64(c.indices.len() as u64);
        for &v in &c.indices {
            h.bytes(&v.to_le_bytes());
        }
    }
    h.u64(w.run_table.len() as u64);
    for r in &w.run_table {
        h.u32(r.chunk);
        h.u32(r.span.first_index);
        h.u32(r.span.index_count);
        h.f64(r.span.largest_radius);
    }
    h.finish()
}

fn hash_element(h: &mut Hasher, e: &Element) {
    h.f64(e.section_roundness);
    h.f64(e.stalk);
    h.u64(e.positions.len() as u64);
    for p in &e.positions {
        h.f64(p.x);
        h.f64(p.y);
        h.f64(p.z);
    }
    h.u64(e.indices.len() as u64);
    for &i in &e.indices {
        h.u32(i);
    }
    h.u64(e.coords.len() as u64);
    for &c in &e.coords {
        h.f32(c);
    }
    h.u64(e.level_indices.len() as u64);
    for &i in &e.level_indices {
        h.u32(i);
    }
}

fn hash_foliage(f: &Foliage) -> u64 {
    let mut h = Hasher::new();
    hash_element(&mut h, &f.element);
    h.u64(f.instances.thinned as u64);
    h.f32(f.instances.source_prefix);
    h.u64(f.instances.leaves.len() as u64);
    for leaf in &f.instances.leaves {
        for &word in leaf {
            h.u32(word);
        }
    }
    h.u64(f.instances.sky_visibility.len() as u64);
    h.bytes(&f.instances.sky_visibility);
    h.finish()
}

/// Pre-retirement baseline hashes recorded on `origin/master` (`98fd21bf`):
/// `(preset_id, curve_hash, wood_hash, foliage_hash, organ_flower_hash)`.
const BASELINE: [(&str, u64, u64, u64, u64); 12] = [
    (
        "ordinary",
        0x133ea05fe13e5e13,
        0xdcc02d549be3f390,
        0xa62ffef0e093938a,
        0x0000000000000000,
    ),
    (
        "oregon-white-oak",
        0x5e54479fb0a25d56,
        0x3ebffcea384a4805,
        0xfbd195dcfd11d457,
        0x0000000000000000,
    ),
    (
        "norway-spruce",
        0x38dade6aa4241d9d,
        0x81a0c125d96a6993,
        0xb0cbe5a3ef579ab4,
        0x0000000000000000,
    ),
    (
        "scots-pine",
        0x9f4e7b8267683178,
        0xc2806e2012740c0f,
        0x8c2e58e72bd27686,
        0x0000000000000000,
    ),
    (
        "japanese-maple",
        0x6544a099b57c66aa,
        0x22db9a0505d68483,
        0x79c1c887736fcecc,
        0x0000000000000000,
    ),
    (
        "european-beech",
        0xc95593ace1d39ff3,
        0x71707948b43f0e09,
        0x856e15a60935a11e,
        0x0000000000000000,
    ),
    (
        "silver-birch",
        0x8054321490832515,
        0x619f58f5688845a6,
        0x4a892eee561b72aa,
        0x0000000000000000,
    ),
    (
        "weeping-willow",
        0x77877a52c65acc8a,
        0x8f29c7353fd34470,
        0x9ed0c7a05af4158a,
        0x0000000000000000,
    ),
    (
        "date-palm",
        0xa5f5104d436a3f0e,
        0x013257a4ed6039b9,
        0xa52d5d7cf4f296e9,
        0x0000000000000000,
    ),
    (
        "yoshino-cherry",
        0x23053c7244b46c2d,
        0x8d07a469f6f339a3,
        0x2577175ee49edd75,
        0x8b1d1985f724d826,
    ),
    (
        "telperion",
        0x7a82b6ae239882db,
        0xe2aac8d2de72a55c,
        0x1d01517174edce32,
        0x9a1e4607b5e6af85,
    ),
    (
        "laurelin",
        0x68416cbaed510636,
        0xd901c132f92c4db2,
        0x0ac294135f83c83e,
        0x2f58b38ee596c970,
    ),
];

#[test]
fn all_12_presets_are_bit_identical_after_retiring_dead_rows() {
    for &(id, exp_curve, exp_wood, exp_foliage, exp_organ) in &BASELINE {
        let family = Preset::from_id(id).unwrap().parameters();
        let m = mesh::build(&family).unwrap();
        assert_eq!(hash_curve(&m.curve), exp_curve, "{id}: curve hash diverged");
        assert_eq!(
            hash_wood(m.wood.as_ref().unwrap()),
            exp_wood,
            "{id}: wood hash diverged"
        );
        assert_eq!(
            hash_foliage(&m.foliage),
            exp_foliage,
            "{id}: foliage hash diverged"
        );
        assert_eq!(
            m.organ.as_ref().map(hash_foliage).unwrap_or(0),
            exp_organ,
            "{id}: flower organ hash diverged"
        );
    }
}
