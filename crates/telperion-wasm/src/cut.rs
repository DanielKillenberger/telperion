//! A tree held to be cut (`cut_hold`), and what its last cut did, as buffers:
//! each wood chunk's triangles by where they go, the placements that fall, and
//! the faces the cut bared, one mesh with one table of what their shaders read.
use crate::{status, ENGINE};
use serde_json::{json, Value};
use telperion_core::{
    math::sort_by,
    mesh::{Severed, StandingTree},
    params,
    surface::{Between, FaceMesh, FaceVertex, PartedChunk, Stems, SurfaceChunk},
    tree::CutTool,
    wind::{GroundPlane, LooseTwig, WindSolver, WOOD_DENSITY},
    Error, Result, Solid,
};
use telperion_materials::cut;

/// A tree a page may cut, and its last cut.
pub(crate) struct Held {
    tree: StandingTree,
    look: [f32; 16],
    cut: Option<Severed>,
    /// Each chunk's wood that falls, and the way of each lighter stem.
    fell: Vec<Fell>,
    ways: Vec<f32>,
    faces: Faces,
}

/// What falls of one chunk, stem by stem.
#[derive(Default)]
struct Fell {
    indices: Vec<u16>,
    points: Vec<Between>,
    /// Each stem with wood here, and how many of those it has.
    stems: Vec<[usize; 3]>,
}

impl Fell {
    fn of(chunk: &PartedChunk, stems: &Stems) -> Self {
        let mut from = [0; 2];
        let mut runs: Vec<_> = (chunk.fell.iter())
            .map(|&(run, to)| (stems.of[run as usize], std::mem::replace(&mut from, to), to))
            .collect();
        sort_by(&mut runs, |a, b| a.0.cmp(&b.0));
        let mut out = Self::default();
        for (stem, from, to) in runs {
            let stem = stem as usize;
            let [indices, points] = [to[0] - from[0], to[1] - from[1]];
            match out.stems.last_mut() {
                Some(last) if last[0] == stem => {
                    last[1] += indices;
                    last[2] += points;
                }
                _ => out.stems.push([stem, indices, points]),
            }
            out.indices.extend(&chunk.indices[1][from[0]..to[0]]);
            out.points.extend(&chunk.divided[1][from[1]..to[1]]);
        }
        out
    }
}

/// Frames a second the fall of a lighter stem is told in, and seconds until it
/// is told no more, should the ground lie nowhere under it.
const FRAMES: f32 = 30.0;
const LONGEST: f32 = 30.0;

/// How `twigs` fall on to `ground` and lie down: frame by frame for each its
/// middle and its turn, seven numbers.
fn ways(twigs: &[LooseTwig], ground: GroundPlane) -> Vec<f32> {
    let mut out = Vec::new();
    if twigs.is_empty() {
        return out;
    }
    let mut solver = WindSolver::loose(twigs, &WindSolver::default());
    solver.apply_ground_planes(&vec![ground; twigs.len()]);
    for frame in 0..=(FRAMES * LONGEST) as u32 {
        solver.advance(frame as f32 / FRAMES, 0.0, 0.0, 0.0);
        for pose in solver.poses() {
            out.extend(&pose.base_world[..3]);
            out.extend(pose.base_quat);
        }
        if solver.lies() {
            break;
        }
    }
    out
}

/// The faces of one cut in one mesh.
#[derive(Default)]
pub(crate) struct Faces {
    positions: Vec<f32>,
    /// Four i16 a vertex: its normal, and how much of the sky it sees.
    normals: Vec<i16>,
    /// Three f32 a vertex: where its face's row starts in the table, the share
    /// of the way out, and which of two cuts it belongs to.
    places: Vec<f32>,
    indices: Vec<u32>,
    table: Vec<f32>,
}

