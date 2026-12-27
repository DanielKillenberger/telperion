# The structure of Telperion at 1.0

26 Dec 2026, second version, after a design review by a second model. The owner approved all six decisions of Part G on 27 Dec 2026; the words they chose are in the spec, `the-structure-of-1-0`. The text below is the recommendation as it was made. The facts are in `SURVEY.md`.

In short: keep the shape we have, repair the two contracts that are broken (saved trees, and the numbered list in C and Unreal), add the few things npm lacks, and write the map down. npm users have to change nothing.

## Part A. The page a newcomer reads

**A tree is a family, a seed and an age.** A family is a set of named numbers that describes a kind of tree. The seed picks one individual of it. The age is in whole years.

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
| ask whether a tree hides something | `telperion/sight` |
| ask what is wood, leaf or air in a place | `telperion/field`, and `telperion/field/voxelize` for cubes |
| use Unreal | the plugin: `TelperionTreeActor` |
| use another engine | `telperion.h` |

When our own renderer can be used inside a three.js game, its entry joins the table as `telperion/webgpu`. That is its own spec.

Everything else in the repository is ours and may change on any day: the Rust crates, `packages/render`, the site, the inside of the MCP server.

**What we promise from 1.0:** the names, units and layouts behind this table, the C header, the plugin's Blueprint names, and that a saved tree keeps opening. **What may still change:** the exact shape a seed grows into.

## Part B. One contract for each idea

| Idea | The one description | Exceptions, and why |
|---|---|---|
| **Family** | named rows in one JSON object. Rows you leave out are the neutral preset's | none, once the numbered list is gone |
| **Saved tree** | a JSON document with `schema_revision`, `family`, `seed`, `age`; names and sources beside them if you like. It is *opened*, which brings an old one up to date. The Studio's download has this form today | a bare family is opened too, as one from before the numbering |
| **A link, or a tree kept in the browser** | a species and what differs from it. It follows the species when we improve it | not a saved tree, and we say so |
| **Seed** | whole number, 0 to 4,294,967,295. Given beside the family it wins; else the family's own counts | Blueprint has no unsigned whole number: Unreal takes a signed one, and a negative one means "the file's" |
| **Age** | whole years, from 1. Same rule. A fraction is refused, never rounded | a growing session has years in between |
| **Wood, leaves, flowers and fruit** | `surface` (steps and C say `wood`), `foliage`, `organ` | two words for wood. See Part E |
| **Steps** | each says the largest error it makes, in metres. Pick by that number, never by its place in the list | npm lists coarse to fine, C fine to coarse. Turning one round would change working code for no gain |
| **Place** | three.js: `Matrix4` in the forest; position, turn and scale in sight. Unreal: the actor | one shape comes with `telperion/webgpu`, whose spec needs one list of trees for both renderers |
| **Wind** | direction in degrees, 0 is +X, 90 is +Z. A scene's wind is the world's; the plain solver takes the tree's own frame, and its page says so. Strength and gust 0 to 1 | C and Unreal accept more than 1; it blows harder than we tune for |
| **Walls and cuts** | box, sphere, cylinder; plane or box. In C, Unreal and the Studio | not in npm at 1.0. If they come, they take the shapes of `packages/render/environment.ts` |
| **Units and axes** | metres, Y up, the crown summary in C too | Unreal: centimetres, Z up, changed over in one file (`TelperionCoords.h`) |
| **Errors** | a code, a sentence, and the row or argument at fault where the core knows it | C has more codes, for null pointers and array sizes. Blueprint gives false and a log line |
| **Versions** | package and plugin carry one number. The C interface has its own, raised when a function or struct changes. A saved tree has `schema_revision` | the crates keep 0.1.0: they are not published, and their number takes part in the library's publishing check |

## Part C. The changes

### Before 1.0

