---
id: a-tree-in-blossom-blossoms-at-every-distance-in-our-forest
title: A tree in blossom blossoms at every distance in our forest
---

## Goal

A cherry in full blossom looks like one from any distance in our own forest renderer. Today its flowers, and any tree's fruit, are drawn only while the tree has a place among the near ones. Farther away a blossoming cherry, which has no leaves yet, is a bare stick.

## What is known, and how

- Seen on 25 Dec 2026 in `before-after-sun-a.jpg` of `.flow/evidence/a-leaf-corner-is-cheap-to-draw-and-the-forest-s-cost-is/`: the film's Sargent cherry is pink at 5 m and bare at 25, 50 and 100 m, on master and on that change alike.
- Read in the code on master `588ef0a47`: `crates/telperion-render/src/forest/passes/record.rs` draws `slot.organ` only for the trees in `hero_pool`; the forest's foliage arena (`forest/arena/foliage.rs`) takes only the leaves of a tree to `crown_levels`.
- The core already groups flowers for the three.js steps: `crates/telperion-core/src/pipeline/steps.rs` makes a crown of the leaves and one of the flowers and holds both to the tree's cover.
- Unknown: what the flowers' groups cost on the card and in memory, and what a tree with both leaves and flowers does to the arena's tables.

## Acceptance Criteria

- **R1:** Flowers and fruit of a tree without a near place are drawn from the core's groups, by the same rule as its leaves, with their own colour and stage of growth. A test is red on master: a Sargent and a Yoshino cherry in full blossom at 25, 50, 100 and 200 m, sun behind and ahead, cover within 5 % of full detail.
- **R2:** The mean colour of the crown at those distances is within 10 % of full detail in each channel, or the miss is reported with its cause.
- **R3:** The season plays the same near and far: closed buds, open flowers, falling petals and ripe fruit. A tree that gains or loses its near place shows no jump in a slow walk towards it.
- **R4:** Shadows of distant flowers and fruit follow the rule the leaves' shadows have.
- **R5:** Trees without flowers cost nothing more: the checked counts of `cost_tests.rs` and the 1,024-tree flight stay as they are. The cost and the memory of 200 cherries in blossom are reported.
- **R6:** Large pictures for the owner: a stand of cherries in blossom at 25, 50, 100 and 200 m, today, new and full detail side by side. The landscape page passes its live check.

## Boundaries

- No species branch, no stand-ins, no picture of a flower crown.
- One way to group and draw: the leaves' own, not a second arena beside it.
- The three.js steps and Unreal are untouched.

## Decision Context

- 25 Dec 2026, host: a visible fault that 1.0 must not ship with (`telperion-1-0`, R5). The film's hero is a cherry.
- 25 Dec 2026, host: starts after #386, which changes how the workers pack a tree.
- 26 Dec 2026, host: the petals of a near tree cast real shadows too, though a near cherry is 10 to 13 % darker for it. The main stalk a flower hangs on is not drawn far off, and the core's groups stay as they are.
- 26 Dec 2026, host, on R1: the 5 % is missed and the rule stays. The far tree covers up to 7 % more than full detail, by twigs that are there and that the full tree stops drawing once they are thinner than a pixel. The test holds 0.95 to 1.08 of full detail, and 0.93 to 1.02 of the tree on a picture four times larger.
- 26 Dec 2026, host, on R2 and R3: the brightness at 25 m (1.8 to 2.1 of full detail) and the dimming of a tree that gets its near place at about 20 m have one cause, the twigs a far tree is drawn without. They belong to `a-distant-tree-in-the-forest-has-the-light-of-the-tree`; the numbers are in this spec's `RESULT.md`. The loss of a bare tree's twigs has its own spec, `a-bare-tree-keeps-its-twigs-in-the-distance`.
- 26 Dec 2026, builder: near flowers are drawn without the forest's haze, on master too, so green misses R2 by 17 % at 200 m against the sun. Reported, not mended here.
- 26 Dec 2026, builder, from the review: fruit that ripen more than a quarter apart make crowns of their own, up to four, each of its own ripeness. What a blossom looks like is seeded by the tree that bears it, since its row moves when a tree comes.

## Open Questions

None.

## Friction

Two entries, in the evidence folder's `FRICTION.md`:

- A narrow compile waited half an hour behind another checkout's jobs, while a 2 GB `cargo check` got through and found every error: proposed, one line in `docs/heavy-queue.md`.
- A gate started beside a review was thrown away by its findings: no change, the builder starts it after the review.
