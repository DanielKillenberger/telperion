//! A mesh that is drawn already, cut in two. Nothing grows and no vertex
//! moves: the wood parts where the tool went, each leaf, flower and collider
//! goes with its limb, and both halves show the years the grower wrote down.

mod bodies;
mod hang;
pub(crate) mod stems;

use crate::{
    cut_wood, map_core_error,
    mesh::{fitted, Share, TelperionCapsule, TelperionMesh},
    relief::OwnedWoodBuffers,
    wood_levels::WoodLevel,
    FfiResult,
};
use hang::Hang;
use rayon::prelude::*;
use std::sync::Arc;
use telperion_core::{
    colliders::{orders, Fit},
    environment::Cut as Region,
    math::Vec3,
    mesh::{GrowthSession, LimbCut},
    presets::Family,
    surface::{Bulk, Curve, CutEnd, CutEnds, FaceMesh, Parting, Saw},
    tree::CutTool,
    wind::{LooseTwig, WindSolver},
};
use telperion_materials::{cut, inputs::bark_place};

/// One face as one half shows it.
#[derive(Clone)]
pub(crate) struct Face {
    run: u32,
    limb: u32,
    /// Where its row starts in the table.
    row: u32,
    /// 1 where it looks the way the core made it, -1 where it looks back.
    side: f32,
    /// How much of the sky its limb sees there.
    open: f32,
    /// Its mesh beside each level of the wood and the bark's colour there, or
    /// nothing at a level without the limb.
    levels: Arc<Vec<Option<(FaceMesh, [f32; 4])>>>,
}

/// What cuts did to a mesh.
#[derive(Default)]
pub(crate) struct Cut {
    /// How far along the wood each run still stands. Empty on a piece, which
    /// is not cut again.
    kept: Vec<f64>,
    /// The limbs it has wood of, and where a cut parted one from its foot.
    limbs: Vec<u32>,
    roots: Vec<(u32, Vec3)>,
    faces: Vec<Face>,
    pub table: Vec<f32>,
    pub levels: Vec<Faces>,
    pub bulk: Bulk,
    /// What a piece is parted into its stems by.
    pub(crate) fell: Option<Fell>,
    /// The capsules down to its twigs, for the pieces that come off it yet.
    pub(crate) fine: Option<Vec<TelperionCapsule>>,
    /// Of a mesh of twigs that fall each by itself, how they do.
    loose: Vec<LooseTwig>,
}

/// How a piece came off.
pub(crate) struct Fell {
    pub(crate) parting: Parting,
    /// How far each run stood before.
    stood: Vec<f64>,
    pub(crate) run_to_limb: Vec<u32>,
    /// Of each end how many limbs bear its own in turn.
    order: Vec<u32>,
    /// Capsules down to its twigs, for stems of thin wood.
    pub(crate) fine: Vec<TelperionCapsule>,
    /// How wide each of these was before a cut halved it.
    wide: Vec<f32>,
}

impl Cut {
    pub(crate) fn is_piece(&self) -> bool {
        self.kept.is_empty()
    }

    /// What moves this mesh, of the solver of the `whole` tree before its cuts.
    /// Leaves it the limbs this mesh has. Those a cut parted from their foot swing from there.
    pub(crate) fn solver(&self, mut whole: WindSolver) -> telperion_core::Result<WindSolver> {
        if !self.loose.is_empty() {
            return Ok(WindSolver::loose(&self.loose, &whole));
        }
        self.isolate(&mut whole)?;
        Ok(whole)
    }

    fn isolate(&self, solver: &mut WindSolver) -> telperion_core::Result<()> {
        if self.limbs.is_empty() {
            return Ok(());
        }
        let mut roots = Vec::new();
        for &(limb, at) in &self.roots {
            let at = [at.x, at.y, at.z].map(|v| v as f32);
            let root = solver.pick_limb(at, Some(&[limb]));
            // Of two twigs that sway as one limb the first tells its foot.
            roots.extend(root.filter(|&(limb, _)| roots.iter().all(|&(l, _)| l != limb)));
        }
        solver.isolate_parted(&self.limbs, &roots)
    }
}

/// The wood of `curve` between two places along each run.
pub(crate) fn bulk(curve: &Curve, span: impl Fn(usize) -> [f64; 2]) -> Bulk {
    let runs = 0..curve.runs.len();
    runs.fold(Bulk::default(), |sum, run| {
        sum.with(curve.bulk(run, span(run)))
    })
}

