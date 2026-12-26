//! Picking the wood a cut acts on (studio-environment-and-pruning R8). A
//! pointer's ray meets the tree as it is drawn: after the conversion's
//! rosette establishment, supernatural scale and writhe. A cut tests the
//! summer pose the grower holds, before all three. So the ray is met against
//! the drawn wood and answered with the place on the grower's own wood that
//! the drawn place was converted from.
use super::GrowthSession;
use crate::{math::Vec3, pipeline, Error, Result};

/// Where a ray met a growing tree's summer wood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WoodHit {
    /// The arena segment met, and how far along it, 0 at its base to 1.
    pub segment: u32,
    pub fraction: f64,
    /// The place on the drawn centreline, world metres, Y up.
    pub drawn: [f64; 3],
    /// The same place on the wood the grower holds, in the world frame a
    /// cut's region is stated in (`Solid::from_world` for a tree at the origin).
    pub structural: [f64; 3],
    /// The direction the axis runs there, a unit vector in that frame.
    pub axis: [f64; 3],
    /// The grower's radius of the wood there, metres.
    pub radius: f64,
    /// Metres along the ray to its nearest point to the centreline.
    pub distance: f64,
}

/// One drawn piece of a segment paired with its structural segment pose,
/// for synchronous ray-picking off the worker thread.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WoodPickPiece {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub radius: f64,
    pub segment: u32,
    pub from: f64,
    pub to: f64,
    pub pose_base: [f64; 3],
    pub pose_tip: [f64; 3],
    pub rest_axis: [f64; 3],
    pub structural_radius: f64,
}

/// Self-contained snapshot of a committed tree's summer wood pieces and
/// structural segment poses so pruning picks run synchronously on the UI
/// thread while the `GrowthSession` lives in a Web Worker.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WoodPickSnapshot {
    pieces: Vec<WoodPickPiece>,
}

fn validate_ray(origin: [f64; 3], ray: [f64; 3], tolerance: f64) -> Result<(Vec3, Vec3)> {
    let (o, d) = (
        Vec3::new(origin[0], origin[1], origin[2]),
        Vec3::new(ray[0], ray[1], ray[2]),
    );
    let sound = o.is_finite() && d.is_finite() && d.length() > 0.0;
    if !sound || !tolerance.is_finite() || tolerance < 0.0 {
        return Err(Error::InvalidInput("wood pick ray"));
    }
    Ok((o, d.normalized()))
}

fn rest_axis(base: [f64; 3], tip: [f64; 3]) -> [f64; 3] {
    let rest: [f64; 3] = std::array::from_fn(|k| tip[k] - base[k]);
    let length = rest.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-300);
    rest.map(|c| c / length)
}

impl WoodPickSnapshot {
    pub fn from_pieces(pieces: Vec<WoodPickPiece>) -> Self {
        Self { pieces }
    }

    pub fn pieces(&self) -> &[WoodPickPiece] {
        &self.pieces
    }

    pub fn pick_wood(
        &self,
        origin: [f64; 3],
        ray: [f64; 3],
        tolerance: f64,
    ) -> Result<Option<WoodHit>> {
        let (o, d) = validate_ray(origin, ray, tolerance)?;
        if self.pieces.is_empty() {
            return Ok(None);
        }
        let mut best: Option<(f64, f64, &WoodPickPiece)> = None;
        for piece in &self.pieces {
            let a = Vec3::new(piece.a[0], piece.a[1], piece.a[2]);
            let b = Vec3::new(piece.b[0], piece.b[1], piece.b[2]);
            let (t, s, gap) = nearest(o, d, a, b);
            let met = gap <= piece.radius + tolerance * t;
            if met && best.is_none_or(|(least, ..)| t < least) {
                best = Some((t, s, piece));
            }
        }
        let Some((distance, s, piece)) = best else {
            return Ok(None);
        };
        let fraction = piece.from + (piece.to - piece.from) * s;
        let (from, to) = (piece.pose_base, piece.pose_tip);
        let at: [f64; 3] = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * fraction);
        let run: [f64; 3] = std::array::from_fn(|k| to[k] - from[k]);
        let length = run.iter().map(|c| c * c).sum::<f64>().sqrt();
        let run = if length > 0.0 {
            run.map(|c| c / length)
        } else {
            piece.rest_axis
        };
        let a = Vec3::new(piece.a[0], piece.a[1], piece.a[2]);
        let b = Vec3::new(piece.b[0], piece.b[1], piece.b[2]);
        let drawn = a + (b - a) * s;
        Ok(Some(WoodHit {
            segment: piece.segment,
            fraction,
            drawn: [drawn.x, drawn.y, drawn.z],
            structural: world(at),
            axis: world(run),
            radius: piece.structural_radius,
            distance,
        }))
    }
}

