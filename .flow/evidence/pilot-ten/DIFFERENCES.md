# What still differs from the photograph: hawthorn, ghost gum, witch hazel, teak

24 December 2026, builder. For the sorter. Every difference I can see at the photographs' own views, each with one ending.

**How to read it.** Rows are short: `F` = `/traits/form`, `C` = `/canopy`, `B` = `/bloom`, `S` = `/surface`, `M` = `/material`. "Swept" means one row at a time from the last version, at both ends and two values between; every value and measurement is in `sweeps-24-dec/<index>.txt`, the pictures in `target/m7/large5/<index>/sweeps/` of the main checkout. The steps before that are in `sweeps-24-dec/tries.txt`.

**Three versions of each species** are in `versions-<index>.json` with all their rows, and drawn at the same views, ages and seeds (1, 3, 5) in `target/m7/large5/<index>/versions/`: `before` (before my first change), `judged` (what the owner saw on 24 December) and `last`. For ghost gum and teak the first two are the same. Teak's `last` was replaced by the round below; its pictures are in `185/round-3/`.

**Limits of this proof.**
- The steps were not made in `tune` sessions but with a script on the headless still and the measure, since `tune` starts only from a preset (friction note of 23 December). `gap.py` wants a session, so a gap that is filed needs its tries run again there. The values to use are below.
- Most sweeps have one or two seeds. Where a gap rests on code I read, it says so.
- Two rows together were tried only where named.

## After the owner's verdict of 24 December, 15:07

**This part is the current state of hawthorn, witch hazel and teak.** The lists below describe the version the owner judged then, now called `judged 24 Dec 15:07` in the versions files; `last` is new. Ghost gum is approved and not touched. All tries: end of `sweeps-24-dec/tries.txt`. Twelve seeds were drawn of each last version.

| Species | Beside the photograph and the version just judged |
|---|---|
| 185 Teak | beats the judged version; does not reach the photograph |
| 22 Hawthorn | beats the judged version; does not reach the photograph |
| 9 Witch hazel | beats the judged version; does not reach the photograph |

### 185 Teak

| Difference | Ending |
|---|---|
| hanging threads in and under the crown, leaf in sleeves along the limbs | threads **mended**, sleeves **mended in part** (steep outer limbs at the top still carry leaf all along): `F/twigReachM` 1.6 to 0.8 shortens the threads into twigs, `F/primaryRadiusM` 0.009 to 0.02 makes them stouter, `F/paStepBranch` 0.15 to 0.35 with `F/branchReadiness` 1.4 to 1.1 leaves fewer orders, so sky shows between the leaf groups; `F/twigForkProb` 0 to 0.4 |
| straight limbs | **mended**: `F/wanderHi` 2.5 to 4, `F/lateralPitchHi` -0.5 to -0.1, `F/wanderRadPerM` 0.6 to 1. The trunk now bends more than in the photograph |
| bare spikes | **mended in part**: short thin tips still stand out at the top, clearest at 60 years |
| two steep leaders | **not settled**: ours still parts into many limbs at one height |
| crown and size | trunk 63 to 124 cm on twelve seeds, mean 104 (photograph about 106); 17 to 26 m tall, up to 24 m wide, wider than the photograph. Seed 6 is thin and open, with a 63 cm trunk |

### 22 Hawthorn

| Difference | Ending |
|---|---|
| too many flowers, no leaf to be seen | **mended**: `B/lateralFlowering` 0.1 to 0.03, the only row changed. At 0.02 the tree reads green from a distance, at 0.04 the leaf begins to go under. `B/florets` 8 or 15 thins each cluster to specks instead; `B/flowering` 0.5 and `B/oldWoodFlowering` 0.5 change nothing to be seen |
| no visible structure to the flowers | **engine gap**, filed by the host: the clusters are spread evenly, not on the lit side in rolls. Not worked on |

### 9 Witch hazel

