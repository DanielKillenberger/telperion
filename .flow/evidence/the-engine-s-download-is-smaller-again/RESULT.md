# A smaller engine, second round

30 Dec 2026, on `45734b5ab`: rustc 1.98.1, binaryen as pinned, Node 26.13.1. Other work was using the machine.

| `dist/telperion.wasm` | Bytes | gzip -9 | Free under 2,000,000 |
|---|---|---|---|
| Before | 1,995,338 | 854,780 | 4,662 |
| After | 1,925,195 | 832,362 | 74,805 |
| Saved | **70,143** | 22,418 | |

## Step by step

| Commit | What | Bytes after | Saved |
|---|---|---|---|
| `933de7cf0` | A family's defaults, 4 KB of code in each of seven callers, stand once | 1,986,026 | 9,312 |
| `36be485b0` | The shared sort lists the places itself; some 45 callers did | 1,977,758 | 8,268 |
| `e0eea8328` | Two more lists use a sort that stays: the light of the leaves and last summer's limbs | 1,968,884 | 8,874 |
| `ac72b74e4` | The searches of roots and of boxes take their questions by reference | 1,966,401 | 2,483 |
| `3039fb7a3` | The binding takes its engine in one place, and writes its answers without the text formatter | 1,963,417 | 2,984 |
| `822fa255a` | Eases and draws stand once on wasm | 1,921,026 | 42,391 |
| `55fdde8d1` | Small helpers stand once on wasm | 1,890,331 | 30,695 |
| `676426966` | What is called most is inlined again, and the boxes' search is as it was | 1,925,195 | -34,864 |

The last commit takes back what cost speed: the commits before it ran up to 3.2 % more instructions for a tree and 5.4 % more for a tree with its far steps. Ten helpers are inlined as before the two commits above: `math::smoothstep`, `unit_f64`, `child`, `draw`, `any_perp`, `seg_leaf_area`, `seg_fine_vol`, `half_value`, `Cover::area` and `cover::count`.

## The same results

Eleven presets at their own seed and at 7: every output, five moments of wind, the baked maps, two fields and three cuts one after another. All 22 are the same to the byte in the module before and in the one after. `node scripts/test-dist.mjs --same` passes. Exports and imports are the same. No error text of ours was touched. Ferns and redwoods, which are no presets, were not compared.

## Speed

Instructions for one build in Node, in millions, counted by the kernel.

| Tree | Before | After | Change |
|---|---|---|---|
| Oregon white oak | 1,677.0 | 1,692.5 | +0.9 % |
| Yoshino cherry | 4,372.3 | 4,391.4 | +0.4 % |
| Scots pine | 12,301.7 | 12,317.1 | +0.1 % |
| Silver birch | 2,914.9 | 2,915.0 | 0.0 % |
| Date palm | 996.6 | 989.8 | -0.7 % |
| Birch with its steps | 23,987.8 | 23,998.7 | 0.0 % |
| Cherry with its steps | 23,872.9 | 23,888.4 | +0.1 % |
| Birch, a field | 1,379.5 | 1,384.2 | +0.3 % |
| Cherry, a field | 3,905.6 | 3,925.2 | +0.5 % |

Clock, by turns in one process, at a load of 12 to 21 on 32 cores. The last column is the old module again and shows the noise.

| Tree | Builds | | Before, ms | After, ms | Before, again, ms |
|---|---|---|---|---|---|
| Silver birch | 30 | best | 286 | 290 | 289 |
| | | median | 319 | 316 | 313 |
| Yoshino cherry | 20 | best | 422 | 437 | 427 |
| | | median | 476 | 478 | 465 |
| Scots pine | 14 | best | 1,023 | 1,058 | 1,045 |
| | | median | 1,146 | 1,113 | 1,175 |

The best builds are 1.0 to 2.9 % slower than the mean of the two old columns, which differ by up to 2.2 % themselves; the medians are between 4.1 % faster and 1.6 % slower. The clock cannot tell so small a change; the instructions can. Cuts were not timed, nor the native build.

## What is left

| Place | Bytes in the file | What it costs |
|---|---|---|
| `unit_f64` once | 9,000, measured | 0.3 to 0.5 % more instructions |
| `math::smoothstep` once | 11,500, measured | 0.1 to 1.2 % |
| `child` and `draw` once | 5,100, measured | up to 1.2 % on trees that flower |
| One set of maths functions in the module | not built | must be proven on every preset at several ages |
| A lower inline threshold for the compiler | 700, measured | not worth a flag |
| No copies of functions by argument (`funcspec-max-clones=0`) | 0, measured | does nothing |
| Panics that only stop | some 51,000, from round one | their messages go |
