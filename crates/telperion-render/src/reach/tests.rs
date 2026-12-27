use super::reached;
use std::collections::BTreeSet;

fn entries(module: &naga::Module) -> BTreeSet<String> {
    module.entry_points.iter().map(|e| e.name.clone()).collect()
}

/// Every shipped module, cut, is still a module with the same stages, and
/// each function left in it is called by one of them.
#[test]
fn a_module_carries_what_its_stages_call_and_no_more() {
    let mut idle = Vec::new();
    for (name, source) in crate::shaders::all() {
        let cut = reached(&source);
        crate::shader_tests::check(name, &cut).unwrap();
        let [whole, module] = [&source, &cut].map(|s| naga::front::wgsl::parse_str(s).unwrap());
        assert_eq!(entries(&whole), entries(&module), "{name}");
        assert!(cut.len() < source.len(), "{name} kept every comment");
        for (_, function) in module.functions.iter() {
            let called = function.name.as_deref().unwrap();
            let uses = cut
                .split(|c: char| c != '_' && !c.is_alphanumeric())
                .filter(|word| *word == called)
                .count();
            if uses < 2 {
                idle.push(format!("{name}: {called}"));
            }
        }
    }
    assert!(idle.is_empty(), "called by nothing: {idle:?}");
}

/// What the browser is handed for a pass is the cut source, not the composed
/// one: the sky draws with a thirtieth of the prelude it is composed with.
#[test]
fn a_pass_is_handed_only_what_it_reaches() {
    let whole = crate::shaders::sky();
    let handed = crate::shaders::handed(whole.clone());
    assert!(
        handed.len() * 10 < whole.len(),
        "{} of {} bytes",
        handed.len(),
        whole.len()
    );
}

#[test]
fn a_declaration_is_kept_only_when_a_stage_leads_to_it() {
    let cut = reached(
        "enable f16; // the mark { in a comment\n\
         /* fn idle() { /* nested */ } */\n\
         override single: f32 = 0.;\n\
         struct Kept { at: vec4<f32>, }\n\
         struct Idle { at: Kept, };\n\
         const HALF = 1. / 2.;\n\
         @group(0) @binding(1) var<storage, read> rows: array<Kept>;\n\
         @group(0) @binding(2) var<uniform> unread: Idle;\n\
         fn deep(row: u32) -> vec4<f32> { return rows[row].at * HALF; }\n\
         fn idle() -> vec4<f32> { return deep(1u); }\n\
         @fragment fn stage() -> @location(0) vec4<f32> { return deep(0u); }\n",
    );
    for kept in [
        "enable f16",
        "override single",
        "struct Kept",
        "HALF =",
        "> rows",
        "fn deep",
        "fn stage",
    ] {
        assert!(cut.contains(kept), "{kept} was dropped from {cut}");
    }
    for gone in ["nested", "comment", "Idle", "unread", "fn idle"] {
        assert!(!cut.contains(gone), "{gone} was kept in {cut}");
    }
}
