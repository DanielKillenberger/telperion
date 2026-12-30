//! The drawing passes' WGSL, each composed once here with its defines, so
//! the device and the CPU-side check (`shader_tests.rs`) read the same
//! source. WGSL has no include of its own: a lit shader is the prelude, the
//! transmission and canopy terms, then its own stages.
use crate::device::Gpu;
use telperion_core::foliage::Develops;
use telperion_materials::wgsl;
use telperion_materials::wgsl::{
    BARK, CUT_LOOK, CUT_TOOL, LENTICEL, LIMB_LAYERED, ORGAN, PLATES, RACHIS, SKIN, SMOOTH, STALK,
    TIMBER,
};

const MATERIAL_MATH: &str = telperion_materials::wgsl::SURFACE_MATH;
const CROWN_LIGHT: &str = telperion_materials::wgsl::CROWN_LIGHT;
/// How a wood vertex carries its place on the bark.
const CHART: &str = wgsl!("shaders/chart.wgsl");
const PRELUDE: &str = wgsl!("shaders/common.wgsl");
const WIND: &str = wgsl!("shaders/wind.wgsl");
/// The limbs the Studio passes read and what each draws, in the including
/// stage's group.
const LIMBS: &str = wgsl!("shaders/limbs.wgsl");
const CANOPY: &str = wgsl!("shaders/canopy.wgsl");
const CASTER: &str = wgsl!("shaders/caster.wgsl");
const LEAF: &str = wgsl!("shaders/leaf.wgsl");
const CROWN_LEAF: &str = wgsl!("shaders/crown_leaf.wgsl");
/// An organ's inflorescence as one unit (fn-253), which selection and the
/// organ's draw both read, over its rachis's axis.
const UNIT: &str = wgsl!("shaders/unit.wgsl");
/// A prickle among the flowers, which both read too.
const THORN: &str = wgsl!("shaders/thorn.wgsl");
/// A felled tree's hinge, which every forest pass placing a tree reads.
const FELL: &str = wgsl!("shaders/forest_fell.wgsl");

/// The switch the wood stages are built on, as the shader states it.
const SMOOTH_ON: &str = "const SMOOTH_BARK: bool = true;";
const SMOOTH_OFF: &str = "const SMOOTH_BARK: bool = false;";

/// A module of this composed source, cut to what its stages reach.
pub(crate) fn module(gpu: &Gpu, label: &str, source: String) -> wgpu::ShaderModule {
    gpu.device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(label),
            source: wgpu::ShaderSource::Wgsl(handed(source).into()),
        })
}

/// What the device is handed for a composed source.
pub(crate) fn handed(source: String) -> String {
    crate::reach::reached(&source)
}

// The default shaders never contain a diagnostic branch or interpolator.
// Only the lazily compiled inspection pipelines enable the marked lines.
pub(crate) fn inspection(source: String, enabled: bool) -> String {
    if !enabled {
        return source;
    }
    let mut source = source.replace("// INSPECT ", "");
    source.push_str(wgsl!("shaders/inspect.wgsl"));
    source
}

fn lit(stages: &str) -> String {
    format!("{MATERIAL_MATH}\n{CROWN_LIGHT}\n{PRELUDE}\n{WIND}\n{CANOPY}\n{stages}")
}

// The batched Forest only needs the plate network with an active peel.
// Hero also uses it for legacy plates. Strip the field call sites before
// module creation so dormant wood never even compiles those expressions.
fn wood_lit(stages: &str, hero: bool, bark: Bark) -> String {
    let math = if hero || bark != Bark::Kept {
        telperion_materials::wgsl::MATERIAL_MATH
    } else {
        MATERIAL_MATH
    };
    let layers = match bark {
        Bark::Layered => telperion_materials::wgsl::LAYERS,
        _ => "",
    };
    let source = format!("{math}\n{CROWN_LIGHT}\n{PRELUDE}\n{WIND}\n{CANOPY}\n{layers}\n{stages}");
    let kept = source.split_inclusive('\n').filter(|line| {
        let line = line.trim_end();
        (bark != Bark::Kept || !line.ends_with("// PEEL"))
            && (bark == Bark::Layered || !line.ends_with("// LAYER"))
    });
    kept.collect()
}

