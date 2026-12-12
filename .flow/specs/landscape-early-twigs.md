---
id: landscape-early-twigs
title: Show fine shoots earlier during landscape approaches
after: [landscape-free-look]
---

## Goal

The operator asked to refine twigs earlier in the same integration PR. At `b82c63cc5` the live 64-tree jump from the opening to Creekside took 1.76 s for 14 uploads. Only four Heroes showed after half a second. Two queued refinements lost to earlier coarse work. At 65 px/m, eight streamed shoots missed 70 of 400 tested rows.

## Acceptance criteria

- Move the landscape Hero line from 380 to 220 normalized pixels and keep 16 slots. Check the prewarm and approach path. Prioritize ready sessions over unrelated queued years without changing ownership, annual order or reset behavior.
- Space decodes by at least 45 ms with one at most per frame. Compare the same live camera jump and verify the 256-tree growth and motion run.
- Bring resolved fine shoots into coverage earlier without extra distant coarse work. Verify the eight-tree approach, zero prewarm shadow changes and zero stopped MAD. Rebuild browser Wasm.
- Review independently and run the full workspace gate before PR. Leave merge to the coordinator.

## Decision Context

The streamed policy already requests at half the Hero line and begins showing detail at 55%. Reuse that lead and the 0.8 s predictive query. Only a mature tree requests refinement. Only a worker's current job is beyond reordering.

| Normalized pixels | Request | Begin detail | Full detail |
|---|---:|---:|---:|
| Before | 190 | 209 | 475 |
| Landscape | 110 | 121 | 275 |
