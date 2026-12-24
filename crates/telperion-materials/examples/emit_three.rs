use telperion_materials::three::{
    bark_modules, light_module, THREE_BARK_RELPATHS, THREE_LIGHT_RELPATH,
};

fn main() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let light = light_module().expect("write the light for three.js");
    let bark = bark_modules().expect("write the bark for three.js");
    let files = THREE_BARK_RELPATHS.into_iter().zip(bark);
    for (path, text) in files.chain([(THREE_LIGHT_RELPATH, light)]) {
        std::fs::write(root.join(path), &text).expect("write the generated file");
        println!("Wrote {path} ({} bytes)", text.len());
    }
}
