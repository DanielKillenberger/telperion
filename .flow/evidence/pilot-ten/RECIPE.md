# How to refit a species with parameters

Written from the first three pilot species. Extended with each one that follows.

## Before drawing

1. Get four photographs: whole plant with the ground in view, crown edge near, trunk with the first fork, foot or bark.
   Take them from the Commons category of the species, not from the search, and note author and licence at once.
2. Get one cited height for the age sold. If no source gives an age, note the range and say so.
3. Draw today's tree at eye level (camera 3 degrees up, not from above) beside the photographs. The view from above
   hides a straight trunk and a wrong fork.
4. Write down in words what the photograph has and today's tree lacks, in the order below.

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
| Same thickness from foot to first limb | `flareRadius` 1.5 to 2.1 over a long `flareFalloff` of 0.08 to 0.25; no growth row does it |
| Many stems at the ground where one belongs | `basitony`, `basalStoolSpread`, `basalBudRelease` down |
| Too short after bending the trunk | `sympodialAbort` towards 0, `apicalRelaxHeightM` up, `branchReadiness` down |
| Thin spire | `apicalControl` 0.25, `sympodialOrderDecay` 0.95, then `branchReadiness` 2 to win the height back |
| Broom of steep parallel limbs | `shootOrthotropy` 0.15 to 0.25, `limbLift` 0 |
| Crown sits too low | `crownClearFrac` 0.5 to 0.6, `crownClearStrength` 9 (12 is the limit) |
| Bundles of thin black twigs | `twigReachM` 0.5, `fineShootLenM` 0.1 to 0.13 |
| Smooth bark | `ridgeScale` 0.015 to 0.04, `furrowStrength` 0.8 to 0.95; `peelCurl` must be 0 or plates vanish |
| Bark plates too coarse | `plateScale` and `plateCellScale` 0.006, `ridgeScale` 0.015; below 0.01 the relief is gone |
| Flat pale shade in the crown | `lightWrap` 0.05, `leafSheen` 0.012, `brightnessRangeLow` and `High` 0.3 apart from 0 |
| Flowers down to the foot | `lateralFlowering` 0.03 instead of 0.1, `basitony` low, `crownClearFrac` up |
| Flower clusters are white balls | longer `pedicel`, fewer `florets`, `petalWidth` below `petalLength` |
| Florets stand in rings | `spreadVariation` 0.8, `pedicelVariation` 0.5, `scatter` 0.5 |

Rows that did nothing visible: `canopy/size`, `canopy/spacing`, `phototropism` up to 0.3 on teak.
Rows that surprise: a larger `shootMaxM` helps height to about 2 m a year and then starves the tree.

## Values by group

Tested on one species each, so a starting point only.

| Row | Savanna tree (acacia) | Small tree with short trunk (hawthorn) | Tall open-grown broadleaf (teak) |
|---|---|---|---|
| `basalDecumbency` | 0.42 | 0.3 | 0.07 |
| `wanderRadPerM` | 2 | 3 | 0.6 |
| `tropism` | 0.2 | 0.25 | 0.45 |
| `sympodialAbort` | 0.4 | 0.3 | 0 |
| `apicalRelaxHeightM` | 4.4 | 2 | 20 |
| `branchReadiness` | 2.6 | 2.55 | 2 |
| `crownClearFrac`, `crownClearStrength` | 0.6, 9 | 0.5, 9 | 0.55, 9 |
| `flareRadius`, `flareFalloff` | 1.65, 0.25 | 1.5, 0.08 | 2.1, 0.15 |

Conifer with a leader, shrub from the ground and palm: not tried yet.

## Cost per species

Rounds are drawn scans, sheets included. Times are read from the files of the drawings, from first scan to final sheet.

| Species | Rounds | Time | Not reached with parameters |
|---|---|---|---|
| Umbrella thorn acacia | 12, after an earlier trial on the same tree | 7 minutes, trial not counted | see-through crown edge, thorns, dead wood |
| Common hawthorn | 9 | 4 minutes | blossom crowded on some shoots only, thorns |
| Teak | 17 | 5 minutes | closed dome at full height |
