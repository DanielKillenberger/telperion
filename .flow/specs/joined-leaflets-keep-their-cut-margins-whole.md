---
id: joined-leaflets-keep-their-cut-margins-whole
title: Joined leaflets keep their cut margins whole
after: [joined-leaflets-stand-on-their-notch]
---

## Goal

Leaflets that are joined at their bases (`leafletJoin` above 0) go wrong in two ways where their margin is not a plain one. Joined by less than a tenth, holes open between them close to the stalk. Joined by about 0.4 or more, each leaflet pinches to a point past the join, crosses over itself and widens again. A joined leaf shall be whole up to the join and run out in plain tips.

Who asked: the host, 30 Dec 2026, after the heart-shaped base of joined leaflets showed both.

## Acceptance Criteria

- **R1:** Leaflets joined by 0.01 to 0.09 with a drip tip, teeth, lobes or rays (`palmate`) lose nothing of the joined part to their margin (under 0.1 %, asked all over each triangle and along its edges), at every level, with 5 and with 40 sections. So do a pointed base and deep pointed lobes. The test is `a_cut_margin_leaves_the_joined_part_whole` in `crates/telperion-core/src/pipeline/foliage/joined/margin_tests.rs`.
- **R2:** Past the join neither margin of a leaflet crosses its own rib, with drip tips of 0, 0.1 and 0.3, cups of 0, 0.5 and 1, leaflets 5, 15 and 50 degrees apart, joined by 0.1 to 0.7. The test is `a_narrow_tip_is_never_drawn_past_its_rib` there. Nor does one where the seam at the join itself lies past the rib (`a_seam_past_the_rib_takes_no_margin_with_it`).
- **R3:** The Chinese windmill palm, the only shipped tree with joined leaves, keeps every corner. Leaves are shown before and after.

## Boundaries

- The core's joined sheet only (`joined.rs`). No new parameter, no renderer change.

## Decision Context

- **What was measured** on master 57e3aea4b, 30 Dec 2026. Share of the joined part that the margin cut away:

  | Joined by | 0.01 | 0.03 | 0.05 | 0.07 | 0.09 |
  | --- | --- | --- | --- | --- | --- |
  | Drip tip | 97 % | 91 % | 84 % | 78 % | 70 % |
  | Teeth | 97 % | 91 % | 85 % | 78 % | 31 % |
  | Lobes | 99 % | 95 % | 89 % | 81 % | 31 % |
  | Rays | 97 % | 95 % | 91 % | 87 % | 80 % |

  It is 0 % everywhere with the change.

  With a drip tip of 0.3 and a join of 0.4 to 0.5, a margin stood up to 1.4 % of a leaflet's length past its rib in a fan of 200 degrees and 8 % in one of 60. Without a tip it was 0.2 % in a narrow fan.
- **The holes come from where the seam is said to lie.** The renderer cuts a leaflet's margin by a place across its blade. The seam was always put three quarters of the way out to the widest point, also where the blade is narrower than that, so the margin was cut inside the seam. The seam now lies within the outline that is left, wherever the margin is cut (host's rule).
- **Following only the blade's width was not enough:** lobes, which cut deeper than the blade narrows, still took 21 % of the joined part. So the seam is looked for in the margin itself, from the rib outwards to the first place where the leaf ends: past a deep notch the next lobe begins, and that is no place for a seam. The finer the lobes or teeth, the more places are asked (both from the review of #588).
- **A seam runs straight from row to row,** and a pointed base curves away beneath it. So both ends of every edge that a level draws in the closed part are drawn in towards the ribs until the edge lies inside the outline (review of #588). It needs no further rows or triangles.
- **The pinch comes from carrying the join too far.** Past the join a leaflet eases from the seam back to its own margin, and the way it still had to go was that of the join, where the blade is wide. On a narrow tip that is more than its half width. It is now never more than that half width (host's rule), where the way leads towards the rib. Where the ribs stand farther apart than the blades are wide it leads outwards and can cross none; limited there too, a fan's leaflets ran out narrower than they should, and its step for middle distance jumped as it was handed over (GitHub's Tests on #588, `a_joined_leaf_morphs_onto_each_coarser_level`).
- **The way in is measured across the blade,** along the leaflet's own side axis. Measured straight from the margin to the rib, it took a cup's lift for room: with a cup of 1 and a tip of 0.3, leaflets 5 degrees apart and joined by 0.5, a margin stood 2.65 mm past its rib (review of #588). The way in had also been counted as no more than the half width at the join. That is gone: where the seam at the join lies past the rib it let the margin stay past it, on four of 500 random leaves.

## Result

Built 30 Dec 2026, on 57e3aea4b.

- After the review: the pointed base lost up to 24 % of the closed part and the deep lobes 12 % in the first build, and both lose nothing now. None of the 500 random leaves changed by it. Of 300 random leaves with lobes, teeth, rays or a tip, joined by 0.005 to 0.095, 84 lost over 0.1 % of the closed part in the first build, up to 35 %, and none does now.
- With the way in measured across the blade, no margin passes its rib beyond the join on 500 random leaves at cups of 0, 0.5 and 1, on either side. Before, up to 7 of 500 did, by at most 1.8 mm.
- **R1, R2:** both tests fail on master (the tip joined by 0.01 loses 97 %) and pass now.
- **R3:** the windmill palm keeps every corner. `holes.jpg` and `tips.jpg` in `.flow/evidence/joined-leaflets-keep-their-cut-margins-whole/` show master above and this below. Holes: a drip tip joined by 0.03 and 0.07, teeth and lobes by 0.05. `pointed-and-lobed.jpg` shows both cases of the review, the first build left and this right. Tips: in a fan of 60 degrees no tip joined by 0.5 and a tip joined by 0.4; in 200 degrees a tip joined by 0.5; with a heart-shaped base in 100 degrees joined by 0.45.
- **What else moves.** Of 500 random joined leaves without teeth, lobes or tip, 89 move: 57 of the 64 joined by 0.42 or more, and 32 of the 436 below that, there by at most 4.5 mm on a leaflet of 100 mm. Above it a corner moves by up to 25 mm and a leaf's area by up to 20 %: these leaves had narrow ends drawn in too far. On 21 more no corner moves, only the leaf's area as it is counted, by at most 1.2 %, or a place across the blade.

## Weak spots

- One leaf of the 500 (heart-shaped base, joined by 0.545) gets 14 corners more: the tips of seven flat far sectors. On master its pinched leaflets covered less than the joined part alone, so those sectors were drawn without tips.
- On a thin pointed base a speck of 0.8 mm at the end of the stalk stays open on a leaflet of 100 mm. The baked outline has no texel that fine, and a single leaflet ends there too.
- On a heart-shaped base the edge from the notch to where the seam is wholly closed is not held in: the lobes stand apart there.
- At 64 lobes and 96 teeth the search takes 28 ms of a leaf joined by 0.01 and 83 ms of one joined by 0.09; the leaf took 26 ms before. At 64 lobes alone it is 20 and 53 ms. It runs once for a species' leaf, and only where the margin is cut.
- The search asks at steps, so a notch narrower than a step could still be missed. None was on 300 random leaves.
- `joined.rs` has 610 lines. It is to be split by a change that only moves code (host).

## Open Questions

- The shared seam itself, up to and at the join, lies past a leaflet's own side axis on 77 of 500 random leaves, by up to 9.8 mm, all joined by less than a third. It is unchanged from master, and this change does not cure it (host).
