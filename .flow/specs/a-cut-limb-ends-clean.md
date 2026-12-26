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

- **Measured again after #392** (builder, 26 Dec 2026; `.flow/evidence/a-cut-limb-ends-clean/RESULT.md`). The first fault stands: 9 of 96 cuts. The second is not in the drawn tree, on master either: the check read the cut's record, and a limb without leaves draws no twig (0 of 782 limbs). So R1 has no failing test for it; a test on the drawn tree now holds R3.
- **The first fault has a second form** (builder). A twig that leans forward grew out of the middle of the face. Goal and picture ask for a clear face, so both forms are fixed at their one cause: a twig stood on the limb's last joint, which on a cut limb is the face.
- **Two radii behind the face** (builder). A twig leaving at 27° or more then comes out of the bark. Side limbs of the tree's own keep their place, since moving them would change the grown tree.
- **The cut takes the twigs where they are now drawn** (builder; review round 1 asked to keep what master's cut took). A cut must take what the committed year draws inside it. Taking twigs by their old place would need a second layout of the same twigs, and would leave some drawn in the cut or remove some drawn outside it. So a cut tree keeps a little more, as measured in RESULT.md. How a tree grows is untouched: no growth rule changed, and an uncut tree is byte for byte the same.
- **The pick reads joints where they stand** (review round 1). It spaced a limb's joints evenly, so with the new joint a second cut on a limb landed off the click, 12 mm in the test. It was already so where a side bud set a joint.

## Open Questions

None.
