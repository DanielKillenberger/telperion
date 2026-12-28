//! The Studio's maths for three.js: the crown's light (`shaders/three.wgsl`)
//! the bark (`shaders/three_bark.wgsl`) and a cut's faces (`shaders/three_cut.wgsl`) with what each reads of the shared
//! shaders, written by naga as GLSL for `WebGLRenderer` and as WGSL for
//! `WebGPURenderer`, into checked-in TypeScript files.
use crate::wgsl::{
    BARK, BARK_PAPERY, CROWN_LIGHT, CUT_LOOK, CUT_TOOL, LAYERS, LENTICEL, MATERIAL_MATH, ORGAN,
    PLATES, RACHIS, SKIN, SMOOTH, STALK, TIMBER,
};
use naga::{
    back::{glsl, wgsl},
    compact::{compact, KeepUnused},
    valid::{Capabilities, ValidationFlags, Validator},
};
use std::collections::HashMap;

const ENTRIES: &str = include_str!("shaders/three.wgsl");
const BARK_ENTRY: &str = include_str!("shaders/three_bark.wgsl");
const CUT_ENTRY: &str = include_str!("shaders/three_cut.wgsl");
const STALK_ENTRY: &str = include_str!("shaders/three_stalk.wgsl");
/// A stage that asks every question, so that nothing else is kept.
const STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    let tissue = tree_tissue(a.x, a, b, a.y);
    let leaf = tree_leaf(a.x > b.x, a.xy, a, b, a.xyz, b.xyz, a.yzw, a.xyz, b.xyz, a.xy, b, a, b, a.y, a.zw, a.x);
    return leaf[0] + leaf[1] + leaf[2] + vec4f(tree_round(a.xyz, b.xyz, a.yzw, b.xy), a.x) + vec4f(tree_pigment(a.x, a.y > b.y, a.xyz, b.xyz, tissue, a.yzw, b, a.x, a.y, a.xy, b, a.z, a.w) + tissue + tree_through(a.x, a.xyz, tissue, a.xyz, b.xyz, b.xyz, a.x, a.y, tree_shoot(a.x, a.xyz, b.xyz)) * tree_within(a.x, a.xyz, b.xyz) + tree_facing(a.xyz, b.xyz, b)
        + tree_ambient(a.x, a.y, a.z, a.xyz, tissue, b.xyz, a, a.x, a.y, a.xyz, b.xyz, a.xyz, b.xyz, a.y),
        tree_reflected(a.x, a.y, b, a.z));
}";
const BARK_STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    let rows = mat4x4f(a, b, a, b);
    let bark = tree_bark(a.xyz, b, a.yzw, b.yzw, a.xyw, rows, rows, rows, rows, rows
        , rows // PEEL
    );
    return bark[0] + bark[1] + bark[2];
}";

const STALK_STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    let stalk = tree_stalk(a.xy, mat4x4f(a, b, a, b), b.xy, a, b.z);
    return stalk[0] + stalk[1] + stalk[2];
}";

const CUT_STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    let cut = tree_cut(a.xyz, b.xyz, a.yzw, a.xyw, b.yzw, a.xzw);
    return cut[0] + cut[1];
}";

