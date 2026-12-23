use telperion_materials::three::{
    eye_module, light_module, THREE_EYE_RELPATH, THREE_LIGHT_RELPATH,
};

fn main() {
    let light = light_module().expect("failed to write the crown's light for three.js");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (path, text) in [
        (THREE_LIGHT_RELPATH, light),
        (THREE_EYE_RELPATH, eye_module()),
    ] {
        std::fs::write(root.join(path), &text).expect("write the generated file");
        println!("Wrote {path} ({} bytes)", text.len());
    }
}
