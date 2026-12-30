---
id: a-tree-slows-down-before-it-stops-growing
title: A tree slows down before it stops growing
---

## Goal

A tall tree keeps a pointed top as it nears its full height, and one bad summer does not end its growth.

Today a leader grows at full length until the year it no longer earns its cost. Then it dies, in one summer. The limbs below catch up, and old conifers end as a table or a box. A single poor year does the same to a tree that is far from its full height: a sequoia that earns six tenths at 60 years never grows again.

Host, 30 Dec 2026, after a trial on eleven trees: "Yes, build it. … No new row; the same law `opened_share` uses, shared code and not a copy." And: "Yes, resting instead of dying in a first loss-making summer goes in the same spec. It must have an end."

## Acceptance Criteria

- **R1** The most a tip grows in a year is a share of its full length, by what it earns over its cost: none where it only breaks even, all from twice the cost up. It is `Traits::opened_share`, the law a bearer's leafy shoots already follow, called and not copied. No new row (host).
- **R2** Height growth ends by degrees. On birches of 8 seeds to 110 years, the steepest fall from one five years' growth to the next is at most 0.4 of the best five years' (before: 0.5 to 1.0) (host: "slowing before stopping").
- **R3** Young trees grow as before. In its first 20 years the highest tip of a birch, a spruce and a pine is never held back by the law, on 8 seeds each: it earns twice its cost, or its carbon lets it grow less than its surplus would. Measured before and after on eleven trees: the same height to a thousandth up to 30 years, but for the hawthorn, which moves by a few per cent either way (host: "young trees unchanged within a stated measure").
- **R4** A tip in a year of loss rests: it stops growing and lives on. It ends in the first summer that does not pay for its leaves, or that finds it at a loss and bare. Both are the law by which a bearer renews its leaves (`Traits::renewed_share`): below the leaves' own cost it renews none, and between that and the full cost it renews fewer than fall. No new shoot opens on a tip at a loss, and the wood it ends, which may do better, renews none for it. So a loss that lasts takes the leaves and then the tip. From the year the tip is given up its wood renews by its own balance again, as before. No count of years is set (host: an end "by a cause the grower already has").
- **R5** One bad summer, six tenths of the earnings, costs about that year's growth. Over 24 oaks at 40 years at least 20 are less than a year behind five years on, and none is more than 3.4 years behind (host).
- **R6** A shaded limb goes as soon as before, and no dead wood gathers. The limbs that die, and the years they die in, are the same whether their tips rest or not (host).
- **R7** No existing bar moves (host), but for the two the owner moved on 30 Dec 2026.
- **R8** Every shipped tree is measured at its shipped age before and after. Those that move by more than 5 % are listed for a new reading; no row changes here. One that looks worse is cured (host).

- **R9** A branch end of a frangipani keeps its rosette by how strongly it can still grow, not by how long its last shoot was. Over 24 seeds most side branches that grow end in one (host: "yes, the cure goes in").

## Boundaries

- The beech that ends at 56 years and the old pine without a flat top are not cured here. What is known of both is in the parked `an-old-tree-ages-from-its-leader-down`.
- No row of any species changes. The heights of the tall conifers were fitted to the old wall and need a new reading.
- The first shoot of a dormant bud on old wood is not held by its surplus. It is short, and from its second year on the bud is a tip like any other.
- Ageing (`paAgingRate`, `crownArrest`) still ends a tip whose shoot falls below the shortest the engine grows, 1 cm.

## Decision Context

**Why full growth ends at twice the cost.** A tip's cost is what a square metre of its leaves takes to grow and to keep for a year, with the wood that carries it. At twice that cost the surplus of each square metre pays for one whole new square metre beside it. Below, it pays for a part of one, and the tip grows that part. So the number is not a choice of ours: it is the point where a leaf pays for a second leaf. The leafy shoots of a limb have opened by this law since the lean-year work.

**A ceiling, not a factor.** The trial multiplied the full length by the share. On three more seeds the Scots pine then grew limbs up to 3.4 m above its leader (at most 0.3 m before), so the cause was looked for first. A pine is short of carbon all its life: its tips get a quarter to a half of their full length. How the carbon is shared among tips already goes by their surplus, so the factor counted it twice, and a leader once overtopped was held back more each year. Now a tip grows what its carbon pays for or what its surplus allows, whichever is less. A tree short of carbon grows as before; the ceiling binds where carbon is plentiful, which is the old conifers. The pine's limbs stay within 0.6 m of its leader on four seeds, as before.

**How resting ends.** What a tip's leaves cost has two parts: their own, and that of the wood that carries them. A tip that pays for both grows. One that pays for its leaves but not all of the wood rests. One that does not even pay for its leaves is given up at once, as before; a tip in deep shade still dies in its first summer (`shade_retires_lower_apices_even_with_existing_leaves`). A first form let every losing tip rest until it was bare, and that test turned it down. The grower gives up a side limb after two years of debt (`limb_account`), and nothing changes there. The main stem is outside that account, so the bare tip is its end. A tip that earns a little more than it costs is not at a loss. It keeps its leaves and can stand for many years without growing.

**Who leads after a cut.** A tip can now live without growing. When a trunk is cut, the lead goes to a living tip of the nearest whorl below. On one spruce of 39 the only living tip there was a small twig that had rested for two years, 0.3 m above a strong whorl, and the tree stalled. Before, that twig would have been dead. So the lead now goes to the nearest whorl with a tip that grew in the last year, and to a resting tip only where no other is left.

**Rosettes on branches.** `branchRosette` gave an end its crown of leaves by its vigour times the length of its last shoot. With shorter shoots a frangipani lost half its rosettes, 151 to 81 on 24 seeds, though its ends lived. A frangipani's branch bears its leaves at the end whatever it grew last year, so the length no longer counts. Now 231 stand on it, more than before, because the length had hidden rosettes on master too.

**What R3 asks was reworded** (host, 30 Dec 2026: "right"). It said that a young leader "earns at least twice its cost". With the grower's own numbers one pine of 8 earned 1.93 times its cost in its 18th year. Nothing held it back: its carbon gave it 0.22 m, and its surplus would have allowed 0.59 m. What matters is that the law holds no young leader back, so R3 and its test ask that. Birch, spruce and pine, ten seeds each, have the same height to a millimetre in each of their first 20 years with the ceiling and without it.

**Neighbours are asked over 24 pairs** (host, 30 Dec 2026). `competition_peers_branch_apart...` asked three named pairs, and one of them missed. Which trees lean how far is chance: over 24 pairs, 20 keep the bar before this change and 21 after it. The host decided how it is asked: "bar stays .05. Not the mean", and "over at least 24 pairs, each held to .05 with only the misses chance allows". So the 0.05 m has not moved, R7 holds, and the count of misses is what chance leaves one time in a hundred.

**Two bars moved** (owner, 30 Dec 2026: yes to both, asked by the host with the numbers below).

- How much the heights of 16 Japanese maples vary, in `across_seed_diversity...`: at least 5 %, was 6 %. It is 5.7 % now and was 6.0 %. Over 64 trees it is 5.7 % and was 5.9 %. Only the shipped maple's bar moved: the test's second maple, with rows of its own, has 10.6 %, and the other four species keep 6 % too.
- How much flatter the top of an arrested acacia is, in `crown_arrest_walk...`: by more than 0.20, was 0.25. It is 0.22 now and was 0.26, the mean of 8 trees. Over 24 trees it is 0.21 and was 0.22.

**Rejected:** a loss that ends a tip at once (one bad summer then stops the tree), and a slope fitted to each species (a new row for something the carbon account already says).

## Open Questions

None.
