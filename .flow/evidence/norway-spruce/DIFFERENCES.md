# Norway spruce: straight sticks round a pole

24 December 2026, builder. **Fifth round: this part is the current state.** The rounds below are kept as the record; `versions.json` names each round's version. The shipped preset is not changed, and no physiology row was moved.

**Accepted by the owner, 25 December 2026, about 01:05:** "norway spruces doesn't have the volume and size of the reference but i'd call it good enough". The rows are on `species/pilot-ten-approved`, in `changes.json` under `norway-spruce`. On that branch's engine the tree has the same branches and sprays; the needles sit slightly differently and their area is 14 % smaller. **Open follow-up:** volume and size below the reference.

## Fifth round: uneven tiers, drooping at the whole tree

The owner on the fourth round, 24 December, 15:35: "Not yet (big one is too regular and drooping isn't there and it needs to be thinner towards the end of the branch like tips.)"

Five tries, all looked at on seeds 1 to 3 at 30 and 60 years, the last on twelve seeds. The rows the owner saw are `judged 24 Dec 15:35` in `versions.json`; `last` is the new version. `fifth-round.jpg` shows both beside the photographs.

| The owner's point | At the whole tree of 60 years |
|---|---|
| too regular | **mended for the most part**: on all twelve seeds the tiers can no longer be counted; limbs differ in length and slope. Seeds 4, 5, 6 and 8 are still slim columns |
| drooping isn't there | **mended**: the limbs fall from the stem and the side shoots hang from them, plain from a distance on all twelve seeds. In photograph 1 the outer end of a limb turns up again; ours keeps falling. That is the gap named in the fourth round |
| thinner towards the end of the branch | **partly**: the edge of the crown is more pointed, but close up a limb still ends in a broad tuft. **A cause is missing**, below |

What the tree of 30 years loses: it is looser and shaggier, single limbs stand out (seed 1), and the stem is a zigzag near the top on seeds 5, 6 and 8. The zigzag comes from `F/whorlStrength` 0.5; at 1 the stem is straighter and the tiers return.

What moved from the rows the owner saw: `F/whorlStrength` 1 to 0.5, `F/lateralPitchHi` to -1.5, `F/tropismHi` to 5, `F/limbLift` to 0, `F/wanderRadPerM` to 0.3, `F/wanderHi` to 2, `F/twigDroopLo` 4.5 to 5, `F/crownClearFrac` 0.08, `F/crownClearStrength` 6, `F/twigReachM` 0.62, `F/lateralPlanarity` 0.6, `F/boughUpturn` 1.1, `F/lateralAngleTarget` -0.75, `F/fineShootLeafM2` 0.0095, `F/budStockPerM` 28 to 45, `F/apicalControl` 0.765 to 0.75, `F/heightScale` 68 to 76. No physiology row moved.

| Mean of twelve seeds | seen by the owner | last |
|---|---|---|
| height, 30 and 60 years, m | 11.3, 26.1 | 12.8, 28.2 |
| branches, 30 and 60 years | 23,640, 123,389 | 22,100, 96,935 |
| needle sprays, 30 and 60 years | 33,629, 168,094 | 31,559, 138,775 |

### Missing cause: twigs that shorten towards the young end of a limb

28 changes of one row each on the new version, 60 years, seed 1 (`thin-ends.txt`). None thins only the outer part of a limb:

| Row | What it does |
|---|---|
| `F/twigReachM` 0.35 | slims the tuft along the whole limb; the nearest to what is wanted, but the crown opens (66,947 branches) |
| `F/shootMaxM` 0.7 | a narrower tree, 8.0 m |
| `F/fineShootLeafM2` 0.02 | thins everything, and the tree is 20.5 m tall |
| `F/paStepBranch` 0.22 | thin limbs, and the tree is 34.9 m tall |
| `F/twigRadialScale` 0 and 2 | hardly visible |
| `F/budDecayRate`, `F/twigPlagiotropy`, `F/twigLightSeek` | nothing to see |

