//! A tree held to be cut (`cut_hold`), and what its last cut did, as buffers:
//! each wood chunk's triangles by where they go, the placements that fall, and
//! the faces the cut bared, one mesh with one table of what their shaders read.
use crate::{status, ENGINE};
use serde_json::{json, Value};
use telperion_core::{
    mesh::{Severed, StandingTree},
    params,
    surface::{FaceMesh, FaceVertex, SurfaceChunk},
    tree::CutTool,
    Error, Result, Solid,
};
use telperion_materials::cut;

/// A tree a page may cut, and its last cut.
pub(crate) struct Held {
    tree: StandingTree,
    look: [f32; 16],
    cut: Option<Severed>,
    faces: Faces,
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

/// Numbers of a face's row before its years (`three_cut.wgsl`).
const ROW: usize = 36;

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

/// The region of a cut: planes in the tree's own frame, each a point on it and
/// the way out of what is taken.
fn region(v: &Value) -> Result<Solid> {
    let unknown = Error::InvalidInput("a cut's region is planes, each a point and a normal");
    let vector = |v: &Value| -> Option<[f64; 3]> {
        let numbers: Option<Vec<f64>> = v.as_array()?.iter().map(Value::as_f64).collect();
        numbers?.try_into().ok()
    };
    let plane = |v: &Value| Some((vector(&v["point"])?, vector(&v["normal"])?));
    let planes: Option<Vec<_>> = v.as_array().and_then(|a| a.iter().map(plane).collect());
    let planes = planes.ok_or(unknown)?;
    Ok(Solid::from_world([0.0; 3], 0.0, &planes))
}

/// Which way a chunk goes: 0 where all of it stays, 1 where all falls, 2 where
/// it parts or a cut took something off it.
fn way(chunk: &telperion_core::surface::PartedChunk) -> u8 {
    let [stays, falls] = &chunk.indices;
    let whole = !chunk.lost && chunk.divided.iter().all(Vec::is_empty);
    match (whole, falls.is_empty(), stays.is_empty()) {
        (true, true, _) => 0,
        (true, _, true) => 1,
        _ => 2,
    }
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
        });
        let held = Self {
            tree,
            look,
            cut: None,
            faces: Faces::default(),
        };
        Ok((held, made))
    }

    /// Cuts the tree. The reply names each chunk's way: 0 where all of it
    /// stays, 1 where all falls, 2 where it parts; null where nothing was cut.
    pub(crate) fn cut(&mut self, request: &Value) -> Result<Value> {
        let tool = names(&request["tool"])?;
        self.cut = self.tree.cut(&region(&request["region"])?, &tool)?;
        let Some(cut) = &self.cut else {
            return Ok(Value::Null);
        };
        let wood = self.tree.mesh.wood.iter().flat_map(|wood| &wood.chunks);
        let added = wood.skip(cut.wood.len()).map(|c| c.indices.len());
        // Whether any face has a finer mesh than its coarsest.
        let more = cut.ends.iter().any(|end| end.shape.coarsest() > Some(0));
        Ok(json!({
            "chunks": cut.wood.iter().map(way).collect::<Vec<_>>(),
            "added": added.collect::<Vec<_>>(),
            "seats": cut.edges.iter().map(|edge| edge.seat).collect::<Vec<_>>(),
            "runs": cut.ends.iter().map(|end| end.run).collect::<Vec<_>>(),
            "bared": cut.bared,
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
            let row = faces.row(cut, k);
            rows.push(row);
            faces.add(&mesh, row, open(cut, k))?;
        }
        self.faces = faces;
        Ok(json!(rows))
    }

    /// One buffer of the last cut, and its length in elements: of chunk `k`
    /// field 0 and 1 the indices that stay and that fall, u16, and 2 and 3 the
    /// points of divided triangles on either side, eight bytes each: two u16
    /// vertices and the f32 share of the way between them. Of the whole cut 4
    /// the leaves that fall and 5 the flowers, u32; 6 to 10 the faces'
    /// positions, f32, normals, i16, places, f32, indices, u32, and table, f32.
    pub(crate) fn buffer(&self, field: u32, k: u32) -> (*const u8, usize) {
        fn of<T>(v: &[T]) -> (*const u8, usize) {
            (v.as_ptr().cast(), v.len())
        }
        let empty = (std::ptr::null(), 0);
        let Some(cut) = &self.cut else { return empty };
        let chunk = cut.wood.get(k as usize);
        let faces = &self.faces;
        match (field, chunk) {
            (0 | 1, Some(chunk)) => of(&chunk.indices[field as usize]),
            (2 | 3, Some(chunk)) => of(&chunk.divided[field as usize - 2]),
            (4, _) => of(&cut.leaves),
            (5, _) => of(&cut.flowers),
            (6, _) => of(&faces.positions),
            (7, _) => of(&faces.normals),
            (8, _) => of(&faces.places),
            (9, _) => of(&faces.indices),
            (10, _) => of(&faces.table),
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
    /// Writes down what the shaders read of face `k`; where that starts.
    fn row(&mut self, cut: &Severed, k: usize) -> usize {
        let (saw, face) = (&cut.ends[k].saw, &cut.limbs.faces[k]);
        let start = self.table.len();
        // A number of thirty-two bits is two a float holds.
        let halves = |v: u32| [(v & 0xffff) as f32, (v >> 16) as f32];
        let years = (start + ROW) as f32;
        self.table.extend(cut::place(saw));
        self.table.extend(cut::marks(saw));
        self.table.extend(halves(saw.seed));
        self.table.extend(halves(face.wood));
        let taper = cut::taper(&cut.limbs, saw);
        let (sawn, count) = (face.sawn as f32, face.rings.len() as f32);
        self.table
            .extend([taper, years, sawn, count, face.heartwood]);
        self.table.resize(start + ROW, 0.0);
        self.table.extend(&face.rings);
        // A row starts at a whole vector.
        self.table.resize(self.table.len().next_multiple_of(4), 0.0);
        start
    }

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
