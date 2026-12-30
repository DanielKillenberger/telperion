---
id: a-leaf-keeps-its-tone-for-life
title: A leaf keeps its tone for life
---

## Goal

A leaf's shade, bend, margin and mirroring were drawn from its place in the tree's list of leaves. Whenever a tree gained or lost a leaf, practically every other leaf took another shade: seen in Play Year as a crown that flickers. A leaf's tone shall be its own for life.

Who asked: the host, 30 Dec 2026, after the palm's fans were seen to change colour from picture to picture.

## Acceptance Criteria

- **R1:** From one Play Year picture to the next every leaf that stays keeps its key, on the birch, the oak, the date palm and the windmill palm. Tests: `a_leaf_keeps_its_key_through_a_year`, `a_frond_keeps_its_key_through_a_year`.
- **R2:** A leaf's look goes by its key and not by its place in the list, in our renderer (`leaves_listed_the_other_way_round_look_the_same`) and in three.js (`keeps a leaf's tone where the leaf has another place in the list`).
- **R3:** The same leaf has the same key in the whole tree and in every step (`a_leaf_has_its_key_in_every_step`), and the same tone in three.js (`gives a leaf one tone on the whole tree and in every step`).
- **R4:** A leaf takes 12 bytes as before, and the Wasm module stays under its ceiling.
- **R5:** Which leaves are drawn far off follows the key, and thinning by distance shows no steps.
- **R6:** One palm frond, large in the picture, is looked at over its last growth for a tick of its size. What is seen is told to the host; a cure is not part of this.

## Boundaries

- No new parameter and no byte more for a leaf.
- `foliage.wgsl` and `cluster.rs` are changed as little as they can be: another branch changes them too.

## Decision Context

**The fault, measured** on the birch and the oak at 40 and the windmill palm at 17. At each of three steps of Play Year 100 % of the leaves that stay changed tone, by about 30 % in brightness on average. On the windmill palm 7 to 98 % of the fronds did.

**Where the key lives** (host). Ten bits: the lowest two of each of the leaf's three places and the lowest four of its size. What is stored is the nearest place and size that carry the key, so every older reader still works. A place is off by at most two of its steps (three at the very edge of the box) and a size by at most 1/128. Turned down: three bits of each place, which move a leaf farther on a wide crown, and four bytes more, a third on top of all leaf data.

**What the key is made of** (host): the key of the limb or the frond and the leaf's seat number there.

**Far leaves** (host). A leaf's turn to be left out is its key, and among leaves of one key a hash of its words. So the same leaves stay as the tree grows, and the share drawn still goes in fine steps.

**`placements` of a step is `keys`** (host). For a leaf it holds the key, for a flower its number as before. A name that no longer compiles is better than a colour that is quietly wrong.

**Wider limits of the tests that measure storing.** Four tests allow what the key costs on top of their old limits, two steps of place and 1/128 of size. The owner approved it twice on 30 Dec 2026.

- "Yes, widen the five limits by exactly that amount", told that a place moves by 0.7 mm and a size by 0.9 % at worst. Three of the five need it: `every_preset_placement_round_trips_inside_r2` (0.67 mm measured), `a_rested_leaf_decodes_within_the_margin_it_was_rested_by` and `every_frond_leaflet_on_the_walk_lies_on_drawn_wood`. The other two, `the_pose_rows_leave_every_petiole_on_its_twig` and `rosemary_axils_follow_basal_retention_at_every_detail`, ask where a leaf was laid. They now read that before it is stored and keep their old limits, as do the other tests that ask it.
- "Yes, widen this one by exactly that amount", for `contact_precision_at_every_scale`: from half a step to two and a half. On its beech at natural size that is 0.24 mm where it was 0.05, or 0.35 % of the smallest leaf where it was 0.07 %, and the same share at every scale. The two ignored measurements of the giant trees share the check.

**A leaf near the ground** is laid as if it may be larger or smaller by 1/128, in proportion to the room below it. Taken off its whole reach, that share left a young fan leaf no way to lie, and it sank 12 cm into the ground. The plan of a frond's space grows each side of a leaflet's box by its own 1/128, not every side by that of the longest: the palm's plan came out 6.8 % too large. It lays a leaflet by the same step of storing as the tree does; without it one leaflet lay 1.2 mm outside its box.

**A cut tree and the tree grown again** (host, 30 Dec 2026: cure the cause, the bar of one leaf stays). The grower asks of the place where a leaf was laid whether the saw took it; the standing tree asked of the stored place, which the key moves. They then disagreed about a leaf at the very cut. Now a tree that is to be cut gets each leaf's laid place with it, keeps how far along its limb that is, and drops the place. That takes 12 bytes a leaf while it is built and none after: the 8 bytes a leaf the standing tree had held only the limb. The peak of building one rises by 0.77 MB of 8.0 for a birch of 20 years and by 2.7 of 33 for one of 40. Of 60 cuts through 12 birches none is a leaf apart; with the key and without this cure 9 were, and 4 before the key.

**A palm cut through its crown** loses the whole crown, as the grower takes it: a frond falls with the apex that bears it, however low it hangs. Before, the standing tree asked each leaflet's own place, and those below the cut stayed. Found by the review; older than the key. A leaf along the stem falls by where it stands there: a date palm given such leaves keeps the same number of them as when it is grown again, with its crown and without, at three heights each.

**The key does not choose which leaf a group looks like** (found by the drawing gate, 30 Dec 2026). A group of leaves far off takes its colour and its face from its largest leaf, and a key makes a leaf up to 1/128 larger or smaller. Among a cypress's nearly equal leaves the key chose, and the far tree turned a tenth darker. A leaf now counts as larger only beyond what a key can add; of leaves alike the first is taken, as before the key.

**A flower has no key.** Its turn to be dropped far off read one out of its place and size, in 64 coarse turns. It goes by the hash of its words again. In the forest, where a crown of flowers is gathered into groups as one of leaves is, each flower is given a key from where it stands.

**Thinning, measured** on a birch, an oak, a spruce and a date palm of 15 years: the share of leaves drawn is off the share asked for by at most 0.0085, within chance, and the area drawn by at most half a percent of the crown.

**A growing frond, looked at**: twelve pictures of one windmill palm frond of 0.88 m, 1,000 pixels large, over its last 27 days of growth, compared as stills. No tick is seen. Its stored size goes in steps of 1.3 %, about 11 mm, four of them in that time, and its foot drifts 6 to 9 mm from one picture to the next. Accepted by the host.

## Open Questions

- **Unreal** varies a leaf by the engine's own random number of an instance. Not measured. *(owner: host)*
- **Flowers and fruit** still vary by their place in the list. *(owner: host)*
- **The limb's share** of a leaf's colour goes by the limb's number, which changes as the tree grows: 4 to 6 % in brightness on average, where the wind maps are loaded. *(owner: host)*
