//! Canonical WGSL -> HLSL transpilation via `naga` for Unreal Engine 5: the
//! surface maths (`TelperionMaterialMath.ush`), the bark (`TelperionBark.ush`)
//! and the wood a cut shows (`TelperionCutWood.ush`), guarded against drift in
//! CI.

use crate::bark_entry;
use crate::wgsl::{CUT_LOOK, CUT_TOOL, LAYERS, LIMB_LAYERED, MATERIAL_MATH, TIMBER};
use naga::compact::{compact, KeepUnused};

/// Relative path from workspace root to the checked-in UE5 HLSL header.
pub const UE_MATERIAL_MATH_USH_RELPATH: &str =
    "plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush";
pub const UE_CUT_WOOD_USH_RELPATH: &str =
    "plugins/unreal/Telperion/Shaders/Private/TelperionCutWood.ush";
pub const UE_BARK_USH_RELPATH: &str = "plugins/unreal/Telperion/Shaders/Private/TelperionBark.ush";

/// Transpiles canonical WGSL into UE5-ready HLSL (`TelperionMaterialMath.ush`).
pub fn transpile_material_math_hlsl() -> Result<String, String> {
    let body = written(MATERIAL_MATH, |_| ())?;
    let source = "telperion_materials::wgsl::MATERIAL_MATH";
    Ok(headed(source, "TELPERION_MATERIAL_MATH_USH", &body))
}

/// The bark at one point: `tree_bark`, the Studio's own skin.
pub fn transpile_bark_hlsl() -> Result<String, String> {
    const STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    let rows = mat4x4f(a, b, a, b);
    let bark = tree_bark(a.xyz, b, a.yzw, b.yzw, a.xyw, rows, rows, rows, rows, rows, rows, a, b, b.xy);
    return bark[0] + bark[1] + bark[2];
}";
    let source = bark_entry::source(LAYERS);
    let place = "    LIMB_AND_BEARER; // BEARER\n";
    assert!(source.contains(place), "a limb no longer meets its bearer");
    let source = source.replace(place, LIMB_LAYERED);
    let dropped = |line: &str| ["// ALONE", "// BURL", "// CUT"].map(|mark| line.ends_with(mark));
    let kept = source
        .lines()
        .filter(|line| !dropped(line.trim_end()).contains(&true));
    let source = kept.collect::<Vec<_>>().join("\n") + STAGE;
    let body = asked(&source, "tree_bark", "skin")?;
    let body = handed(&body, "SamplerState", "bark_repeat");
    let body = handed(&body, "Texture2D<float4>", "bark_atlas_b");
    let body = handed(&body, "Texture2D<float4>", "bark_atlas_a");
    let source = "crates/telperion-materials/src/shaders/three_bark.wgsl";
    Ok(headed(source, "TELPERION_BARK_USH", &body))
}

/// The wood at any point of a cut face: `tree_cut`, as three.js has it.
pub fn transpile_cut_wood_hlsl() -> Result<String, String> {
    const ENTRY: &str = include_str!("shaders/three_cut.wgsl");
    const STAGE: &str = "
@fragment fn stage(@location(0) a: vec4f, @location(1) b: vec4f) -> @location(0) vec4f {
    return tree_cut(a.xyz, b.xyz, a.yzw, a.xyw, b.yzw, a.xzw)[0];
}";
    let source = format!("{MATERIAL_MATH}\n{CUT_TOOL}\n{TIMBER}\n{CUT_LOOK}\n{ENTRY}\n{STAGE}");
    let body = asked(&source, "tree_cut", "sawn")?;
    let body = handed(&body, "Texture2D<float4>", "cut_rows");
    let source = "crates/telperion-materials/src/shaders/three_cut.wgsl";
    Ok(headed(source, "TELPERION_CUT_WOOD_USH", &body))
}

