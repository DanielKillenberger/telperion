---
id: the-drawing-tests-grow-each-bare-birch-once
title: The drawing tests grow each bare birch once
---

## Goal

Reduce processor time spent repeating identical setup and reductions inside the drawing tests while preserving everything they prove.

## Acceptance Criteria

- Measure the existing bare birch walk and detail glide tests independently before and after. Record processor and elapsed time, peak memory, repeated work removed and remaining costs. Keep changes with demonstrated benefit only.
- Grow each of the 24 original birches once, with separate whole and thinned draws. Verify identical inputs to each draw and all measured outputs against the original. Compute the invariant glide denominator once per identical pair of images. Preserve all seeds, phase and detail settings, views, draw order, isolation, thresholds and assertions.
- Run the unchanged drawing gate and report its actual result. No release claim. A local improvement alone does not establish that other branches pass.

## Boundaries

Test-only changes. No gate configuration, deadline, budget, key or receipt edits. No skipping draws or reducing sample sizes. No production changes or cross-test cache.

## Decision Context

31 Dec 2026. #615 passed all 775 assertions but used 1,027 of 1,020 processor seconds. Its new collider routine has no identified drawing-test caller. The bare birch test took 34.2 elapsed seconds and constructs two subjects from identical families per seed. Glide took 56.6 seconds and repeats the near-to-bare reduction for every blend. The avoidable cost is unknown. Astra measures and implements. Opus checks outcome and proof preservation.

## Result

The [matched trials](../evidence/the-drawing-tests-grow-each-bare-birch-once/RESULT.md)
found 24 duplicate growths and 80 repeated reductions. The host kept both
changes on the measured cost of those operations. Whole-test timing ranges
overlap. The unchanged gate passed 775 tests at 759 of 1,020 processor seconds.
This run establishes no result for #615.

## Independent QA

Opus 5.6 passed `8be4ca2e0e276dac1b048620a5c68db4ed1b3ada` after checking
all 14 gate parts. The tests preserve the original proof. QA found no blockers.

## Friction

The original glide passed in 35.82 seconds at 1,577,456 KiB peak RSS.
The timing harness then stopped because it applied GitHub’s 1 GiB limit.
The host accepted reporting both that limit and the local drawing gate’s
4 GiB default separately. Both limits remain unchanged.
