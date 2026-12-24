# Norway spruce: straight sticks round a pole

24 December 2026, builder. For the owner's look and the sorter. **The shipped preset is not changed.**

**Outcome.** The side shoots fill in with values. The sticks with sky between them are not an engine gap. The tall tree (60 years) now reads as a dense cone down to the ground. The young tree (25 years) is dense too but still too shaggy; the rows that mend most of that are found (first two rows under "Still different") but not joined into a version, because the eight tries were used.

`before-after.jpg` shows seed 1 beside the photographs. Both versions with their rows: `versions.json`. Both drawn at 25 and 60 years on seeds 1 to 12 with one camera, whole and edge close up: `target/m7/large5/norway-spruce/versions/` of the main checkout, with `norway-spruce-pairs.tsv`. Every try: `tries.txt` and the tune session `spruce` (iteration 0 shipped, 1 to 32 the tries, 32 the last, 33 to 38 probes for this list).

`F` = `/traits/form`, `M` = `/material`, `E` = `/element`. No physiology row was moved.

## What changed

| Row | Shipped | Last | What it does here |
|---|---|---|---|
| `F/budStockPerM` | 7 | 160 | more side shoots; the strongest single row |
| `F/lateralPlanarity` | 0.9 | 0.6 | side shoots leave the flat plane and close the sky between tiers |
| `F/twigReachM` | 0.85 | 0.55 | shorter, tighter twigs |
| `F/twigRadialScale` | 0.87 | 0.5 | denser top; at 0 the top is blunt and the leader bare |
| `F/fineShootLeafM2` | 0.012 | 0.008 | more shoots for the same leaf |
| `F/fineShootLenM` | 0.048 | 0.06 | denser, a little larger |
| `F/branchReadiness` | 10.5 | 14 | denser |
| `F/lateralAngleTarget`, `F/boughUpturn` | -0.34, 1.45 | -0.52, 1.0 | limbs level or falling, no longer all rising: the cone down to the ground |
| `F/apicalControl` | 0.74 | 0.69 | broader, but shorter |
| `F/twigDroopLo` | 0.18 | 1.5 | side shoots hang |
| `F/shootOrthotropy` | 0.07 | 0.12 | a more upright top |
| `F/wanderRadPerM` | 0.095 | 0.2 | limbs less straight |
| `M/leafFrontRed`, `Green`, `Blue` | 0.021, 0.058, 0.014 | 0.033, 0.052, 0.009 | from bluish to olive green |

Mean of seeds 1 to 3, from `tune`:

| | 25 y shipped | 25 y last | 60 y shipped | 60 y last |
|---|---|---|---|---|
| height, m | 8.2 | 7.7 | 23.1 | 20.6 |
| crown width, m | 7.6 | 7.4 | 11.0 | 11.6 |
| needle sprays | 16,476 | 32,929 | 164,426 | 202,204 |
| branches | 11,949 | 34,400 | 103,696 | 228,922 |
| nodes | 38,107 | 88,865 | 357,815 | 610,576 |

**The cost matters for the film:** 2.2 times the branches at 60 years, 23 % more sprays. Speed was not measured. `F/twigForkProb` 0 takes most of the branches back (below).

## Mended

- Long single shoots with few side twigs; sky between the tiers.
- Limbs that all rise at one slope, and the barrel shape of the tall tree. Seeds 4, 6 and 8 are still slim.
- The flat, bare top of the young tree.
- The bluish colour.

## Still different

| Difference | Ending |
|---|---|
| **young tree: thin bare twigs stick out past the needles like whiskers** | **still reachable**: `F/twigForkProb` 0 (now 0.82) removes most of them with the same number of sprays, and brings the branches at 40 years from 106,322 to 45,290 (shipped 41,903). Seen on seed 1. This is the next step I would take |
| **young tree: loose, shaggy, single tufts instead of closed brushes along a branch** | **still reachable**: `F/twigReachM` 0.35 (now 0.55) gives tight branches with clear tiers, nearest to S3 of all I drew. Price: 51,820 sprays for 33,619 on seed 1. 0.8 is shaggier |
| side shoots hang less evenly than the curtains in S3 | **still reachable in part**: `F/twigDroopLo` 3 to 5 hangs them on the shipped tree; at 5 the top bends over as well. Not tried with `F/twigReachM` 0.35 |
| tall tree 2.5 m shorter than shipped | **still reachable**: `F/apicalControl` 0.8, `F/paAgingRate` 0.01 or `F/paStepBranch` 0.17 make it taller, each also slimmer |
| needles look broad and leaf-like near by | **still reachable**: `E/length` 0.022 and `E/width` 0.002 look finer, but the sprays nearly double (376,714 at 60 years, seed 1) |
| colour a little dull and grey beside S2 | **still reachable**, `M/leafFront*`; the light of the photographs differs, so I stopped at the hue |
| limb wood shows as black bars through the needles | **not settled**. `F/caulineFrac` 0.5 and `F/primaryRadiusM` 0.004 do not remove them. Bark colour and shade rows were not tried |
| one low limb much longer than the rest, seeds 1, 3 and 10 at 25 years | **not settled**. The shipped tree has it on seeds 1 and 9. Shorter with `F/fineShootLenM` 0.03, seen on seed 1 |
| bare trunk foot on young seeds 2, 3, 8, 11 and 12, limbs lying on the ground on seed 1 | **not settled**. The shipped tree has the bare foot too, longer |

No difference here is shown to be an engine gap, and I found no open or parked spec that would change this habit. The film spec's R5 (`the-film-s-unreal-forest-holds-30-pictures-a-second-at-1080p`) asks for the cause of the sticks: at full detail it is these form rows; the coarser steps are separate.

## Rows swept on the shipped tree

`sweeps.txt`, 28 form rows at four values each, 25 years, seed 1. Little or no effect: `acrotonyStart`, `budDecayRate`, `limbLift`, `tropismHi`, `heightScale`, `wanderHi`, `phototropism`. On the denser tree `twigLightSeek` 0 and `twigPlagiotropy` 0.9 did not visibly change it either. `/canopy/spacing` is read by no stage; `tune` refuses it by name.

## Limits of this proof

- The photographs give no heights. I judge S1 at about 16 m from the wall; S2 is unknown. No photograph of a tree known to be 6 to 10 m was at hand, so the young tree is judged against the habit only.
- Drawn with the still program at full detail. Not looked at in the forest, the film or the browser, nor at the coarser steps.
- Twelve seeds were looked at for the last version and the shipped one; tries on one to three.
- No tests or gate were run; only evidence is added.
