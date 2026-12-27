---
id: a-clear-trunk-comes-from-the-tree-s-neighbours
title: A clear trunk comes from the tree's neighbours
after: [trees-lose-their-hidden-waves-and-walls]
---

## Goal

A trunk is bare today because a rule makes every limb below a set height dearer to keep. That height is the outcome itself, entered as two parameters. In nature the cause is light: trees standing around take it, and low limbs that no longer earn their keep die. The growth law already kills such limbs; a tree drawn alone simply never stood in shade. This change gives it the wood it grew up in, by one parameter, and takes the height rule away. The owner decided it on 27 Dec 2026: "Yes, build it, and show me all twelve first."

## Acceptance Criteria

- **R1:** `/traits/form/neighbourCloseness`, 0 to 1, replaces `crownClearFrac` and `crownClearStrength`. The multiplier on a limb's upkeep below a height, its sharpening under an arrested crown and its extra by seed are gone from the code. At 0 the tree grows as in the open.
- **R2:** The parameter acts only through the light of each year: the tree stands in a gap of an even wood (Decision Context, "The wood"). Bare trunk rises by degree with it, over seeds, for every shipped species that has limbs.
- **R3:** Where something really stands outside the tree, neighbours' crowns or solid obstacles, each direction of the sky is darkened by the darker of that and the parameter's wood, never by both. A tree in the middle of a planted wood is not barer than the same tree there with the parameter at 0, beyond what seeds differ by.
- **R4:** The parameter's wood never darkens the drawn tree: it says how the tree grew, not where it stands.
- **R5:** A tree saved with the old pair opens, its pair turned into the nearest closeness. The largest and the median change of bare trunk over the library are recorded here, with pictures of the three worst.
- **R6:** Studio has one slider where the clear trunk was, "Grown among neighbours", from "in the open" to "in a dense wood". An untouched species keeps its own value.
- **R7:** A tree in a wood is not shorter than in the open by more than the measured remainder recorded here, by a cause and not by a height entered per species. *(Rule before the host.)*
- **R8:** The owner sees all twelve species before any merge: today, new and in the open, two seeds each, same age and camera, one large picture at a time, with height, crown radius, trunk thickness and bare share, and a plain word where the new tree is worse.

## Boundaries

- The spruce's wall and the crown ceiling stay (owner).
- Limb posture is another piece of work.
- **Known gap:** a broad crown on a high bare trunk, as an old pine in a park has it. Its cause is a youth in a wood and an old age in the open, which needs a second value. Not built.

## Decision Context

**The wood.** The tree stands in the middle of a round gap in a level wood. The gap's radius is 0.15 × the tree's height ÷ closeness. The wood is 0.7 of the tree's height tall, because the tree we draw is the one that got ahead of its neighbours; its leaves fill the upper half of that evenly, five layers deep, and take light as the tree's own do. For each of the nine sky directions a ray leaves the gap at some height and pays for the leaf above it along its slant.

0.15, 0.7, one half and 5 are chosen, not sourced. Tried for the height: 1.0, 0.85 and 0.7 of the tree. At 1.0 the neighbours shade the top as well: the pine at 80 years stood 9.5 to 10.2 m tall instead of 12.8 (one seed). Leaves from 0.3 of the wood's height up instead of 0.5 gave nearly the same trees. Also tried and dropped: rings of copies of the tree at touching distance. They clear the trunk only once they starve the whole tree (pine at 80: trunk 0.26 m instead of 0.47).

**Bare trunk by closeness**, throwaway code, medians of six seeds at 80 years. The share of the height below which 3 % of the leaves hang:

| Species | Before | Open | Gap 0.5 | Gap 0.25 | Gap 0.15 |
|---|---|---|---|---|---|
| Scots pine | .57 | .17 | .35 | .48 | .55 |
| Yoshino cherry | .68 | .29 | .39 | .54 | .58 |
| Silver birch | .26 | .12 | .13 | .20 | .30 |
| European beech | .25 | .10 | .10 | .23 | .30 |
| Oregon white oak | .39 | .30 | .33 | .40 | .51 |
| Weeping willow | .45 | .28 | .40 | .55 | .58 |
| Japanese maple | .41 | .26 | .56 | .60 | .60 |
| Laurelin | .52 | .29 | .45 | .54 | .55 |
| Telperion | .48 | .27 | .42 | .59 | .60 |
| Ordinary | .14 | .09 | .08 | .20 | .30 |
| Norway spruce | .07 | .01 | .01 | .19 | .34 |

The cherry's .58 against .68 is enough (host): no special case.

**The seed's own variation.** A seed shifted the clear height by up to 40 %. It now shifts the closeness by as much.

**How shade reached a tree before.** Landscape grows each tree every year under last year's crowns of up to eight nearest trees within 25 m. Alone it has an open sky, at an edge shade from one side, in the middle shade all round; the height rule acted on top in all three. Three.js models grow alone. In Unreal a tree grows alone unless the game passes boxes with `SetGrowthObstacles`.

## Open Questions

- **Does the leader answer the lost side light, and does the forking height term go?** *(owner: host)* Measured and asked on 27 Dec 2026.