| Difference | Ending |
|---|---|
| stems bend outward | **mended in part**: `F/lateralAngleTarget` 1.1 to 1.4, `F/boughUpturn` 0 to 0.8, `F/lateralPitchHi` 0.7 to 0.8, `F/tropism` 0.33 to 1, `F/tropismHi` 0.22 to 0.6. Most stems rise side by side; on most seeds one or two low ones still lean out, as one does in the photograph |
| stems too crooked to look parallel | **mended**: `F/wanderRadPerM` 2 to 1.2, `F/wanderHi` 1.3 to 1 |
| number of stems | kept: 4 to 20 on twelve seeds, mean 14. Seed 1 has 19 where it had 13; seed 7 has only 4 |
| steeper still | **still reachable, at a price**: try W5 is steeper, but the April leaf falls from 12 to 7 m² on seed 1 and the plant of 18 years becomes a narrow brush |
| stems join in a short foot; thin April leaf | unchanged, see the list below |

## Rows that do nothing, on all four species

`sweeps-24-dec/canopy-rows.txt`: the picture is the same file at both ends.

| Row | Tried | Ending |
|---|---|---|
| `C/limbClumping`, with `C/clumpSystemOrder` 3 | 0 and 1 (22 and 71 also 0.3 and 0.7) | **defect**. The parked `continuous-botanical-flowering-and-legacy-canopy-cleanup` asks for an audit of it |
| `C/leafSplay` | 0 and 1 | **defect**, open spec `a-grown-tree-s-leaves-sit-the-way-its-species-says`, R3 |
| `C/size` | 0.6 and 1.8 | **defect**, same spec, R3 |

`upward`, `outward`, `forwardLean`, `leanRise`, `scatter`, `sizeVariation` and `cauline` do change the picture in the program used here.

## 22 Hawthorn (58 years, photographs 22g and 22s)

| Difference | Ending |
|---|---|
| flowers were single dots, no clusters | **mended**: `B/florets` 14 to 30, `B/rachis` 0.03 to 0.012, `B/pedicel` 0.018 to 0.03, `B/droop` 0 to -1, `B/lateralFlowering` 0.03 to 0.1, `F/fineShootLenM` 0.146 to 0.05 |
| limbs stood out stiffly | **mended**: `F/boughUpturn` 0 to -1.5, `F/tropism` 0.25 to 1, `F/tropismHi` 0.69 to 2, `F/twigDroopHi` 0.18 to 3 |
| crown too open and too light a green | **mended**: `F/twigReachM` 0.38 to 1.2, `M/leafFrontGreen` 0.055 to 0.036, `M/crownShade` 0.47 to 1 |
| **white rolls along the branches with green between them do not show from a distance**; the crown is evenly white | **looks like an engine gap**. Swept: `B/lateralFlowering` 0 no rolls, 1 all white; `B/florets` 1 to 64 and `B/pedicel` 0 to 0.5 change how white, not where; `B/rachis`, `B/spread`, `F/twigForkProb` hardly show; `F/twigReachM` 0.05 and 0.3 part the branches, but the crown is bare; 5 closes it to one white mass; `F/branchReadiness` 1 slightly more parted, 6 one mass; `F/fineShootLeafM2` 0.001 all white, 0.04 more open. Two rows together (`F/branchReadiness` 0.9 with `F/twigReachM` 0.3) show the rolls in a crown that is far too open: `22-rolls.jpg`. Missing: twigs of one branch keep to that branch and leave a gap to the next. No spec found; the dead `C/limbClumping` promises something near it |
| **flowers sit under the branch as much as on top** | **looks like an engine gap**. Swept: `B/droop` -1 to 1 turns the cluster, the place stays; `B/axillaryShare`, `B/oldWoodFlowering`, `B/flowering` hardly show. Read in the code: `grow/wood_buds.rs` puts side buds round the wood by the leaf spiral, one share for all. Missing: a side bud's chance to flower follows the light on its own side of the wood. No spec found |
| the low, inner crown flowers like the top; in the photograph it is mostly green | **looks like an engine gap**, weaker proof: read in the code, `grow/bloom_light.rs` fixes the light at which flowering stops (10 to 30 % of the best lit shoots). No row reaches it, so nothing could be swept. No spec found |
| flowering tufts hang near the ground on seeds 4, 5, 12 | **still reachable**: `F/crownClearFrac` 0.3 (now 0.2) removes them on both seeds swept, and seed 5's trunk goes from 86 to 50 cm. 0.5 bares the trunk too far |
| trunk 86 cm on seeds 5 and 6, others 42 to 55 | **still reachable**: same row, seen on seed 5 |

## 71 Ghost gum (150 years, photographs 71j and 71crop)

