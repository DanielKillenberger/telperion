//! Picking the wood a cut acts on (studio-environment-and-pruning R8). A
//! pointer's ray meets the tree as it is drawn, and a cut is made on the tree
//! as it is drawn, so the place met is the place to cut.
use super::GrowthSession;
use crate::{math::Vec3, pipeline, Error, Result};

/// Where a ray met a growing tree's summer wood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WoodHit {
    /// The arena segment met, and how far along it, 0 at its base to 1. The
    /// pieces of dead limbs are numbered on from the last segment.
    pub segment: u32,
    pub fraction: f64,
    /// The place on the wood's centreline, world metres, Y up: the frame of a
    /// cut's region (`Solid::from_world` for a tree at the origin).
    pub drawn: [f64; 3],
    /// The direction the axis runs there, a unit vector.
    pub axis: [f64; 3],
    /// The wood's radius there, metres.
    pub radius: f64,
    /// Metres along the ray to its nearest point to the centreline.
    pub distance: f64,
}

/// One drawn piece of a segment: its ends, its radius, and the shares of its
/// segment it spans.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WoodPickPiece {
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub radius: f64,
    pub segment: u32,
    pub from: f64,
    pub to: f64,
}

/// A committed tree's summer wood as it is drawn, piece by piece: picks run
/// on it without the `GrowthSession`, which may live in a Web Worker.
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
        let [a, b] = [piece.a, piece.b].map(|[x, y, z]| Vec3::new(x, y, z));
        let (drawn, axis) = (a + (b - a) * s, (b - a).normalized());
        Ok(Some(WoodHit {
            segment: piece.segment,
            fraction: piece.from + (piece.to - piece.from) * s,
            drawn: [drawn.x, drawn.y, drawn.z],
            axis: [axis.x, axis.y, axis.z],
            radius: piece.radius,
            distance,
        }))
    }

    pub(super) fn of(session: &GrowthSession) -> Result<Self> {
        let committed = session.inner.committed();
        let mut family = session.family.clone();
        family.age = f64::from(committed);
        let input = pipeline::GrowInput::of(&family)?;
        let pose = session.inner.try_sag()?;
        let (tree, owners) = pipeline::grow::tree_with_owners(
            session.inner.arena(),
            session.inner.last_light(),
            &pose,
            committed,
            session.inner.traits(),
            &input,
        )?;
        Ok(Self {
            pieces: pieces(&tree, &owners),
        })
    }
}

/// The drawn pieces of `tree`, whose nodes `owners` names the segments of.
pub(super) fn pieces(tree: &crate::tree::Tree, owners: &[(u32, f64)]) -> Vec<WoodPickPiece> {
    let mut pieces = Vec::new();
    for (node, &(segment, to)) in owners.iter().enumerate().skip(1) {
        let drawn = &tree.nodes[node];
        let Some(parent) = drawn.parent else { continue };
        // A dead limb's foot only says where on its bearer it stands.
        if segment == u32::MAX || tree.is_dead_foot(node) {
            continue;
        }
        // A segment's joints follow one another, from its foot on.
        let (before, reached) = owners[node - 1];
        let foot = tree.cane_foot(node);
        let a = foot.unwrap_or(tree.nodes[parent as usize].position);
        let b = drawn.position;
        pieces.push(WoodPickPiece {
            a: [a.x, a.y, a.z],
            b: [b.x, b.y, b.z],
            radius: drawn.radius,
            segment,
            from: if before == segment { reached } else { 0.0 },
            to,
        });
    }
    pieces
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
    /// The committed summer wood for picks elsewhere. The first pick after a
    /// year or a cut converts the tree once; those after it reuse that until
    /// the tree next grows or is cut.
    pub fn pick_snapshot(&mut self) -> Result<WoodPickSnapshot> {
        Ok(self.drawn_wood()?.cloned().unwrap_or_default())
    }

    /// None before the first year.
    fn drawn_wood(&mut self) -> Result<Option<&WoodPickSnapshot>> {
        if self.inner.committed() > 0 && self.wood.is_none() {
            self.wood = Some(WoodPickSnapshot::of(self)?);
        }
        Ok(self.wood.as_ref())
    }

    /// The wood a ray meets first, living or dead, as the committed year draws it in
    /// summer: the pose `cut` tests. `ray` need not be a unit vector. The
    /// ray meets wood it passes within the wood's drawn radius of, widened by
    /// `tolerance` metres for each metre from `origin` (a finger's reach on
    /// the screen). None before the first year and where it meets no wood.
    pub fn pick_wood(
        &mut self,
        origin: [f64; 3],
        ray: [f64; 3],
        tolerance: f64,
    ) -> Result<Option<WoodHit>> {
        validate_ray(origin, ray, tolerance)?;
        match self.drawn_wood()? {
            Some(wood) => wood.pick_wood(origin, ray, tolerance),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
#[path = "mesh_pick_tests.rs"]
mod tests;
