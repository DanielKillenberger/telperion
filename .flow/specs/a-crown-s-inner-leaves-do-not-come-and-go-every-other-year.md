---
id: a-crown-s-inner-leaves-do-not-come-and-go-every-other-year
title: "A crown's inner leaves do not come and go every other year"
---

## Goal

When a tree grows on year by year, a part of its crown that carries leaves this year still carries them next year, unless the shoots there have really died back. Today the European beech's inner crown is full one year, bare wood the next and full again the year after, for as long as it grows (owner, 26 Dec 2026: "on the beech when i click grow from here the foliage flips from center to outside (only parts) for each each year. Just default setting and press grow from here"; the first report was "as you grow trees the foliage flips in and out of existence for 1 year each").

## What was measured (host, 26 Dec 2026)

**Seen.** Studio, `/tree/european-beech`, default settings, "Grow from here", recorded right after each draw. The centre of the crown is bare in years 41, 43, 45 and 47 and full in 40, 42, 44, 46 and 48. Each year is drawn once, whole, so this is not a within-year pose.

**In the grown tree, not the drawing.** The published package (0.6.0), `build` at each whole age, leaves counted in half-metre cells. A cell flips when it holds at least 20 leaves in one of three years running and the middle year has under half of the smaller neighbour or over twice the larger. The number is the flipped leaves as a share of all cells' largest counts.

| Species | Flipping share, successive years from the preset's age |
|---|---|
| European beech, from 40 | 22.2, 28.4, 30.7, 32.3, 33.0 % |
| Oregon white oak, Norway spruce, Scots pine, Japanese maple, Yoshino cherry | 0.0 to 0.1 % |
| Silver birch | 0.2 to 0.5 % |
| Weeping willow, date palm | 0.3 to 0.5 % |
| Telperion, Laurelin | 0.5 to 1.3 % |

The beech's total moves too: 90,602, 90,658, 96,896, 97,592, 90,740, 103,580, 84,204 leaves at ages 40 to 46.

**One parameter changed at a time on the beech (three triples from age 40).**

| Change | Flipping share |
|---|---|
| none | 22.2, 28.4, 30.7 % |
| `/traits/wood/lightHalf` 0.095 to 0.15 | 7.5, 12.2, 16.7 % |
| `/traits/form/apicalControl` 0.12 to 0.4 | 14.0, 22.5, 27.8 % |
| `/traits/form/fineShootLeafM2` 0.009 to 0.02 | 16.6, 20.5, 25.3 % |
| `/traits/form/branchReadiness` 4.45 to 3 | 17.2, 22.4, 25.4 % |
| `/traits/wood/extinctionK` 0.52 to 0.4 | 25.4, 28.3, 29.7 % |
| `/canopy/axillaryFlush` 1 to 0 | unchanged |
| `/traits/form/budStockPerM`, `/traits/form/twigReachM`, `/traits/form/crownArrest`, `/traits/form/crownClearStrength` | within 2 points |

**Unknown.** The cause. The light response has the strongest hold on it, which fits a one-year lag: a full inner crown shades itself, the next year's leaves are set from that shade and are few, the year after is bright again and they return. That is a guess and nobody has run it.

## Acceptance Criteria

- **R1:** The cause is named from a run that shows it, with the quantity that swings written out year by year for one inner limb of the beech, before the rule is changed.
- **R2:** The flipping share as defined above is at most 2 % for the beech in every triple of years from 20 to 60 on the seeds 42, 8 and 15, and no other shipped species rises by more than 0.5 points. The bar of 2 % is the host's (26 Dec 2026), set just above the worst shipped species that nobody has complained about.
- **R3:** The cure is in the growth law and works by degree for every species. No smoothing of the drawing, no memory of last year's picture, no beech branch, and no change to the `/traits/wood` rows unless a cited source gives the new value.
- **R4:** The measure is a kept test in the core that fails on the base and passes after, over the shipped species; its cost stays inside the gate's budgets.
- **R5:** The published library species are measured once with the same measure and any above 2 % after the change is listed by name in the evidence.
- **R6:** Whole-tree leaf area, height, crown width and build time of every shipped species are given before and after; a change of more than 5 % in any of them is explained or tuned back.
- **R7:** The beech from 40 to 48 is recorded in the Studio with "Grow from here" on the built page, copied right after each draw, before and after.
- **R8:** The owner sees the beech at its preset age before and after, beside photographs, before the change is merged.

## Boundaries

- Real shedding stays: a limb that starves over several years still dies, and a lean year may still cost shoots.
- Not the landscape's growing forest and not "play the year".
- Does not hold up 0.6.1.

## Decision Context

- **Host, 26 Dec 2026:** built after the straight-spruce change is merged, because that change alters every specimen and the measurement has to stand on it. If the base already passes R2 then, say so with the numbers and keep only R4, R5 and R7.
- **Host, 26 Dec 2026:** a design choice about the growth law goes to the host with the evidence from R1 before it is built.
- **The law (parent chat, 26 Dec 2026, from R1's evidence):** the two yes-or-no answers, renew and refill, become shares of what a piece earns. No new parameter. Rejected: renewing in plain proportion to earnings over cost, which cost the Japanese maple 40 % of its leaves.
- **A limb in debt is shed (parent chat, 26 Dec 2026):** leaves that thin by degree left long limbs hanging on with one tuft. A side limb with all it carries now goes after two years in which its leaves earned less than their upkeep and its wood. Charging the leaves' full cost clears more such limbs but bares the lower half of an evergreen shrub.
- **No form row moved (parent chat, 26 Dec 2026):** beech, pine, cherry and laurelin change by more than 5 % in leaves; each has its reason in the result.
- **Tests that judge one tree (parent chat, 26 Dec 2026):** a seed may change when the share of 24 or 25 seeds that pass is measured on both laws and written in the test; what the test promises may not. Six wood caps rose to 3.2 % over the new figure.
- **Library species over 2 %** get no further law work here (parent chat, 26 Dec 2026).
- **R8 (owner, 26 Dec 2026):** saw the film and every picture, hawthorn and pine included: "Yes, take it".
- Result and figures: `.flow/evidence/a-crown-s-inner-leaves-do-not-come-and-go-every-other-year/RESULT.md`.
- Repeating the measure: `build` the preset at ages a to a+n with foliage, decode the leaf positions, count per 0.5 m cell.

## Open Questions

None for the owner before R8.
