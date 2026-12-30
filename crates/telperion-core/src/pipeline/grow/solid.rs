//! Convex solids about a tree: what stands between it and the sky
//! (`Occluder`), where it grows, and the region a cut removes (fn-16), where
//! it is drawn (`setting`).
use super::{
    light::CELL,
    rng::{dot, norm, V3},
};
use crate::math::Transcendental;
#[cfg(feature = "geometry")]
use crate::{math::Vec3, tree::SawPlane};

/// A line within about this angle of a face, in radians, runs beside it and
/// never crosses. A sky ray due north carries an east component of 6e-17,
/// not 0, and would else enter a wall to its east 5e16 m away and never leave.
const PARALLEL: f64 = 1e-12;

/// A vector's largest component: its size to within a factor of √3, with no
/// square to overflow or vanish.
fn extent(v: V3) -> f64 {
    v.iter().fold(0., |most, c| most.max(c.abs()))
}

/// One bounding plane. The solid keeps the points `p` with `normal · p <= offset`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
struct Face {
    normal: V3,
    offset: f64,
}

/// A convex region: the points behind every one of its faces. One face is a
/// half-space, six a box. It is held in the receiving tree's local axes
/// (metres, Z up), as `CrownSummary` is.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Solid {
    faces: Vec<Face>,
}

/// A world [x, y, z] offset or direction (Y up) in the growth frame of a
/// tree turned by `yaw`, as `ExternalCanopy::from_world` turns a neighbour.
fn to_growth(v: [f64; 3], yaw: f64) -> V3 {
    let (s, c) = (yaw.sin_fixed(), yaw.cos_fixed());
    [v[0] * c - v[2] * s, -v[0] * s - v[2] * c, v[1]]
}

impl Solid {
    /// The region behind every plane, each given as a world point on it and
    /// its outward normal. World is [x, y, z] in metres, Y up. The tree
    /// stands at `self_pos`, turned by `self_yaw` radians, positive turning
    /// world +X towards -Z.
    pub fn from_world(self_pos: [f64; 3], self_yaw: f64, planes: &[([f64; 3], [f64; 3])]) -> Self {
        let faces = planes
            .iter()
            .map(|&(point, outward)| {
                let normal = to_growth(outward, self_yaw);
                let at = to_growth(std::array::from_fn(|a| point[a] - self_pos[a]), self_yaw);
                Face {
                    normal,
                    offset: dot(normal, at),
                }
            })
            .collect();
        Self { faces }
    }

    /// A box at world `center` reaching `half` either way along its own
    /// [x, y, z] axes, whatever the sign, turned by `yaw` about world Y as a
    /// tree is.
    pub fn cuboid(
        self_pos: [f64; 3],
        self_yaw: f64,
        center: [f64; 3],
        half: [f64; 3],
        yaw: f64,
    ) -> Self {
        let (s, c) = (yaw.sin_fixed(), yaw.cos_fixed());
        let axes = [[c, 0., -s], [0., 1., 0.], [s, 0., c]];
        let planes: Vec<_> = (0..6)
            .map(|k| {
                let sign = if k % 2 == 0 { 1. } else { -1. };
                let outward = axes[k / 2].map(|v| v * sign);
                let point = std::array::from_fn(|a| center[a] + outward[a] * half[k / 2].abs());
                (point, outward)
            })
            .collect();
        Self::from_world(self_pos, self_yaw, &planes)
    }

    /// Returns the solid's bounding planes as `(point, outward_normal)` pairs in
    /// the tree's local Y-up metres frame (`self_pos = [0; 3], self_yaw = 0`).
    pub fn local_world_planes(&self) -> Vec<([f64; 3], [f64; 3])> {
        self.faces
            .iter()
            .map(|f| {
                let n2 = dot(f.normal, f.normal);
                let scale = if n2 != 0.0 { f.offset / n2 } else { 0.0 };
                let pt_g = [
                    f.normal[0] * scale,
                    f.normal[1] * scale,
                    f.normal[2] * scale,
                ];
                let to_y_up = |g: V3| [g[0], g[2], -g[1]];
                (to_y_up(pt_g), to_y_up(f.normal))
            })
            .collect()
    }

