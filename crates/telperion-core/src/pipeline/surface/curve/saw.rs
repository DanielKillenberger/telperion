//! Where a saw's plane stands on the wood it went through. Limbs that touch
//! at a cut end on one plane, seated on the thickest of them as it stands
//! now: the wood has sprung and swayed a little since the cut.
use super::face::onto;
use super::{Bounds, CambialSite, Curve, Vec3};
use crate::math::{ranked, sort_by};
use crate::tree::{CutFace, CutTool, SawPlane};

/// What a saw's plane does to one run: the limb it ends stops on it, and a
/// limb that leaves that one just below keeps under the face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Saw {
    pub run: u32,
    pub plane: SawPlane,
    /// The way the ended limb ran, and where its middle meets the plane.
    pub axis: Vec3,
    pub centre: Vec3,
    pub radius: f64,
    /// The years of the limb the saw ended, or zero on one that leaves it.
    pub years: u32,
    /// The tool, and the number, the middle and the radius its marks are laid
    /// out by: the thickest limb's of all that touch, so one surface goes
    /// through them.
    pub tool: CutTool,
    pub seed: u32,
    pub origin: Vec3,
    pub breadth: f64,
    /// That limb's face, and how far its grain turns round it in a metre, in
    /// radians: what the family says, and the lean of a few degrees no two
    /// stems share.
    pub lead: u32,
    pub twist: f64,
}

impl Saw {
    /// Where `curve_emit.wgsl` draws a place on a limb this face holds down
    /// (`sawn`).
    pub(super) fn hold(&self, at: Vec3) -> Vec3 {
        let SawPlane { normal, offset } = self.plane;
        let out = (at - self.centre).cross(self.axis).length() / self.radius;
        let t = ((out - 0.75) / 0.25).clamp(0.0, 1.0);
        let under = 1.0 - t * t * (3.0 - 2.0 * t);
        let past = normal.dot(at) - offset + 0.1 * self.radius;
        at - normal * (past.max(0.0) * under)
    }

    /// Sets a coarse tube's vertices no further along its limb than the plane,
    /// and the last `end` of them, its ring and its cap there, right on it.
    pub(super) fn stop(&self, positions: &mut [f32], end: usize) {
        let SawPlane { normal, offset } = self.plane;
        let own = positions.len() / 3 - end;
        for (k, at) in positions.chunks_exact_mut(3).enumerate() {
            let place = Vec3::new(at[0].into(), at[1].into(), at[2].into());
            if k >= own || normal.dot(place) > offset {
                let on = onto(place, normal, offset, self.axis);
                at.copy_from_slice(&[on.x as f32, on.y as f32, on.z as f32]);
            }
        }
    }

    /// How much further along this limb than along one that ran `lead` what a
    /// blade left lies, to stand as high off the plane: one surface goes
    /// through both, however they lean.
    fn rise(&self, lead: Vec3) -> f64 {
        let along = |axis: Vec3| self.plane.normal.dot(axis).max(FLATTEST);
        along(lead) / along(self.axis)
    }
}

/// The least cosine between a limb and the way its face looks. A limb that
/// runs flatter to the saw than this ends as much askew as this, since its
/// face would else have no end.
pub(super) const FLATTEST: f64 = 0.2;

/// A face with what it is seated by.
struct End {
    plane: SawPlane,
    centre: Vec3,
    axis: Vec3,
    radius: f64,
}

impl End {
    /// How far the face reaches from the limb's middle.
    fn reach(&self) -> f64 {
        self.radius / self.plane.normal.dot(self.axis).max(FLATTEST)
    }

    fn touches(&self, other: &Self) -> bool {
        self.plane == other.plane
            && self.centre.distance(other.centre) < self.reach() + other.reach()
    }
}

/// `normal`, turned towards `axis` where the two stand too far apart.
fn within(normal: Vec3, axis: Vec3) -> Vec3 {
    let cosine = normal.dot(axis);
    if cosine >= FLATTEST {
        return normal;
    }
    let aside = (normal - axis * cosine).normalized();
    aside * (1.0 - FLATTEST * FLATTEST).sqrt() + axis * FLATTEST
}

/// The part of `bounds` a sawn limb's end can lie in: none of it stands past
/// the plane by more than its tool's marks, which lean out as they rise.
fn below(bounds: Bounds, saw: &Saw) -> Bounds {
    let SawPlane { normal, offset } = saw.plane;
    let most = offset + 1.25 * saw.tool.relief(saw.breadth);
    let (n, mut min, mut max) = (
        [normal.x, normal.y, normal.z],
        [bounds.min.x, bounds.min.y, bounds.min.z],
        [bounds.max.x, bounds.max.y, bounds.max.z],
    );
    let least = |k: usize| (n[k] * min[k]).min(n[k] * max[k]);
    let all: f64 = (0..3).map(least).sum();
    let ends = [0, 1, 2].map(|k| (most - all + least(k)) / n[k]);
    for (k, end) in ends.into_iter().enumerate() {
        if n[k] > 1e-6 {
            max[k] = max[k].min(end).max(min[k]);
        } else if n[k] < -1e-6 {
            min[k] = min[k].max(end).min(max[k]);
        }
    }
    Bounds {
        min: Vec3::new(min[0], min[1], min[2]),
        max: Vec3::new(max[0], max[1], max[2]),
    }
}

