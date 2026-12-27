---
id: a-bare-tree-keeps-its-twigs-in-the-distance
title: A bare tree keeps its twigs in the distance
after: [a-tree-in-blossom-blossoms-at-every-distance-in-our-forest]
---

## Goal

A tree without leaves, or with few, keeps the fine haze of its twigs when it stands far off in our own forest renderer. Today its thin twigs vanish with distance, and it thins to its limbs.

## What is known

Since these were measured, `a-distant-tree-keeps-its-twigs-as-bark-not-as-leaf` gathers a distant tree's thin twigs into fewer and wider ones in their own bark, leaves or none. So the first and third point below no longer hold for a distant tree, only for a near one's own twigs. Take R1's table anew before building anything: what is left may be small.

Measured by the builder of `a-tree-in-blossom-blossoms-at-every-distance-in-our-forest` on 26 Dec 2026, on master as well:

- A leaf or flower group stands for the thin twigs around it. A tree without leaves or flowers has no groups, so nothing stands for its twigs.
- A Sargent cherry of 12 years in its thinly leaved summer covers 67 % of full detail at 25 m and 86 % at 50 m. A cherry in bud shows the same.
- Even full detail loses them: the wood of a bare Yoshino covers 36 m2 at 50 m and 14 m2 at 100 m, because twigs thinner than a pixel are not drawn. Full detail in the same picture is therefore no yardstick; the same tree drawn at four times the resolution is.
- Unknown: how large the miss is for a bare oak, birch and beech in winter.

## Acceptance Criteria

- **R1:** Bare oak, birch, beech and cherry of 12 and 40 years are measured at 25, 50, 100 and 200 m against the same tree at four times the resolution: cover and mean brightness, sun behind and ahead. The table is written before anything is built.
- **R2:** At those distances the trees cover within 10 % of that yardstick.
- **R3:** A tree losing its last leaves, or opening its first, shows no jump.
- **R4:** Trees in full leaf cost and look exactly as today. The cost of a bare forest of 1,024 trees is reported before and after.
- **R5:** The owner sees a bare stand at the four distances, today, new and at four times the resolution.

## Boundaries

- Twigs come from the grown tree's own wood, by one rule for every tree. No picture and no stand-in.
- Not the three.js steps, which carry their own twigs.

## Decision Context

- 26 Dec 2026, host: found beside the blossom work, on master too; its own piece of work.

## Open Questions

None.