fn names(v: &Value) -> Result<CutTool> {
    let unknown = Error::InvalidInput(
        "a tool is \"chainsaw\", \"handsaw\", \"axe\", \"break\" or its eleven numbers",
    );
    if let Some(numbers) = v.as_array() {
        let numbers: Option<Vec<f64>> = numbers.iter().map(Value::as_f64).collect();
        let numbers = numbers.and_then(|n| <[f64; CutTool::NUMBERS]>::try_from(n).ok());
        return numbers.map(CutTool::from_numbers).ok_or(unknown);
    }
    match v.as_str() {
        Some("chainsaw") => Ok(CutTool::CHAINSAW),
        Some("handsaw") => Ok(CutTool::HANDSAW),
        Some("axe") => Ok(CutTool::AXE),
        Some("break") => Ok(CutTool::BREAK),
        _ => Err(unknown),
    }
}

/// A point on a plane, and the way out.
fn plane(v: &Value) -> Option<([f64; 3], [f64; 3])> {
    let vector = |v: &Value| -> Option<[f64; 3]> {
        let numbers: Option<Vec<f64>> = v.as_array()?.iter().map(Value::as_f64).collect();
        numbers?.try_into().ok()
    };
    Some((vector(&v["point"])?, vector(&v["normal"])?))
}

/// The region of a cut: planes in the tree's own frame, each with the way out of
/// what is taken.
fn region(v: &Value) -> Result<Solid> {
    let unknown = Error::InvalidInput("a cut's region is planes, each a point and a normal");
    let planes: Option<Vec<_>> = v.as_array().and_then(|a| a.iter().map(plane).collect());
    let planes = planes.ok_or(unknown)?;
    Ok(Solid::from_world([0.0; 3], 0.0, &planes))
}

impl Held {
    /// Grows the tree the request describes and keeps it. The reply says what
    /// it is made of, by which a page tells its own tree is the same.
    pub(crate) fn of(request: &Value) -> Result<(Self, Value)> {
        let family = params::parse(request)?;
        let look = cut::look(&family.drawn_material());
        let tree = StandingTree::grow(family)?;
        let mesh = &tree.mesh;
        let wood = mesh.wood.iter().flat_map(|wood| &wood.chunks);
        let told = |c: &SurfaceChunk| {
            let sum = c.positions.iter().fold(0.0, |sum, &p| sum + f64::from(p));
            (c.positions.len() / 3, c.indices.len(), sum)
        };
        let made = json!({
            "chunks": wood.map(told).collect::<Vec<_>>(),
            "leaves": mesh.foliage.instances.len(),
            "flowers": mesh.organ.as_ref().map_or(0, |organ| organ.instances.len()),
            "prickles": mesh.thorns.as_ref().map_or(0, |t| t.foliage.instances.len()),
        });
        let held = Self {
            tree,
            look,
            cut: None,
            fell: Vec::new(),
            ways: Vec::new(),
            faces: Faces::default(),
        };
        Ok((held, made))
    }

