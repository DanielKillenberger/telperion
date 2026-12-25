---
id: a-game-can-ask-how-much-of-a-target-a-tree-hides
title: A game can ask how much of a target a tree hides
after: [a-three-js-forest-of-whole-trees-runs-at-game-speed]
---

## Goal

A game calls one small function and learns how much of a target a tree hides from an eye: 0 is hidden, 1 is in the open. It is accurate against the drawn wood and leaves, and cheap enough to ask thousands of times a frame. Owner, 23 Dec 2026: "yes that's a great addition" and "let's make sure it's accurate and fast af".

The first user has a three.js game that already draws Telperion trees and needs line of sight.

## Acceptance Criteria

- **R1** A new small package entry (suggested `telperion/field/sight`) makes a sight object from one built tree and answers `visible(eye, target, radius)` in tree space with a number from 0 to 1. A query allocates nothing and needs no Wasm call, so it also runs in a worker or on a server. The tree's data can be shared by every instance of the same model.
- **R2** Accuracy, against true rays through every drawn wood triangle and leaf outline, for a 0.4 m target, 600 sight lines and at least 48 rays each, at the default field size: agreement on "at least half visible" of 96 % or more on silver birch, 94 % or more on Oregon white oak and 92 % or more on Norway spruce, with mean error on the visible share no worse than 0.05, 0.08 and 0.10. Scots pine is measured and given a bar the same way before the code is tuned. Two more species that nothing was tuned on are reported as well. The truth test is kept as a repeatable script, with a smaller version in the ordinary tests.
- **R3** Speed, measured in Node on the owner's desktop: at the default settings a query costs no more than 1.5 microseconds on birch and oak and 3.5 on Norway spruce, averaged over the same sight lines. A line that misses the tree's bounds is rejected first, and its cost is reported separately. The builder looks for further speed (see Decision Context) and keeps what measurements support.
- **R4** The answer follows the season the tree is drawn in: a bare winter crown hides only with its wood. The field itself does not do this today (measured below).
- **R5** A leaf hides by its real mean silhouette, computed from its outline and shape, never by a constant per species.
- **R6** Placed trees: one helper takes an instance's position, rotation and uniform scale and answers for a world-space eye and target; another answers for a line through several trees by multiplying their answers. Both allocate nothing.
- **R6b** (parent chat, 23 Dec 2026, after the owner asked whether many trees are the integrating engine's problem; three.js has no spatial lookup of its own.) A small forest object takes many placed trees, keeps them in a flat ground grid and answers `visible(eye, target, radius)` for the stand, visiting only the trees whose bounds the line meets, multiplying their answers and stopping once the result is practically 0. It allocates nothing per query. The trees met are also offered through a plain visitor, for an engine with its own spatial structure. Finding the trees costs no more than 2.5 us at 10,000 trees for a 100 m line; the grid finds exactly the trees a flat list finds, tested on random stands of mixed sizes; the full query is reported at 1,000 and 10,000 trees for 30 m and 100 m lines. Trees are static, and the docs say what a rebuild costs. Multiplying overlapping crowns is checked against true rays with at least two overlapping trees and reported. The host's prototype: a flat list takes 20 us at 1,000 trees and 184 us at 10,000; a grid 1.2 and 1.4 us, and 1.8 us at 100,000, and both find the same trees.
- **R7** Bad input (no structure, no field, a non-finite point, a non-uniform scale) fails with a named error when the object is made or the instance is set, never silently.
- **R8** The entry has its own size ceiling in `scripts/artifact-budgets.json`; `three.js` and the Wasm do not grow for it. If something must be added to the Wasm to meet R4 or R5, the builder stops and asks.
- **R9** The README, `docs/field-package.md` and the landing or details page show it with a short three.js example that a test runs. They say plainly that wind is not included and that a cut tree needs a new sight object.
- **R10** (parent chat, 23 Dec 2026, after the owner asked for games that use only the branching structure and put their own foliage on it, which the first user does today; so this is the main case.) The sight object takes the wood and, separately, what hides like leaves: our drawn leaves and flowers, or the game's own, through the same density and code. Own foliage is plain arrays in tree space: a position, a mean silhouette area and a radius a piece; a piece larger than a cell spreads over the cells it covers. A helper measures one piece from its mesh, with an optional alpha mask, with the code that measures our leaves, and places it by instance matrices. Neither needs three.js, and nothing requires building our leaves. Wood only is said explicitly (`leaves: "none"`); leaving leaves out stays a named error. Tested on an oak whose twigs carry crossed and single alpha-masked cards against true rays, at several card sizes; the bar, set from the first measurement (97 to 98 % / 0.026 to 0.033 for cards of 0.5 to 1 m) before any tuning, is **94 % agreement and a mean error no worse than 0.05**. The README's example is this case.

## Boundaries

- Built in parallel with 0.6.0 and merged only after the 0.6.0 pull request. It is not part of 0.6.0.
- No GPU version, no wind, no other trees' shadows, no pathfinding, no Unreal version.
- The generator's output does not change.
- No species branch and no per-species tuning.

## Decision Context

Measured by the host on 23 Dec 2026 with the scripts `/home/daniel/.cache/telperion-los/bench.mjs`, `fast.mjs` and `season.mjs` (outside the repository; the builder moves what is worth keeping into it). They import a built package from another worktree, so change that path. They are prototypes: rewrite, do not copy (AGENTS.md).

Field of 64 cells a side, 600 sight lines, 48 rays of truth each:

| Method | Birch agrees / error / time | Norway spruce agrees / error / time |
|---|---|---|
| Any filled cell blocks | 78 % / 0.268 / 0.6 us | 82 % / 0.218 / 1.3 us |
| Leaf density, wood from the field | 89 % / 0.141 / 0.9 us | 89 % / 0.154 / 1.3 us |
| Leaf density + wood segments of 5 cm and up, plain code | 98 % / 0.068 / 5.8 us | 92 % / 0.103 / 19.4 us |
| The same, flat arrays | 98 % / 0.068 / 1.0 us | 92 % / 0.103 / 2.7 us |
| **The same, wood covers part of the target's cone** | **98 % / 0.041 / 1.1 us** | **92 % / 0.094 / 3.2 us** |
| Cone plus 4 leaf rays | 98 % / 0.039 / 3.9 us | 93 % / 0.067 / 12.3 us |

The run was stopped by its time limit before Scots pine finished, so pine has no figure from the fast version. The oak rows seen were in line with 94 to 95 % agreement.

- **The method.** Walk the leaf density along the line and take exp(-sum of density times length); multiply by what the thick wood leaves open. For wood, take the closest approach of the line to each segment, and compare the limb's width with the width of the target's cone at that point. Take the worst limb: multiplying limbs counts neighbouring segments of the same limb twice and dropped birch to 93 %.
- **What did not pay.** Wood down to 2.5 cm costs 2 to 6 times as much for no gain in agreement. 128 cells a side is 8 times the memory; it helped spruce only with more rays and hurt birch. 32 cells a side (32 KB) is good enough for birch at 96 % but not for spruce at 85 %.
- **Storage.** One byte per cell, as the square root of the density over its peak, lost nothing measurable: 256 KB per model at 64 cells.
- **Leaves.** Mean silhouette over leaf area measured 0.45 for birch, 0.50 for the oak, 0.145 for the spruce shoot and 0.26 for Scots pine. Half the area is right only for a flat leaf.
- **Season, tested.** The field counts leaves without the season. For silver birch the field held 53,096 to 56,396 leaves at every display phase from 0.1 to 0.97, while the drawn leaves went 0, 13,423, 38,417, 6,990, 0, 0. So R4 needs a scale from what is really drawn. In these scripts the density was scaled to the drawn leaves' total silhouette, which gives 0 in winter without further work. Whether an even scale is close enough half way through leaf fall is unknown; test it.
- **Ideas for more speed, untested.** Group the wood in a small hierarchy or coarse grid so that a line looks only at the wood near it (most of the spruce's time is its 205 segments); clip to the crown's real bounds; skip empty blocks of cells; try both orders of wood and leaves.
- **Inputs that exist.** `engine.build(family, { structure: true, field: { n } })` in the published 0.5.0 gives the segments and the leaf counts. The leaf count is taken before the crown cull.
- **Timing noise.** Other builds were using the machine during these runs. Take the bars in R3 on a quiet machine, and report the load with the figure.

- **Scots pine's bar, set before the code was written (R2).** The host's method (cone, worst limb, 5 cm, 64 cells) scored against a rewritten truth test on 23 Dec 2026: birch 96 to 97 % / 0.042 at 48 rays, which repeats the host's own figures, oak 96 % / 0.051, spruce 92 % / 0.089, pine 94 % / 0.064. With 192 rays, which halve the truth's own sampling noise, pine is 95 % / 0.052. The other bars sit 1 to 2 points and about 0.01 inside their first measurement, so pine's bar is **93 % agreement and a mean error no worse than 0.07**. The two species nothing is tuned on are fixed now as European beech and weeping willow.

- **The density comes from the drawn leaves, not from the field (parent chat, 23 Dec 2026).** Each leaf the build returned adds its own silhouette to the grid at its own place. That follows the season exactly, through leaf fall too, so no even scale is needed; it needs no second grow, and the grid fits the crown. Since no field is read, R7's two refusals are "no structure" and "no foliage", and the entry is `telperion/sight`, not under `field`.
- **Flowers and fruit count too (parent chat, 23 Dec 2026).** Leaving them out was an omission: Yoshino cherry is drawn in bloom by default, with 131,975 florets and 2,525 leaves. They go into the same density by their own mesh's mean silhouette and into the truth test. The cherry's bar, set from its first measurement (94.2 % / 0.044 with 192 rays) and before any tuning on it, is **92 % agreement and a mean error no worse than 0.06**.
- **As many cells as a cube of 64, over the crown's own box.** A tall narrow crown left most of a 64-cell cube empty; the same memory over its box gives Norway spruce smaller cells. Over seven grid sizes near the default, so that no lucky alignment decides, it moved spruce from 92.0 % / 0.092 to 94.2 % / 0.087 and left the others within half a point.
- **Thin wood counts as density.** Wood under 5 cm of radius goes into the grid by a quarter of its surface, which costs a query nothing and is what a bare crown's twigs hide.

- **R9's places (parent chat, 23 Dec 2026).** The page is `docs/sight.md`, since `docs/field-package.md` is about the field and none is used. The repository's site is only the Studio app, so the details page for Three.js users is `packages/three/README.md`.
- **On hold (owner, 23 Dec 2026: "let's hold los until we have that clean").** It waits for detail steps and leaf swapping in the Three.js package, so that the function reads the tree's own leaves, `tree.visible(eye, target)`. R10's own foliage was also to become one call that takes the instanced mesh a game already draws, because passing it by hand is "overly complicated" (owner). What works, what does not and the test load for later are in RESULT.md.
- **Result.** On the branch every bar is met, own cards up to 2 m and past their bar's error at 3 m: the table is in `.flow/evidence/a-game-can-ask-how-much-of-a-target-a-tree-hides/RESULT.md`.

## Open Questions

None for the owner. Names and the exact entry are the builder's to propose in the pull request.
