use std::path::Path;
use telperion_materials::hlsl::{transpile_material_math_hlsl, UE_MATERIAL_MATH_USH_RELPATH};

fn main() {
    let hlsl = transpile_material_math_hlsl().expect("failed to transpile material_math.wgsl");
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let dst = repo_root.join(UE_MATERIAL_MATH_USH_RELPATH);
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent).expect("create Shaders/Private dir");
    }
    std::fs::write(&dst, &hlsl).expect("write TelperionMaterialMath.ush");
    println!(
        "Wrote {} ({} bytes)",
        UE_MATERIAL_MATH_USH_RELPATH,
        hlsl.len()
    );
}
