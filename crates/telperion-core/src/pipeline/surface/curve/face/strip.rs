//! What closes a face to bark that was meshed before it was cut: the strip
//! between the face's own edge and the bark's end.
use super::{CutShape, FaceMesh, FaceVertex, Vec3};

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
    out.sort_by(|a, b| length(b).total_cmp(&length(a)));
    out
}

fn place(v: &FaceVertex) -> Vec3 {
    let [x, y, z] = v.position.map(f64::from);
    Vec3::new(x, y, z)
}

impl CutShape {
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
        let mut rounds = rounds(edge).into_iter().filter(|round| round.len() > 2);
        if let Some(round) = rounds.next() {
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
    /// as its rings do, and `round`.
    fn fill(&self, out: &mut FaceMesh, inner: &[u32], mut round: Vec<Vec3>) {
        let turns = (0..round.len()).map(|k| {
            let [a, b] = [round[k], round[(k + 1) % round.len()]];
            (a - round[0]).cross(b - round[0])
        });
        if turns
            .fold(Vec3::ZERO, |sum, turn| sum + turn)
            .dot(self.axis)
            < 0.0
        {
            round.reverse();
        }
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
