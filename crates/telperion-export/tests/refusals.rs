//! What `write` cannot draw is refused by name, and a full wood chunk's
//! last vertex is indexed in thirty-two bits, since glTF reserves 65,535 in
//! sixteen.
mod glb;
use glb::parse;
use telperion_core::{
    colliders::Capsule,
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::{Family, Preset},
    surface::{SurfaceChunk, CHUNK_VERTICES},
    Error,
};
use telperion_export::{write, Fit, Scene};

fn young_oak() -> Family {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 15.0;
    family
}

fn scene<'a>(mesh: &'a TreeMesh, family: &'a Family, colliders: &'a [Capsule]) -> Scene<'a> {
    Scene {
        mesh,
        material: &family.material,
        bloom: &family.bloom,
        rig: None,
        colliders,
        scaffold: Fit::default(),
    }
}

#[test]
fn a_full_chunks_last_vertex_is_indexed_in_thirty_two_bits() {
    let family = young_oak();
    let mut built = mesh::build(&family).unwrap();
    let n = CHUNK_VERTICES;
    let full = SurfaceChunk {
        positions: (0..n * 3).map(|i| (i % 7) as f32).collect(),
        normals: vec![0; n * 2],
        coords: vec![0; n * 2],
        sky_visibility: Vec::new(),
        ages: Vec::new(),
        girths: Vec::new(),
        indices: vec![0, 1, (n - 1) as u16],
    };
    built.wood.as_mut().unwrap().chunks.push(full);
    let g = parse(&write(&scene(&built, &family, &[])).unwrap());
    let wood = g
        .array("meshes")
        .iter()
        .find(|m| m["name"] == "wood")
        .unwrap();
    let primitives = wood["primitives"].as_array().unwrap();
    let last = primitives.last().unwrap()["indices"].as_u64().unwrap() as usize;
    assert_eq!(g.array("accessors")[last]["componentType"], 5125);
    assert_eq!(g.uints(last), [0, 1, (n - 1) as u32]);
    let first = primitives[0]["indices"].as_u64().unwrap() as usize;
    assert_eq!(
        g.array("accessors")[first]["componentType"],
        5123,
        "others stay sixteen-bit"
    );
}

#[test]
fn materials_capsules_and_rigs_the_writer_cannot_draw_are_refused() {
    let family = young_oak();
    let built = mesh::build(&family).unwrap();
    let mut bad = family.clone();
    bad.material.bark_red = f64::NAN;
    assert!(matches!(
        write(&scene(&built, &bad, &[])).unwrap_err(),
        Error::InvalidValue { .. } | Error::InvalidInput(_)
    ));
    let capsule = Capsule {
        a: Vec3::new(0.0, f64::INFINITY, 0.0),
        b: Vec3::new(0.0, 1.0, 0.0),
        radius: 0.1,
        run: 0,
        parent: u32::MAX,
        order: 0,
    };
    let refused = write(&scene(&built, &family, &[capsule])).unwrap_err();
    assert_eq!(refused, Error::InvalidInput("capsule geometry"));
    let (rigged, mut rig) = mesh::rigged(&family).unwrap();
    rig.limbs[1].run = u32::MAX;
    let scene = Scene {
        rig: Some(&rig),
        ..scene(&rigged, &family, &[])
    };
    let refused = write(&scene).unwrap_err();
    assert_eq!(
        refused,
        Error::InvalidInput("motion hierarchy does not match the curve")
    );
}

#[test]
fn a_wood_chunk_whose_buffers_disagree_is_refused() {
    let family = young_oak();
    let mut built = mesh::build(&family).unwrap();
    let broken = SurfaceChunk {
        positions: vec![0.0; 9],
        normals: vec![0; 6],
        coords: vec![0; 6],
        sky_visibility: Vec::new(),
        ages: Vec::new(),
        girths: Vec::new(),
        indices: vec![0, 1],
    };
    built.wood.as_mut().unwrap().chunks.push(broken);
    let refused = write(&scene(&built, &family, &[])).unwrap_err();
    assert_eq!(refused, Error::InvalidInput("wood chunk buffers disagree"));
    let mut built = mesh::build(&family).unwrap();
    let empty = SurfaceChunk {
        positions: vec![0.0],
        normals: Vec::new(),
        coords: Vec::new(),
        sky_visibility: Vec::new(),
        ages: Vec::new(),
        girths: Vec::new(),
        indices: Vec::new(),
    };
    built.wood.as_mut().unwrap().chunks.push(empty);
    let refused = write(&scene(&built, &family, &[])).unwrap_err();
    assert_eq!(refused, Error::InvalidInput("wood chunk buffers disagree"));
}

#[test]
fn a_wood_piece_naming_no_chunk_is_refused_when_skinned() {
    let family = young_oak();
    let (mut rigged, rig) = mesh::rigged(&family).unwrap();
    rigged.wood.as_mut().unwrap().run_table[0].chunk = u32::MAX;
    let scene = Scene {
        rig: Some(&rig),
        ..scene(&rigged, &family, &[])
    };
    let refused = write(&scene).unwrap_err();
    assert_eq!(
        refused,
        Error::InvalidInput("wood run table outside its chunk or curve")
    );
}
