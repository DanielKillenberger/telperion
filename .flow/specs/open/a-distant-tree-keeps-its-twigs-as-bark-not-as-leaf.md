---
id: a-distant-tree-keeps-its-twigs-as-bark-not-as-leaf
title: A distant tree keeps its twigs as bark, not as leaf
---

## Goal
A tree in our forest looks the same from afar as it does near: its thin twigs stay twigs, in the colour of its bark, and its leaves keep their own size. Today a distant tree with many twigs and few leaves turns into a leafy one with large, pale leaves.

## What was measured (27 Dec 2026)
Beyond a certain distance the forest leaves out every twig under 14 mm radius (`thinnest_far`, `crates/telperion-render/src/forest/curve_arena/pack.rs`) and widens the leaves until they hide as much sky as leaves and missing twigs did together (`Bearer::of`, `crates/telperion-render/src/forest/tree/blossom.rs`; `crown_levels`, `crates/telperion-core/src/pipeline/steps/levels.rs`).

- Thin twig area over leaf area, by tree: an old lantern-shaped tree with few leaves 2.63, big sagebrush 0.51, American witch hazel 0.22, hawthorn 0.12, umbrella thorn 0.11.
- The lantern tree at 14 m: twigs 11.1 m2, leaves 4.2 m2, so its leaves are drawn as 12.4 m2.
- A trial that keeps one twig in four, four times as wide and in its own bark, brings back the true picture for the lantern tree and the umbrella thorn. On sagebrush four times is too coarse: the widening needs a limit.
- Two simpler answers were tried and fail: leaving the twigs out without widening the leaves makes the crown too thin, and tinting the leaves with bark colour keeps them too large.
- Not explained yet: an Italian cypress is almost bare from 68 m.

## Acceptance Criteria
- R1: A distant tree's leaves are widened only for leaves that are not drawn. No twig area goes into leaf area anywhere.
- R2: Distant twigs are the tree's own, chosen from what it grew, drawn wider in their own bark so that they hide the sky the left-out ones hid. The widening has a limit; beyond it more twigs are kept.
- R3: Further out the twigs get fewer and wider in steps that do not show while walking.
- R4: The rule is one, for every tree by its own twig and leaf areas. No species and no kind of tree is named.
- R5: A test compares the distant tree with the full tree from the same camera, in covered sky and in colour, for the five trees above, and fails on today's code.
- R6: The Italian cypress at 68 m: the cause is found from a run. It is repaired here when it is the same rule, or gets its own spec when it is not.
- R7: Memory and time per frame for the Landscape page's forest are measured before and after on the same machine. A cost over 5 % is brought to the host before review.
- R8: The live pages are checked in a browser, streaming included.
- R9: Before and after pictures of the five trees and of the forest page are shown to the owner before the merge.

## Boundaries
- No pictures of trees and no stand-ins: distant trees come from the growth itself.
- The steps for Three.js (`buildThreeSteps`) are looked at only where they share the rule.

## Decision Context
- Asked for by the host on 27 Dec 2026 from a fault found while filming trees from across the whole tree space.
- A distant tree is never a stand-in (owner, 22 Dec 2026).

## Open Questions
- How many steps of twig grouping are needed. The builder measures and proposes.
