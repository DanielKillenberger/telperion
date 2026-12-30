---
id: twigs-on-a-stretched-birch-lie-as-deep-in-a-slope
title: "Twigs cut from a stretched birch lie as deep in a slope as from an unstretched one"
after: []
---

# Twigs cut from a stretched birch lie as deep in a slope as from an unstretched one

## Goal

The Unreal check group Cuts passes again. One of its 73 lines fails: twigs that fall from a tree stretched in the world do not lie as they should.

## Checked (30 Dec 2026)

- The check cuts a silver birch of 20 years, seed 7, at 3.5 m on a slope. It does so once unstretched and once upside down and mirrored back upright, stretched three times in height.
- The deepest twig should lie 2.720 times as deep in the slope when stretched. Unstretched it lies 2.166 cm deep, so 5.89 cm are expected. It lies 6.107 cm deep. The check allows 0.1 cm and finds 0.22 cm.
- The same check without the mirroring passes: 13.544 cm against 4.979 cm.
- It fails the same way in three runs, to the last digit: once with the plugin and library of master `7000c2a55`, twice with a branch that changes only flowers.

## Unknown

- The cause, and since when it fails.

## Acceptance Criteria

- **R1** The cause is named from a run.
- **R2** The check group Cuts passes with its allowance of 0.1 cm as it is.

## Decision Context

- Host, 30 Dec 2026: this is a defect of its own and does not hold up `a-far-flower-in-unreal-costs-half-its-corners`, in whose runs it was seen.