Read in `crates/telperion-core/src/grow/twigs.rs` (the length of a twig, where `wood_factor` is set): a twig's length is the reach row, times a factor that grows with the distance from the trunk, times 0.55 to 1 with the thickness of the wood that bears it, and on the end piece of a limb that last factor is always 1. So twigs are longest at a limb's end. On a real spruce the youngest piece carries one year's short shoots and each older piece one year's growth more. Missing cause: **a twig's length follows the age of the wood that bears it.** Not tried in the engine.

## Fourth round: size and drooping

The owner on the third round, 24 December, 15:07: "Not yet (ours is much smaller and we have no drooping. old one (today) kinda looks better? but also not there)". So this round starts from the shipped tree, not from the third round.

**It beats both on the two words.** Beside the photograph S1 and the shipped tree, the last version is taller, and its side shoots hang.

| Mean of seeds 1 to 3 | shipped | third round | last |
|---|---|---|---|
| height, 25 and 60 years, m | 8.2, 23.1 | 7.7, 21.8 | 9.0, 26.0 |
| branches, 25 and 60 years | 11,949, 103,696 | 8,780, 52,863 | 14,443, 126,014 |
| needle sprays, 25 and 60 years | 16,476, 164,426 | 21,118, 139,482 | 19,100, 178,234 |
| seed 1: time, 25 and 60 years, s | 0.31, 1.23 | | 0.20, 1.36 |
| seed 1: peak memory, 25 and 60 years, MB | 73, 508 | | 74, 534 |

At 30 years, the age of the film's spruces (`at-30-years.jpg`):

| Seeds 1 to 3 at 30 years | shipped | last |
|---|---|---|
| height, mean, m | 10.2 | 11.3 |
| branches, mean | 19,761 | 24,067 |
| needle sprays, mean | 28,474 | 32,987 |
| time and peak memory, seed 1 | 0.27 s, 100 MB | 0.28 s, 123 MB |

At 30 years the side shoots hang on all three seeds, the crown is fuller than the shipped one and the trunk shows less.

Branches are 21 to 22 % over the shipped tree at every age, above the limit of the third round; the sprays stay under theirs (1.3 times). `F/budStockPerM` back at 7 brings the branches to about the shipped number (try Y1), with a thinner young tree.

First the sweep: 23 rows, each over its range on the shipped tree, at one limb, 60 years, seed 1 (`droop-sweep/limb-1.jpg` to `limb-4.jpg`, rows in `droop-sweep/rows.txt`). Where a value was out of bounds the cell is missing, or another "now" follows.

| Row | What it does to the limb |
|---|---|
| `F/twigDroopLo` 1.5 to 5 (shipped 0.18) | **hangs the side shoots like curtains**; at -2 they stand up |
| `F/upturnHalfM` 3 (shipped 1.18) | **the limb sinks near the stem and lifts further out**; at 8 and 20 it only sinks |
| `F/limbLift` 0, `F/lateralAngleTarget` -1, `F/boughUpturn` 0.7 | flatter or sinking limbs, without the lift |
| `F/paAgingRate` 0.01, `F/paStepBranch` 0.25 | hang too, by making each order older; the second halves the filling |
| `F/lateralPlanarity` 0 to 0.3 | shoots all round, a shaggy limb, not a curtain |
| `F/twigPlagiotropy`, `F/tropismHi`, `F/twigLightSeek`, `F/wanderHi`, `F/twigRadialScale`, `F/primaryRadiusM` | little or nothing for this |

What moved from the shipped tree, eight rows: `F/twigDroopLo` 0.18 to 4.5, `F/upturnHalfM` 1.18 to 2, `F/shootOrthotropy` 0.07 to 0.2, `F/heightScale` 61 to 68, `F/apicalControl` 0.74 to 0.765, `F/budStockPerM` 7 to 28, `M/leafSheen` 0, `M/leafReflectance` 0.02. The rows of all five tries are in `droop-sweep/y1.txt` to `y3.txt`.

