//! The drawing passes' WGSL, each composed once here with its defines, so
//! the device and the CPU-side check (`shader_tests.rs`) read the same
//! source. WGSL has no include of its own: a lit shader is the prelude, the
//! transmission and canopy terms, then its own stages.
use crate::device::Gpu;

const MATERIAL_MATH: &str = telperion_materials::wgsl::SURFACE_MATH;
const PRELUDE: &str = include_str!("shaders/common.wgsl");
const WIND: &str = include_str!("shaders/wind.wgsl");
const CANOPY: &str = include_str!("shaders/canopy.wgsl");
const CASTER: &str = include_str!("shaders/caster.wgsl");
const LEAF: &str = include_str!("shaders/leaf.wgsl");
/// Anatomy-neutral aliases over `telperion-materials` leaf helpers for the
/// generic foliage and shadow shaders verified by `conformance.rs`.
const LEAF_SHEET: &str = "
fn leaf_sheet_seed(sheet: vec4f, pivot: vec4f, seed: vec2f, ch: u32) -> vec2f {
    return blade_seed(sheet, pivot, seed, ch);
}
fn leaf_sheet_pose(
    sheet: vec4f, seed_a: vec2f, seed_b: vec2f, sky: f32, thickness: f32,
    form_var: f32, scatter: f32, droop_param: f32, spray_up: vec3f, chir: f32,
) -> vec4f {
    return leaf_blade_pose(sheet, seed_a, seed_b, sky, thickness, form_var, scatter, droop_param, spray_up, chir);
}
fn leaf_sheet_color(
    base: vec3f, seed: vec2f, hue_range: vec2f, bright_range: vec2f,
    tip_pos: f32, cohort: vec2f, chroma_var: f32, withered: f32,
) -> vec3f {
    return leaf_blade_color(base, seed, hue_range, bright_range, tip_pos, cohort, chroma_var, withered);
}
";
/// An organ's inflorescence as one unit and its rachis's axis (fn-253),
/// which selection and the organ's draw both read.
const UNIT: &str = include_str!("shaders/unit.wgsl");
/// A felled tree's hinge, which every forest pass placing a tree reads.
const FELL: &str = include_str!("shaders/forest_fell.wgsl");

/// The switch the wood stages are built on, as the shader states it.
const SMOOTH_ON: &str = "const SMOOTH_BARK: bool = true;";
const SMOOTH_OFF: &str = "const SMOOTH_BARK: bool = false;";

/// A module of this composed source.
pub(crate) fn module(gpu: &Gpu, label: &str, source: String) -> wgpu::ShaderModule {
    gpu.device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        })
}

// The default shaders never contain a diagnostic branch or interpolator.
// Only the lazily compiled inspection pipelines enable the marked lines.
pub(crate) fn inspection(source: String, enabled: bool) -> String {
    if !enabled {
        return source;
    }
    let mut source = source.replace("// INSPECT ", "");
    source.push_str(include_str!("shaders/inspect.wgsl"));
    source
}

fn lit(stages: &str) -> String {
    format!("{MATERIAL_MATH}\n{PRELUDE}\n{WIND}\n{CANOPY}\n{stages}")
}

// The batched Forest only needs the plate network with an active peel.
// Hero also uses it for legacy plates. Strip the field call sites before
// module creation so dormant wood never even compiles those expressions.
fn wood_lit(stages: &str, hero: bool, peeling: bool) -> String {
    let math = if hero || peeling {
        telperion_materials::wgsl::MATERIAL_MATH
    } else {
        MATERIAL_MATH
    };
    let mut source = format!("{math}\n{PRELUDE}\n{WIND}\n{CANOPY}\n");
    source.extend(
        stages
            .split_inclusive('\n')
            .filter(|line| peeling || !line.trim_end().ends_with("// PEEL")),
    );
    source
}

pub(crate) fn bark_bake() -> String {
    telperion_materials::wgsl::bark_bake_module()
}

pub(crate) fn leaf_bake() -> String {
    telperion_materials::wgsl::leaf_bake_module()
}

