---
id: a-flower-a-few-metres-away-costs-less-and-looks-the-same
title: "A flower a few metres away costs less and looks the same"
after: [a-far-flower-keeps-its-dark-cup]
---

## Goal

A cherry in flower, seen from 4 to 10 m, draws no slower than it did before its far flowers got their dark cup, and its colour is no farther off than now. For after 0.7 (host, 29 Dec 2026).

## What is known

Yoshino cherry of 40 years with 134,760 flowers, 1920 × 1080, 38 degree view, distance from the near side of the crown, Apple M3 Max, median of 30 pictures with the read-back in it. All of it was measured with trial code that is gone; nothing below is in the tree.

| milliseconds a picture | 4 m | 6 m | 8 m |
|---|---|---|---|
| before the cup | 20.5 | 14.0 | 11.0 |
| today | 23.2 | 18.4 | 14.6 |
| no flowers at all | 8.6 | 6.8 | 6.2 |
| part 2 alone, the flower of 19 triangles | 21.3 | 14.4 | 11.5 |
| both parts | 19.9 | 13.2 | 10.8 |

Part 1 was timed only on top of part 2, where it takes 0.7 to 1.4 ms off. From 12 m on the cup costs nothing: there the flat card stands for the flower.

**Where the time goes, at 6 m.** The flowers cost 11.5 ms. About 6.2 is their corners and triangles, spent even when every flower lies outside the picture. About 3.8 is shading petals, about 1.5 filling and depth.

**The count of triangles decides, and not evenly.** The time at 6 m by triangles in the coarsest step:

| triangles | up to 19 | 21 | 25 | 27 (today) |
|---|---|---|---|---|
| ms | 14.0 | 16.9 to 17.4 | 17.3 | 18.3 |

Two triangles between 19 and 21 cost about 3 ms. The cause is unknown. It is not the number of corners, their order in memory, or the number of flowers: each was varied alone. It may be this card's own; no other card was measured.

**Tried and dropped.**

- No stalk and no stamens: 12 to 17 % too bright against a low sun.
- A cup that runs to a point: 8.7 % too bright, over the bar of 8.
- A lid of one triangle on today's three-sided stalk: 7.5 % too bright.
- Leaving out the leaf atlas's two reads for flowers: same picture, no time gained.

## The design

**Part 1, depth without a cut-out test.** The depth of flowers is laid through `depth_only` in `foliage.wgsl`, which tests the leaf's cut-out outline and writes a sample mask. A flower's element has no cut-out. Its depth pipeline gets an entry with an empty body instead. The picture was the same to the byte at 4, 6 and 8 m. `depth_fade`, which thins a fading tree by a pattern, keeps that pattern. This part stands alone and goes first.

**Part 2, a flower of 19 triangles in the coarsest step,** where 27 are drawn now:

| | now | then |
|---|---|---|
| petals | 10 | 10 |
| stamens | 2 | none; the colour did not change without them |
| stalk | three-sided, 6 | a flat strip facing the eye, 2 |
| cup | three-sided, 6 | the same 6 |
| lid under the petals | 3 | 1 |

- The strip is widened across the view by the stroke that keeps a thin stalk from vanishing, as `rachis_vertex` already does for the ribbon of a flower stem.
- The lid does not take that stroke. Its normal points up, so the stroke lifts it into the petals.
- The shader does not know which step it draws. The far lid and the strip therefore need rings of their own in `stalk.rs` and `stalk.wgsl`, so that the finest flower keeps its lid as it is.

In the trial its colour, over 12 trees of 20 years against the sun 20 degrees high, was 1.6 to 2.9 % brighter than the finest, and its cover 0.7 to 1.0 % larger. **That finest was not today's:** the trial also took the stroke from the finest's lid, which made it about 2 % brighter. Against today's finest the worst tree is then about 5 % off by estimate, where it is 6.3 % now. Not measured.

If 19 triangles fail on colour, a lid of three triangles (21 in all) was 0.6 to 1.6 % off by the same trial, and cost 22.1 / 17.4 / 14.1 ms: on this card most of the gain is then lost.

## Acceptance Criteria

- **R1:** Before part 2 is built, the owner's RTX 3080 has timed today's flower, part 1, and a coarsest step of 19 and of 21 triangles, at 4, 6 and 8 m. If 19 gains less than 1 ms at 6 m there, the host decides whether part 2 is worth it for one card.
- **R2:** Part 1 alone: the same picture to the byte before and after, at 1, 2, 4, 6 and 8 m, for the cherry, Telperion and Laurelin, and for a tree half faded.
- **R3:** With both parts, the cherry's time on the M3 Max at 4, 6 and 8 m is at most that before the cup: 20.5, 14.0 and 11.0 ms. All sides are taken again in one sitting. The RTX 3080's times stand beside them.
- **R4:** `every_step_keeps_the_cover_and_colour_of_the_finest` passes with its bars as they are, and the worst of the 12 trees is at most 6.3 % off. The finest step draws the same picture as before, to the byte.
- **R5:** The other flowers pass the same check: Telperion, Laurelin, the tube, and a flower whose stalk is nearly all cup, as the witch hazel's.
- **R6:** A stalk bent under fruit, a very short one, and one seen end-on show no gap between twig, stalk and cup, and no strip wider than the round stalk. A test asks each.
- **R7:** In wind, and with the eye walking from 12 m to 2 m, the strip does not flicker or turn visibly, and the change of step shows no jump. Seen live in the Studio, and in the three.js package with WebGL and WebGPU, which reads the same stalk shader.
- **R8:** An exported tree is unchanged: export takes the finest flower.

## Boundaries

- No bar of the check moves, and no flower switches to its card from nearer.
- No species is named in generator or shader. A step's form follows from the step.
- The finest two steps keep their form.
- Shading petals for less is not in it.

## Decision Context

- The cup stays although it costs up to 4.5 ms at 6 m (host, 29 Dec 2026). This work earns the time back; it does not weigh the cup again.
- Part 1 comes first because it changes no picture and needs no judgment. Part 2 changes a shader that three.js shares, which is why it waits until after 0.7.

## Open Questions

- Why 21 triangles cost so much more than 19 on the M3 Max. Until R1, 19 is one card's number and no law.
- Whether part 1 also helps leaves without a cut-out. Not looked at.
- Not tried, and larger work:
  - The cup's red painted on the inner ends of the petals, about 18 triangles. The shader would have to know its step.
  - The flat card from nearer, with the cup's red in its colour. It would replace the whole flower.
  - One step for a whole cluster of flowers, between the single flower and the card.
