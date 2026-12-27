---
id: a-spruce-limb-ends-where-its-next-metre-no-longer-pays
title: A spruce limb ends where its next metre no longer pays
after: [a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open]
---

## Goal

An old spruce seen from above has an uneven crown for botanical reasons. Each limb ends by its own balance, and the wall by distance and height is deleted.

Marks below: [run] was measured or calculated, [read] was read in the code or in the source named, [unknown] was checked by nobody. "Abstract" means the full text could not be had.

## What is known

**The wall**

- It depends only on distance, height and one value per seed (`pass2.rs`, `Wall`). [read]
- Eight seeds at 80 years, the outline from above read in eight directions; the first two columns are means, the last two medians. [run]

| | Width | Height | Unevenness (CV) | Shortest / longest radius |
|---|---|---|---|---|
| Ours, with the wall | 12.3 m | 34.0 m | 4.9 % | 0.87 |
| Ours, without it | 21.7 m | 30.7 m | 10.5 % | 0.70 |
| 874 real spruces in a stand | 4.1 m | about 30 m | 25.9 % (5th to 95th percentile 9.8 to 52.3) | 0.46 |

- The real trees are those of a spacing trial in Austria, about 100 years old: Kindermann et al. 2018, doi 10.1038/sdata.2018.77 [read, full text], data doi 10.6084/m9.figshare.c.3971019, the figures from its `crown.csv` [run]. They grew crowded and ours in the open: they show direction and scale, not a target for open trees.

**Neighbours**

- In 760 of those trees the radius towards the nearest neighbour is 0.76 of the tree's mean and 1.05 towards the widest gap; in 77 % the radius rises with the free distance. The link is loose (r = 0.22), strongest at the true bearings and gone when they are turned. [run]
- For spruce, shifting the crown "seems to be the major neighbor avoidance strategy". Krůček et al. 2019, doi 10.1016/j.agrformet.2018.09.016. [read, abstract]

**Light alone is not enough**

- On the shipped rows a fully lit tip pays until about 53 m from the trunk; at 5 m height and 11 m reach it needs about 9 % of full light. Without the leader's credit and without extra wood against bending. [run, arithmetic]
- "A positive carbon budget by itself does not ensure branch survival": the place among the tree's other branches counts too. Sprugel 2002, doi 10.1093/treephys/22.15-16.1119. [read, abstract]
- Of single shaded branches of mountain birch 90 % died in two summers, of branches on wholly shaded trees none. Henriksson 2001, doi 10.1007/s004420000547. [read, abstract]

**Form rows do not replace the wall**

- `paStepBranch` .28 with `heightScale` 58 and no wall: 7.3 m wide at 40 years, 15.2 m at 80, 26.9 m at 160. With the wall 14.1 m at 160. [run]
- `paAgingRate` .02 without the wall: 10.8 m wide, but only 23.6 m tall at 80 years. [run]

## What carries it: balances that exist, no new organ or parameter

1. **Shade.** The tip's break-even and `limb_account::in_debt` already stop or shed a limb that does not pay. They stay. [read]
2. **Candidate A, the limb pays for its next metre.** The tip is charged with all the wood its leaf adds along the limb down to the trunk, the wood against bending included. Today that wood is solved for the whole tree and paid from the shared pool; the tip sees only an average of sapwood per leaf. [read] It does not hold the width alone (R1).
3. **Candidate B, the place among the limbs.** A limb extends in proportion to what it returns against the tree's best limb. Sink weights exist, but each tip is capped at its full shoot, so with carbon to spare they may do nothing. [read] It does not hold the width alone (R1).
4. **A question for deletion.** Side limbs get a credit for the leader's wood renewal, by the square of `apicalControl`. [read] Its reason and its effect are [unknown].

## Rows

- **Goes:** `Wall`, `wall_nearness`, `wall_leaves` and the sentence on the wall in `apicalControl`'s description. The wall has no row of its own, so no row disappears; `apicalControl` stays for vigour.
- **Needs a cited value for the spruce if the balance leans on it:** `workingStressMpa`, `moeGpa`, `rhoGreen`, `sapwoodResp` (now the general default), `sapwoodRingsLo/Hi`, `leafPerSapwoodLo/Hi`, `lightHalf`, `pMax`. Where today's values come from is [unknown].

## Acceptance Criteria

