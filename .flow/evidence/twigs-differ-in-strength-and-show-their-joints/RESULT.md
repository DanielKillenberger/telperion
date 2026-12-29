# Result, 29 Dec 2026

Against master `c0f3929ff` or, where marked, the branch's first base `a0f0dd668`.

## Trees (against `a0f0dd668`, two seeds of each shipped tree)

| Tree | Wood points | Metres of twig | Leaves |
|---|---|---|---|
| Silver birch | +0.4, +0.1 % | -3 % | +1 % |
| European beech | -4.7, -3.6 % | -6, -5 % | 0 |
| Oregon white oak | -2.1, -1.0 % | -3, -2 % | 0 |
| Japanese maple | -0.4, +0.2 % | -2 % | +5, +7 % |
| Weeping willow | +1.9, +2.2 % | +3, +4 % | +9, +8 % |
| Scots pine | +2.2, +2.6 % | +3 % | +2, +3 % |
| Norway spruce | -0.9, -1.1 % | -1 % | +1 % |

Leaf area is the same on each. Of ten starts, three seeds each, no height moves by more than 1.8 %, no wood by more than 3.2 % and no leaf area by more than 0.5 %, but for one witch hazel, 1.5 %.

Time to grow and mesh, least of 8 runs: beech, willow and pine 0 %, spruce +2 %, maple -10 %. The birch and the oak take 0.1 to 0.2 s and stray by more than the change: -7 to +6 %, and +12 % (0.08 to 0.09 s). Peak memory: -3 to +4 %; the birch by -2 to +0.2 % over four seeds. The Wasm module has 1,936,997 bytes.

## Spread of the shoots on one branch (seed 1)

Length at the tenth, middle, ninth tenth and longest, in cm; its standard deviation over its mean; the power of its length a shoot's width follows, for shoots on the limb itself.

| Tree | Before | Now |
|---|---|---|
| Silver birch | 24, 48, 105, 226; 0.58; -0.17 | 17, 41, 106, 337; 0.75; 0.25 |
| European beech | 9, 22, 54, 92; 0.62; -0.11 | 8, 20, 54, 119; 0.72; 0.26 |
| Oregon white oak | 7, 22, 66, 112; 0.73; -0.04 | 6, 21, 68, 128; 0.82; 0.35 |

The source has about 0.75 to 1.0 for a Japanese oak, read off its figures, and a power of 0.12 to 0.5.

## Tests that ask in a new form (master, then here)

| Test | Master | Here |
|---|---|---|
| Control beech's bow, 12 trees at 0.037 or more (owner's yes) | 12, mean 0.0397 | 12, mean 0.0387 |
| A cut spruce's stubs, 8 trees | 8 | 8 |
| A willow's first step, 24 trees under 1 % | 21, worst 1.4 % | 21, worst 1.7 % |
| A birch cut again, 24 trees | 22, worst off by 4 leaves | 21, by 5 |
| A spruce's leaf at 1.05 leaf years, 24 trees within 5 % | 14, worst 25 % | 16, worst 18 % |
| A pine's steps in the sun, 8 trees | 7 | 8 |
| Sun over shade leaves, maple: by light alone, under 0.96 | 0.941 | 0.944 |
| The same in all, under 1 | 0.945 | 0.969 |
| Brushed twigs up to a metre out, under 5 % | 4.5 % | 3.9 % |
| The longest twigs, printed only (192 oaks) | 4.1 % | 5.3 % |

Unchanged test, but near its bar: an oak's cut faces grown over, at most 2 %, 24 trees: 0.55 % in the mean and 1.6 % at worst, now 0.76 % and 1.9 %.

Unchanged test, bar 0.65: the share of a spruce's long shoots that are ruler straight, each of one internode, rose from 0.54 to 0.59 on the shipped tree and from 0.22 to 0.41 on the control. The next spec takes it up.
