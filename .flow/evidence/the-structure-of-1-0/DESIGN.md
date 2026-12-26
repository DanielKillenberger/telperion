# The structure of Telperion at 1.0

26 Dec 2026. A recommendation; nothing here is approved until the owner says so. The facts are in `SURVEY.md` (S1 to S13 below are its sections).

## Part A. The page a newcomer reads

**A tree is a family, a seed and an age.** A family is a set of named numbers that describes a kind of tree. The seed picks one individual of it. The age is in whole years. The same three on the same version give the same tree, wherever you ask.

**One core grows it. Everything else asks the core.**

```
                      core            grows the tree, holds the parameters,
                     /    \           opens saved trees, blends species, wind
             materials     \
                 |          \
     +-----------+-----------+------------+
     |           |           |            |
  npm package    C      our renderer   GLB export
     |           |           |            |
 three.js,    Unreal      Studio, landscape, gifts
 your code
```

Arrows go one way: a part knows what stands above it, never what stands beside or below it.

| I want to ... | Import from |
|---|---|
| grow a tree, pick or blend a species, open a saved tree, move a tree in the wind | `telperion` |
| list the species without loading the engine | `telperion/presets` |
| draw one tree in three.js | `telperion/three` |
| draw many trees in three.js | `telperion/forest` |
| instance the trees myself in three.js | `telperion` with `steps`, then `buildThreeSteps` from `telperion/three` |
| draw thousands of different trees on WebGPU | `telperion/webgpu` (when that work lands; not part of this goal) |
| ask whether a tree hides something | `telperion/sight` |
| ask what is wood, leaf or air in a place | `telperion/field` |
| use Unreal | the plugin: `TelperionTreeActor` |
| use another engine | `telperion.h` |

Everything else in the repository is ours and may change on any day: the Rust crates, `packages/render`, the site, the MCP server's inside.

**What we promise from 1.0:** the names in this table, the C header, the plugin's Blueprint names, and that a saved tree keeps opening. **What may still change:** the exact shape a seed grows into.

## Part B. One contract for each idea

| Idea | The one description | TypeScript | C | Unreal | Exceptions, and why |
|---|---|---|---|---|---|
| **Family** | named rows, in one JSON object, with `format` | `Family` | an opaque `TelperionFamily*`, made from a preset or from JSON; rows read and set by path | a preset name or JSON; rows by path | none |
| **Seed** | whole number, 0 to 4,294,967,295 | `build(family, { seed })`, else the family's own | argument | property | Blueprint has no unsigned whole number, so Unreal takes a signed one |
| **Age** | whole years | `build(family, { age })`, else the family's own | argument; a session then grows year by year | property | only a session has years in between |
| **Wood, leaves, flowers** | `wood`, `foliage`, `flowers` | the same three in the output, in steps and in three.js | the same three | the same three | none |
| **Steps** | each says the largest error it makes, in metres; you pick by that number, never by its place in the list | `error` | `error_m` | `error_m` | C keeps fine to coarse. Turning the list round would only move the plugin's bugs |
| **Place** | position, turn and one even scale | a 4×4 matrix, for the forest and for sight | none: C trees stand at the origin | the actor's transform | |
| **Wind** | strength and gust 0 to 1; direction in degrees, 0 is +X, 90 is +Z, in the world | the three.js tree turns it into its own frame; the plain solver takes the tree's frame and says so | degrees, in the tree's frame, said so | world degrees, turned by the plugin | Unreal's strength slider goes to 2 today; see B5 |
| **Walls and cuts** | box, sphere, cylinder; plane or box | not offered in npm 1.0 | as now | as now | when npm gets them they take the shapes of `packages/render/environment.ts` |
| **Units and axes** | metres, Y up | yes | yes, the crown summary too | centimetres, Z up, changed over in one file (`TelperionCoords.h`) | an Unreal user expects Unreal's units |
| **Errors** | a code, the row or argument at fault, and a sentence. Codes: `invalid`, `memory`, `gone`, `internal` | `TelperionError` with `code` and `path` | status, and `telperion_last_error` for the sentence | false, and the log | C keeps its separate code for a null pointer |
| **Version** | one number for package, crates, plugin | `package.json` | `telperion_version()` | `.uplugin` | the family's `format` is its own number, because most releases do not change it |