pub(crate) fn bark_bake() -> String {
    telperion_materials::wgsl::bark_bake_module()
}

pub(crate) fn leaf_bake() -> String {
    telperion_materials::wgsl::leaf_bake_module()
}

/// What the gusts are at each place of the ground, kept in a texture.
pub(crate) fn wind_grid() -> String {
    wgsl!("shaders/wind_grid.wgsl").to_owned()
}

/// Studio's scene guides: a module of its own, with no room's light in it.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn guide() -> String {
    wgsl!("shaders/guide.wgsl").into()
}

pub(crate) fn scene() -> String {
    lit(wgsl!("shaders/litter.wgsl", "shaders/scene.wgsl"))
}

/// The flat ground of a forest.
pub(crate) fn forest_scene() -> String {
    without_close_search(scene())
}

/// `source` with the sun's map searched as the forest's own lookup searches it
/// (`forest_sunlight.wgsl`). It is built so rather than told so by the frame:
/// the closer search costs a forest's flowers time where it is only passed by.
pub(crate) fn without_close_search(source: String) -> String {
    let (asked, left_out) = ("const CLOSE_SEARCH = true;", "const CLOSE_SEARCH = false;");
    assert!(source.contains(asked), "the closer search has no switch");
    source.replace(asked, left_out)
}

pub(crate) fn sky() -> String {
    lit(wgsl!("shaders/sky.wgsl"))
}

/// The crown's stage decodes a placement, so the decoder stands in front,
/// then the organ's unit and its stalks (fn-253).
#[cfg(test)]
pub(crate) fn foliage() -> String {
    foliage_variant(Develops::Not)
}

pub(crate) fn foliage_variant(develops: Develops) -> String {
    let source = lit(&format!(
        "{LEAF}\n{RACHIS}\n{UNIT}\n{THORN}\n{STALK}\n{ORGAN}\n{LIMBS}\n{}",
        wgsl!(
            "shaders/ribbon.wgsl",
            "shaders/forest_wind.wgsl",
            "shaders/foliage.wgsl"
        )
    ));
    let source = match develops {
        Develops::Cone => source,
        _ => without(&source, "// CONE"),
    };
    if develops == Develops::Not {
        return without(&source, "// FRUIT");
    }
    // Shorten the hanging stalk before the ground clamp. The ordinary
    // variant keeps its existing full-length clamp in rachis_vertex.
    source.replace("vertex.y = max(vertex.y, 0.0);", "")
}

// Strip the additional varying and every use at source, so even a
// driver without constant propagation gets the original dormant path.
fn specialize(source: String, burls: bool) -> String {
    if burls {
        return source;
    }
    without(&source, "// BURL")
}

/// `source` less the lines that end in `mark`.
pub(crate) fn without(source: &str, mark: &str) -> String {
    source
        .split_inclusive('\n')
        .filter(|line| !line.trim_end().ends_with(mark))
        .collect()
}

#[cfg(test)]
pub(crate) fn wood(smooth: bool) -> String {
    wood_variant(smooth, false)
}

/// The wood's stages, with smooth bark's terms or without them.
pub(crate) fn wood_variant(smooth: bool, burls: bool) -> String {
    wood_finish(smooth, burls, Bark::Kept, false)
}

pub(crate) fn peeling_wood(burls: bool) -> String {
    wood_finish(true, burls, Bark::Shed, false)
}

pub(crate) fn layered_wood(burls: bool) -> String {
    wood_finish(true, burls, Bark::Layered, false)
}

/// What a wood's shader holds of the bark it loses: nothing, its shedding, or
/// that and the layers its furrows cut through (`layers.wgsl`).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Bark {
    Kept,
    Shed,
    Layered,
}

/// The table of a tree's cut faces, read into the wood and the tool.
pub(crate) const CUT_TABLE: &str = wgsl!("shaders/cut_table.wgsl");

