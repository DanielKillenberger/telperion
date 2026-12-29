---
id: a-tree-cut-out-of-full-leaf-opens-as-it-was-shown
title: "A tree cut out of full leaf opens as it was shown"
after: [a-cut-tree-saved-and-grown-again-has-the-leaves-it-had]
---

# A tree cut out of full leaf opens as it was shown

## Goal

A tree is cut where it hangs in summer, in full leaf. One that is shown with fewer leaves, as a cherry is at its birthday, stands a few millimetres higher. Parted at once, it is cut where it is shown; saved and opened, where it hangs in summer. After this, both are cut at the same place.

## What is known

Measured in the core on 29 Dec 2026 on the Yoshino cherry of 20 years, four seeds, parted and built again:

- What stands after both keeps its place to a millimetre: the lift of the leaf a cut took is remembered since the change before this one.
- Near the saw up to 1 leaf in 25 is missing, and up to a third of the faces of its thin twigs. One cut has 7 % less face in all.
- The written contract of `GrowthSession::cut` says it: "as the committed year draws it in summer". `mesh_pick.rs` aims by the same pose. It is older than the change that found it.

## Decision Context

- Builder, 29 Dec 2026: a growing tree does not know at which day of the year it was shown. Aiming by the shown pose needs that day from the caller, in Rust, C and Unreal, and the pick has to follow. A tree shown in summer is cut rightly today, so the birthday must not simply be taken instead.

## Acceptance Criteria

- **R1** A tree never cut is identical to the bit, and one cut in full leaf is as before.
- **R2** A cherry cut at its birthday, saved and opened, has the same leaves within 2 in 1,000, each within a millimetre, and every twig's face.

## Boundaries

- No row, no species branch. The saved format stays.

## Open questions

- How the caller names the day, and what a saved file without one means.
- Which other species are out of full leaf at their birthday. Not counted.
