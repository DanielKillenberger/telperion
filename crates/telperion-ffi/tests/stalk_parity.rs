//! The Unreal plugin's `TelperionStalk.ush` repeats `stalk.wgsl` by hand, so
//! this holds the two to the same vertices: naga turns the WGSL into HLSL, and
//! one C++ program compiles both and measures the farthest pair.
use std::{fs, path::PathBuf, process::Command};

const UNIT: &str = include_str!("../../telperion-render/src/shaders/unit.wgsl");
const STALK: &str = include_str!("../../telperion-render/src/shaders/stalk.wgsl");
/// What the two files read of the renderer's uniforms.
const SCENE: &str = "struct Scene { stalk: vec4<f32>, eye: vec4<f32> }\nvar<private> u: Scene;\n";

/// The rachis's axis in `unit.wgsl`, without the placement reads before it or
/// the level error after it.
fn axis() -> &'static str {
    let from = UNIT
        .find("// A rachis's axis")
        .expect("unit.wgsl's axis section");
    let to = UNIT
        .find("// How far a ribbon")
        .expect("unit.wgsl's error section");
    &UNIT[from..to]
}

fn stalk_hlsl() -> String {
    let source = format!("{SCENE}{}\n{STALK}", axis());
    let module = naga::front::wgsl::parse_str(&source).expect("stalk.wgsl parses");
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .expect("stalk.wgsl validates");
    let mut hlsl = String::new();
    let options = naga::back::hlsl::Options::default();
    naga::back::hlsl::Writer::new(&mut hlsl, &options, &Default::default())
        .write(&module, &info, None)
        .expect("stalk.wgsl writes as HLSL");
    // C++ has no cast from zero to a struct, and no swizzle.
    hlsl.lines()
        .map(|line| match line.split_once(" = (") {
            Some((left, right)) if right.ends_with(")0;") => format!("{left} = {{}};\n"),
            _ => format!("{}\n", line.replace(".xyz", ".xyz()")),
        })
        .collect()
}

#[test]
fn the_plugins_stalks_stand_where_the_renderers_do() {
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let hlsl = out.join("stalk_wgsl.hlsl");
    let program = out.join("stalk_parity");
    fs::write(&hlsl, stalk_hlsl()).unwrap();
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/stalk_parity.cpp");
    let compiler = std::env::var("CXX").unwrap_or_else(|_| "g++".into());
    let built = Command::new(&compiler)
        .args(["-std=c++17", "-Wall", "-Wextra", "-Wno-unused", "-Werror"])
        .arg(format!("-DSTALK_WGSL_HLSL=\"{}\"", hlsl.display()))
        .args([source, "-o"])
        .arg(&program)
        .status()
        .unwrap_or_else(|e| panic!("{compiler} is needed to compare the two shaders: {e}"));
    assert!(built.success(), "the two shaders compile as C++");
    let run = Command::new(&program).output().unwrap();
    let text = String::from_utf8(run.stdout).unwrap();
    let read: Vec<f64> = text
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    let [pairs, at, normal, back, thinnest] = read[..] else {
        panic!("unexpected output: {text}")
    };
    println!("{pairs} pairs, farthest {at} m apart, normals {normal}");
    assert_eq!(pairs, 5. * 5. * 3. * (3. * 15. + 2. * 9.) * 6.);
    // A single-precision rounding step two metres from the origin is 0.24 um.
    assert!(at < 2e-6, "vertices stand {at} m apart");
    assert!(normal < 2e-5, "normals stand {normal} apart");
    assert!(back < 1e-6, "a pedicel doubles back {back} m");
    assert!(thinnest > 0.99, "a short pedicel is {thinnest} as thick");
}
