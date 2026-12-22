---
id: forested-planet-prototype-on-mote
title: Forested planet prototype on mote
---

# Forested planet prototype on mote

## Goal

Walk through a forest of Telperion trees on a planet the size of the Earth, then fly up to orbit without a cut, in real time in the browser. Owner, 22 Dec 2026: "If we could put a planet with all procedurally generated trees still performing, that would be absolutely bonkers."

The distant forest is a sum of its trees. Owner, 22 Dec 2026: "I think we need an algorithm to average out the multiple trees. But still, the underlying trees should still be the input for how the average looks. I think there should be a way to get an aggregate function on how that looks that isn't too compute-heavy, but still has the unique trees underlying the structure."

Started on 22 Dec 2026 (owner: "ok let's try a prototype then?"). R1 and R2 are done, on the branch `prototype/forest-sums`, no pull request. R3 is done, on the branch `prototype/mote-trees` and a local clone of mote, no pull request. Its second round (finer cells, sparkle) is nearly done and goes on on the owner's Mac. R4 on is not started: the cherry flowers, the film and 0.6.0 need the same graphics card first (host). The file stays parked so that no unattended run picks it up.

## Result of R1 and R2 (22 Dec 2026)

Branch `prototype/forest-sums` at `5cb422a82`, `.flow/evidence/forested-planet-prototype-on-mote/RESULT.md` there.

- **R1 passes against a ray tracer, not against our renderer.** 400 unique trees on a hectare, 15 views from 200 m to 3.2 km. Cells of 0.5 m and 1 m: cover within 0.021, mean brightness within 4.2 %. 2 m cells miss cover at 5 degrees (0.032), 4 m cells fail.
- **Against our renderer the sums are 29 to 38 % too dark.** The renderer draws thin twigs too wide and spreads one shadow map over the stand at about 8 cm a texel, so it lights the forest too brightly. The prototype therefore judged brightness by a small ray tracer over the same leaves and wood. Both agree on cover within 0.003. The near trees and the sums must share one light before they can change places without a jump.
- Sums are weak in blue by 6 to 19 %, and smoother than real trees at 200 and 400 m.
- **Clumping adds.** An additive term at six scales from 6 cm to 2 m repairs cover and light, with no fitted constant. Without it 1 m cells are 25 to 29 % too bright.
- **R2: height mostly, not for every tree.** Six numbers the grower draws from the seed before growth predict height at age 50 with a mean error of 0.28 to 0.89 m, by species. The worst single trees are 1.1 to 4.3 m out, 1.6 to 6.2 pixels at 800 m, so R2's one-pixel bar is not met for every tree. Next attempt: grow the real tree before the form changes and ease the predicted size to the true one.
- **Cost, not optimised:** summing one tree 31 to 198 ms on one thread, its summary 150 to 428 KB, adding up the hectare 82 ms. A hectare is 74 MB at 0.5 m cells, 12.7 MB at 1 m, 2.1 MB at 2 m, unpacked. A circle of 10 km is 31,400 hectares, so 1 m cells hold only near the eye and coarser cells must follow the distance.
- **Growth, one thread, everything drawn:** 5 to 18 ms at age 10, 31 to 116 ms at age 25, 151 to 901 ms at age 50.
- **Not measured:** drawing speed on the graphics card, shimmer in motion, the switch to a real tree, other suns, sky light, light through leaves, trees grown as neighbours. A loose group of eight trees matched less well, brightness up to 11 % off. The renderer stopped with a GPU validation error (`forest curve emit` bind group invalid) at 800 m, 5 degrees; cause not looked for.

## Result of R3 (22 Dec 2026)

Branch `prototype/mote-trees`, `.flow/evidence/forested-planet-prototype-on-mote/RESULT.md` there. The code inside mote is on the branch `telperion-trees` of a local clone, not published. One RTX 3080, 1920x1080, headless Chrome.