/// Every generated file: its path from the workspace root and its text. The
/// bark is one file a language, since a page loads the one its renderer
/// reads, and the marks of some barks, pores and peeling, are one more.
pub fn files() -> Result<[(&'static str, String); 7], String> {
    let source = format!("{MATERIAL_MATH}\n{CROWN_LIGHT}\n{ENTRIES}\n{STAGE}");
    let [glsl, wgsl] = written(&source, 't', &mut Names::default(), &[])?;
    let light = constant("LIGHT_GLSL", &glsl) + &constant("LIGHT_WGSL", &wgsl);
    let source = format!("{RACHIS}\n{STALK}\n{ORGAN}\n{STALK_ENTRY}\n{STALK_STAGE}");
    let [glsl, wgsl] = written(&source, 's', &mut Names::default(), &[])?;
    let stalk = constant("STALK_GLSL", &glsl) + &constant("STALK_WGSL", &wgsl);
    let source =
        format!("{MATERIAL_MATH}\n{CUT_TOOL}\n{TIMBER}\n{CUT_LOOK}\n{CUT_ENTRY}\n{CUT_STAGE}");
    let [glsl, wgsl] = written(&source, 'c', &mut Names::default(), &["cut_rows"])?;
    let cut = constant("CUT_GLSL", &glsl) + &constant("CUT_WGSL", &wgsl);
    let (mut names, maps) = (Names::default(), ["bark_atlas_a", "bark_atlas_b"]);
    let plain = written(&bark_source(false), 'b', &mut names, &maps)?;
    let marked = written(&bark_source(true), 'b', &mut names, &maps)?;
    let bark = |text: &str| headed("three_bark.wgsl", &constant("BARK", text));
    let marks = |k: usize| headed("three_bark.wgsl", &marks(&plain[k], &marked[k]));
    Ok([
        (
            "packages/three/light.generated.ts",
            headed("three.wgsl", &light),
        ),
        (
            "packages/three/stalk.generated.ts",
            headed("three_stalk.wgsl", &stalk),
        ),
        (
            "packages/three/cut.generated.ts",
            headed("three_cut.wgsl", &cut),
        ),
        ("packages/three/bark-glsl.generated.ts", bark(&plain[0])),
        ("packages/three/bark-wgsl.generated.ts", bark(&plain[1])),
        ("packages/three/marks-glsl.generated.ts", marks(0)),
        ("packages/three/marks-wgsl.generated.ts", marks(1)),
    ])
}

/// A shader's text as a constant. Its type is written out, or the declarations
/// the package ships would hold the whole text once more.
fn constant(name: &str, text: &str) -> String {
    format!("export const {name}: string = `{text}`;\n")
}

/// `marked` told from `plain`: the lines the two share by the first and one
/// past the last of each run in `plain`, and between them its own lines.
fn marks(plain: &str, marked: &str) -> String {
    let lines: Vec<&str> = plain.split('\n').collect();
    let mut parts: Vec<Result<(usize, usize), String>> = Vec::new();
    for line in marked.split('\n') {
        let next = match parts.last() {
            Some(&Ok((_, end))) if lines.get(end) == Some(&line) => Some(end),
            _ => lines.iter().position(|l| *l == line),
        };
        match (parts.last_mut(), next) {
            (Some(Ok((_, end))), Some(at)) if *end == at => *end += 1,
            (_, Some(at)) => parts.push(Ok((at, at + 1))),
            (Some(Err(own)), None) => *own += &format!("\n{line}"),
            (_, None) => parts.push(Err(line.into())),
        }
    }
    let parts = parts.iter().map(|part| match part {
        Ok((from, to)) => format!("[{from}, {to}]"),
        Err(own) => format!("`{own}`"),
    });
    let parts = parts.collect::<Vec<_>>().join(",\n");
    format!("export const MARKS: readonly (string | [number, number])[] = [{parts}];\n")
}

fn bark_source(marks: bool) -> String {
    let layers = if marks { LAYERS } else { "" };
    let source = format!(
        "{MATERIAL_MATH}\n{CROWN_LIGHT}\n{BARK_ENTRY}\n{LENTICEL}\n{BARK}\n{layers}\n{PLATES}\n{SMOOTH}\n{SKIN}\n{BARK_PAPERY}\n{BARK_STAGE}"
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
        &format!("const SMOOTH_BARK: bool = {marks};"),
    );
    let dropped = |line: &str| {
        let line = line.trim_end();
        line.ends_with("// BURL")
            || !marks && (line.ends_with("// PEEL") || line.ends_with("// LAYER"))
    };
    let kept = source.split_inclusive('\n').filter(|line| !dropped(line));
    kept.collect()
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
/// and the bark, so each names what is its own by a `letter` of its own. `maps`
/// are its textures by their bindings, which is how naga names them in GLSL.
fn written(
    source: &str,
    letter: char,
    names: &mut Names,
    maps: &[&str],
) -> Result<[String; 2], String> {
    let mut module = naga::front::wgsl::parse_str(source).map_err(|e| e.emit_to_string(source))?;
    let valid = |module: &naga::Module| {
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(module)
            .map_err(|e| e.emit_to_string(source))
    };
    valid(&module)?;
    compact(&mut module, KeepUnused::No);
    flatten(&mut module);
    shorten(&mut module, letter, names);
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
    let mut glsl = functions(
        &glsl,
        "void main()",
        &["precision", "#version", "layout", "in ", "smooth in"],
    );
    for (k, map) in maps.iter().enumerate() {
        glsl = glsl.replace(&format!("_group_0_binding_{k}_fs"), map);
    }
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
        if let TypeInner::Image {
            arrayed: arrayed @ true,
            ..
        } = &mut ty.inner
        {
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

/// The short names given so far, by what each names, so that what two shaders
/// share is written alike in both.
#[derive(Default)]
struct Names(HashMap<String, String>);

impl Names {
    /// A name of two or three letters, `thing`'s alone.
    fn of(&mut self, thing: String) -> String {
        let letter = |k: usize| char::from(b'a' + (k % 26) as u8);
        let k = self.0.len();
        let name = match k.checked_sub(26 * 26) {
            None => [k / 26, k].map(letter).iter().collect(),
            Some(k) => [k / 676, k / 26, k].map(letter).iter().collect(),
        };
        self.0.entry(thing).or_insert(name).clone()
    }
}

/// Gives everything but the questions themselves a short name, since the
/// file ships and no one reads it: `three.wgsl` is where the maths is read.
fn shorten(module: &mut naga::Module, own: char, names: &mut Names) {
    let types: Vec<_> = module
        .types
        .iter()
        .map(|(handle, ty)| (handle, ty.clone()))
        .collect();
    for (handle, mut ty) in types {
        if let naga::TypeInner::Struct { members, .. } = &mut ty.inner {
            let named = ty.name.unwrap_or_default();
            for member in members {
                let field = member.name.take().unwrap_or_default();
                member.name = Some(names.of(format!("{named}.{field}")));
            }
            let short = names.of(format!("struct {named}"));
            ty.name = Some(format!("{}{short}", own.to_ascii_uppercase()));
            module.types.replace(handle, ty);
        }
    }
    for (handle, constant) in module.constants.iter_mut() {
        let named = constant.name.take();
        let named = named.unwrap_or_else(|| handle.index().to_string());
        constant.name = Some(format!("{own}_{}", names.of(format!("const {named}"))));
    }
    for (_, function) in module.functions.iter_mut() {
        let named = function.name.take().unwrap_or_default();
        let asked = named.starts_with("tree_") && named != "tree_flushed";
        let mut inside = |kind: &str, k: usize| names.of(format!("{named} {kind} {k}"));
        for (k, argument) in function.arguments.iter_mut().enumerate() {
            argument.name = Some(inside("takes", k));
        }
        for (k, (_, name)) in function.named_expressions.iter_mut().enumerate() {
            *name = inside("lets", k);
        }
        for (k, (_, local)) in function.local_variables.iter_mut().enumerate() {
            local.name = Some(inside("holds", k));
        }
        let short = names.of(format!("fn {named}"));
        function.name = Some(if asked {
            named
        } else {
            format!("{own}_{short}")
        });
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
