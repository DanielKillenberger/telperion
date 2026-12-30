---
id: an-oak-s-ray-traced-shadow-thins-with-its-crown
title: "An oak's ray-traced shadow thins with its crown"
after: []
---

# An oak's ray-traced shadow thins with its crown

## Goal

The Unreal check group Autumn passes again. One of its seven lines fails: at one moment of autumn the Oregon white oak's ray-traced shadow is thinner than its crown.

## Checked (30 Dec 2026)

- A tree's leaves are split into pieces for the ray-traced shadow, and pieces leave the shadow as leaves fall. The share still in the shadow should be within 0.075 of the share of leaves still standing.
- At year 0.28 the oak has 4,500 of its 9,946 leaves, a share of 0.452. Its shadow keeps 0.375. The difference is 0.077.
- At the four other moments the check prints for the oak the difference is 0.045 or less. The other species pass.
- It fails the same way in three runs, to the last digit: once with the plugin and library of master `7000c2a55`, twice with a branch that changes only flowers.

## Unknown

- Since when it fails, and whether the pieces are too coarse or leave too early. All shares printed for the oak are eighths, so a piece holds about an eighth of the leaves. Eighths alone allow a difference of 0.0625.

## Acceptance Criteria

- **R1** The cause is named from a run.
- **R2** The check group Autumn passes with its allowance of 0.075 as it is.

## Decision Context

- Host, 30 Dec 2026: this is a defect of its own and does not hold up `a-far-flower-in-unreal-costs-half-its-corners`, in whose runs it was seen.