/// All faces of one level of the wood in one mesh.
#[derive(Default)]
pub(crate) struct Faces {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub sky: Vec<f32>,
    /// Four numbers a vertex: its face's row, the share of the way out, which
    /// of two cuts it belongs to, and the side it is seen from.
    pub places: Vec<f32>,
    pub colors: Vec<f32>,
    pub limb_ids: Vec<u32>,
    pub indices: Vec<u32>,
}

impl Faces {
    fn of(faces: &[Face], level: usize) -> Self {
        let mut out = Self::default();
        faces.iter().for_each(|face| out.add(face, level));
        out
    }

    fn add(&mut self, face: &Face, level: usize) {
        let Some((mesh, bark)) = &face.levels[level] else {
            return;
        };
        let first = (self.positions.len() / 3) as u32;
        for v in &mesh.vertices {
            self.positions.extend(v.position);
            self.normals.extend(v.normal.map(|c| c * face.side));
            self.sky.push(v.sky * face.open);
            let row = face.row as f32;
            self.places.extend([row, v.share, v.past, face.side]);
            self.colors.extend(bark);
            self.limb_ids.push(face.limb);
        }
        let turned = |t: &[u32; 3]| {
            let [a, b, c] = t.map(|v| first + v);
            if face.side < 0.0 {
                [a, c, b]
            } else {
                [a, b, c]
            }
        };
        let triangles = mesh.indices.as_chunks::<3>().0;
        self.indices.extend(triangles.iter().flat_map(turned));
    }
}

/// Which of its meshes a face shows where it may stand `error_m` off: the
/// coarsest whose points are twice that apart at most.
fn coarseness(end: &CutEnd, error_m: f64) -> Option<usize> {
    let coarse = |&k: &usize| end.shape.finest(k) <= 2.0 * error_m;
    let coarsest = end.shape.coarsest()?;
    Some((1..=coarsest).rev().find(coarse).unwrap_or(0))
}

fn made(end: &CutEnd, level: usize) -> FaceMesh {
    let mesh = end.shape.maker(level);
    let mesh = mesh.and_then(|mut maker| maker.advance(&mut usize::MAX.clone()));
    mesh.unwrap_or_default()
}

/// `capsule` with its end at the cut, `b` where the wood stays, pulled in until
/// its round reaches the cut and no further: two halves that stood in each other
/// would be pushed apart. One too short for that ends as a ball that fits, and
/// where that is too slight to collide with, as none. A ray at the rim within a
/// radius of the cut can so miss. No end further than `wide` from the middle of
/// the cut is at it.
fn short_of(
    saw: &Saw,
    wide: f64,
    stays: bool,
    mut capsule: TelperionCapsule,
) -> Option<TelperionCapsule> {
    /// A game engine makes no collider slighter than this, in metres.
    const SLIGHTEST: f64 = 0.015;
    let radius = f64::from(capsule.radius);
    let (at, far) = if stays {
        (&mut capsule.b, capsule.a)
    } else {
        (&mut capsule.a, capsule.b)
    };
    let (end, way) = (point(*at), point(far) - point(*at));
    // A limb that comes back past the plane further out is not cut there.
    let cosine = saw.plane.normal.dot(saw.axis);
    if end.distance(saw.centre) > 2.0 * wide.max(radius) / cosine {
        return Some(capsule);
    }
    let out = if stays { -1.0 } else { 1.0 };
    let deep = out * (saw.plane.normal.dot(end) - saw.plane.offset);
    let deeper = out * saw.plane.normal.dot(way);
    let ball = way.length() == 0.0;
    if deep >= radius || (deeper <= 0.0 && !ball) {
        return Some(capsule);
    }
    let share = if ball {
        1.0
    } else {
        ((radius - deep) / deeper).min(1.0)
    };
    let fits = deep + deeper * share;
    let end = end + way * share;
    *at = [end.x, end.y, end.z].map(|v| v as f32);
    // By a hair less than its radius is what rounding leaves of one pulled in.
    if fits < radius * (1.0 - 1e-6) {
        capsule.radius = fits.max(0.0) as f32;
        return (fits >= SLIGHTEST).then_some(capsule);
    }
    Some(capsule)
}

fn point(p: [f32; 3]) -> Vec3 {
    Vec3::new(p[0].into(), p[1].into(), p[2].into())
}

/// The capsules of a whole tree down to its twigs, which its pieces share out.
pub(crate) fn fine_capsules(
    curve: &Curve,
    run_to_limb: &[u32],
) -> FfiResult<Vec<TelperionCapsule>> {
    let fit = Fit {
        min_radius: stems::FINEST,
        max_order: u32::MAX,
        ..Fit::default()
    };
    fitted(curve, fit, |run| run_to_limb[run as usize])
}

