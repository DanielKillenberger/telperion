# How to refit a species with parameters

Written from the first three pilot species. Extended with each one that follows.

## Before drawing

1. Get four photographs: whole plant with the ground in view, crown edge near, trunk with the first fork, foot or bark.
   Take them from the Commons category of the species, not from the search, and note author and licence at once.
   **Same stage first.** A photograph goes beside our whole tree or trunk only if its size or age is known: a person, a
   sign with the year, a cited tree. Read captions for "planted", years and people. A photograph without a size serves for
   the form of leaf, flower or bark only, and the sheet says "size unknown".
   Reading a size: a person standing is 1.7 m, seated 0.9 m. The horizon lies at the height of the photographer's eyes,
   about 1.6 m, so the pixels from the foot of the tree to the horizon give the scale at the tree.
2. Get one cited height for the age sold. If no source gives an age, note the range and say so.
3. Draw today's tree at eye level (camera 3 degrees up, not from above) beside the photographs. The view from above
   hides a straight trunk and a wrong fork.
   Draw ours with the photographer's camera: distance and lens from the scale, aim from the horizon. Then grow ours
   (`age`) until height and trunk match the photograph. Measure it at 10, 20, 40, 60, 100, 200 and 300 years against cited
   figures: this shows a tree that is right at one age only.
4. Write down in words what the photograph has and today's tree lacks, in the order below.

## Every sheet

- The person of 1.75 m stands in the whole-tree and trunk rows, at the trunk's own distance, with the height written beside
  it: `headless --figure-at <metres>`.
- Under each picture of ours: age, height, trunk thickness at 1.3 m, taken round the drawn surface (`drawn-trunk-measure.py`), not `dbh_m`,
  which leaves out the flare. Under each photograph: size or age and how it is
  known, or "size unknown".
- Photographs keep their shape; never stretch one into a square.
- Keep every still at 1200 pixels or more on the long side and the photograph as large as the source has it, and write the pair list
  (`<index>-pairs.tsv`). Five columns on one sheet are too small to judge; the owner sees one photograph and one still at a time.
- Best is a single tree standing free, with a person, an animal, a bench or a bin near its foot.
- The camera's lens is often in the file's data: vertical view angle = 2 x atan(half the sensor height / focal length). With the horizon
  this gives the distance and the size.
- One pair for each stage: young beside young, old beside old.

## Order of work

Later steps do not undo earlier ones, except that anything which costs carbon moves the height.

1. **Fork and number of stems.** Trunk from the ground: `basitony` near 0, `basalStoolSpread` 0, `basalBudRelease` 0 to
   0.1. Shrub from the ground: `basitony` 1.
2. **Trunk line.** Lean `basalDecumbency`, bend `wanderRadPerM` with low `tropism`. Limbs: `wanderHi`.
3. **Crown.** Limb angle `lateralAngleTarget`; spread `shootOrthotropy` (low is wide); one leader or several
   `apicalControl` (low is several); bare lower limbs `crownClearFrac` and `crownClearStrength`.
4. **Height.** Correct it now, before leaves. See the table.
5. **Bark and foot.** `ridgeScale`, `furrowStrength`, the plate rows; `flareRadius` with `flareFalloff`.
6. **Leaves and twigs.** Leaf outline, then `fineShootLeafM2`, `fineShootLenM`, `twigReachM`.
7. **Flowers.** Place first, then the form of the cluster.
8. **Three more seeds**, all views. Change one group of rows per round and draw five or six variants side by side.

## Faults and the row that repairs them