    /// Refused as `what` when it has no face, a non-finite number or a zero normal.
    pub(crate) fn validate(&self, what: &'static str) -> crate::Result<()> {
        let sound = |f: &Face| {
            f.offset.is_finite() && f.normal.iter().all(|v| v.is_finite()) && f.normal != [0.; 3]
        };
        if self.faces.is_empty() || !self.faces.iter().all(sound) {
            return Err(crate::Error::InvalidInput(what));
        }
        Ok(())
    }

    /// The stretch `[t0, t1]` of `a + t * u`, `0 <= t <= reach`, inside the solid.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    fn span(&self, a: V3, u: V3, reach: f64) -> Option<(f64, f64)> {
        let (mut t0, mut t1) = (0.0f64, reach);
        let beside = PARALLEL * extent(u);
        for f in &self.faces {
            let side = f.offset - dot(f.normal, a);
            let rate = dot(f.normal, u);
            if rate.abs() <= beside * extent(f.normal) {
                if side < 0. {
                    return None;
                }
            } else if rate > 0. {
                t1 = t1.min(side / rate);
            } else {
                t0 = t0.max(side / rate);
            }
        }
        (t0 <= t1).then_some((t0, t1))
    }

    pub(super) fn contains(&self, p: V3) -> bool {
        self.span(p, [0.; 3], 0.).is_some()
    }

    /// Metres of the unit `ray` from `p` that lie inside; infinite where it never leaves.
    pub(super) fn chord(&self, p: V3, ray: V3) -> f64 {
        self.span(p, ray, f64::INFINITY)
            .map_or(0., |(t0, t1)| t1 - t0)
    }

    /// The face nearest to `p`: its unit normal into the solid, and its
    /// distance along that.
    pub(super) fn nearest_face(&self, p: V3) -> (V3, f64) {
        let unit = |f: &Face| {
            let size = norm(f.normal);
            (f.normal.map(|v| -v / size), -f.offset / size)
        };
        let away = |&(n, offset): &(V3, f64)| (dot(n, p) - offset).abs();
        (self.faces.iter().map(unit))
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .expect("a solid has a face")
    }

    /// Where the segment from `a` to `b` first enters, as its share of the way.
    pub(super) fn first_inside(&self, a: V3, b: V3) -> Option<f64> {
        let u = std::array::from_fn(|k| b[k] - a[k]);
        self.span(a, u, 1.).map(|(t0, _)| t0)
    }

    /// Where the way from `a` to `b`, in the tree's own frame with Y up, first
    /// enters, as its share, and the face it enters by, facing in.
    #[cfg(feature = "geometry")]
    pub(crate) fn entered(&self, a: Vec3, b: Vec3) -> Option<(f64, SawPlane)> {
        let [a, b] = [a, b].map(|v| to_growth([v.x, v.y, v.z], 0.0));
        let share = self.first_inside(a, b)?;
        let (n, offset) = self.nearest_face(std::array::from_fn(|k| a[k] + (b[k] - a[k]) * share));
        let normal = Vec3::new(n[0], n[2], -n[1]);
        Some((share, SawPlane { normal, offset }))
    }

    /// How far along a line that starts at a limb's foot it is out of the solid
    /// for good, where it starts inside and is out within `reach` metres; else
    /// its start. The foot stands within the bearer, a little beside the
    /// bearer's own line, so a cut that only grazes it there takes no limb.
    #[cfg(feature = "geometry")]
    pub(crate) fn past_foot(&self, mut line: impl Iterator<Item = (Vec3, f64)>, reach: f64) -> f64 {
        let Some((mut a, foot)) = line.next() else {
            return 0.0;
        };
        let mut from = foot;
        for (b, along) in line {
            let [p, q] = [a, b].map(|v| to_growth([v.x, v.y, v.z], 0.0));
            let on = self.span(p, std::array::from_fn(|k| q[k] - p[k]), 1.);
            let Some((_, out)) = on.filter(|on| on.0 == 0.) else {
                return from;
            };
            if from + (along - from) * out > foot + reach {
                return foot;
            }
            if out < 1. {
                return along;
            }
            (a, from) = (b, along);
        }
        foot
    }

    /// Whether all of `points`, and all within `reach` of them, stand on the
    /// outer side of one face.
    pub(super) fn clears(&self, points: &[V3], reach: f64) -> bool {
        self.faces.iter().any(|f| {
            let least = f.offset + reach * norm(f.normal);
            points.iter().all(|&p| dot(f.normal, p) > least)
        })
    }

    /// How far a segment that starts inside goes before it is out.
    pub(super) fn first_way(&self, a: V3, b: V3) -> f64 {
        let u: V3 = std::array::from_fn(|k| b[k] - a[k]);
        self.span(a, u, 1.).map_or(0.0, |(_, out)| out * norm(u))
    }

    /// `first_inside`, for a segment that goes in: one that only touches the
    /// solid at its start, or with less than `spare` metres at its end, stays
    /// out.
    pub(super) fn first_entered(&self, a: V3, b: V3, spare: f64) -> Option<f64> {
        let u: V3 = std::array::from_fn(|k| b[k] - a[k]);
        let (t0, t1) = self.span(a, u, 1.)?;
        let (past, least) = if t0 > 0. {
            (1. - t0, spare)
        } else {
            (t1, crate::pipeline::SLIVER_M)
        };
        (past * norm(u) >= least).then_some(t0)
    }
}

