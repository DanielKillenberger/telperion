use std::path::Path;
use telperion_materials::hlsl;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = [
        (
            hlsl::UE_MATERIAL_MATH_USH_RELPATH,
            hlsl::transpile_material_math_hlsl(),
        ),
        (hlsl::UE_BARK_USH_RELPATH, hlsl::transpile_bark_hlsl()),
        (
            hlsl::UE_CUT_WOOD_USH_RELPATH,
            hlsl::transpile_cut_wood_hlsl(),
        ),
    ];
    for (path, text) in files {
        let text = text.expect("the shaders as HLSL");
        std::fs::write(root.join(path), &text).expect("write the .ush");
        println!("Wrote {path} ({} bytes)", text.len());
    }
}
