---
id: headless-stills-say-what-they-left-out-and-look-where-told
title: Headless stills say what they left out and look where told
---

## Goal

A person or agent checking a tree with `examples/headless.rs` can point the camera at a place on a limb, and is told when the picture leaves wood out. The pine build (#318) lost about 50 minutes to these two gaps: missing Telperion limbs looked like a thinner tree and were found by eye.

## Acceptance Criteria

- **R1:** `headless` takes an eye and a target point, and draws from there. Without them its views are unchanged.
- **R2:** `headless` prints how much wood the curve budget left out or coarsened (`CurveReport`'s scale and overrun) and exits non-zero on an overrun, naming the tree and the amount. Proven by a budget lowered on purpose, then restored.
- **R3:** The C++ harness prints the margin beside each bar it checks, so a check that passes by a hair is visible before it fails.
- **R4:** `docs/gpu-tests.md` names the new arguments where it describes stills.

## Boundaries

- No change to any tree, budget, bar or default view.
- No new example program.

## Decision Context

- Set by the host from the pine friction report (entries 2, 3 and 10) under AGENTS.md, "Friction reports".
- Not checked by the host: whether the shipped renderers report an overrun to their caller. If they do not, the builder says so and does not add it here.

## Open Questions

None.
