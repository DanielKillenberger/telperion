---
id: a-spruce-s-trunk-stays-straight-among-its-neighbours
title: "A spruce's trunk stays straight among its neighbours"
---

## Goal

A Norway spruce has one nearly straight trunk to its tip, alone or in a stand. Today one in the landscape page's valley zigzags in its upper half: straight pieces about a year's growth long, meeting at sharp corners. Owner, 25 Dec 2026, with a screenshot: "i saw this in the landscape scene. Looks broken?"

## What is known, and how

- The screenshot shows turns of far more than 30 degrees between one piece and the next, by eye. The page plants the shipped preset with its own seeds and ages and grows it beside its neighbours' crowns (`apps/landscape/landscape-growth.ts`).
- Measured by the host on 25 Dec 2026 with npm 0.6.0: spruces standing alone, the path from the root to the highest node, sampled every 0.4 m. Largest turn between two pieces, mean over the seeds:

| Age | Seeds | Shipped | wanderRadPerM .095 and wanderHi .22 (the values before 0.6.0) | no wander | whorlStrength 1 (before 0.6.0) |
|---|---|---|---|---|---|
| 15 | 8 | 8.0 | 2.5 | 0.3 | 4.5 |
| 30 | 10 | 17.5 | 13.6 | 13.0 | 10.5 |
| 50 | 8 | 23.8, worst seed 33 | 19.6 | 19.9 | 14.6 |
| 80 | 8 | 24.9, worst seed 33 | 22.7 | 21.1 | 15.5 |

- So even alone some trunks bend visibly, the 0.6.0 values made it worse, and something other than the wander bends old ones.
- The cause, found 25 Dec 2026 (`.flow/evidence/a-spruce-s-trunk-stays-straight-among-its-neighbours/CAUSE.md`): the grower turned a year's shoot in one step, turning rate times length. For a vigorous spruce leader that product is over 2, so it swung past the vertical and back every year.
- The host's two guesses were both wrong. The leader does not turn towards the light its neighbours leave: without neighbours the mean turn is the same 16.4 degrees. It does not die in shade either: the trunk is the first axis to its last shoot. So the valley is no worse on average; neighbours only raise its worst tree from 34 to 57 degrees.
- Pine, birch, oak and beech do not do this: their product stays under about 1. They bend through forks and wander.

## Acceptance Criteria

- **R1:** The owner's tree is found: every spruce of the valley is grown with its neighbours as the page grows it, natively or in the page, and its trunk measured as above. The table names the worst trees, and the cause is named from runs that switch one thing off at a time.
- **R2:** A test grows a small stand of spruces, red on master, and fails when a trunk turns more than a bar the builder proposes from photographs or a published figure for Norway spruce. Proposed by the host until then: no turn over 12 degrees below the top metre, and no lean over 8.
- **R3:** All spruces of the valley, and ten seeds alone at 15, 30, 50 and 80 years, are inside the bar.
- **R4:** The cure is a botanical cause in the grower, such as a conifer's leader righting itself every year through compression wood, or a taken-over leader straightening, and it acts by degree on every species. No smoothing of the finished trunk and no species branch. A preset value may change only together with that.
- **R5:** The accepted spruce (seed 42, 28 to 30 years) still looks like the accepted pictures: fullness, drooping branches, soft outline. The other ten accepted species are drawn before and after, and keep their looks; birch, oak, beech and pine keep the bends that suit them.
- **R6:** Large pictures for the owner: the found tree before and after from the same place in the valley, and the accepted spruce before and after. The landscape page passes its live check.

## Boundaries

- A trunk that is perfectly straight on every seed is not the aim; a tree that looks too regular fails too.
- Our renderers are untouched.

## Decision Context

- 25 Dec 2026, host: started at once and before other 1.0 work on looks, because the fault is on the live page and in 0.6.0. Whether it goes out as 0.6.1 is decided when the fix stands.

- 25 Dec 2026, host, on the builder's measurements: the shoot follows the exact course of a steady pull (righting, light, weight and wander together), on every axis of every species, and a hesitating bud's crook is where that course begins. No preset value changes.
- 25 Dec 2026, host: the bar is 8 degrees of turn between 0.4 m pieces, 8 degrees of lean and 3 cm/m of bow on any 4 m, below the top metre. The bow is class D of the German roundwood agreement; the two eights are judgment, since no published lean could be read.
- 26 Dec 2026, owner: the pictures are accepted, and this change goes out as 0.6.1 ("Yes, merge and publish 0.6.1").
- 26 Dec 2026, host: a test that rests on one tree takes another seed where the property holds about as often as on master, and a lowered bar where one tree alone had met it. Both kinds are counted in `RESULT.md`.

## Open Questions

None.

## Friction

Five entries, in the evidence folder's `FRICTION.md`:

- `headless` was queued with arguments it does not take, and said so after 8 minutes of waiting: proposed, a `--check` that parses and exits.
- No public call gives a `GrowthSession`'s skeleton, so measuring trunks took a temporary probe: proposed, one line in a spec that next measures form.
- A shared picture job waited behind a job that held the card and did not use it: settled by the queue's ranks (#382) for the most part, no change.
- A dozen tests check a property on one chosen seed, so each change of growth breaks some, about 2 hours here: proposed as its own spec, such tests count the property over a few seeds.
- `telperion-heavy --minutes` without a card flag is refused in one line that a detached start hides: proposed, one line in `docs/heavy-queue.md`.
