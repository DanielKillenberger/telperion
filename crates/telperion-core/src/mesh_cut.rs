//! A grown tree held as it is drawn, to be cut there. A game's tree is a mesh
//! already: what a cut takes is told from the mesh it has, and the wood it bares
//! from the years the grower wrote down. Nothing grows, sags or is meshed anew,
//! so a cut takes milliseconds and what it leaves stands where it stood.
use super::{pick::DrawnWood, GrowthSession, TreeMesh};
use crate::math::Vec3;
use crate::surface::{BarkEdge, Curve, CutEnd, CutEnds, LimbEnd, PartedChunk, Parting, Saw, Stems};
use crate::tree::{CutFace, CutTool, Grain};
use crate::wind::LooseTwig;
use crate::{pipeline, Error, Result, Solid};
use std::num::NonZeroU32;

/// A tree and its mesh, less what its cuts took. The mesh's leaves and flowers
/// all stay listed, whether or not they fell.
pub struct StandingTree {
    session: GrowthSession,
    pub mesh: TreeMesh,
    /// Where each leaf hangs, or none once it fell.
    leaves: Vec<Option<Seat>>,
    /// The run each flower hangs on, or none once it fell.
    flowers: Vec<Option<u32>>,
    /// The run each prickle stands on, or none once it fell.
    prickles: Vec<Option<u32>>,
    drawn: DrawnWood,
    /// How far along the wood each run still stands.
    kept: Vec<f64>,
    /// The runs cut within their bearer's face, which show none.
    feet: Vec<u32>,
}

/// Where a leaf hangs. A stored leaf stands up to a millimetre beside its
/// place, so its seat is read from where it was laid, as the grower reads it.
#[derive(Clone, Copy)]
struct Seat {
    /// One more than its run, so that a leaf takes eight bytes, fallen or not.
    limb: NonZeroU32,
    /// Metres along the wood from the root.
    along: f32,
}

impl Seat {
    fn on(curve: &Curve, run: u32, [x, y, z]: [f32; 3]) -> Option<Self> {
        let at = Vec3::new(x.into(), y.into(), z.into());
        Some(Self {
            limb: NonZeroU32::new(run + 1)?,
            along: curve.seat(run, at) as f32,
        })
    }

    fn run(self) -> u32 {
        self.limb.get() - 1
    }
}

/// What one cut did.
pub struct Severed {
    /// Each chunk's triangles by where they go. What a cut divides stays in
    /// chunks of its own behind the others, three points to a triangle, in the
    /// order it is listed here.
    pub wood: Vec<PartedChunk>,
    /// What falls by what still holds together, by run.
    pub stems: Stems,
    /// The leaves, the flowers and the prickles that fall with it, by their
    /// place in the mesh, each with the run it was on.
    pub leaves: Vec<[u32; 2]>,
    pub flowers: Vec<[u32; 2]>,
    pub prickles: Vec<[u32; 2]>,
    /// The limbs an earlier cut ended whose ends it took, the faces there with
    /// them.
    pub bared: Vec<u32>,
    /// The limbs it ended, up to their ends: `faces` and `saws` say what each
    /// shows, `ends` what shapes it, and `edges` where the bark stops.
    pub limbs: Curve,
    pub ends: Vec<CutEnd>,
    pub edges: Vec<BarkEdge>,
    parting: Parting,
    /// How far along the wood each run stood until then.
    before: Vec<f64>,
}

impl StandingTree {
    /// Grows `family` to its age and meshes it, as `rigged` does, and keeps both.
    pub fn grow(family: crate::presets::Family) -> Result<Self> {
        let age = family.age;
        let mut session = GrowthSession::begin(family)?;
        session.grow_to(age)?;
        Self::of(session, age)
    }

