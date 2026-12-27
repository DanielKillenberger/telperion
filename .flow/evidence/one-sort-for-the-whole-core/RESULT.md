# Result: one sort for the whole core

27 Dec 2026, on c1e83a01b.

**The package's module** (`scripts/build-wasm.mjs`, both built the same evening):

| | Before | After | Change |
|---|---|---|---|
| `telperion.wasm` | 1,716,514 B | 1,576,491 B | −140,023 B (−8.2 %) |
| with brotli 11 | 535,726 B | 506,424 B | −29,302 B (−5.5 %) |

**Same to the byte.** Each of the 12 presets at 30 years seed 1 and 70 years seed 2 as a mesh, and at 30 years as a forest model: 36 builds, one digest each of the whole wood, leaves, flowers, steps, twigs, motion, the curve's points and runs, and its box; all agree before and after.

**Instructions.** Native build, `ci` profile, one thread; they repeat to 0.1 %. "Forest" is what `ThreeForest` asks for, "motion" a moving tree, "mesh" what the engines ask for.

| Tree | Request | Million instructions | Change |
|---|---|---|---|
| Norway spruce, 30 | forest | 10,092 → 10,077 | −0.1 % |
| Oregon white oak, 30 | forest | 3,129 → 3,125 | −0.1 % |
| European beech, 30 | forest | 15,527 → 15,521 | 0.0 % |
| Date palm, 30 | forest | 4,257 → 4,240 | −0.4 % |
| Norway spruce, 30 | motion | 2,859 → 2,852 | −0.2 % |
| Oregon white oak, 60 | motion | 3,133 → 3,131 | −0.1 % |
| Yoshino cherry, 30 | motion | 1,754 → 1,748 | −0.3 % |
| Norway spruce, 30 | mesh | 2,950 → 2,944 | −0.2 % |
| Oregon white oak, 60 | mesh | 3,107 → 3,104 | −0.1 % |

**In the repository** `a_sort_agrees_with_the_standard_one_and_keeps_equals_in_order` (`math.rs`) compares the shared sort with the standard stable one over 288 lists of up to 1,025.

**Not covered by the 36 builds:** cut trees, whose wounds the shared sort now orders. Their tests pass. Where one node carries more than about twenty wounds, the order of equals could differ from before; the order now is that of the wounds themselves.
