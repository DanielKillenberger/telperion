---
id: a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open
title: A Norway spruce is as full as a healthy one in the open
after: [a-spruce-s-trunk-stays-straight-among-its-neighbours]
---

## Goal

Somebody who plants our Norway spruce sees a dense, healthy tree: tiers of foliage with depth, the trunk hidden for most of its height, at every age from sapling to 60 years and at every distance.

## What is known

- A game put 0.6.0's spruces in place of its own trees. The owner, 26 Dec 2026, on its pictures: "the biggest difference is how much fuller his trees look". Part of that was the game's: it squeezed our young crowns to between a half and two fifths of their width and used a snow shader made for its own trees. At their own width they look much fuller, and still thinner than the game's.
- Seen by the host on ten seeds at 30 years with the straight-trunk fix, in our own renderer: the trunk shows through most of the crown, sky shows between the tiers, and the foliage reads as single hanging strands and not as layers. So the game's scaling and snow are not the whole cause.
- The owner on this preset on 25 Dec 2026: "norway spruces doesn't have the volume and size of the reference but i'd call it good enough", and on distant spruces: "100m could use a bit more foliage but we can improve this as follow up". This is that follow-up.
- The cause in the grower is unknown. Candidates to test, none preferred: how many years a shoot keeps its needles, how many side shoots a shoot makes and how many of them live, limbs between the whorls, how strongly shade kills inner shoots, the length and width of a needled shoot, how far the shoots hang.

## Acceptance Criteria

- **R1 Reference first.** At least six photographs of healthy Norway spruces standing in the open, two each at about 10 to 15, 25 to 35 and 50 to 70 years, with their sources, and published figures where there are any: needle age, shoots a year, crown width to height, leaf area. The share of sky seen through the crown, the share of the trunk's height that is hidden and the crown's width to height are read from the photographs the same way as from our pictures.
- **R2 Cause.** The same three numbers for ten seeds of ours at 12, 30 and 60 years, and what each candidate cause does to them, one at a time. The builder sends the host the table and its proposal before changing the preset or the grower.
- **R3** Ten seeds at each age are inside the range of the photographs on all three numbers, or as near as the engine reaches, with the gap named. They still differ from each other, with gaps, broken tiers and uneven limbs: a spruce that looks too regular and clean fails.
- **R4** The fullness holds in the distance: in the steps a three.js game instances and in our own forest, at 25, 50, 100 and 200 m, cover within what those promise today.
- **R5 Cost is stated.** Leaves, triangles of each step, memory and build time before and after. If fullness costs more than a quarter more triangles in the steps, the builder brings the choice to the host.
- **R6** The owner sees it before it is merged: the ten seeds and a small stand, before and after beside the photographs, large, from the side and from a high camera 60 and 150 m away.
- **R7** Physiology rows move only with a cited source; form, canopy and leaf rows are fitted by eye. Other species stay byte-identical unless the grower itself changes; then the shipped presets are shown before and after.

## Boundaries

- The aim is the living tree, not the game's stylised one.
- No snow. No count or cap that sets fullness directly, and no species branch.
- Only the Norway spruce is tuned here. If the cause lies in the grower, whether other conifers need it is reported, not built.

## Decision Context

- It waits for the straight-trunk fix, because that changes how every spruce shoot rights itself.
- It changes how the preset the owner accepted on 25 Dec looks, so the owner's word decides (R6).