| Difference | Ending |
|---|---|
| no drooping | **mended**: side shoots hang on all twelve seeds, at both ages |
| ours is smaller | **mended**: taller than the shipped tree in the means above |
| the limb sinks and lifts | **mended in part**: it sinks at the stem and rises outward, but the outermost end hangs over. In S1 and S3 it points up |
| the outermost end hangs over, also at the tree top of the young tree | **looks like an engine gap**. A limb's end shoot and its side shoots take their weight from the same rows, by age of the order, so what hangs the curtains also bends the end. Nine combinations at the limb did not part them: with `F/twigDroopLo` 0 or -1 and `F/paStepBranch` 0.2 the end lies nearly straight and the curtains go; `F/shootOrthotropy` 0.25 and `F/primaryRadiusM` 0.002 soften both. Missing cause: a shoot that continues its axis holds itself up more than a side shoot of the same age |
| tiers still countable on the tall tree | **not settled**: clearest on seeds 2, 4, 5, 6 and 8, as on the shipped tree |
| slim on seeds 2, 4, 5, 6 and 8 at 60 years; kink in the stem of seed 6 | **not settled**; the shipped tree has both |

## Third round

The aim: the tall tree a filled cone in which no tier can be counted, the young tree's shape kept, the needles halfway back to the shipped green.

| Mean of seeds 1 to 3 | limit | shipped | second round | last |
|---|---|---|---|---|
| branches, 25 years | 11,949 | 11,949 | 8,379 | 8,780 |
| needle sprays, 25 years | 21,419 | 16,476 | 21,098 | 21,118 |
| branches, 60 years | 103,696 | 103,696 | 51,712 | 52,863 |
| needle sprays, 60 years | 213,754 | 164,426 | 144,703 | 139,482 |
| height, 25 and 60 years, m | | 8.2, 23.1 | 7.5, 20.0 | 7.7, 21.8 |
| time, 25 and 60 years, s | | 0.19, 1.22 | 0.19, 1.25 | 0.21, 1.12 |
| peak memory, 25 and 60 years, MB | | 70, 487 | 71, 398 | 67, 367 |

Time and memory as in the second round; at 25 years the middle one of three runs.

What moved: `F/lateralPlanarity` 0.66 to 0.52 turns side shoots into the gaps between the tiers; `F/paAgingRate` 0.003 to 0.007 with `F/wanderHi` 0.22 to 2 lets old limbs wander, so the tiers blur with age, and makes the tree taller; `F/lateralAngleTarget` -0.5 to -0.55, `F/boughUpturn` 1.2 to 1.0; `F/twigReachM` 0.46 to 0.5; `F/budStockPerM` 100 to 160.

| Difference | Ending |
|---|---|
| **tall tree: level tiers with the trunk between them** | **mended in part**. The tiers run into each other and the trunk shows in fewer places, but on most seeds tiers can still be made out, clearest on 9, 10 and 12. **Still reachable, at the young tree's cost**: `F/lateralPlanarity` 0.45 with `F/fineShootLeafM2` 0.0115 (try 1, A) is fuller, 172,521 sprays, and stands above the limit at 25 years (23,937) with a shaggier young tree. Tried without gain: `F/whorlStrength` 0, 0.3 and 0.6 bares the trunk between fewer, larger tiers; `F/paAgingRate` 0.015 with `F/tropismHi` 1.5 thins the crown; `F/twigDroopHi` 1.5 with `F/lateralPitchHi` 0 makes the tiers clearer; `F/branchReadiness` 20 makes the tree 4 m shorter |
| the same row must serve the young and the tall tree | **looks like an engine gap**, from these tries only: `F/lateralPlanarity` has one value for all ages, and the young tree wants about 0.66, the tall one 0.45. Rows with a value for old wood (`tropismHi`, `wanderHi`, `twigDroopHi`) exist beside it. No spec found |
| young tree a little bushier than in the second round, clearest on seed 1 | the price of the row above. The pointed tip and the separate branches are kept on the other seeds |
| needles too yellow | **mended**: hue 87 to 88 degrees in the photographs' light, S1 87 to 99, second round 80 to 83, shipped 99 to 106 |
| slim on seeds 2, 4, 5, 6 and 8 at 60 years | **not settled**, as before |
| a kink in the stem near the top of seed 6 at 60 years | **not settled**; the shipped tree has it too |
| side shoots do not hang in even curtains | **not settled**, as before |

