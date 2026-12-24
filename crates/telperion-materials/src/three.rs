//! The Studio's maths for three.js: the crown's light (`shaders/three.wgsl`)
//! and the bark (`shaders/three_bark.wgsl`) with what each reads of the shared
//! shaders, written by naga as GLSL for `WebGLRenderer` and as WGSL for
//! `WebGPURenderer`, into checked-in TypeScript files.
use crate::wgsl::{BARK, CROWN_LIGHT, LENTICEL, MATERIAL_MATH, PLATES, SKIN, SMOOTH};
use naga::{
    back::{glsl, wgsl},
    compact::{compact, KeepUnused},
    valid::{Capabilities, ValidationFlags, Validator},
};

/// Relative paths from workspace root to the checked-in TypeScript files.
pub const THREE_LIGHT_RELPATH: &str = "packages/three/light.generated.ts";
/// The bark in either language: a page loads the one its renderer reads.
pub const THREE_BARK_RELPATHS: [&str; 2] = [
    "packages/three/bark-glsl.generated.ts",
    "packages/three/bark-wgsl.generated.ts",
];
const ENTRIES: &str = include_str!("shaders/three.wgsl");
const BARK_ENTRY: &str = include_str!("shaders/three_bark.wgsl");
/// A stage that asks every question, so that nothing else is kept.
const STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    let tissue = tree_tissue(a.x, a, b, a.y);
    let leaf = tree_leaf(a.x > b.x, a.xy, a, b, a.xyz, b.xyz, a.yzw, a.xyz, b.xyz, a.xy, b, a, b, a.y, a.zw, a.x);
    return leaf[0] + leaf[1] + leaf[2] + vec4f(tree_round(a.xyz, b.xyz, a.yzw, b.xy), a.x) + vec4f(tree_pigment(a.x, a.y > b.y, a.xyz, b.xyz, tissue, a.yzw, b, a.x, a.y, a.xy, b, a.z, a.w) + tissue + tree_through(a.x, a.xyz, tissue, a.xyz, b.xyz, b.xyz, a.x, a.y)
        + tree_ambient(a.x, a.y, a.z, a.xyz, tissue, b.xyz, a, a.x, a.y, a.xyz, b.xyz, a.xyz, b.xyz, a.y),
        tree_reflected(a.x, a.y, b, a.z));
}";
const BARK_STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    let rows = mat4x4f(a, b, a, b);
    let bark = tree_bark(a.xyz, b, a.yzw, b.yzw, a.xyw, rows, rows, rows, rows, rows);
    return bark[0] + bark[1] + bark[2];
}";

/// The text of the light's file.
pub fn light_module() -> Result<String, String> {
    let source = format!("{MATERIAL_MATH}\n{CROWN_LIGHT}\n{ENTRIES}\n{STAGE}");
    let [glsl, wgsl] = written(&source, 't')?;
    let text =
        format!("export const LIGHT_GLSL = `{glsl}`;\nexport const LIGHT_WGSL = `{wgsl}`;\n");
    Ok(headed("three.wgsl", &text))
}

/// The texts of the bark's two files: the Studio's skin without the marks that only
/// some barks carry.
pub fn bark_modules() -> Result<[String; 2], String> {
    let source = format!(
        "{MATERIAL_MATH}\n{CROWN_LIGHT}\n{BARK_ENTRY}\n{LENTICEL}\n{BARK}\n{PLATES}\n{SMOOTH}\n{SKIN}\n{BARK_STAGE}"
    );
    // GLSL ES 3.00 cannot ask a texture for its levels; the maps are square
    // and their mips go down to one texel.
    let source = put(
        source,
        "textureNumLevels(bark_atlas_b)",
        "(u32(round(log2(f32(textureDimensions(bark_atlas_b).x)))) + 1u)",
    );
    let source = put(
        source,
        "const SMOOTH_BARK: bool = true;",
        "const SMOOTH_BARK: bool = false;",
    );
    let dropped = |line: &str| {
        ["// PEEL", "// BURL"]
            .iter()
            .any(|mark| line.trim_end().ends_with(mark))
    };
    let kept = source.split_inclusive('\n').filter(|line| !dropped(line));
    let texts = written(&kept.collect::<String>(), 'b')?;
    Ok(texts.map(|text| {
        headed(
            "three_bark.wgsl",
            &format!("export const BARK = `{text}`;\n"),
        )
    }))
}

/// The source with `new` for `old`, which it must hold.
fn put(source: String, old: &str, new: &str) -> String {
    assert!(source.contains(old), "the shaders no longer hold `{old}`");
    source.replace(old, new)
}

fn headed(from: &str, text: &str) -> String {
    format!(
        "/* Written by `cargo run -p telperion-materials --features three --example emit_three` from\n \
         * the reference renderer's own maths (`crates/telperion-materials/src/shaders/{from}`):\n \
         * change that, never this. */\n{text}"
    )
}