/// The function `entry` of `source` with all it calls. One material may hold
/// two such files, so everything but the entry has `own` before its name.
fn asked(source: &str, entry: &str, own: &str) -> Result<String, String> {
    let body = written(source, |module| {
        compact(module, KeepUnused::No);
        bark_entry::flatten(module);
        let named = |name: &mut Option<String>| {
            if let Some(name) = name.as_mut().filter(|name| *name != entry) {
                name.insert_str(0, &format!("{own}_"));
            }
        };
        let functions = module.functions.iter_mut();
        functions.for_each(|(_, function)| named(&mut function.name));
        let constants = module.constants.iter_mut();
        constants.for_each(|(_, constant)| named(&mut constant.name));
        let types = module.types.iter().filter(|(_, ty)| ty.name.is_some());
        let types: Vec<_> = types.map(|(at, ty)| (at, ty.clone())).collect();
        for (at, mut ty) in types {
            named(&mut ty.name);
            module.types.replace(at, ty);
        }
        let globals = module.global_variables.iter_mut();
        let private = globals.filter(|(_, global)| global.binding.is_none());
        private.for_each(|(_, global)| named(&mut global.name));
    })?;
    let body = body
        .replace("naga_", &format!("naga_{own}_"))
        .replace("ZeroValue", &format!("{own}_ZeroValue"));
    // naga reads a sampler from a heap; Unreal hands a material its own.
    let heap = |line: &&str| !line.contains("SamplerHeap") && !line.contains("SamplerIndexArray");
    let body: String = body.split_inclusive('\n').filter(heap).collect();
    let (before, asked) = body
        .split_once("struct FragmentInput_stage")
        .unwrap_or_default();
    let after = asked.split_once("};\n").map_or("", |(_, after)| after);
    let after = after.split("float4 stage(").next().unwrap_or_default();
    Ok(format!("{before}{}", after.trim_start()))
}

fn written(source: &str, change: impl Fn(&mut naga::Module)) -> Result<String, String> {
    let told = |e: String| format!("WGSL error:\n{e}");
    let mut module =
        naga::front::wgsl::parse_str(source).map_err(|e| told(e.emit_to_string(source)))?;
    change(&mut module);
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .map_err(|e| told(e.emit_to_string(source)))?;
    let options = naga::back::hlsl::Options {
        shader_model: naga::back::hlsl::ShaderModel::V6_0,
        zero_initialize_workgroup_memory: false,
        ..Default::default()
    };
    let mut body = String::new();
    naga::back::hlsl::Writer::new(&mut body, &options, &Default::default())
        .write(&module, &info, None)
        .map_err(|e| format!("HLSL codegen error: {e:?}"))?;
    let body: String = body.split_inclusive('\n').map(chosen).collect();
    if body.matches("select(").count() < by_component(&module, &info) {
        return Err("naga writes a choice by component in a new way".into());
    }
    filled(&body)
}

/// How many choices of the module are made for each component of a vector.
fn by_component(module: &naga::Module, info: &naga::valid::ModuleInfo) -> usize {
    let of = |(at, function): (naga::Handle<naga::Function>, &naga::Function)| {
        let is_vector = |condition: naga::Handle<naga::Expression>| {
            let ty = info[at][condition].ty.inner_with(&module.types);
            matches!(ty, naga::TypeInner::Vector { .. })
        };
        let choices = function.expressions.iter().filter(|(_, e)| {
            matches!(e, naga::Expression::Select { condition, .. } if is_vector(*condition))
        });
        choices.count()
    };
    module.functions.iter().map(of).sum()
}

/// `line` with `select` where naga writes `(a > (b).xxxx ? c : d)`: the shaders
/// of Unreal's ray tracing take `?` for one number alone.
fn chosen(line: &str) -> String {
    let by_component = [".xx) ? ", ".xxx) ? ", ".xxxx) ? "].iter();
    let Some(asked) = by_component
        .filter_map(|end| Some(line.find(end)? + end.len() - 3))
        .min()
    else {
        return line.to_owned();
    };
    // The first `stop` that stands outside any brackets opened on the way.
    let upto = |text: &str, stop: char| {
        let mut depth = 0;
        text.find(|c| {
            let found = depth == 0 && c == stop;
            depth += i32::from(c == '(') - i32::from(c == ')');
            found
        })
    };
    let mut depth = 0;
    let open = line[..asked].rfind(|c| {
        let found = depth == 0 && c == '(';
        depth += i32::from(c == ')') - i32::from(c == '(');
        found
    });
    let taken = &line[asked + 3..];
    let (Some(open), Some(colon)) = (open, upto(taken, ':')) else {
        return line.to_owned();
    };
    let condition = &line[open + 1..asked];
    let (yes, no) = (taken[..colon].trim_end(), &taken[colon + 2..]);
    chosen(&format!("{}select({condition}, {yes}, {no}", &line[..open]))
}

