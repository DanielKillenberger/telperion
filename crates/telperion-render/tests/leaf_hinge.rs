//! A leaf that grows back past its stalk stays on it when the shaders pose,
//! stretch and curl it.
use crate::common;
use telperion_core::{foliage::ElementParams, pipeline::executor};

const LEAVES: u32 = 4096;

/// How far the notch of each of `LEAVES` leaves is drawn from the end of its
/// stalk, in radii of the stalk, least first.
fn slips(gpu: &telperion_render::Gpu, cordation: f64, curl: f64) -> Vec<f32> {
    let p = ElementParams {
        cordation,
        curl,
        length: 0.12,
        width: 0.11,
        connector_length: 0.05,
        axial_segments: 12,
        ..ElementParams::default()
    };
    let e = executor::element(p).unwrap();
    let of = telperion_materials::frame::sheets(
        &e.positions,
        &e.coords,
        &e.indices,
        &e.level_indices,
        e.basal(),
    );
    let end = e.positions.last().unwrap();
    let end = [end.x, end.y, end.z].map(|v| v as f32);
    // As WGSL writes it.
    let vector = |v: &[f32]| {
        format!("vec{}f{v:?}", v.len())
            .replace('[', "(")
            .replace(']', ")")
    };
    let [frame, pivot] = [of.frames[0], of.pivots[0]].map(|v| vector(&v));
    let (end, face) = (vector(&end), vector(&of.faces[0]));
    let pose = telperion_materials::inputs::leaf_pose_params(31., p.connector_length, p.length);
    let pose = vector(&pose[..2]);
    let source = telperion_materials::wgsl::MATERIAL_MATH.to_owned()
        + include_str!("../src/shaders/caster.wgsl")
        + &format!(
            r#"
@group(0) @binding(0) var<storage, read> leaves: array<vec4f>;
@group(0) @binding(1) var<storage, read_write> result: array<vec4f>;
@compute @workgroup_size(1) fn main(@builtin(global_invocation_id) id: vec3u) {{
    let l = leaves[id.x];
    var sheet = {frame};
    sheet.w = 0.0;
    let up = vec3f(sqrt(1.0 - l.y * l.y) * cos(l.z), l.y, sqrt(1.0 - l.y * l.y) * sin(l.z));
    let at = caster_position({end}, {face}, {face}, vec2f({cordation:?}, 0.0), sheet, {pivot},
        u32(l.x), vec2f(0.5, 0.72), {pose}, l.w, up, 0.0, 1.0);
    result[id.x] = vec4f(distance(at, {end}));
}}
"#
        );
    let part = |i: u32, k: f32| (i as f32 * k).fract();
    let leaves: Vec<_> = (0..LEAVES)
        .map(|i| {
            let (up, turn) = (2. * part(i, 0.618) - 1., 6.283 * part(i, 0.755));
            [i as f32, up, turn, part(i, 0.569)]
        })
        .collect();
    let radius = 0.018 * p.width as f32;
    let drawn = common::compute(gpu, &source, &leaves);
    let mut slips: Vec<_> = drawn.iter().map(|d| d[0] / radius).collect();
    slips.sort_by(f32::total_cmp);
    slips
}

#[test]
fn a_notch_is_drawn_on_the_end_of_its_stalk() {
    let Some(gpu) = common::gpu() else { return };
    for curl in [0., 0.2] {
        for cordation in [0.04, 0.12, 0.2, 0.3] {
            let slips = slips(&gpu, cordation, curl);
            let at = |share: f32| slips[(share * (LEAVES - 1) as f32) as usize];
            let [half, most, all] = [0.5, 0.95, 1.].map(at);
            println!("{cordation} curl {curl}: {half:.2} {most:.2} {all:.2} radii");
            assert!(most < 1., "{cordation} {curl}: {most} radii");
            assert!(all < 1. || cordation > 0.2, "{cordation} {curl}: {all}");
        }
    }
}