/// A WGSL source's functions as GLSL and as WGSL. One shader holds the light
/// and the bark, so each names what is its own by a `letter` of its own.
fn written(source: &str, letter: char) -> Result<[String; 2], String> {
    let mut module = naga::front::wgsl::parse_str(source).map_err(|e| e.emit_to_string(source))?;
    let valid = |module: &naga::Module| {
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(module)
            .map_err(|e| e.emit_to_string(source))
    };
    valid(&module)?;
    compact(&mut module, KeepUnused::No);
    flatten(&mut module);
    shorten(&mut module, letter);
    let info = valid(&module)?;
    let mut glsl = String::new();
    let options = glsl::Options {
        version: glsl::Version::new_gles(300),
        writer_flags: glsl::WriterFlags::empty(),
        ..Default::default()
    };
    let stage = glsl::PipelineOptions {
        shader_stage: naga::ShaderStage::Fragment,
        entry_point: "stage".into(),
        multiview: None,
    };
    glsl::Writer::new(
        &mut glsl,
        &module,
        &info,
        &options,
        &stage,
        Default::default(),
    )
    .and_then(|mut w| w.write())
    .map_err(|e| format!("GLSL: {e:?}"))?;
    let wgsl = wgsl::write_string(&module, &info, wgsl::WriterFlags::empty())
        .map_err(|e| format!("WGSL: {e:?}"))?;
    let glsl = functions(
        &glsl,
        "void main()",
        &["precision", "#version", "layout", "in ", "smooth in"],
    );
    // naga names a GLSL sampler by its binding: 0 and 1 are the bark's maps.
    let glsl = glsl
        .replace("_group_0_binding_0_fs", "bark_atlas_a")
        .replace("_group_0_binding_1_fs", "bark_atlas_b");
    let wgsl = functions(&wgsl, "@fragment", &[])
        .replace("<f32>", "f")
        .replace("texture_2df", "texture_2d<f32>");
    Ok([glsl, wgsl])
}

/// Makes a plain texture of each texture array: a three.js material holds one
/// family's maps, and three.js gives an array no mips of the caller's own.
fn flatten(module: &mut naga::Module) {
    use naga::{Expression, TypeInner};
    let images: Vec<_> = module
        .types
        .iter()
        .map(|(handle, ty)| (handle, ty.clone()))
        .collect();
    for (handle, mut ty) in images {
        if let TypeInner::Image { arrayed, .. } = &mut ty.inner {
            *arrayed = false;
            module.types.replace(handle, ty);
        }
    }
    for (_, function) in module.functions.iter_mut() {
        for (_, expression) in function.expressions.iter_mut() {
            if let Expression::ImageSample { array_index, .. }
            | Expression::ImageLoad { array_index, .. } = expression
            {
                *array_index = None;
            }
        }
    }
}

/// Gives everything but the questions themselves a name of two or three letters, since the
/// file ships and no one reads it: `three.wgsl` is where the maths is read.
fn shorten(module: &mut naga::Module, own: char) {
    let letter = |k: usize| char::from(b'a' + (k % 26) as u8);
    let two = (0..26 * 26).map(|k| format!("{}{}", letter(k / 26), letter(k)));
    let three =
        (0..26 * 26 * 26).map(|k| format!("{}{}{}", letter(k / 676), letter(k / 26), letter(k)));
    let mut names = two.chain(three).map(Some);
    let mut next = || names.next().expect("the maths has fewer than 18,252 names");
    let types: Vec<_> = module
        .types
        .iter()
        .map(|(handle, ty)| (handle, ty.clone()))
        .collect();
    for (handle, mut ty) in types {
        if let naga::TypeInner::Struct { members, .. } = &mut ty.inner {
            ty.name = next().map(|name| format!("{}{name}", own.to_ascii_uppercase()));
            members.iter_mut().for_each(|member| member.name = next());
            module.types.replace(handle, ty);
        }
    }
    for (_, constant) in module.constants.iter_mut() {
        constant.name = next().map(|name| format!("{own}_{name}"));
    }
    for (_, function) in module.functions.iter_mut() {
        if !function
            .name
            .as_ref()
            .is_some_and(|name| name.starts_with("tree_") && name != "tree_flushed")
        {
            function.name = next().map(|name| format!("{own}_{name}"));
        }
        function
            .arguments
            .iter_mut()
            .for_each(|argument| argument.name = next());
        for (_, name) in function.named_expressions.iter_mut() {
            *name = next().unwrap_or_default();
        }
    }
}

/// What stands before the stage, without the lines a material states itself
/// and without the indentation.
fn functions(source: &str, stage: &str, dropped: &[&str]) -> String {
    let end = source.find(stage).unwrap_or(source.len());
    let lines = source[..end].lines().map(str::trim);
    let kept = lines.filter(|l| !l.is_empty() && !dropped.iter().any(|d| l.starts_with(d)));
    let source = kept.map(tight).collect::<Vec<_>>().join("\n");
    // A line ends only behind a block, where `light.webgpu.ts` cuts the functions apart.
    source.replace(";\n", ";").replace("{\n", "{")
}

/// The line without the brackets that change nothing, the spaces beside its
/// operators and the zeros before its decimal points: the file ships.
fn tight(line: &str) -> String {
    let line: Vec<char> = unbracketed(line).chars().collect();
    let word = |k: Option<usize>| {
        k.and_then(|k| line.get(k))
            .is_some_and(|c| c.is_alphanumeric() || *c == '_')
    };
    let kept = |k: usize| match line[k] {
        ' ' => word(k.checked_sub(1)) && word(Some(k + 1)),
        '0' if line.get(k + 1) == Some(&'.') => word(k.checked_sub(1)),
        _ => true,
    };
    (0..line.len())
        .filter(|&k| kept(k))
        .map(|k| line[k])
        .collect()
}

/// The line without the brackets round a whole value: one that is returned,
/// assigned, an argument, or bracketed already.
fn unbracketed(line: &str) -> String {
    let (mut open, mut dropped) = (Vec::new(), Vec::new());
    for (at, c) in line.char_indices() {
        match c {
            '(' => open.push(at),
            ')' => {
                let start = open.pop().expect("naga closes what it opened");
                let before = line[..start].trim_end();
                let begins = ["(", ",", " =", "return"]
                    .iter()
                    .any(|b| before.ends_with(b));
                if begins && line[at + 1..].starts_with([')', ',', ';']) {
                    dropped.extend([start, at]);
                }
            }
            _ => {}
        }
    }
    line.char_indices()
        .filter(|(at, _)| !dropped.contains(at))
        .map(|(_, c)| c)
        .collect()
}
