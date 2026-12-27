# From 0.6.x to 0.7.0

**A draft.** 0.7.0 is not released, and more may join it. Checked on 28 Dec 2026 against the published 0.6.2.

Most games change one thing: a tree kept as JSON now goes through `engine.open`. Everything new is in the [changelog](../CHANGELOG.md).

## Trees you saved

```ts
const tree = engine.build(JSON.parse(text), outputs); // before
const tree = engine.build(engine.open(JSON.parse(text)), outputs); // now
```

- **Without `open`, `build` refuses a whole family saved with 0.6.x** and says why: `/material/plateElongation` is now `/material/plateStretch`. `open` renames it and keeps the look.
- `open` takes a whole tree: a family, a Studio download or a library entry. A few changed values are not a tree. Set them on `presetById(...)`, as before.
- A tree saved with 0.7.0 does not open in 0.6.x. Update every place that reads your trees, a server too.
- A tree from 0.5.0 or earlier needs [the steps to 0.6.0](migration-0.6.0.md) first.

## If your code sets bark

Only one name changed, in JavaScript, C and Unreal.

| 0.6.x | 0.7.0 |
|---|---|
| `material.plateElongation`, default 0 | `material.plateStretch`, default 3.44 |

Where `material.exfoliation` is above 0, keep your number. Where it is 0, write 3.44: the old name did not move the furrows there, the new one does.

The parameters new in 0.7.0 rest at their default, so you can ignore them.

## What looks different

- **The same seed grows a slightly different tree**, as after 0.6.1 and 0.6.2. Trees stay where you planted them. If a path or a hut fits closely round one trunk, look at it again.
- **A Norway spruce from `presetById` is fuller, wider and lower**, and needs more memory: 11 models of a spruce forest hold 41 % more with `finest: 0.07` and 21 % more with 0.2. A spruce you saved keeps its own shape.
- **Each trunk has its own bark marks**, and young stems are smooth.
- **Line of sight is more accurate through small trees and shrubs.** If you compare the share in view with a number you tuned, tune it again.

## If you draw the arrays yourself

- `output.steps.mask` is `null` more often, for a birch for one. Those steps have no `uv` and need no texture. The type said so before.
- Your own bark material: add `diagnostics.barkPlace` to `aBark`, or all trees of a species keep the same marks.
- `surface: "limbs"`, beside `steps`, builds only the wood a forest draws close by and saves up to half the memory while `ThreeForest` is made. `surface: true` works as before. A tree drawn alone needs `true`.

No function, class, type or import of the npm package was removed or renamed. Three.js stays at 0.187 or 0.188.

## C

The interface version is 2: build the library and take its header together. A family is now JSON text, no longer a list of floats. [From C](native-entry.md#c) has a whole program.

| 0.6.x | 0.7.0 |
|---|---|
| `telperion_params_from_json` | `telperion_family_open` |
| `telperion_preset_params`, `telperion_preset_params_by_id` | `telperion_preset_family` |
| `telperion_params_default` | `telperion_preset_family("ordinary", …)` |
| `telperion_params_blend` | `telperion_family_blend` |
| writing into the list of floats | `telperion_family_change`, by path |
| `telperion_param_count`, `telperion_params_validate` | gone: every call that takes a family checks it |
| `telperion_session_create(params, len, seed, …)` | `telperion_session_create(family, seed, …)`, or `telperion_session_create_preset` |
| `telperion_session_grow_to(session, age, …)` | `telperion_session_step_year(session, years, …)`, by whole years from where it stands |
| `telperion_wind_reset` | gone: free the solver and create it again |
| `telperion_mesh_material_params_v2` | `telperion_mesh_material_params` |

- `telperion_wind_step` takes the direction in **degrees**. The type is the same, so your compiler does not warn: multiply radians by 57.2958.
- `TelperionCrownSummary.center` has Y up now, and `radius` is that of the round crown fitted to the leaves. Single shoots reach further.
- `uvs` start where the seed starts the bark, no longer at 0 at the foot.
- Free every family you are handed with `telperion_text_free`.

## Unreal

Build the library and the plugin together, then compile your project. A Blueprint that calls a function on the left shows an error until you replace it.

| 0.6.x | 0.7.0 |
|---|---|
| `SetParameters` | `ChangeParameters`, by path: `"/canopy/scatter"` = 40 |
| `GetCurrentParameters` | `GetFamilyJson` |
| `GetPresetParams` | `GetPresetFamily` |
| `BlendPresetParams` | `BlendFamilies`, which takes two families |
| `InitializeEmptySessionFromParams` | `InitializeEmptySessionFromJson` |

- Trees you placed by preset or by a whole JSON file need no change. A JSON file that states only some parameters is refused: use `ChangeParameters`.
- The wind blows as before.
- A material of your own that reads `UV0` of the wood: its metres no longer begin at 0 at the foot.