**C1. Opening a saved tree is one operation, in the core.** *Medium. Breaks nothing.*
Today "read these parameters" and "open this old tree" are the same call in the core, though a missing row means two different things. They become two. Reading parameters stays as it is. Opening is new: it takes a saved tree, applies a short ordered list of translations, and returns a complete current family. The list is what `library/hydrate.ts` knows today, moved. npm gets `engine.open(saved)`, C the same.
- `schema_revision` goes to 2 with 1.0. A lower number, or none, is "before 1.0", and its translations look at the rows themselves, as they do now. A higher one is refused as "saved by a newer Telperion".
- *Not in it:* `tune` keeps its own strict reading, because it resumes its own work. A link keeps following its species.
- *Links:* one removed row must no longer throw away all other changes; only that row is dropped or translated, and named.
- *Gifts:* the server opens a gift's stored family before it applies the holder's change, so it needs the same operation there. Either the site's function loads the core's Wasm, or `hydrate.ts` stays for that one place until it can. The builder finds out which before anything is deleted.
- *Order:* `hydrate.ts` goes only when all its readers have moved: Studio, landscape, gifts and four scripts.
- *Buys:* old trees open in games and in Unreal. The 40-line converter in #365 is not needed. The refusal texts are written once.
- *Costs:* some bytes in the npm Wasm, not measured yet.
- *Waits for:* `the-size-row-acts-on-every-grown-tree-or-goes-away`, so its translation is in the first list.

**C2. No tree is a numbered list.** *Medium. BREAKING for C and Blueprint; owner decides.*
C already turns JSON into a family, flattens it to an array, and builds the family again from the array. The middle step goes: a session starts from JSON or a preset's name. A second function takes a family and a batch of changed rows and returns the new family; blending returns a family too. All as JSON text. No handle, nothing to free but text.
- In Blueprint the four functions with number arrays (`SetParameters`, `GetCurrentParameters`, `GetPresetParams`, `BlendPresetParams`) become: get and set the family as JSON, and change several rows *in one call*. One call is one rebuild; a setter for each row would grow the tree again each time and lose its cuts.
- Old arrays cannot be translated: nothing in them says which list they are. The functions are gone rather than guessing.
- In the same break: wind in degrees, crown summary Y up, a fraction or 0 as age refused, `_v2` and the functions nobody calls gone, the interface version raised once. The plugin refuses to run on a library of another version.
- *Buys:* rows may come and go. This has already gone wrong once in silence (`SURVEY.md`, section 6). The rounding to 32 bits goes, so C grows from the same numbers as npm.
- *Risk:* it touches the plugin while its year building is being reworked for the film. That work goes first or both share one builder.
- *Why now:* the plugin zip is not published yet.

**C3. What npm lacks.** *Small. Breaks nothing.*
- `build(family, { seed, age, ... })`: seed and age beside the family.
- `engine.blend([{ family, weight }, ...])`: the core's rule. Built with `the-studio-blends-trees-by-the-core-s-rule`, made public here.
- A refusal by the core carries its `code`, and its `path` where the core knows it. "Unknown family parameter" says which.
- `TreeEngine.compile`, to share one compiled core between workers. `compileField` stays and calls it.
- The types `MapInputs` and `Stalks` are exported.
- `initializeTreeCore` is marked as not for use. It stays until a 2.0.

**C4. One wind for a whole scene.** *Small. A fault.*
The plugin turns the world's wind into each tree's frame, and so does the three.js tree. First a test with two trees turned apart *and* a known compass direction: two trees can agree and both be a quarter turn wrong. If the test is green on today's code, this item goes. *For Unreal it was green on 27 Dec 2026, so nothing changes there; three.js is still to be tested.*

**C5. The map.** *Medium. Breaks nothing.*
The table of Part A opens the README. Each npm row has one whole example. The check that already compiles a small program against the packed package compiles these examples instead. Units and layouts of every output get one page. The three.js guide moves from `packages/three/README.md` to `docs/`, with a pointer left behind, because published pages link there. `docs/native-entry.md` becomes the page for C, `docs/pipeline.md` is corrected. For Unreal the proof is an empty project, as `telperion-1-0` R1 asks.
The table alone can go in at once; it needs none of the other changes.

