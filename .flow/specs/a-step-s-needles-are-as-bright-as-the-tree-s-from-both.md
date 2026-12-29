---
id: a-step-s-needles-are-as-bright-as-the-tree-s-from-both
title: "A step's needles are as bright as the tree's from both sides of the sun"
after: [a-tree-far-away-costs-a-few-hundred-triangles]
---

## Goal

A conifer's step is as bright as the tree it stands for, with the sun behind the viewer, with the sun ahead and seen from above. Today two errors partly hide each other: needle blades of a step catch too much light from the front, and too little sun comes through a group.

## What is known

Measured by the builder of `a-tree-far-away-costs-a-few-hundred-triangles` on 26 Dec 2026, in the browser on the RTX 3080; the full tables are in that spec's RESULT.md.

- With the shadow map off and every piece fully lit, a spruce step is 9 to 14 % brighter than the tree with the sun behind, and 0 to 6 % off against it. The 0.20 m step that ships today is 22 % too bright in that test.
- The share of sun coming through a group (`lit`) is worked out as if its leaves were strewn evenly. On the coarsest added step the leaves of a spruce of 12 years are 0.0168 bright against the tree's 0.0208, sun ahead.
- Solving `lit` from the tree brings light against the sun from 81 to 98 % on spruce 12 and from 85 to 96 % on spruce 30, but puts the view with the sun behind from 104 to 116 % and from 106 to 116 %.
- The material uses all of `lit` against the sun and a third of it with the sun behind, so one number cannot repair both.
- On the trees of #392 the preset spruce of 60 years is 20 % too dark from above in its coarsest step (13 % before). A map seen from above is the first use of these steps, so this view comes first.
- The Japanese maple of 40 years has the second fault too (27 Dec 2026, WebGL, two seeds, sun ahead, two sides). Its 1.6 m step is 89 and 84 % as bright as the tree with `lit`, 118 and 112 % with all of the sun let through; `lit` averages 0.50 and 0.54 there, and 0.69 and 0.80 would match the tree. Its 0.8 m step is 95 % with it and 111 % without. Its exceptions in `three-steps.mjs` go when this is done.
- **The Norway spruce of 25 years misses a bound on master (28 Dec 2026, WebGL, RTX 3080, ten seeds, before #475).** Its step of 3.20 m, seen from above, is 86.5 % as bright as the tree, mean of the nine trees that have the step, 82.4 to 91.8 % each; the bound is 87 %. Every other bound of that age holds. The commit it began with was not looked for; #460, which draws fine needles calm, is a guess. No bound moved: the host judges it in the full run before 0.7.0.
- **The young Norway spruce shows the second fault plainly since its crown grew denser** (#487, 28 Dec 2026, WebGL, RTX 3080, sun ahead, eight sides a tree, the steps of 9 years). Before is master at e51fcfdfd, after is #487.

| groups | brightness, ten seeds, before | after | `lit`, six seeds, before | after | brightness with all the sun let through, before | after |
|---|---|---|---|---|---|---|
| 0.28 m | 0.981 | 0.904 (0.881 to 0.931) | 0.61 | 0.50 | 1.14 | 1.08 |
| 0.40 m | 0.925 | 0.896 (0.873 to 0.916) | 0.47 | 0.42 | 1.12 | 1.11 |

  With the sun behind, the same steps are 1.04 to 1.07, and 1.16 to 1.22 with all the sun let through. Between the two readings, the 0.28 m step would match against the sun at a `lit` of about 0.77 after and 0.66 before.
- It is not the size of the tree: the spruce of 9 years is 2.4 m tall and 2.0 m wide after, 2.9 and 2.8 before, but at 11 and 12 years, as large as it was, it is still 0.90 (six seeds each).
- The software renderer reads that step about 0.03 darker than the card does. `three-steps.mjs` looks at seeds 44, 45 and 46 (its 2, 3 and 4, added to the preset's 42) from one side: 0.849, 0.869 and 0.915 in software, 0.869, 0.905 and 0.942 on the card. Why is unknown, and the gap may hang on the side: seen from two other sides, one of the trees read 0.893 in software and 0.897 on the card.
- **Known limit since #487.** Drawn in software, that step may be 0.87 as bright against the sun; on a card it stays at 0.89 (`three-steps.mjs`, `norway-spruce at 9, groups of 0.28 m, software`). The owner's word, 28 Dec 2026: "Yes, merge with the two limits written down".
- **Every needle drawn darkens it further** (`every-leaf-a-conifer-grows-is-drawn`, 28 Dec 2026, software, the same three seeds): 0.801, 0.828 and 0.840, mean 0.823, where the tree covers 100 %; on the card 0.829, 0.869 and 0.872, mean 0.856.
- **Known limits since #499.** That step may be 0.82 as bright against the sun in software and 0.85 on a card (`three-steps.mjs`). The owner's word, 28 Dec 2026, with the pictures and both sets of numbers before them: "Yes, allow it until the cure is built". The first step of this spec puts both back, to 0.87 and 0.89, and sees the check go red.
- One side of one tree strays by 0.02 from its mean over 24 sides, and one tree by 0.015 from the mean of ten.
- **Where it is worked out.** `lit(layers)` in `crates/telperion-core/src/pipeline/steps/facing.rs` holds the formula for evenly strewn leaves. `Fit::lit` in `steps/fit.rs` asks it with `layers`, what a group's leaves cover each alone over what the group covers. `steps/crown.rs` writes the share as the fourth number of each step normal (`push_normal`). Three.js reads that as `aWithin` (`packages/three/steps.ts`), and `tree_within` (`crates/telperion-materials/src/shaders/crown_light.wgsl`, `light.generated.ts` made from it) dims the sun by it: wholly with the sun straight ahead, less by the distance between the two directions, not at all with the sun right behind the eye. Setting the fourth number to 1 in the page gives the columns "all the sun let through".
- The forest renderer has the same fault by the same share: `a-distant-tree-in-the-forest-has-the-light-of-the-tree`.
- Why the blades are too bright from the front was unknown here; R1 answers it (Decision Context, RESULT.md).

## Acceptance Criteria

- **R1:** The cause of the front light is named from a run that shows it, on a spruce and a pine, before anything is changed.
- **R2:** Every step of spruce 12, 30 and 60, pine 40, birch 40 and oak 40 is within 10 % of the tree's brightness with the sun behind, ahead and seen from above, on both three.js renderers, as the mean of a few fixed seeds. The limits of 0.82 in software and 0.85 on a card for the spruce of 9 years are gone, and so is the 0.87 before them. What stays outside is named with its cause, and the README's list of exceptions gets shorter, not longer.
- **R3:** No step changes brightness against its neighbour by more than today, in any of the three views.
- **R4:** Cover, outline, triangles and frame time stay as they are.
- **R5:** The host looks at before and after pictures of a spruce stand at 25, 100, 300 and 1,000 m, sun behind and ahead, and from above.

## Boundaries

- One rule for every tree, no species branch, no number chosen to split two errors.
- The full-detail tree's own light does not change.

## Decision Context

- 26 Dec 2026, host: the added far steps keep the old formula and name their misses, because repairing one side alone makes the other worse. This spec repairs both together, for all steps.
- 26 Dec 2026, host: brightness is judged over several seeds, because one tree misled the bounds of #393.
- 28 Dec 2026, builder, R1: three causes make a step too bright with the sun behind, each shown by a run with it alone put right: the stock gloss in place of the leaf's own, both sides shown where a closed needle shows only one, and a level face where a needle is round. Against the sun a conifer's `lit` was 0.25 to 0.45 where 0.8 to 0.97 was right, because needles stand in shoots and are not strewn. The numbers are in RESULT.md.
- 28 Dec 2026, host: the bias of the shadow map is taken as 5 cm, with one name in the code (`SHADOW_BIAS`), no option for it, and the README says what a tighter one does.
- 28 Dec 2026, builder: a shoot counts once in that count, by its nearest needle, and half of the bias lies toward the sun, because a bias works along a leaf's normal and leaves face every way. Without these two, broadleaves came out 3 to 8 points too bright.
- 28 Dec 2026, builder: a leaf without a place on itself took the colour of its margin almost whole (`tree_leaf`, `three.wgsl`). Only the steps draw such leaves, so nothing else changes.
- 28 Dec 2026, builder: how `tree_within` falls off with the angle stays. The view with the sun behind would need more shade and the one from above less, and one law of one angle cannot give both. The forest shares it.
- 28 Dec 2026, host: accepted that oak and birch come out 1 to 6 points brighter against the sun, inside 10 %, for a maple that is much closer. What is behind it is `a-distant-step-s-leaves-face-as-the-tree-s-leaves-do`.
- 28 Dec 2026, builder: joined with master the browser's module was 8,638 bytes over its ceiling. Four sorts of the cut code now use the core's own `sort_by`, which `math.rs` asks for, and that freed 33 kB.
- 28 Dec 2026, host: R3 is missed and accepted as such, stated plainly in RESULT.md and in the pull request. Against the sun the jumps of five trees grew, by 3.2 points at most, and from above on five by up to 0.7. Before, one common darkness hid how single coarse steps differ by chance.
- 29 Dec 2026, builder: the pine's step of 3.20 m looked brighter than its bound in three trees. The release check's own ten trees have it inside with both renderers, so the exception made for it is taken back. The owner had allowed it on 29 Dec 2026 for 0.7; it is not used and carries over to no other step.
- 29 Dec 2026, host: no limit is added for the pine's step of 0.10 m under WebGPU, 1.112 against the sun in the release check. It stays red there, named in the pull request, until its cause is known. What is known is in `a-pine-s-finest-steps-hold-back-as-much-sun-as-the-tree`.
- 28 Dec 2026, host: the cherry in flower from above stays inside the bound it has.
- 29 Dec 2026, builder, after the first review: a `ThreeForest` handed its steps on without the leaf's surface and sides, so it missed part of the cure, and `bench:game` did the same. Both keep them now, and steps built without whole leaves know the leaf's margin.
- 29 Dec 2026, host: R4 is missed for the colour pass and accepted as such. With 3,788 spruces drawn as steps it goes from 0.55 to 0.66 ms seen from 60 m, 0.83 to 0.99 from 150 m and 0.54 to 0.62 from 1,070 m, and the meshes from 38.9 to 42.3 MB. A step's leaf now runs through the near leaf's own shader function, and a second, cheaper copy of it is not wanted (`docs/principles.md`).
- Not taken: the forest renderer's share. `CrownPiece::lit` keeps the formula for strewn leaves, which is just as wrong for its conifers; the count to use is in `Tree::lit`. That is `a-distant-tree-in-the-forest-has-the-light-of-the-tree`.

## Open Questions

None.