    /// Cuts the tree. The reply names each chunk's way: 0 where all of it stays,
    /// one more than the stem where all falls with one that is a piece of its own,
    /// else a list of the stems that have wood in it, each with its indices and its
    /// points; null where nothing was cut. Of the `stems` it says the kilograms and the middle, and
    /// `own` how many weigh the `smallest` or more.
    pub(crate) fn cut(&mut self, request: &Value) -> Result<Value> {
        let tool = names(&request["tool"])?;
        let smallest = request["smallest"].as_f64().filter(|kg| *kg >= 0.0);
        let smallest = smallest.ok_or(Error::InvalidInput(
            "the smallest piece is kilograms, 0 or more",
        ))?;
        let lies = Error::InvalidInput("the ground of a cut is a point and a normal");
        let (point, up) = plane(&request["ground"]).ok_or(lies)?;
        let [point, up] = [point, up].map(|v| v.map(|v| v as f32));
        let ground = GroundPlane::new(point, up, 1.0, 0.6)?;
        self.cut = self.tree.cut(&region(&request["region"])?, &tool)?;
        let Some(cut) = &mut self.cut else {
            return Ok(Value::Null);
        };
        let density = f64::from(WOOD_DENSITY);
        let own = cut.stems.heavy(smallest / density);
        let of = |run: u32| cut.stems.of[run as usize];
        for hung in [&mut cut.leaves, &mut cut.flowers, &mut cut.prickles] {
            hung.iter_mut().for_each(|hung| hung[1] = of(hung[1]));
        }
        self.fell = (cut.wood.iter())
            .map(|chunk| Fell::of(chunk, &cut.stems))
            .collect();
        self.ways = ways(&self.tree.twigs(cut, own), ground);
        let way = |(chunk, fell): (&PartedChunk, &Fell)| {
            let whole = chunk.indices[0].is_empty() && chunk.divided[0].is_empty();
            match fell.stems[..] {
                [] => json!(0),
                [[stem, _, 0]] if whole && stem < own => json!(1 + stem),
                _ => json!(fell.stems),
            }
        };
        let told = |b: &telperion_core::surface::Bulk| {
            let at = b.centre();
            [b.volume * density, at.x, at.y, at.z]
        };
        let wood = self.tree.mesh.wood.iter().flat_map(|wood| &wood.chunks);
        let added = wood.skip(cut.wood.len()).map(|c| c.indices.len());
        // Whether any face has a finer mesh than its coarsest.
        let more = cut.ends.iter().any(|end| end.shape.coarsest() > Some(0));
        Ok(json!({
            "chunks": cut.wood.iter().zip(&self.fell).map(way).collect::<Vec<_>>(),
            "stems": cut.stems.bulk.iter().map(told).collect::<Vec<_>>(),
            "own": own,
            "added": added.collect::<Vec<_>>(),
            "seats": cut.edges.iter().map(|edge| edge.seat).collect::<Vec<_>>(),
            "runs": cut.ends.iter().map(|end| [end.run, of(end.run)]).collect::<Vec<_>>(),
            "bared": cut.bared.iter().map(|&run| [run, of(run)]).collect::<Vec<_>>(),
            "more": more,
        }))
    }

    /// Makes the faces of the last cut: the coarsest mesh each has, or the
    /// finest where `fine`. The reply says where the row of each starts.
    pub(crate) fn face(&mut self, fine: bool) -> Result<Value> {
        let cut = self.cut.as_ref();
        let cut = cut.ok_or(Error::InvalidInput("no cut to make faces of"))?;
        let mut faces = Faces {
            table: self.look.to_vec(),
            ..Faces::default()
        };
        let mut rows = Vec::new();
        for (k, end) in cut.ends.iter().enumerate() {
            let level = end
                .shape
                .coarsest()
                .map(|coarse| if fine { 0 } else { coarse });
            let maker = level.and_then(|level| end.shape.maker(level));
            let mesh = maker.and_then(|mut maker| maker.advance(&mut usize::MAX.clone()));
            let mesh = end
                .shape
                .joined(&mesh.unwrap_or_default(), &cut.edges[k].pieces);
            let row = cut::row(&mut faces.table, &cut.limbs, &end.saw, &cut.limbs.faces[k]);
            rows.push(row);
            faces.add(&mesh, row, open(cut, k))?;
        }
        self.faces = faces;
        Ok(json!(rows))
    }

    /// One buffer of the last cut, and its length in elements: of chunk `k`
    /// field 0 and 1 the indices that stay and that fall, u16, and 2 and 3 the
    /// points of divided triangles on either side, eight bytes each: two u16
    /// vertices and the f32 share of the way between them, those that fall stem
    /// by stem. Of the whole cut 4 the leaves that fall and 5 the flowers, two
    /// u32 each: which, and its stem; 6 to 10 the faces' positions, f32,
    /// normals, i16, places, f32, indices, u32, and table, f32; and 11 the ways
    /// of the lighter stems, f32 (`ways`); and 12 the prickles that fall, as 4.
    pub(crate) fn buffer(&self, field: u32, k: u32) -> (*const u8, usize) {
        fn of<T>(v: &[T]) -> (*const u8, usize) {
            (v.as_ptr().cast(), v.len())
        }
        let empty = (std::ptr::null(), 0);
        let Some(cut) = &self.cut else { return empty };
        let k = k as usize;
        let chunk = cut.wood.get(k).zip(self.fell.get(k));
        let faces = &self.faces;
        match (field, chunk) {
            (0, Some((chunk, _))) => of(&chunk.indices[0]),
            (1, Some((_, fell))) => of(&fell.indices),
            (2, Some((chunk, _))) => of(&chunk.divided[0]),
            (3, Some((_, fell))) => of(&fell.points),
            (4, _) => of(&cut.leaves),
            (5, _) => of(&cut.flowers),
            (6, _) => of(&faces.positions),
            (7, _) => of(&faces.normals),
            (8, _) => of(&faces.places),
            (9, _) => of(&faces.indices),
            (10, _) => of(&faces.table),
            (11, _) => of(&self.ways),
            (12, _) => of(&cut.prickles),
            _ => empty,
        }
    }
}