| What it looks like | Row |
|---|---|
| Straight pole | `basalDecumbency` 0.05 to 0.4, `wanderRadPerM` 0.6 to 3, `tropism` 0.2 to 0.45 |
| Trunk bends like a banana | `wanderRadPerM` below 0.8, `basalDecumbency` below 0.1 |
| Limbs wriggle like snakes | `wanderRadPerM` 2 instead of 3, or `wanderHi` 0.6 |
| Same thickness from foot to first limb | `flareRadius` 1.8 with `flareFalloff` 0.09 and root plate 0.4 (option on teak). A longer flare (0.15 to 0.4) thickens the whole trunk |
| Bark folds into ribs at the foot | `/traits/roots/plate` 0.4 or less |
| Petals have an orange tint | `bloomEyeShare` 0; `leafChromaVariation` and `hueRange` near 0, petals share them |
| Leaf tufts and flowers on old stems | `crownClearFrac` 0.5 with `crownClearStrength` 12, `budDecayRate` 1, `budStockPerM` 30 |
| Many stems at the ground where one belongs | `basitony`, `basalStoolSpread`, `basalBudRelease` down |
| Too short after bending the trunk | `sympodialAbort` towards 0, `apicalRelaxHeightM` up, `branchReadiness` down |
| Thin spire | `apicalControl` 0.25, `sympodialOrderDecay` 0.95, then `branchReadiness` 2 to win the height back |
| Broom of steep parallel limbs | `shootOrthotropy` 0.15 to 0.25, `limbLift` 0 |
| Crown sits too low | `crownClearFrac` 0.4, `crownClearStrength` 5.5; 0.55 with 9 leaves bare spokes with a tuft at the end |
| Old crown opens like a funnel | `crownArrest` 0.5, `apicalRelax` 0.7: the leader stops before the limbs do |
| Tiers like a fir | `paStepBranch` 0.1: steep limbs that compete with the leader |
| Closed crown edge, no sky from below | `fineShootLeafM2` up, `twigReachM` 0.5, `twigForkProb` down: fewer, shorter, leafier twigs |
| Leaves like beads on a string | longer `rachisLength`, more and narrower leaflets |
| Bundles of thin black twigs | `twigReachM` 0.5, `fineShootLenM` 0.1 to 0.13 |
| Smooth bark | `ridgeScale` 0.015 to 0.04, `furrowStrength` 0.8 to 0.95; `peelCurl` must be 0 or plates vanish |
| Bark plates too coarse | `plateScale` and `plateCellScale` 0.006, `ridgeScale` 0.015; below 0.01 the relief is gone |
| Flat pale shade in the crown | `lightWrap` 0.05, `leafSheen` 0.012, `brightnessRangeLow` and `High` 0.3 apart from 0 |
| Flowers down to the foot | `lateralFlowering` 0.03 instead of 0.1, `basitony` low, `crownClearFrac` up |
| Flower clusters are white balls | longer `pedicel`, fewer `florets`, `petalWidth` below `petalLength` |
| Florets stand in rings | `spreadVariation` 0.8, `pedicelVariation` 0.5, `scatter` 0.5 |
| Fan of steep limbs where a dome belongs | `lateralAngleTarget` 1 to 1.3 with `limbLift` 0 to 0.04 |
| Vase of steep stems wanted | `shootOrthotropy` 0.5, `lateralAngleTarget` and `insertionRad` 0.35, `tropismHi` 0.5, `lateralPitchHi` 1.2, `boughUpturn` 0.6 |
| Many stems grown together up to one metre | `basalStoolSpread` 1 |
| Thin crown where a dense one belongs | `fineShootLeafM2` 0.01 to 0.02, `fineShootLenM` 0.12, `twigReachM` 1.2, `branchReadiness` 5 |
| Old tree stops at half its height | `apicalRelaxHeightM` 22 with `apicalRelax` 0.6 to 0.9 |
| Old limbs look like strings of beads | `forkSwell` 1.1 in place of 1.35, `wanderHi` 0.5 |
| Rings around a smooth stem | `peelCurl` 0, `barkGrainStrength` 0 |
| Oval leaves look like maple | `serrationCount` above what `axialSegments` can hold: 12 teeth at depth 0.03 for 26 segments |
| Dark brooms in winter | `twigForkProb` 0.25, `shootRed`, `shootGreen`, `shootBlue` lighter |
| Leaves along the whole twig where they belong at the ends only | `cauline` 0, `branchRosette` 1, `rosetteFronds` 22, `rosetteDepth` 0.08, `shootMaxM` 0.2 |
| Such a plant loses its tufts when old | `paAgingRate` 0, `sympodialAbort` 0, few buds (`branchReadiness` 1.4) |
| Too short at the right trunk | `apicalControl` 0.8 with `apicalRelaxHeightM` 26 |
| Flower amount does not react to `/bloom/flowering` | the species file has `/supernatural/flowering/age14`, which wins; set that one |
| Post without a foot | `buttress` 0.4, `plate` 0.3, `exposure` 0.3 |
| Crown narrow and thin after winning height | `lateralAngleTarget` down to 0.6, `fineShootLeafM2` 0.045, `twigReachM` 0.9, `crownClearFrac` 0.15 |

