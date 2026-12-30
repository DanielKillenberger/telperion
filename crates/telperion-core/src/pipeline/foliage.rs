//! Owned leaf elements and placements. No wood mesh is needed by this module.
#[cfg(test)]
use crate::math::Transcendental;
#[cfg(feature = "geometry")]
mod bloom;
mod bloom_params;
mod canopy;
pub(super) mod clumping;
mod cluster;
#[cfg(feature = "geometry")]
mod compound;
mod course;
mod cover;
mod crown;
mod element;
#[cfg(feature = "geometry")]
pub(crate) mod fascicle;
#[cfg(feature = "geometry")]
pub(crate) mod frond_axils;
pub(crate) mod joined;
mod lamina;
mod leaflet;
mod levels;
pub(super) mod margin;
mod organs;
pub(super) mod outline;
#[cfg(feature = "geometry")]
mod overlap;
pub(crate) mod packed;
pub(crate) mod pinna;
#[cfg(feature = "geometry")]
mod placement;
pub mod plan;
#[cfg(feature = "geometry")]
mod prefix;
#[cfg(feature = "geometry")]
pub mod prepared;
mod rachis;
mod reference;
mod rest;
mod rosette;
#[cfg(all(test, feature = "geometry"))]
mod scale_spray_tests;
pub(crate) mod shoot;
#[cfg(feature = "geometry")]
mod station;
#[cfg(all(test, feature = "geometry"))]
mod stem_end_tests;
mod steps;
#[cfg(feature = "geometry")]
mod thorn;
#[cfg(test)]
use crate::envelope::{distance_to_profile, Envelope};
use crate::{math::Vec3, Error, Result};
#[cfg(feature = "geometry")]
pub(crate) use bloom::place_stays;
#[cfg(feature = "geometry")]
pub(super) use bloom::RACHIS;
#[cfg(feature = "geometry")]
pub(crate) use bloom::{
    axil, element as bloom_element, place as place_blooms,
    place_full_phenology as place_blooms_full_phenology, place_in as place_blooms_in,
    place_in_full_phenology as place_blooms_in_full_phenology, Axil,
};
#[cfg(feature = "geometry")]
pub use bloom::{
    packing_box as bloom_box, pedicel_line, rachis_line, rachis_low, rachis_triangles, Clusters,
    Develops, OrganPlace, OrganYear, Section, Stage, Stages, Stretch, STAGE_SAMPLES,
};
pub use bloom_params::BloomParams;
pub(crate) use bloom_params::{limb_share, recruited};
/// Every canopy rail `place` judges, with no tree to place against.
pub(crate) use canopy::rows as canopy_rows;
pub use canopy::{CanopyParams, TwigPlacement};
#[cfg(feature = "geometry")]
pub(crate) use compound::{compound, hand};
pub use crown::{blade, establishment, waited, Crown};
pub use element::{build_element, stalk_end, AnatomyGeometry, Element, ElementParams, FoliageUnit};
pub use lamina::LeafShare;
#[cfg(feature = "geometry")]
pub(crate) use leaflet::drawn;
/// A frond's leaflets before any draw, for the suite's gap check (fn-275 R2c).
#[cfg(all(test, feature = "geometry"))]
pub(crate) use leaflet::leaflets;
/// The frond curve, for the suite's contact checks (fn-301 R2).
#[cfg(all(test, feature = "geometry"))]
pub(crate) use leaflet::rachis;
pub use levels::Level;
#[cfg(feature = "geometry")]
pub(crate) use organs::flush;
pub(crate) use organs::{apex, by_shoot};
#[cfg(feature = "geometry")]
pub use overlap::enlarged;
pub use packed::{key, keyed, withered, Leaf, Reference, WITHERED, WORDS};
#[cfg(all(test, feature = "geometry"))]
pub(crate) use placement::leaf_count;
#[cfg(feature = "geometry")]
pub(crate) use placement::place_laid;
#[cfg(all(test, feature = "geometry"))]
pub(crate) use placement::place_on_tracked;
#[cfg(feature = "geometry")]
#[cfg(test)]
pub use placement::{place, place_on_surface};
#[cfg(feature = "geometry")]
pub(crate) use prefix::{order_with_keys, truncate_prefix};
pub(crate) use rachis::{draws as draws_rachis, hang as hang_rachises, rachises, Rachis};
#[cfg(feature = "geometry")]
pub(crate) use reference::Reach;
pub use rest::Wedge;
/// The canopy's own rails, for a pass that reads the canopy rows without
/// placing a leaf: a bad row is refused by the name `place` refuses it by.
pub(crate) use rosette::validate as validate_canopy;
pub(crate) use rosette::{branch_fit, burial, stem_node};
pub use rosette::{frame, rosettes, spiral, Rosette, MAX_FRONDS, MAX_LEAFLETS};
#[cfg(feature = "geometry")]
pub(crate) use station::axis;
pub(crate) use steps::complete;
#[cfg(feature = "geometry")]
pub(in crate::pipeline) use steps::sky::cover;
#[cfg(feature = "geometry")]
pub(crate) use thorn::thorns;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}
impl Bounds {
    pub fn contains(&self, p: Vec3) -> bool {
        p.x >= self.min.x
            && p.y >= self.min.y
            && p.z >= self.min.z
            && p.x <= self.max.x
            && p.y <= self.max.y
            && p.z <= self.max.z
    }
    fn transformed(self, m: &[f32; 16]) -> Self {
        let project = |row: usize, lower: bool| {
            let endpoint = |coefficient: f32, min: f64, max: f64| {
                if (coefficient >= 0.) == lower {
                    min
                } else {
                    max
                }
            };
            m[row] as f64 * endpoint(m[row], self.min.x, self.max.x)
                + m[row + 4] as f64 * endpoint(m[row + 4], self.min.y, self.max.y)
                + m[row + 8] as f64 * endpoint(m[row + 8], self.min.z, self.max.z)
                + m[row + 12] as f64
        };
        Self {
            min: Vec3::new(project(0, true), project(1, true), project(2, true)),
            max: Vec3::new(project(0, false), project(1, false), project(2, false)),
        }
    }
    fn strictly_contains(self, other: Self) -> bool {
        other.min.x > self.min.x
            && other.min.y > self.min.y
            && other.min.z > self.min.z
            && other.max.x < self.max.x
            && other.max.y < self.max.y
            && other.max.z < self.max.z
    }
    fn include(&mut self, p: Vec3) {
        self.min = Vec3::new(
            self.min.x.min(p.x),
            self.min.y.min(p.y),
            self.min.z.min(p.z),
        );
        self.max = Vec3::new(
            self.max.x.max(p.x),
            self.max.y.max(p.y),
            self.max.z.max(p.z),
        );
    }
}
/// The crown's leaves, three words each, and the box their positions are
/// quantised against. Twelve bytes a leaf on the CPU and twelve in the GPU
/// storage buffer: the buffer is the bytes written here.
#[derive(Debug, Clone, PartialEq)]
pub struct Instances {
    pub leaves: Vec<Leaf>,
    pub reference: Reference,
    /// Leaves the limb clumping dropped after placement sized the crown. The
    /// placed count plus this is what the station walk produced, which is the
    /// number a prediction is held to; the length alone is what survived.
    pub thinned: usize,
    /// The share of the full-detail crown these leaves are, each at its
    /// natural size (`Detail::foliage_prefix`); `1.0` for a full crown. A
    /// renderer drawing a prefix of them reads its keep against this.
    pub source_prefix: f32,
    /// How much the full crown's leaves lie over one another: `0` where none
    /// does. `enlarged` reads it.
    pub overlap: f32,
    /// Per-instance volumetric sky visibility quantized to `0..=255`
    /// (`0` = deep sheltered interior, `255` = open sky), in lockstep with
    /// `leaves`. Empty when no volumetric light field was built (treated as `255`).
    pub sky_visibility: Vec<u8>,
    /// UNORM8 petal scale, skin scale, ripeness and emerging stalk share.
    /// Empty for ordinary foliage and unmodified flowers.
    pub development: Vec<[u8; 4]>,
    /// UNORM8 size of a cone's scales and how far they stand open. Empty
    /// where the organ has none (`Element::hinges`).
    pub scales: Vec<[u8; 2]>,
    /// Every transform handed to `push`, kept only in test builds and only
    /// while a test records them, so a round trip can be measured against
    /// what the constructor actually produced rather than against a
    /// constructed case (R2). Unrecorded, a test crown costs what it ships.
    #[cfg(test)]
    pub(crate) unquantised: Vec<[f32; 16]>,
}
#[cfg(test)]
thread_local!(pub(crate) static RECORD_UNQUANTISED: std::cell::Cell<bool> = const {
    std::cell::Cell::new(false)
});
/// What `place` places, with every transform as it was before its rounding.
#[cfg(test)]
pub(crate) fn recorded<T>(place: impl FnOnce() -> T) -> T {
    RECORD_UNQUANTISED.with(|r| r.set(true));
    let placed = place();
    RECORD_UNQUANTISED.with(|r| r.set(false));
    placed
}
impl Default for Instances {
    fn default() -> Self {
        Self::new(Reference::default())
    }
}
/// A place as a leaf's transform holds it.
pub(crate) fn laid_at(at: Vec3) -> [f32; 3] {
    [at.x, at.y, at.z].map(|v| v as f32)
}
/// The point a column-major affine transform carries `p` to. Arithmetic in
/// f64, as everything before storage is.
pub fn transform_point(m: &[f32; 16], p: Vec3) -> Vec3 {
    Vec3::new(
        m[0] as f64 * p.x + m[4] as f64 * p.y + m[8] as f64 * p.z + m[12] as f64,
        m[1] as f64 * p.x + m[5] as f64 * p.y + m[9] as f64 * p.z + m[13] as f64,
        m[2] as f64 * p.x + m[6] as f64 * p.y + m[10] as f64 * p.z + m[14] as f64,
    )
}
impl Instances {
    /// An empty crown quantised against this box.
    pub fn new(reference: Reference) -> Self {
        Self {
            leaves: Vec::new(),
            reference,
            thinned: 0,
            source_prefix: 1.0,
            overlap: 0.0,
            sky_visibility: Vec::new(),
            development: Vec::new(),
            scales: Vec::new(),
            #[cfg(test)]
            unquantised: Vec::new(),
        }
    }
    pub fn len(&self) -> usize {
        self.leaves.len()
    }
    pub fn is_empty(&self) -> bool {
        self.leaves.is_empty()
    }
    /// Stores one transform. The three words are what the crown keeps; the
    /// sixteen floats are a stack temporary the constructor hands over.
    pub fn push(&mut self, m: &[f32; 16]) {
        let leaf = self.reference.pack(m);
        self.leaves.push(leaf);
        if !self.sky_visibility.is_empty() {
            self.sky_visibility.push(255);
        }
        #[cfg(test)]
        if RECORD_UNQUANTISED.with(std::cell::Cell::get) {
            self.unquantised.push(*m);
        }
    }
    /// Stores one transform alongside its quantized volumetric `sky_visibility` (`0..=255`).
    pub fn push_with_sky(&mut self, m: &[f32; 16], sky_vis: u8) {
        if self.sky_visibility.len() < self.leaves.len() {
            self.sky_visibility.resize(self.leaves.len(), 255);
        }
        let leaf = self.reference.pack(m);
        self.leaves.push(leaf);
        self.sky_visibility.push(sky_vis);
        #[cfg(test)]
        if RECORD_UNQUANTISED.with(std::cell::Cell::get) {
            self.unquantised.push(*m);
        }
    }
    /// Decoded volumetric sky visibility in `[0, 1]` for instance `index` (`1.0` if absent).
    pub fn sky_visibility_at(&self, index: usize) -> f32 {
        self.sky_visibility
            .get(index)
            .map_or(1.0, |&v| f32::from(v) * (1.0 / 255.0))
    }
    /// Where leaf `i` was laid, before it was stored (`recorded`).
    #[cfg(test)]
    pub(crate) fn laid(&self, i: usize) -> Vec3 {
        transform_point(&self.unquantised[i], Vec3::ZERO)
    }
    /// Gives every leaf stored from `from` on its `key`, by its number among
    /// those the seat keyed `seat` bears.
    pub(crate) fn key(&mut self, from: usize, seat: u32) {
        for (i, leaf) in self.leaves[from..].iter_mut().enumerate() {
            *leaf = keyed(*leaf, crate::support::placement_key(seat, i as u32));
        }
    }
    /// Marks every leaf stored from `from` on as withered: the same transform,
    /// drawn in the dead colour.
    pub fn wither(&mut self, from: usize) {
        for leaf in &mut self.leaves[from..] {
            leaf[2] |= packed::WITHERED;
        }
    }
    /// Marks stored leaf `at` as withered, and as fallen where `gone`: it
    /// keeps its place and is drawn at no size.
    pub(crate) fn wear(&mut self, at: usize, gone: bool) {
        let leaf = &mut self.leaves[at];
        leaf[2] |= packed::WITHERED;
        if gone {
            leaf[2] &= packed::WITHERED | 0xffff;
        }
    }
    /// What the station walk produced, before the limb clumping thinned it.
    pub fn placed(&self) -> usize {
        self.leaves.len() + self.thinned
    }
    /// The transform one stored leaf stands for.
    pub fn matrix(&self, index: usize) -> [f32; 16] {
        self.reference.unpack(self.leaves[index])
    }
    /// Every stored leaf's transform, rebuilt one at a time. A reader that
    /// wants only where a leaf stands takes `position` and pays for no
    /// rotation.
    pub fn matrices(&self) -> impl Iterator<Item = [f32; 16]> + '_ {
        self.leaves.iter().map(|&leaf| self.reference.unpack(leaf))
    }
    /// Where one stored leaf stands.
    pub fn position(&self, index: usize) -> Vec3 {
        self.reference.position(self.leaves[index])
    }
    /// The box has to be a box: a crown quantised against a reversed or
    /// unmeasurable one decodes to nothing anyone can draw.
    pub fn validate(&self) -> Result<()> {
        if !self.reference.is_finite() {
            return Err(Error::InvalidInput("foliage reference box"));
        }
        if !self.development.is_empty() && self.development.len() != self.len() {
            return Err(Error::InvalidInput("organ development out of step"));
        }
        if !self.scales.is_empty() && self.scales.len() != self.development.len() {
            return Err(Error::InvalidInput("organ scales out of step"));
        }
        if !self.sky_visibility.is_empty() && self.sky_visibility.len() != self.leaves.len() {
            return Err(Error::InvalidInput("foliage sky visibility out of step"));
        }
        Ok(())
    }
    /// CPU reference for a petal or skin vertex in the organ element.
    /// Stalks have their own procedural vertex contract.
    pub fn organ_vertex(&self, element: &Element, instance: usize, vertex: usize) -> Vec3 {
        let hinge = element.hinges.get(vertex);
        let scale = self.scales.get(instance);
        let scale = scale.filter(|_| hinge.is_some_and(|h| h[1] != [0.; 3]));
        let share = |byte: u8| f64::from(byte) / 255.;
        let (factor, open) = match (scale, self.development.get(instance)) {
            (Some(&[size, open]), _) => (share(size), share(open)),
            (_, Some(value)) => {
                let skin = element.coords[2 * vertex] == 2.;
                (share(value[usize::from(skin)]), 1.)
            }
            _ => (1., 1.),
        };
        let at = element.posed(vertex, open) * factor;
        transform_point(&self.matrix(instance), at)
    }

    /// Exact bounds of transformed leaf vertices. For developing organs use
    /// the conservative full element envelope, including the stalks an organ
    /// element lays from each origin (`Element::stalk`); None for empty
    /// foliage.
    pub fn bounds(&self, element: &Element) -> Result<Option<Bounds>> {
        self.validate()?;
        element.validate()?;
        self.bounds_validated(element)
    }

    /// Bounds assuming `self.validate()` and `element.validate()` already passed.
    pub(crate) fn bounds_validated(&self, element: &Element) -> Result<Option<Bounds>> {
        if self.leaves.is_empty() {
            return Ok(None);
        }
        let corners = element.corners();
        let Some(&first) = corners.first() else {
            return Ok(None);
        };
        let mut local = Bounds {
            min: first,
            max: first,
        };
        for &p in &corners[1..] {
            local.include(p);
        }
        let mut bounds: Option<Bounds> = None;
        let include_instance = |m: &[f32; 16], bounds: &mut Option<Bounds>| -> Result<()> {
            for v in &corners {
                let p = transform_point(m, *v);
                if !p.is_finite() || [p.x, p.y, p.z].iter().any(|v| !(*v as f32).is_finite()) {
                    return Err(Error::ResourceLimit("foliage bounds overflow"));
                }
                if let Some(b) = bounds {
                    b.include(p)
                } else {
                    *bounds = Some(Bounds { min: p, max: p })
                }
            }
            Ok(())
        };
        // Seed bounds from the 6 extreme-origin instances first so the main pass
        // rejects interior instances via O(1) enclosure checks instead of scanning
        // every vertex of multi-thousand-vertex composite conifer sprays (fn-385.3).
        if self.leaves.len() > 8 {
            let p0 = self.position(0);
            let mut ext = [0usize; 6];
            let mut lim = [p0.x, p0.x, p0.y, p0.y, p0.z, p0.z];
            for i in 1..self.leaves.len() {
                let p = self.position(i);
                if p.x < lim[0] {
                    lim[0] = p.x;
                    ext[0] = i;
                }
                if p.x > lim[1] {
                    lim[1] = p.x;
                    ext[1] = i;
                }
                if p.y < lim[2] {
                    lim[2] = p.y;
                    ext[2] = i;
                }
                if p.y > lim[3] {
                    lim[3] = p.y;
                    ext[3] = i;
                }
                if p.z < lim[4] {
                    lim[4] = p.z;
                    ext[4] = i;
                }
                if p.z > lim[5] {
                    lim[5] = p.z;
                    ext[5] = i;
                }
            }
            for &idx in &ext {
                include_instance(&self.matrix(idx), &mut bounds)?;
            }
        }
        let reach = corners.iter().fold(0f64, |r, c| r.max(c.length())) * 1.001;
        for i in 0..self.leaves.len() {
            // Most leaves stand deeper in the crown than they are long.
            if let Some(exact) = bounds {
                let (at, reach) = (
                    self.position(i),
                    self.reference.scale(self.leaves[i]) * reach,
                );
                let pad = Vec3::new(reach, reach, reach);
                if exact.strictly_contains(Bounds {
                    min: at - pad,
                    max: at + pad,
                }) {
                    continue;
                }
            }
            let m = self.matrix(i);
            if let Some(exact) = bounds {
                // Signed endpoints and transform_point's sum order enclose every
                // vertex. Strict interior containment preserves extrema, including
                // signed-zero ties; unsafe enclosures use the checked vertex loop.
                let enclosure = local.transformed(&m);
                if [
                    enclosure.min.x,
                    enclosure.min.y,
                    enclosure.min.z,
                    enclosure.max.x,
                    enclosure.max.y,
                    enclosure.max.z,
                ]
                .iter()
                .all(|v| v.is_finite() && (*v as f32).is_finite())
                    && exact.strictly_contains(enclosure)
                {
                    continue;
                }
            }
            include_instance(&m, &mut bounds)?;
        }
        // A flower's stalks, laid from each origin; a leaf has none.
        let stalks = (element.stalk > 0.0).then_some(element.stalk);
        if let (Some(b), Some(reach)) = (&mut bounds, stalks) {
            let pad = Vec3::new(reach, reach, reach);
            for i in 0..self.leaves.len() {
                for p in [self.position(i) - pad, self.position(i) + pad] {
                    if [p.x, p.y, p.z].iter().any(|v| !(*v as f32).is_finite()) {
                        return Err(Error::ResourceLimit("foliage bounds overflow"));
                    }
                    b.include(p);
                }
            }
        }
        Ok(bounds)
    }
}
/// Refuses a crown any leaf of which overflows float32 where it stands:
/// every placed leaf is drawn. The shell's rejection (`cull`) is gone from
/// the pipeline (fn-198 R1, fn-212 R2): at the engine presets' depths it
/// kept every leaf it was handed, the palm's 0.85 included (measured).
pub fn admit(instances: &Instances, element: &Element) -> Result<()> {
    instances.validate()?;
    element.validate()?;
    let extent = element.positions.iter().fold(Vec3::ZERO, |a, p| {
        Vec3::new(a.x.max(p.x.abs()), a.y.max(p.y.abs()), a.z.max(p.z.abs()))
    });
    let reference = instances.reference;
    // No half float reaches past this, so nor does any leaf of a small box.
    let (min, max) = (reference.min, reference.max());
    let far = [min.x, min.y, min.z, max.x, max.y, max.z];
    let far = far.into_iter().fold(0f64, |a, v| a.max(v.abs()));
    if far + 65504. * (extent.x + extent.y + extent.z) <= f32::MAX as f64 {
        return Ok(());
    }
    for &leaf in &instances.leaves {
        let m = reference.unpack(leaf);
        for row in 0..3 {
            let bound = (m[row] as f64).abs() * extent.x
                + (m[row + 4] as f64).abs() * extent.y
                + (m[row + 8] as f64).abs() * extent.z
                + (m[row + 12] as f64).abs();
            // A NaN bound fails too: no vertex of a finite bound overflows.
            if !(bound <= f32::MAX as f64) {
                return Err(Error::ResourceLimit("foliage transform overflow"));
            }
        }
    }
    Ok(())
}