/// The same finishes for a tree a saw has been at (`cut_face.wgsl`).
pub(crate) fn cut_wood(smooth: bool, burls: bool, bark: Bark) -> String {
    wood_finish(smooth, burls, bark, true)
}

fn wood_finish(smooth: bool, burls: bool, bark: Bark, cut: bool) -> String {
    // How the skins of a limb and its bearer meet, in the fragment's own body.
    let limb = match bark {
        Bark::Layered => LIMB_LAYERED,
        _ if cut => wgsl!("shaders/limb_cut.wgsl"),
        _ => wgsl!("shaders/limb_whole.wgsl"),
    };
    let wood = wgsl!("shaders/wood.wgsl").replace("    LIMB_AND_BEARER;\n", limb);
    let wood = if cut {
        let wood = without(&wood, "// WHOLE");
        let face = wgsl!("shaders/cut_face.wgsl");
        format!("{CUT_TOOL}\n{TIMBER}\n{CUT_LOOK}\n{CUT_TABLE}\n{face}\n{wood}")
    } else {
        without(&wood, "// CUT")
    };
    let stages = format!(
        "{LIMBS}\n{CHART}\n{LENTICEL}\n{BARK}\n{}\n{PLATES}\n{SMOOTH}\n{SKIN}\n{wood}",
        wgsl!("shaders/carving_geometry.wgsl", "shaders/carving.wgsl"),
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
            wgsl!("shaders/bark_storage.wgsl")
        )
    } else {
        specialize(stages, false)
    };
    if smooth {
        wood_lit(&stages, true, bark)
    } else {
        wood_lit(&stages.replace(SMOOTH_ON, SMOOTH_OFF), true, bark)
    }
}

pub(crate) fn shadow() -> String {
    format!(
        "{MATERIAL_MATH}\n{CASTER}\n{LEAF}\n{WIND}\n{LIMBS}\n{}",
        wgsl!(
            "shaders/chart.wgsl",
            "shaders/carving_geometry.wgsl",
            "shaders/shadow.wgsl"
        )
        .replace("@group(2) @binding(1", "@group(1) @binding(1")
    )
}

pub(crate) fn select() -> String {
    format!(
        "{LEAF}\n{RACHIS}\n{UNIT}\n{THORN}\n{}",
        wgsl!("shaders/select.wgsl")
    )
}

/// The curve's passes; `cut` where a saw's planes end its limbs.
pub(crate) fn curve(sites: bool, burls: bool, cut: bool) -> String {
    let source = curve_source(sites, burls);
    #[cfg(all(test, not(target_arch = "wasm32")))]
    let source = crate::forest::twig_light::reference(source);
    without(&source, if cut { "// WHOLE" } else { "// CUT" })
}

fn curve_source(sites: bool, burls: bool) -> String {
    specialize(
        format!(
            "const CAMBIAL_SITES: bool = {sites};\n{}\n{}\n{}\n{}\n{}",
            wgsl!("shaders/collar.wgsl", "shaders/section.wgsl"),
            wgsl!("shaders/ribbon.wgsl"),
            wgsl!("shaders/curve.wgsl"),
            wgsl!("shaders/curve_walk.wgsl"),
            wgsl!(
                "shaders/cambium.wgsl",
                "shaders/fillet.wgsl",
                "shaders/shoot.wgsl",
                "shaders/curve_emit.wgsl"
            )
        ),
        burls,
    )
}

pub(crate) fn forest_pack() -> String {
    wgsl!("shaders/forest_pack.wgsl").to_string()
}

pub(crate) fn forest_curve() -> String {
    let source = wgsl!(
        "shaders/ribbon.wgsl",
        "shaders/collar.wgsl",
        "shaders/section.wgsl",
        "shaders/forest_fell.wgsl",
        "shaders/cambium.wgsl",
        "shaders/fillet.wgsl",
        "shaders/shoot.wgsl",
        "shaders/forest_shoot.wgsl",
        "shaders/forest_twig.wgsl",
        "shaders/forest_curve.wgsl"
    )
    .to_string();
    #[cfg(all(test, not(target_arch = "wasm32")))]
    let source = crate::forest::twig_light::reference(source);
    source
}

