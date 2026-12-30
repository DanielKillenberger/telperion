//! What closes a face to bark that was meshed before it was cut: the strip
//! between the face's own edge and the bark's end.
use super::{CutShape, FaceMesh, FaceVertex, Vec3};
use crate::math::sort_by;

/// Ends of the bark's pieces closer than this are one point.
const SAME: f64 = 1e-6;

/// `pieces` end to end, the longest way round first.
fn rounds(pieces: &[[Vec3; 2]]) -> Vec<Vec<Vec3>> {
    let mut left = pieces.to_vec();
    let mut out: Vec<Vec<Vec3>> = Vec::new();
    while let Some([first, mut end]) = left.pop() {
        let mut round = vec![first];
        while let Some(k) = left.iter().position(|p| p[0].distance(end) < SAME) {
            round.push(end);
            end = left.swap_remove(k)[1];
        }
        if end.distance(first) >= SAME {
            round.push(end);
        }
        round.dedup_by(|a, b| a.distance(*b) < SAME);
        out.push(round);
    }
    let length = |round: &[Vec3]| round.windows(2).map(|p| p[0].distance(p[1])).sum::<f64>();
    sort_by(&mut out, |a, b| length(b).total_cmp(&length(a)));
    out
}

pub(super) fn place(v: &FaceVertex) -> Vec3 {
    let [x, y, z] = v.position.map(f64::from);
    Vec3::new(x, y, z)
}

/// Whether `round` goes the other way than the rings of a limb along `axis`.
fn backward(round: &[Vec3], axis: Vec3) -> bool {
    let start = round[0];
    let turns = round.windows(2);
    let turns = turns.map(|p| (p[0] - start).cross(p[1] - start).dot(axis));
    turns.sum::<f64>() < 0.0
}

/// The way round `round`, back to its start.
pub(super) fn sides(round: &[Vec3]) -> impl Iterator<Item = [Vec3; 2]> + '_ {
    let next = round.iter().cycle().skip(1);
    round.iter().zip(next).map(|(&a, &b)| [a, b])
}

fn length(round: &[Vec3]) -> f64 {
    sides(round).map(|[a, b]| a.distance(b)).sum()
}

impl CutShape {
    /// Keeps the face within the bark whose end is `edge`. A limb that lies
    /// almost along the plane is over long before its last ring, moved along
    /// it, comes to the plane: a palm's old leaf bases under a level cut. True
    /// where that changed the face.
    pub fn fit(&mut self, edge: &[[Vec3; 2]]) -> bool {
        /// Bark goes a longer way round than the outline, which lacks its relief.
        const LONGER: f64 = 1.1;
        /// The outline lies this much inside the bark's end.
        const INSIDE: f64 = 0.97;
        let round = rounds(edge).into_iter().find(|round| round.len() > 2);
        // The bark's end has the tool's relief, which the face adds to its outline.
        let round = round.map(|mut round| {
            round.iter_mut().for_each(|at| *at = self.level(*at));
            round.dedup_by(|a, b| a.distance(*b) < SAME);
            round
        });
        let round = round.filter(|r| r.len() > 2);
        let Some(mut round) = round.filter(|r| length(&self.outline) > LONGER * length(r)) else {
            return false;
        };
        if backward(&round, self.axis) {
            round.reverse();
        }
        let whole = length(&round);
        let middles = sides(&round).map(|[a, b]| (a + b) * (0.5 * a.distance(b)));
        self.centre = middles.fold(Vec3::ZERO, |sum, at| sum + at) / whole;
        let count = self.outline.len();
        let mut sides = sides(&round);
        let ([mut a, mut b], mut gone) = (sides.next().unwrap_or_default(), 0.0);
        for (k, out) in self.outline.iter_mut().enumerate() {
            let at = whole * k as f64 / count as f64;
            while at > gone + a.distance(b) {
                let Some(next) = sides.next() else { break };
                gone += a.distance(b);
                [a, b] = next;
            }
            let share = (at - gone) / a.distance(b);
            let on = a + (b - a) * share;
            *out = self.centre + (on - self.centre) * INSIDE;
        }
        self.around = self.longest(count) * count as f64;
        true
    }

    /// The face's `mesh` with the strip between its edge and the bark's, whose
    /// end is `edge`: pieces of the way round, in any order, each turned as its
    /// triangle is.
    pub fn joined(&self, mesh: &FaceMesh, edge: &[[Vec3; 2]]) -> FaceMesh {
        let mut out = mesh.clone();
        if out.vertices.is_empty() {
            out.vertices.push(self.middle());
            out.ring = 1;
        }
        let inner: Vec<u32> = (0..out.ring as u32).collect();
        let mut rounds = rounds(edge);
        rounds.retain(|round| round.len() > 2);
        // The way round the limb tells for all: round a dip in the bark's end the
        // pieces go the other way, and so does what closes it.
        if rounds.first().is_some_and(|r| backward(r, self.axis)) {
            rounds.iter_mut().for_each(|round| round.reverse());
        }
        let mut rounds = rounds.into_iter();
        if let Some(round) = rounds.next() {
            if out.ring > 1 {
                self.tuck(&mut out, &round);
            }
            self.fill(&mut out, &inner, round);
        }
        // Bark the cut went through twice is closed there by a point.
        for round in rounds {
            let mut middle = self.middle();
            let sum = round.iter().fold(Vec3::ZERO, |sum, &at| sum + at);
            let at = sum / round.len() as f64;
            middle.position = [at.x, at.y, at.z].map(|v| v as f32);
            out.vertices.push(middle);
            let inner = [out.vertices.len() as u32 - 1];
            self.fill(&mut out, &inner, round);
        }
        out
    }

    /// Triangles between the points `inner` of `out`, which go round the limb
    /// as its rings do, and `round`, which goes the same way.
    fn fill(&self, out: &mut FaceMesh, inner: &[u32], mut round: Vec<Vec3>) {
        let from = place(&out.vertices[inner[0] as usize]);
        let nearest = (0..round.len())
            .min_by(|&a, &b| round[a].distance(from).total_cmp(&round[b].distance(from)));
        round.rotate_left(nearest.unwrap_or(0));
        let normal = [self.normal.x, self.normal.y, self.normal.z].map(|v| v as f32);
        let first = out.vertices.len() as u32;
        let (n, m) = (inner.len(), round.len());
        let (mut i, mut j) = (0, 0);
        let vertex = |out: &FaceMesh, i: usize, j: usize| FaceVertex {
            position: [round[j].x, round[j].y, round[j].z].map(|v| v as f32),
            normal,
            share: 1.0,
            ..out.vertices[inner[i % n] as usize]
        };
        let start = vertex(out, 0, 0);
        out.vertices.push(start);
        while (n > 1 && i < n) || j < m {
            let [a, b] = [inner[i % n], first + (j % m) as u32];
            let (next, after) = (inner[(i + 1) % n], (j + 1) % m);
            // On by the shorter of the two ways across.
            let inward = place(&out.vertices[next as usize]).distance(round[j % m]);
            let outward = place(&out.vertices[a as usize]).distance(round[after]);
            if j < m && (n == 1 || i >= n || outward <= inward) {
                if after > 0 {
                    let vertex = vertex(out, i, after);
                    out.vertices.push(vertex);
                }
                out.indices.extend([a, b, first + after as u32]);
                j += 1;
            } else {
                out.indices.extend([a, b, next]);
                i += 1;
            }
        }
    }
}
