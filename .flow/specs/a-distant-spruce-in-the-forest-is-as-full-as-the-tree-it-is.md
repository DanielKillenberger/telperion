---
id: a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is
title: A distant spruce in the forest is as full as the tree it is
---

## Goal

A spruce 50 to 100 m away in our forest reads as the soft, closed tree it is up close, not as bare tips and streaks with sky through the crown. The same holds for every other species.

## What was measured, 25 Dec 2026

The accepted Norway spruce, 30 years, forest renderer, 1920 x 1080, normal lens. Estimates of the covered area from pictures, against every shoot at its finest step:

| | Master 974b2bd9f | Leaf stack 75197cb0e | Leaf stack, every shoot kept at the same coarsest step |
|---|--:|--:|--:|
| 50 m, sun behind / ahead | 1.00 / 1.03 | 0.95 / 0.98 | 0.99 / 1.01 |
| 100 m, sun behind / ahead | 0.81 / 0.82 | 0.77 / 0.77 | 0.97 / 0.99 |

- At 100 m the forest draws 3,648 pieces for 37,071 shoots. The gap comes from the shoots it leaves out and how it widens the ones it keeps, not from the shoots' steps.
- At 50 m the area is right but the look is not: shoots read as single strokes. 11,122 pieces are drawn, all at step 1.
- At 25 m only four trees at a time get full treatment; those behind are visibly coarser and brighter green.
- Pictures: `/var/tmp/finish-prs/look-distance/` with `index.json`; the still program is in `/var/tmp/finish-prs/shot-new` (throwaway).
- three.js already uses another rule for far crowns: groups of shoots by the size of their box, with a width solved so that the crown covers what the full one covers (#354). It measured 100 to 103 % from 85 to 416 m.

## Acceptance Criteria

- **R1** The cause is shown first, at 50 and at 100 m: what is left out, where, and why the kept pieces read as strokes. Whether the core's rule from #354 can serve this renderer too is answered from a trial, before a second rule is written.
- **R2** Spruce, Scots pine, silver birch, European beech and Oregon white oak at 25, 50, 100 and 200 m cover 0.95 to 1.05 of full detail, sun behind and ahead, measured by a kept test that fails on the base.
- **R3** Large pictures of the same views beside full detail, looked at by the builder and by the host: no bare tips, no streaks, no sky where the full tree has none.
- **R4** The 1,024-tree flight is no slower than its base by more than 5 %, and its card memory grows by no more than 10 %. If looks and cost cannot both be met, the host gets the measured choices.
- **R5** Walking from 200 m to 15 m shows no jump.
- **R6** Brightness against full detail is reported at every distance. Curing it is not part of this unless it falls out.

## Boundaries

- No stand-ins or pictures of trees, no species branch, no artificial limit.
- Built on the leaf stack and merged after it.

## Decision Context

- Host, 25 Dec 2026: the fault is on master too, so the leaf stack need not wait for it. It matters for our own renderer inside three.js, the landscape page and the film.
- **One rule, the core's (builder, 25 Dec 2026).** The trial for R1 showed that #354's groups close the crown at 100 m with about as many pieces. The core now hands out one crown's groups at doubling sizes (`crown_levels`), each lying in one of the next, and the forest stores them. Its own 30 % sample, joining and enlargement are deleted.
- **Groups stand for the twigs that are not drawn.** A far tree draws no wood under 14 mm in radius. On a birch that is 7 % of the cover, so each size is solved to the crown with all its wood. Near by, where a full tree draws its twigs a pixel wide at least, a tree without its full mesh has its groups that much larger, by a number the core solves per tree.
- **One crown while detail glides in.** The full mesh holds the same groups as the far crown, so they open into their leaves in place. Drawing both crowns at smaller scale, as before, covered 0.72 to 0.89 half way.
- **Only the far page holds the widest groups.** It draws the tree until those have long split, so a tree whose detail begins while it is still tiny does not change (review round 2).
- **A group takes only part of the sun behind it.** One leaf in the place of several cannot shade itself, which left birch and oak 20 to 37 % too bright against the sun. The core's share for that, which three.js already used, now reaches the forest through the same shader function (host, 25 Dec 2026: build it if it is one value per group).
- **Some single distances stay further from full detail than on master.** Against the sun these are the birch at 50 to 200 m, the oak at 100 and 200 m and the beech at 100 m. The host accepts them (25 Dec 2026), because no species' worst value from 50 to 200 m is further off than master's.
- **One exception, accepted by the host (25 Dec 2026): the spruce of 0.6.0 at 50 m against the sun.** It is at .840 of full detail's brightness, where master is at .888 and master's worst, at 50 m with the sun behind, is 1.149. The share of the sun a group lets through makes 2 of the 5 points; the cause of the rest is unknown. The needles' lean that three.js draws since 0.6.0 is the candidate, not tried here. The test's bar of .8 to 1.2 stays.
- The twigs' colour in a group and the brightness at 25 m without a near place go to a follow-up spec, which the host files.
- **Cover is measured on black trees at the full screen.** The first test's crop changed which trees count as near, and a bright leaf counted as part sky (review round 1).
- **A tree is packed off the render thread.** Solving takes 0.05 to 0.25 s a tree. The Landscape workers pack a year after its growth steps, so no tree waits for another's pack, and a year that the next soon replaces is solved on fewer samples.
- **What it costs.** The flight is 12.7 % faster on average and holds 3.9 % more memory, but its two lightest views take 21 and 32 % longer. The Landscape valley grows in 61 s instead of 49 s.
- **Result.** `.flow/evidence/a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is/RESULT.md`.

## Friction

- Waiting for the card, about two hours: nothing to change, timing needs the card alone.
- A background job ended at its time limit (20 minutes): the builder's own setting.
- The leaf stack was squashed into master under this branch (30 minutes): a branch on a stack goes onto master as one commit of its own.
- Uncommitted work lost to `git checkout <file>` (15 minutes): the builder's own slip.
- The Landscape valley's growing time was measured last (two hours): proposed as a line in `docs/gpu-tests.md`, for the host to decide.
- The first cover test measured another view than the forest draws (three hours): the builder's own error, cured by drawing the real screen.

## Open Questions

None.
