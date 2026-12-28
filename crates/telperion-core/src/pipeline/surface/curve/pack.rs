//! A curve point as the GPU reads it: 32 bytes (host decision 8). The
//! centre, radius and distance along are float32; the frame's two unit
//! vectors are octahedral, two 23-bit components each in the low 92 bits of
//! the last three words (max error ~2.4e-7 rad). Quantized 5-bit
//! `sky_visibility` (`0..=31`, step `1/31`) is packed into the spare top 4
//! bits of word 7 plus the unused sign bit of non-negative `radius` (word 3).
//! The twist's phase is the curve's own function of the distance along, so it
//! takes no word.
use super::{encode, Curve, CurvePoint};
use crate::math::Vec3;

/// Words in one packed point.
pub const POINT_WORDS: usize = 8;

/// One packed point.
pub type PackedPoint = [u32; POINT_WORDS];

impl CurvePoint {
    /// This point in 32 bytes.
    pub fn pack(&self) -> PackedPoint {
        let c = self.centre;
        let frame = frame_words(octahedral(self.normal), octahedral(self.binormal));
        let sky =
            crate::pipeline::grow::light::quantize_sky_visibility(f64::from(self.sky_visibility));
        let sky5 = (u32::from(sky) * 31 + 127) / 255;
        let r_bits = if self.radius > 0.0 {
            (self.radius as f32).to_bits() & 0x7FFF_FFFF
        } else {
            0
        };
        [
            (c.x as f32).to_bits(),
            (c.y as f32).to_bits(),
            (c.z as f32).to_bits(),
            r_bits | (((sky5 >> 4) & 1) << 31),
            (self.along as f32).to_bits(),
            frame[0],
            frame[1],
            frame[2] | ((sky5 & 0xF) << 28),
        ]
    }

    /// The point a packed one stands for, widened back to float64.
    pub fn unpack(words: &PackedPoint) -> Self {
        let f = |w: u32| f64::from(f32::from_bits(w));
        let (normal, binormal) = frame_vectors([words[5], words[6], words[7]]);
        let sky5 = (words[7] >> 28) | ((words[3] >> 31) << 4);
        Self {
            centre: Vec3::new(f(words[0]), f(words[1]), f(words[2])),
            radius: f(words[3] & 0x7FFF_FFFF),
            along: f(words[4]),
            normal: unoctahedral(normal),
            binormal: unoctahedral(binormal),
            sky_visibility: sky5 as f32 * (1.0 / 31.0),
        }
    }
}

impl Curve {
    /// Every point packed, in order.
    pub fn packed(&self) -> Vec<PackedPoint> {
        self.points.iter().map(CurvePoint::pack).collect()
    }

    /// The curve as the GPU would read it: each point packed and widened
    /// back, runs, clusters and sections as they are.
    pub fn as_packed(&self) -> Curve {
        Curve {
            points: self
                .points
                .iter()
                .map(|p| CurvePoint::unpack(&p.pack()))
                .collect(),
            ..self.clone()
        }
    }
}

/// Words in one packed cluster, as the GPU passes read it: its first point
/// and count (bit 31 marks an independent stem), its run's first point
/// and count, its flags (1 the run's first
/// cluster, 2 its last, 4 a shaped run, 8 a trunk's run, 16 a surface root
/// run, 32 a run with sites, 64 local relief on shoots or a round section on roots,
/// 128 a fillet, section, site or fillet row index from bit 8), its
/// sphere's centre and reach, its largest radius and six ring-level errors.
/// On filleted clusters word 10 holds the affected span mask in place of
/// the implicit zero error at level zero. Elsewhere it carries the shoot
/// link (one-based bearer span, reversal and living tip bits), or zero.
pub const CLUSTER_WORDS: usize = 16;
/// Floats in one packed section: origin, axis, radial, across, the two
/// corners, the flatness and three rings of reach, rise and scale, padded.
pub const SECTION_FLOATS: usize = 28;