Trunk thickness follows the leaf area; no growth row moves one without the other.

Rows that did nothing visible: `canopy/cauline` between 0 and 1, `upward`, `outward`, `forwardLean`, `leanRise`, `divergence`, `leafSplay` (a fault, see NOTES), `canopy/size`, `canopy/spacing`, `phototropism` up to 0.3 on teak.
Rows that surprise: a larger `shootMaxM` helps height to about 2 m a year and then starves the tree.

## Values by group

Tested on one species each, so a starting point only.

| Row | Savanna tree (acacia) | Small tree with short trunk (hawthorn) | Tall open-grown broadleaf (teak) | Dense park tree (lime) | Open white gum | Flowering vase (crape myrtle) | Bare forking stems with tufts (frangipani) | Tall tropical tree (rubber) |
|---|---|---|---|---|---|---|---|---|
| `basalDecumbency` | 0.42 | 0.3 | 0.07 | 0.05 | 0.1 | today | today | 0.04 |
| `wanderRadPerM` | 2 | 3 | 0.6 | 0.5 | 0.9 | 1.7 | 0.8 | 0.5 |
| `tropism` | 0.2 | 0.25 | 0.45 | 0.4 | 0.35 | today | today | 0.45 |
| `sympodialAbort` | 0.4 | 0.3 | 0.02 | today | today | today | 0 | today |
| `apicalRelaxHeightM` | 8 | 2 | 18 | today | 22 | today | today | 26 |
| `crownArrest` | 0.5 | not moved | 0.5 | 0.8 | 0 | today | 0 | today |
| `branchReadiness` | 2.6 | 2.55 | 1.4 | 5 | 1.1 | today | 1.4 | 4.5 |
| `crownClearFrac`, `crownClearStrength` | 0.6, 9 | 0.5, 9 | 0.38, 5.5 | 0.1, 4 | 0.45, 9 | 0.25, 7 | 0.5, 12 | 0.15, 2 |
| `flareRadius`, `flareFalloff` | 1.65, 0.25 | 1.5, 0.08 | 2.1, 0.15 | 1.6, 0.05 | 1.45, 0.12 | 1.3, today | 1.25, today | 1.4, 0.15 |

"today" means the row was not moved. Conifer with a leader and palm: not tried yet.

## Cost per species

Rounds are drawn scans, sheets included. Times are read from the files of the drawings, from first scan to final sheet.

| Species | Rounds | Time | Not reached with parameters |
|---|---|---|---|
| Umbrella thorn acacia | 12, then 6 | 7 minutes, trial not counted | several stems from the ground, dense crown when old, thorns, dead wood |
| Common hawthorn | 9, then 2 | 4 minutes | blossom crowded on some shoots only, thorns |
| Teak | 17, 8, then 5 | 5 minutes | height when young, the giant of 500 years |
| Small-leaved lime | 12, then 2 | | trunk too thick for its age, heart-shaped leaf base, fine teeth |
| Ghost gum | 13 | | hanging leaves, round old crown, peeling |
| Crape myrtle | 9 | | bare lower stems, crinkled petals |
| Red frangipani | 11, then 5 | | broad deep red petals, fork at the ground |
| Para rubber tree | 7 | | hanging leaves, trunk when young, flaky bark |

Lime, ghost gum and crape myrtle were worked on side by side: 45 minutes together, photographs, sources and large stills included.
Frangipani and rubber side by side: about 25 minutes together.

The second round of the first three (sources, photographs of known size, new sheets, refit) took 40 minutes together, most of it
the search for sources and photographs. The first round compared trees of different size and had to be done again.