/// `source` with every array handed out as an argument. naga returns one by a
/// `typedef` of it, which Unreal's shader minifier drops as unused. An array
/// written in any other way is an error that shows its line.
pub(crate) fn filled(source: &str) -> Result<String, String> {
    let mut out = String::with_capacity(source.len());
    let mut array: Option<(&str, &str)> = None;
    for line in source.split_inclusive('\n') {
        let typed = line
            .strip_prefix("typedef ")
            .and_then(|l| l.split_once(' '));
        if let Some((kind, size)) = typed.and_then(|(k, l)| Some((k, l.split_once('[')?.1))) {
            array = Some((kind, size.split(']').next().unwrap_or_default()));
        } else if let (Some((kind, size)), true) = (array, line.starts_with("ret_Constructarray")) {
            let (_, call) = line.split_once(' ').unwrap_or_default();
            out += "void ";
            out += &call.replacen('(', &format!("(out {kind} ret[{size}], "), 1);
        } else if array.is_some() && line.trim() == "return ret;" {
            array = None;
        } else if let (Some(_), Some((_, values))) = (array, line.split_once("] = { ")) {
            let values = values.split(" };").next().unwrap_or_default();
            for (at, value) in values.split(", ").enumerate() {
                out += &format!("    ret[{at}] = {value};\n");
            }
        } else if let Some((into, call)) = line.split_once(" = Constructarray") {
            let name = into.trim_start();
            let indent = &line[..into.len() - name.len()];
            // Where it is also declared here, by `kind name[size]`.
            let name = match name.split_once(' ') {
                Some((_, array)) => {
                    out += &format!("{into};\n");
                    array.split('[').next().unwrap_or_default()
                }
                None => name,
            };
            let call = call.replacen('(', &format!("({name}, "), 1);
            out += &format!("{indent}Constructarray{call}");
        } else {
            out += line;
        }
    }
    let known = |line: &&str| {
        let left = line.trim_start();
        let left = left.strip_prefix("void ").unwrap_or(left);
        let left = left.strip_prefix("Constructarray").unwrap_or(left);
        !left.contains("Constructarray") && !left.contains("typedef")
    };
    match out.lines().find(|line| !known(line)) {
        Some(line) => Err(format!("naga writes an array in a new way: `{line}`")),
        None => Ok(out),
    }
}

fn headed(source: &str, guard: &str, body: &str) -> String {
    format!(
        "// AUTO-GENERATED BY `telperion-materials` (naga WGSL -> HLSL) — DO NOT EDIT BY HAND.\n\
         // Canonical source: {source}\n\
         // Regenerate with: cargo run -p telperion-materials --features hlsl --example emit_ue_ush\n\
         #ifndef {guard}\n\
         #define {guard}\n\n\
         {}\n\n\
         #endif // {guard}\n",
        body.trim_end()
    )
}

/// `source` with its global `name`, a `kind`, as the first argument of every
/// function that reads it or calls one that does: a material's texture is no
/// global in Unreal.
fn handed(source: &str, kind: &str, name: &str) -> String {
    let global = |line: &&str| !line.starts_with(&format!("{kind} {name}"));
    let mut source: String = source.split_inclusive('\n').filter(global).collect();
    let mut left = vec![name.to_owned()];
    while let Some(read) = left.pop() {
        let mut own = String::new();
        let mut out = String::with_capacity(source.len());
        for line in source.split_inclusive('\n') {
            let defines = !line.starts_with([' ', '}', '{', '#', '/']) && line.contains('(');
            if let (true, Some((before, _))) = (defines, line.split_once('(')) {
                own = before.rsplit(' ').next().unwrap_or_default().to_owned();
            } else if holds(line, &read) && !out.contains(&format!(" {own}({kind} {name}, ")) {
                out = out.replace(&format!(" {own}("), &format!(" {own}({kind} {name}, "));
                left.push(own.clone());
            }
            out.push_str(line);
        }
        source = out;
        if read != name {
            let calls = |line: &str| match line.starts_with([' ', '\t']) {
                true => called(line, &read, name),
                false => line.to_owned(),
            };
            source = source.split_inclusive('\n').map(calls).collect();
        }
    }
    source
}

/// Where `word` stands in `line` as a word of its own.
fn holds(line: &str, word: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    line.split(|c| !part(c)).any(|found| found == word)
}

/// `line` with `argument` before those of its calls of `function`.
fn called(line: &str, function: &str, argument: &str) -> String {
    let call = format!("{function}(");
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find(&call) {
        let whole = !rest[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
        out += &rest[..at + call.len()];
        rest = &rest[at + call.len()..];
        if whole {
            out += argument;
            out += ", ";
        }
    }
    out + rest
}
