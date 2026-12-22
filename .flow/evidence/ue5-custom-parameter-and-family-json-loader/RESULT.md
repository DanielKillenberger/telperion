# UE 5.9 custom parameter and Family JSON loader: result

A custom species written as Family JSON now grows in Unreal Engine 5.9 without a built-in preset, from a file path on the component, a JSON string or a parameter array.

Every check below ran after the rebase onto master at `9b48c8690` (#312), unless it gives another date.

## Native library

- `cargo test --profile ci -p telperion-ffi`: 14 passed, 0 failed. Four tests are new:
  - `family_json_grows_the_same_tree_as_its_parameters_in_every_exported_shape` compares the mesh grown from the JSON with the mesh grown from the parsed `Family`, for the bare family, the `"family"` envelope and the `"family_json"` envelope.
  - `family_json_reads_partial_families_and_whole_year_ages`.
  - `family_json_refuses_what_it_cannot_read_by_name_and_writes_nothing`.
  - `params_validate_refuses_the_switches_and_counts_a_session_would_coerce`, which also accepts every shipped preset.
- `ffi_smoke.cpp`, built with CI's flags, passes. Its new block grows a custom cherry from JSON: seed 4000000007, age 12, 44,600 wood vertices, 2,507 leaves, 378 flowers.
- Once, on 21 Dec 2026, all 11 entries the production Species Library then served (`GET /api/trees/:id`) loaded with their own seed and age.
- `scripts/gate.py` on `5f64cbf64`, before the review fixes: 1,494 of 1,500 passed. Five failures are the render pixel tests that #311 and #312 record on the base; this branch changes neither the core nor the render crate. The sixth, `canopy_light`, hit the 120 s cut-off while other work ran on the desk, and passed alone in 104 s. The run took 2,192 s against its 1,560 s budget. The core without geometry, Node, package and typecheck steps passed. The review fixes touch only the FFI crate and the plugin, whose checks ran again after them.

## Unreal Engine 5.9

`ue-check/run.sh` stages the plugin and the release library in its own project, writes the test documents through the Library's `submission` (`library/schema.ts`), builds, and runs one commandlet offscreen on Vulkan. The build succeeded with no compiler error or warning, and the run reported **35 passed, 0 failed**. All trees below are 16 years old.

| Tree | Wood vertices | Leaves | Flowers |
|---|---|---|---|
| `FamilyJsonPath`, custom cherry | 120,869 | 3,578 | 3,416 |
| `PresetId`, Yoshino cherry | 114,085 | 3,267 | 5,082 |
| Custom cherry from `InitializeEmptySessionFromJson`, 1.5 m from another | 101,153 | 2,941 | 2,744 |

- The three document shapes, `SetParameters` and `InitializeEmptySessionFromParams` grow the same tree as `FamilyJsonPath`.
- A missing file and a misspelt parameter grow no tree. A malformed document, an array of the wrong length, an out-of-range value, a switch set to 2 and a tree whose mesh cannot be built all keep the current tree, its parameters, seed and age.
- Trees that grow side by side compete: the neighbour moves the custom cherry's crown centre 17 cm away from it.
- No material fell back to the engine default on the custom trees.

![Four stills from UE 5.9](ue59.jpg)

Top left: the Yoshino preset (white) beside the custom cherry (pink), every twig drawn. Top right: the same view at the plugin's default wood LODs. Bottom left: the competing pair. Bottom right: the custom blossom.

`scripts/ue-visual-qa.sh` on the same plugin source: 14 of 14 gates pass, with no magenta pixel, at 228 fps for the age-40 oak while the render tests ran on the same machine. I looked at all 13 captures and saw no defect.

## Found, not changed

At the default wood LODs a small tree loses all its twigs once it fits in view, so its blossoms float (top right). The shipped preset does the same. `PopulateVisualComponentsFromMesh` drops wood thinner than 10 mm and then 26 mm radius, whatever the size of the tree. This predates the branch and needs its own spec.

A packaged game was not tested. The documentation's packaging step rests on the engine's own setting for loose files.
