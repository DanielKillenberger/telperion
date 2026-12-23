# Which faults need an engine change: first try of the sorting step

23 Dec 2026. `briefs/sort-faults.md` applied to the ten pilot species and to the trial on `trial/shared-causes` (4f95bd2cb). Nothing was drawn and no judge ran. The faults are those of the first pass, before the refit on `species/pilot-ten`. "Set there" means the value is in that branch's `changes.json`, not that the fault is gone.

**Result.** No new gap is proven. Two known gaps get a line: prickles on bark, and leaf length. The strongest candidate for a new spec is a branched flower cluster; the drawn try is missing.

This sorting was done by the session that runs the check. It made none of these trees and judged none.

## Pilot species, major faults

| Species | Fault | Major by | Answer | Parameters or missing thing | Shown, or the try that would settle it |
|---|---|---|---|---|---|
| 111 lime | no heart-shaped base, no teeth | both | repairable | `/element/` `baseFullness`, `serrationDepth`, `serrationCount`, `widestAt` | set there, not yet judged |
| 111 lime | open tiers for a dense crown | Astra | not known yet | trunk-line rows and `crownClearFrac` 0 helped in the trial, but the crown stayed looser than the photograph | the refitted tree |
| 185 teak | mesh of bare thin twigs | both | repairable | `twigReachM`, `fineShootLenM`, `fineShootLeafM2` | shown on the pilot sheet of 185 |
| 185 teak | leaves 19 cm for 30 | Opus | repairable | `/element/length` was 18.9 cm and was drawn at 18.6: the value was wrong, not the engine | set to 34 cm there; measure again |
| 185 teak | card half dead | Opus | repairable | should follow from the two above | the new card |
| 71 ghost gum | long bare stray limbs | both | not known yet | `sympodialAbort`, `twigForkProb`, `crownArrest` untried | one tree with the three moved |
| 71 ghost gum | upturned root spikes | Astra | repairable, untried | `/traits/roots/` `plate` 0.88 (0 to 1), `exposure` 0.32 (0 to 1), `reach` 9 (0 to 40), all down | `plate` 0 puts surface roots to sleep, so the spikes can go; whether good roots remain is open |
| 147 redwood | small bark plates for long fibres | Astra | not known yet | `plateElongation` 6 (0 to 16), `plateIdentity` 0.75, plate and ridge scales | one trunk with `plateElongation` 16 and `plateIdentity` low |
| 60 Atlas cedar | needles 4.8 mm | Astra | engine, known | leaf length: set to 25 mm | line below |
| 60 Atlas cedar | bottlebrush for rosettes on spurs | both | not known yet | `/canopy/axillaryFlush` is 0 (0 to 1) | one tree with it at 1, after the leaf length is repaired |
| 158 black pine | needles 3.2 cm | both | engine, known | leaf length: set to 11.6 cm | already named in that spec |
| 158 black pine | hairlike foliage | Astra | not known yet | may follow from the short needles | look again after the leaf length is repaired |
| 86 crape myrtle | dark banded bark for smooth peeling bark | both | repairable | lenticel rows to 0, `exfoliation`, `peelCurl`, plate rows, colours | set there, not yet judged. Strips that stand off belong to the parked spec |
| 86 crape myrtle | stiff spikes of flat flowers for loose crinkled panicles | both | not known yet | see "Nearest to a new spec" | see there |
| 90 frangipani | thin twigs for stout forks | both | repairable, untried | `primaryRadiusM`, `twigForkProb`, `branchReadiness`, `twigReachM` | forking and readiness are set there; the thickness is not |
| 90 frangipani | leaves along the shoots, not at the tips | both | not known yet | `/canopy/apicalTuft` 0.35 (0 to 1), `/canopy/branchRosette` | one tree with `apicalTuft` 1 |
| 90 frangipani | flowers as hollow rings | Astra | repairable, untried | `/bloom/spreadVariation` and `/bloom/pedicelVariation` are 0 (up to 1 and 0.9). The parameter's own text calls 0 "the spokes of a wheel" | one close picture |
| 45 blackberry | leaf reads as simple | both | repairable | `/canopy/rachisLength` was 0, which put `leafletCount` 5 to sleep | set there, not yet judged |
| 45 blackberry | no prickles | both | engine, known | prickles on bark | line below |
| 45 blackberry | stiff bush for arching canes | Opus | not known yet | `basalDecumbency`, `boughUpturn`, the `twigDroop` rows | one plant with all three at the arching end |

196 rubber tree has no fault from the first pass.

