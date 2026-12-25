---
id: a-distant-tree-in-the-forest-has-the-light-of-the-tree
title: A distant tree in the forest has the light of the tree itself
after: [a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is, a-distant-spruce-in-three-js-is-as-bright-as-the-tree-itself]
---

## Goal

`a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is` gives distant trees in our forest renderer their full crown. Their light is not right everywhere yet. Measured by its builder on 25 Dec 2026 against full detail, sun ahead, at 50, 100 and 200 m: birch 1.16, 1.16, 1.12; oak 1.07, 1.16, 1.11; beech 0.90, 0.90, 1.03; spruce 0.84, 0.91, 0.96. At 25 m, for a tree without a place among the near ones, birch reads 2.09 and spruce 2.18, about as before that change. Bring the light within 10 %, so that a tree does not change its brightness when its detail changes.

## Acceptance Criteria

- **R1:** The cause of the 25 m readings is found by a run before a cure is built. The builder's guess, not tested, is the thin twigs that full detail draws a pixel wide.
- **R2:** A group shows the wood and the leaves it stands for in the share they are seen in, with the colour and light of each. The core's rule for this is shared with the three.js steps where they have one; there are not two rules.
- **R3:** Spruce, pine, birch, beech and oak are within 10 % of full detail at 25, 50, 100 and 200 m, sun behind and ahead, and their cover stays within 5 %. A value that misses is reported with its cause.
- **R4:** No more triangles, and at most 3 % more card time in the 1,024-tree flight.
- **R5:** Large pictures for the owner, today beside new beside full detail. Review and gate are green, and the landscape page passes its live check.

## Boundaries

- One rule for all species, no correction factor per species.
- Detail limits stay as they are; they belong to `leaf-detail-in-the-forest-goes-only-as-fine-as-the-eye-sees`.

## Decision Context

- Split off by the host on 25 Dec 2026, so that the fuller crowns can land. A trial with one more value per tree for the twigs' share helped birch and oak by about 5 points and cost beech and spruce 1 to 4, so it was not taken.