/// How much of the sky the limb a cut ended sees there.
fn open(cut: &Severed, k: usize) -> f32 {
    let run = &cut.limbs.runs[k];
    let end = &cut.limbs.points[(run.first + run.count - 1) as usize];
    end.sky_visibility.clamp(0.0, 1.0)
}

impl Faces {
    fn add(&mut self, mesh: &FaceMesh, row: usize, open: f32) -> Result<()> {
        let first = self.positions.len() / 3;
        let too_many = |_| Error::ResourceLimit("cut faces");
        let first = u32::try_from(first).map_err(too_many)?;
        u32::try_from(self.positions.len() / 3 + mesh.vertices.len()).map_err(too_many)?;
        let short = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        self.positions.reserve(3 * mesh.vertices.len());
        for v in &mesh.vertices {
            let FaceVertex {
                position,
                normal: [x, y, z],
                share,
                sky,
                past,
            } = *v;
            self.positions.extend(position);
            self.normals.extend([x, y, z, sky * open].map(short));
            self.places.extend([row as f32, share, past]);
        }
        self.indices.extend(mesh.indices.iter().map(|v| first + v));
        Ok(())
    }
}

/// Runs `act` on the held tree.
fn held(act: impl FnOnce(&mut Held, &Value) -> Result<Value>) -> u32 {
    ENGINE.with(|e| {
        let e = &mut *e.borrow_mut();
        let request = serde_json::from_slice(&e.input).unwrap_or(Value::Null);
        let result = match &mut e.held {
            Some(held) => act(held, &request),
            None => Err(Error::InvalidInput("no tree is held to be cut")),
        };
        status(e, result)
    })
}

/// Grows the family in the request buffer and holds it to be cut, until
/// `release` (`Held::of`).
#[no_mangle]
pub extern "C" fn cut_hold() -> u32 {
    #[cfg(any(target_arch = "wasm32", test))]
    crate::live::begin();
    ENGINE.with(|e| {
        let e = &mut *e.borrow_mut();
        e.held = None;
        let request = serde_json::from_slice(&e.input);
        let request = request.map_err(|_| Error::InvalidInput("malformed JSON request"));
        let result = request
            .and_then(|family| Held::of(&family))
            .map(|(held, made)| {
                e.held = Some(held);
                made
            });
        status(e, result)
    })
}
/// Cuts the held tree as the request says: `{"region": planes, "tool": tool}`.
#[no_mangle]
pub extern "C" fn cut_make() -> u32 {
    held(Held::cut)
}
/// Makes the faces of that cut, `fine` ones or the coarsest.
#[no_mangle]
pub extern "C" fn cut_face(fine: bool) -> u32 {
    held(|held, _| held.face(fine))
}
/// One buffer of the last cut (`Held::buffer`), and its length in elements.
#[no_mangle]
pub extern "C" fn cut_ptr(field: u32, chunk: u32) -> *const u8 {
    ENGINE
        .with(|e| (e.borrow().held.as_ref()).map_or(std::ptr::null(), |h| h.buffer(field, chunk).0))
}
#[no_mangle]
pub extern "C" fn cut_len(field: u32, chunk: u32) -> usize {
    ENGINE.with(|e| (e.borrow().held.as_ref()).map_or(0, |h| h.buffer(field, chunk).1))
}

#[cfg(test)]
mod tests;
