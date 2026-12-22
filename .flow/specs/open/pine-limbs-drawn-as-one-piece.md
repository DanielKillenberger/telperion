---
id: pine-limbs-drawn-as-one-piece
title: Pine limbs drawn as one piece
---

# Pine limbs drawn as one piece

## Goal

A limb looks like one continuous branch from close up. Owner, 22 Dec 2026, with a Studio picture of the Scots pine: "found a bug with the scots pine what is this about?" Several limbs there are drawn as a row of straight sleeves, each stepping out over the next with an open edge at the joint. Limbs beside them are smooth.

## Findings (host, 22 Dec 2026, on master 5b27c9cec)

- Not reproduced yet. Species is Scots pine; seed, age, wind and tool are unknown. The owner was also using Push branches that day.
- Refuted: that the path rule in `crates/telperion-core/src/pipeline/surface/paths.rs` cuts these limbs. That rule (from #299, "one tangent cannot follow two adjacent straight chords") starts a new tube at each joint of a leaf-bearing stretch. A probe on the default Scots pine at seeds 1, 7 and 42 found no such cut on wood of 5 mm radius or more.
- The same probe found 791 to 982 such cuts of up to 12 mm radius on the Oregon white oak, and 244 to 288 on the beech of about 5 mm. Whether they show is unknown.
- Candidates, unchecked: the GPU surfacing (`curve_walk.wgsl`, `curve_emit.wgsl`), the close-up subdivision from #311, a pose applied piece by piece along a limb (`wind.wgsl`, `flex_twig`, whose twig bend starts at a limb's core radius), another age or an edited parameter.

## Acceptance Criteria

- **R1** The fault is reproduced in a picture, with species, seed, age, wind and tool stated, and its cause is named from a run.
- **R2** A test fails on the base because of that cause and passes with the fix.
- **R3** The same view is smooth: no step, open edge or gap along any limb, at rest, in wind and while pushed.
- **R4** The oak and beech cuts are looked at up close. If they show as steps, the same fix covers them; if not, a picture says so.
- **R5** All shipped species are checked up close for the same fault. Frame time and vertex count are stated before and after.

## Boundaries

- No species branch. No smoothing that hides the step instead of removing its cause.
- Bark relief belongs to `bark-relief-that-is-clean-close-and-lasts-with-distance`; how far limbs bend belongs to `pushing-moves-branches-not-only-twigs`.

## Decision Context

- Owner, 22 Dec 2026: "pls address all these issues in parallel".

## Open Questions

- None.
