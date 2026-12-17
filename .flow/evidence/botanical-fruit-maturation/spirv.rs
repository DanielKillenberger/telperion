// Run from the repository root with the CI renderer's naga rlib.
// Compose the ordinary lit foliage module exactly as shaders.rs does.
use naga::back::spv;
use naga::compact::{compact, KeepUnused};
use naga::valid::{Capabilities, ValidationFlags, Validator};
use std::{fs, process::Command};

fn executable(revision: &str) -> Vec<u8> {
    let mut paths = vec!["crates/telperion-materials/src/shaders/material_math.wgsl".to_string()];
    for name in [
        "common", "wind", "canopy", "leaf", "unit", "stalk", "foliage",
    ] {
        paths.push(format!("crates/telperion-render/src/shaders/{name}.wgsl"));
    }
    let source = paths
        .iter()
        .map(|path| {
            let output = Command::new("git")
                .args(["show", &format!("{revision}:{path}")])
                .output()
                .unwrap();
            assert!(output.status.success());
            String::from_utf8(output.stdout).unwrap()
        })
        .collect::<Vec<_>>()
        .join("\n");
    let dormant: String = source
        .split_inclusive('\n')
        .filter(|line| !line.trim_end().ends_with("// FRUIT"))
        .collect();
    // Specialize the MSAA override to its default for the 4x capture.
    let source = dormant.replace("override single_sample:", "const single_sample:");
    let mut module = naga::front::wgsl::parse_str(&source).unwrap();
    compact(&mut module, KeepUnused::No);
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .unwrap();
    let mut options = spv::Options::default();
    options.flags.remove(spv::WriterFlags::DEBUG);
    spv::write_vec(&module, &info, &options, None)
        .unwrap()
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect()
}

fn main() {
    let base = executable("eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d");
    let head = executable("HEAD");
    for (name, bytes) in [("base", &base), ("head", &head)] {
        let path = format!(".flow/evidence/botanical-fruit-maturation/raw/{name}.spv");
        fs::write(path, bytes).unwrap();
    }
    assert!(base == head, "ordinary foliage SPIR-V changed");
    println!(
        "Identical after unused functions removed, {} bytes",
        base.len()
    );
}