/// The capsules on either side, those the cut goes through on both.
fn capsules(curve: &Curve, all: &[TelperionCapsule], cut: &LimbCut) -> [Vec<TelperionCapsule>; 2] {
    let mut out = [Vec::new(), Vec::new()];
    // Each capsule's place on either side, by which the next find their parents.
    let mut at = [Vec::new(), Vec::new()];
    for capsule in all {
        let (a, b) = (point(capsule.a), point(capsule.b));
        let end = cut.ends.of(capsule.run_id).map(|(_, end)| end);
        let kept = cut.parting.kept[capsule.run_id as usize];
        let share = match end {
            None if kept == f64::NEG_INFINITY => 0.0,
            None => 1.0,
            // By the way along the limb: one that bends back can cross the
            // plane of its cut again further out.
            Some(_) => {
                let [from, to] = [a, b].map(|end| curve.seat(capsule.run_id, end));
                let before = kept - from;
                let share = before / (to - from);
                if share.is_finite() {
                    share.clamp(0.0, 1.0)
                } else {
                    f64::from(before >= 0.0)
                }
            }
        };
        let middle = a + (b - a) * share;
        let middle = [middle.x, middle.y, middle.z].map(|v| v as f32);
        for side in 0..2 {
            let there = if side == 0 { share > 0.0 } else { share < 1.0 };
            let parent = at[side].get(capsule.parent_capsule as usize);
            let parent = parent.copied().unwrap_or(u32::MAX);
            let mut half = *capsule;
            half.parent_capsule = parent;
            if share > 0.0 && share < 1.0 {
                *(if side == 0 { &mut half.b } else { &mut half.a }) = middle;
            }
            let half = match end {
                Some(end) if there => short_of(&end.saw, 0.0, side == 0, half),
                // The round of a limb that leaves another just over the cut.
                None if there && side == 1 => {
                    let bearer = curve.runs[capsule.run_id as usize].parent;
                    let mut ends = cut.parting.ends.iter().zip(&cut.ends.shown);
                    let end = ends.find(|(_, end)| end.run == bearer);
                    end.map_or(Some(half), |(at, end)| {
                        short_of(&end.saw, at.radius, false, half)
                    })
                }
                _ => there.then_some(half),
            };
            // What grew on one left out grows on what that grew on.
            at[side].push(half.map_or(parent, |half| {
                out[side].push(half);
                out[side].len() as u32 - 1
            }));
        }
    }
    out
}

/// One side of the wood and of each of its coarser levels, and the faces there.
struct Wood {
    sides: [OwnedWoodBuffers; 2],
    levels: [Vec<WoodLevel>; 2],
    faces: Vec<Arc<Vec<Option<(FaceMesh, [f32; 4])>>>>,
}

/// The faces of `end` beside woods that stand `errors` off.
fn beside(end: &CutEnd, errors: &[f64]) -> Vec<FaceMesh> {
    let shown: Vec<_> = errors.iter().map(|&off| coarseness(end, off)).collect();
    let mut levels: Vec<_> = shown.iter().flatten().copied().collect();
    levels.dedup();
    let meshes: Vec<_> = levels.par_iter().map(|&k| made(end, k)).collect();
    let mesh = |shown: Option<usize>| {
        let at = shown.and_then(|k| levels.iter().position(|&level| level == k));
        at.map_or_else(FaceMesh::default, |k| meshes[k].clone())
    };
    shown.into_iter().map(mesh).collect()
}