- **R1 The candidates first (host, 27 Dec 2026).** Both are built as probes, the wall gone, and measured on eight spruces at 40, 80 and 160 years: width and outline from above. No other species is refitted. If neither holds the width, the wall stays for 1.0.
- **R2 No wall (owner: causes, not outcomes).** No term stops a limb by distance or height as such; no width, radius or count is a parameter.
- **R3 Width (host: near today's 12.3 m).** The mean of eight seeds is 11 to 14 m at 80 years with the height within 10 % of 34 m, and grows by at most a quarter from 80 to 160 years. `[inferred]` both bands.
- **R4 Unevenness (owner: too regular fails).** The median over open-grown seeds is at least 10 % in eight directions, and the seeds differ to the eye. `[inferred]` the number, from the trees without the wall and the low end of the real ones.
- **R5 Neighbours.** In a stand the radius towards the nearest neighbour is clearly below the tree's mean. The trial's 0.76 is the reference, not a pass mark.
- **R6 Other species.** All eleven presets before and after at 40, 80 and 160 years on eight seeds. A change above 5 % goes to the owner with pictures.
- **R7 Look and cost.** The owner sees side and top views before the merge; build time and memory are stated.

## Neighbours

They enter through light alone, by the `ExternalCanopy` that exists: each neighbour is a smooth spheroid of its leaf area. [read] That can shade one side; it cannot show branches touching or a gap in the neighbour's crown. Whether it gives 0.76 is [unknown].

## Other species

- **Silver birch (.64):** the wall is awake and hardly matters: 18.5 m with and without it at 80 years, 18.4 m at 150. [run]
- **Date palm (.90), Scots pine (.48), weeping willow (.47):** the same with and without it on eight seeds. [run]
- **The other six presets (.12 to .40):** below the .55 where it wakes [read]; a seed varies the value, so a rare one might cross it [unknown].
- **Library species:** [unknown]. The new balance would reach every species, those without a wall too.

## R1 result: neither candidate holds the width

27 Dec 2026, on a97e9832c. The probe is commit b70a8071218f117845d38cf7412e649908a9f7d0 (branch `probe-spruce-limb-candidates`, not for merging). Eight Norway spruces, seeds 1 to 8, the shipped rows, standing alone. Width and height are means with the range; the outline from above is read from pictures in eight directions, as the median over the seeds.

| Age | Case | Width, m | Height, m | Unevenness (CV) | Shortest / longest radius |
|---|---|---|---|---|---|
| 40 | today, with the wall | 10.1 (9.3 to 10.7) | 17.6 | 8.0 % | 0.78 |
| 40 | no wall | 12.2 (11.0 to 13.7) | 17.2 | 12.1 % | 0.67 |
| 40 | A | 11.8 (10.7 to 13.2) | 17.3 | 11.5 % | 0.70 |
| 40 | B | 10.5 (9.7 to 11.7) | 20.8 | 14.1 % | 0.64 |
| 40 | A and B | 10.1 (9.4 to 11.3) | 20.9 | 14.5 % | 0.63 |
| 80 | today, with the wall | 12.3 (11.5 to 13.4) | 34.0 | 4.9 % | 0.87 |
| 80 | no wall | 21.7 (17.9 to 23.9) | 30.7 | 10.5 % | 0.70 |
| 80 | A | 19.0 (16.5 to 20.3) | 31.4 | 8.8 % | 0.76 |
| 80 | B | 19.1 (15.7 to 21.7) | 36.7 | 11.1 % | 0.70 |
| 80 | A and B | 17.1 (14.5 to 19.1) | 37.2 | 10.3 % | 0.73 |
| 160 | today, with the wall | 14.1 (12.7 to 16.4) | 48.4 | 3.6 % | 0.88 |
| 160 | no wall | 35.7 (32.1 to 37.7) | 46.5 | 6.6 % | 0.82 |
| 160 | A | 24.4 (23.3 to 26.2) | 47.8 | 6.0 % | 0.84 |
| 160 | B | 34.2 (30.3 to 37.3) | 48.1 | 7.1 % | 0.77 |
| 160 | A and B | 23.9 (22.4 to 25.4) | 48.1 | 4.5 % | 0.87 |

- **A:** a side tip owes all the wood one more square metre of its leaf adds from there to the trunk, for water or against bending. Checked against a direct solve on 12 tips of a 45-year spruce: the same within 1 %.
- **B:** a limb extends in proportion to its net return on a square metre of leaf, against the tree's best limb.
- **B read as return on the carbon spent** was tried too. Alone: 23.0 m at 80 years. With A: 17.0 m at 80 and 24.0 m at 160, height 40.2 m at 80.

R3 asked for 11 to 14 m at 80 years and at most a quarter more by 160. No case without the wall is inside it. A comes nearest on growth, 28 % from 80 to 160 years, against 65 % without the wall and 79 % with B.

**Why neither is enough**

- Carbon is short in every year (seed 1, 80 years), so limbs do compete. But a tip's share of carbon is weighted by its own cost, which gives a dear metre far out as much length as a cheap one near the trunk.
- A tip in full light still earns well above what it owes. On that seed a tip 8 to 10 m out owes about twice the wood it was charged before (.0089 against .0040 m of sapwood path), which is not enough to stop it.
- Not tried: sharing carbon without weighting it by cost, which is the first thing to try next; the leader's wood credit; neighbours; other species.
- Without the wall old trees get rounder too: A is 6.0 % uneven at 160 years, below the 10 % of R4.

## Boundaries

- No species branch, no cap, no snow or wind breakage, no refit of other presets.

## Decision Context

- **Botanical checks.** A cause and no outcome: income against wood and upkeep. Existing organs: limb, tip and wood solver, with the artificial rule removed first. Seeds diverge: without the wall the width varies 9 % between trees instead of 5 % [run].
- **27 Dec 2026, the host.** R1 runs first as its own small step, because everything rests on it. Its rule: if neither candidate holds the width, the wall stays for 1.0.
- **27 Dec 2026, R1's result.** Neither holds it: at 80 years A gives 19.0 m, B 19.1 m and both together 17.1 m, where 11 to 14 m was asked; at 160 years 24.4, 34.2 and 23.9 m. By that rule the wall stays for 1.0. A is the better one to go on from: it still acts in old age. The spec is parked: it starts only when named.

## Open Questions

- Is 12.3 m right for a spruce in the open? The wall set that number. Hasenauer 1997, doi 10.1016/s0378-1127(97)00057-1, should answer it; its text could not be had. 5,436 spruces of the Austrian inventory are 5.6 m wide on average and 16.4 m at most (Buchacher and Ledermann 2020, doi 10.3390/f11010114, table values read from a summary of the page: check them).
- No measured outline of spruces grown in the open was found.
