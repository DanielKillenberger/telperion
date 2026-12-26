# A growing forest never copies itself whole: result

26 Dec 2026, RTX 3080, 1,024 trees, 1920x1080 in the browser unless said
otherwise. Base is master at 7d33aeb2d.

## What the page-side copy was for (R1)

Read from the code. Four things read it, none of them outside the renderer:

1. The write of the whole array when the card's buffer was outgrown.
2. The settle after growth (`compact_growth_arenas`), which rebuilt each array
   from it.
3. Two spans' sizes, asked again when a tree left or was counted.
4. Three edits after a tree was placed: a curve segment's first point, a leaf
   group's parent, a wood vertex's tree.

None needs it. The card copies its own buffer into the larger one and settles
by copies of its own; a span keeps its size; the three values are relative to
the tree and the shaders add where it starts. The copy is gone, and
`forest/arena/stream.rs` keeps only which places are taken. The wind joints
had the same copy (`forest/wind_pool.rs`) and lost it the same way.

What this moved: arrays now get their buffers while a tree is placed, not
inside a picture. `ForestRenderer::arrange` runs that work in the same error
scopes, so a device that refuses still fails the next picture by name.

## Where the browser's memory goes (R4)

`tests/browser/landscape-memory.mjs`, one run each, once the trees stand. MiB.

| | before | after |
|---|---|---|
| Whole browser | 8,878 | 6,349 |
| Most while growing | 8,609 | 6,132 |
| Page and its workers (one process) | 8,131 | 5,983 |
| of it: the page's Wasm | 2,382 | 26 |
| of it: the 12 tree workers' Wasm | 5,913 | 5,913 |
| of it: the page's own arrays | 129 | 64 |
| Browser's graphics process | 648 | 293 |
| On the card, as the renderer counts | 2,727 | 2,706 |

The arrays the page held before, data / room taken for it, MiB: leaves
451 / 715, leaf groups 369 / 596, curve points 323 / 551, wood vertices
62 / 73, curve segments 38 / 63, wood indices 33 / 39, wind joints 7.6 / 8.3.

What is left is the workers. Of their 5,913 MiB a probe of the base build
found 3,327 in use; Wasm memory never shrinks, so the rest is each worker's
own peak.

## A tree costs its own bytes (R2)

`planting_a_tree_costs_that_tree_while_every_array_grows` plants 24 trees until
all seven arrays have grown at least twice. On master with the counters added
(8890f9e15) it fails: tree 23 moves 5,256,696 bytes for its own 228,552. It
passes now. The page's copies and what it writes to the card count.

The card's own copy into a larger buffer does not count: it takes no time on
the page. A growing array is still copied there, once per growth.

## Planting from the ground (R3)

20 trees planted in a run, `tests/browser/landscape-near.mjs`, `VIEWS=plant`,
the card alone. Script in one picture, ms.

| | runs | median | worst picture | pictures over 33 ms |
|---|---|---|---|---|
| before | 2 | 3.8 to 3.9 | 16.8 and 20.3 | 0 |
| after | 12 | 3.1 to 3.4 | 8.1 to 13.2 | 0 |

The two runs before did not catch a picture over 33 ms; the spec's own
measurement on master caught three in twelve. The planting call itself costs
at most 3.1 to 5.1 ms after and 2.3 to 3.0 before, because the write to the
card now happens in it and no longer in the picture that follows.

## Frame times (R5)

The landscape flight, 26 s at 1280x720, 1,024 trees, the card alone, before and
after in turn.

| pair | time between pictures, mean ms | script per picture, mean / worst ms | pictures left out |
|---|---|---|---|
| 1 before / after | 19.15 / 18.35 | 3.82 / 13.6, then 3.52 / 8.5 | 201 / 142 |
| 2 before / after | 19.41 / 18.92 | 4.22 / 15.2, then 3.65 / 8.1 | 219 / 184 |
| 3 before / after | 21.80 / 20.53 | 5.05 / 21.9, then 4.71 / 12.4 | 362 / 288 |

Other work on the machine slowed both builds from pair to pair; within each
pair the changed build is the faster one. The golden pictures are part of the
drawing half of the gate.

## Live check

`npm run test:landscape`: pass. 256 trees grown to full age in 10,120 steps,
one settle, no error. It ran in its own browser because MergeFoundry's gives
no WebGPU adapter.

## Gate

Both halves are green at the reviewed code. First half: 1,124 tests, 844 of
1,140 processor seconds on the rerun. Drawing half, whole, golden pictures
included: 1,020 of 1,020, at the very edge, with several other jobs on the
machine; an earlier run at a load of 14 to 18 took 1,167 and had two tests
refused memory on the shared card, which passed here. Whole runs of other
branches took 658 to 1,010 the same day.
