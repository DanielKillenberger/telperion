//! The stand both sides draw: unique grown trees jittered on a 5 m grid, four
//! species mixed, each with its own seed and age, in one plain material so the
//! renderer and the sums share a light they can both evaluate.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    LazyLock,
};
use telperion_core::{
    foliage::FoliageUnit, material::MaterialParams, math::Vec3, mesh, mesh::TreeMesh,
    presets::Preset, Family,
};

/// Set before the species are first asked for: pine in the spruce's place, as
/// the climate's list of trees has it (`listed.rs`). A sum holds four species.
pub static PINE: AtomicBool = AtomicBool::new(false);

pub static SPECIES: LazyLock<[Preset; 4]> = LazyLock::new(|| {
    [
        Preset::OregonWhiteOak,
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        match PINE.load(Ordering::Relaxed) {
            true => Preset::ScotsPine,
            false => Preset::NorwaySpruce,
        },
    ]
});
pub static NAMES: LazyLock<[&str; 4]> = LazyLock::new(|| {
    let last = match PINE.load(Ordering::Relaxed) {
        true => "pine",
        false => "spruce",
    };
    ["oak", "birch", "beech", last]
});
pub const SPACING_M: f64 = 5.0;
const JITTER_M: f64 = 1.6;

#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub species: usize,
    pub seed: u32,
    pub age: f64,
    pub pos: Vec3,
    pub yaw: f64,
}

pub fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

pub fn rand01(seed: u32, salt: u64) -> f64 {
    let bits = splitmix64((u64::from(seed) << 16) ^ salt) >> 11;
    bits as f64 / ((1u64 << 53) as f64)
}

/// `cols * rows` trees, centred on the origin. Ages as `forest_thousand`'s:
/// 22 to 55 years.
pub fn specs(cols: usize, rows: usize) -> Vec<Spec> {
    let at = |i: usize, n: usize| (i as f64 - (n as f64 - 1.0) * 0.5) * SPACING_M;
    let mut out = Vec::with_capacity(cols * rows);
    for row in 0..rows {
        for col in 0..cols {
            let seed = 1000 + (row * cols + col) as u32;
            let jitter = |salt| (rand01(seed, salt) * 2.0 - 1.0) * JITTER_M;
            out.push(Spec {
                species: (row * 3 + col) % SPECIES.len(),
                seed,
                age: 22.0 + (rand01(seed, 4) * 34.0).floor(),
                pos: Vec3::new(at(col, cols) + jitter(1), 0.0, at(row, rows) + jitter(2)),
                yaw: rand01(seed, 3) * std::f64::consts::TAU,
            });
        }
    }
    out
}

pub fn family(preset: Preset, seed: u32, age: f64) -> Family {
    let mut family = preset.parameters();
    family.skeleton.seed = seed;
    family.age = age;
    family
}

pub fn grow(spec: &Spec) -> Result<(Family, TreeMesh), String> {
    let family = family(SPECIES[spec.species], spec.seed, spec.age);
    let mesh = mesh::drawn(&family).map_err(|e| e.to_string())?;
    Ok((family, mesh))
}

/// The family's leaf and bark colours with every other look off: opaque
/// Lambert sheets, no crown shade, no wrap, no bent normals, no gloss.
pub fn plain(m: &MaterialParams) -> MaterialParams {
    let bark = [m.bark_red, m.bark_green, m.bark_blue];
    MaterialParams {
        bark_red: bark[0],
        bark_green: bark[1],
        bark_blue: bark[2],
        shoot_red: bark[0],
        shoot_green: bark[1],
        shoot_blue: bark[2],
        mature_red: bark[0],
        mature_green: bark[1],
        mature_blue: bark[2],
        mature_furrow_strength: 0.0,
        furrow_strength: 0.0,
        leaf_front_red: m.leaf_front_red,
        leaf_front_green: m.leaf_front_green,
        leaf_front_blue: m.leaf_front_blue,
        leaf_back_red: m.leaf_back_red,
        leaf_back_green: m.leaf_back_green,
        leaf_back_blue: m.leaf_back_blue,
        hue_range_low: 0.0,
        hue_range_high: 0.0,
        brightness_range_low: 0.0,
        brightness_range_high: 0.0,
        interior_darkening: 0.0,
        canopy_normal: 0.0,
        light_wrap: 0.0,
        diffuse_transmission: 0.0,
        transmission_strength: 0.0,
        leaf_sheen: 0.0,
        crown_shade: 0.0,
        lobe_shade: 0.0,
        cuticle_gloss: 0.0,
        leaf_reflectance: 0.0,
        bark_reflectance: 0.0,
        leaf_form_variation: 0.0,
        leaf_chroma_variation: 0.0,
        ..MaterialParams::default()
    }
}