- **26 Dec 2026, the host, rows.** After R1 and R2 the first proposal was turned down as a third too short: 11 to 14 m at 30 years and 21 to 25 m at 60, width .50 or more at 60. The second was accepted, subject to the owner's look before the merge: `apicalControl` .70, `shootMaxM` 1.3, `basalBudRelease` .8, `whorlStrength` .8, `twigReachM` .42, `twigRadialScale` .6, `branchReadiness` 13. No physiology row moves. The record is `.flow/evidence/a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open/RESULT.md`.
- **26 Dec 2026, the host, cost at 12 years (R5).** All steps together go from 10k to between 15k and 18k triangles, more than the quarter this spec allows. Accepted: it is 5k to 8k triangles on the smallest tree, and that leaf is what clothes it.
- **26 Dec 2026, the host, the mat at 12 years.** On some seeds the lowest limbs lie on the ground as a flat mat, because the leader nearly stands still from its second to its sixth year. That is in the grower and gets its own spec; here it is shown to the owner as it is, seed 1 included.
- **26 Dec 2026, the host, cost of the finer steps at 30 years (R5).** The preset's own seed takes 455k triangles in all steps down to 10 cm where the shipped one took 336k, 36 % more. Accepted: the shipped tree is cheaper because a quarter of its leaf is not drawn. The 7 cm step it now reaches is built only when asked for.
- **26 Dec 2026, the host, one bright step at 60 years (R4).** Groups of 2.26 m, drawn from 566 m, are 111.3 % as bright as the tree with the sun behind the camera on WebGL, where 110 % is allowed and the shipped spruce read 104.8 %. It is named in `packages/three/README.md` and in `tests/browser/three-steps.mjs`. Coarser steps for games come on another branch; once that has merged, this step is measured again.
- **26 Dec 2026, the host, cost at 20 to 25 years (R5).** All steps to 20 cm take 34 % more triangles at 20 years and 27 % more at 25, mean of ten seeds. Accepted for the same reason as at 30: the shipped tree leaves 23 to 29 % of its leaf undrawn there. The README names the 51 MB a 25-year spruce takes at `finest: 0.07`.
- **26 Dec 2026, the host, a second bright step, at 40 years (R4).** Groups of 1.60 m, drawn from 400 m, are 113.4 % as bright on WebGL and 111.1 % on WebGPU. Named beside the one at 60 years. The 104.8 % above is one seed: over four seeds the shipped spruce reads 108.4 % at 60 years, up to 113.7 %, and the fuller one 110.3 %.
- **26 Dec 2026, the host.** The README's table for the forest of 11 models is measured once, after the far steps have merged, with both steps above.
- **26 Dec 2026, the owner, the look (R6).** Having seen the page of pictures: "Yes, take it, fix the 12-year trees after". The mat at 12 years is the spec named above and does not hold this one up.
- **27 Dec 2026, the host, tests that measured the old spruce.** Height references at 80 years are measured anew, and the widest crown at 250 years may be 10.5 m, its eight measured widths in the comment. Tests that only borrowed the spruce as a fixture read their spacing from the spruce they grow or keep the control spruce. The trunk's foot is compared from the root collar up, with the reason in the test.
- **27 Dec 2026, the host, a turning twig.** No share of twigs is let past the 30 degree bar. The cause is found and mended by degree in the grower, as its own commit with its own test, and the look is checked at 30 and 60 years.
- **27 Dec 2026, the host, bounds of the distant steps (R4).** On the means of ten seeds: 115 % at 25 years, 113 and 111 at 7 cm, 111 at 40 years in groups of 1.60 m, and the tighter ones; 118 stays. The step at 60 years named on 26 Dec is back inside the bar and gets no exception. The rest belongs to `a-step-s-needles-are-as-bright-as-the-tree-s-from-both`, whose evidence folder holds the ten seeds' figures.
- **27 Dec 2026, the host, one bound more (R4).** At 25 years the step of 3.20 m, a tree 21 pixels tall, reads 115.4 % with the sun behind once no twig leaps; 0.6.2's spruce read 111. Its bound goes to 116 % as a known limit of a changed tree, no other bound moves up after it, and the needles spec is built next to take these limits back.
- **27 Dec 2026, the host, cut stubs.** A stub that the wind solver gives no hinge and that does not turn is counted, at most 4 in 24, and not failed. Every other stub turns. The host writes the follow-up spec "a chain of short pieces bends as one beam". That is built (#430) and merged here: 14 of 1,018 stubs over 24 spruces stay stiff, 20 before it, all without a hinge because they fork.
- **27 Dec 2026, the host, the needle's step.** The walk test of the Studio lists the spruce's step from five needle sections to six, .042 of its leaves. The spec `a-leaf-s-area-comes-from-its-outline-not-from-its-mesh` takes such entries back.
- **27 Dec 2026, the host, two drawing tests.** The small wood's ceilings go to the new counts, once a run had shown that the spruces grow more shoots and that none is drawn finer or twice without a reason. The far pine's bar stays; the test asks eight pines, because over 48 the mean did not move. A chain's stroke in the wind must turn it by half a degree, not by one: that line only shows that the wood moves.

## Open Questions

- None.
