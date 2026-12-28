# Bring one species closer: code searches, you pick

**What it is good for:** one named fault that a number or a close picture shows, such as pale bark, standing leaves or a fork that is too high. It finds which rows move that fault, cheaply. **What it is not:** a repair of a tree whose habit is wrong. There it changes little, because it moves a few rows and keeps to what the numbers see; such a tree needs a person or a model that retunes it as a whole. If the outline itself is the fault, say so and stop.

For one short session on one species. Read this page and nothing else; `tune` is `target/ci/tune`. Never open or `grep` a family file, `metrics.json` or `search.json`, each one long line: the replies hold what you need.

**The budget is 10 model calls and 5 pictures beside the photographs.** Put several searches in one command line and look at their sheets together. A picture is worth opening only when a pick rests on it.

## 1. One brief

Look at each photograph once and write one file:

```json
{"seeds": [1, 2, 3], "age": 60, "references": ["photo.png"],
 "targets": {"height_m": [14, 18], "equal_stems.lean_deg": [5, 25]},
 "seen": {"height_m": "photo.png, the person beside it", "equal_stems.lean_deg": "photo.png"},
 "faults": ["The bark is darker and more finely split than ours"]}
```

- A target is a range the photograph or a named source supports, wide enough for one plant beside another. What a photograph does not show gets no target.
- The habit always has a target, from the photographs, or a search trades it away; `search` refuses a brief without all five: `equal_stems` (how many stems lead), `equal_stems.lean_deg` (how steep they are), `equal_stems.from` (height of the first fork), `crown_widest_share`, `crown_width_height_ratio`. What today's tree already has right is a target too.
- A fault is what is still wrong, seen in the photograph beside today's tree, in one sentence. A judge's list may be handed to you; the photograph decides.
- `references` are paths relative to the brief's own file. Photographs are PNG (`sips -Z 1000 -s format png a.jpg --out a.png`). Crop a close view to the part the fault is about.

`tune init NAME --family FILE --brief BRIEF --short` starts the session and draws the photographs beside today's tree at every seed as `sheet`. To correct a brief later, `tune brief NAME --brief FILE` takes a file with only the `targets`, `seen` and `faults` that change; naming a photograph there again shows it twice.

In every reply `targets` heads the columns and `is` holds a tree's values in that order: `12.5` is inside, `"12.5 below"` is a value under its range.

| Metric | Reads |
|---|---|
| `height_m`, `crown_width_m`, `crown_width_height_ratio` | size and shape |
| `dbh_m` | thickest trunk at 1.3 m |
| `crown_base_m` | lowest leaf above the ground |
| `crown_profile.0` to `.9` | crown width in ten bands from the ground up, as shares of the height |
| `crown_open_share` | gaps: share of the crown's outline without a leaf |
| `crown_widest_share` | height at which the crown is widest, as a share of the height |
| `equal_stems`, `.foot` | stems at least half as thick as the thickest, at half the height; at the foot |
| `equal_stems.from` | height from which there are two of them, as a share of the height; 1 where there never are |
| `equal_stems.lean_deg` | how far those at half height lean from upright |
| `leaf_hang_deg` | how far the middle leaf points below level; negative where leaves stand |
| `leaf_area_m2`, `branch_count`, `twig_count` | amount of leaves, branches and twigs |
| `foliage_length_m.median`, `foliage_width_m.median` | size of a leaf |

## 2. Faults a number sees: search

```sh
tune search NAME --aim --row /traits/form/insertionRad=0.2:0.8 --row /traits/form/apicalControl --fault "..."
```

`--aim` tries 200 points at every seed and offers those nearest all targets of the brief, the nearest as number 1. Name the rows that could act on the targets not yet met, two to eight of them, together; rows that move forks change the height too, so add `heightScale`. A range left out is the span of the shipped presets; one beyond a row's bounds is refused, and `admits` states them.

A search grows every try at every seed. Give the command a timeout of 10 minutes, and `--tries 60` for a tree over 20 m or 100 years.

`unmet` in the reply names targets no try reached; the same command with `--gap` and each row's whole bounds keeps the tries `scripts/tree-check/gap.py` asks for. Widen a range once if the best candidates stand at its end; otherwise leave the target unmet and say so.

## 3. Faults only a picture shows: a sheet

```sh
tune search NAME --row /material/furrowStrength --row /material/ridgeScale=0.005:0.05 --view bark --photo bark.png --fault "..."
```

One fault, one to three rows. A colour named without its channel, `/material/bark=0.5:1.2`, moves its three rows together from dark to light, as a share of today's; name the channels only where the hue is wrong. Without `--aim`, 24 tries are spread over the ranges, and those that look different are offered: first the ones that lose no target today's tree meets. `leaves` marks a candidate that loses one.

