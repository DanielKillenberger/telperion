//! Picking the wood a cut acts on (studio-environment-and-pruning R8). A
//! pointer's ray meets the tree as it is drawn, and a cut is made on the tree
//! as it is drawn, so the place met is the place to cut.
use super::GrowthSession;
use crate::math::ranked;
use crate::surface::Curve;
use crate::tree::{BudFate, Tree};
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
}

/// The wood of a tree as it is drawn, and how far along it each piece lies.
#[derive(Debug, Clone)]
pub(super) struct DrawnWood {
    pub pick: WoodPickSnapshot,
    /// Where each piece begins and ends, in metres along the wood from the root,
    /// as `CurvePoint::along` counts, and how much sooner it may be drawn.
    along: Vec<[f64; 3]>,
    /// The most a cut may leave of a piece and it is gone, as the grower has it.
    sliver: f64,
    /// The pieces by where along the wood the first of each may be shown, and
    /// the most metres any goes on from there.
    order: Vec<(f64, usize)>,
    longest: f64,
}

impl DrawnWood {
    pub fn of(session: &GrowthSession) -> Result<Self> {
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
        Self::drawn(&tree, &owners, &input)
    }

    /// The drawn wood of `tree`, whose nodes `owners` names the segments of.
    pub fn drawn(tree: &Tree, owners: &[(u32, f64)], input: &pipeline::GrowInput) -> Result<Self> {
        let reach = pipeline::distances(tree)?;
        let (mut pieces, mut along) = (Vec::new(), Vec::new());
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
            // A side limb is drawn from a foot within its bearer.
            let bearer = &tree.nodes[parent as usize];
            let within = match drawn.shoot.bud_fate {
                BudFate::Lateral => bearer.radius,
                _ => 0.0,
            };
            along.push([reach[parent as usize], reach[node], within]);
        }
        let pick = WoodPickSnapshot { pieces };
        // The grower asks it of the wood before the tree's scale.
        let sliver = pipeline::SLIVER_M * pipeline::grow::Setting::of(input).scale;
        let first = |[from, _, within]: [f64; 3]| from + sliver - within;
        let order = ranked(along.iter().enumerate().map(|(k, &a)| (first(a), k)));
        let order = order.into_iter().map(|k| (first(along[k]), k)).collect();
        let long = along.iter().map(|&a| a[1] + sliver - first(a));
        Ok(Self {
            longest: long.fold(0.0, f64::max),
            pick,
            along,
            sliver,
            order,
        })
    }

    /// The segment whose rings the limb `run` of `curve` shows, `at` metres along
    /// the wood. Of the pieces that lie as far from the root it is the one that
    /// ends on that limb's line, as thick as it is there. A twig has none and
    /// shows those of the limb it stands on.
    pub fn under(&self, curve: &Curve, mut run: u32, mut at: f64) -> u32 {
        loop {
            let limb = &curve.runs[run as usize];
            let line = curve.run_points(limb);
            let off = |piece: &WoodPickPiece, end: f64| {
                let above = line.partition_point(|p| p.along < end);
                let above = above.clamp(1, line.len() - 1);
                let [a, b] = [&line[above - 1], &line[above]];
                let share = (end - a.along) / (b.along - a.along).max(1e-12);
                let share = share.clamp(0.0, 1.0);
                let [x, y, z] = piece.b;
                let radius = a.radius + (b.radius - a.radius) * share;
                let on = a.centre.lerp(b.centre, share);
                let off = on.distance(Vec3::new(x, y, z)) + (radius - piece.radius).abs();
                (off, off < radius)
            };
            // A micrometre more than rounding takes on either side.
            let least = at - self.longest - 1e-6;
            let near = &self.order[self.order.partition_point(|p| p.0 < least)..];
            let near = near.iter().take_while(|p| p.0 < at + 1e-6);
            let there = near.filter_map(|&(_, k)| {
                let (piece, [from, to, within]) = (&self.pick.pieces[k], self.along[k]);
                // Less than a sliver past a joint nothing of the upper piece
                // stands, and the face is the lower one's.
                let before = (from + self.sliver - at).max(0.0);
                let holds = before < within.max(f64::MIN_POSITIVE);
                (holds && at <= to + self.sliver).then(|| {
                    let (off, on) = off(piece, to);
                    ((!on, before > 0.0), off, k)
                })
            });
            let by = |a: &((bool, bool), f64, usize), b: &((bool, bool), f64, usize)| {
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))
            };
            let own = there
                .min_by(by)
                .map(|(on, _, k)| (on, self.pick.pieces[k].segment));
            match own {
                Some(((false, _), segment)) => return segment,
                _ if limb.parent == u32::MAX => return own.map_or(0, |(_, segment)| segment),
                _ => (run, at) = (limb.parent, line[0].along),
            }
        }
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
    /// The committed summer wood for picks elsewhere. The first pick after a
    /// year or a cut converts the tree once; those after it reuse that until
    /// the tree next grows or is cut.
    pub fn pick_snapshot(&mut self) -> Result<WoodPickSnapshot> {
        Ok(self.drawn_wood()?.cloned().unwrap_or_default())
    }

    /// None before the first year.
    fn drawn_wood(&mut self) -> Result<Option<&WoodPickSnapshot>> {
        if self.inner.committed() > 0 && self.wood.is_none() {
            self.wood = Some(DrawnWood::of(self)?);
        }
        Ok(self.wood.as_ref().map(|wood| &wood.pick))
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
