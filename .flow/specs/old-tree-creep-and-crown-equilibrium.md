---
id: old-tree-creep-and-crown-equilibrium
title: Keep mature branches in equilibrium and sustain the upper crown
after: [fn-387-020-live-harness-polish-and-living]
---

## Goal

A mature tree should retain its architecture as its growth slows. The owner
reported droop and an exposed spruce leader in Studio at age 250.

## Acceptance Criteria

- R1. At ages 80 and 250 on spruce seeds 1 and 42, substantial leafy
  primaries reach 85% of height. A minority slope below −60°. No pooled
  primary tips or below-ground wood. [inferred] Measure primary wood of at
  least one metre by insertion height and chord pitch, with median above −45°.
- R2. Preserve age-80 stature and live crowns on spruce, oak, birch, beech
  and palm, plus Ordinary, Telperion and Laurelin. At 250 the palm stands upright and the beech retains foliage.
- R3. Preserve repeatability, blend continuity, carbon balance and elastic
  seasonal deflection. Compare native before and after stills at seed 42.
- R4. The host requested a slender conical spruce after the shared-credit
  trial. At 250 use a 4–8 m woody radius on both seeds, with shorter reach
  in the top fifth. Check age-40 foliage width on the fn9 profile.

## Boundaries

One growth cycle, continuous traits, no species checks or age cutoffs.
No changes to presets, renderer, sprays, twig realization or packing.

## Decision Context

On efa323d19 the seed-42 spruce grew to 43.13 m. At 250 its highest
substantial primary attached at 32.67 m and median pitch reached −68.91°.
All 64 later primary apices retired below break-even. The palm's committed
tip fell to −5.49 m. The host selected finite creep, separate lateral
differentiation and correction of tip economics. Main Codex gpt-6.3-astra
high implements and reviews per owner routing.

The generator carries a three-component delayed rotation per section
(12 bytes). Each year closes 12% of the remaining rotation toward the
current moment's equilibrium. A smooth primary-thickening response keeps
stiff stems upright, and a lateral's inclination drives postural lift.
Whorl and planarity queries use branch order times the branch step,
leaving apex age in control of vigour.

The first trial kept buds alive at operating cost but produced a sparse
upper crown and a wide skirt. The host selected the same marginal price
for retirement, replacement and extension. Deduct renewal only to the
junction with the leader. The host approved scaling this credit continuously
by apical control after full credit reduced oak height by 23.5%.
Charge full maintenance, lower-crown clearance
penalty and renewal beyond that junction. Keep actual carbon costs in
the solver. Refresh only the affected date-palm identity fixture under
the host's Generator evolution approval.

Even partial credit produced 22 m lower branches. The host approved
quadratic apical control on the renewal credit through the actual bud
insertion, and continuous hydraulic attenuation of lateral elongation on
the unshared path. Keep the leader and weakly dominant axes unaffected by
that attenuation. These are changes to potential growth. No hard limit
on reach, age or branch count applies.

The standalone fn9 age-40 width check already fails on efa323d19 at
9.85, 9.78 and 10.05 m for seeds 1, 7 and 42 (upper target 9.144 m).
Do not change the target or preset to hide this independent discrepancy.


## Evidence

[Measurements and native stills](../evidence/old-tree-creep-and-crown-equilibrium/RESULT.md)
cover both seeds and all presets at age 80. Compare the age-250 seed-42
[before.png](../evidence/old-tree-creep-and-crown-equilibrium/before.png)
and [after.png](../evidence/old-tree-creep-and-crown-equilibrium/after.png).

## Friction

On 13 Dec the first narrow check waited over 30 seconds, the guards and
render over two minutes and a probe 16 minutes behind other builds.
The continuation encountered two more waits of at least 40 seconds.
Stagger queued builds and release idle server reservations locally.
The complete archive includes the fn9, fn19 and fn34 fixtures missing
from a partial copy. Use the current test source and registered filter
`old_tree` to avoid zero-test runs, and literal log paths for shell checks.
Review lock permissions and slow attachment calls are local setup
issues. Keep execution in the builder queue if reviewers lack write access.

## Review

The restart preserved the first review's fixes but no complete review
line. All three returning lenses verified the prior contact, shade,
stature and crown checks. The reviewer sandboxes could not acquire the
queue lock, so review was static. All builds and tests ran in the
builder's queue.

Flow-Review: 1bbdcaf9b6b5ce015dc697778b056a13899b216b NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=same lenses=3/3 declined=-

Flow-Review: 99d315305454e0d44173d0f204af442f167d596a SHIP round=3 by=openai/gpt-6.3-astra family=same lenses=1/1 declined=-
