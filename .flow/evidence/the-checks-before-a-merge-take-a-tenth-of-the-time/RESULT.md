# The checks before a merge: inventory and result

## Where the time went

Eleven Tests runs of 27 Dec 2026, minutes a job; the two longest runs ended at 73 and 76. Failures are read from 144 failed runs since 20 Sep 2026.

| Job | Minutes | What takes them | The fault only it catches |
|---|---|---|---|
| `bindings`, 4 parts | 8–22 | `three-steps` about 95 % of the drawing; site build 3, `three-versions` 2.8, export 1.4, address 1.2 | Three.js draws a step of detail too dark or too thin (25 Dec); GLB export, colliders and address of the built site |
| `three-newest`, 4 parts | 7–24 | the same pictures on npm's newest three.js | a new three.js release draws the tree wrong. Never red alone: with `bindings`, or when npm answered 502 |
| `node` | 8–10 | `three.test.ts` 4.4, `gate.test.mjs` 3.4, Wasm build 2.6, tree-space walk 1.2, `opening.test.ts` 0.8 | the packages' TypeScript and the Studio's logic |
| `package` | 3–7 | the shipped build with full link-time optimisation | artifact size, 32-bit memory of the packed files |
| `render` | 4–6 | `boundary` 1.8 of 2.1 of its tests | shaders that do not parse, selection and packing on the CPU |
| `core`, 4 parts | 2.4–4.3 | growing trees | the growth law, the surface, the field |
| `core without geometry` | 2 | a second build of the crate | the crate without its geometry feature |
| `ffi` | 2–3.6 | a third build | the C++ header against the native library |
| `wasm` | 2–3 | `boundary` 0.6 | the binding |
| `fmt`, `receipts` | under 1 | | formatting |
| drawing half, here | 16 of the tests' own clock, 14 parts | | everything drawn on a card |

Who set each check, and the last time each caught a fault alone, is open until the last piece.

## First piece: what went, and why

| Deleted | Reason | What holds the fault now |
|---|---|---|
| `three-newest` in CI | never red alone but for npm | the same command before a release |
| A cherry, a second spruce, the bare oak and the far steps of `three-steps`, for a pull request | one fault class in many pictures | a spruce of nine years and a birch of eight in CI, at the bounds they had; `steps.test.ts` that no step has leaves in midwinter; the bare oak, and the six grown trees on the card, before a release |
| Digests of grown trees, families, walks, wires, refusals and leaf shapes, and the unread `tests/pins/*.json` | red for every intended change, renewed by a command, and no digest tells a wrong tree from another one | `same_seed.rs` builds every preset twice in one run; the dormant rows' own tests compare two trees; `every_family_reads_back_as_it_was_written`; `presets.generated.ts` holds the values |
| The fingerprint of the explorer's opening pictures | red for every growth change | the trees still stand and have a picture; `finds:build` before a release |
| `boundary` in two crates | tests that the compiler refuses what is private | the compiler |

**Given up on purpose.** Nobody is told by a red test when a change moves a tree, a walk between two presets, or the wording or order of a refusal without meaning to, while every test of what a tree must be stays green. A bare tree's outline, and the steps for a tree a few pixels tall, are drawn before a release and no longer for a pull request.

## The small spruce catches the old fault

Light of the step of 0.28 m against the sun, of the tree's own. The lowest it may be is 89 %, the bound this step had.

| Spruce of nine years | Light | |
|---|---|---|
| on b991dd371, the spruce drawn too dark | 84.4 % | red |
| here, with #418's fuller spruce | 95.3 % | passes |

A spruce of seven years does not show the fault. A picture of the whole tree is what costs, so only the step that shows the fault best is drawn, from two sides. `steps/tests.rs` in the core and the birch hold the shape from eight.

The first piece's run on GitHub was green in 8 min 38 s, from 35 to 78. Its longest jobs: `node` 8.1 min, `bindings three` 6.8, site 6.1.

## Second piece: what went, and why