/// `finest` and its coarser levels on either side of the cut that leaves each
/// limb `kept` long and has these `ends`. Those are fitted to the bark.
fn wood(
    finest: &OwnedWoodBuffers,
    coarser: &[WoodLevel],
    kept: &[f64],
    ends: &mut CutEnds,
    rise: f32,
) -> Wood {
    let coarser = coarser.iter().map(|level| (&level.wood, level.error_m));
    let woods: Vec<_> = [(finest, 0.0)].into_iter().chain(coarser).collect();
    let errors: Vec<_> = woods.iter().map(|&(_, off)| f64::from(off)).collect();
    let part = |&(wood, off): &(&OwnedWoodBuffers, f32)| {
        // Nearly as close as the points of the face beside it.
        let apart = |end: &CutEnd| {
            let level = coarseness(end, off.into());
            level.map_or(f64::INFINITY, |level| 2.0 * end.shape.finest(level))
        };
        cut_wood::part(wood, kept, ends, apart, rise)
    };
    // The largest face and the finest wood each take as long as all the rest.
    let (mut faces, parts) = rayon::join(
        || (ends.shown.par_iter().map(|end| beside(end, &errors))).collect::<Vec<_>>(),
        || woods.par_iter().map(part).collect::<Vec<_>>(),
    );
    let bark = ends.shown.par_iter_mut().zip(&parts[0].1);
    bark.zip(&mut faces).for_each(|((end, (edge, _)), faces)| {
        if end.shape.fit(&edge.pieces) {
            *faces = beside(end, &errors);
        }
    });
    let faces = faces.into_iter().zip(&ends.shown).enumerate();
    let faces = faces.map(|(k, (meshes, end))| {
        let edges = parts.iter().map(|(_, edges)| &edges[k]);
        let joined = meshes.into_iter().zip(edges).map(|(mesh, (edge, bark))| {
            // A coarse level leaves out twigs, and their ends with them.
            let there = !edge.pieces.is_empty();
            there.then(|| (end.shape.joined(&mesh, &edge.pieces), *bark))
        });
        Arc::new(joined.collect())
    });
    let faces = faces.collect();
    let mut levels = [Vec::new(), Vec::new()];
    let mut parts = parts.into_iter().zip(&woods);
    let sides = parts.next().map_or_else(Default::default, |part| part.0 .0);
    for ((sides, _), &(_, error_m)) in parts {
        for (levels, wood) in levels.iter_mut().zip(sides) {
            levels.push(WoodLevel { error_m, wood });
        }
    }
    Wood {
        sides,
        levels,
        faces,
    }
}

/// Gives `mesh`, just built of a tree of `family` that was cut before, the wood
/// those cuts bare, as it looks the year the mesh shows.
pub(crate) fn show(mesh: &mut TelperionMesh, family: &Family) {
    let curve = mesh.curve.clone();
    let shaped = curve.saws.iter().filter_map(|saw| {
        let (last, _) = curve.sawn_end(curve.face_of(saw)?);
        let run = &curve.runs[saw.run as usize];
        let along = curve.run_points(run).last()?.along;
        Some(CutEnd {
            run: saw.run,
            along: along + (saw.centre - last).dot(saw.axis),
            saw: *saw,
            shape: curve.cut_shape(saw)?,
            ring: CutEnd::RING,
        })
    });
    let mut ends = CutEnds {
        shown: shaped.collect(),
        hidden: Vec::new(),
    };
    if ends.shown.is_empty() {
        return;
    }
    let rise = bark_place(family.skeleton.seed)[1];
    let coarser = mesh.wood_levels.iter_mut().map(|level| &mut level.wood);
    for wood in [&mut mesh.wood].into_iter().chain(coarser) {
        cut_wood::reach(wood, &curve, &ends.shown, rise);
    }
    let mut kept = vec![f64::INFINITY; curve.runs.len()];
    ends.shown
        .iter()
        .for_each(|end| kept[end.run as usize] = end.along);
    let Wood {
        sides: [wood, _],
        levels: [levels, _],
        faces: meshes,
    } = wood(&mesh.wood, &mesh.wood_levels, &kept, &mut ends, rise);
    let mut solver = WindSolver::default();
    solver.set_tree(&curve, mesh.motion_rig, mesh.bounds, None, None);
    let mut table = cut::look(&family.drawn_material()).to_vec();
    let faces = ends.shown.iter().zip(meshes).filter_map(|(end, levels)| {
        let run = &curve.runs[end.run as usize];
        let open = curve.run_points(run).last()?.sky_visibility;
        let face = curve.face_of(&end.saw)?;
        Some(Face {
            run: end.run,
            limb: solver.run_to_limb()[end.run as usize],
            row: cut::row(&mut table, &curve, &end.saw, face) as u32,
            side: 1.0,
            open: open.clamp(0.0, 1.0),
            levels,
        })
    });
    let faces: Vec<_> = faces.collect();
    let shown = (0..=levels.len()).map(|level| Faces::of(&faces, level));
    mesh.cut = Some(Box::new(Cut {
        kept,
        limbs: Vec::new(),
        roots: Vec::new(),
        levels: shown.collect(),
        faces,
        table,
        bulk: bulk(&curve, |_| [f64::NEG_INFINITY, f64::INFINITY]),
        fell: None,
        fine: None,
        loose: Vec::new(),
    }));
    (mesh.wood, mesh.wood_levels) = (wood, levels);
}

