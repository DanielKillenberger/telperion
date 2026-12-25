fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (path, text) in telperion_materials::three::files().expect("write the maths for three.js") {
        std::fs::write(root.join(path), &text).expect("write the generated file");
        println!("Wrote {path} ({} bytes)", text.len());
    }
}
