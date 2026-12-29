---
id: a-cut-tree-always-hands-its-lead-on
title: A cut tree always hands its lead on
after: [a-clear-trunk-comes-from-the-tree-s-neighbours, games-cut-trees-and-see-real-wood]
---

## Goal

A spruce that loses its top gets a side branch as its new leader. In 2 of 36 spruces none takes over, and the tree stays headless: cut at 5.04 m it stands at 5.28 m fifteen years later, where its neighbours reach 11 to 14 m.

## Acceptance Criteria

- **R1** Every one of the spruces of seeds 1 to 36, cut at 25 years at 0.6 of its height, is led by a side branch, and the count of headless trees leaves `a_topped_spruce_is_led_by_a_side_branch`.
- **R2** A cut that takes no leader hands the lead on as before. What is drawn differs only in the twigs of a branch given the lead, which keep their places for that year (R3).
- **R3** A branch that is given the lead keeps its needles where they were for the year of the cut (added 29 Dec 2026, from review round 6, S9).

## Boundaries

- Only who leads after a cut. Not how much a cut takes, nor how its face looks.

## Decision Context

**Cause (measured 28 Dec 2026).** A cut runs in passes, because a tree springs up when it loses load. The first pass gives the trunk's order to the nearest side branch's tip (`hand_on` in `grow/damage.rs`). The tree rises, that tip stands in the cut region, and the next pass takes it. Then nobody inherits, in one of two ways:

- Seed 30: the tip is shortened. The walk from its end toward the root stops at once, because the wood below it still has the branch's own order.
- Seed 13: the tip goes whole. It is not counted as the end of an axis at all, because its order differs from the wood it stood on.

The fault is older than the law by which limbs are given up: 3 of the same 36 trees before it.

**Since "A cut tree saved and grown again has the leaves it had" (#510).** A cut tree no longer springs up within the cut, so the cause above is gone and all 36 spruces are led without this change too. What is left for it is the leader that is cut years after it took over, and the face where a leader is taken off at its foot. The host keeps it for those (29 Dec 2026).

Built on 28 Dec 2026, after "A cut limb keeps its width". With that change the woken buds of the headless tree of seed 30 bore 11.5 % of its shoots, over the test's tenth, and the owner let the tenth be asked only where a side branch leads. Now one leads on every tree, so every tree is asked again; the number is the same.

- An heir that is cut counts as the end of the axis it was handed, with that axis's order. The walk from it goes down through the branch it stood on to the trunk, and passes that branch only while no other leader is found. Nothing changes on that branch itself.
- A lower order than the wood it stands on does not make a shoot a leader: a bud woken on a side twig bears one of order one. A leader is told by an order of nought on a branch, by going on from wood of another order, or by having been given the lead in this cut. A side twig that was given a branch's lead, not the trunk's, is not told from such a shoot in a later year; cut then, it is handled as before this change (review, S1).
- The tip of seed 13 was not taken at its joint, as this spec first said: it went along with the twig it stood on. So the order of a lead is read through all the wood that goes.
- An heir taken off at its own foot leaves the branch an open end. It gets a cut face now; before it had none. The end is marked as open too, so the face is drawn (review, S3).
- The same holds for a leader that is cut years after it took over.
- An axis with a living tip keeps its lead: a shoot cut beside it ends nothing below its foot (review, S5). Any tip of the same or a lower order counts, a woken shoot too, so a side twig that lost a branch's lead may keep it by such a shoot. A woken shoot has order one, but on wood within a metre below the end of a cut axis, where it takes the order of the wood it stands on: there, on the trunk, it leads the tree.
- **R2 narrowed (host, 29 Dec 2026).** It asked for the same tree bit for bit wherever no new leader is cut. R3 moves needles of a new leader after any topping, back to where they were shown, and what was shown must stay where it was shown: that outranks the bits. A second cut in the same year decides by these twigs too, so it may take slightly different leaves than it did with #510 alone.
- Under kept needles a side branch bears more twigs than a leader. A branch given the lead was told as a leader at once, so a spruce opened again had 15 to 30 needles in other places than the one shown. A limb's order before the year's first cut is remembered with the rest (`Hung`), 32 bytes a limb where it was 24, and its twigs follow the new order from the next year on.

## Result

- **R1:** all 36 are led, as are seeds 42, 123 and 1001. On top of #510, seed 13's leader stands at 8.11 m at 40 years and seed 30's at 9.77 m, and the woken shoots bear 5.7 and 6.0 % of the leafy shoots. The most on any of the 39 is 6.3 %, seed 15.
- **R2:** measured on top of #510 before R3 was built, on the grown trees. 192 trees (spruce, oak, maple and the plain tree, 16 seeds, cut at 0.4, 0.6 and 0.8 of their height) were cut, grown five years and cut again at 0.8. None differs after the first cut. 6 differ after the second, 4 maples and 2 oaks, and two of those maples (seeds 1 and 14, cut at 0.8) have a leader where they had none; all others are the same to the bit. Before #510 it was 5 and 8.
- The number of cut faces is the same in all of these cuts. Whether each face looks the same was not compared.
- **R3:** a spruce of 25 years, seed 3, cut at three heights, opens with every needle in its place (`a_new_leader_keeps_its_needles_for_the_year`). Over 56 cuts in seven species 47 now have the same leaves to a millimetre, 40 before. A drooping limb the saw grazes is still the largest difference: 854 needles of 14,355 on the spruce of seed 11 cut at 2.68 m.
- A tree may still have no leader. The plain tree of seed 11, cut at 0.4, keeps no living tip at all, and some maples had none before the cut.
- Two tests are red with the grower of #510: `a_new_leader_cut_in_its_turn_is_followed`, on both maples, and `a_leader_cut_at_its_foot_leaves_a_face`. `a_topped_spruce_is_led_by_a_side_branch` allows no headless tree any more. Two more hold what must not change: `a_woken_shoot_on_a_twig_is_no_leader` and `a_lost_lead_leaves_a_living_branch_as_it_was`.
- The heirs a cut remembers from pass to pass may have no use left, since nothing moves between passes. Not looked into.