/// One drawn piece of a segment: its ends, its drawn radius, and the shares
/// of its segment it spans.
struct Piece {
    a: Vec3,
    b: Vec3,
    radius: f64,
    segment: u32,
    from: f64,
    to: f64,
}

/// The summer wood as it is drawn, piece by piece.
pub(super) struct Wood {
    pieces: Vec<Piece>,
    /// Where each segment is drawn before the tree's scale and bias, which
    /// is where a cut tests it.
    held: Vec<Option<pipeline::grow::SegSpan>>,
}

fn world(g: [f64; 3]) -> [f64; 3] {
    [g[0], g[2], -g[1]]
}

impl Wood {
    fn of(session: &GrowthSession) -> Result<Self> {
        let committed = session.inner.committed();
        let mut family = session.family.clone();
        family.age = f64::from(committed);
        let input = pipeline::GrowInput::of(&family)?;
        let pose = session.inner.try_sag()?;
        let (tree, owners, held) = pipeline::grow::tree_with_owners(
            session.inner.arena(),
            session.inner.last_light(),
            &pose,
            committed,
            session.inner.traits(),
            &input,
        )?;
        let mut pieces = Vec::new();
        let mut k = 1;
        while k < owners.len() {
            let segment = owners[k];
            let steps = owners[k..].iter().take_while(|&&o| o == segment).count();
            // The joints stand unevenly, so each piece spans its share of the length.
            let first = pieces.len();
            let mut run = 0.0;
            for node in k..k + steps {
                let Some(parent) = tree.nodes[node].parent else {
                    continue;
                };
                let a = tree
                    .cane_foot(node)
                    .unwrap_or(tree.nodes[parent as usize].position);
                let b = tree.nodes[node].position;
                let from = run;
                run += a.distance(b);
                pieces.push(Piece {
                    a,
                    b,
                    radius: tree.nodes[node].radius,
                    segment,
                    from,
                    to: run,
                });
            }
            if run > 0.0 {
                for piece in &mut pieces[first..] {
                    (piece.from, piece.to) = (piece.from / run, piece.to / run);
                }
            }
            k += steps;
        }
        Ok(Self { pieces, held })
    }

    /// The ends of segment `i` where a cut tests it.
    fn chord(&self, i: usize) -> ([f64; 3], [f64; 3]) {
        let span = self.held[i].expect("a drawn piece has its segment's span");
        (span.p0, span.p1)
    }
}

