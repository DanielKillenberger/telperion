---
id: a-grazed-limb-falls-as-it-was-shown
title: A grazed limb falls as it was shown
after: [a-cut-tree-saved-and-grown-again-has-the-leaves-it-had, a-cut-tree-always-hands-its-lead-on]
---

## Goal

A limb that arches over and droops can touch the saw with its crest alone. The tree on screen loses it from there on. Saved and opened, the tree has it again: on a spruce of 25 years, seed 11, cut at 2.68 m, 854 needles of 14,355 and 21 cut faces more than were shown. What was shown must be what is saved.

## Acceptance Criteria

- **R1** That spruce, cut at 2.683 and at 2.69 m, opens with the leaves it was shown with, all but four in a thousand, and with a face for each limb the shown cut ended.
- **R2** Over the sweep of 56 cuts in seven species no cut has more new or lost leaves than before.
- **R3** A cut takes at most a quarter longer, measured on a spruce and an oak of 40 years.
- **R4** A tree never cut stays the same to the bit, and the same cut again finds nothing.

## Boundaries

- Which limbs a cut takes and where it ends them. Not twigs: a shoot that hangs from a limb just under the saw is drawn from a foot sunk into that limb, the saw meets that hidden foot, and the shown tree loses the shoot where the opened one keeps it (48 needles at 2.683 m, 28 leaves on an oak). Taking it out means changing what a cut shows. Not how faces look, not the drawn tree's own parting, which is right by definition.

## Decision Context

**Cause (measured 29 Dec 2026).** The shown tree is parted along the line a limb is drawn through (`Curve::parting`), which is rounded between its joints. The grower tests the straight wood between two joints (`Placed::enters`). At 2.683 m the crest of the large limb's line lies 0.45 mm inside the saw and its straight wood outside. On three small limbs the gap reaches 8 mm.

**Decision.** The grower asks the drawn line where a limb enters the saw, by the rule the shown tree is parted by. It already reads that line for the place, the width and the plane of each face. Only limbs near the saw are asked. A session without drawing keeps the straight rule.

**How the two meet.** The node the line is on the way to, and the share of the way from the node before, name the same place on the grown wood, however the tree is scaled, bent or lifted. A side limb is drawn from a foot sunk into its bearer, so its first piece is measured from there. A limb that goes in within a tenth of a millimetre of a joint ends short of it, and what stands on that joint goes.

**Measured (29 Dec 2026).** On master with the changes of #519, the spruce at 2.683 m has 48 needles too many instead of 854, and none instead of 193 at 2.69 m. Of the 56 cuts 47 keep every leaf, 46 before. Two changed: the same spruce at the height the sweep takes, 2.69 m rounded, has 39 needles too many instead of 232, and a pine none instead of 28. No cut is worse. Of 1,702 small boxes laid on limbs of a birch, an oak and a cherry of ten years the opened tree differs in 63, in the same leaves as on master. On trees of 40 years, fifteen cuts each, a cut takes as long as before within the machine's noise: about 160 ms for the spruce, 24 ms for the oak. Seven uncut trees are the same to the bit.

**The root's collar.** A side limb keeps the millimetre it is drawn within its bearer. A trunk stands on nothing, so a cut that takes its foot, or leaves nothing of its first piece, is refused as before.

**Found beside it.** Two stems sawn at one height: the grower calls the highest tip the main stem, so a few millimetres decide which of the two that is. On one oak of four the thin stem now wins in the year of the cut, not a year later, and the thick one dies back a year sooner and a joint lower. The rule is older than this change and stays as it is.
