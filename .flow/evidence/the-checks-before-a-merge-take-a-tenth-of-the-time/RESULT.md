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

`npm run release:check` is the one command. It draws everything afresh, runs the newest three.js, the bare tree's and seven grown trees' steps, the tint against Dawn, and refuses opening pictures older than the engine.

## Third piece: the drawing half, and GitHub's four longest jobs

27 Dec 2026. Every key new, piece two's run took 7 min 0 s: three's spruce ended at 410 s, node 1/2 at 396, three's others at 354, render at 319. R5 asks for 4 minutes; what this piece makes of it is not measured on GitHub yet.

**far_cover, 904 seconds of its own clock to 212** (#455's run at 05c302dc8, against 4f78fe89c, shaders cached, two side by side; 168 processor seconds). A picture was seven frames of a whole screen, each read back, for one that is looked at.

| Old fault, put back into 4f78fe89c | Reading | |
|---|---|---|
| no gathered twigs | maple 0.933 and 0.925 of the full tree at 100 and 120 m; a single pine 0.940 and 0.850 truly; Yoshino 0.926; Sargent 0.11 off | red |
| lone twigs drawn twice | 0 of 8 bare birches keep the bar, worst 2.1 of it | red |
| crowns that give way in size | 0.871 of the lesser end, half way in | red |
| both crowns at once | the glide test by its page weights alone, not by its pictures; the standing birch and spruce by theirs, 0.90 and 0.95 | red |
| a waiting cherry hides its flowers | 0.665 | red |
| petals 8 % too large | season 2.72 against 1.44 | red |
| a near tree that opens to 80 % only | green, and in the old glide tests too: the full tree opens no further | **held by nothing here** |
| leaves 5 % too large, near and far | green: the full tree has them too; not asked of the old tests | **held by nothing here** |
| a thinned crown not counted as thinned, so drawn in finer groups | green: a finer crown is as full | no fault of the picture |

Largest difference of a reading, old against new, over five species: cover 0.011, light 0.04.

**Found on the way.**

- The driver keeps its compiled shaders by the program's file name. A test program it has not seen compiles them anew, 21 to 32 s for a forest, 0.4 s after; one name for all (`__GL_SHADER_DISK_CACHE_APP_NAME`) shares them between programs and checkouts.
- Growing a tree is not what a test waits for: a shipped one takes 0.07 to 1.1 s. A made bole for a grown oak, as proposed before, saves nothing and is not built.
- 163 of the 440 processor seconds that compile the render crate's tests went into 73 test programs. They are one now, `tests/all.rs`, and the whole takes 242. The crate lists 729 tests, as many as before: the forest catalogue's one went into `conformance`, and one came that no file is forgotten.

**GitHub.** What no test builds, features, browser targets and examples, is checked in one job, `builds`, not at the end of three. `node` is split by folder, 56 and 61 s here, not by a hash that gave one half 410 s of tests and the other 58. The package's cases run four at a time. The three's spruce is seen from one side and its light read from there, not from two: spruce too dark reads 80.8 % against the sun, the tree of today 93.9, the bar for this step 89. The tree that 32-bit Wasm must refuse is 28 years old, not 80: refused by the same words in 34 s here, over 100 before. The browser's modules and the native program are built beside each other, and do not wait for the receipts.