/// Keeps a leaf unless every vertex lies deeper than the shell fraction:
/// the scaffold's suite alone reads it (fn-212 R2).
///
/// Takes the crown it filters and hands the same allocation back with the
/// leaves that stay. A crown of seven million leaves is 470 MB, and a second
/// buffer at the input's own length doubled that whatever the cull dropped;
/// retaining in place leaves one copy resident. Capacity is not shrunk: the
/// vector keeps the block it was handed.
#[cfg(test)]
pub fn cull(
    mut instances: Instances,
    element: &Element,
    envelope: Envelope,
    shell_depth: f64,
) -> Result<Instances> {
    instances.validate()?;
    element.validate()?;
    envelope.validate()?;
    range(shell_depth, 0., 1., "shell depth")?;
    let shell = shell_depth * envelope.max_radius();
    let profile = envelope.profile();
    let extent = element.positions.iter().fold(Vec3::ZERO, |a, p| {
        Vec3::new(a.x.max(p.x.abs()), a.y.max(p.y.abs()), a.z.max(p.z.abs()))
    });
    // `retain` has no way to refuse, so an overflowing leaf is remembered and
    // the whole crown is dropped with the error below. Leaves after it keep
    // their places: the vector is discarded unread on that path.
    let mut overflow = false;
    let reference = instances.reference;
    let has_sky = !instances.sky_visibility.is_empty();
    let mut keep_sky: Vec<bool> = if has_sky {
        Vec::with_capacity(instances.leaves.len())
    } else {
        Vec::new()
    };
    instances.leaves.retain(|&leaf| {
        let keep = (|| {
            if overflow {
                return true;
            }
            let m = reference.unpack(leaf);
            for row in 0..3 {
                let bound = (m[row] as f64).abs() * extent.x
                    + (m[row + 4] as f64).abs() * extent.y
                    + (m[row + 8] as f64).abs() * extent.z
                    + (m[row + 12] as f64).abs();
                if bound > f32::MAX as f64 {
                    overflow = true;
                    return true;
                }
            }
            for v in &element.positions {
                let p = transform_point(&m, *v);
                if !p.is_finite() || [p.x, p.y, p.z].iter().any(|v| !(*v as f32).is_finite()) {
                    overflow = true;
                    return true;
                }
                let r = p.x.hypot_fixed(p.z);
                if envelope.radius_at(p.y) - r <= shell
                    || distance_to_profile(&profile, r, p.y) <= shell
                {
                    return true;
                }
            }
            false
        })();
        if has_sky {
            keep_sky.push(keep);
        }
        keep
    });
    if overflow {
        return Err(Error::ResourceLimit("foliage transform overflow"));
    }
    if has_sky {
        let mut idx = 0usize;
        instances.sky_visibility.retain(|_| {
            let k = keep_sky[idx];
            idx += 1;
            k
        });
    }
    Ok(instances)
}
pub(crate) fn range(v: f64, lo: f64, hi: f64, name: &'static str) -> Result<()> {
    if !v.is_finite() || v < lo || v > hi {
        Err(Error::InvalidInput(name))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod bounds_tests;

/// `axis_x` is `packed::leaf_turn`, a stable signed seed even after neighbours shed.
/// Keep this law in sync with material_math.wgsl. Autumn uses mature sky and sag.
pub fn leaf_senescence(clock: f32, sky: f32, axis_x: f32, retained: f32) -> f32 {
    if persistent(axis_x, retained) {
        return 0.;
    }
    let delay = 0.38 * (1. - sky) + 0.08 * (1. + axis_x);
    ((clock - delay) / 0.46).clamp(0., 1.)
}

// Use the same normalized rotation component (`leaf_turn`) in Rust, WGSL and the UE material.
pub(super) fn persistent(axis_x: f32, retained: f32) -> bool {
    retained >= 1. || (0.5 + 0.5 * axis_x).clamp(0., 1.) < retained
}
