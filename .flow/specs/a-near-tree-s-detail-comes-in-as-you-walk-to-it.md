---
id: a-near-tree-s-detail-comes-in-as-you-walk-to-it
title: A near tree's detail comes in as you walk to it
---

## Goal

Walking through the forest of 1,024 trees, a visitor sees trees some 40 m away change at once: twigs and leaves appear within a fifth of a second. Sixteen trees hold their full detail, and in a dense stand the sixteenth is already large on the screen, so the fade, which follows size alone, asks for all of the detail the moment the tree takes a slot. The owner saw it while walking around.

## Acceptance Criteria

- **R1:** Where more trees ask than there are slots, a tree's detail also follows its distance to the first tree without one: none there, all of it 30 % nearer. A tree that takes a slot starts from nearly none.
- **R2:** No tree's share jumps when another takes or leaves the last slot. That line moves smoothly, also from and to "no line at all".
- **R3:** While every tree that asks has a slot, each shows the detail it does today.
- **R4:** The fade takes 0.6 s at any number of pictures a second. What is written to the card is a budget per second with a most per picture, and one slow picture is not followed by a larger load.
- **R5:** Stills at 10, 25, 35 and 45 m and a short film of the walk, before and after, looked at.

## Boundaries

- Sixteen slots stay sixteen. The choice of leaves and `forest_curve.wgsl` are not touched.
- How long a detail takes to make, and details made and never drawn, are work of their own.

## Decision Context

- Host, 30 Dec 2026, from the measurement of late near leaves on a MacBook: the fade follows the slots, measured from a smoothed distance and not from the rank; seconds instead of pictures.
- The line is kept as one over its distance, so it comes from infinity without a step. It closes on its place with a time constant of 0.6 s, the length of the fade.
- A tree with a slot was ranked 20 % nearer than it is, to keep the last slot from changing hands each picture. That would hold a new tree back until it asks for half its detail, so it is 5 % where detail fades.
- A tree a falling one bears on keeps its full detail wherever it stands, as before.