| Difference | Ending |
|---|---|
| leaves strewn along straight rods | **mended**: `F/fineShootLenM` 0.09 to 0.05, `F/twigReachM` 0.8 to 1.6, `F/twigRadialScale` 0.49 to 1, `C/caulineStemShare` 0.65 to 0, `F/branchReadiness` 1.1 to 2.2, `F/paStepBranch` 0.2 to 0.3, `F/shootOrthotropy` 0.65 to 0, `F/sympodialOrderDecay` 0.95 to 0.4, `F/wanderHi` 0.5 to 1.5 |
| fresh green leaf | **mended**: `M/leafFrontGreen` 0.1 to 0.08, `M/transmissionStrength` 0.25 to 0.12 |
| crown too wide and limbs too low (33 to 44 m wide; branching low) | **still reachable**: `F/crownClearFrac` 0.7 (now 0.62) lifts the crown on seed 1 without baring it, less clearly on seed 2; `F/apicalControl` 0.3 keeps a leader; 0.6 narrows to 21 to 24 m and is 28 m tall, with fewer limbs. Next: 0.7 with 0.4 |
| height 19 to 28 m for 27 | **still reachable**: same two rows; `F/phototropism` 0.3 gives 24.5 and 29.4 m, on seed 2 with a thin crown |
| **billows are not round and not sharply parted**; in the photograph each limb ends in its own ball of leaf with sky round it | **looks like an engine gap**. Swept in the close view: `F/twigReachM` 0.05 leaves as sleeves on bare limbs, 0.7 small separate tufts (nearest), 3 and 5 one haze of twigs; `F/fineShootLenM` 0.1 to 1 haze, 0.01 nearly bare; `F/fineShootLeafM2` 0.02 haze, 0.1 tufts with gaps; `F/branchReadiness` 5 bare limbs with small tufts, 1.2 as now; `F/shootMaxM` 0.4 sparse, 1.8 haze; `F/twigForkProb`, `F/twigRadialScale`, `F/budDecayRate`, `C/caulineStemShare` hardly show; `C/limbClumping` nothing. Not tried: `F/twigReachM` 0.7 with `F/fineShootLeafM2` 0.1. If that fails, the same missing cause as the hawthorn's rolls. No spec found |
| leaves do not clearly hang | **still reachable**: `C/upward` acts here; not swept for this. Next: -2 to -4. Open spec `a-grown-tree-s-leaves-sit-the-way-its-species-says` covers the rule itself |
| straight twig ends stick out at 60 years | **still reachable**, small: `F/wanderHi` 4 and `F/twigDroopHi` 5 soften them a little; `F/primaryRadiusM` 0.001 and 0.003 do not |

## 9 Witch hazel (49 and 18 years, photographs 9m, 9l, 9w)

