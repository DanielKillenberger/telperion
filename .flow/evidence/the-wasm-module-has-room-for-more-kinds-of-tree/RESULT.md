# Room in the Wasm module

29 Dec 2026, on `7d59735a8`: rustc 1.98.1, binaryen 134.0.0 from npm, Node 26.13.1, headless Chrome 153. Other work was using the machine. npm's `wasm-opt` is itself JavaScript and Wasm, so it does not depend on the machine it runs on.

The tables were measured on the pass alone. The shipped module also names its sources alike on every machine, which changes text in panic messages and no code: 1,893,750 bytes, 106,250 free.

## Size and time

| Module | Bytes | gzip -9 | Free under 2,000,000 |
|---|---|---|---|
| Before | 1,988,754 | 816,565 | 11,246 |
| `-Oz` | 1,865,225 | 803,228 | 134,775 |
| `-Os` | 1,868,710 | 804,293 | 131,290 |
| `-O3` | 1,870,550 | 803,778 | 129,450 |
| **`-Oz` without `remove-unused-brs`** | **1,894,803** | **803,158** | **105,197** |

The chosen pass takes 40 s, beside 134 s for Cargo from nothing. The answer is kept under `target/wasm-opt/`, and `npm run wasm:build` with no change takes 1.4 s.

## Speed

Instructions in Node for one build of wood and leaves, in millions, counted by the kernel. A count repeats within 1.1 % on a busy machine.

| Tree | Before | `-Oz` | `-Os` | `-O3` | Chosen |
|---|---|---|---|---|---|
| Silver birch | 2,874 | +1.3 % | +1.3 % | +0.8 % | +0.3 % |
| Oregon white oak, 60 years | 3,904 | +0.3 % | +2.0 % | +1.0 % | -0.5 % |
| Dawn redwood, 30 years | 25,806 | +1.4 % | +2.1 % | +1.3 % | +0.1 % |
| Scots pine | 12,332 | +1.4 % | +2.0 % | +0.7 % | 0.0 % |
| Date palm | 1,004 | +2.6 % | +2.8 % | +1.3 % | -0.1 % |
| Male fern | 220 | +0.3 % | +1.3 % | +0.7 % | -0.5 % |

The fern's first 80 builds, while the engine still compiles, took 1.5 to 1.9 % more instructions with the chosen pass: under half a millisecond a build.

Clock, headless Chrome, median ms a build, all modules by turns in one page. The last column is the old module a second time, so the two show the noise.

| Tree | Builds | Before | `-Oz` | `-Os` | `-O3` | Chosen | Before, again |
|---|---|---|---|---|---|---|---|
| Silver birch | 31 | 295 | 292 | 299 | 297 | 297 | 293 |
| Oak, 60 | 26 | 352 | 359 | 363 | 362 | 350 | 347 |
| Redwood, 30 | 4 | 3,180 | 3,345 | 2,782 | 2,877 | 2,890 | 2,901 |
| Pine | 8 | 1,205 | 1,172 | 1,215 | 1,180 | 1,199 | 1,204 |
| Palm | 106 | 84.3 | 85.5 | 85.8 | 84.8 | 84.3 | 84.5 |
| Fern | 417 | 21.5 | 21.4 | 21.6 | 21.6 | 21.5 | 21.3 |

Clock, Node, median ms:

| Tree | Builds | Before | Chosen | Before, again |
|---|---|---|---|---|
| Silver birch | 32 | 280 | 278 | 279 |
| Oak, 60 | 26 | 344 | 342 | 336 |
| Redwood, 30 | 4 | 2,833 | 2,993 | 3,111 |
| Pine | 8 | 1,243 | 1,130 | 1,152 |
| Palm | 112 | 78.6 | 78.1 | 78.2 |
| Fern | 420 | 20.6 | 20.6 | 20.4 |

The redwood and the pine have few builds and scatter by up to 10 %, so for those two the instructions decide. Firefox and Safari were not measured.

## The same trees

Eleven presets at their own seed and at 7, the redwood and the fern: wood, leaves, flowers, structure, steps, field, 20 steps of motion and the bark's map give the same hash in the old module and in the shipped one, and the memory ends at the same size. `node scripts/test-dist.mjs --same` holds a birch and a cherry to it. It failed on a module in which one constant was changed by a ten-billionth.

## What fills the module

Bytes before binaryen, by `twiggy`, without the functions' names.

| Part | Bytes | |
|---|---|---|
| Leaves, flowers, fruit (`pipeline::foliage`) | 356,500 | |
| Growth (`pipeline::grow`) | 301,600 | |
| Wood's surface (`pipeline::surface`) | 229,200 | |
| Constant data | 189,900 | about 53 KB of it text |
| Sorting, from the standard library | 95,700 | 108 pieces, a set for each type and order; 9 KB more in our own `sort_by` |
| Steps for far trees (`pipeline::steps`) | 92,500 | |
| Wind | 41,900 | |
| Sine, power and their like | 40,600 | there twice: our `libm` 22,100, the compiler's own 18,400 |
| Baked maps (`materials::cpu`) | 38,700 | |
| Iterators, from the standard library | 37,600 | |

The largest single functions, in KB: `convert_parts` 26.5, `inflorescence_opts` 24.2, `build_composite_spray` 22.9, `place_on_tracked` 21.3, `clothe` 21.2, `limb_wood` 19.1, `commit_year` 17.3, the binding's `generate` 17.2, `pinna::drawn` 17.2, `drawn::outputs` 16.5.

What a group of entry points costs alone, measured by taking it out of the rewritten module:

| Entry points | Bytes | Who calls them |
|---|---|---|
| Cutting (`cut_*`) | 89,100 | the worker that cuts a tree |
| Opening saved trees (`open_saved`) | 39,300 | games, Studio, Library |
| Motion (`motion_*`) | 38,600 | games, Studio |
| Baking (`bake`) | 28,900 | the worker that bakes maps |
| `catalogue` and `preset` | 3,300 | our build script and one test |

What few or none need. None of it is changed here:

1. **Source paths in panic messages, about 10 KB of text.** Every path of the standard library stands in full. `--remap-path-prefix` could make each a few letters.
2. **The second set of maths functions, up to 18 KB.** Some calls go to the compiler's own, others to `libm`. One set would do if both give the same bits, which was not checked.
3. **Sorting.** Many of the copies sort a few items by a number, and could share one. How much that gives was not measured; places that sort much must stay as they are.
4. **Cutting, 89 KB for everybody.** The worker that cuts loads the module by itself, so it could load one of its own. The grower would then be in both, and whoever cuts would download more.
5. **`catalogue` and `preset`, 3 KB.** The build script could ask a native program.

I found no entry point that only the Studio calls. The website's build (`site:build`) does not run this pass or drop the names: it serves 2,369,447 bytes where 1,894,803 would do.