## The trial's faults

No judge weighed these, so they file nothing by themselves.

| Fault | Answer | Why |
|---|---|---|
| green foot | engine, known | moss is written into the shader; only `barkRoughness` 0 removes it, and then the bark shines. The spec already names the acacia |
| straight trunk line | repairable | shown with `basalDecumbency`, `wanderRadPerM`, `tropism`, `apicalRelaxHeightM` |
| foot as thin as the trunk | repairable | shown with `flareRadius` and `flareFalloff` on the pilot sheets |
| crown starting at one height | repairable | shown with `crownClearFrac` and `crownClearStrength`, drawn at both ends |
| flat light on leaves | not known yet | `lightWrap`, the brightness range and `leafSheen` help a little. The trial names missing shadows of leaf on leaf; that would be a matter for the renderer |
| dead and broken wood | not known yet | the trial found no cause for it in growth; no judge called it major on these species |
| loose slivers of root; lime bark swirled by a wide flare | none of the three | these look like plain defects in what is already built |

The last row shows a hole in the three answers: a defect is neither a parameter to set nor a missing one. Decided by the parent on 23 Dec 2026: an ordinary bug report with the picture, outside this step.

## The builder's four causes, added 23 Dec 2026

From `NOTES.md` and `RECIPE.md` on `species/pilot-ten` (0fbaa5bca). No judge has seen those trees, so nothing here says how good they are.

| Cause the builder names | Answer | Why |
|---|---|---|
| trunk keeps its thickness between foot and first limb | not known yet, a real cause is missing | see below |
| leaf tufts at every shoot close the acacia's crown edge | not known yet | the builder is trying the extremes; his numbers decide |
| blossom cannot crowd on some shoots and skip others | not known yet, probably repairable | in `bloom.rs` one draw decides a whole shoot, and with `/bloom/axillaryShare` above 0 its outer leaf axils flower together. The hawthorn has it at 0 and flowers from single side buds (`lateralFlowering` 0.03). Try: `axillaryShare` 1 with a lower `flowering` |
| no dead or broken wood | engine by the code, not filed | a limb without leaves is removed whole after 2 years (`bare_shed_years` in `grow/traits.rs`, a fixed number). No parameter keeps it, no open or parked spec was found that asks for it. No judge called it major on these species, so it waits until one or the owner does |

### Trunk thickness

**In the code** (`grow/mechanics.rs`). Each piece of trunk gets the larger of two sections: enough sapwood for the leaves above it, or enough to carry weight and wind. Below the first limb the leaves above are the same at every height, so the first gives an even trunk. The second does grow towards the ground, because the lever gets longer. The builder's "no growth row for it" is therefore true in effect for some trees, not by law: it depends on which of the two wins, and on whether the bole once stood inside the crown.

**Measured**, grown thickness only, without the foot's flare: radius at the ground over radius at the first limb. The first limb is the first side branch at least a fifth as thick as the trunk.

| Species, age | First limb, m | Ground over limb, seeds 1 and 2 |
|---|---|---|
| 185 teak, 60 | 5.3, 2.4 | 1.07, 1.00 |
| 185 teak, 60, refitted | 4.9, 2.4 | 1.02, 1.01 |
| 196 rubber tree, 45 | 2.3, 2.7 | 1.00, 1.00 |
| 71 ghost gum, 60 | 1.1, 2.4 | 1.01, 1.01 |
| 158 black pine, 60 | 2.7, 3.5 | 1.04, 1.06 |
| 111 lime, 70 | 6.7, 4.0 | 1.39, 1.13 |
| 147 redwood, 80 | 17.9, 18.6 | 1.64, 1.74 |
| 60 Atlas cedar, 80 | 17.4, 17.0 | 2.93, 2.45 |

So it does not touch every tree. Redwood, cedar and lime taper by themselves; teak, rubber tree and ghost gum stand on an even pole, black pine nearly.

