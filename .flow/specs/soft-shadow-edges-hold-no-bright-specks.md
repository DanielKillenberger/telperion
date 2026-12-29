---
id: soft-shadow-edges-hold-no-bright-specks
title: "Soft shadow edges hold no bright specks"
---

# Soft shadow edges hold no bright specks

## Goal

Where the leaves of a crown throw a soft shadow on the ground, the half shadow is even. Today small bright rectangles stand in it, each lit as if nothing were over it. Seen from close by, the shadow of a thin twig on the trunk breaks into dark squares for the same reason.

## What is known, and how

- Seen on 27 Dec 2026 in the ground view of the 1,000-tree wood and in one of 60 trees. The commit right before #417 (7ed786107) has the same specks in the same places as #417 and as today's master, so the faster lighting of leaves did not bring them. The state before #178 (37df24f6d) has none.
- The cause, proven on 27 Dec 2026: `pcss_main_shadow` in `common.wgsl`, which lights the single tree and the plain ground, first takes eight samples of the shadow map to learn how far away the thing before the sun is. Where all eight miss, it calls the place fully lit and never makes the filtered lookup, which would have found the leaves between the samples. Its sample pattern is always the same, so the misses form rectangles as large as a texel of the map. With that early return off (the search's miss taken as something far away, so that the lookup is made at its widest) the specks are gone from the same picture of 60 trees, the half shadows end softly where they ended in steps, and I saw no other difference in the ground's shadow.
- The test of R2 on master: of 65,536 places 48,921 are in half shadow, and 23,114 are lit more than the leaves over them let through, by up to 82 of 255.
- From reading: the forest's near shadow has the same early return three times, for leaves and wood (`forest_near_pcss`), terrain (`terrain_near_pcss`) and undergrowth (`growth_near_pcss`). There the pattern turns from pixel to pixel, so a miss would show as grain.

- Seen again on 29 Dec 2026: a thin, jagged dark line on the trunk of the ordinary tree (seed 42, 1.5 m away), and square-edged breaks in the shadows on the Japanese maple's trunk. The line is the shadow of a twig: it moves with the sun, and the mesh, the ambient occlusion and the contact shadow have no part in it.
- Two faults add up there. The search misses the twig, or finds another caster and so a wrong distance; that makes the squares. And the twig is thinner than a texel, so the map holds only pieces of it; that makes the gaps between the dashes, and a map of 8,192 closes them.
- In the forest's near shadow the same squares stand on a maple's trunk seen from 1.5 m, since its pattern no longer turns from pixel to pixel.

## Acceptance Criteria

- **R1:** (Done, see above.) The cause is proven by a run: with the early return off, the specks are gone from the same picture, and nothing else in it changes that a person would notice.
- **R2:** A test draws leaves apart into the shadow map, all at one height, so that every place under them has one right half shadow, and asks that no place is brighter than that. It fails on master and passes after the repair.
- **R3:** (Set aside by the host on 29 Dec 2026: the forest's lookup is changed on a branch of its own.) The lookup stands once in the code. The single tree, the plain ground, the forest's leaves and wood, the terrain and the undergrowth all use it, and the test of R2 covers both maps it is used on.
- **R4:** (Replaced by R7.) A place with nothing near it before the sun takes no more samples than today, unless measurement shows that this cannot be had; then the host decides. The wood's ground view and its view from above are measured in pairs against master, and any added time is reported.
- **R5:** (Replaced by R8.) Before and after are shown at the same size for the wood's ground and for one tree on the plain ground.
- **R6:** A second test draws twigs hardly wider than a texel, 0.2 m over the bark, and asks that their shadow is as the filter alone draws it, at the filter as shipped and at its widest, and that no shadow jumps while the eye draws off. It fails on master and passes after the repair.
- **R7:** The ordinary tree in leaf, whole, at 1600 x 1600 takes at most 0.1 ms longer, by three readings. What it costs close by is measured and stated.
- **R9:** A forest pays nothing: a flowering cherry close up in the landscape takes as long as on master, within the noise, and its picture is the same to the byte. The single tree's cured pictures do not change by it.
- **R8:** Before and after are looked at for the ordinary tree, the Japanese maple, a birch in leaf and a Norway spruce, whole and close by.

## Boundaries

- How wide a half shadow gets, and how large the maps are, stay as they are.
- No new setting.
- The forest's own lookups (`forest_sunlight.wgsl`) are not touched.

## Decision Context

- 27 Dec 2026, host: its own spec and branch, since the fault is on master. Cheapest repair first: where all samples miss right beside half shadow, more samples only there, or the ordinary filtered lookup instead of "fully lit"; not more samples everywhere. One shared function, not four repairs.
- 27 Dec 2026, host: this stops at the spec, the proof and the failing test (`a_place_in_half_shadow_is_never_lit_in_full` in `shadow/kernel_test.rs`), because the ground view's speed comes first for 1.0. The repair is not begun.
- For the repair: the lookup at its widest wherever the search misses is one line and passes the idea of R2, but every sunlit place then takes the lookup's twelve samples more, against R4. Its cost is not measured.
- 29 Dec 2026, by measurement: the lookup at its widest where the search misses passes R2 but leaves the line on the trunk as broken as before, since a twig close by throws a narrow shadow. Hence R6. The search itself has to find the twig.
- 29 Dec 2026: the search asks at the twelve places the filter reads at its widest and at four round the place, four texels each. Then a place is called fully lit only where the filter would find it so. Fewer fail: without the two inmost places R2 finds 276 places too bright, and with one group over the place instead of four, twigs beside it are missed at the widest filter setting.
- 29 Dec 2026: that search everywhere cost the whole tree 0.37 ms, and only where the old one finds nothing 0.20 ms with squares left on the maple. So it runs where a texel of the map covers more than two pixels, which is where its edges can be seen; further off the old search stays. Between 2 and 2.25 pixels, an eighth of the way to the tree, the two blend: switched at one distance, a shadow would appear at once while one walks (by 255 of 255 in the test, 15 with the blend).
- 29 Dec 2026, the cost of the final form over master (RTX 3080, 1600 x 1600, vegetation pass, the ordinary tree in leaf, mean of three): whole, 2.26 ms for 2.27, within the noise; its trunk from 1.5 m, 1.68 for 1.43 (+0.25); about twice as near as the whole tree, 3.28 for 2.93 (+0.35), where the blend and the closer search both cover much of the picture. The whole birch is the same picture to the byte; one pixel of the whole spruce differs by one step.
- 29 Dec 2026, the twigs' test: places lit wrongly at the shipped and the widest filter, 2,086 and 4,452 on master, none after. The search with one group over the place had 9 and 198.
- 29 Dec 2026, by reading, here and on the landscape's branch (af8ef0da4): none of the 19 `forest_*.wgsl` files reaches the changed lookup. The forest reaches it through two shaders it shares with the single tree: the flat ground, where no ground is sculpted (`scene.wgsl`), and the flowers and fruit of a tree seen close up (`foliage.wgsl`). The landscape's walk always has sculpted ground, and its four species (oak, birch, beech, spruce) set no flowers; a tree a visitor planted there may flower. So the host dropped the timed walk for the figure of R9.
- 29 Dec 2026, R9, what a wood with flowering trees near by pays: one Yoshino cherry in bloom on the landscape's ground, nothing else grown there, 2560 x 1440, RTX 3080, the native forest renderer, vegetation pass, medians of 60 frames, three runs each by turns. The eye 1 m from its crown 11.91 ms for 11.06 (+0.85), at 3 m 10.97 for 10.12 (+0.85), at 6 m 9.60 for 9.00 (+0.60). Above 0.5 ms, so the host decided.
- 29 Dec 2026, host: in a forest the old search stays; the single tree keeps the cure. What a forest draws with the single tree's shaders goes the same way as its leaves, wood and sculpted ground: the flat ground, and the flowers and fruit close up, all keep the old search.
- 29 Dec 2026: the shaders of a forest are built without the closer search, by one constant (`CLOSE_SEARCH`). Told so by a number in the frame's block, the picture was the same, but the search it passed by still cost the cherry 0.28, 0.32 and 0.12 ms (eight runs each). Built without it: 10.88 ms for 10.84 at 1 m, 10.06 for 10.02 at 3 m, 9.10 for 9.09 at 6 m (eight runs each by turns, standard error 0.02 to 0.10). The cherry's three pictures are those of master to the byte, and the six of the ordinary tree, maple, birch and spruce are those from before this step.
- 29 Dec 2026, host: up to 0.1 ms for the whole tree is accepted, and so are 0.25 and 0.35 ms close by: a shadow must not jump while one walks. No larger map, so the twig's shadow stays dotted where the map has lost it.

## Open Questions

- Clean shadow edges in a forest wait for the forest's own lookup (`forest_near_pcss`). The plain route, the single tree's closer search, costs a flowering cherry close up 0.85 ms at 1 and 3 m and 0.60 ms at 6 m.
