---
id: needle-shoots-turn-into-blades-by-degree
title: Needle shoots turn into single blades by degree
---

## Goal

On a blend from a needle tree to a broadleaf the drawn leaf changes by degree. Today it turns at one point from a shoot full of needles into single blades.

## What is known, and how

- `ElementParams::uses_frond` (`pipeline/foliage/element.rs`) decides it with yes or no, by how long the leaf is for its width, how round it is and how it lies on the shoot. It is older than `a-shoot-s-leaf-counts-for-what-it-covers`, which found the step on 30 Dec 2026.
- From Norway spruce to European beech, 30 years, one seed: at three tenths beech the shoot covers .24 of its leaf and the tree draws 1,163 m²; at four tenths it covers .93 and the tree draws 324 m². On another tree of the same blend, 3 years old, the cover steps from .22 to .97 between .35 and .36.
- The leaf that covers does not step: it is held within one part in a hundred along the way by a test, and the crown looks equally full on both sides. What steps is how the leaf looks near by, and what it costs to draw.

Unknown: how the change looks near by, and which other pairs of species cross the switch.

## Acceptance Criteria

- **R1** First a sheet of the blend near by and whole, on both sides of the switch, for this pair and the others that cross it. If nobody can see the step, the spec is closed with that finding.
- **R2** Along such a blend the leaf area drawn changes by degree.
- **R3** Every shipped preset and start looks as it did.

## Boundaries

- No design is chosen yet; that is the host's.
- No species branch, and no second way of building beside the first.