**What a tree shaped by even stress would have.** By the cube-root rule (thickness cubed grows with the distance below the wind's centre in the crown), with that centre guessed at 10 m on the first teak and 7.5 m on the rubber tree: about 1.29 and 1.13. This is arithmetic, not a measurement of real trees. No source with measured taper on open-grown trees of these species was found.

**Parameters tried** (seed 1):

| Parameter, bounds | Tried | Result |
|---|---|---|
| `/traits/wood/workingStressMpa`, 1 to 100 | 40 and 100: teak and rubber tree | 1.01 and 1.00: weight and wind never decide |
| | 4: teak, rubber tree | 1.21 and 1.14, but teak falls from 14.6 to 11.7 m and rubber tree from 12.7 to 10.4 m; the refitted teak stays at 2.8 m |
| | 1 and 2: teak, rubber tree | they stay at 1.5 to 2.2 m |
| `/surface/flareRadius` 1 to 8 with `/surface/flareFalloff` up to 1 | 1.35 with 0.4 on the refitted teak | drawn thickness from 1 m up to the limb 1.21, grown 1.02. The look can be reached |

Wind is a fixed number in the code (30 Pa). Raised to 100 in a local test build it gave 1.16 on teak and 1.14 on the rubber tree and cost 2.5 to 3.2 m of height; at 300 both stayed under 2 m. So "more wind" is not the missing parameter either: extra load only adds wood, and the tree pays for it in height.

**Answer.** Not a proven gap, because the flare reaches a tapered look. It does so as paint over the growth: the wood does not know of it, the trunk thickness our numbers report at 1.3 m is the grown one, and one pair of values must serve both the root foot and the whole bole. The missing cause in plain words: a real trunk lays its new wood where it bends most, so the same wood goes low instead of evenly.

**What is missing for a spec:** one picture of the refitted teak's trunk with the flare off, with the builder's 2.1 and 0.15, and with 1.35 and 0.4. The job was queued and ended to relieve the desk; files and values are kept. If the third trunk convinces, this is a line in the builder's recipe. If it does not, the spec's parameter would be how strongly new wood follows bending along a stem, 0 as today, with the year's wood unchanged in total. That is a cause and not a shape, it works on every stem, and seeds keep differing because their crowns do.

How to repeat: put `trunk_taper.rs` into `crates/telperion-core/examples/` and run it on a family file. Runs used the grower of this branch; master differs in ten files of `grow`, none of them `mechanics.rs`.

## Drafts

Both accepted by the parent on 23 Dec 2026, who files them; the prickle line as a proposal for after 1.0. The drawn try for crape myrtle goes to the species builder.

**1.** Line for `a-trunk-can-carry-spines`, Decision Context:

> - 23 Dec 2026, quality check: also European blackberry (45, both judges major: "canes should be visibly thorny") and dog rose (24, one judge major, one minor: "conspicuous hooked prickles should occur"). In both the prickles sit on thin canes, and the rose's are hooked. The goal and R1 to R5 speak of a trunk, so a build could pass and leave both species smooth. Proposed: R1 and R2 also hold for thin canes, the prickle can be hooked by degree, and R5 adds these two species. Evidence: `ENGINE-GAPS.md` in `.flow/evidence/a-gate-decides-when-a-tree-is-good-enough/` on `qa/a-gate-decides-when-a-tree-is-good-enough`.

**2.** Line for `a-leaf-is-drawn-at-the-length-its-species-gives-it`, Decision Context:

> - 23 Dec 2026, quality check: also Atlas cedar (60): set to 25 mm, drawn at 4.8 mm, one judge major, one minor. Japanese black pine (158), named above, got a major from both judges for it. Both also read as bottlebrush or hair where tufts belong; look at that again after this repair, before anyone looks for a second cause. Teak (185) does not belong here: set 18.9 cm, drawn 18.6 cm. Evidence: `ENGINE-GAPS.md` in `.flow/evidence/a-gate-decides-when-a-tree-is-good-enough/` on `qa/a-gate-decides-when-a-tree-is-good-enough`.

There is no third draft, because no third gap holds up.

## Nearest to a new spec: a branched flower cluster

Not ready, not to be published. Crape myrtle (86) got a major from both judges for it, rowan (121) from one ("broad branching clusters"). Empress tree (88) should have panicles too, but its flowers stand singly along the twigs, which may be another cause.

- Read in `pipeline/foliage/bloom.rs` and `docs/parameters.md` on master: a cluster is one axis with single stalks along it. `florets` 1 to 64, `rachis` 0 to 1 m, `pedicel` 0 to 0.5 m, `spread` 0 to 180 degrees, `taper`, and three rows for variation. No row branches the axis and none crinkles a petal; `petalCurl` and `petalNotch` are the nearest.
- A search of the open, parked and finished specs found none that has it.
- Missing proof: one crape myrtle with long stalks and `spreadVariation`, `pedicelVariation` and `scatter` at their upper ends. The first two were 0 on it. If it reads as a loose panicle, this is repairable and there is no gap.
- If it fails: a parameter for side axes on the flower stalk, by degree, 0 being today's cluster.
