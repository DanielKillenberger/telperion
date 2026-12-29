# From 0.6.x to 0.7.0

**A draft.** 0.7.0 is not released, and more may join it. Checked on 29 Dec 2026 against the published 0.6.2.

Most games change one thing: a tree kept as JSON now goes through `engine.open`. Everything new is in the [changelog](../CHANGELOG.md).

## Trees you saved

```ts
// before: const family = JSON.parse(text);
const family = engine.open(JSON.parse(text));
const tree = buildThreeTree(engine.build(family, outputs), family); // the opened family in both places
```

- **Without `open`, `build` refuses a whole family saved with 0.6.x.** Five of its names are gone, and the error speaks of the first one it meets:

  ```text
  Tree core: /material/exfoliation is now /material/barkShedding, which sheds bark that does not curl too: state its value times /material/peelCurl, and 0 where that curl is below 0.08; a saved tree opens with `open`
  ```

  For a saved tree the answer is `open`, not a change by hand. It gives four of [the five](#if-your-code-sets-parameters) their new form and drops `limbLift`. Bark keeps its look; a clear trunk is usually a little shorter.
- `open` returns the parameters alone. The `id`, `name` and `note` that `presetById` puts beside them are not in it: read those from your own file.
- A saved tree opens at a somewhat different size and fullness, mostly with between half and two and a half times its leaves. The Japanese maple just as 0.6.2 shipped it has nearly four times as many, and a young cherry of the Sargent kind can have about five times.
- `open` takes a whole tree: a family, a Studio download or a library entry. A few changed values are not a tree. Set them on `presetById(...)`, as before.
- The age must be a whole number of years, 1 at least. C and Unreal used to round it, so round the ages in your files first.
- A tree saved with 0.7.0 does not open in 0.6.x. Update every place that reads your trees, a server too.
- A tree from 0.5.0 or earlier needs [the steps to 0.6.0](migration-0.6.0.md) first.

## If your code sets parameters

Five names are gone, in JavaScript, C and Unreal. Setting one is refused by name.

| 0.6.x | 0.7.0 |
|---|---|
| `material.plateElongation`, default 0 | `material.plateStretch`, default 3.44 |
| `material.exfoliation`, default 0 | `material.barkShedding`, default 0 |
| `traits.form.crownClearFrac` and `crownClearStrength` | `traits.form.neighbourCloseness`: 0 in the open, 1 in a dense wood |
| `traits.form.limbLift` | `traits.wood.reactionStrain`, default 1840. It has another unit, so your number does not carry over |

- `plateStretch`: where `exfoliation` was above 0, keep your number. Where it was 0, write 3.44: the old name did not move the furrows there, the new one does.
- `barkShedding`: write `exfoliation` times `peelCurl`, and 0 where `peelCurl` is below 0.08. The old name showed nothing on bark that does not curl. The new one alone says how much is shed, and `peelCurl` whether it comes off as paper or in flakes. Furrowed bark that sheds in flakes shows its layers in the furrows. Below a curl of 0.08 a tree you saved loses a tint of at most 8 %, and the raised edges of its plates (`plateDome`, `plateEdgeLift`), which `exfoliation` hid, show again; from there on it keeps its look. A Studio link to a Library tree that sheds bark, and that changes `peelCurl` but not the shedding, shows the Library tree's shedding at the new curl; set `barkShedding` once and copy the link again.
- `neighbourCloseness`: `open` turns a clear trunk into frac² × (0.6 + 0.07 × strength), 1 at most, which is a good start for your own code too. A wood also makes the crown narrower and the trunk thinner.

The other parameters new in 0.7.0 can be left out when the code runs: `build` then takes their defaults, which are the values `open` gives a saved tree. **The TypeScript type `Family` asks for them all**, so an object you wrote out in full no longer compiles: it lacks `canopy.petioleShare`, `material.barkFibre`, `traits.wood.reactionStrain` and some 35 more. Start from `presetById(...)`, or from `engine.open(...)` with the whole old family, and change what you like.

One case is worth a look: a conifer you saved opens with the limbs of a broadleaf. Set its `traits.wood.limbMoeShare` to 0.28 and `traits.wood.creepRatio` to 0.7, as the shipped spruce and pine have them.

## What looks different

- **The same seed grows a different tree**, more so than after 0.6.1 and 0.6.2: limbs hang by their weight and go once they no longer earn their keep. Trees stay where you planted them. If a path or a hut fits closely round one trunk, look at it again.
- **Every species from `presetById` but the date palm was set anew**, most by photographs. At 80 years the birch is about 7 m lower, the ordinary tree 5 m lower and the Scots pine 3 m higher; beech and oak are about as tall as before. Bare trunks are mostly shorter. A tree you saved keeps its own values.
- **A Norway spruce from `presetById` is fuller, wider and lower**, and needs more memory: 11 models of a spruce forest hold half as much again with `finest: 0.07` and a third more with 0.2. A spruce you saved keeps its own values, and its needles change, as the next point says.
- **A leaf counts for what its outline covers**, so a tree you saved carries another number of leaves: from this alone a Japanese maple 80 % more, most others up to 12 % more or fewer. Needles are drawn as wide as their `width` says, where the mesh used to cut them 15 to 20 % narrower. Every leaf a tree grows is now drawn, so many conifers look much fuller, and a weeping willow too. The shipped Norway spruce and Scots pine have needles 1.5 mm wide: set a saved one's `/element/width` to 0.0015, or its fewer, wider needles look thin.
- **Each trunk has its own bark marks**, and young stems are smooth.
- **Furrowed bark breaks into plates of many heights.** Its cross cracks no longer run round the trunk at one level.
- **A Scots pine from `presetById` has new bark**: thin grey-brown flakes, cut by fissures. A pine you saved keeps the bark it had.
- **A conifer far away no longer goes dark against the sun.** Its brightness is that of the near one, with [some exceptions](../packages/three/README.md#limits-of-distant-trees): an old spruce with the sun behind you is too bright. Making the steps of a tree takes about twice as long as in 0.6.2, so look at your loading time if you use `steps`.
- **Line of sight is more accurate through small trees and shrubs.** If you compare the share in view with a number you tuned, tune it again.

## If you draw the arrays yourself

- `output.steps.mask` is `null` more often, for a birch for one. Those steps have no `uv` and need no texture. The type said so before.
- Your own bark material: without `const [turn, rise] = output.diagnostics.barkPlace ?? [0, 0]` all trees of a species keep the same marks. The metres along the wood are `aBark.x * aBark.w * 1024 + rise`, the turn round it is `aBark.y + turn`. An output you stored with 0.6.2 has no `barkPlace`, hence the `?? [0, 0]`, and no `diagnostics.timings.curveMs`.
- `output.maps.bark` holds 16 numbers, where it held 12. `bakeMaps` and `engine.bake` still take 12 you kept.
- If you make the texture of `mask` yourself and draw with `WebGPURenderer`, take `outline(mask)` from `telperion/three` instead. With the smaller copies that the renderer makes, a Japanese maple's leaf vanishes where it is seen edge-on.
- **`aAlong` in the steps of `buildThreeSteps` has another layout.** In 0.6.2 it was one float a vertex, and only steps with flowers had it. Now it is three floats a vertex there, and four normalised bytes where nothing flowers but the leaves are needles or folded, as a date palm's. `aAlong.array[vertex]` reads the wrong number: use `aAlong.getX(vertex)`. A shader that declares it as a `float` still gets the first number, how far along its petal a flower's vertex stands, and 0 on a leaf.
- Steps you stored with 0.6.2 lack `leaf` and still draw.
- Coming from 0.6.0 or 0.6.1, do not pick a step of `buildThreeSteps` by its place in the list. 0.6.2 put 3 or 4 coarser ones in front. Pick by `error`, as [the loop](../packages/three/README.md#your-own-instancing) does.
- `surface: "limbs"`, beside `steps`, builds only the wood a forest draws close by and saves up to half the memory while `ThreeForest` is made. `surface: true` works as before. A tree drawn alone needs `true`. `"limbs"` without `steps` is refused.

No function, class, type or import of the npm package was removed or renamed. Besides `Family`, three types grew: `Diagnostics` has a required `barkPlace`, `Timings` a required `curveMs`, and `surface` in `Outputs` is `boolean | "limbs"`. You notice it where you write such an object yourself, as in a test, or read `surface` as a `boolean`. Three.js stays at 0.187 or 0.188.

## If you cut trees (C, Unreal, Rust)

**A cut goes where the tree is drawn.** This changes something only for trees whose picture is moved after they grow: the date palm and other plants with one crown of fronds, Telperion, Laurelin, and a family with `supernatural.enabled` and a scale or `writheAmplitude`. In 0.6.2 a 30-year-old date palm cut at 1.5 m kept 0.13 m.

- If you corrected for that yourself, by the tree's scale or by moving the plane, take the correction out. Hand over the place you see, in the tree's own space.
- Cuts you stored need no change. For one of the trees above they now land elsewhere; every other tree is cut at the same place as before, though the tree that stands there has changed.
- A cut tree that you save and open again has, but for a few, the leaves and the cut faces it was shown with. [What still differs](../CHANGELOG.md#a-cut-tree-stays-as-you-cut-it).
- The limbs of a cut tree lift in the year after the cut, no longer at once. If you waited for that jump, grow the tree one year.
- In Rust without default features, add the feature `cuts` to call `GrowthSession::cut` or `cut_with`.
- A stump keeps the foot and roots of the tree that stood there. It used to get those of a tree as short as itself.
- In Rust, `GrowthSession::pick_wood` answers in the same space. `WoodHit` has lost `structural`: its other fields now say it.

## C

The interface version is 2: build the library and take its header together. A family is now JSON text, no longer a list of floats. [From C](native-entry.md#c) has a whole program.

| 0.6.x | 0.7.0 |
|---|---|
| `telperion_params_from_json` | `telperion_family_open` |
| `telperion_preset_params`, `telperion_preset_params_by_id` | `telperion_preset_family` |
| `telperion_params_default` | `telperion_preset_family("ordinary", …)`, not quite the same, see below |
| `telperion_params_blend` | `telperion_family_blend` |
| writing into the list of floats | `telperion_family_change`, by path |
| `telperion_param_count`, `telperion_params_validate` | gone: every call that takes a family checks it |
| `telperion_session_create(params, len, seed, …)` | `telperion_session_create(family, seed, …)`, or `telperion_session_create_preset` |
| `telperion_session_grow_to(session, age, …)` | `telperion_session_step_year(session, years, …)`, by how many years more, not to which age: from 10 to 20 is 10 |
| `telperion_wind_reset` | gone: free the solver and create it again |
| `telperion_mesh_material_params_v2` | `telperion_mesh_material_params` |

- No call hands out the old defaults. The ordinary tree differs from them in its age (40, before 100), its growth, its roots and the tint and form of its leaves: the rows of [its value file](../crates/telperion-core/presets/ordinary.values). If you built on the old ones, set these rows with `telperion_family_change` to the defaults in [the parameters](parameters.md).
- `telperion_wind_step` takes the direction in **degrees**. The type is the same, so your compiler does not warn: multiply radians by 57.2958.
- `TelperionCrownSummary.center` has Y up now, and `radius` is that of the round crown fitted to the leaves. Single shoots reach further.
- `uvs` start where the seed starts the bark, no longer at 0 at the foot.
- `telperion_mesh_exfoliation` is no longer all zero on bark that does not shed: `out[3][1]` holds the plate stretch. Bark sheds where `out[1][3]` is above 0.
- A tree saved from npm goes through `telperion_family_open` first: `telperion_session_create` refuses its `/id`.
- Free every family you are handed with `telperion_text_free`.

## Unreal

Build the library and the plugin together, then compile your project. A Blueprint that calls a function on the left shows an error until you replace it.

| 0.6.x | 0.7.0 |
|---|---|
| `SetParameters`, a whole tree | `LoadFamilyJson(Family, false)`, which keeps the component's seed and age |
| `SetParameters`, to change a few values | `ChangeParameters`, by path: in C++ `ChangeParameters({{TEXT("/canopy/scatter"), 40.0}})`. A tree must stand already |
| `GetCurrentParameters` | `GetFamilyJson` |
| `GetPresetParams` | `GetPresetFamily` |
| `BlendPresetParams` | `BlendFamilies`, which takes two families |
| `InitializeEmptySessionFromParams` | `InitializeEmptySessionFromJson` |

- Copy the plugin's `Content` folder too. It holds a new material for the wood a cut lays bare, `M_TelperionDefaultCutWood`.
- Trees you placed by preset or by a whole JSON file with a whole age need no change. A JSON file that states only some parameters is refused: use `ChangeParameters`.
- Those trees stand where they stood, but each has [another form](#what-looks-different), and nothing in the editor says so. Look at your level again where a tree stands close to something.
- The game stands still while its trees grow at the start of Play: 15 s for nine trees of seven species, 4 to 30 years old, on an RTX 3080 machine. More than half of that is the bark and leaves of each species, about 1.4 s for each, which its trees share, so fewer species help most. To grow the trees while the game runs, set **Initial Age Years** to 1, or `age` in the JSON file of a tree that comes from one, and call `StepGrowthYearAsync` with the years still missing. Then the same trees took 9 s, and all stood 5 s later, with one more halt of 2 s.
- The wind blows as before.
- `PruneAtPoint` and `ApplyAxeStrike` return before the piece exists. Take it from the new event `OnPieceFell`, which is called for each piece where one cut lets go of several. A component that does not tick calls `CommitGrowthBuild` for it.
- A piece weighs what its wood does, no longer 350 kg for a trunk and 35 for a branch. An impulse you give it moves it by its own weight.
- Twigs under 1 kg that a cut lets go of come in one actor of their own, without a body, by the event `OnTwigsFell`. The heaviest stem of a cut always comes by `OnPieceFell`, a single pruned twig too. If you clear away what fell, clear that too.
- `InitializeDetachedPiece` and `GetActiveWoodLocalBounds` are gone.
- Three C++ functions take the cut wood's material as one more argument at the end, which you can leave out: `UTelperionTreeComponent::AssignBuiltInDefaults`, `FTelperionDefaultMaterials::RegisterCookedDefaults` and, in the editor, `EnsureCookableDefaultsForOuter`. Your calls compile as before. A function pointer or a delegate you bound to one needs the new signature.
- A material of your own that reads `UV0` of the wood: its metres no longer begin at 0 at the foot.
- The bark of every species looks different, as the Studio draws it, and costs more near the camera: 1 to 3 ms for a bare tree at 0.9 m, at 2560 × 1440 on an RTX 3080. A material of your own as `BarkMaterial` stays as it is. The plugin sets none of the bark's colours, vectors or atlases on it. If it has parameters by these names, it still gets `BarkGrowthFold` and what bends the limbs, such as `LimbPoseTex`, as before.
- `M_TelperionDefaultBark` has other parameters. If your code sets `BarkReliefParams`, `BarkMicroParams`, `BarkFinishParams`, `BarkSkinParams`, `BarkLichenColor` or `BarkMossStrength` on it, take the new names from [the plugin's page](unreal-plugin.md).
