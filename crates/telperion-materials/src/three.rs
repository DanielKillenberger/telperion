//! The crown's light for three.js: `shaders/three.wgsl` and what it reads of
//! the shared maths, written by naga as GLSL for `WebGLRenderer` and as WGSL
//! for `WebGPURenderer`, into one checked-in TypeScript file.
use crate::wgsl::{CROWN_LIGHT, EYE, SURFACE_MATH};
use naga::{
    back::{glsl, wgsl},
    compact::{compact, KeepUnused},
    valid::{Capabilities, ValidationFlags, Validator},
};

/// Relative path from workspace root to the checked-in TypeScript file.
pub const THREE_LIGHT_RELPATH: &str = "packages/three/light.generated.ts";
const ENTRIES: &str = include_str!("shaders/three.wgsl");
/// Relative path from workspace root to a petal's eye in TypeScript.
pub const THREE_EYE_RELPATH: &str = "packages/three/eye.generated.ts";
/// A stage that asks every question, so that nothing else is kept.
const STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    let tissue = tree_tissue(a.x, a, b, a.y);
    return vec4f(tree_back(a.xyz, b.xyz, tissue, a.xyz, a.x) + tissue + tree_through(a.x, a.xyz, tissue, a.xyz, b.xyz, b.xyz, a.x, a.y)
        + tree_ambient(a.x, a.y, a.z, a.xyz, tissue, b.xyz, a, a.x, a.y, a.xyz, b.xyz, a.xyz, b.xyz, a.y),
        tree_reflected(a.x, a.y, b, a.z));
}";

/// The file's text.
pub fn light_module() -> Result<String, String> {
    let source = format!("{SURFACE_MATH}\n{CROWN_LIGHT}\n{ENTRIES}\n{STAGE}");
    let mut module =
        naga::front::wgsl::parse_str(&source).map_err(|e| e.emit_to_string(&source))?;
    let valid = |module: &naga::Module| {
        Validator::new(ValidationFlags::all(), Capabilities::empty())
            .validate(module)
            .map_err(|e| e.emit_to_string(&source))
    };
    valid(&module)?;
    compact(&mut module, KeepUnused::No);
    shorten(&mut module);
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
    let wgsl = functions(&wgsl, "@fragment", &[]).replace("<f32>", "f");
    Ok(format!(
        "/* Written by `cargo run -p telperion-materials --features three --example emit_three` from\n \
         * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three.wgsl`):\n \
         * change that, never this. */\n\
         export const LIGHT_GLSL = `{glsl}`;\n\
         export const LIGHT_WGSL = `{wgsl}`;\n"
    ))
}

/// `eye.wgsl` as TypeScript, which colours each petal's vertices before they
/// are drawn. The function is arithmetic on numbers, and only its types and
/// the home of `min` and `max` are written differently there.
pub fn eye_module() -> String {
    let body = [
        ("-> f32", ": number"),
        (": f32", ": number"),
        ("fn eye_share", "export function eyeShare"),
        (") :", "):"),
        ("let ", "const "),
        ("max(", "Math.max("),
        ("min(", "Math.min("),
    ]
    .iter()
    .fold(EYE.to_string(), |text, (from, to)| text.replace(from, to));
    format!(
        "/* Written by `cargo run -p telperion-materials --features three --example emit_three` from\n \
         * `crates/telperion-materials/src/shaders/eye.wgsl`: change that, never this. */\n{body}"
    )
}

/// Gives everything but the questions themselves a two-letter name, since the
/// file ships and no one reads it: `three.wgsl` is where the maths is read.
fn shorten(module: &mut naga::Module) {
    let letter = |k: usize| char::from(b'a' + k as u8);
    let mut names = (0..26 * 26).map(|k| Some(format!("{}{}", letter(k / 26), letter(k % 26))));
    let mut next = || names.next().expect("the maths has fewer than 676 names");
    let types: Vec<_> = module
        .types
        .iter()
        .map(|(handle, ty)| (handle, ty.clone()))
        .collect();
    for (handle, mut ty) in types {
        if let naga::TypeInner::Struct { members, .. } = &mut ty.inner {
            ty.name = next().map(|name| format!("T{name}"));
            members.iter_mut().for_each(|member| member.name = next());
            module.types.replace(handle, ty);
        }
    }
    for (_, function) in module.functions.iter_mut() {
        if !function
            .name
            .as_ref()
            .is_some_and(|name| name.starts_with("tree_"))
        {
            function.name = next().map(|name| format!("t_{name}"));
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