| Deleted | Reason | What holds the fault now |
|---|---|---|
| Everything in `gate.py` but the tests that draw | GitHub runs the same proof on the same head | GitHub's Tests run |
| `core without geometry` as a job of its own, with its unit tests | a second build and run of the crate | the crate is still compiled without the feature, in a part of `core` |
| `ffi` as a job of its own | a third build of the core | the C++ program runs in `wasm` |
| `species/budget.rs`, `digests.json`, `gate-budgets.toml`, the list of tests with more memory | budgets of counts nobody read, digests renewed by a command, a file of exceptions | one limit for every test: 120 s, and 1 GiB on GitHub or 4 GiB on the card |
| `preset_values`' compile-fail cases and `trybuild` | they held the wording of a failed build, file and line | the same rows read back at run time, by `preset_values.rs`, name the row and its line |
| Wind strokes of a spruce and a beech; two families of the share test; the far-steps test's spruce of 12 and 60 years, oak and pine; the second old spruce | the same law asked of another tree | the bare branch, the families left, spruce of 30, birch, willow and maple, one old spruce |
| `three-versions`' oak under an environment, with and without the crown's light, and its cherry under a sky | the same shaders in another picture | the oak under a sky, with and without that light, and the cherry under an environment, WebGL beside WebGPU |

**Merged.** One job builds the three Wasm modules in one cargo run and keeps them under the hash of their crates; `node`, `three` and `bindings` load them. One job writes all receipts. `node` runs in two halves. The carving's 300 ms are of the processor's time, no longer the clock's, which read 359 ms at load 40.

**Given up on purpose.** The core is compiled without the geometry feature; its unit tests are neither built nor run without it. A merged Wasm build lends one crate's features to another, so the two crates that could hide a missing feature are also checked alone. The tests load Wasm built without the fat link; `package` links and measures what ships, on master and for every pull request that changes it.

Here, the core's tests sum to 875 s of their own clock against 1,402; no test passes 497 MiB.

## Before a release

`npm run release:check` is the one command. It draws everything afresh, runs the newest three.js, the bare tree's and six grown trees' steps, the tint against Dawn, and refuses opening pictures older than the engine.

## Third piece, proposed: the drawing half

Seconds of the tests' own clock, two tests side by side, without `boundary`, which is deleted: master's run of 27 Dec 2026 and #455's, on a busier machine. Nothing here is built yet.

| Where it goes | master | #455 |
|---|---|---|
| `forest::far_cover`, 16 tests and 28: does a far tree cover what the tree covers | 325 | 971 |
| everything else, about 650 tests | 627 | 1,357 |

Of everything else, the most are `bark_moss`, 27 to 29, 40 forests for 40 pictures of a bole, and three tests of the CPU that GitHub runs too, 39 together: `no_cut_crosses_a_grown_trunks_last_span`, `a_conifer_shoot_keeps_its_cover_at_every_step_and_between_them` and `slope_root_retraction_keeps_every_root_within_3cm_of_valley_terrain`. The rest is many short ones, so it is the running side by side that shortens it.

**One rule for tests of chance.** #455's six reds were mostly one tree against a bar as narrow as the trees' own spread. A test asks one of two things: whether a tree equals itself drawn another way, where no chance comes in, or what the mean of many trees is. It never asks whether one tree of a kind lies within a kind's bar. A test of a shader draws a made bole, whose shape no growth law moves.

| What | Tests | Why |
|---|---|---|
| **Go** | `far_cover`'s second way, "near" beside "far" | the pine of #455 reads the same to every digit both ways, at every distance, factor and sun; to be shown for each species in one run before it goes |
| | cover under the second sun | read in black, which has no sun: 1.012, 1.028, 1.013 twice. The second sun asks for light and colour alone |
| | the two Sargent cherries that count a known limit "so that it grows no worse" | `a_far_cherry_in_blossom_shows_its_twigs` holds the same tree to what it truly is, under both suns |
| | the three tests of the CPU, from this half only | GitHub runs them on the same head |
| **Joined** | the pine's eight trees with the other species: one survey, each kind's trees grown once and asked in one go | the mean of all is what a fault of the groups moves; a kind that strays alone shows beside it |
| | `bark_moss`: eight boles in one picture for each value | 5 forests for 40 |
| | the families drawn one by one in `conformance`, `shadow`, `forest_catalogue` | each grows every preset again |
| **Fewer, better questions** | a tree whose detail glides in (birch, spruce, cherry; 5 to 17 steps) | begins as the far tree and ends as the near one, picture for picture, and is between the two half way. It needs one tree and no bar for its kind |
| | a cherry that waits for its near place, eight trees | it equals the same tree without a place |
| | `bark_displacement`, `volumetric_sky`'s leafless oak | a made bole for a grown oak of one seed |

**Then faster, with the same readings.** A picture is seven frames of 1920 by 1080, each read back, for one that is looked at, and a tree at 100 m fills a fiftieth of it. The first six need no reading back, and a window round the tree has the same pixels. Then four tests side by side for two, as far as the card's memory allows.

**How it is judged.** The faults that `far_cover` was written for are put back one at a time, and #455's too. What the old tests catch and the new ones miss is not deleted.
