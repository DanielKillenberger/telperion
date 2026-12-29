---
id: a-distant-tree-in-the-forest-has-the-light-of-the-tree
title: A distant tree in the forest has the light of the tree itself
after: [a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is, a-distant-spruce-in-three-js-is-as-bright-as-the-tree-itself]
---

## Goal

`a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is` gives distant trees in our forest renderer their full crown. Their light is not right everywhere yet. Measured by its builder on 25 Dec 2026 against full detail, sun ahead, at 50, 100 and 200 m: birch 1.16, 1.16, 1.12; oak 1.07, 1.16, 1.11; beech 0.90, 0.90, 1.03; the new spruce of 0.6.0 0.84, 0.93, 0.97. Those of birch, oak and beech are from before 0.6.0's faster falloff of `tree_within` was joined in, which made them up to 3 points darker with the sun behind. At 25 m, for a tree without a place among the near ones, birch reads 2.09 and the new spruce 1.80 (1.30 with the sun behind). Bring the light within 10 %, so that a tree does not change its brightness when its detail changes.

## Acceptance Criteria

- **R1:** The cause of the 25 m readings is found by a run before a cure is built. The builder's guess, not tested, is the thin twigs that full detail draws a pixel wide. For the spruce at 50 m, the share of the sun behind a group (`lit`) explains 2 of the 5 points it lost against master; the rest is unexplained, and 0.6.0's lean of the needle strips in three.js is an untried candidate.
- **R2:** A group shows the wood and the leaves it stands for in the share they are seen in, with the colour and light of each. The core's rule for this is shared with the three.js steps where they have one; there are not two rules.
- **R3:** Spruce, pine, birch, beech and oak are within 10 % of full detail at 25, 50, 100 and 200 m, sun behind and ahead, and their cover stays within 5 %. A value that misses is reported with its cause.
- **R4:** No more triangles, and at most 3 % more card time in the 1,024-tree flight.
- **R5:** Large pictures for the owner, today beside new beside full detail. Review and gate are green, and the landscape page passes its live check.

## Boundaries

- One rule for all species, no correction factor per species.
- Detail limits stay as they are; they belong to `leaf-detail-in-the-forest-goes-only-as-fine-as-the-eye-sees`.

## Decision Context

- 28 Dec 2026, builder of `a-step-s-needles-are-as-bright-as-the-tree-s-from-both`: the share of the sun a conifer's group lets through, worked out as if its leaves were strewn evenly (`CrownPiece::lit`), is a third to a half of what the tree lets through, here as in the three.js steps, where it is now counted (`Tree::lit`, `pipeline/steps.rs`). Three more causes were found there: the group's leaf needs the leaf's own mean gloss, only the side a needle shows, and a needle's round turn.

- 27 Dec 2026, builder of `a-lobed-leaf-s-steps-cover-what-the-tree-covers`: the oak at 50 m against the sun averages 0.93 over eight seeds (0.84 to 0.98), and 0.94 before its groups were sized by the leaf's outline. Letting all of the sun through a group (`lit` = 1) makes it 1.10 over four seeds, where it is 0.94 with it. So `lit` takes 17 points where about 10 would be right. The oak's bar in `far_cover.rs` goes back from 0.94 to 0.95 with this spec, asked over several seeds.

- Split off by the host on 25 Dec 2026, so that the fuller crowns can land. A trial with one more value per tree for the twigs' share helped birch and oak by about 5 points and cost beech and spruce 1 to 4, so it was not taken.
- 25 Dec 2026, host: #384 merged with the spruce's .840 at 50 m against the sun as a named exception.
- 25 Dec 2026, host: start after the leaf detail sweep, because its limits decide which groups are seen.