## Part C. The changes

Size is the work: small, medium, large. "Breaks" means somebody has to change their code or a file.

### Before 1.0

**C1. A saved tree opens everywhere, and says which format it is.** *Medium.*
The knowledge in `library/hydrate.ts` moves into the core's parameter table: a row added later states the value that leaves an older tree alone; a removed row says whether it is dropped, translated or refused. `params::parse` applies it, so npm, C, Unreal, `tune` and the site read alike. A family gets `format: 1`. No number means "before 1.0" and keeps today's tolerance for left-out rows. From format 1 on, a missing row is refused by name unless the table knows it is younger than the file. A higher number is refused with "saved by a newer Telperion". npm gets `engine.open(saved)`, which takes a bare family or an exported file, as C does today, and returns a complete current `Family` to edit.
- *Buys:* old trees open in games; one reader instead of two; the 40-line converter in #365 goes; `hydrate.ts` and two copies of the refusal texts go.
- *Costs:* some bytes in the npm Wasm, to be measured. Studio's callers become asynchronous. The one use on the server (`library/gifts.ts:77`) hands the stored text on and lets the page open it.
- *Risk:* an old tree looks different. Held by comparing both readers over every stored family before `hydrate.ts` is deleted.
- *Breaks:* nothing that works today. An old partial JSON without flowering rows changes from no flowers to the flowers it was saved with.
- *After:* the open spec that settles `/canopy/size`, so format 1 does not start with a row that is about to go.

**C2. Seed and age as arguments.** *Small. Breaks nothing.*
`engine.build(family, { seed: 7, age: 30, ... })`. The rows inside the family stay and are the default. It ends the need to copy a preset only to change its seed.

**C3. One set of names in npm.** *Small. BREAKING, owner decides.*
`surface` becomes `wood`, `organ` becomes `flowers`, asked for and returned. `initializeTreeCore`, `coin`, `side`, `centre` leave the public entries. `voxelize` is offered by `telperion/field`; `telperion/field/voxelize` goes. `compileField` becomes `TreeEngine.compile`. The six missing types are exported.
- *Migration:* the last version before 1.0 has both names, the old ones marked deprecated; both point at the same arrays, so nothing is copied twice. 1.0 has the new ones.

**C4. One kind of error.** *Small.*
`TelperionError extends Error`, with `code` and `path`. The core names an unknown row in its own refusal, which lets the C copy of that search go (`crates/telperion-ffi/src/params.rs`, `unknown_path`).
- *Breaks:* only code that checks for `RangeError` or `TypeError`, or compares sentences.

**C5. One way to say where a tree stands.** *Small. Breaks nothing.*
`new PlacedSight(sight, matrix)` takes the same `Matrix4` as `forest.plant`. It needs only its 16 numbers, so sight still does not need three.js. The older form stays. The list of trees that the WebGPU entry wants (R9 of its spec) is then this matrix with species, seed and age.

**C6. Blending in npm.** *Small. Breaks nothing.*
`engine.blend([{ family, weight }, ...])`, the core's rule. The Studio needs the same call for `the-studio-blends-trees-by-the-core-s-rule`; it should be built there and made public here.