/// A solid obstacle to the sky's light.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Occluder {
    pub solid: Solid,
    /// Optical depth per metre of sky ray inside the solid, as a canopy's
    /// extinction times its leaf area density. `f64::INFINITY` is opaque.
    #[cfg_attr(feature = "json", serde(with = "opaque_as_null"))]
    pub attenuation: f64,
}

impl Occluder {
    /// Refused where it is unsound, or opaque around the tree's root collar.
    pub(super) fn check(&self, collar: V3) -> crate::Result<()> {
        self.solid.validate("occluder")?;
        if self.attenuation.is_nan() || self.attenuation < 0. {
            return Err(crate::Error::InvalidInput("occluder"));
        }
        if self.blocks(collar) {
            return Err(crate::Error::InvalidInput(
                "occluder encloses the tree's base",
            ));
        }
        Ok(())
    }

    /// True inside an opaque solid, where no sky is seen at all.
    pub(super) fn blocks(&self, p: V3) -> bool {
        self.attenuation == f64::INFINITY && self.solid.contains(p)
    }

    /// Adds this solid's optical depth along `ray` to a horizontal lattice
    /// slice whose first node stands at `origin`, as `ExternalCanopy::add_depth`.
    pub(super) fn add_depth(&self, depth: &mut [f32], nx: usize, origin: V3, ray: V3) {
        if self.attenuation == 0. {
            return;
        }
        for (j, row) in depth.chunks_exact_mut(nx).enumerate() {
            let y = origin[1] + j as f64 * CELL;
            for (i, cell) in row.iter_mut().enumerate() {
                let chord = self
                    .solid
                    .chord([origin[0] + i as f64 * CELL, y, origin[2]], ray);
                if chord > 0. {
                    *cell += (self.attenuation * chord) as f32;
                }
            }
        }
    }
}

/// JSON has no infinity: an opaque attenuation is written as `null`. No
/// other number JSON cannot state is written, since it would read back opaque.
#[cfg(feature = "json")]
mod opaque_as_null {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
        if v.is_nan() || *v == f64::NEG_INFINITY {
            return Err(serde::ser::Error::custom("occluder"));
        }
        v.is_finite().then_some(*v).serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
        Ok(Option::<f64>::deserialize(d)?.unwrap_or(f64::INFINITY))
    }
}