impl Curve {
    /// Every cluster packed for the GPU, in order.
    pub fn packed_clusters(&self) -> Vec<[u32; CLUSTER_WORDS]> {
        let mut out = Vec::with_capacity(self.clusters.len());
        let links = self.shoot_links();
        for (i, c) in self.clusters.iter().enumerate() {
            let run = &self.runs[c.run as usize];
            let first = i == 0 || self.clusters[i - 1].run != c.run;
            let last = self.clusters.get(i + 1).is_none_or(|n| n.run != c.run);
            let mut flags = u32::from(first)
                | (u32::from(last) << 1)
                | (u32::from(run.trunk) << 3)
                | (u32::from(run.root) << 4)
                // Roots never carry cambial sites. Bit 6 marks their round section.
                | (u32::from(run.aerial) << 6)
                | run.section.map_or(0, |s| 4 | (s << 8));
            if run.section.is_none() && !self.sites.is_empty() {
                let offset = self.sites.partition_point(|s| s.first < run.first);
                if self.sites.get(offset).is_some_and(|s| s.first == run.first) {
                    // A 28-float row per site fits the section binding before
                    // its index can reach the 24-bit cluster field.
                    // Only localized
                    // deposits need the short crease subdivision interval.
                    if super::CambialSite::on(&self.sites, run.first)
                        .iter()
                        .any(|s| !s.strand())
                    {
                        flags |= 64;
                    }
                    flags |= 32 | (((self.sections.len() + offset) as u32) << 8);
                }
            }
            if let Some((k, _)) = self.cluster_fillet(c) {
                let index = self.sections.len() + self.sites.len() + super::Fillet::SECTIONS * k;
                flags = (flags & 255) | 128 | ((index as u32) << 8);
            }
            let f = |v: f64| (v as f32).to_bits();
            let relief_run = self.carries_relief(run);
            let mut words = [
                c.first,
                // A cluster has at most 32 points. Bit 28 marks dead wood.
                // Bit 29 marks a run that a
                // cut ended, whose end is a flat face. Bit 31 exempts an independent
                // stem from the plane clearance clamp; bit 30 marks a tube
                // whose mesh may carry the bark's relief.
                c.count
                    | (u32::from(run.dead) << 28)
                    | (u32::from(run.cut) << 29)
                    | (u32::from(relief_run) << 30)
                    | (u32::from(run.independent_stem()) << 31),
                run.first,
                run.count,
                flags,
                f(c.centre.x),
                f(c.centre.y),
                f(c.centre.z),
                f(self.cluster_reach(c)),
                f(c.largest_radius),
                0,
                0,
                0,
                0,
                0,
                0,
            ];
            for (k, e) in c.errors.iter().enumerate() {
                words[10 + k] = e.to_bits();
            }
            // Level zero always retains every point. Use its otherwise
            // constant word as a mask of spans crossing a fillet so the
            // count pass need not bind the section store.
            if let Some((_, f)) = self.cluster_fillet(c) {
                let span = &self.points[c.first as usize..(c.first + c.count) as usize];
                words[10] = span.windows(2).enumerate().fold(0, |m, (k, p)| {
                    m | (u32::from(f.overlaps(p[0].along, p[1].along)) << k)
                });
            }
            if flags & 128 == 0 {
                words[10] = links[c.run as usize];
            } else {
                // 32 stations give at most 31 span bits. Every cluster uses
                // the run’s tip flag when choosing its subdivision level.
                words[10] |= links[c.run as usize] & 0x8000_0000;
            }
            out.push(words);
        }
        out
    }

    /// Every section packed for the GPU, in order.
    pub fn packed_sections(&self) -> Vec<[f32; SECTION_FLOATS]> {
        self.sections
            .iter()
            .map(|s| {
                let mut out = [0.0f32; SECTION_FLOATS];
                let v = [s.origin, s.axis, s.radial, s.across];
                for (k, v) in v.iter().enumerate() {
                    out[3 * k..3 * k + 3].copy_from_slice(&[v.x as f32, v.y as f32, v.z as f32]);
                }
                let c = s.corners;
                out[12..16]
                    .copy_from_slice(&[c[0][0], c[0][1], c[1][0], c[1][1]].map(|v| v as f32));
                out[16] = s.flatness as f32;
                for (k, r) in s.rings.iter().enumerate() {
                    out[17 + 3 * k..20 + 3 * k].copy_from_slice(&[
                        r.reach as f32,
                        r.rise as f32,
                        r.scale as f32,
                    ]);
                }
                out
            })
            .collect()
    }
}

/// Bits in one octahedral component (4 * 23 = 92 bits; top 4 bits of word 7
/// plus the sign bit of word 3 hold 5-bit `sky_visibility`).
const BITS: u32 = 23;
const MASK: u64 = (1 << BITS) - 1;

/// Two vectors' two components each, 23 bits apiece, into the low 92 bits of three words.
fn frame_words(normal: [u32; 2], binormal: [u32; 2]) -> [u32; 3] {
    let low = u64::from(normal[0]) | (u64::from(normal[1]) << BITS);
    let high = u64::from(binormal[0]) | (u64::from(binormal[1]) << BITS);
    let all = u128::from(low) | (u128::from(high) << (2 * BITS));
    [all as u32, (all >> 32) as u32, (all >> 64) as u32]
}

fn frame_vectors(words: [u32; 3]) -> ([u32; 2], [u32; 2]) {
    let all = u128::from(words[0]) | (u128::from(words[1]) << 32) | (u128::from(words[2]) << 64);
    let part = |k: u32| ((all >> (k * BITS)) as u64 & MASK) as u32;
    ([part(0), part(1)], [part(2), part(3)])
}

/// A unit vector folded onto the octahedron and quantised to two snorm23.
fn octahedral(v: Vec3) -> [u32; 2] {
    encode::octahedral(v, BITS).map(|c| c as u32 & MASK as u32)
}

fn unoctahedral(c: [u32; 2]) -> Vec3 {
    // Sign-extend the 23-bit two's complement.
    let d = |w: u32| ((w << (32 - BITS)) as i32) >> (32 - BITS);
    encode::unoctahedral(c.map(d), BITS)
}
