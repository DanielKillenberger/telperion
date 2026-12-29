---
id: a-tree-cut-out-of-full-leaf-opens-as-it-was-shown
title: "A tree cut out of full leaf opens as it was shown"
after: [a-cut-tree-saved-and-grown-again-has-the-leaves-it-had]
---

# A tree cut out of full leaf opens as it was shown

## Goal

A tree is cut where it hangs in summer, in full leaf. One that is shown with fewer leaves, as a cherry is at its birthday, stands a few millimetres higher. Parted at once, it is cut where it is shown; saved and opened, where it hangs in summer. After this, both are cut at the same place.

## What is known

Measured in the core on 28 and 29 Dec 2026 on the Yoshino cherry, parted and built again:

- The wood stands up to 4 mm off.
- Up to 1 leaf in 25 is missing, and up to a quarter of the faces of its thin twigs. One cut has 10 % less face in all.
- Read in the code, not run: the lift comes from the leaf that is not there (`sag_into`, `leaf_load`). A cut takes leaf, so it changes the lift of what stays.
- This is older than the change that found it: a growing tree was always cut in its summer pose (`engine.rs`, `cut`).

## Decision Context

- Builder, 29 Dec 2026: cutting in the shown pose alone does not cure it. The leaf that fell has to be remembered too, for the rest of the year, or the wood moves once it is gone. That is a second thing to remember and touches how every cut is aimed, so it is its own change.

## Acceptance Criteria

- **R1** A tree never cut is identical to the bit, and one cut in full leaf is as before.
- **R2** A cherry cut at its birthday, saved and opened, has the same leaves within 2 in 1,000, each within a millimetre, and every twig's face.

## Boundaries

- No row, no species branch. The saved format stays.

## Open questions

- Which other species are out of full leaf at their birthday. Not counted.