/// What the four species look like as the sums see them: numbers printed
/// before anything is built on them.
pub fn probe() -> Result<(), String> {
    println!("species age height_m leaves tris/leaf element_m unit area_cm2 blade_cm2 round twigs organ ms");
    for (species, name) in NAMES.iter().enumerate() {
        for age in [25.0, 50.0] {
            let spec = Spec {
                species,
                seed: 1000,
                age,
                pos: Vec3::ZERO,
                yaw: 0.0,
            };
            let start = std::time::Instant::now();
            let (_, tree) = grow(&spec)?;
            let ms = start.elapsed().as_secs_f64() * 1e3;
            let e = &tree.foliage.element;
            let reach = e.positions.iter().map(|p| p.length()).fold(0.0, f64::max);
            let sheet = super::summary::element_sheet(e);
            println!(
                "{name} {age} {:.1} {} {} {reach:.3} {} {:.2} blade {:.2} {:.2} {} {} {ms:.0}",
                tree.bounds.max.y,
                tree.foliage.instances.len(),
                e.indices.len() / 3,
                match e.anatomy.as_ref().map(|a| a.unit) {
                    Some(FoliageUnit::Needle) => "needle",
                    Some(FoliageUnit::Leaf) => "leaf",
                    None => "none",
                },
                sheet.iter().map(|s| s.area).sum::<f64>() * 1e4,
                super::summary::blade_area(e) * 1e4,
                e.section_roundness,
                tree.curve.points.len(),
                tree.organ.as_ref().map_or(0, |o| o.instances.len()),
            );
        }
    }
    Ok(())
}

/// A species' bark: its own colour, that of thin young wood, and that of old
/// wood, which is thick and, for some, low on the tree. The renderer's rule
/// (`wood.wgsl`, `forest_wood.wgsl`).
#[derive(Clone, Copy, Debug)]
pub struct Bark {
    pub own: [f64; 3],
    pub shoot: [f64; 3],
    pub shoot_radius: f64,
    pub old: [f64; 3],
    /// Metres of radius from which it is old, and over how many it turns; and
    /// the same of the height at which it stops. Zero: does not count.
    pub ages: [f64; 4],
}

fn step(from: f64, over: f64, v: f64) -> f64 {
    let t = ((v - from) / over.max(1e-9)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Bark {
    pub fn of(m: &MaterialParams) -> Self {
        Self {
            own: [m.bark_red, m.bark_green, m.bark_blue],
            shoot: [m.shoot_red, m.shoot_green, m.shoot_blue],
            shoot_radius: m.shoot_radius,
            old: [m.mature_red, m.mature_green, m.mature_blue],
            ages: [
                m.mature_radius,
                m.mature_span,
                m.upper_bark_height,
                m.upper_bark_span,
            ],
        }
    }

    /// How much of the wood this thick and this high is young, and how much old.
    pub fn shares(&self, radius: f64, height: f64) -> [f64; 2] {
        let [from, over, top, fades] = self.ages;
        let thick = match from > 0.0 {
            true => step(from, over, radius),
            false => 1.0,
        };
        let low = match top > 0.0 {
            true => 1.0 - step(top, fades, height),
            false => 1.0,
        };
        let old = match from > 0.0 || top > 0.0 {
            true => thick * low,
            false => 0.0,
        };
        let young = match self.shoot_radius > 0.0 {
            true => 1.0 - step(self.shoot_radius, self.shoot_radius, radius),
            false => 0.0,
        };
        [young, old * (1.0 - young)]
    }

    pub fn colour(&self, [young, old]: [f64; 2]) -> [f64; 3] {
        let own = 1.0 - young - old;
        std::array::from_fn(|c| self.own[c] * own + self.shoot[c] * young + self.old[c] * old)
    }
}

/// Of the four species.
pub static BARKS: LazyLock<[Bark; 4]> =
    LazyLock::new(|| std::array::from_fn(|s| Bark::of(&SPECIES[s].parameters().drawn_material())));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pine_is_dark_at_the_foot_and_birch_twigs_are_not_white() {
        let of = |p: Preset| Bark::of(&p.parameters().drawn_material());
        let [birch, beech, pine] = [
            Preset::SilverBirch,
            Preset::EuropeanBeech,
            Preset::ScotsPine,
        ]
        .map(of);
        let red = |b: &Bark, radius, height| b.colour(b.shares(radius, height))[0];
        assert_eq!(red(&pine, 0.2, 1.0), pine.old[0]);
        assert_eq!(red(&pine, 0.2, 9.0), pine.own[0]);
        assert_eq!(red(&birch, 0.01, 9.0), birch.shoot[0]);
        assert_eq!(red(&birch, 0.1, 9.0), birch.own[0]);
        assert_eq!(red(&birch, 0.4, 0.5), birch.old[0]);
        assert_eq!(red(&beech, 0.4, 0.5), beech.own[0]);
    }
}