/// The ends that touch, as the least index of each group.
fn groups(ends: &[End]) -> Vec<usize> {
    let mut group: Vec<usize> = (0..ends.len()).collect();
    let least = |i: usize| ends[i].centre.x - ends[i].reach();
    let order = ranked((0..ends.len()).map(|i| (least(i), i)));
    for (k, &i) in order.iter().enumerate() {
        let most = ends[i].centre.x + ends[i].reach();
        for &j in order[k + 1..].iter().take_while(|&&j| least(j) <= most) {
            if ends[i].touches(&ends[j]) {
                let (a, b) = (root(&group, i), root(&group, j));
                group[a.max(b)] = a.min(b);
            }
        }
    }
    (0..ends.len()).map(|i| root(&group, i)).collect()
}

fn root(group: &[usize], mut i: usize) -> usize {
    while group[i] != i {
        i = group[i];
    }
    i
}

impl Curve {
    /// The limb a face ends: its last point and the way it runs there.
    pub fn sawn_end(&self, face: &CutFace) -> (Vec3, Vec3) {
        let run = &self.runs[face.at as usize];
        let last = (run.first + run.count - 1) as usize;
        let end = self.points[last].centre;
        (end, (end - self.points[last - 1].centre).normalized())
    }

    /// The face `saw` left, if it ended its limb there.
    pub fn face_of(&self, saw: &Saw) -> Option<&CutFace> {
        let k = self.faces.binary_search_by_key(&saw.run, |face| face.at);
        self.faces.get(k.ok()?).filter(|_| saw.years > 0)
    }

    /// The saw that left limb `run` a flat face.
    pub(super) fn flat_end(&self, run: u32) -> Option<&Saw> {
        let saw = self.saws.binary_search_by_key(&run, |saw| saw.run);
        let saw = saw.ok().map(|k| &self.saws[k])?;
        self.face_of(saw).filter(|f| f.is_flat()).map(|_| saw)
    }

    fn twist(&self, face: usize, radius: f64) -> f64 {
        use crate::pipeline::surface::fluting::MAX_SPIRAL_TURNS;
        let face = &self.faces[face];
        let tall = self.points.iter().map(|p| p.centre.y).fold(1.0, f64::max);
        let dice = f64::from(crate::tree::mix32(face.seed) % 1000) / 1000.0;
        let lean = if dice < 0.5 { dice - 0.8 } else { dice - 0.2 } * 0.28;
        std::f64::consts::TAU * MAX_SPIRAL_TURNS * face.grain.spiral / tall + lean / radius
    }

    /// How much further along its limb than along the thickest it touches the
    /// marks of `saw` lie: one for the thickest.
    pub(super) fn rise(&self, saw: &Saw) -> f64 {
        let lead = self.faces[saw.lead as usize].at;
        let lead = self.saws.binary_search_by_key(&lead, |saw| saw.run);
        lead.map_or(1.0, |k| saw.rise(self.saws[k].axis))
    }

    /// How far a face stands from the last ring of the limb it ends, by its
    /// slant and its tool's marks, and the box round it.
    pub(super) fn face_box(&self, saw: &Saw, rise: f64) -> (f64, Bounds) {
        let run = &self.runs[saw.run as usize];
        let last = &self.points[(run.first + run.count - 1) as usize];
        let cosine = saw.plane.normal.dot(saw.axis);
        let slant = saw.radius * (1.0 - cosine * cosine).max(0.0).sqrt() / cosine;
        let off = saw.centre.distance(last.centre);
        let more = slant + off + saw.tool.relief_along(saw.breadth, rise.max(1.0));
        let ring = self.ring_box(run, CambialSite::on(&self.sites, run.first), last);
        let all = Vec3::new(more, more, more);
        let face = Bounds {
            min: ring.min - all,
            max: ring.max + all,
        };
        (more, face)
    }