**C6. Weight nobody carries.** *Small.*
Delete `experiments/fn9-iterations` (367 files, about 100 MB) after mending the one link to it. Of the 16 example programs nobody names, delete those their area's owner does not claim; `forest_flythrough` stays, an open spec uses it. One check compares the plugin's version with the package's, because today the zip script would stop.

### After 1.0

**C7. The site's shared code gets one home.** *Medium. Internal.*
What two of Studio, gifts, landscape, library and the MCP worker need moves into `library/`: the MCP messages and rules, the camera views, the face and gift calls, the link helper. The two equal readers of links (`router.ts:204`, `trees.ts:43`) become one. When no folder reaches across any more, one short test keeps it so. Not before: a list of permitted exceptions would be one more thing to tend.

**C8. One folder for the npm package.** *Small, many renames. Internal.*
`packages/three` moves to `src/three`. Functions of the page module that nothing calls go once the `telperion/webgpu` entry has taken what it needs.

## Part D. How each seam is held

| Seam | Held by |
|---|---|
| pipeline stages, crates | private modules and Cargo, as today |
| saved trees | the test families we have, one more for each later change. Opening them gives an expected family, row by row. The tree then grown is compared with the same current family on the *same* version, not with old counts, because the generator may improve |
| a row added or removed | one test compares today's rows with those of the last release: each difference needs a translation or a line that says none is needed |
| C layouts | size and offset of every struct in the header, checked against Rust |
| the import table | the examples compile against the packed package, in the check that exists |
| npm's names | the exported names of the built package in one file, compared in the package check that exists. Units and layouts are held by the page and the binding tests, not by this |
| the site's folders | the test of C7, when it is true |

No new layer, framework or plugin system. New: opening, blending, one batch change. Gone: the numbered list, `hydrate.ts` with its copies of the refusal texts, the Studio's own blend.

## Part E. What stays doubled or odd, and why

- **`surface` and `wood`.** Renaming would break every npm user for one word. Doing it gently means both words on every output for a while, and code that swaps one and not the other then draws the wrong wood; our own forest does exactly that (`packages/three/forest.ts:169`). The page says they are the same.
- **`organ`.** It holds flowers and fruit, so `flowers` would be wrong.
- **Three Wasm files.** A game must not load our renderer to grow a tree.
- **Bark and leaf patterns on CPU and card, generated copies for three.js and Unreal.** One source writes them, tests compare them.
- **Choosing a step in three places.** Each runs where its renderer needs it. The number they compare is the same.
- **`telperion/presets` beside `telperion`; `three` and `forest` as two entries.** They cost nothing, and merging breaks users.
- **Three appliers of changed rows** (Fit, gifts, Looks). A gift may change less than the Studio.
- **Eight crates.** Their arrows are clean.
- **The plugin's own C++ helpers.** They need Unreal's types.

## Part F. The way

Seven steps; each can be merged alone.

| # | Step | Touches | Proof | Waits for |
|---|---|---|---|---|
| 1 | The map goes up (table, stale pages) and dead weight goes out: C6, first half of C5 | README, `docs/`, `experiments/`, examples, one check | links hold; version check | nothing. #365 changes the README too: agree on the order |
| 2 | A saved tree opens everywhere: C1 | core `params` and `catalogue`, `crates/telperion-wasm`, `src/browser`, `library`, Studio, landscape, gifts, four scripts | the core's result equals `hydrate.ts` for every stored tree at hand, the older library candidates too; an old gift is changed, saved and opened again; old links and blend links open; Studio and landscape looked at live | the `/canopy/size` decision |
| 3 | C and Unreal by name: C2, C4 for Unreal | `crates/telperion-ffi`, `plugins/unreal`, `scripts/ue_visual_qa` | the same family reaches the grower from C and from npm, number for number; wood, leaf and flower counts and decoded places agree; a packaged Unreal run grows, cuts and moves | 2, and the film's year building |
| 4 | What npm lacks: C3, C4 for three.js | `src/`, `packages/three`, `crates/telperion-wasm` | a program written for 0.6.2 compiles and runs unchanged; the wind test | 2, and the Studio's blend |
| 5 | The promise written down: rest of C5, names file | README, `docs/`, `scripts/test-tarball.mjs`, `scripts/test-dist.mjs` | every example compiles; empty projects in three.js and Unreal | 3 and 4. Part of the 1.0 release |
| 6 | The site's shared code: C7 | `library`, `apps`, `workers/mcp` | the folder test, without exceptions | Studio blending and the open Studio specs. After 1.0 |
| 7 | Folders: C8 | `packages/three`, page module | the packed package is the same, file for file | the WebGPU entry. After 1.0 |

