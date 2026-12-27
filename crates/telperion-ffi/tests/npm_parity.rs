//! A tree from C is npm's tree: one family, one seed and one age grow the
//! same wood, leaves and flowers in the same places through both bindings.
//! npm's is run natively; `tests/parity.test.ts` holds that to the Wasm.
use serde_json::Value;
use std::collections::HashSet;
use std::ffi::{CStr, CString};
use std::{ptr, slice};
use telperion_core::{
    foliage::{Leaf, Reference},
    math::Vec3,
    params, presets,
};
use telperion_ffi::*;

/// The places of a tree's wood, leaves and flowers, as bits.
#[derive(PartialEq)]
struct Tree {
    wood: Vec<[u32; 3]>,
    /// The place of every triangle's every corner, in the order drawn.
    corners: Vec<[u32; 3]>,
    leaves: Vec<[u32; 16]>,
    flowers: Vec<[u32; 16]>,
}

fn bits(m: [f32; 16]) -> [u32; 16] {
    m.map(f32::to_bits)
}

fn places(at: &[f32]) -> Vec<[u32; 3]> {
    let corners = at.chunks_exact(3);
    corners
        .map(|p| [p[0], p[1], p[2]].map(f32::to_bits))
        .collect()
}

fn from_npm(family: &str) -> Tree {
    let request = format!(
        r#"{{"family":{family},"outputs":{{"surface":true,"foliage":true,"mask":false}}}}"#
    );
    assert_eq!(telperion_wasm::request_alloc(request.len() as u32), 0);
    let into = telperion_wasm::request_ptr().cast_mut();
    unsafe { ptr::copy_nonoverlapping(request.as_ptr(), into, request.len()) };
    let status = telperion_wasm::build();
    let meta = telperion_wasm::metadata_ptr();
    let meta = unsafe { slice::from_raw_parts(meta, telperion_wasm::metadata_len()) };
    assert_eq!(status, 0, "{}", String::from_utf8_lossy(meta));
    let meta: Value = serde_json::from_slice(meta).unwrap();

    let place = |v: &Value| {
        let at = |i: usize| v[i].as_f64().unwrap();
        Vec3::new(at(0), at(1), at(2))
    };
    let placed = |slot: u32, name: &str| -> Vec<[u32; 16]> {
        let words = telperion_wasm::buffer_len(slot);
        if words == 0 {
            return Vec::new();
        }
        let leaves = telperion_wasm::buffer_ptr(slot).cast::<Leaf>();
        let leaves = unsafe { slice::from_raw_parts(leaves, words / 3) };
        let reference = Reference {
            min: place(&meta[name]["min"]),
            extent: place(&meta[name]["extent"]),
        };
        leaves.iter().map(|&l| bits(reference.unpack(l))).collect()
    };
    let (mut wood, mut corners) = (Vec::new(), Vec::new());
    for chunk in 0..meta["surfaceChunks"].as_u64().unwrap() as u32 {
        let at = telperion_wasm::chunk_ptr(chunk, 0).cast::<f32>();
        let at = unsafe { slice::from_raw_parts(at, telperion_wasm::chunk_len(chunk, 0)) };
        let at = places(at);
        // The indices are local to their chunk.
        let index = telperion_wasm::chunk_ptr(chunk, 2).cast::<u16>();
        let index = unsafe { slice::from_raw_parts(index, telperion_wasm::chunk_len(chunk, 2)) };
        corners.extend(index.iter().map(|&i| at[usize::from(i)]));
        wood.extend(at);
    }
    Tree {
        wood,
        corners,
        leaves: placed(5, "foliageReference"),
        flowers: placed(29, "organReference"),
    }
}

fn from_c(family: &str, seed: u32, age: u32) -> Tree {
    let family = CString::new(family).unwrap();
    let ok = |status| {
        let why = unsafe { CStr::from_ptr(telperion_last_error()) };
        assert_eq!(status, TelperionStatus::Ok, "{why:?}");
    };
    unsafe {
        let (mut session, mut mesh) = (ptr::null_mut(), ptr::null_mut());
        let create = telperion_session_create(family.as_ptr(), seed, age, &mut session);
        ok(create);
        ok(telperion_session_step_year(session, age, ptr::null_mut()));
        let at = f64::from(age);
        ok(telperion_session_build_mesh(
            session, at, 0.0, 1.0, 0, &mut mesh,
        ));
        let mut wood = std::mem::MaybeUninit::<TelperionWoodView>::uninit();
        let mut foliage = std::mem::MaybeUninit::<TelperionFoliageView>::uninit();
        ok(telperion_mesh_wood(mesh, wood.as_mut_ptr()));
        ok(telperion_mesh_foliage(mesh, foliage.as_mut_ptr()));
        let (wood, foliage) = (wood.assume_init(), foliage.assume_init());
        let at = slice::from_raw_parts(wood.positions, 3 * wood.vertex_count as usize);
        let placed = slice::from_raw_parts(foliage.instances, foliage.total_count as usize);
        let placed: Vec<_> = placed.iter().map(|i| bits(i.transform)).collect();
        let (leaves, flowers) = placed.split_at(foliage.leaf_count as usize);
        let index = slice::from_raw_parts(wood.indices, wood.index_count as usize);
        let at = places(at);
        let tree = Tree {
            corners: index.iter().map(|&i| at[i as usize]).collect(),
            wood: at,
            leaves: leaves.to_vec(),
            flowers: flowers.to_vec(),
        };
        telperion_mesh_free(mesh);
        telperion_session_free(session);
        tree
    }
}

#[test]
fn c_and_npm_grow_the_same_tree_from_the_same_family() {
    // Slender enough that C raises no bark out of the wood, which npm leaves
    // to its shader.
    for (species, seed, age, flowers) in [
        ("norway-spruce", 4_000_000_007, 8, false),
        ("silver-birch", 7, 9, false),
        ("yoshino-cherry", 42, 9, true),
    ] {
        let mut family = presets::by_identity(species).unwrap();
        family.skeleton.seed = seed;
        family.age = f64::from(age);
        // A number no float holds: C rounded its parameters to floats once.
        family.traits.form.lateral_angle_target += 1e-9;
        let family = params::metadata(&family).to_string();
        let (npm, mut c) = (from_npm(&family), from_c(&family, seed, age));
        println!(
            "{species}: {} wood vertices, {} leaves, {} flowers",
            npm.wood.len(),
            npm.leaves.len(),
            npm.flowers.len()
        );
        assert!(!npm.wood.is_empty() && !npm.leaves.is_empty());
        assert_eq!(!npm.flowers.is_empty(), flowers);
        // C writes the vertices along the bark's seam once more, at the end.
        assert!(c.wood.len() >= npm.wood.len());
        let grown: HashSet<_> = npm.wood.iter().collect();
        let seam = c.wood.split_off(npm.wood.len());
        assert!(seam.iter().all(|at| grown.contains(at)), "{species}");
        assert!(c == npm, "{species}: C and npm part");
    }
}