/// Studio's scene guides: a module of its own, with no room's light in it.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn guide() -> String {
    include_str!("shaders/guide.wgsl").into()
}

pub(crate) fn scene() -> String {
    lit(include_str!("shaders/scene.wgsl"))
}

pub(crate) fn sky() -> String {
    lit(include_str!("shaders/sky.wgsl"))
}

/// The crown's stage decodes a placement, so the decoder stands in front,
/// then the organ's unit and its stalks (fn-253).
#[cfg(test)]
pub(crate) fn foliage() -> String {
    foliage_variant(false)
}

pub(crate) fn foliage_variant(developing: bool) -> String {
    let stalk = include_str!("shaders/stalk.wgsl");
    let source = lit(&format!(
        "{LEAF_SHEET}\n{LEAF}\n{UNIT}\n{stalk}\n{}",
        concat!(
            include_str!("shaders/forest_wind.wgsl"),
            include_str!("shaders/foliage.wgsl")
        )
    ));
    if developing {
        // Shorten the hanging stalk before the ground clamp. The ordinary
        // variant keeps its existing full-length clamp in rachis_vertex.
        source.replace("vertex.y = max(vertex.y, 0.0);", "")
    } else {
        source
            .split_inclusive('\n')
            .filter(|line| !line.trim_end().ends_with("// FRUIT"))
            .collect()
    }
}

// Strip the additional varying and every use at source, so even a
// driver without constant propagation gets the original dormant path.
fn specialize(source: String, burls: bool) -> String {
    if burls {
        return source;
    }
    source
        .split_inclusive('\n')
        .filter(|line| !line.trim_end().ends_with("// BURL"))
        .collect()
}

pub(crate) fn wood(smooth: bool) -> String {
    wood_variant(smooth, false)
}

/// The wood's stages, with smooth bark's terms or without them.
pub(crate) fn wood_variant(smooth: bool, burls: bool) -> String {
    wood_finish(smooth, burls, false)
}

pub(crate) fn peeling_wood(burls: bool) -> String {
    wood_finish(true, burls, true)
}

fn wood_finish(smooth: bool, burls: bool, peeling: bool) -> String {
    let stages = format!(
        "{}\n{}\n{}\n{}",
        concat!(
            include_str!("shaders/chart.wgsl"),
            include_str!("shaders/lenticel.wgsl"),
            include_str!("shaders/bark.wgsl"),
            include_str!("shaders/carving_geometry.wgsl"),
            include_str!("shaders/carving.wgsl")
        ),
        include_str!("shaders/plates.wgsl"),
        include_str!("shaders/smooth.wgsl"),
        include_str!("shaders/wood.wgsl")
    );
    assert!(
        stages.contains(SMOOTH_ON),
        "the wood stages lost their switch"
    );
    let stages = if burls {
        format!(
            "{}\n{}\n{}",
            telperion_materials::wgsl::CAMBIAL_SKIN,
            stages,
            include_str!("shaders/bark_storage.wgsl")
        )
    } else {
        specialize(stages, false)
    };
    if smooth {
        wood_lit(&stages, true, peeling)
    } else {
        wood_lit(&stages.replace(SMOOTH_ON, SMOOTH_OFF), true, peeling)
    }
}

pub(crate) fn shadow() -> String {
    format!(
        "{MATERIAL_MATH}\n{LEAF_SHEET}\n{CASTER}\n{LEAF}\n{WIND}\n{}",
        concat!(
            include_str!("shaders/chart.wgsl"),
            include_str!("shaders/carving_geometry.wgsl"),
            include_str!("shaders/shadow.wgsl")
        )
        .replace("@group(2) @binding(1", "@group(1) @binding(1")
    )
}

pub(crate) fn select() -> String {
    format!("{LEAF}\n{UNIT}\n{}", include_str!("shaders/select.wgsl"))
}