/// `mesh` cut by `region` with `tool`: what stands and what falls, or nothing
/// where the region meets no wood. `session` is the tree the mesh was built of,
/// not grown since.
pub(crate) fn cut_in_two(
    mesh: &TelperionMesh,
    session: &GrowthSession,
    region: &Region,
    tool: &CutTool,
) -> FfiResult<Option<[TelperionMesh; 2]>> {
    let curve = &*mesh.curve;
    let before = mesh.cut.as_deref();
    let kept = before.map_or(&[][..], |cut| &cut.kept);
    let cut = session.cut_drawn(curve, kept, region, tool);
    let Some(mut cut) = cut.map_err(map_core_error)? else {
        return Ok(None);
    };
    let rise = bark_place(session.family().skeleton.seed)[1];
    let Wood {
        sides,
        levels,
        faces: meshes,
    } = wood(
        &mesh.wood,
        &mesh.wood_levels,
        &cut.parting.kept,
        &mut cut.ends,
        rise,
    );

    let mut solver = WindSolver::default();
    solver.set_tree(curve, mesh.motion_rig, mesh.bounds, None, None);
    let run_to_limb = solver.run_to_limb();
    let mut table = before.map_or_else(
        || cut::look(&session.family().drawn_material()).to_vec(),
        |cut| cut.table.clone(),
    );
    let mut faces = [Vec::new(), Vec::new()];
    // A face of an earlier cut falls with the wood that bore it.
    for face in before.iter().flat_map(|cut| &cut.faces) {
        let falls = cut.parting.kept[face.run as usize] < kept[face.run as usize];
        faces[usize::from(falls)].push(face.clone());
    }
    for (k, (end, levels)) in cut.ends.shown.iter().zip(meshes).enumerate() {
        let limb = &cut.limbs.runs[k];
        let last = &cut.limbs.points[(limb.first + limb.count - 1) as usize];
        let face = Face {
            run: end.run,
            limb: run_to_limb[end.run as usize],
            row: cut::row(&mut table, &cut.limbs, &end.saw, &cut.limbs.faces[k]) as u32,
            side: 1.0,
            open: last.sky_visibility.clamp(0.0, 1.0),
            levels,
        };
        let side = -1.0;
        faces[1].push(Face {
            side,
            ..face.clone()
        });
        faces[0].push(face);
    }

    let fine = before.and_then(|cut| cut.fine.as_deref());
    let fine = match fine {
        Some(fine) => capsules(curve, fine, &cut),
        None => capsules(curve, &fine_capsules(curve, run_to_limb)?, &cut),
    };
    let [fine, mut fallen] = fine;
    let mut thick = capsules(curve, &mesh.capsules, &cut);
    let stems = curve.stems(&cut.parting, kept);
    let [stands, falls] = &mut thick;
    let wide = bodies::keep_apart(curve, &stems, stands, [falls, &mut fallen]);
    let order = orders(curve).map_err(map_core_error)?;
    let order = cut.ends.shown.iter().map(|end| order[end.run as usize]);
    let mut fell = Some(Fell {
        parting: cut.parting.clone(),
        stood: kept.to_vec(),
        run_to_limb: run_to_limb.to_vec(),
        order: order.collect(),
        fine: fallen,
        wide,
    });
    let mut fine = Some(fine);

    // What hangs on a limb the cut goes through goes with the nearest wood.
    let falls = |run: usize, along: f64| {
        let falls = along > cut.parting.kept[run] || cut.parting.is_foot(run as u32);
        Some(u32::from(falls))
    };
    let [leaves, organs] = Hang::of(curve, run_to_limb, falls).shared(mesh, 2);

    let halves = sides.into_iter().zip(levels).zip(leaves).zip(organs);
    let halves = halves.zip(thick).zip(faces);
    let parting = &cut.parting;
    let halves = halves.enumerate().map(|(side, all)| {
        let (((((wood, levels), leaves), organs), capsules), faces) = all;
        let roots = cut.ends.shown.iter().filter(|_| side == 1);
        let roots = roots.map(|end| (run_to_limb[end.run as usize], end.saw.centre));
        let shown = (0..=levels.len()).map(|level| Faces::of(&faces, level));
        let shown = shown.collect();
        let cut = Cut {
            kept: if side == 0 {
                parting.kept.clone()
            } else {
                Vec::new()
            },
            limbs: stems::limbs(&wood.limb_ids),
            roots: roots.collect(),
            levels: shown,
            faces,
            table: table.clone(),
            bulk: bulk(curve, |run| {
                let stood = kept.get(run).copied().unwrap_or(f64::INFINITY);
                let stays = parting.kept[run];
                if side == 0 {
                    [f64::NEG_INFINITY, stays]
                } else {
                    [stays, stood]
                }
            }),
            fell: fell.take_if(|_| side == 1),
            fine: fine.take(),
            loose: Vec::new(),
        };
        mesh.sharing(Share {
            wood,
            levels,
            leaves,
            organs,
            capsules,
            cut,
        })
    });
    Ok(halves.collect::<Vec<_>>().try_into().ok())
}
