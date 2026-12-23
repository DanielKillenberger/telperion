# Next step

Paused 23 Dec 2026, 17:55, at the owner's request (desktop overloaded). Go on when the host says #338 has merged.

## Where it stands

Pull request A (core steps, `buildThreeSteps`, tests, README) is not open yet. Built: the core rule, the Wasm crossing, `packages/three/steps.ts`, its vitest file, the picture test. Not run on the last code: vitest, the gate, CI.

## What was found about brightness

- A tree drawn needle by needle from afar is itself wrong against the sun. A needle is a tenth of a pixel wide and the card reads its normal past its edge. The spruce at 200 m comes out 2.7 times too bright and the pine at 100 m 3.2 times; both settle only when drawn 64 to 128 times as sharp. The bar "within 10 % of full detail" therefore needs the sharp tree as its reference. **Tell the host this, with the table, and ask whether they agree.**
- Pieces of flat leaves were too dark with the sun and too bright against it because their shading normals were wrong: the leaf's fold was stretched with the group. Now a piece is never folded deeper than its leaf, and it lies as the group's largest leaf lies.
- Grown trees on the RTX 3080, the step in its own pixels against the sharp tree, with / against the sun, coarsest step first:

| Age 40 | With | Against | Cover |
|---|---|---|---|
| Norway spruce, 1.6 / 0.8 m | 1.02 / 0.98 | 1.01 / 1.06 | 0.977 / 0.996 |
| Yoshino cherry, 0.8 / 0.4 m | 0.93 / 0.91 | 1.07 / 1.05 | 1.014 / 1.003 |
| Silver birch, 1.6 / 0.8 m | 0.94 / 0.93 | **1.27 / 1.25** | 0.975 / 0.976 |
| Oregon white oak, 0.8 / 0.4 m | 0.96 / 0.96 | **1.22 / 1.15** | 1.037 / 1.033 |
| Scots pine, 0.8 / 0.4 m | 0.95 / 0.95 | **1.25 / 1.24** | 1.006 / 0.994 |

Height and outline hold for all of them. With both drawn sharp, one side, young trees: birch 0.92 / 1.08, pine 1.06 / 1.09, cherry 0.87 / 0.96. So most of the birch's and pine's excess is the same pixel fault in the step's own thin triangles. The oak at 12 is 0.99 / 1.34 even when sharp, and 1.01 / 1.22 with no shadow offset, so there the light through the crown is part of it. Still open.
- The cherry at 8 misses its top by 3 of 98 pixels (bar: 2) since the fold limit.

## Then, in this order

1. Take in master once, with #338. Its layout: `color` three parts (wood its vertex's own, leaves and flowers the placement's `instanceColor`); `aShade` four unorm8 (hidden sky, kind 0 / 128 / 255, hue number, brightness number), copied from the kept leaf and never numbered again; `aAlong` one float on flowers (0 base, 1 tip, 2 fruit skin; 0 for others in a shared mesh; left out without flowers). Copy each attribute by its own item size.
2. The oak against the sun, then the cherry's top; measure all five on the card (`trial/steps.mjs`, `trial/probe.mjs`), two species a run.
3. Check that the picture test is short enough for CI on the software renderer: the sapling took 77 s to 8 minutes under load.
4. README "Many trees", `docs/pipeline.md` "Steps", `CHANGELOG.md`, `docs/gpu-tests.md`: planned, none written yet. `steps.rs` already points at the pipeline section.
5. Spec update of 23 Dec 2026: R2's wording, why this is no stand-in, the bars with brightness, the 12 and 1 pixel defaults and their condition, the light line, the ceilings, the split in A and B.
6. Stills of the five species at 12 pixels for the host; then guards, gate, live check, review, pull request.

## Sizes, for the pull request

`dist/telperion.wasm`: 1,384,537 bytes on master at 705bbb494, 1,426,415 with the steps (3.0 % more). Brotli 427,320 and 443,184 (15.9 KB more), gzip 545,346 and 564,518. Measured before the last small core changes. The ceiling is set to 2,000,000 by the owner's decision; `three.js`'s line belongs to #338.

## Left lying about

The extra worktree `/home/daniel/.cache/telperion-forest-steps` goes when this is done.