pub(crate) fn curve(sites: bool, burls: bool) -> String {
    specialize(
        format!(
            "const CAMBIAL_SITES: bool = {sites};\n{}\n{}\n{}\n{}\n{}",
            include_str!("shaders/collar.wgsl"),
            include_str!("shaders/ribbon.wgsl"),
            include_str!("shaders/curve.wgsl"),
            include_str!("shaders/curve_walk.wgsl"),
            concat!(
                include_str!("shaders/cambium.wgsl"),
                include_str!("shaders/fillet.wgsl"),
                include_str!("shaders/shoot.wgsl"),
                include_str!("shaders/curve_emit.wgsl")
            )
        ),
        burls,
    )
}

pub(crate) fn forest_pack() -> String {
    include_str!("shaders/forest_pack.wgsl").to_string()
}

pub(crate) fn forest_curve() -> String {
    concat!(
        include_str!("shaders/ribbon.wgsl"),
        include_str!("shaders/collar.wgsl"),
        include_str!("shaders/forest_fell.wgsl"),
        include_str!("shaders/cambium.wgsl"),
        include_str!("shaders/fillet.wgsl"),
        include_str!("shaders/shoot.wgsl"),
        include_str!("shaders/forest_shoot.wgsl"),
        include_str!("shaders/forest_curve.wgsl")
    )
    .to_string()
}

pub(crate) fn forest_foliage_select() -> String {
    format!(
        "{LEAF}\n{FELL}\n{}",
        include_str!("shaders/forest_foliage_select.wgsl")
    )
}

pub(crate) fn forest_wood() -> String {
    forest_finish(false)
}

pub(crate) fn forest_finish(peeling: bool) -> String {
    wood_lit(
        &format!(
            "{}\n{}",
            telperion_materials::wgsl::CAMBIAL_SKIN,
            concat!(
                concat!(
                    include_str!("shaders/chart.wgsl"),
                    include_str!("shaders/lenticel.wgsl"),
                    include_str!("shaders/bark.wgsl"),
                    include_str!("shaders/carving_geometry.wgsl"),
                    include_str!("shaders/carving.wgsl")
                ),
                include_str!("shaders/forest_fell.wgsl"),
                include_str!("shaders/bark_storage.wgsl"),
                include_str!("shaders/forest_sunlight.wgsl"),
                include_str!("shaders/forest_wind.wgsl"),
                include_str!("shaders/forest_wood.wgsl")
            )
        ),
        false,
        peeling,
    )
}

pub(crate) fn forest_foliage() -> String {
    forest_blades(false)
}

pub(crate) fn forest_blades(felt: bool) -> String {
    lit(&format!(
        "const leaf_felt_enabled = {felt};\n{LEAF}\n{FELL}\n{}",
        concat!(
            include_str!("shaders/forest_sunlight.wgsl"),
            include_str!("shaders/forest_wind.wgsl"),
            include_str!("shaders/forest_foliage.wgsl")
        )
    ))
}

/// The sculpted ground under a forest, lit like the trees standing on it,
/// with the creek's water in front of it.
pub(crate) fn forest_terrain() -> String {
    lit(&format!(
        "{}\n{}",
        include_str!("shaders/forest_water.wgsl"),
        include_str!("shaders/forest_terrain.wgsl")
    ))
}

/// The clouded golden-hour sky over sculpted ground and its mirror (fn-393).
pub(crate) fn forest_sky() -> String {
    lit(include_str!("shaders/forest_sky.wgsl"))
}

pub(crate) fn forest_shadow() -> String {
    format!(
        "{MATERIAL_MATH}\n{CASTER}\n{LEAF}\n{WIND}\n{FELL}\n{}",
        concat!(
            include_str!("shaders/chart.wgsl"),
            include_str!("shaders/forest_wind.wgsl"),
            include_str!("shaders/carving_geometry.wgsl"),
            include_str!("shaders/forest_shadow.wgsl")
        )
    )
}

/// Pre-evaluates Mid-tier wind joint chains once per joint on the GPU (`wind_pool.rs`).
pub(crate) fn forest_mid_wind() -> String {
    format!("{WIND}\n{}", include_str!("shaders/forest_mid_wind.wgsl"))
}