/// Where the ray `o + t d`, `t >= 0`, passes nearest the piece `a..b`: the
/// ray's `t`, the piece's share `s` in 0..=1, and the gap between them.
fn nearest(o: Vec3, d: Vec3, a: Vec3, b: Vec3) -> (f64, f64, f64) {
    let (u, w) = (b - a, o - a);
    let (uu, ud, uw, dw) = (u.dot(u), u.dot(d), u.dot(w), d.dot(w));
    let across = uu - ud * ud;
    let mut s = if across > 1e-12 * uu.max(1e-300) {
        ((uw - ud * dw) / across).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut t = ud * s - dw;
    if t < 0.0 {
        t = 0.0;
        s = if uu > 0.0 {
            (uw / uu).clamp(0.0, 1.0)
        } else {
            0.0
        };
    }
    let gap = (o + d * t).distance(a + u * s);
    (t, s, gap)
}

impl GrowthSession {
    /// Captures a self-contained snapshot of the committed summer wood pieces
    /// and structural poses so a UI thread can run `pick_wood` synchronously
    /// without holding the `GrowthSession`.
    pub fn pick_snapshot(&mut self) -> Result<WoodPickSnapshot> {
        if self.inner.committed() == 0 {
            return Ok(WoodPickSnapshot::default());
        }
        if self.wood.is_none() {
            self.wood = Some(Wood::of(self)?);
        }
        let segs = &self.inner.arena().segs;
        let wood = self.wood.as_ref().expect("made above");
        let pieces = wood
            .pieces
            .iter()
            .map(|piece| {
                let idx = piece.segment as usize;
                let held = &segs[idx];
                let (base, tip) = (held.base_v3(), held.tip_v3());
                let (pose_base, pose_tip) = wood.chord(idx);
                WoodPickPiece {
                    a: [piece.a.x, piece.a.y, piece.a.z],
                    b: [piece.b.x, piece.b.y, piece.b.z],
                    radius: piece.radius,
                    segment: piece.segment,
                    from: piece.from,
                    to: piece.to,
                    pose_base,
                    pose_tip,
                    rest_axis: rest_axis(base, tip),
                    structural_radius: (held.section / std::f64::consts::PI).sqrt(),
                }
            })
            .collect();
        Ok(WoodPickSnapshot::from_pieces(pieces))
    }

    /// The living wood a ray meets first, as the committed year draws it in
    /// summer: the pose `cut` tests. `ray` need not be a unit vector. The
    /// ray meets wood it passes within the wood's drawn radius of, widened by
    /// `tolerance` metres for each metre from `origin` (a finger's reach on
    /// the screen). None before the first year and where it meets no wood.
    /// The first pick after a year or a cut converts the tree once; picks
    /// after it reuse that until the tree next grows or is cut.
    pub fn pick_wood(
        &mut self,
        origin: [f64; 3],
        ray: [f64; 3],
        tolerance: f64,
    ) -> Result<Option<WoodHit>> {
        let (o, d) = validate_ray(origin, ray, tolerance)?;
        if self.inner.committed() == 0 {
            return Ok(None);
        }
        if self.wood.is_none() {
            self.wood = Some(Wood::of(self)?);
        }
        let wood = self.wood.as_ref().expect("made above");
        let pieces = &wood.pieces;
        let mut best: Option<(f64, f64, &Piece)> = None;
        for piece in pieces {
            let (t, s, gap) = nearest(o, d, piece.a, piece.b);
            let met = gap <= piece.radius + tolerance * t;
            if met && best.is_none_or(|(least, ..)| t < least) {
                best = Some((t, s, piece));
            }
        }
        let Some((distance, s, piece)) = best else {
            return Ok(None);
        };
        let fraction = piece.from + (piece.to - piece.from) * s;
        let held = &self.inner.arena().segs[piece.segment as usize];
        let (base, tip) = (held.base_v3(), held.tip_v3());
        let (from, to) = wood.chord(piece.segment as usize);
        let at: [f64; 3] = std::array::from_fn(|k| from[k] + (to[k] - from[k]) * fraction);
        let run: [f64; 3] = std::array::from_fn(|k| to[k] - from[k]);
        let length = run.iter().map(|c| c * c).sum::<f64>().sqrt();
        // A segment with no length in the pose runs as the arena holds it.
        let run = if length > 0.0 {
            run.map(|c| c / length)
        } else {
            rest_axis(base, tip)
        };
        let drawn = piece.a + (piece.b - piece.a) * s;
        Ok(Some(WoodHit {
            segment: piece.segment,
            fraction,
            drawn: [drawn.x, drawn.y, drawn.z],
            structural: world(at),
            axis: world(run),
            radius: (held.section / std::f64::consts::PI).sqrt(),
            distance,
        }))
    }
}

#[cfg(test)]
#[path = "mesh_pick_tests.rs"]
mod tests;
