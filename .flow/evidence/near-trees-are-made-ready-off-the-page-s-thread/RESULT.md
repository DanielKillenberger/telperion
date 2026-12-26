# Near trees off the page's thread: result

With 1,024 trees and the camera turning, the page's script takes 5.6 to 6.9 ms at 99 % from the high camera, against 115 to 156 ms on master, and 6.0 to 8.3 ms on the ground, against 34 to 64 ms. No picture took over 33 ms of script; on master 4 to 38 a run do. R1, R2, R3, R5 and R6 are met, R3 on the ground in three of four runs. **R4 is met but for one open rest:** in 3 of 13 runs before the merge with master one picture while planting took over 33 ms of script; the three runs since had none.

## How it works now

- A tree worker makes a near tree's finer mesh into arrays the card takes as they are. The page reads only its head and writes at most 2 MiB of it a picture into one spare slot. The tree shows its coarser state until the finer one is whole and has its pose; then both change in one picture.
- One wind worker steps the sway of all near trees. The page asks it for one pose a picture and draws the answer one picture late. At most one request is under way, and a late one covers the whole time passed.
- `docs/pipeline.md`, "Near trees off the page's thread", has the details. No `SharedArrayBuffer` is used.

## Script time

`tests/browser/landscape-near.mjs`, 1,024 trees, 1920x1080, card alone, 25 and 26 Dec 2026, headless Chromium: MergeFoundry's browser has no WebGPU adapter. Master is `588ef0a47`; the branch has it merged. Milliseconds of script a picture, everything the page does counted: worker answers, planting calls and ticks that drew nothing. Where runs differ, the range over the runs. Other builders' jobs shared the processor, so R3's "nothing else running" was never quite given.

| Scene | Runs, master / branch | Median, master → branch | 99 % | Worst | Pictures over 33 ms of script |
|---|--:|--:|--:|--:|--:|
| high, turning | 4 / 4 | 4.4–4.9 → 3.0–3.7 | 115–156 → 5.6–6.9 | 208–227 → 7.0–10.3 | 34–38 a run → 0 |
| ground, turning | 4 / 4 | 9.6–11.4 → 3.2–4.2 | 34–64 → 6.0, 7.4, 7.4, 8.3 | 51–132 → 6.7–9.4 | 4–14 a run → 0 |
| ground, standing | 2 / 2 | 5.9–6.6 → 2.3 | 7.9–10.0 → 3.4–3.7 | 8.9–11.3 → 4.2 | 0 → 0 |
| ground, planting 20 | 2 / 2 | 14.7–16.4 → 3.8–4.1 | 52–59 → 8.8–10.0 | 67–75 → 13.0–15.1 | 9 and 13 → 0 |

- The longest time between two pictures while turning high went from 200–233 ms to 33.4 ms, and on the ground from 67–150 ms to 66.8 ms. On the ground nearly every picture takes longer than 33 ms in all: that is the card's time, which is not part of this spec.
- With 256 trees, measured before the merge against master `4321d20e1`: 245 → 4.3 ms at 99 % turning high, 141 → 4.1 on the ground, 102 → 7.2 while planting.

## How soon a near tree arrives

The camera jumps to a place and holds still. Of the sixteen nearest trees the page asks for first, the time until half and until all have their finer state:

| View | Master `588ef0a47` | Branch, 2 runs |
|---|--:|--:|
| high | half 1.2 s, all 3.6 s | half 1.8 s, all 3.5 s |
| ground | half 11.8 s, 11 of 16 after 12 s | half 1.6 and 1.5 s, 15 of 16 after 12 s |

All sixteen near slots were in use on the ground on the branch, so one of them held a tree outside this first group.

- In the high view the first ones come about 0.6 s later than on master: each takes several pictures to go up, where master stopped the page to do it in one. All are there as soon as before.
- The size of a slice was chosen by this. At 1 MiB a picture all were there after 6.0 s in the high view. At 3 MiB the script reached 9.4 ms at 99 %. It is now 2 MiB.

## R1: no step over 4 ms

