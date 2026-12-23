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

The last row shows a hole in the three answers: a defect is neither a parameter to set nor a missing one. Proposal: an ordinary bug report with the picture, outside this step.

## Drafts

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
