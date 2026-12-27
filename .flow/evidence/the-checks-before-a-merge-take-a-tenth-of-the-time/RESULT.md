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