/// The forest floor's instanced undergrowth, lit like the ground (fn-393).
pub(crate) fn forest_undergrowth() -> String {
    lit(include_str!("shaders/forest_undergrowth.wgsl"))
}

/// The frame's way out: the glow, the tone curve and the grade (`hdr.rs`).
pub(crate) fn hdr_post() -> String {
    include_str!("shaders/hdr_post.wgsl").to_string()
}

/// The bake of the sky's light, which reads the frame block and the sky
/// through the prelude as every lit pass does (`ibl.rs`).
pub(crate) fn sky_ibl() -> String {
    format!(
        "{MATERIAL_MATH}\n{PRELUDE}\n{}",
        include_str!("shaders/sky_ibl.wgsl")
    )
}

/// Half-resolution GTAO and screen-space sun contact shadows (`ssao.rs`).
pub(crate) fn ssao() -> String {
    format!(
        "{MATERIAL_MATH}\n{PRELUDE}\n{}",
        include_str!("shaders/ssao.wgsl")
    )
}

pub(crate) fn veil() -> String {
    format!(
        "{MATERIAL_MATH}\n{PRELUDE}\n{}",
        include_str!("shaders/veil.wgsl")
    )
}

pub(crate) fn collider_overlay() -> String {
    format!(
        "{MATERIAL_MATH}\n{PRELUDE}\n{WIND}\n{}",
        include_str!("shaders/collider_overlay.wgsl")
    )
}

/// Every drawing pass's source by name.
#[cfg(test)]
pub(crate) fn all() -> Vec<(&'static str, String)> {
    vec![
        ("bark bake", bark_bake()),
        ("leaf bake", leaf_bake()),
        ("inspect wood", inspection(wood(false), true)),
        ("inspect smooth wood", inspection(wood(true), true)),
        ("inspect burls", inspection(wood_variant(false, true), true)),
        (
            "inspect smooth burls",
            inspection(wood_variant(true, true), true),
        ),
        (
            "inspect exfoliating wood",
            inspection(peeling_wood(false), true),
        ),
        (
            "inspect exfoliating burls",
            inspection(peeling_wood(true), true),
        ),
        ("inspect foliage", inspection(foliage(), true)),
        ("inspect fruit", inspection(foliage_variant(true), true)),
        ("inspect forest foliage", inspection(forest_foliage(), true)),
        ("inspect forest wood", inspection(forest_wood(), true)),
        ("scene", scene()),
        ("sky", sky()),
        ("foliage", foliage()),
        ("developing_organ", foliage_variant(true)),
        ("wood", wood(false)),
        ("smooth wood", wood(true)),
        ("exfoliating wood", peeling_wood(false)),
        ("exfoliating wood with burls", peeling_wood(true)),
        ("exfoliating forest", forest_finish(true)),
        ("shadow", shadow()),
        ("select", select()),
        ("curve", curve(false, false)),
        ("curve with sites", curve(true, false)),
        ("curve with burls", curve(true, true)),
        ("wood with burls", wood_variant(false, true)),
        ("smooth wood with burls", wood_variant(true, true)),
        ("collider overlay", collider_overlay()),
        ("forest pack", forest_pack()),
        ("forest curve", forest_curve()),
        ("forest foliage select", forest_foliage_select()),
        ("forest wood", forest_wood()),
        ("forest foliage", forest_foliage()),
        ("forest foliage with felt", forest_blades(true)),
        ("forest shadow", forest_shadow()),
        (
            "wind grid",
            include_str!("shaders/wind_grid.wgsl").to_owned(),
        ),
        ("forest mid wind", forest_mid_wind()),
        ("forest terrain", forest_terrain()),
        ("forest sky", forest_sky()),
        ("forest undergrowth", forest_undergrowth()),
        ("hdr post", hdr_post()),
        ("volumetric sunlight", veil()),
        ("sky light", sky_ibl()),
        ("ssao", ssao()),
        ("guide", guide()),
    ]
}