In a profile at 1,024 trees with the camera turning high, 1,636 unbroken writes to the card were sampled: median 0.6 ms, 99 % 1.5 ms, worst 2.7 ms. Reading a packet's head took at most 0.6 ms. Putting a finished tree in its slot took at most 0.9 ms, measured before the merge. On the first master measured, decoding took up to 64 ms and the picture that took the tree in up to 227 ms.

## R2: the wind

Asking for poses and taking the answers, summed per picture, at 1,024 trees, two runs on the merged head:

| Scene | Near trees, median | Median | 99 % | Worst |
|---|--:|--:|--:|--:|
| ground, standing | 16 | 0.1 | 0.3–0.4 | 0.4–0.5 |
| ground, turning | 16 | 0.1–0.2 | 0.3–0.4 | 0.4 |
| high, turning | 7–8 | 0.1–0.2 | 1.0–1.2 | 1.9–2.4 |
| ground, planting | 16 | 0.1 | 1.6–1.9 | 2.1–2.4 |

R2's bound of 1 ms holds with sixteen near trees standing or turning on the ground. While trees are planted or change quickly, single pictures go over it; why is not known.

`sway.mp4` shows three near trees, one a cherry in flower: left stepped on the page as before, right in the worker. Asked for the same time, both sides are the same picture, pixel for pixel. In motion the right side is one picture behind. The clip predates the smaller answers; `a_sway_stepped_away_draws_the_picture_of_one_stepped_here` compares both ways again on every run.

## R4: the open rest

Planting 20 trees at 1,024 trees, pictures over 33 ms of script, 13 runs before the merge of `588ef0a47`: **0 in ten runs, 1 in three** (worst picture 61.7, 46.3 and 43.3 ms), against 18 in the one run on master then. The three runs since the merge had none (worst 15.1 ms). In all three the time lies in a single `addPackedTree` call, 55, 40 and 34 ms where the call takes 1 to 5 ms otherwise.

- One of the three (34 ms) was caught in a profile: 32 ms are one Wasm `realloc`. The renderer keeps each forest array in one page-side `Vec` (`forest/arena/stream.rs`), and a planted tree that outgrows it makes the whole array be copied.
- The other two are taken for the same, but that is not proven.
- Master grows these arrays in the same way. It has nothing to do with near trees, and grows with the forest. The follow-up is the spec `a-growing-forest-never-copies-itself-whole`.

A fourteenth run is left out: another builder's gate ran beside it, its planting figures more than doubled, and 2 of its 127 pictures were over 33 ms (worst 52.9 ms) without a slow planting call.

## R5: memory in the worker

500 trees planted and removed one after another in one worker, birch and spruce of 30 years. The worker's memory after 1, 8, 250 and 500 trees: 24.4, 40.3, 40.3 and 40.3 MiB. When trees are kept, 100 of them take it to 133.9 MiB. `apps/landscape/landscape-pool.test.ts` keeps a smaller run; `RELEASED_TREES=500` is this one.

## R6: what stays the same

- 24 native pictures (calm and windy, with flowers and fruit, from a mesh, from a recipe and streamed) are byte-identical to master's `588ef0a47`, at `c7177bf4f`, whose renderer is the head's.
- `npm run test:landscape` passes there too: 256 trees grown to maturity, 16 near trees in motion, no errors, a picture every 16.8 ms or faster at 95 %. Its four pictures were looked at: when the tour stops, eleven more trees take their finer state within 1.5 s, in the same place and shape.
- The gate at `d4dd014b0`: both halves green. First half: 1,108 tests, the package check and the node suite, run with `--full`. Drawing half: 14 parts, 818 processor seconds of 1,020 allowed.
- An aerial root on the trunk could start with only part of its bearer's twig measures. Fixed at its cause (`wind/rig.rs`); 16 grown oaks with 312 such roots never showed it.

## Cost

- The spare slot and what is staged in it: the page shows 75 to 90 MB more card memory than master (256 trees).
- One more worker with its own copy of the renderer module.
- The sway is one picture late.
