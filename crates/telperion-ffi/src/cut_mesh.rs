//! A mesh that is drawn already, cut in two. Nothing grows and no vertex
//! moves: the wood parts where the tool went, each leaf, flower and collider
//! goes with its limb, and both halves show the years the grower wrote down.

use crate::{
    cut_wood, map_core_error,
    mesh::{Share, TelperionCapsule, TelperionMesh},
    relief::OwnedWoodBuffers,
    wood_levels::WoodLevel,
    FfiResult,
};
use rayon::prelude::*;
use std::sync::Arc;
use telperion_core::{
    environment::Cut as Region,
    math::Vec3,
    mesh::{GrowthSession, LimbCut},
    surface::{Curve, CutEnd, FaceMesh},
    tree::CutTool,
    wind::WindSolver,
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
}

impl Cut {
    pub(crate) fn is_piece(&self) -> bool {
        self.kept.is_empty()
    }

    /// Leaves `solver`, made of the tree before its cuts, the limbs this mesh
    /// has. Those a cut parted from their foot swing from there.
    pub(crate) fn isolate(&self, solver: &mut WindSolver) -> telperion_core::Result<()> {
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

/// How much wood there is, in cubic metres, and its middle.
#[derive(Clone, Copy, Default)]
pub(crate) struct Bulk {
    pub volume: f64,
    pub centre: Vec3,
}

/// The wood of `curve` between two places along each run.
pub(crate) fn bulk(curve: &Curve, span: impl Fn(usize) -> [f64; 2]) -> Bulk {
    let (mut volume, mut moment) = (0.0, Vec3::ZERO);
    for (k, run) in curve.runs.iter().enumerate() {
        let [from, to] = span(k);
        for pair in curve.run_points(run).windows(2) {
            let [a, b] = [&pair[0], &pair[1]];
            let share = |along: f64| ((along - a.along) / (b.along - a.along)).clamp(0.0, 1.0);
            let [s, t] = [share(from), share(to)];
            // Not above also where a ring stands on another.
            if !(t > s) {
                continue;
            }
            let at = |s: f64| a.centre + (b.centre - a.centre) * s;
            let [r, q] = [s, t].map(|s| a.radius + (b.radius - a.radius) * s);
            let sum = r * r + r * q + q * q;
            let part = std::f64::consts::PI / 3.0 * at(s).distance(at(t)) * sum;
            // Where the middle of a cone cut off lies between its two ends.
            let lean = (r * r + 2.0 * r * q + 3.0 * q * q) / (4.0 * sum);
            volume += part;
            moment = moment + at(s + (t - s) * lean) * part;
        }
    }
    let centre = moment / volume.max(f64::MIN_POSITIVE);
    Bulk { volume, centre }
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

/// Which side what hangs on a limb goes to.
enum Way {
    /// All of the limb's wood goes there.
    Whole(bool),
    /// By the wood nearest to it: the places of the limb's points from the
    /// lowest up, and which of them fall.
    Parted(Vec<(Vec3, bool)>),
}

/// The way of every limb of a cut tree.
struct Fall(Vec<Way>);

impl Fall {
    fn of(curve: &Curve, cut: &LimbCut, run_to_limb: &[u32]) -> Self {
        let limbs = run_to_limb.iter().max().map_or(0, |&l| l as usize + 1);
        let mut runs = vec![Vec::new(); limbs];
        for (run, &limb) in run_to_limb.iter().enumerate() {
            runs[limb as usize].push(run);
        }
        let way = |runs: Vec<usize>| {
            let points = runs.iter().flat_map(|&run| {
                let kept = cut.parting.kept[run];
                let points = curve.run_points(&curve.runs[run]).iter();
                points.map(move |p| (p.centre, p.along > kept))
            });
            let mut points: Vec<_> = points.collect();
            let first = points.first().is_some_and(|p| p.1);
            if points.iter().all(|p| p.1 == first) {
                return Way::Whole(first);
            }
            points.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
            Way::Parted(points)
        };
        Self(runs.into_iter().map(way).collect())
    }

    fn takes(&self, limb: u32, at: Vec3) -> bool {
        let points = match &self.0[limb as usize] {
            Way::Whole(falls) => return *falls,
            Way::Parted(points) => points,
        };
        // Up and down from its own height until no nearer one can come.
        let (below, above) = points.split_at(points.partition_point(|p| p.0.y < at.y));
        let mut nearest = (f64::INFINITY, false);
        let mut search = |points: &mut dyn Iterator<Item = &(Vec3, bool)>| {
            for &(p, falls) in points {
                if (p.y - at.y).powi(2) > nearest.0 {
                    break;
                }
                let away = (p - at).dot(p - at);
                if away < nearest.0 {
                    nearest = (away, falls);
                }
            }
        };
        search(&mut below.iter().rev());
        search(&mut above.iter());
        nearest.1
    }
}

/// The capsules on either side, those the cut goes through on both.
fn capsules(all: &[TelperionCapsule], cut: &LimbCut) -> [Vec<TelperionCapsule>; 2] {
    let mut out = [Vec::new(), Vec::new()];
    // Each capsule's place on either side, by which the next find their parents.
    let mut at = [Vec::new(), Vec::new()];
    let point = |p: [f32; 3]| Vec3::new(p[0].into(), p[1].into(), p[2].into());
    for capsule in all {
        let (a, b) = (point(capsule.a), point(capsule.b));
        let end = cut.ends.binary_search_by_key(&capsule.run_id, |e| e.run);
        let share = match end {
            Err(_) if cut.parting.kept[capsule.run_id as usize] == f64::NEG_INFINITY => 0.0,
            Err(_) => 1.0,
            Ok(k) => {
                let (saw, way) = (&cut.ends[k].saw, b - a);
                let share = (saw.centre - a).dot(saw.axis) / way.dot(saw.axis);
                if share.is_finite() {
                    share.clamp(0.0, 1.0)
                } else {
                    1.0
                }
            }
        };
        let middle = a + (b - a) * share;
        let middle = [middle.x, middle.y, middle.z].map(|v| v as f32);
        for side in 0..2 {
            let there = if side == 0 { share > 0.0 } else { share < 1.0 };
            let parent = at[side].get(capsule.parent_capsule as usize);
            let mut half = *capsule;
            half.parent_capsule = parent.copied().unwrap_or(u32::MAX);
            if share > 0.0 && share < 1.0 {
                *(if side == 0 { &mut half.b } else { &mut half.a }) = middle;
            }
            at[side].push(if there {
                out[side].push(half);
                out[side].len() as u32 - 1
            } else {
                u32::MAX
            });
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

fn wood(mesh: &TelperionMesh, cut: &LimbCut, rise: f32) -> Wood {
    let coarser = mesh.wood_levels.iter();
    let coarser = coarser.map(|level| (&level.wood, level.error_m));
    let woods: Vec<_> = [(&mesh.wood, 0.0)].into_iter().chain(coarser).collect();
    // The largest face and the finest wood each take as long as all the rest.
    let faces = || {
        let faces = cut.ends.par_iter().map(|end| {
            let errors = woods.iter().map(|&(_, error_m)| f64::from(error_m));
            let shown: Vec<_> = errors.map(|error_m| coarseness(end, error_m)).collect();
            let mut levels: Vec<_> = shown.iter().flatten().copied().collect();
            levels.dedup();
            let meshes: Vec<_> = levels.par_iter().map(|&k| made(end, k)).collect();
            let mesh = move |shown: Option<usize>| {
                let at = shown.and_then(|k| levels.iter().position(|&level| level == k));
                at.map_or_else(FaceMesh::default, |k| meshes[k].clone())
            };
            shown.into_iter().map(mesh).collect()
        });
        faces.collect::<Vec<Vec<FaceMesh>>>()
    };
    let part = |&(wood, _): &(&OwnedWoodBuffers, f32)| cut_wood::part(wood, cut, rise);
    let parts = || woods.par_iter().map(part).collect::<Vec<_>>();
    let (faces, parts) = rayon::join(faces, parts);
    let faces = faces.into_iter().zip(&cut.ends).enumerate();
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
    let Some(cut) = cut.map_err(map_core_error)? else {
        return Ok(None);
    };
    let rise = bark_place(session.family().skeleton.seed)[1];
    let Wood {
        sides,
        levels,
        faces: meshes,
    } = wood(mesh, &cut, rise);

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
    for (k, (end, levels)) in cut.ends.iter().zip(meshes).enumerate() {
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

    let fall = Fall::of(curve, &cut, run_to_limb);
    let (mut leaves, mut organs) = ([Vec::new(), Vec::new()], [Vec::new(), Vec::new()]);
    let hang = &mesh.foliage_instances[..mesh.leaf_count as usize];
    for (k, leaf) in hang.iter().enumerate() {
        let [x, y, z] = [12, 13, 14].map(|c| f64::from(leaf.transform[c]));
        let falls = fall.takes(leaf.limb_id, Vec3::new(x, y, z));
        leaves[usize::from(falls)].push(k as u32);
    }
    let seats = mesh.stalks.seats.iter().zip(&mesh.stalks.limb_ids);
    for (k, (seat, &limb)) in seats.enumerate() {
        let [x, y, z] = [0, 1, 2].map(|c| f64::from(seat[c]));
        organs[usize::from(fall.takes(limb, Vec3::new(x, y, z)))].push(k as u32);
    }

    let halves = sides.into_iter().zip(levels).zip(leaves).zip(organs);
    let halves = halves.zip(capsules(&mesh.capsules, &cut)).zip(faces);
    let parting = &cut.parting;
    let halves = halves.enumerate().map(|(side, all)| {
        let (((((wood, levels), leaves), organs), capsules), faces) = all;
        let mut limbs = wood.limb_ids.clone();
        limbs.sort_unstable();
        limbs.dedup();
        let roots = cut.ends.iter().filter(|_| side == 1);
        let roots = roots.map(|end| (run_to_limb[end.run as usize], end.saw.centre));
        let mut shown = Vec::new();
        shown.resize_with(1 + levels.len(), Faces::default);
        for (level, shown) in shown.iter_mut().enumerate() {
            faces.iter().for_each(|face| shown.add(face, level));
        }
        let cut = Cut {
            kept: if side == 0 {
                parting.kept.clone()
            } else {
                Vec::new()
            },
            limbs,
            roots: roots.collect(),
            faces,
            table: table.clone(),
            levels: shown,
            bulk: bulk(curve, |run| {
                let stood = kept.get(run).copied().unwrap_or(f64::INFINITY);
                let stays = parting.kept[run];
                if side == 0 {
                    [f64::NEG_INFINITY, stays]
                } else {
                    [stays, stood]
                }
            }),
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
