# Near trees off the page's thread: result

With 1,024 trees and the camera turning, the page's script takes 7.8 ms at 99 % from the high camera, against 245 ms before, and 6.3 ms on the ground, against 172 ms. R1, R2, R3, R5 and the drawing half of R6 are met. **R4 is met but for one open rest:** in 3 of 13 runs one picture while planting still took over 33 ms of script. The gate has not run yet: the host runs it once after the 0.6.0 release.

## How it works now

- A tree worker makes a near tree's finer mesh into arrays the card takes as they are. The page reads only its head and writes at most 2 MiB of it a picture into one spare slot (1 MiB until the merge of `588ef0a47`; the tables below say which). The tree shows its coarser state until the finer one is whole and has its pose; then both change in one picture.
- One wind worker steps the sway of all near trees. The page asks it for one pose a picture and draws the answer one picture late. At most one request is under way, and a late one covers the whole time passed.
- `docs/pipeline.md`, "Near trees off the page's thread", has the details. No `SharedArrayBuffer` is used.

## Script time

`tests/browser/landscape-near.mjs`, 1920x1080, card alone, 25 Dec 2026, headless Chromium: MergeFoundry's browser has no WebGPU adapter. Before is master at `4321d20e1`. Milliseconds of script a picture, everything the page does counted: worker answers, planting calls and ticks that drew nothing. Other builders' jobs shared the processor, so R3's "nothing else running" was never quite given.

| Trees | Scene | Before, median / 99 % / worst | After | Pictures over 33 ms of script, before → after |
|--:|---|--:|--:|--:|
| 1,024 | high, turning | 4.5 / 245 / 330 | 3.0 / 7.8 / 22.9 | 32 of 376 → 0 of 569 |
| 1,024 | ground, turning | 9.1 / 172 / 206 | 3.6 / 6.3 / 6.8 | 20 of 231 → 0 of 192 |
| 1,024 | ground, standing | 8.8 / 30 / 51 | 2.3 / 3.2 / 3.3 | 2 of 241 → 0 of 233 |
| 1,024 | ground, planting 20 | 18.8 / 123 / 214 | 4.3 / 14.2 / 16.0 | 18 of 108 → 0 of 109 (below) |
| 256 | high, turning | 4.0 / 245 / 295 | 2.4 / 4.3 / 7.1 | 35 of 440 → 0 of 720 |
| 256 | ground, turning | 6.2 / 141 / 287 | 2.2 / 4.1 / 7.5 | 25 of 336 → 0 of 394 |
| 256 | ground, standing | 3.6 / 6.8 / 8.0 | 1.2 / 2.1 / 3.6 | 0 of 530 → 0 of 503 |
| 256 | ground, planting 20 | 10.6 / 102 / 125 | 2.6 / 7.2 / 10.7 | 13 of 157 → 0 of 159 |

On the ground with 1,024 trees nearly every picture still takes longer than 33 ms in all: that is the card's time, which is not part of this spec.

## R1: no step over 4 ms

In a profile at 1,024 trees with the camera turning high, 851 steps wrote near trees to the card: median 0.6 ms, 99 % 0.9 ms, worst 1.2 ms. Putting a finished tree in its slot took at most 0.9 ms (23 times), and reading a packet's head at most 0.6 ms in any run. Before, decoding took up to 64 ms and the picture that took the tree in up to 227 ms.

## R2: the wind

Asking for poses and taking the answers, summed per picture, at 1,024 trees:

| Scene | Near trees, median | Median | 99 % | Worst | Pictures over 1 ms |
|---|--:|--:|--:|--:|--:|
| ground, standing | 16 | 0.1 | 0.3 | 0.7 | 0 of 233 |
| ground, turning | 14 | 0.1 | 0.4 | 0.9 | 0 of 192 |
| high, turning | 11 | 0.1 | 0.8 | 2.5 | 3 of 569 |
| ground, planting | 15 | 0.1 | 0.9 | 1.1 | 1 of 109 |

The four pictures over 1 ms are single ones on a shared processor; their cause is not known. The whole wind call, with the clock of the far trees, went from 9.3 to 0.7 ms at 99 % with the camera standing.

`sway.mp4` shows three near trees, one a cherry in flower: left stepped on the page as before, right in the worker. Asked for the same time, both sides are the same picture, pixel for pixel. In motion the right side is one picture behind. The clip predates the smaller answers; `a_sway_stepped_away_draws_the_picture_of_one_stepped_here` compares both ways again on every run.

## R4: the open rest

Planting 20 trees at 1,024 trees, pictures over 33 ms of script, 13 runs after the change: **0 in ten runs, 1 in three** (worst picture 61.7, 46.3 and 43.3 ms), against 18 before in the one run on master. In all three the time lies in a single `addPackedTree` call, 55, 40 and 34 ms where the call takes 1 to 5 ms otherwise.

- One of the three (34 ms) was caught in a profile: 32 ms are one Wasm `realloc`. The renderer keeps each forest array in one page-side `Vec` (`forest/arena/stream.rs`), and a planted tree that outgrows it makes the whole array be copied.
- The other two are taken for the same, but that is not proven.
- Master grows these arrays in the same way. It has nothing to do with near trees, and grows with the forest. The follow-up is the spec `a-growing-forest-never-copies-itself-whole`.

A fourteenth run is left out: another builder's gate ran beside it, its planting figures more than doubled, and 2 of its 127 pictures were over 33 ms (worst 52.9 ms) without a slow planting call.

## R5: memory in the worker

500 trees planted and removed one after another in one worker, birch and spruce of 30 years. The worker's memory after 1, 8, 250 and 500 trees: 24.4, 40.3, 40.3 and 40.3 MiB. When trees are kept, 100 of them take it to 133.9 MiB. `apps/landscape/landscape-pool.test.ts` keeps a smaller run; `RELEASED_TREES=500` is this one.

## R6: what stays the same

- 24 native pictures (calm and windy, with flowers and fruit, from a mesh, from a recipe and streamed) are byte-identical to master's, at `5b5a68091`.
- `npm run test:landscape` passes at `5b5a68091`: 256 trees grown to maturity, 16 near trees in motion, no errors, a picture every 33.3 ms or faster at 95 %.
- An aerial root on the trunk could start with only part of its bearer's twig measures. Fixed at its cause (`wind/rig.rs`); 16 grown oaks with 312 such roots never showed it.

## Cost

- The spare slot and what is staged in it: the page shows 75 to 90 MB more card memory than master (256 trees).
- One more worker with its own copy of the renderer module.
- The sway is one picture late.
