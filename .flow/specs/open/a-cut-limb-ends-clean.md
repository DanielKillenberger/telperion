---
id: a-cut-limb-ends-clean
title: A cut limb ends clean
after: [a-spruce-s-trunk-stays-straight-among-its-neighbours]
---

## Goal

Where a limb is cut, nothing is drawn past the cut face, and no bare twig stub is left on a limb that lost all its leaves to the cut.

Both faults were found on 26 Dec 2026 while the straight-spruce fix ran the cut tests on more seeds. Both are on master too, so neither comes from that fix.

## What was measured (builder of the straight-spruce fix, not yet repeated)

| Fault | master | with the straight-spruce fix |
|---|---|---|
| A side twig at a cut end starts up to 1 cm past the cut face | 9 of 96 cuts | 13 of 96 cuts |
| A limb that loses all its leaves keeps a bare twig stub, up to 0.5 m long | 33 of 142 limbs | 13 of 141 limbs |

The builder's reading of the first: the surface builder puts the twig's foot half the limb's radius out along the twig. The cause of the second is unknown. The seeds are in the straight-spruce fix's RESULT.md.

## Acceptance Criteria

- **R1:** Each fault is reproduced as a test that fails on the base, on the seeds recorded, before anything is changed. The cause of each is named from a run.
- **R2:** Over the same 96 cuts, no drawn point of a side twig lies past the cut face by more than the tolerance the cut face itself has.
- **R3:** Over the same 142 limbs, no limb without leaves keeps a bare twig stub. If a real pruned limb would keep one, the builder says so with a source and stops for the host.
- **R4:** An uncut tree is byte-identical to the base.

## Boundaries

- No change to how a tree grows, and no new parameter.
- No tolerance is widened to make a cut pass.

## Decision Context

- The straight-spruce fix leaves both alone, because it goes out as 0.6.1 and neither fault is new (host, 26 Dec 2026).

## Open Questions

- Whether the difference between 9 and 13 of 96 is chance. It is within what chance gives at that count, and was not tested further.
