//! The generator digest: one number over everything a measurement depends
//! on, the core crate's sources, its preset value files, the metrics module
//! and what this crate keeps of them, so an iteration says which generator
//! measured it and `eval` knows a measurement that this build would not
//! repeat.
use std::path::{Path, PathBuf};

/// What a measurement reads, under `crates/telperion-core`.
const READ: [&str; 8] = [
    "src",
    "presets",
    "examples/species_metrics",
    "build.rs",
    "Cargo.toml",
    "../telperion-maker/src/measure.rs",
    "../telperion-maker/src/sky.rs",
    "../telperion-maker/src/layers.rs",
];

fn main() {
    let core = Path::new(&std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets it"))
        .join("../telperion-core");
    let mut files = Vec::new();
    for read in READ {
        println!("cargo::rerun-if-changed={}", core.join(read).display());
        walk(&core.join(read), &mut files);
    }
    files.sort();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for file in &files {
        let name = file
            .strip_prefix(&core)
            .expect("a file under the core crate");
        let bytes = std::fs::read(file).expect("a readable source file");
        for byte in name.to_string_lossy().bytes().chain(bytes) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    println!("cargo::rustc-env=TUNE_GENERATOR={hash:016x}");
}

/// Every file at or under `path`.
fn walk(path: &Path, files: &mut Vec<PathBuf>) {
    if path.is_file() {
        return files.push(path.to_path_buf());
    }
    for entry in std::fs::read_dir(path).expect("a readable source directory") {
        walk(&entry.expect("a readable entry").path(), files);
    }
}
