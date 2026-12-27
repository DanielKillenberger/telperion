//! A blade's cup, twist and margin wave stay within the blade, so a narrow
//! leaf runs out to its own tip.
use crate::common;

const SPAN: f32 = 0.15;
const STEPS: usize = 64;

/// One vertex of a cupped blade: along (0 to 1), across (-1 to 1), half width in
/// metres and how the half width changes along the blade.
type Vertex = [f32; 4];

/// The element's own cup: the share of the half width its margins stand up by.
/// Deeper than any preset's, so that what a cup disturbs shows.
const CUP: f32 = 1.0;

/// Height above the element's own blade, the slopes along and across, and how far off
/// the midrib the vertex is drawn.
fn heights(gpu: &telperion_render::Gpu, vertices: &[Vertex]) -> Vec<[f32; 4]> {
    let source = telperion_materials::wgsl::MATERIAL_MATH.to_owned()
        + include_str!("../src/shaders/caster.wgsl")
        + &format!(
            r#"
@group(0) @binding(0) var<storage, read> blades: array<vec4f>;
@group(0) @binding(1) var<storage, read_write> result: array<vec4f>;
@compute @workgroup_size(1) fn main(@builtin(global_invocation_id) id: vec3u) {{
    let b = blades[id.x];
    let face = vec3f(0,0,1);
    let n = normalize(vec3f(-{CUP:?} * sign(b.y), 0, 1));
    let sheet = vec4f(0, {SPAN:?}, 0, b.y * b.z);
    let p = vec3f(b.y * b.z, b.x * {SPAN:?}, {CUP:?} * abs(b.y) * b.z);
    let pivot = vec4f(0,0,0,0.5);
    let form = vec2f(0.6, 0.0);
    let at = caster_position(p, n, face, b.xy, sheet, pivot, 7u, form, vec2f(0), 1.0, face, 0.0, 1.0);
    let seed = blade_seed(sheet, pivot, vary_ch(7u, 0u), 0u);
    let slope = leaf_surface_curl_slopes(b.xy, seed, form.x, form.y, {SPAN:?}, 0.0,
        vec3f(b.y * b.w, {SPAN:?}, {CUP:?} * abs(b.y) * b.w),
        vec3f(b.z, 0, {CUP:?} * sign(b.y) * b.z), vec2f(1,0), vec2f(0,1), vec2f(b.y * b.w, b.z));
    result[id.x] = vec4f(at.z - p.z, slope, at.x);
}}
"#
        );
    common::compute(gpu, &source, vertices)
}

/// A blade that runs out in a straight taper.
fn taper(base: f32, s: f32, v: f32) -> Vertex {
    [s, v, base * (1. - s), -base]
}

#[test]
fn a_narrow_blade_ends_in_its_own_tip() {
    let Some(gpu) = common::gpu() else { return };
    let along: Vec<f32> = (0..STEPS)
        .map(|i| 0.7 + 0.299 * i as f32 / STEPS as f32)
        .collect();
    let blade: Vec<_> = along
        .iter()
        .flat_map(|&s| [-1., 0., 1.].map(|v| taper(0.012, s, v)))
        .collect();
    let z = heights(&gpu, &blade);
    for (row, at) in z.chunks_exact(3).zip(blade.chunks_exact(3)) {
        let half = at[0][2];
        for side in [row[0], row[2]] {
            let lift = (side[0] - row[1][0]).abs();
            let s = at[0][0];
            assert!(
                lift < half,
                "at {s} the margin stands {lift} m off a half width of {half} m"
            );
            assert!(
                side[3].abs() < 1.01 * half,
                "at {s} the margin is drawn {} m out on a half width of {half} m",
                side[3].abs()
            );
        }
    }
}

#[test]
fn a_broad_blade_keeps_its_cup() {
    let Some(gpu) = common::gpu() else { return };
    // The second blade is far wider than any limit the cup has.
    let z = heights(
        &gpu,
        &[
            [0.5, 1., 0.045, 0.],
            [0.5, 1., 10., 0.],
            [0.5, 0., 0.045, 0.],
        ],
    );
    let (cup, free) = (z[0][0] - z[2][0], z[1][0] - z[2][0]);
    assert!(free > 5e-4, "{free}");
    assert!(cup > 0.95 * free, "{cup} of {free}");
}

#[test]
fn the_shaded_slope_is_the_drawn_blades() {
    let Some(gpu) = common::gpu() else { return };
    let h = 1e-2;
    for (s, v) in [(0.5, 0.8), (0.8, -0.6), (0.9, 0.3), (0.6, 0.0)] {
        for base in [0.012, 0.06, 0.2] {
            let z = heights(
                &gpu,
                &[
                    taper(base, s, v),
                    taper(base, s - h, v),
                    taper(base, s + h, v),
                    taper(base, s, v - h),
                    taper(base, s, v + h),
                ],
            );
            let rise = 1_f32.hypot(CUP * v.signum() * f32::from(v != 0.));
            let step = [
                2. * h * (rise * v * base).hypot(SPAN),
                2. * h * rise * base * (1. - s),
            ];
            for (axis, step) in step.into_iter().enumerate() {
                let drawn = (z[2 + 2 * axis][0] - z[1 + 2 * axis][0]) / step;
                let shaded = z[0][1 + axis];
                assert!(
                    (drawn - shaded).abs() < 0.01,
                    "axis {axis} at {s}, {v}, {base}: {drawn} drawn, {shaded} shaded"
                );
            }
        }
    }
}
