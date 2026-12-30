---
id: leaves-seen-close-by-have-no-see-through-patches
title: A leaf seen from close by has no see-through patches
---

## Goal

From close by, pale patches with straight edges show inside narrow leaves, and what is behind the leaf shines through them. On the Chinese windmill palm the middle of each fan is half see-through. A leaf shall hide what is behind it everywhere inside its outline.

Who asked: the host, 30 Dec 2026, after the patches were seen on random joined leaves and on four of the eleven shipped starts (windmill palm, frangipani, teak, rubber tree).

## Acceptance Criteria

- **R1:** A made blade 23 mm wide and 100 mm long shows nothing of what is behind it, two pixels or more inside its outline, from half the frame long to a tenth. The test is `a_narrow_blade_is_whole_inside_its_outline` in `crates/telperion-render/tests/leaf_whole.rs`.
- **R2:** Of the windmill palm's hub fewer than one pixel in a thousand does, at four samples a pixel, and fewer than nine at one sample (`a_fan_palms_hub_is_whole`).
- **R3:** The tests of distant crowns (#357) pass unchanged. The cover of a birch, a beech, a spruce and a windmill palm at 20, 40, 80 and 160 m moves by less than 1 %.
- **R4:** A frame of a full crown close by takes no longer.

## Boundaries

- The Studio's leaf shader, and the one function it shares with the forest's. The forest's own shader is not changed.
- No parameter, no species branch.

## Decision Context

- **Cause.** A pixel has four samples, and the shader says which of them a leaf fills. On a narrow blade it reads the leaf's inside as a little less than whole. Then `leaf_samples` could leave one sample open, by a draw that both triangles of a grid cell share, so whole cells let the background through.
- **A reading above 0.98 fills every sample** (host). The rule stands in `leaf_samples`, so four samples, one sample and the forest all follow it.
- **On the leaf's edge each sample is asked for the edge itself,** not for the blurred reading that far leaves need. Leaves of three pixels or fewer keep that reading: they take another branch. Both halves are needed; with the first alone both tests fail.
- **One draw for each leaf instead of one for each cell was tried and is worse:** whole blades turn pale.

## Result

Built 30 Dec 2026 on a00abaabf, measured on an Apple M3 Max.

- **R1:** 247, 250, 92 and 10 open pixels at the four sizes before, none after.
- **R2:** 39 % of the hub was open before, 0.03 % is now: 62 lone pixels on folds between leaflets, each missing one sample of four. At one sample 1.3 % before and 0.6 % after.
- **R3:** the change in cover at 20, 40, 80 and 160 m:

  | | 20 m | 40 m | 80 m | 160 m |
  | --- | --- | --- | --- | --- |
  | Birch | +0.07 % | 0 | 0 | 0 |
  | Beech | +0.57 % | +0.07 % | 0 | 0 |
  | Spruce | 0 | +0.01 % | 0 | 0 |
  | Windmill palm | +0.05 % | +0.03 % | +0.03 % | +0.05 % |

  The mean light of the crown moves by at most 0.22 % there. From 2 and 5 m the cover grows by up to 0.63 %, which is the patches closing.
- **R4:** whole frames by wall clock, 1920 by 1080, the middle frame, the best of three runs taken in turn: beech 18.85 to 18.63 ms at 1.5 m, birch 26.21 to 25.88, windmill palm 6.98 to 6.92; at 5 m between 1.1 % less and 0.2 % more. The card's own clock gives no valid time on this Mac.
- `close-by.jpg` in `.flow/evidence/leaves-seen-close-by-have-no-see-through-patches/` shows the palm's hub and leaf, frangipani, teak and rubber tree, before above and after below. `forest.jpg` shows frangipani leaves in the forest, before left and after right.

## Weak spots

- **The forest's near leaves still have pale tips and rims.** The leaf that was pale all over is whole now, but where the reading is below 0.98 the forest asks once for the whole pixel. The cure is to ask at each sample as the Studio does, in the forest's own shader.
- **At one sample a pixel some cells stay open** where the reading is below 0.98. That is what a device without multisampling and the water's mirror draw.
- The crowns' cover was measured in the Studio, not in the forest.

## Open Questions

- None.