**C7. Named parameters in C and Unreal.** *Large. BREAKING, owner decides.*
The array of 462 numbers goes. `TelperionFamily*` replaces it: from a preset, from JSON, to JSON, read a row, set a row, blend, free. Blueprint's `SetParameters(array)` and `GetCurrentParameters` become `SetParameter(path, value)`, `GetParameter(path)`, and JSON in and out. Uncalled functions go. The `_v2` in a name goes. Wind is in degrees, the crown summary Y up. The plugin refuses a library of another version instead of logging it.
- *Buys:* rows may come and go without touching the interface, which is what the last two weeks show will happen. The 32-bit rounding goes, so Unreal and npm grow from the same numbers.
- *Risk:* the largest edit here, in the plugin's largest files. Trees in Unreal change in their last bytes.
- *Who is hit:* the plugin zip has not been published, so today is the cheapest day. Direct users of the header are unknown.
- *Cheaper way, not recommended:* keep the array and raise the interface version with every row change. That is honest, and every release breaks every C user.

**C8. Wind blows one way through a scene.** *Small. A fault, not a design choice.*
The plugin turns the world's wind by the actor's yaw; the three.js tree turns it by its own place in the scene. First a test with two trees turned apart, red on today's code; if it is green, this item goes.

**C9. One version number.** *Small. Breaks nothing.*
Package, crates and `.uplugin` carry the same number and a check compares them. `CORE_VERSION` then says something. The Unreal zip can be built.

**C10. The front page.** *Medium. Breaks nothing.*
The table of Part A opens the README. Each row has one complete example, kept as a file, compiled against the packed package, and copied into the README by a check. The guides for three.js users move from `packages/three/README.md` to `docs/`; the old file stays as a pointer because published READMEs link to it. Parameter details leave the README for `docs/`. `docs/native-entry.md` becomes the short page for C, `docs/pipeline.md` is corrected.

**C11. Weight nobody carries.** *Small.*
Delete `experiments/fn9-iterations` (367 files, about 100 MB), those of the 16 unnamed examples their area's owner does not claim, and the unused half of `packages/render/contact.ts`. Core's `noise` and `ranges` become private.

### After 1.0, or whenever the files are free

**C12. The site's shared code gets one home.** *Medium. Internal.*
What two of Studio, gifts, landscape, library and the MCP worker both use moves into `library/`: the MCP messages and rules, the camera type, face and gift API, the link helper. Then no app imports another. The five row appliers become one. The gift page uses `packages/render`'s stage.

**C13. One folder for the npm package.** *Small, many renames. Internal.*
`packages/three` moves to `src/three`. `packages/render` stays: it is a different, private thing.

**C14. The 14 unused functions of the page module.** *Small. Internal.*
They sit in `crates/telperion-render`, where others are working now. Whoever builds `telperion/webgpu` needs some of them (picking, felling), so the cut waits for that entry's shape.

## Part D. How each seam is held

| Seam | Held by |
|---|---|
| pipeline stages | private Rust modules, as today |
| crates know only what is above them | Cargo, as today |
| TypeScript folders know only what is above them | one test with a table of allowed imports. Today's crossings are listed in it, and the list may only shrink |
| what npm promises | the exported names and types of the built package in one committed file; a test compares |
| what C promises | the header compiled together with size and offset checks for every struct against Rust |
| the import table | each example compiled against the packed package |
| saved trees | a folder of real old families, one per format, which every release must open with the same height and counts of leaves and flowers it had when it was added, or with a stated reason |
| a row added or removed later | the table does not compile without the row's older value |
| one version | a check in CI |

No new layer, framework or plugin system appears. New: one error class, `engine.open`, `engine.blend`, one C handle. Gone: `hydrate.ts`, a second blend, the positional array, two npm paths, about ten public names.

## Part E. What stays doubled, and why

- **Three Wasm files** (npm, page renderer, export). A game must not load our renderer to grow a tree.
- **Bark and leaf patterns on CPU and card, and generated copies for three.js and Unreal.** One source writes them and tests compare them. The CPU one bakes without a card.
- **Choosing a step in three places.** Each runs where its renderer needs it: JavaScript, the card, Unreal's own threads. The rule, one number in metres, is shared.
- **`telperion/presets` beside `telperion`.** It lets a menu list species without the engine, and costs nothing.
- **`telperion/three` and `telperion/forest` as two entries.** Merging would break every user and buy a shorter table.
- **Seed and age inside the family as well as beside it.** Every saved tree has them there.
- **Eight crates.** Their arrows are clean. Merging export with studio-export would save a manifest and pull browser code into a native tool.
- **C++ helpers of the plugin** (capsules, saw plane). They need Unreal's types.
- **Core's public modules for our own crates.** The crates are not published. We say so instead of polishing them.