    /// The tree of `session` as it stands at `age`.
    fn of(session: GrowthSession, age: f64) -> Result<Self> {
        let mut owners = Vec::new();
        let season = session.standing_at(age)?;
        let detail = pipeline::Detail::FULL;
        let (family, mut tree) = session.tree_at_season(season, detail, Some(&mut owners))?;
        let request = pipeline::Request {
            season: Some(family.bloom.phase(age)),
            age: Some(age),
            motion: true,
            laid: true,
            curve_tables: false,
            ..pipeline::Request::mesh()
        };
        let mut outputs = pipeline::from_tree(&family, &mut tree, request, 0.0)?;
        let missing = Error::InvalidInput("a tree to cut needs its limbs");
        let runs = outputs.motion.take().ok_or(missing)?.foliage_limbs;
        let laid = outputs.leaves.as_mut().and_then(|l| l.laid.take());
        let mesh = super::assembled(outputs)?;
        let seats = runs.into_iter().zip(laid.unwrap_or_default());
        let leaves = seats.map(|(run, at)| Seat::on(&mesh.curve, run, at));
        let leaves = leaves.collect();
        let flowers = mesh.organ.as_ref().map_or(Vec::new(), |organ| {
            let held = session.held(&organ.instances);
            let seats = crate::wind::seats(&mesh.curve, &held);
            seats.into_iter().map(Some).collect()
        });
        let runs = mesh.thorns.as_ref().map_or(&[][..], |t| &t.runs);
        Ok(Self {
            drawn: DrawnWood::drawn(&tree, &owners, &pipeline::GrowInput::of(&family)?)?,
            leaves,
            flowers,
            prickles: runs.iter().copied().map(Some).collect(),
            kept: Vec::new(),
            feet: Vec::new(),
            session,
            mesh,
        })
    }

    /// Cuts the tree by `region` with `tool`, where it stands; nothing where
    /// the region meets no wood.
    pub fn cut(&mut self, region: &Solid, tool: &CutTool) -> Result<Option<Severed>> {
        let curve = &self.mesh.curve;
        let made = (tool, self.session.grain());
        let Some(cut) = self
            .session
            .ends(&self.drawn, curve, &self.kept, region, made)?
        else {
            return Ok(None);
        };
        let LimbCut {
            parting,
            limbs,
            mut ends,
        } = cut;
        let missing = Error::InvalidInput("a tree to cut needs its wood");
        let wood = self.mesh.wood.as_mut().ok_or(missing)?;
        let (wood, edges) = parting.wood(wood, &ends);
        for (end, edge) in ends.shown.iter_mut().zip(&edges) {
            end.shape.fit(&edge.pieces);
        }
        let leaves = fallen(&mut self.leaves, Seat::run, |_, leaf| {
            parting.falls(leaf.run(), leaf.along.into())
        });
        let organ = self.mesh.organ.as_ref();
        let flowers = organ.map_or(Vec::new(), |organ| {
            // A cluster falls whole, however far below the cut its fruit hangs.
            let held = self.session.held(&organ.instances);
            fallen(
                &mut self.flowers,
                |run| run,
                |k, run| parting.takes(curve, run, held[k]),
            )
        });
        let prickles = self.mesh.thorns.as_ref().map_or(Vec::new(), |thorns| {
            let at = |k| thorns.foliage.instances.position(k);
            fallen(
                &mut self.prickles,
                |run| run,
                |k, run| parting.bares(curve, &ends, run, at(k)),
            )
        });
        let ended = self.kept.iter().zip(&parting.kept).enumerate();
        let bared = ended
            .filter(|(_, (had, kept))| had.is_finite() && kept < had)
            .map(|(run, _)| run as u32)
            .filter(|run| !self.feet.contains(run))
            .collect();
        self.feet.extend(parting.feet.iter().map(|foot| foot.run));
        let stems = curve.stems(&parting, &self.kept);
        let before = std::mem::replace(&mut self.kept, parting.kept.clone());
        Ok(Some(Severed {
            wood,
            stems,
            leaves,
            flowers,
            prickles,
            bared,
            limbs,
            ends: ends.shown,
            edges,
            parting,
            before,
        }))
    }

    /// The stems a cut let go of from the one numbered `own` on, as they fall by
    /// themselves.
    pub fn twigs(&self, cut: &Severed, own: usize) -> Vec<LooseTwig> {
        let fallen = (&self.mesh.curve, &cut.parting, &cut.before[..]);
        cut.stems.twigs(fallen, own, |_| 0)
    }
}

/// What a cut does to the limbs of a tree already meshed.
pub struct LimbCut {
    pub parting: Parting,
    /// The limbs it ended, up to their ends, and what shapes all it ended.
    pub limbs: Curve,
    pub ends: CutEnds,
}

impl GrowthSession {
    /// What a cut by `region` with `tool` does to the limbs of a mesh made of
    /// this tree at the committed year. `kept` says how far along the wood each
    /// still stands, and is empty where none was cut since. Nothing where the
    /// region meets no wood. The tree itself stays as it is.
    pub fn cut_drawn(
        &self,
        curve: &Curve,
        kept: &[f64],
        region: &Solid,
        tool: &CutTool,
    ) -> Result<Option<LimbCut>> {
        let made = (tool, self.grain());
        if let Some(wood) = &self.wood {
            return self.ends(wood, curve, kept, region, made);
        }
        let wood = DrawnWood::of(self)?;
        self.ends(&wood, curve, kept, region, made)
    }