3 and 4 can run beside each other. If time is short, 2 and 3 are the ones that would need a 2.0 later or leave people with trees that do not open.

**Running work.** Forest lighting: untouched, apart from asking who claims render's examples. Bark in `telperion-materials`: untouched. Spruce presets: their values are untouched. Studio blending: step 4 waits for it and step 6 follows it; step 2 changes how the Studio opens trees (`trees.ts`, `library-space.ts`, `planted-tree.ts`), not `tree-space.ts`. CI and gate scripts: no new job; steps 1 and 5 add to checks that exist.

## Part G. Decisions for the owner

1. **Remove the numbered list from C and Unreal (C2)?** Recommended: yes, before the first plugin zip.
2. **Promise that every tree saved since the library opened keeps opening through all of 1.x (C1)?** Recommended: yes. It keeps its character; its exact twigs may differ.
3. **Leave npm's words `surface` and `organ` as they are?** Recommended: yes. Then no npm user has to change anything for 1.0.
4. **Is Rust a public door at 1.0?** Recommended: no. It can be used, without a promise.
5. **Delete the 100 MB of old pictures from the current tree?** Recommended: yes. They stay in the history.
6. **Call the new renderer's entry `telperion/webgpu`, not `telperion/native`?** Recommended: yes. "Native" already means Rust and C here.

## Part H. Weaknesses of this design

- The bytes C1 adds to every game's download are not measured, and whether the site's function can load the core is unknown.
- C2 was planned from reading the plugin. JSON text through C means reading it again at each start; against growing a tree that should be nothing, but nobody has timed it.
- C4 rests on reading. No tree was seen bending the wrong way.
- Two words for wood remain, and two ways to say a place until the WebGPU entry comes. A newcomer still takes a matrix apart to use sight with a forest.
- The site's circles stay until after 1.0.
- `engine.open` and `engine.blend` are public surface we then have to keep.
- The dates of the running work were not checked; step 3 may have to wait for the film.

## Part I. The review, and what was taken

One round, 26 Dec 2026, on the first version (`df27db62e`), by gpt-6.3-astra, asked for false claims, over-building and gaps. 20 points. The main ones were checked in the code before they were taken.

Taken:
- Opening a saved tree is separated from reading parameters (points 2, 3). The first version gave both to one reader and would have broken a tested meaning.
- The server needs the operation too (1); four scripts were missing (15).
- `schema_revision` at the document instead of a new `format` row in every family (4). A short list of translations instead of an older value on every row, and no frozen leaf counts (5).
- Links, kept trees and Looks are named (6).
- The C list changed 28 times, and once kept its length with another meaning (7). The first version said twelve, from samples.
- No opaque handle in C: JSON straight into the session (8); one rebuild for a batch (9).
- C and npm are compared by content, not by bytes: their layouts differ (10).
- Seed and age have one rule at their edges (11). The wind test names a compass direction (12).
- The rename of `surface` and `organ` is dropped (13): `organ` holds fruit too, and both names at once are a trap.
- `centre`, `growField` and the field entry stay (14). `packages/render/contact.ts` is in use, `forest_flythrough` is wanted (16).
- One matrix for sight waits for the renderer's spec, and the error class shrinks to a code and a path (18). Less testing of what is tested already (19). The intermediate npm release is gone with the rename (20). The crates' version number stays.

Taken in part:
- The folder test (17). The reviewer would leave it out. It stays, only after the folders are clean and without exceptions, because the owner asked for seams that hold.
- The names file (19). It cannot show units, true; it stops a name from vanishing by accident, which nothing else does.
