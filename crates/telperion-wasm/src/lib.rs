//! One owned engine per Wasm instance. No caller pointers enter native code.
mod cut;
mod generate;
#[cfg(any(target_arch = "wasm32", test))]
mod live;
#[cfg(all(target_arch = "wasm32", feature = "measure-ceiling"))]
mod measured;
mod motion;
use generate::{generate, Output};
use serde_json::{json, Value};
use std::cell::RefCell;
use telperion_core::{params, Error, Result};
use telperion_materials::{cpu, BarkBakeInputs, LeafBakeInputs};

#[cfg(all(target_arch = "wasm32", not(feature = "measure-ceiling")))]
#[global_allocator]
static ALLOCATOR: live::Counting = live::Counting;
#[cfg(all(target_arch = "wasm32", feature = "measure-ceiling"))]
#[global_allocator]
static ALLOCATOR: measured::Measured = measured::Measured;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn now() -> f64;
}
pub(crate) fn clock() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { now() }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}
#[derive(Default)]
struct Engine {
    input: Vec<u8>,
    output: Output,
    metadata: Vec<u8>,
    /// The two maps last baked (`bake`).
    maps: [Vec<u8>; 2],
    revision: u32,
    /// A tree held to be cut (`cut_hold`).
    held: Option<cut::Held>,
}
thread_local! { static ENGINE: RefCell<Engine> = RefCell::new(Engine::default()); }
fn status(e: &mut Engine, result: Result<Value>) -> u32 {
    match result {
        Ok(v) => {
            e.metadata = v.to_string().into_bytes();
            0
        }
        Err(err) => {
            let (code, message) = match err {
                Error::InvalidInput(m) => (1, m.to_string()),
                Error::InvalidValue { field, value } => (1, format!("{field} = {value}")),
                Error::ResourceLimit(m) => (2, m.to_string()),
                e @ Error::Memory { .. } => (2, e.to_string()),
            };
            refuse(e, code, &message)
        }
    }
}
fn refuse(e: &mut Engine, code: u32, message: &str) -> u32 {
    e.metadata = json!({"error": message, "code": code})
        .to_string()
        .into_bytes();
    code
}
fn reserve<T: Default + Clone>(v: &mut Vec<T>, len: usize) -> Result<()> {
    v.clear();
    v.try_reserve(len)
        .map_err(|_| Error::ResourceLimit("binding allocation"))?;
    v.resize(len, T::default());
    Ok(())
}
fn alloc(len: u32, most: usize, too_large: &'static str) -> u32 {
    ENGINE.with(|e| {
        let mut e = e.borrow_mut();
        e.input.clear();
        let result = if len as usize > most {
            Err(Error::InvalidInput(too_large))
        } else {
            reserve(&mut e.input, len as usize)
        };
        status(&mut e, result.map(|_| json!(null)))
    })
}
#[no_mangle]
pub extern "C" fn request_alloc(len: u32) -> u32 {
    alloc(len, 65536, "request exceeds 64 KiB")
}
/// `request_alloc` for `open_saved`, whose document holds more than a request.
#[no_mangle]
pub extern "C" fn saved_alloc(len: u32) -> u32 {
    alloc(len, params::saved::LIMIT, params::saved::TOO_LARGE)
}
#[no_mangle]
pub extern "C" fn request_ptr() -> *const u8 {
    ENGINE.with(|e| e.borrow().input.as_ptr())
}
#[no_mangle]
pub extern "C" fn metadata_ptr() -> *const u8 {
    ENGINE.with(|e| e.borrow().metadata.as_ptr())
}
#[no_mangle]
pub extern "C" fn metadata_len() -> usize {
    ENGINE.with(|e| e.borrow().metadata.len())
}
#[no_mangle]
pub extern "C" fn preset(id: u32) -> u32 {
    ENGINE.with(|e| {
        let mut e = e.borrow_mut();
        status(&mut e, params::preset(id).map(|f| params::metadata(&f)))
    })
}
/// The saved tree in the request buffer as today's parameters, whole.
#[no_mangle]
pub extern "C" fn open_saved() -> u32 {
    ENGINE.with(|e| {
        let mut e = e.borrow_mut();
        match params::saved::read(&e.input) {
            Ok(family) => status(&mut e, Ok(params::saved::stated(&family))),
            Err(why) => refuse(&mut e, 1, &why),
        }
    })
}
/// Generated catalogue carries explicit identities and stable numeric ABI IDs.
#[no_mangle]
pub extern "C" fn catalogue() -> u32 {
    ENGINE.with(|e| {
        let mut e = e.borrow_mut();
        let entries: Vec<_> = params::CATALOGUE
            .iter()
            .map(|&(abi_id, id, name, note)| {
                json!({"abiId": abi_id, "id": id, "name": name, "note": note,
                "family": params::metadata(&params::preset(abi_id).expect("catalogue identity"))})
            })
            .collect();
        status(&mut e, Ok(json!(entries)))
    })
}
/// The phytomers the last grown tree kept, in the measurement build alone
/// (`scripts/wasm-ceiling.mjs`); it reads no engine state, so it answers
/// after a trap.
#[cfg(feature = "measure-ceiling")]
#[no_mangle]
pub extern "C" fn measured_kept() -> usize {
    telperion_core::memory::KEPT.load(std::sync::atomic::Ordering::Relaxed)
}
/// One of the measurement allocator's records as u32 words
/// (`measured::words`), and its length in words.
/// The request the machine refused in the last build, four u32 words
/// (`live::REFUSED`); it reads no engine state, so it answers after a trap.
#[cfg(any(target_arch = "wasm32", test))]
#[no_mangle]
pub extern "C" fn refusal_ptr() -> *const u32 {
    live::REFUSED.as_ptr().cast()
}
/// A stage tag's name, as bytes and their length (`stage::name`).
#[no_mangle]
pub extern "C" fn stage_name_ptr(tag: u32) -> *const u8 {
    telperion_core::memory::stage::name(tag).as_ptr()
}
#[no_mangle]
pub extern "C" fn stage_name_len(tag: u32) -> usize {
    telperion_core::memory::stage::name(tag).len()
}
#[cfg(all(target_arch = "wasm32", feature = "measure-ceiling"))]
#[no_mangle]
pub extern "C" fn measured_words(kind: u32) -> *const u32 {
    measured::words(kind).0
}
#[cfg(all(target_arch = "wasm32", feature = "measure-ceiling"))]
#[no_mangle]
pub extern "C" fn measured_words_len(kind: u32) -> usize {
    measured::words(kind).1
}
#[no_mangle]
pub extern "C" fn release() {
    ENGINE.with(|e| {
        let mut e = e.borrow_mut();
        e.output = Output::default();
        e.held = None;
        e.input.clear();
        e.revision = e.revision.wrapping_add(1);
    });
}
#[no_mangle]
pub extern "C" fn build() -> u32 {
    #[cfg(any(target_arch = "wasm32", test))]
    live::begin();
    ENGINE.with(|e| {
        let mut e = e.borrow_mut();
        e.output = Output::default();
        telperion_core::memory::stage::at(telperion_core::memory::stage::BEFORE);
        e.revision = e.revision.wrapping_add(1);
        let result = serde_json::from_slice(&e.input)
            .map_err(|_| Error::InvalidInput("malformed JSON request"))
            .and_then(generate);
        let result = result.map(|(output, mut meta)| {
            e.output = output;
            meta["revision"] = json!(e.revision);
            meta
        });
        status(&mut e, result)
    })
}
/// Bakes the two maps of a bark or a leaf `edge` texels a side, from the f32
/// inputs in the request buffer: sixteen are a bark's, twenty a leaf's (the
/// build metadata's `maps`); twelve are a bark's stored by 0.6.2, whose
/// plates had one shape. Each map is RGBA8 and holds its mips one after
/// the other, down to one texel. The last tree built stays as it is.
#[no_mangle]
pub extern "C" fn bake(edge: u32) -> u32 {
    ENGINE.with(|e| {
        let mut e = e.borrow_mut();
        let baked = maps(&e.input, edge);
        let result = baked.map(|maps| {
            e.maps = maps;
            json!(null)
        });
        status(&mut e, result)
    })
}
fn maps(input: &[u8], edge: u32) -> Result<[Vec<u8>; 2]> {
    if !edge.is_power_of_two() || edge < 4 {
        return Err(Error::InvalidInput("a map's edge is a power of two from 4"));
    }
    let mut values: Vec<f32> = input
        .as_chunks()
        .0
        .iter()
        .map(|&b| f32::from_le_bytes(b))
        .collect();
    if values.iter().any(|v| !v.is_finite()) {
        return Err(Error::InvalidInput("a map's inputs are finite"));
    }
    if values.len() == 12 {
        values.extend([1.0, 0.0, 0.0, 0.0]);
    }
    let baked = if let Ok(values) = values[..].try_into() {
        cpu::bake_bark_maps(&BarkBakeInputs { values }, edge, true)
    } else if let Ok(values) = values[..].try_into() {
        let geometry = 0;
        cpu::bake_leaf_maps(&LeafBakeInputs { values, geometry }, edge, true)
    } else {
        return Err(Error::InvalidInput(
            "a bark's maps take sixteen inputs and a leaf's twenty",
        ));
    };
    Ok([baked.atlas_a, baked.atlas_b])
}
/// One of the two maps last baked, and its length in bytes.
#[no_mangle]
pub extern "C" fn map_ptr(n: usize) -> *const u8 {
    ENGINE.with(|e| {
        e.borrow()
            .maps
            .get(n)
            .map_or(std::ptr::null(), |m| m.as_ptr())
    })
}
#[no_mangle]
pub extern "C" fn map_len(n: usize) -> usize {
    ENGINE.with(|e| e.borrow().maps.get(n).map_or(0, Vec::len))
}
const EMPTY: (*const u8, usize) = (std::ptr::null(), 0);
/// One output buffer by slot, as bytes and its length in elements; any
/// other slot is empty.
fn slot(o: &Output, slot: u32) -> (*const u8, usize) {
    fn of<T>(v: &[T]) -> (*const u8, usize) {
        (v.as_ptr().cast(), v.len())
    }
    match slot {
        3 => of(&o.element_positions),
        4 => of(&o.element_indices),
        5 => (
            o.instances.leaves.as_ptr().cast(),
            o.instances.leaves.len() * telperion_core::foliage::WORDS,
        ),
        6 => of(&o.structure),
        7 => of(&o.topology),
        // The field's grid, one byte a cell: wood 1, foliage 2, flowers 4. Slots 9
        // to 13 held the removed field snapshot.
        8 => of(&o.field.occupancy),
        // Slots 0 to 2 and 14 held the flat wood; `chunk_ptr` reads its
        // chunks now.
        15 => of(&o.element_coords),
        // Slots 16 to 18 held the removed growth path's buffers.
        // Beside the occupancy bits in slot 8: one f32 leaf-count
        // estimate and one u32 limb id (u32::MAX for none) per cell.
        19 => of(&o.field.leaves),
        20 => of(&o.field.limbs),
        // Slots 21 to 24 and 26 held the removed field snapshot's plan.
        // Beside slots 19 and 20: one f32 wood radius per cell, the
        // thickest wood sweep reaching it in metres, zero without wood.
        25 => of(&o.field.wood_radii),
        // The flowers, as slots 3 to 5 are the leaves: their element's
        // positions and indices, and three u32 words a floret against the
        // metadata's `organReference`. Empty where nothing flowers.
        27 => of(&o.organ_positions),
        28 => of(&o.organ_indices),
        29 => o.organ.as_ref().map_or((std::ptr::null(), 0), |i| {
            (
                i.leaves.as_ptr().cast(),
                i.leaves.len() * telperion_core::foliage::WORDS,
            )
        }),
        // Beside slot 25: one f32 a cell, the florets whose seat lies in
        // it (fn-316).
        30 => of(&o.field.flowers),
        // A tree built with motion: the limb of each leaf and of each
        // floret, one u32 a placement; the limbs' poses, twenty f32 a limb,
        // rewritten by `motion_advance`; and two u32 a limb, its parent
        // (`u32::MAX` at a root) and its order.
        31 => o.motion.as_ref().map_or(EMPTY, |m| of(&m.foliage)),
        32 => o.motion.as_ref().map_or(EMPTY, |m| of(&m.organ)),
        33 => o.motion.as_ref().map_or(EMPTY, |m| {
            let poses = m.poses();
            (poses.as_ptr().cast(), poses.len() * motion::POSE_FLOATS)
        }),
        34 => o.motion.as_ref().map_or(EMPTY, |m| of(&m.links)),
        // Two f32 a vertex of the flowers' element, its coords; and one RGBA8
        // development word per placement.
        35 => of(&o.organ_coords),
        36 => o.organ.as_ref().map_or(EMPTY, |i| of(&i.development)),
        // Beside slot 15: the leaf's outline, one byte of alpha a texel of a
        // square; empty where nothing cuts the leaf or `mask` was declined.
        37 => of(&o.mask),
        // Beside slots 6 and 7: five f64 a root station, position, half-height
        // and half-width, and one u32 a run, one past its last station.
        38 => of(&o.roots),
        39 => of(&o.root_ends),
        // The share of the sky each leaf and each floret sees, one byte a
        // placement; empty where the tree's light was not kept.
        40 => of(&o.instances.sky_visibility),
        41 => o.organ.as_ref().map_or(EMPTY, |i| of(&i.sky_visibility)),
        // The levels of the leaf's mesh and of the flower's, over the vertices
        // of slots 3 and 27; the metadata's `foliageLevels` and `organLevels`
        // hold each one's first index, the one past its last and its error.
        42 => of(&o.element_levels),
        43 => of(&o.organ_levels),
        // Beside slot 15: how each vertex's blade shows, one byte
        // (`frame::flat`).
        44 => of(&o.element_blades),
        // Beside slots 27 and 36, where the flowers have become cones: six
        // f32 a vertex, the foot its scale turns about and the turn that shuts
        // it; and two bytes a placement, how large its scales are and how far
        // they stand open.
        45 => {
            let hinges = &o.organ_hinges;
            (hinges.as_ptr().cast(), 6 * hinges.len())
        }
        46 => o
            .organ
            .as_ref()
            .map_or(EMPTY, |i| (i.scales.as_ptr().cast(), 2 * i.scales.len())),
        // The prickles on its bark, as slots 27 to 29, 41 and 43 are the
        // flowers, but one f32 a vertex, how far up it is, for the coords; and
        // where the tree moves the limb of each. 53 is one f32 a prickle, its
        // width across its limb as a share of its form.
        47 => o.prickles.as_ref().map_or(EMPTY, |p| of(&p.positions)),
        48 => o.prickles.as_ref().map_or(EMPTY, |p| of(&p.up)),
        49 => o.prickles.as_ref().map_or(EMPTY, |p| of(&p.levels)),
        50 => o.prickles.as_ref().map_or(EMPTY, |p| {
            let leaves = &p.instances.leaves;
            let words = leaves.len() * telperion_core::foliage::WORDS;
            (leaves.as_ptr().cast(), words)
        }),
        51 => o
            .prickles
            .as_ref()
            .map_or(EMPTY, |p| of(&p.instances.sky_visibility)),
        52 => o.motion.as_ref().map_or(EMPTY, |m| of(&m.prickles)),
        53 => o.prickles.as_ref().map_or(EMPTY, |p| of(&p.widths)),
        _ => EMPTY,
    }
}
#[no_mangle]
pub extern "C" fn buffer_ptr(n: u32) -> *const u8 {
    ENGINE.with(|e| slot(&e.borrow().output, n).0)
}
/// Elements, not bytes, in one output buffer (`buffer_ptr`).
#[no_mangle]
pub extern "C" fn buffer_len(n: u32) -> usize {
    ENGINE.with(|e| slot(&e.borrow().output, n).1)
}
/// One field of wood chunk `chunk`, as bytes: 0 its positions, three f32 a
/// vertex; 1 its normals, two i16 a vertex, octahedral; 2 its indices, u16
/// local to the chunk; 3 the limb of each vertex, one u32, where the tree was
/// built with motion; 4 the share of the sky each vertex sees, one u8; 5 its
/// shares of mature bark and of young shoot, two u8; 6 its place on the bark,
/// two unorm16 (`encode::coord`); 7 the wood's radius there, one unorm16
/// (`encode::girth`), both over the metadata's `surfaceAlong`. The metadata's `surfaceChunks` counts the chunks; any
/// other chunk or field is empty.
fn chunk_field(o: &Output, chunk: u32, field: u32) -> (*const u8, usize) {
    if field == 3 {
        let ids = o.motion.as_ref().and_then(|m| m.wood.get(chunk as usize));
        return ids.map_or(EMPTY, |ids| (ids.as_ptr().cast(), ids.len()));
    }
    let chunk = o
        .surface
        .as_ref()
        .and_then(|s| s.chunks.get(chunk as usize));
    match (chunk, field) {
        (Some(c), 0) => (c.positions.as_ptr().cast(), c.positions.len()),
        (Some(c), 1) => (c.normals.as_ptr().cast(), c.normals.len()),
        (Some(c), 2) => (c.indices.as_ptr().cast(), c.indices.len()),
        (Some(c), 4) => (c.sky_visibility.as_ptr(), c.sky_visibility.len()),
        (Some(c), 5) => (c.ages.as_ptr(), c.ages.len()),
        (Some(c), 6) => (c.coords.as_ptr().cast(), c.coords.len()),
        (Some(c), 7) => (c.girths.as_ptr().cast(), c.girths.len()),
        _ => (std::ptr::null(), 0),
    }
}
#[no_mangle]
pub extern "C" fn chunk_ptr(chunk: u32, field: u32) -> *const u8 {
    ENGINE.with(|e| chunk_field(&e.borrow().output, chunk, field).0)
}
/// Elements, not bytes, in one field of one wood chunk (`chunk_ptr`).
#[no_mangle]
pub extern "C" fn chunk_len(chunk: u32, field: u32) -> usize {
    ENGINE.with(|e| chunk_field(&e.borrow().output, chunk, field).1)
}
/// One field of step `step`: of its foliage 0 the positions, three f32 a
/// vertex, 1 the normals, four i8, 2 the indices, u32, 3 the coords, two f32,
/// 4 the placement each vertex stands for, u32, and 5 the share of the sky it
/// sees, u8; of its wood 6 to 8 as 0 to 2, 9 the bark's ages, two u8 a
/// vertex, and 10 as 5. The metadata's `steps` counts the steps; past them
/// come the twigs for a view from close by, wood alone. Any other step or
/// field is empty.
fn step_field(o: &Output, step: u32, field: u32) -> (*const u8, usize) {
    fn of<T>(v: &[T]) -> (*const u8, usize) {
        (v.as_ptr().cast(), v.len())
    }
    let (step, near) = (o.steps.get(step as usize), step as usize == o.steps.len());
    let twigs = o.twigs.as_ref().filter(|_| near).map(|t| &t.wood);
    let Some(w) = step.map(|s| &s.wood).or(twigs) else {
        return EMPTY;
    };
    let none = Default::default();
    let f = step.map_or(&none, |s| &s.foliage);
    match field {
        0 => of(&f.positions),
        1 => of(&f.normals),
        2 => of(&f.indices),
        3 => of(&f.coords),
        4 => of(&f.placements),
        5 => of(&f.sky_visibility),
        6 => of(&w.positions),
        7 => of(&w.normals),
        8 => of(&w.indices),
        9 => of(&w.bark_ages),
        10 => of(&w.sky_visibility),
        _ => EMPTY,
    }
}
#[no_mangle]
pub extern "C" fn step_ptr(step: u32, field: u32) -> *const u8 {
    ENGINE.with(|e| step_field(&e.borrow().output, step, field).0)
}
/// Elements, not bytes, in one field of one step (`step_ptr`).
#[no_mangle]
pub extern "C" fn step_len(step: u32, field: u32) -> usize {
    ENGINE.with(|e| step_field(&e.borrow().output, step, field).1)
}
/// Runs `act` on the motion of build `revision` with the bytes last written
/// to the request buffer. A handle whose build the engine no longer holds,
/// or that was built without motion, is refused by name.
fn moving(revision: u32, act: impl FnOnce(&mut motion::Motion, &[u8]) -> Result<()>) -> u32 {
    ENGINE.with(|e| {
        let e = &mut *e.borrow_mut();
        let held = e.output.motion.as_mut().filter(|_| e.revision == revision);
        let result = match held {
            Some(motion) => act(motion, &e.input),
            None => Err(Error::InvalidInput(
                "this tree's motion is gone: its engine has built or released since",
            )),
        };
        match result {
            Ok(()) => 0,
            Err(error) => status(e, Err(error)),
        }
    })
}
/// The wind the limbs of build `revision` stand in from the next
/// `motion_advance` on (`Motion::set_wind`).
#[no_mangle]
pub extern "C" fn motion_wind(revision: u32, strength: f64, degrees: f64, gust: f64) -> u32 {
    moving(revision, |m, _| m.set_wind(strength, degrees, gust))
}
/// Replaces the contacts on build `revision` with those packed in the
/// request buffer (`request_alloc`, `Motion::set_contacts`).
#[no_mangle]
pub extern "C" fn motion_contacts(revision: u32) -> u32 {
    moving(revision, |m, packed| m.set_contacts(packed))
}
/// Steps the limbs of build `revision` to `seconds`; slot 33 then holds
/// their poses.
#[no_mangle]
pub extern "C" fn motion_advance(revision: u32, seconds: f32) -> u32 {
    moving(revision, |m, _| m.advance(seconds))
}
/// Whether the limbs of build `revision` stand at rest: 1, or 0 while they
/// move; 2 with the refusal in the metadata where the handle is stale.
#[no_mangle]
pub extern "C" fn motion_settled(revision: u32) -> u32 {
    let mut settled = false;
    let refused = moving(revision, |m, _| {
        settled = m.settled();
        Ok(())
    });
    match refused {
        0 => u32::from(settled),
        _ => 2,
    }
}
