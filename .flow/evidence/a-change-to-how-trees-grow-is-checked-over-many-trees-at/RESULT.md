# One check over many trees: result

Measured 26 Dec 2026 on master `9512c6cbe`'s trees, seeds 1 up.

## The tests that now ask many trees

Each tree has the bar the test had before. A test passes when at least `fewest` trees keep it and none is off by more than `most`. `fewest` is the count chance falls short of one time in a hundred at the rate seen over 24 seeds; `most` is about twice the worst of those 24. Where a tree is dear the list is shorter, always from seed 1.

| Test | Bar for one tree | Keep it, of 24 | Worst of 24 | List | Fewest, most |
|---|---|---|---|---|---|
| A cut leaves nothing drawn inside it, spruce | 1 mm | 15 | 9.4 mm | 8 | 2, 20 mm |
| A twig outside a cut stands where it did, cherry | 1 µm | 17 | 32 times | 24 | 12, 65 times |
| The same, oak | 1 µm | 6 | 10.5 times | 24 | 2, 21 times |
| A cut tree is drawn with the leaf it grew, cherry | 7 % at once, 1 % after ten years | 22 | 1.6 times | 8 | 5, 3.2 times |
| The decurrent oak's height, bole and dome | ten measures | 10 | 2.2 times | 24 | 5, 4.4 times |
| A bottle tree tapers without a neck | 1e-9 of rise | 18 | 0.71 % | 12 | 5, 1.5 % |
| A rosemary has over 20 ends in deep shade to judge | 21 ends | 21 | 10 ends | 24 | 17, 5 ends |
| A cut spruce's stubs give way to the hand | 0.05 degrees each, 3 for the median | 17 | 4.6 times | 6 | 2, 9.2 times |
| The control maple has long forks to judge, and they are jointed | 100 forks, a joint in 4 of 5 | 12 | 48 | 12 | 2, 24 |

The bottle tree kept the bar on 21 of 24 when #392 surveyed it and on 18 now: that survey was of an earlier draft of the law, and nothing told the builder to repeat it.

Planted faults, each run once and red: the oak without its relaxation at height (3 of 24 keep the bar), the rosemary at eight years (0 of 24), a hand of a quarter the push, 7 % of the leaf lost, everything 2 mm deeper in the cut. The last three already failed on the preset's own tree, which each of those tests still asks first.

## Pins

One digit was changed in each of the five files of digests (six pins, both number bases, with and without separators), and a line added to two generated files. `node scripts/check-pins.mjs --write` named all seven files, wrote them, checked again and left the checkout as it was committed: 168 s with everything to compile, 1.5 GB. Without the flag, 28 s warm.

By hand still: a new limit's class and reason in `docs/generation-limits-inventory.json`, the counts in `catalogue/tests.rs`, and a digest that was zero (no flowers), which stands many times in its file.

## The gate's first half

Its test run, back to back on one desk, master and this branch in turn (`scripts/gate.py`'s own command, four threads):

| | Master | This branch |
|---|---|---|
| Processor seconds | 863, 868 | 925, 900 |
| Clock | 197, 198 s | 208, 202 s |

About 47 processor seconds more, under the budget of 1,140. Beside other work the same runs read up to 30 % higher.
