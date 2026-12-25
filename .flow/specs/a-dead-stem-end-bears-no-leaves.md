---
id: a-dead-stem-end-bears-no-leaves
title: A dead stem end bears no leaves
---

## Goal

A stem that has stopped growing for good carries no tuft of leaves at its end. Today every stem end bears a full tuft, living or dead, so shrubs and many-stemmed trees show stray leaves low at the foot, where a real plant has bare wood.

The owner saw it on the frangipani on 24 Dec 2026 ("random leaves at the stem?"). It is one of the ten pilot species.

## What is known, and how

Read on master fc69b38f4:

- `pipeline/foliage/rosette.rs`, `rosettes`: the bearing ends are `tree.stem_apices()` plus `tree.branch_crowns`.
- `pipeline/grow/convert.rs`, where `branch_crowns` is filled: a branch tip is taken only if its bud lives or it is still opening (`s.terminal_alive() || pending(i)`) and it was not cut.
- `tree.rs`, `stem_apices`: every stem node that carries no further stem node. It never asks whether the bud lives, and the tree does not record it. `crowns` in `rosette.rs` drops only cut ends.

Seen by the species builder on the MacBook (commit b26fe1de0, `.flow/evidence/pilot-ten/90-foot.jpg`): with `branchRosette` 0 the frangipani's crown goes bare at 10 and at 31 years, while the tufts at the foot stay. Nine parameters were tried and none removes them; only a strong `apicalControl` does, and it empties the crown.

Unknown: whether each of those foot tufts really sits on a dead bud (the builder read this from the code and did not test it); whether a stem end whose bud ended in a flower should keep its leaves until the side shoots below take over, as a real frangipani does; how many library species change.

## Acceptance Criteria

- **R1:** First a test on the unchanged code: grow the frangipani at 31 years over several seeds and list each stem end with whether its bud lives and whether it bears a tuft. The dead ends that bear one are the defect. If the foot tufts turn out to sit on living buds, stop and report, because then the cause is another one.
- **R2:** A stem end bears leaves by the same rule as a branch tip: only while its bud lives or its shoot is still opening. One rule serves both; there is no second copy of it.
- **R3:** A palm with one living stem, a cut leading stem and a tree without tufts are unchanged, to the byte. A cut cane beside the leading stem loses its tuft like any cut branch tip. A palm whose stem has died bears no living fronds, and in a palm with several stems the dead one loses its fronds while the living ones keep theirs.
- **R4:** Leaf bases and the hanging skirt of dead leaves, which stand at the same ends, are decided on purpose and tested: a dead stem may keep what it already carried, but grows nothing new.
- **R5:** Nothing dies within a season, and through the year a stem's tuft follows the same course as a branch tip's. Two steps remain, written down with a table and a picture. In spring the crown passes from an old end to its continuation, and where that gets no share of leaves the tuft goes in one step: for the frangipani 15 of 522 stem ends and 11,576 of 73,376 branch tips over 12 seeds and years 2 to 40, and 336 leaves of the whole tree at seed 3, year 23 (312 on master). At the turn of the year a stem that has died loses its tuft at once: at most the whole tree, 72 leaves to 0 for the Tahitian screwpine, seed 210, year 12.
- **R6:** Pictures, large, before and after, same seed and camera: the frangipani's foot and whole tree for at least three seeds, one fan palm, one date palm, and any library species whose leaf count changes by more than 1 %.
- **R7:** Studio, three.js, Unreal and still pictures read the same ends.

## Boundaries

- No species branch, no height below which leaves are dropped, and no new parameter unless R1 shows that the rule needs one; in that case stop and ask the host.
- The frangipani's own values are not part of this.

## Decision Context

- 24 Dec 2026, host: the cause is a missing question about life, not too many leaves, so the remedy is the rule branch tips already follow and not a filter at the foot.
- 24 Dec 2026, builder: a dead stem keeps its leaf bases, which are wood, and loses its skirt of dead fronds with its living ones. Only a living crown renews the skirt, and the tree records no year of death, so a kept skirt would go on growing. Cut stems and dead branch tips already lose theirs.
- 24 Dec 2026, host: R5 first read "a stem that dies does not lose its leaves in a visible jump within a season". Both steps are accepted and written down. The spring step is older than this change, branch tips have it on master, and it gets its own spec.
- 24 Dec 2026, host: R3 protects living stems. A dead stem of the dwarf fan palm losing its fronds is the point of this spec.
- 24 Dec 2026, host: R3 first read "a cut stem … unchanged", which conflicted with R2 for a cut cane beside the leading stem: master left its tuft standing on the cut face. That is the same fault, and one rule for all ends is the point of this spec, so the cane loses it.

## Open Questions

None.