    fn ends(
        &self,
        wood: &DrawnWood,
        curve: &Curve,
        kept: &[f64],
        region: &Solid,
        made: (&CutTool, Grain),
    ) -> Result<Option<LimbCut>> {
        region.validate("cut region")?;
        made.0.validate()?;
        let parting = curve.parting(region, kept);
        if parting.ends.is_empty() {
            return Ok(None);
        }
        let faces = self.faces((wood, curve), &parting.ends, made);
        let limbs = curve.ended(&parting.ends, faces);
        let shaped = |(end, saw): (&LimbEnd, &Saw)| {
            Some(CutEnd {
                run: end.run,
                along: end.along,
                saw: *saw,
                shape: limbs.cut_shape(saw)?,
                ring: CutEnd::RING,
            })
        };
        let shown: Option<Vec<_>> = parting.ends.iter().zip(&limbs.saws).map(shaped).collect();
        let shown = shown.ok_or(Error::InvalidInput("a cut limb has no year"))?;
        // A foot ends in the very face that hides it.
        let faces = self.faces((wood, curve), &parting.feet, made);
        let feet = curve.ended(&parting.feet, faces).saws;
        let shaped = |(foot, saw): (&LimbEnd, &Saw)| {
            let bearer = curve.runs[foot.run as usize].parent;
            let face = shown.binary_search_by_key(&bearer, |end| end.run).ok()?;
            let face = &shown[face];
            let points = curve.run_points(&curve.runs[foot.run as usize]);
            let next = points.partition_point(|p| p.along <= foot.along);
            let sides = [points[..next].last(), points.get(next)];
            let sides = sides.into_iter().flatten();
            let ring = sides.map(|p| (p.along - foot.along).abs());
            let (shape, up) = face.shape.within(foot.centre, saw.axis);
            Some(CutEnd {
                run: foot.run,
                along: foot.along + up,
                saw: Saw {
                    breadth: face.saw.breadth,
                    ..*saw
                },
                shape,
                ring: ring.fold(CutEnd::RING, f64::max),
            })
        };
        let hidden: Option<Vec<_>> = parting.feet.iter().zip(&feet).map(shaped).collect();
        let hidden = hidden.ok_or(Error::InvalidInput("a cut foot has no bearer"))?;
        Ok(Some(LimbCut {
            parting,
            limbs,
            ends: CutEnds { shown, hidden },
        }))
    }

    /// The years each end shows: those of the piece of wood that stands there.
    fn faces(
        &self,
        (wood, curve): (&DrawnWood, &Curve),
        ends: &[LimbEnd],
        made: (&CutTool, Grain),
    ) -> Vec<CutFace> {
        let face = |end: &LimbEnd| {
            let segment = wood.under(curve, end.run, end.along);
            self.inner.face_on(segment, end.plane, made)
        };
        ends.iter().map(face).collect()
    }
}

impl GrowthSession {
    /// Where each flower and fruit of the drawn tree leaves its wood.
    fn held(&self, organ: &crate::foliage::Instances) -> Vec<Vec3> {
        crate::wind::held(organ, self.family.applied().bloom.pedicel)
    }
}

/// The placements that fall, by which and its limb, each let go by that.
fn fallen<S: Copy>(
    seats: &mut [Option<S>],
    run: impl Fn(S) -> u32,
    falls: impl Fn(usize, S) -> bool,
) -> Vec<[u32; 2]> {
    let mut out = Vec::new();
    for (k, seat) in seats.iter_mut().enumerate() {
        if let Some(gone) = seat.take_if(|seat| falls(k, *seat)) {
            out.push([k as u32, run(gone)]);
        }
    }
    out
}

#[cfg(test)]
#[path = "mesh_cut_foot_tests.rs"]
mod foot_tests;
#[cfg(test)]
#[path = "mesh_forward_tests.rs"]
mod forward_tests;
#[cfg(test)]
#[path = "mesh_cut_saved_tests.rs"]
mod saved_tests;
#[cfg(test)]
#[path = "mesh_cut_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "mesh_cut_width_tests.rs"]
mod width_tests;
