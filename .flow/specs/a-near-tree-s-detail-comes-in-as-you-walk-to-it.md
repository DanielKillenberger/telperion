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
- A fade goes by the clock alone. A ceiling on what a long picture counts for made fades longer than 0.6 s wherever pictures are uneven; without one, a fade under way ends at one step when a single picture takes that long. A change of slot seen after such a picture begins there, so it makes no step.
- A tree a falling one bears on keeps its full detail wherever it stands, as before.

## Result

Measured on a MacBook with 1,024 trees at 960x540, about 16 to 20 pictures a second. The time is how long a tree takes from a tenth to nine tenths of its detail, at the median; two runs before, one after.

| | before | after |
|---|---|---|
| walk, 1.5 m/s | 0.87 s | 4.6 s |
| run, 6 m/s | 0.82 s | 1.2 s |
| one turn in 6 s | 0.67 s | 0.48 s |

- The turn is no calmer: trees that come into view there fade in their 0.6 s. It has work of its own.
- The table was read before the review. Since then a tree has all its detail 30 % nearer than the line, and no longer 32 %, so the walk's 4.6 s may be a little shorter now. It was not read again.
- `test:landscape` passes on 0876239d7; after it only the line's start moved by one picture. The whole render library failed the same four tests before and after on this Mac, read before the review; it was not run again.
- **R5:** looked at, master 7000c2a55 beside this change, 1,024 trees. Stills at 10, 25, 35 and 45 m of an oak of 54 years across the river, with 44 trees behind it: no crown is thinner or darker, near or far. A film of the walk over the river at 2 m/s, and the same way in still air, 110 pictures at the same places a quarter of a second apart: nothing worse, on the far bank either.
- What the pictures do not show: that a jump is gone. In still air 19 patches of 40 pixels among the trees changed by more than 3 of 255 grey levels faster before, and 17 faster after, which is no difference. The proof of the slower change is the table and `walking_past_trees_brings_detail_in_with_the_way_and_not_at_a_slot`. Whether it looks calm is for the eye to say, at the page.
