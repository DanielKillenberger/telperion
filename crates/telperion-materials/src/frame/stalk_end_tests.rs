//! A blade turns about the end of its stalk, however far it grows back past it.
use crate::cpu::variation::{blade_seed, expansion, leaf_blade_pose, leaf_qrot, vary_ch};
use telperion_core::{
    foliage::{Element, ElementParams},
    math::Vec3,
    mesh,
    pipeline::executor,
    presets::Preset,
};

fn sheets(e: &Element) -> super::Sheets {
    super::template(e).1
}

/// The shaders leave what lies at nought standing.
#[test]
fn the_foot_of_a_notched_blade_turns_and_its_stalk_stands() {
    for (cordation, foot) in [(0., 0.), (0.04, 1e-4), (0.3, 1e-4)] {
        let e = executor::element(leaf(cordation, 0.)).unwrap();
        let blade = e.anatomy.as_ref().unwrap().vertices.end;
        let (coords, _) = super::template(&e);
        assert_eq!(coords[..2], [foot, 0.]);
        assert_eq!(coords[2..2 * blade], e.coords[2..2 * blade]);
        assert!(coords[2 * blade..].iter().all(|c| *c == 0.), "{cordation}");
    }
}

fn point([x, y, z, _]: [f32; 4]) -> Vec3 {
    Vec3::new(x.into(), y.into(), z.into())
}

fn floats(v: Vec3) -> [f32; 3] {
    [v.x, v.y, v.z].map(|v| v as f32)
}

fn leaf(cordation: f64, curl: f64) -> ElementParams {
    ElementParams {
        cordation,
        curl,
        length: 0.12,
        width: 0.11,
        connector_length: 0.05,
        axial_segments: 12,
        ..ElementParams::default()
    }
}

/// The far cap centre of the stalk's mesh, its last vertex.
fn stalk_end(e: &Element) -> Vec3 {
    *e.positions.last().unwrap()
}

#[test]
fn the_pivot_is_the_end_of_the_stalks_mesh() {
    for cordation in [0., 0.04, 0.12, 0.3] {
        for curl in [0., 0.2, -2.] {
            let e = executor::element(leaf(cordation, curl)).unwrap();
            let blade = e.anatomy.as_ref().unwrap().vertices.clone();
            for pivot in &sheets(&e).pivots[blade] {
                let off = (point(*pivot) - stalk_end(&e)).length();
                assert!(off < 1e-7, "{cordation} {curl}: {off}");
            }
        }
    }
}

#[test]
fn a_blade_that_ends_at_its_stalk_turns_about_its_lowest_place() {
    for id in ["european-beech", "norway-spruce", "japanese-maple"] {
        let e = executor::element(Preset::from_id(id).unwrap().parameters().element).unwrap();
        let blade = e.anatomy.as_ref().unwrap().vertices.clone();
        let low = floats(e.positions[blade.start]);
        for pivot in &sheets(&e).pivots[blade] {
            assert_eq!(pivot[..3], low, "{id}");
        }
    }
}

#[test]
fn each_leaflet_turns_about_its_own_notch() {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.age = 7.;
    f.element = leaf(0.2, 0.);
    f.canopy.leaflet_count = 3.;
    f.canopy.rachis_length = 0.08;
    let e = mesh::drawn(&f).unwrap().foliage.element;
    let of = sheets(&e);
    let mut turned = 0;
    for (i, uv) in e.coords.as_chunks::<2>().0.iter().enumerate() {
        let axis = point(of.frames[i]);
        if *uv == [1., 0.] && axis.length() > 0. {
            let notch = e.positions[i] - axis * 0.8;
            assert!((point(of.pivots[i]) - notch).length() < 1e-6, "{i}");
            turned += 1;
        }
    }
    assert!(turned >= 3, "{turned} leaflets");
}

/// The pose and the stretch; `render/tests/leaf_hinge.rs` asks the shaders.
#[test]
fn a_posed_leaf_keeps_its_notch_on_its_stalk() {
    let p = leaf(0.3, 0.);
    let e = executor::element(p).unwrap();
    let of = sheets(&e);
    let (frame, pivot) = (of.frames[0], of.pivots[0]);
    let pose = crate::inputs::leaf_pose_params(31., p.connector_length, p.length);
    for id in 0..500 {
        let seed = |ch| blade_seed(frame, pivot, vary_ch(id, ch), ch);
        let up = [0., 0.6, 0.8];
        let q = leaf_blade_pose(
            frame,
            seed(1),
            seed(2),
            0.5,
            0.5,
            0.72,
            pose[0],
            pose[1],
            up,
            1.,
        );
        let s = 0.3;
        let [across, along] = expansion([0., p.length as f32 * s], s, seed(0), 0.72);
        let notch = stalk_end(&e) + Vec3::new(across.into(), along.into(), 0.);
        let arm = floats(notch - point(pivot));
        let [x, y, z] = leaf_qrot(q, arm);
        let at = point(pivot) + point([x, y, z, 0.]);
        let radius = 0.018 * p.width;
        assert!((at - stalk_end(&e)).length() < radius, "{id}");
    }
}