- **R3 is met.** One real tree from 2 m to 200 m and one summed hectare from 200 m to 2 km stand in mote's picture, with its sun, shadow, sky and air. The hectare is 400 trees, each from its own seed.
- **The change has no jump in brightness.** Each tree goes from summed to real between 350 and 200 m from the eye. The light of the forest differs by at most 4.3 % between the two forms along the walk, spread over 150 m. Sums, trees and ground share one light. At other hours the sums are up to 12 % darker, worst with a low sun behind the forest.
- **Shimmer:** scattered cover does shimmer, 3 to 6 steps of 255 a frame at walking pace against 0.6 to 2.5 for mote's ground. The same sums added up along the ray do not (0.4 to 0.6), for 0.23 ms against 0.17 ms. Blended sums are recommended.
- **The real trees are now the weak point in motion:** 9 to 14 steps a frame from 100 m to 1.6 km, because a leaf is under a pixel.
- **Cost of the hectare:** 0.3 ms at 434 m, 1.4 ms at most during the change, 9 ms at 8 m from the first tree. A whole frame of the walk took 15.1 ms at most.
- **Memory of the hectare:** 50 MB as sums at 1 m, 1.2 GB as real trees with room to spare in the draw lists. 1,000 real trees at this size would take about 1.7 GB for leaves, wood and bark alone (arithmetic).
- **Softness:** a 1 m cell is wider than three pixels nearer than about 300 m. Finer cells nearer to the eye are the next thing to try, for this and for the sparkle.
- **Not measured:** walking by hand, inside the forest, wind, more than one hectare, cells above 1 m, mote's pop meter.

## Result of R3, round 2 (22 Dec 2026)

Same branches; `RESULT.md`, "Round 2 of R3". Not finished: see "Left" below.

- **Sums are as sharp as the trees where they change places.** Cells from 0.125 m to 4 m, at most one pixel wide from 117 m on, each size a true sum of the same trees. Against a picture of 192 samples a pixel both forms are equally far off at 138 m (12.1 and 12.0 of 255), so the change now runs from 180 to 120 m. Light differs by at most 3.6 % on the way.
- **Sparkle:** the cause is too few samples of leaves smaller than a pixel. Four samples a pixel take it from 5.1 to 3.9 at 200 m but only from 10.2 to 9.1 at 100 m. Sums at 100 m have 3.2: letting them take over nearer removes about two thirds, for softer trees.
- **Memory decides R4.** One hectare: 505 MB at 0.125 m, 133 at 0.25, 31 at 0.5, 5.5 at 1 m, and 682 as real trees (measured). One square kilometre by distance: about 21 GB at one pixel a cell, 10 GB at two, 6 GB at two with the change at 60 m (worked out). R4's 1,000 trees need about 4 GB (worked out).
- **Speed:** 21 ns for each pixel of summed forest. A screen full of it would take about 43 ms (worked out), so R4 and R5 need a cheaper way through the cells or fewer pixels of them. A frame of the walk took 13.5 ms in the median and 21.9 ms at most, before the last changes.
- **Deep shade under spruce is right, not a fault:** exact rays with all bounces give nearly the same. Spruce leaves give back 5.8 % of green light. Shaded beech is 40 to 70 % too bright and shaded birch 18 to 28 % too dark; not touched.
- **Left:** the walk-in clip with the final code, other hours of the day, 200 m to 2 km with the new cells, frame times on the RTX 3080 again at the end.

## Findings on mote (host, 22 Dec 2026)

Source: https://github.com/3merillon/mote at `30d4bf3f0`, MIT, TypeScript and WGSL. It makes the ground as Gaussian splats on the GPU from a density field, 6,371 km in radius, from orbit to a pebble.

Run on the desk's RTX 3080 in headless Chrome 159 at 1920x1080, start view, standing still: 12.3 M splats, passes sum to about 5.5 ms, 60 fps at the screen's cap. The canvas came out white in the headless screenshot, so the picture was not judged. Not measured in motion. Its README gives about 5 GB of GPU memory at 1080p. In headless Chrome its first request for a graphics adapter returned none; a retry worked.

Read in its code and docs:
- Houses, trees, water and characters are "not built yet". Its log speaks of a `trees` branch that is not public.
- `wide.wgsl` already draws hardware triangles into the same nearest-wins 64-bit picture as the splats, and `hull.wgsl` draws a depth buffer first. Shading looks a material up by splat number, so a tree needs its own material path there.
- Motion between frames comes from depth and the eye's step only. Trees in wind need motion vectors of their own.
- Climate exists as fields: relief, aridity, snow, altitude, rockiness.
- Places are whole steps of 1/256 m. Tree positions must be taken relative to the eye in the same way.