    /// Seats every face's plane, and widens what bounds its limb's end by the
    /// face: the limb's last cluster, or the box of the runs too thin for one.
    /// A curve without its tables has neither, and `bounds` adds the face.
    pub(super) fn seat_saws(&mut self) {
        let end = |face: &CutFace| {
            let (centre, axis) = self.sawn_end(face);
            let run = &self.runs[face.at as usize];
            End {
                plane: face.plane,
                centre,
                axis,
                radius: self.points[(run.first + run.count - 1) as usize].radius,
            }
        };
        let ends: Vec<End> = self.faces.iter().map(end).collect();
        let group = groups(&ends);
        let mut thickest: Vec<usize> = (0..ends.len()).collect();
        for (i, &g) in group.iter().enumerate() {
            if ends[i].radius > ends[thickest[g]].radius {
                thickest[g] = i;
            }
        }
        for (i, end) in ends.iter().enumerate() {
            let shared = end.plane.normal;
            let lead = thickest[group[i]];
            let (origin, breadth) = (ends[lead].centre, ends[lead].radius);
            let (tool, seed) = (self.faces[lead].tool, self.faces[lead].seed);
            let normal = within(shared, end.axis);
            let on = if normal == shared { origin } else { end.centre };
            let offset = normal.dot(on);
            let plane = SawPlane { normal, offset };
            let cosine = normal.dot(end.axis);
            self.faces[i].plane = plane;
            self.saws.push(Saw {
                run: self.faces[i].at,
                plane,
                axis: end.axis,
                centre: end.centre + end.axis * ((offset - normal.dot(end.centre)) / cosine),
                radius: end.radius,
                years: self.faces[i].rings.len() as u32,
                tool,
                seed,
                origin,
                breadth,
                lead: lead as u32,
                twist: self.twist(lead, breadth),
            });
            let (more, face) = self.face_box(&self.saws[i], self.saws[i].rise(ends[lead].axis));
            let run = self.faces[i].at;
            let last = self.clusters.partition_point(|c| c.run <= run);
            let own = self.clusters[..last].last_mut().filter(|c| c.run == run);
            if let Some(cluster) = own {
                cluster.reach += more;
                let saw = &self.saws[i];
                cluster.bounds = below(cluster.bounds.with(face), saw);
            } else if let Some(thin) = &mut self.unclustered {
                *thin = thin.with(below(face, &self.saws[i]));
            }
        }
        self.tuck_under();
    }

    /// How far the face of `saw` reaches over a limb that leaves it by
    /// `points`: a flute or a root's own buttress stands out past the radius.
    fn reach_over(&self, saw: &Saw, points: &[super::CurvePoint]) -> f64 {
        const ROUND: usize = 64;
        let aside = |p: Vec3| {
            let from = p - saw.centre;
            from - saw.axis * from.dot(saw.axis)
        };
        let ring = self.end_ring(saw.run, ROUND).into_iter().map(aside);
        let over = |edge: Vec3| {
            let covers = |p: &super::CurvePoint| {
                let at = aside(p.centre);
                at.length() < edge.length() + p.radius
                    && at.normalized().dot(edge.normalized()) > 0.9
            };
            points.iter().any(covers)
        };
        let reaches = ring.filter(|&edge| over(edge)).map(|edge| edge.length());
        reaches.fold(saw.radius, f64::max)
    }

    /// The face that holds limb `run` down.
    pub(super) fn holder(&self, run: u32) -> Option<&Saw> {
        let saw = self.saws.binary_search_by_key(&run, |saw| saw.run);
        saw.ok().map(|k| &self.saws[k]).filter(|saw| saw.years == 0)
    }

    /// True where a face holds limb `run` down.
    pub(super) fn held(&self, run: u32) -> bool {
        self.holder(run).is_some()
    }

    /// The box round a limb the face of `saw` holds down, each ring where it
    /// is drawn.
    pub(super) fn held_box(&self, saw: &Saw) -> Option<Bounds> {
        let rings = 0..self.runs[saw.run as usize].count;
        let places = rings.flat_map(|k| self.ring_at(saw.run, k, 32));
        let at = places
            .map(|at| saw.hold(at))
            .map(|at| Bounds { min: at, max: at });
        at.reduce(Bounds::with)
    }

    /// Finds the limbs that leave a sawn one so close below its face that
    /// they would swell through it.
    fn tuck_under(&mut self) {
        let ended = std::mem::take(&mut self.saws);
        let saw_of = |run: u32| ended.binary_search_by_key(&run, |saw| saw.run).ok();
        let leaves = |(run, limb): (usize, &super::CurveRun)| {
            let run = run as u32;
            let saw = ended[saw_of(limb.parent)?];
            let swells = |p: &super::CurvePoint| {
                let up = saw.plane.normal.dot(p.centre) - saw.plane.offset;
                let from = p.centre - saw.centre;
                let aside = from - saw.axis * from.dot(saw.axis);
                // A bark's ridges stand up to a third out from its limb.
                aside.length() < saw.radius + p.radius && up + 1.3 * p.radius > 0.0
            };
            let points = &self.points[limb.first as usize..][..limb.count as usize];
            let under = saw_of(run).is_none() && points.iter().any(swells);
            under.then(|| Saw {
                run,
                years: 0,
                radius: self.reach_over(&saw, points),
                ..saw
            })
        };
        let under: Vec<Saw> = self.runs.iter().enumerate().filter_map(leaves).collect();
        self.saws = [ended, under].concat();
        sort_by(&mut self.saws, |a, b| a.run.cmp(&b.run));
    }
}

#[cfg(test)]
mod tests;