- `--view`: `whole`, `bare` (no leaves), `clay`, `leaf` (one leaf), `bark` (breast height from 2 m), `crown`.
- `--shot '{"distance":10,"elevation":-10,"targetHeight":0.3,"fov":50}'` stands the camera where the photograph was taken: metres from the trunk, degrees above the point it looks at (negative looks up), that point as a share of today's height, lens in degrees. `fill` in place of `distance` sets how much of the picture's height the tree fills.
- `--photo` names another PNG than the brief's first. `--show` 1 to 8, `--tries N`.

The sheet is `sheet` in the reply: the photograph, today's tree as 0, then the candidates by number, four in a row.

## 4. Pick

`tune pick NAME 3` makes candidate 3 the next version. Open the sheet before every pick and pick only what you have seen there. Numbers choose which tries reach the sheet; they never decide a pick. Where none is closer on its fault with the habit kept, pick none; you may search once more with other rows or a narrower range. A pick that loses a habit target the start met is refused. It starts from the version its search saw, so of searches run together pick from one, or run the next after the pick.

The pick's own `sheet` holds the photographs, the start at every seed marked 0, and below it the new version at every seed marked with its number. Open the last one and ask: **is this closer to the photograph than the start?** If not, or if a seed is broken, `tune checkout NAME N` goes back to version N; keeping the start, `tune checkout NAME 0`, is a normal answer.

## Several species in one session

Finish one species before the next: its brief, its searches, its last sheet. Keep nothing in mind from one to the other but this page.

## Which rows act on what

All under `/traits/form/` unless a group is written. `docs/parameters.md` has each row's meaning; `grep -A4` one row there rather than reading it.

| Fault | Rows |
|---|---|
| Height, leader against side limbs | `heightScale` `shootMaxM` `apicalControl` `apicalRelax` `apicalRelaxHeightM` |
| Low or many forks | `sympodialAbort` `sympodialOrderDecay` `apicalControl` `branchReadiness` |
| How steeply limbs leave and end | `insertionRad` `lateralAngleTarget` `lateralPitchHi` `shootOrthotropy` `boughUpturn` |
| Bare trunk, narrow crown | `neighbourCloseness` |
| Old limbs hang too little or too much | `limbMoeShare` `creepRatio` `reactionStrain`, each by its source |
| Several stems at the foot | `basitony` `basalStoolSpread` `basalBudRelease` `basalDecumbency` |
| Straight or winding wood | `wanderRadPerM` (young) `wanderHi` (old) `tropism` |
| Twigs: number, length, hang | `twigForkProb` `fineShootLenM` `twigReachM` `twigDroopLo` `twigDroopHi` `twigSlenderness` (how thin a hanging one is) |
| Limbs from one point, tiers | `whorlStrength` `acrotonyStart` `paStepBranch` |
| Trunk's foot | `/surface/flareRadius` `/surface/flareFalloff` `/surface/cambialFluting` `/traits/roots/buttress` `/traits/roots/exposure` |
| Leaves hang or stand | `/canopy/upward` `/element/curl` `/canopy/scatter` `/canopy/outward`; not every row acts on every crown, so try them together |
| Leaf size, number, clumps | `/canopy/spacing` `/canopy/sizeVariation` `/canopy/limbClumping` `/canopy/basalShedding` |
| Leaf outline | `/element/width` `/element/widestAt` `/element/tipSharpness` `/element/baseFullness` `/element/lobeDepth` `/element/cup` |
| Leaf colour | `/material/leafFront` from dark to light; its hue by `/material/leafFrontRed` `Green` `Blue`; also `/material/brightnessRangeLow` `High`, `/material/crownShade` |
| Bark pattern | `/material/ridgeScale` `/material/furrowStrength` `/material/plateCellScale` `/material/plateStretch` `/material/plateDome` `/material/barkMottleStrength` `/material/peelCurl` |
| Bark colour, old bark | `/material/bark` `/material/mature` from dark to light; their hue by `/material/barkRed` `Green` `Blue`, `/material/matureRed` `Green` `Blue`; where it shows by `/material/matureRadius` `/material/upperBarkHeight` |
| Where flowers stand | `/bloom/axillaryShare` `/bloom/lateralFlowering` `/bloom/oldWoodFlowering` `/bloom/flowering` |
| Form of the flower | `/bloom/petalCup` `/bloom/petalCurl` `/bloom/petalNotch` `/bloom/petalWidth` `/bloom/open` `/bloom/spread` |

A row that changes nothing on a sheet (`alike` counts such trees) may be asleep: its `dormant` line in `docs/parameters.md` says what wakes it. `/traits/wood` rows are measured facts and are never searched.