pub(crate) fn forest_foliage_select() -> String {
    format!(
        "{LEAF}\n{CROWN_LEAF}\n{FELL}\n{}",
        wgsl!("shaders/forest_foliage_select.wgsl")
    )
}

pub(crate) fn forest_wood() -> String {
    forest_finish(Bark::Kept)
}

pub(crate) fn forest_finish(bark: Bark) -> String {
    wood_lit(
        &format!(
            "{}\n{CHART}\n{LENTICEL}\n{BARK}\n{}",
            telperion_materials::wgsl::CAMBIAL_SKIN,
            wgsl!(
                "shaders/carving_geometry.wgsl",
                "shaders/carving.wgsl",
                "shaders/forest_fell.wgsl",
                "shaders/bark_storage.wgsl",
                "shaders/forest_sunlight.wgsl",
                "shaders/forest_wind.wgsl",
                "shaders/section.wgsl",
                "shaders/strip_read.wgsl",
                "shaders/forest_wood.wgsl"
            )
        ),
        false,
        bark,
    )
}

pub(crate) fn forest_foliage() -> String {
    forest_blades(false)
}

pub(crate) fn forest_blades(felt: bool) -> String {
    lit(&format!(
        "const leaf_felt_enabled = {felt};\n{LEAF}\n{CROWN_LEAF}\n{FELL}\n{}",
        wgsl!(
            "shaders/forest_sunlight.wgsl",
            "shaders/forest_wind.wgsl",
            "shaders/forest_leaf.wgsl",
            "shaders/forest_foliage.wgsl"
        )
    ))
}

/// What is the same all over each drawn leaf, worked out once a picture.
pub(crate) fn forest_leaf_record() -> String {
    lit(&format!(
        "{LEAF}\n{CROWN_LEAF}\n{FELL}\n{}",
        wgsl!(
            "shaders/forest_wind.wgsl",
            "shaders/forest_leaf.wgsl",
            "shaders/forest_leaf_record.wgsl"
        )
    ))
}

/// The far petals and fruit, placed by the leaves' own stage.
pub(crate) fn forest_flower() -> String {
    let leaves = forest_blades(false);
    format!("{leaves}\n{}", wgsl!("shaders/forest_flower.wgsl"))
}

/// The sculpted ground under a forest, lit like the trees standing on it,
/// with the creek's water in front of it.
pub(crate) fn forest_terrain() -> String {
    lit(wgsl!(
        "shaders/forest_sunlight.wgsl",
        "shaders/forest_water.wgsl",
        "shaders/litter.wgsl",
        "shaders/forest_terrain.wgsl"
    ))
}

/// The clouded golden-hour sky over sculpted ground and its mirror (fn-393).
pub(crate) fn forest_sky() -> String {
    lit(wgsl!("shaders/forest_sky.wgsl"))
}

pub(crate) fn forest_shadow() -> String {
    format!(
        "{MATERIAL_MATH}\n{CASTER}\n{LEAF}\n{CROWN_LEAF}\n{WIND}\n{FELL}\n{}",
        wgsl!(
            "shaders/chart.wgsl",
            "shaders/forest_wind.wgsl",
            "shaders/carving_geometry.wgsl",
            "shaders/forest_shadow.wgsl"
        )
    )
}

/// Pre-evaluates Mid-tier wind joint chains once per joint on the GPU (`wind_pool.rs`).
pub(crate) fn forest_mid_wind() -> String {
    format!("{WIND}\n{}", wgsl!("shaders/forest_mid_wind.wgsl"))
}

/// The forest floor's instanced undergrowth, lit like the ground (fn-393).
pub(crate) fn forest_undergrowth() -> String {
    lit(wgsl!(
        "shaders/forest_sunlight.wgsl",
        "shaders/forest_undergrowth.wgsl"
    ))
}

/// The frame's way out: the glow, the tone curve and the grade (`hdr.rs`).
pub(crate) fn hdr_post() -> String {
    wgsl!("shaders/hdr_post.wgsl").to_string()
}