Telperion's side:
- wgpu's web build creates its own device, and no public way to hand it mote's was found in our wgpu 30.0.1 fork. Tree data from our Wasm core drawn by new WGSL inside mote avoids the question.
- Our forest renderer draws 1,024 unique trees in 13.91 ms mean GPU at 1080p with about 1.2 GB (11 Dec 2026).

Arithmetic, not measured:
- At 400 trees a hectare, a circle of 10 km holds about 12.6 million trees, so distant trees cannot each be grown and stored.
- Walking at 1.5 m/s with a grown circle of 100 m needs about 12 new trees a second. Flying at 40 m/s needs about 320, so fast flight must run on the distant form.
- At 1080p and a 50 degree view, a pixel covers 0.00086 of the distance: 0.35 m at 400 m, 0.86 m at 1 km.

## Proposed shape

1. **Placement.** A tree's place, species, seed and age follow from its ground cell's number and the climate there. The same place always has the same tree, and nothing is stored.
2. **Near.** Real grown trees, each from its own seed, as geometry written into mote's picture.
3. **Tree summary.** Each grown tree is reduced to a small grid of quantities that add up: leaf, wood and flower area, the spread of the ways leaves face, and clumping. Leaf colour stays out of the sum, by species and season.
4. **Adding up.** A cell of forest is the sum of the summaries in it, and a coarser cell the sum of its eight children. The look of a cell is worked out from the sums at the end.
5. **Trees not grown yet.** Their summary is predicted from species, age, light and the seed's own draws. The real tree is grown before the form changes, and the predicted size eases to the true one.
6. **Whole regions.** A cell of thousands of trees uses the expected sum for its climate, with the spread that many trees leave.

## Acceptance Criteria for a first prototype

- **R1** Done, see above. The sum is right before any planet work.
- **R2** Done, bar not met for the worst trees; next attempt named above.
- **R3** Done, see above. One Telperion tree and one summed hectare stand on mote's ground, hide and are hidden correctly, and take mote's sun, shadow and air. Looked at from 2 m to 2 km. The hectare changes from sums to real trees with no jump in brightness, and its drawing cost and shimmer in motion are measured.
- **R4** A stand of 1,000 trees placed by the climate rule holds 60 fps at 1080p on the RTX 3080 while walking, with memory stated and the cost of the sums stated separately.
- **R5** One flight from inside the stand to orbit, no visible jump when trees change form, checked by eye and with mote's pop meter.
- **R6** A written verdict: go on, change the approach, or stop, with the measurements.

## Boundaries

- A prototype. From R3 on it is its own repository, a fork of mote with its licence kept. The summary read-out may become a Telperion feature by its own spec.
- No water, no animals, no felling. Wind comes after R5.
- No billboards, and no tree drawn twice under different seeds.

## Decision Context

- Owner, 22 Dec 2026: the distant forest is an aggregate whose input is the unique trees; start the prototype now.
- Host, 22 Dec 2026: the ray tracer is accepted as the truth for brightness in R1, because its shadows are exact and its cover agrees with the renderer. The gap to the renderer is a finding for R3, not a pass.
- Mote's splats are opaque and nearest-wins, while a crown is mostly gaps. A cell that lets light through must be drawn as scattered cover, which may shimmer. R3 tested it: it does, and sums blended along the ray do not.
- Host, 22 Dec 2026: blended sums replace scattered cover for good. They are the only form drawn.
- Host, 22 Dec 2026: finer cells come before R4. A cell is about one pixel wide or less wherever sums are shown, and every size stays a true sum of the same trees: no texture, noise or sharpening on top.
- Contacting mote's author is optional: the licence allows a fork.

## Open Questions

- When R4 starts, and with what memory: cells of one pixel or two, and the change at about 140 m or nearer. Nearer means less sparkle and fewer real trees in memory, and softer trees.
- Whether to leave out of memory what is behind the eye or hidden below the crowns. Not tried.
