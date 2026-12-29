//! A leaf that grows back past its stalk stays on it when the shaders pose,
//! stretch and curl it.
use crate::common;
use telperion_core::{foliage::ElementParams, pipeline::executor};

const LEAVES: u32 = 4096;

/// How far the notch of each of `LEAVES` leaves is drawn from the end of its
/// stalk, in radii of the stalk, least first: read on the strip that carries
/// it, straight between its two drawn corners on the midrib.
fn slips(gpu: &telperion_render::Gpu, axial_segments: u32, cordation: f64, curl: f64) -> Vec<f32> {
    let p = ElementParams {
        cordation,
        curl,
        length: 0.12,
        width: 0.11,
        connector_length: 0.05,
        axial_segments,
        ..ElementParams::default()
    };
    let e = executor::element(p).unwrap();
    let (coords, of) = telperion_materials::frame::template(&e);
    let blade = e.anatomy.as_ref().unwrap().vertices.clone();
    let on = |i: &usize| e.coords[2 * i];
    let basal = e.basal();
    let midrib = || blade.clone().filter(|i| e.coords[2 * i + 1] == 0.);
    let below = midrib()
        .filter(|i| on(i) <= basal)
        .max_by(|a, b| on(a).total_cmp(&on(b)));
    let above = midrib()
        .filter(|i| on(i) > basal)
        .min_by(|a, b| on(a).total_cmp(&on(b)));
    let corners = [below, above].map(|i| i.unwrap());
    let share = (basal - on(&corners[0])) / (on(&corners[1]) - on(&corners[0]));
    // As WGSL writes it.
    let vector = |v: &[f32]| {
        format!("vec{}f{v:?}", v.len())
            .replace('[', "(")
            .replace(']', ")")
    };
    let place = |i: usize| [e.positions[i].x, e.positions[i].y, e.positions[i].z].map(|v| v as f32);
    let end = vector(&place(e.positions.len() - 1));
    let pose = telperion_materials::inputs::leaf_pose_params(31., p.connector_length, p.length);
    let pose = vector(&pose[..2]);
    let drawn = |i: usize| {
        let [at, face] = [place(i), of.faces[i]].map(|v| vector(&v));
        let [frame, pivot] = [of.frames[i], of.pivots[i]].map(|v| vector(&v));
        let coord = vector(&coords[2 * i..2 * i + 2]);
        format!(
            "caster_position({at}, {face}, {face}, {coord}, {frame}, {pivot}, \
             u32(l.x), vec2f(0.5, 0.72), {pose}, l.w, up, 0.0, 1.0)"
        )
    };
    let [below, above] = corners.map(drawn);
    let source = telperion_materials::wgsl::MATERIAL_MATH.to_owned()
        + include_str!("../src/shaders/caster.wgsl")
        + &format!(
            r#"
@group(0) @binding(0) var<storage, read> leaves: array<vec4f>;
@group(0) @binding(1) var<storage, read_write> result: array<vec4f>;
@compute @workgroup_size(1) fn main(@builtin(global_invocation_id) id: vec3u) {{
    let l = leaves[id.x];
    let up = vec3f(sqrt(1.0 - l.y * l.y) * cos(l.z), l.y, sqrt(1.0 - l.y * l.y) * sin(l.z));
    let notch = mix({below}, {above}, {share:?});
    result[id.x] = vec4f(distance(notch, {end}));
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
    for (sections, curl) in [(2, 0.), (3, 0.), (5, 0.), (12, 0.), (12, 0.2)] {
        for cordation in [0.04, 0.12, 0.2, 0.3] {
            let slips = slips(&gpu, sections, cordation, curl);
            let at = |share: f32| slips[(share * (LEAVES - 1) as f32) as usize];
            let [half, most, all] = [0.5, 0.95, 1.].map(at);
            println!(
                "{sections} sections {cordation} curl {curl}: {half:.2} {most:.2} {all:.2} radii"
            );
            // The leaf's own stretch, not its tilt, moves the notch: more on a
            // strip that runs from the foot half way up the blade.
            let (often, ever) = match (sections, cordation > 0.2) {
                (12, false) => (1., 1.),
                (12, true) => (1., 1.4),
                (_, false) => (1.1, 1.5),
                (_, true) => (1.7, 2.2),
            };
            let what = format!("{sections} sections, {cordation}, curl {curl}");
            assert!(most < often && all < ever, "{what}: {most} {all} radii");
            assert!(cordation > 0.12 || all < 1., "{what}: {all} radii");
        }
    }
}