## Part F. The way

Eight steps. Each can be merged alone. "Waits for" keeps it off files others hold now.

| # | Step | Changes | Touches | Proof | Waits for |
|---|---|---|---|---|---|
| 1 | Fences up, dead weight out | C11, C9, the folder test | `experiments/`, examples, a new test, `Cargo.toml` files, `.uplugin`, stale docs | the folder test fails on a new crossing; version check | render's examples: ask the forest work first |
| 2 | A saved tree opens everywhere | C1 | core `catalogue`, `params`; `crates/telperion-wasm`; `src/browser`; `library`; Studio's callers | both readers agree on every stored family, then one is deleted; four old trees open in npm and C | `/canopy/size` settled |
| 3 | npm speaks one language, old names still work | C2 to C6, C8 for three.js | `src/`, `packages/three`, `crates/telperion-wasm` | consumer compiled with old and with new names; two turned trees bend one way | the Studio's blend |
| 4 | C and Unreal by name | C7, C8 for Unreal | `crates/telperion-ffi`, `plugins/unreal` | header checked against Rust; one packaged Unreal run; a preset grown in C has npm's bytes | step 2 |
| 5 | The front page | C10 | README, `docs/`, `packages/three/README.md`, `scripts/test-tarball.mjs` | every example compiles from the packed package | steps 3 and 4, and #365 |
| 6 | The promise | old names out, surface files committed | `src/`, `packages/three`, Studio's uses of old names | the comparison tests | a published version with step 3; part of the 1.0 release |
| 7 | The site's shared code | C12 | `library`, `apps`, `workers/mcp` | the allowed list of crossings is empty | Studio blending and the open Studio specs. May come after 1.0 |
| 8 | Folder tidy | C13, C14 | `packages/three`, page module | the packed package is the same, file for file | the WebGPU entry. May come after 1.0 |

Steps 1 and 2 can run beside each other. The shortest honest way to 1.0 is 1 to 6. If time is short, 2 and 4 are the ones that cannot be repaired later without a 2.0.

Bark work in `telperion-materials` is not touched by any step. Spruce presets are touched by step 2 only in that presets get a format number, which is one generated line. CI and gate scripts: steps 1 and 5 each add one test to an existing suite, no new job.

## Part G. Decisions for the owner

1. **Remove the numbered list in C and Unreal (C7)?** Recommended: yes, before the first plugin zip.
2. **Rename `surface` to `wood` and `organ` to `flowers` (C3)?** Recommended: yes, with one version that knows both.
3. **Promise that every tree saved since the library opened keeps opening through all of 1.x (C1)?** Recommended: yes. It opens and keeps its character; its exact twigs may differ.
4. **Is Rust a public door at 1.0?** Recommended: no. It can be used, without a promise.
5. **Delete the 100 MB of old pictures from the current tree (C11)?** Recommended: yes. They stay in the history.
6. **Call the new renderer's entry `telperion/webgpu`, not `telperion/native`?** Recommended: yes. "Native" already means Rust and C here.

## Part H. Weaknesses of this design

- C1 puts old-format knowledge into every game's download. The size is not measured; if it is much, the table of older values can be left out of builds that ask for it, which would be a second kind of build.
- C7's cost is judged from reading the plugin. Nobody has tried the handle.
- C3 breaks users for tidiness, not for a fault. It is the easiest to decline.
- C8 rests on reading.
- The handle and `engine.blend` are new public surface that we then have to keep.
