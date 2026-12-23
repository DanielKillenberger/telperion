//! One owned engine per Wasm instance. No caller pointers enter native code.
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
    revision: u32,
}
thread_local! { static ENGINE: RefCell<Engine> = RefCell::new(Engine::default()); }
thread_local! { static MASK: RefCell<([f32; 9], Vec<u8>)> = const { RefCell::new(([0.0; 9], Vec::new())) }; }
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
            e.metadata = json!({"error": message, "code": code})
                .to_string()
                .into_bytes();
            code
        }
    }
}
fn reserve<T: Default + Clone>(v: &mut Vec<T>, len: usize) -> Result<()> {
    v.clear();
    v.try_reserve(len)
        .map_err(|_| Error::ResourceLimit("binding allocation"))?;
    v.resize(len, T::default());
    Ok(())
}
#[no_mangle]
pub extern "C" fn request_alloc(len: u32) -> u32 {
    ENGINE.with(|e| {
        let mut e = e.borrow_mut();
        e.input.clear();
        let result = if len > 65536 {
            Err(Error::InvalidInput("request exceeds 64 KiB"))
        } else {
            reserve(&mut e.input, len as usize)
        };
        status(&mut e, result.map(|_| json!(null)))
    })
}
#[no_mangle]
pub extern "C" fn request_ptr() -> *const u8 {
    ENGINE.with(|e| e.borrow().input.as_ptr())
}
/// The outline of the leaf slot 37 describes, one byte of alpha a texel of a
/// square, and its length: zero where nothing cuts the leaf. Drawn when it is
/// asked for, so a build nobody draws leaves from pays nothing. It reads no
/// engine state, and the last leaf's is held for the next tree of its kind.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn leaf_mask(
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: f32,
    g: f32,
    h: f32,
    roundness: f32,
) -> usize {
    let leaf = [a, b, c, d, e, f, g, h, roundness];
    MASK.with(|held| {
        let mut held = held.borrow_mut();
        if held.0 != leaf {
            let outline = [a, b, c, d, e, f, g, h];
            let mask = telperion_materials::outline::leaf_mask(&outline, roundness);
            *held = (leaf, mask.unwrap_or_default());
        }
        held.1.len()
    })
}
#[no_mangle]
pub extern "C" fn leaf_mask_ptr() -> *const u8 {
    MASK.with(|held| held.borrow().1.as_ptr())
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
        // Per-vertex organ kinds and one RGBA8 development word per placement.
        35 => of(&o.organ_coords),
        36 => o.organ.as_ref().map_or(EMPTY, |i| of(&i.development)),
        // Beside slot 15: the nine values `leaf_mask` takes.
        37 => of(&o.outline),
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
/// built with motion. The metadata's `surfaceChunks` counts the chunks; any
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
