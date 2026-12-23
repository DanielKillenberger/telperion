use telperion_materials::three::{light_module, THREE_LIGHT_RELPATH};

fn main() {
    let text = light_module().expect("failed to write the crown's light for three.js");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::write(root.join(THREE_LIGHT_RELPATH), &text).expect("write the generated file");
    println!("Wrote {THREE_LIGHT_RELPATH} ({} bytes)", text.len());
}
