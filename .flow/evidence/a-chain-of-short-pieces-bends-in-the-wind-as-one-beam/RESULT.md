# A chain of short pieces bends as one beam: result

Base 087aa58b9, 27 Dec 2026, Apple M-series Mac shared with other builds. "Cut" trees have everything above 60 % of their height cut off. The digests, counts and times came from throwaway tests, not kept.

## R1 and R2: one limb, one hinge

`chain_tests::a_chain_of_short_pieces_bends_as_one_run_does` grows four cut trees, finds every cut stub made only of short pieces, and strokes it as it is and with the same wood swept in one run. Degrees turned:

| Stub | Before | After | In one run |
|---|---|---|---|
| spruce 40 | 0.026 | 1.066 | 1.066 |
| spruce 40 | 0.022 | 4.566 | 4.566 |
| spruce 42 | 0.002 | 5.886 | 5.886 |
| spruce 42 | 0.005 | 3.730 | 3.730 |
| spruce 44 | 0.045 | 5.311 | 5.311 |
| spruce 44 | 0.052 | 4.198 | 4.198 |
| cherry 43, three pieces | 0.124 | 1.983 | 1.983 |

Tolerance 1 %: the solver sees the same beam either way, so only rounding is left. The measured difference is 0 to four decimals.

Review round 1 found that a chain took its thickness from its first piece alone, so one that starts thinner than a twig and grows thicker never bent. It now takes its thickest piece's, as one run does (`chain_tests::a_chain_is_as_thick_as_its_thickest_piece`, red before). R3 and R4 were measured before that repair and not again. It cannot reach a branch of one piece, and a thicker chain needs more length to be joined, so a tree without a chain still has none; the chain counts below may be slightly high.

## R3: other trees are unchanged

Digest of every pose, twig, limb and run map over 90 steps in wind 0.8 with a hand on the crown for 30 of them, with and without waking branches, on the 12 shipped trees and 18 cut ones.

- The 9 trees with no chain are identical, both ways: European beech, Oregon white oak, date palm, cherry cut 41, 42 and 44, oak cut 41, 42 and 45.
- Every tree that differs has a chain. Chains in the shipped trees: Laurelin 73, Japanese maple 67, Telperion 31, Scots pine 7, weeping willow 7, silver birch 4, ordinary 3, cherry 3, Norway spruce 2.
- On the solver that wakes nothing (forest, package, Unreal), five shipped trees differ: maple, birch, cherry, Telperion and Laurelin.

## R4: cost on the largest shipped tree

Norway spruce, 75,974 runs, 384 limbs of its own. Two binaries by turns, five rounds; the range of the medians of seven:

| | Before | After |
|---|---|---|
| Wind step | 55.1 to 58.7 us | 53.8 to 55.2 us |
| Step with a hand on the crown (4,801 and 4,803 branches awake) | 2.00 to 2.26 ms | 1.98 to 2.19 ms |
| Reading the tree, once | 4.6 to 6.5 ms | 7.2 to 9.1 ms |

## Checks

Green on the Mac, before the review: all 53 `wind::` tests, `generation_limit_guard`, `stool`, the FFI's wind tests, the render crate's felling, near-wind, contact and wind tests (38, on this Mac's card), `compile_size` and `every_shader_parses_and_validates`, fmt. Clippy names nothing in the changed files. Green on the Linux machine: `check:pins`, the shader checks and, after the repair, all 54 `wind::` tests and `generation_limit_guard`. Not run: the drawing half of the gate, the live browser.

## Left as it is

- 258 of 5,764 cut stubs on 22 trees start with a short piece and end in a long shoot under 2 mm in radius. They have no hinge either, by the twig rule; many turn under 1 degree where one run turns about 10. Only 11 are chains of short pieces.
- A chain may turn a corner: up to 82 degrees was seen. It still bends as one beam along its chord.