| Difference | Ending |
|---|---|
| too many branches (the owner's point) | **mended**: `F/branchReadiness` 2.2 to 0.6, `F/budStockPerM` 145 to 30, `F/budDecayRate` 0.03 to 0.2, `F/basalBudRelease` 0.2 to 0.02, `F/basitony` 1 to 0.7, `F/paStepBranch` 0.28 to 0.35. 11 to 20 stems at 49 years on the three seeds of the comparison, 22 to 28 on the judged version |
| long straight whips | **mended**: `F/wanderHi` 0.95 to 1.3, `F/wanderRadPerM` 1.7 to 2, `F/lateralPitchHi` 1.45 to 0.7 |
| inside too open at 18 years | **mended** in good part: `F/twigReachM` 1.2 to 1.6, `C/cauline` 0.4 to 1, `C/axillaryFlush` 0.4 to 1 |
| **too little leaf on 23 April** | **engine gap, open spec** `a-spring-leaf-is-full-size-within-weeks`. I put bud break back to the species' own date, `B/budburst` 0.26 (it was 0.16, then 0.19, to hide this), as the host decided in that spec. The April pictures therefore look barer than the ones I reported earlier today: 11 to 16 m² of leaf where 0.19 gave 28 to 39. **This affects the blind comparison: judge the form in the April view, not the leaf** |
| **stems join in a short trunk-like foot**; in the photograph they stand apart from the ground | **still reachable in part**. Swept alone, `F/basalStoolSpread`, `F/basalDecumbency`, `F/basitony` and `F/insertionRad` do not open the foot. Together, `F/basitony` 0.85, `F/basalStoolSpread` 1, `F/basalDecumbency` 0.35 separate the stems at the ground on seeds 1 and 7; seeds 4 and 6 keep a joined foot, and the count rises to 18 to 22 on three of four seeds. Not taken, because the owner's point is fewer. Next: the same with `F/budStockPerM` 15 to 20 |
| seed 7 is almost a small tree on one stem | **still reachable**: `F/basitony` 0.85 with `F/basalStoolSpread` 0.7 makes it a shrub of 18 stems, but gives 27 on seed 4 (now 16). Next: the same with `F/budStockPerM` 20 |
| 22 stems on seed 6 at 18 years | **still reachable**: fewer buds, as above; not tried |

## 185 Teak (140 and 60 years, photographs 185i and 185ks)

**Accepted by the owner, 25 December 2026, 01:37: "Teak: Good enough".** The rows are on `species/pilot-ten-approved`. Open follow-ups: unequal stems; thin seeds 6 and 7; the fold of bark on seed 2 and the lumpy branch on seed 7.

**25 December: stems from one foot. This is the current state.** The owner on U2, 01:00: "Not yet".

**Correction.** The photograph was read wrongly until now, below and in the rounds before. Enlarged at the foot, a seam runs between two stems down to the ground: 185i is a tree of **two stems standing side by side, grown together in the lowest metres**, not one trunk that parts at 4 m. So the cause called missing below is in the engine: `F/basitony` with `F/basalBudRelease`, `F/basalStoolSpread` and `F/basalDecumbency`. No version of the teak had `basitony` above 0, and no sweep contained it. The parked `a-forked-trunk-keeps-two-equal-stems` is not needed for the teak.

What each row does, 140 years, seeds 1 to 3, from U2 and from the version judged at 15:35; the numbers here are from U2 (rows in `sweeps-24-dec/tries.txt`):

| Row | What it does to the teak |
|---|---|
| `F/basitony` 0.2 to 1 | brings strong stems from low on the first shoot; how much of a trunk each becomes follows the value too. Alone it parts the tree at 1 to 3 m, not at the ground, makes the trunk 11 to 27 % thicker on average and ends in a bundle of limbs at every value |
| `F/basalDecumbency` 0.07 to 0 | stems more upright; a small change |
| `F/basalBudRelease` 0.3 to 1 | **a shorter first shoot, so the stems part at the ground**; with `basitony` 1 up to nine stems on one seed, with 0.5 one or two |
| `F/basalStoolSpread` 0.1 to 0.3 | separate feet close together, with a seam; more stems, nearer in thickness; with `basitony` 0.8 and `basalBudRelease` 0.6 up to six |
| `F/sympodialAbort` 0.35 to 0.1 | **the stems go on as leaders** instead of breaking up at 4 to 6 m, and limbs leave at uneven heights; forks per limb fall from about 8 to 5 |
| `F/crownClearFrac` 0.52 to 0.35 | a fuller crown and a thicker trunk |
| `F/insertionRad` 0.3 to 0.5 with `F/shootOrthotropy` 0.45 to 0.25 | the upright plumes at the crown's edge go, the crown closes |
| `F/wanderRadPerM` 1 to 0.5 | most of the corkscrew in the stems goes |

Five tries, D1 to D5; the last is kept. Over U2: `F/basitony` 0.5, `F/basalStoolSpread` 0.2, `F/basalBudRelease` 0.4, `F/basalDecumbency` 0, `F/sympodialAbort` 0.1, `F/sympodialOrderDecay` 0.15, `F/crownClearFrac` 0.45, `F/branchReadiness` 1, `F/wanderRadPerM` 0.5, `F/insertionRad` 0.5, `F/shootOrthotropy` 0.25. No physiology row moved. Pictures: `185-stems.jpg` (photograph, U2, now, whole and foot), `185-twelve.jpg` (twelve seeds, whole at 140, near at 140 and at 60 years).

Twelve seeds. A stem counts from a quarter of the thickest one's thickness. "Together" is one trunk of the same cross-section.

| Seed | stems at 1.3 m, 140 years, cm | together, cm | stems and limbs at 3 m, cm | height, m | forks per limb | 60 years: stems, cm | height, m |
|---|---|---|---|---|---|---|---|
| 1 | 85, 42, 37 | 102 | 69, 45, 42, 37, 25 | 29.9 | 6 | 36, 19, 17 | 18.8 |
| 2 | 117 | 117 | 95, 51, 36, 26 | 23.6 | 11 | 47 | 13.8 |
| 3 | 101, 43, 33 | 115 | 92, 43, 42, 32 | 27.5 | 9 | 38, 17, 16 | 15.6 |
| 4 | 83, 30 | 89 | 83, 30 | 20.8 | 9 | 30, 14 | 14.7 |
| 5 | 89, 39, 36 | 104 | 89, 37, 35 | 29.1 | 6 | 35, 18, 18 | 15.7 |
| 6 | 71 | 71 | 71 | 27.4 | 3 | 31 | 17.0 |
| 7 | 69 | 69 | 63, 30 | 28.6 | 5 | 31 | 20.3 |
| 8 | 88, 48 | 100 | 88, 48 | 30.3 | 7 | 35, 22 | 17.7 |
| 9 | 96 | 96 | 96 | 21.6 | 10 | 34 | 12.6 |
| 10 | 94, 46 | 104 | 89, 46, 30 | 27.7 | 6 | 38, 20 | 15.7 |
| 11 | 99 | 99 | 99 | 27.2 | 6 | 39 | 15.1 |
| 12 | 103 | 103 | 103 | 20.3 | 12 | 38 | 13.5 |

| Still different | Ending |
|---|---|
| the stems are not equal: the thickest is about twice the second, in the photograph they are nearly equal | **still reachable in part**: D2 (`F/basitony` 0.8) gives 79 and 59 cm on seed 1, but six stems on seed 3 and a trunk of up to 133 cm |
| six of twelve seeds have one stem at 1.3 m | right for the species; no seed is a bush |
| 20 to 30 m tall, photograph over 16 m | not measured closer in the photograph |
| trunk 69 to 117 cm together, mean 97 (photograph about 106) | seeds 6 and 7 are thin, 71 and 69 cm, with an open, thin crown |
| **join of the stems** | **sound at the ground on all twelve seeds**, seen close from one side: no gap, no notch, a seam between the stems. The weak places are higher: on seed 2 a fold of bark where a stem leaves at about 3 m, on seed 7 a winding branch that comes out of the trunk in lumps from about 2 m. The parked `root-trunk-anastomosis-wood-fusion` is about wood that grows together; it was not needed for the foot |
| by eye the stems part at about 2 to 4 m, in the photograph at about 4 m | not tried by itself |

---

*The record of 24 December follows. Its reading of the photograph and its "missing cause" are wrong, see the correction above.*

**After the verdict of 24 December, 15:35.** The owner: "Not yet (doesn't fork it's branches and has too many to regular branches directly off the trunk)". Seven tries, each on seeds 1 to 3 at 60 and 140 years. **The version the owner saw stayed the recommended one that day** (`judged 24 Dec 15:35` in `versions-185.json`): none is plainly better at the whole tree. The best, U2, is kept beside it as `tried 24 Dec, limbs that fork (U2)`; `185-forks.jpg` shows both beside the photographs. No physiology row moved.

Counts at 140 years, mean of seeds 1 to 3. A main limb leaves the trunk and is at least a quarter as thick as it; a limb is at least an eighth as thick. Forks are the median over the five thickest limbs. The photograph is counted by eye from one side, so its numbers are rough.

| | photograph 185i | seen by the owner | U1 | U2 |
|---|---|---|---|---|
| main limbs | 3 to 4, two of them steep leaders | 3.7 | 5.3 | 4.7 |
| limbs | 7 to 9 | 15.7 | 12.7 | 12.3 |
| forks per limb | 3 to 5 seen | 7.3 | 10.0 | 10.3 |
| thickest limb over trunk | not measured; two leaders of about equal thickness | 0.33 | 0.40 | 0.46 |
| share of leaf on the five thickest | not measured | 0.40 | 0.55 | 0.66 |
| height and width, m | over 16 | 21.3, 17.2 | 19.2, 20.3 | 22.0, 22.6 |
| trunk drawn, seeds 1, 2, 3, cm | about 106 | 114, 99, 104 | 123, 107, 122 | 113, 99, 117 |

| The owner's point | Ending |
|---|---|
| limbs do not fork | **reachable by rows**: U2 has fewer, thicker, crooked limbs that visibly fork, clearest on seeds 1 and 2. `F/apicalControl` 0.35 to 0.1, `F/sympodialOrderDecay` 0.6 to 0.4, `F/insertionRad` 0.5 to 0.3, `F/whorlStrength` 0, `F/acrotonyStart` 0.2, `F/paStepBranch` 0.35 to 0.2, `F/crownClearStrength` 12 to 7. **Its price**: the middle of the crown is open at 140 years on seeds 1 and 2, and seed 1 is 25.8 m wide |
| too many regular limbs directly off the trunk | ~~a cause is missing~~ (wrong, see the correction). In U2, seed 1, the four thick limbs leave between 3.9 and 4.8 m, in one bundle; on the version the owner saw, 18 limbs follow each other from 4.1 to 12.3 m. Of more than 40 single and joined changes this day none gave few limbs at uneven heights, or the trunk of the photograph, which parts at about 4 m into two equal leaders |

Withdrawn on 25 December. The missing cause: **the trunk's end gives way, and two shoots go on as equals.** The parked `a-forked-trunk-keeps-two-equal-stems` describes it, and asks to be taken up again when a species shows a fork that no rows reach; the teak is one. Whether its parameter would mend this has not been tried on these rows.

Tries T1 to T5 went the wrong way: `F/branchReadiness` 0.6 to 0.8 takes the forks away. T5 on twelve seeds, medians at 140 years: 3 forks per limb against 8.5, 25 limbs against 15, no main limb on half the seeds. The count was made only after the five tries were over.

**The round before the verdict of 15:35, five tries.**  Rows: `last` in `versions-185.json`, the round before is kept there as `round before`. Twelve seeds at both ages, all tries: `target/m7/large5/185/round-3/`; tries in `sweeps-24-dec/tries.txt`.

| Difference | Ending |
|---|---|
| crown opened like a vase | **mended on nine of twelve seeds**: `F/insertionRad` 0.2 to 0.5, `F/apicalControl` 0.07 to 0.35, `F/shootOrthotropy` 0.8 to 0.45, `F/boughUpturn` 0.8 to 0.2, `F/lateralAngleTarget` 0.8 to 1.15 |
| leaf in sleeves along bare limbs | **mended**: `F/fineShootLenM` 0.07 to 0.2, `F/branchReadiness` 3 to 1.4, `F/wanderHi` 1.6 to 2.5. Bare limbs still show below the crown |
| bare thin twigs standing out of the leaf | **mended at 140 years**: `F/twigForkProb` 0.5 to 0, `F/twigReachM` 1.8 to 1.6. At 60 years a few still stand out |
| metallic grey-yellow leaf | **mended**: `M/cuticleGloss` 0.47 to 0, `M/leafSheen` 0.012 to 0, `M/leafReflectance` 0.04 to 0.015, `M/leafChromaVariation` 0.8 to 0.4, darker front and back. Now matt brown-olive. Compared by eye, in our default light |
| leaves did not hang | **mended in part**: `C/upward` -0.1 to -3; many hang, fewer than in the photograph |
| **seeds 5, 6 and 8 still open in the middle** | **still reachable in part**. `F/apicalControl` 0.42 with `F/insertionRad` 0.9 (try 2, G) gives the roundest crown on both seeds drawn, with one leader and a trunk of 115 and 128 cm. 0.35 keeps the steep leaders and lets some seeds part |
| trunk a little thicker: 94 to 129 cm on twelve seeds, mean 112 (photograph about 106, the round before 66 to 108) | **still reachable**: try 4, Q (`F/insertionRad` 0.4, `F/lateralAngleTarget` 1.4) gives 86 to 121, mean 102, but the crown is a narrow brush. A fuller crown makes a thicker trunk in every try |
| 17 to 25 m tall, 15 to 31 m wide | seed 8 is much the widest. Not swept |
| photograph has two leaders, ours part into many limbs at one height | **not settled**. `F/sympodialAbort` 0.2 and 0.6 did not give two. The parked `a-forked-trunk-keeps-two-equal-stems` is about this |
| young tree olive-brown, its photograph green | **still reachable**, not tried, as before |

## Seen across species

The hawthorn's rolls and the ghost gum's billows ask for the same thing: twigs and leaf that stay with their own branch and leave a gap to the neighbouring one. That is my reading of the two sweeps, not a proven cause.