Twelve seeds at both ages, same cameras: `target/m7/large5/norway-spruce/round-3/` of the main checkout. `before-after.jpg` shows shipped, second round and last beside the photographs, and the teak below them. No tests or gate were run.

## Second round

Two versions, all rows in `versions.json`. **`last` is the one I recommend.** `richer` is fuller and taller, and costs more. `before-after.jpg` shows seed 1 of shipped, last and richer beside the photographs.

They share every row but two: `/traits/form/fineShootLeafM2` 0.0135 in last, 0.0085 in richer; `/traits/form/twigReachM` 0.46 and 0.42.

| Mean of seeds 1 to 3 | aim | shipped | last | richer |
|---|---|---|---|---|
| branches, 25 years | 11,949 | 11,949 | **8,379** | 13,271 |
| needle sprays, 25 years | 21,419 (1.3 times) | 16,476 | **21,098** | 35,436 |
| branches, 60 years | 103,696 | 103,696 | **51,712** | 84,091 |
| needle sprays, 60 years | 213,754 (1.3 times) | 164,426 | **144,703** | 247,485 |
| height, 25 and 60 years, m | | 8.2, 23.1 | 7.5, 20.0 | 8.1, 22.3 |
| time, 25 and 60 years, s | | 0.19, 1.22 | 0.19, 1.25 | 0.24, 1.84 |
| peak memory, 25 and 60 years, MB | | 70, 487 | 71, 398 | 80, 547 |

`last` meets the aim at both ages. `richer` misses it on sprays at both ages and on branches at 25 years. On all twelve seeds `last` has 1.22 times the shipped sprays at 25 years.

Time and memory: `species_measure`, whole process, so with the measuring, seed 1, mean of three runs, `ci` profile, M3 Max, `RAYON_NUM_THREADS` 4. One run of richer at 60 years took 6.4 s by the clock with 2.0 s of processor time, so the machine was busy; I left its clock time out. Drawing speed was not measured.

**The three faults of the first round**

| Fault | Ending |
|---|---|
| young tree one shaggy mass, no spire | **mended**: `F/twigForkProb` 0 takes away the bare forked twigs, `F/twigReachM` 0.46 tightens the branches, `F/lateralPlanarity` 0.66. Branches read one by one with sky between, the tip is pointed, on all twelve seeds |
| needles grey and pale | **mended**: `M/leafSheen` 0 and `M/leafReflectance` 0.02 take off the blue sky light that greyed them; front and back of the needle are warmer. Drawn with the sun on the side of the camera, as in the photographs, the hue is 80 to 83 degrees; S1 has 87 to 99, S2 56 to 58, shipped 99 to 106. In the shade the needles are more saturated than in S1 |
| tall tree ends in a flat hem on the ground | **mended**: `F/lateralAngleTarget` -0.5 with `F/boughUpturn` 1.2 lifts the ends of the low limbs; they end at different heights |

**Still different**

| Difference | Ending |
|---|---|
| tall tree: limbs in level tiers, with sky at the trunk between them | **still reachable in part**: `richer` closes some of it for its price; `F/lateralPlanarity` 0.45 to 0.55 closes more, but the young tree gets shaggy again |
| side shoots do not hang in even curtains as in S3 | **not settled**: `F/twigDroopLo` 3 and 4 with short twigs hang a little; no value I tried gives S3's curtains. Not swept on this version, so I do not call it an engine gap |
| 60-year tree 3 m shorter than shipped | **still reachable**: `F/apicalControl` 0.72 instead of 0.71 gave 21.2 m on the try before; richer is 22.3 m |
| slim on seeds 2, 4, 5, 6 and 8 at 60 years | **not settled**: `F/apicalControl` 0.68 to 0.7 broadens but shortens |
| limb wood shows dark through the needles | **not settled** |
| one low limb much longer than the rest on young seeds 1 and 3; bare trunk foot on some young trees | **not settled**; the shipped tree has both |

Both versions on seeds 1 to 12, same cameras as before: `target/m7/large5/norway-spruce/round-2/` of the main checkout. Not looked at in the forest, the film, the browser or at the coarser steps. No tests or gate were run.

# First round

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