/// The bake of the sky's light, which reads the frame block and the sky
/// through the prelude as every lit pass does (`ibl.rs`).
pub(crate) fn sky_ibl() -> String {
    format!(
        "{MATERIAL_MATH}\n{PRELUDE}\n{}",
        wgsl!("shaders/sky_ibl.wgsl")
    )
}

/// Half-resolution GTAO and screen-space sun contact shadows (`ssao.rs`).
pub(crate) fn ssao() -> String {
    format!("{MATERIAL_MATH}\n{PRELUDE}\n{}", wgsl!("shaders/ssao.wgsl"))
}

pub(crate) fn veil() -> String {
    format!("{MATERIAL_MATH}\n{PRELUDE}\n{}", wgsl!("shaders/veil.wgsl"))
}

pub(crate) fn collider_overlay() -> String {
    format!(
        "{MATERIAL_MATH}\n{PRELUDE}\n{WIND}\n{LIMBS}\n{}",
        wgsl!("shaders/collider_overlay.wgsl")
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
        (
            "inspect fruit",
            inspection(foliage_variant(Develops::Stage), true),
        ),
        (
            "inspect cones",
            inspection(foliage_variant(Develops::Cone), true),
        ),
        ("inspect forest foliage", inspection(forest_foliage(), true)),
        ("inspect forest flower", inspection(forest_flower(), true)),
        ("inspect forest wood", inspection(forest_wood(), true)),
        ("scene", scene()),
        ("forest scene", forest_scene()),
        ("sky", sky()),
        ("foliage", foliage()),
        ("developing_organ", foliage_variant(Develops::Stage)),
        ("cones", foliage_variant(Develops::Cone)),
        ("forest organ", without_close_search(foliage())),
        (
            "forest developing organ",
            without_close_search(foliage_variant(Develops::Stage)),
        ),
        (
            "forest cones",
            without_close_search(foliage_variant(Develops::Cone)),
        ),
        ("wood", wood(false)),
        ("smooth wood", wood(true)),
        ("cut wood", cut_wood(false, false, Bark::Kept)),
        ("smooth cut wood", cut_wood(true, false, Bark::Kept)),
        ("exfoliating cut wood", cut_wood(true, false, Bark::Shed)),
        ("cut wood with burls", cut_wood(false, true, Bark::Kept)),
        (
            "smooth cut wood with burls",
            cut_wood(true, true, Bark::Kept),
        ),
        (
            "exfoliating cut wood with burls",
            cut_wood(true, true, Bark::Shed),
        ),
        ("exfoliating wood", peeling_wood(false)),
        ("exfoliating wood with burls", peeling_wood(true)),
        ("layered wood", layered_wood(false)),
        ("layered wood with burls", layered_wood(true)),
        (
            "inspect layered burls",
            inspection(layered_wood(true), true),
        ),
        ("layered cut wood", cut_wood(true, false, Bark::Layered)),
        (
            "layered cut wood with burls",
            cut_wood(true, true, Bark::Layered),
        ),
        ("exfoliating forest", forest_finish(Bark::Shed)),
        ("layered forest", forest_finish(Bark::Layered)),
        ("shadow", shadow()),
        ("select", select()),
        ("curve", curve(false, false, false)),
        ("curve with sites", curve(true, false, false)),
        ("curve with burls", curve(true, true, false)),
        ("cut curve", curve(false, false, true)),
        ("cut curve with sites", curve(true, false, true)),
        ("cut curve with burls", curve(true, true, true)),
        ("wood with burls", wood_variant(false, true)),
        ("smooth wood with burls", wood_variant(true, true)),
        ("collider overlay", collider_overlay()),
        ("forest pack", forest_pack()),
        ("forest curve", forest_curve()),
        ("forest foliage select", forest_foliage_select()),
        ("forest wood", forest_wood()),
        ("forest foliage", forest_foliage()),
        ("forest foliage with felt", forest_blades(true)),
        ("forest leaf record", forest_leaf_record()),
        ("forest flower", forest_flower()),
        ("forest shadow", forest_shadow()),
        ("wind grid", wind_grid()),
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
