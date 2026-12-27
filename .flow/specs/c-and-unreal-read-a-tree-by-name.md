---
id: c-and-unreal-read-a-tree-by-name
title: "C and Unreal read a tree by name"
---

# C and Unreal read a tree by name

The third child of `the-structure-of-1-0`: its R2, and R4 for Unreal. Design: `.flow/evidence/the-structure-of-1-0/DESIGN.md`, C2 and C4.

## Goal

A C program and a Blueprint name a parameter by its path, as npm, the Studio and a saved tree do. Today they pass a list of floats in the library's own order. That order changed 28 times between 14 and 26 Dec 2026 under one version number, so a list kept from yesterday can grow another tree without a word.

Owner, 27 Dec 2026, yes: C and Unreal pass parameters by name, and the numbered list goes before the first plugin download.

## What the header says today

Checked against `crates/telperion-ffi/include/telperion.h`, its Rust and its callers at master `6acd77ac6`.

- Seven functions carry the list: `telperion_preset_params`, `telperion_preset_params_by_id`, `telperion_params_default`, `telperion_params_blend`, `telperion_params_from_json`, `telperion_params_validate` and `telperion_session_create`. `telperion_param_count` gives its length.
- The list rounds every parameter to a 32-bit float. npm hands the grower 64-bit numbers, so C and npm grow different trees from one family.
- `telperion_params_from_json` reads a whole or partial family, bare or in one of our exports, and refuses by name. It rounds an age that is not whole, and hands out 0 for an age of 0. `telperion_session_create` takes a `max_age` of 0 for the family's own age.
- `telperion_wind_step` takes its direction in radians. npm's `setWind` takes degrees.
- The centre in `TelperionCrownSummary` has Z up. Everything else in the header has Y up.
- Four functions have no caller in the plugin, its checks, the C++ harness or the documents: `telperion_params_default`, `telperion_preset_params`, `telperion_session_grow_to` and `telperion_wind_reset`. The crate's own tests call the second and third.
- One name carries a version, `telperion_mesh_material_params_v2`. No `telperion_mesh_material_params` exists.
- No test compares the header with the Rust it describes. One size is asserted, `TelperionLimbPose`, against the core's.
- The plugin logs an error when the library's version is not the header's, and then uses the library all the same (`TelperionRuntimeModule.cpp`).
- The plugin hands every tree the same wind direction, whichever way the tree is turned (`TelperionTreeComponent.cpp`, `TickComponent`). From that I read that two trees turned apart bend apart. The run of 27 Dec 2026 showed the opposite: the plugin tells the solver how the tree is turned (`UpdateBodyMotion`), and the solver turns the wind (`wind.rs`, `substep`).

## Acceptance Criteria

- **R1 By name.** No function of the header takes or returns a list of parameters. A family is JSON text. A session starts from a family or from a preset's name. Several rows change in one call, each named by its path. A blend of two families returns a family. A row, a value or a document that is refused is named, and nothing is written.
- **R2 The same tree as npm.** For three species that flower, needle and broadleaf between them, C and the npm binding are given one seed and one age: they grow the same number of wood vertices, leaves and flowers, in the same places, bit for bit. Every preset's family that C hands out reads back number for number.
- **R3 The header is what the library is.** Every struct, function and number in the header is compared with the Rust by a test, and a struct added on one side alone fails it. The C program in `docs/native-entry.md` is compiled and run by a test.
- **R4 One break.** Wind in degrees, the crown's centre Y up, an age of 0 or of part of a year refused, no `_v2`, the functions without a caller gone, and the interface version raised once, to 2.
- **R5 Unreal by name.** The tree component hands out its family as JSON and changes several named parameters with one rebuild. The float arrays and their functions are gone. Trees in a level, planted by preset, by blend or by JSON file, need no change.
- **R6 Unreal refuses another library.** With a library of another version the plugin says so once, by both numbers, and grows nothing.
- **R7 Wind from one side.** In one wind, two Unreal trees turned apart bend to the same side of the world, a stated one, also after their parent is turned. The check runs on the plugin as it is today first; if it is green there, this item is dropped. *Dropped on 27 Dec 2026: it was green there, and red with the change, which turned the wind a second time. The change is out, and the check stays.*
- **R8** The plugin compiles against the new header, and its own checks pass in a live run once the host allows one. A packaged project grows, cuts and moves a tree.

## Boundaries

- The table for older trees is child 2's (`params::saved` in the core, #429). C and the plugin open saved trees through it, and nothing of it changes here.
- No handle for a family, no parameter-by-parameter setters.
- No change to growth, meshes or materials. Trees grown from C and Unreal do change in single twigs, because their parameters are no longer rounded.
- npm and the browser are not touched.

## Decision Context

- **One reader for saved trees.** `telperion_family_open` is the core's `params::saved`, npm's `open` (#429). A family passed to the other functions is the bare object, and a row it leaves out is Ordinary's; an export handed to them is refused by name, so an older tree never grows with the wrong values in silence. The plugin opens every document it is given, so a document with only some rows is refused there, and `ChangeParameters` does that work.
- **A blend has the first family's seed at both ends too.** The core hands back the second family unchanged at the far end and leaves the seed to its caller, so the interface sets it.
- **Text, not a handle.** A handle would need a call for each thing one can do to it, and an owner. Text is what the Studio downloads and the Library serves. The library hands it out, and `telperion_text_free` takes it back.
- **Rows are named by path**, `{"/canopy/scatter": 40}`, the form Studio patches and `docs/parameters.md` already use. A Blueprint map of names and numbers is the same thing, so a switch also takes 0 and 1. `null` clears an optional parameter.
- **A blend's age is a whole year.** The core rounds it to the nearest between the two ends, and the interface at them. A saved tree that states part of a year is refused, as npm's `open` refuses it. A family passed to the other functions may state one, because the year is passed beside it.
- **`telperion_session_grow_to` goes.** `telperion_session_step_year` does the same.
- **The exact JSON reader stays out.** Without `serde_json`'s `float_roundtrip`, a number of 17 digits can read back one step off in its last bit: 2,837 of 20,000 random ones did, none of the 4,721 numbers in the shipped presets (27 Dec 2026). An older Library tree has such a number once it is opened: its flowers open at 0.44999999999999996, which reads back as 0.45. npm's core reads with the same reader, so C and npm agree. Turning it on is one line in the core's `Cargo.toml`, and with it 200 of 200 numbers read back exactly in a test. It is left out here because it changes npm's core and every suite that reads the core, the drawing ones too.
- **The plugin takes whichever default material is current.** The shipped leaf material is older than its code, so the plugin builds a current one in the project; it used to go on preferring the shipped one, and cooking a game then failed.
- **Wind 0 degrees** is what it is in npm, along the tree space's +X. In an Unreal level that is -Y, and 90 degrees is +X, for every tree however it is turned.
