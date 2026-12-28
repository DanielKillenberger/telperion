---
id: a-limb-thins-toward-its-young-end
title: A limb thins toward its young end
---

## Goal

A limb gets slimmer toward its tip, because its youngest piece has had one year to put out side shoots and every older piece has had one year more. A spruce limb then ends in a pointed tip and not in a broad tuft.

Owner, 24 Dec 2026, 15:35, on the 60-year Norway spruce: "it needs to be thinner towards the end of the branch like tips."

## What was found

- Seen (`species/norway-spruce` b17676652, `.flow/evidence/norway-spruce/DIFFERENCES.md`, "Fifth round", with `thin-ends.txt` and `fifth-round.jpg`): 28 changes of one parameter each on the 60-year tree, seed 1. None thins only the outer part of a limb. `twigReachM` 0.35 slims the tuft along the whole limb and opens the crown.
- Read in the code by the host on master e66899d6d, `crates/telperion-core/src/pipeline/grow/twigs.rs`: a shoot's length is `terminal_reach`, times a scale that grows with the distance from the trunk (`twigRadialScale`), times a random share, times `0.55 + 0.45 * wood_factor` (lines 1349 to 1352, again 1480 to 1483 for paired shoots). `wood_factor` falls with the thickness of the bearing wood and is always 1 on the end piece of a limb (line 1193). So the longest shoots stand at the end.
- Unknown: whether following the bearer's age is enough to give the pointed tip, what it does to broadleaved species whose shoots are longest at the end by nature, and what it costs. Nobody has tried it in the engine.

## Acceptance Criteria

- **R1 Trial first.** A trial build lets a lateral shoot's reach follow the age of the piece that bears it, from its birth year, by degree. It is drawn on the newest Norway spruce rows (`last` in `versions.json` of `species/norway-spruce`), 60 and 30 years, seeds 1 to 3, whole tree and one limb close, beside the photographs and beside the same rows without it. If no value gives slimmer tips in the pictures without opening the crown, the work stops here with that finding.
- **R2** One new form parameter, 0 to 1, default 0: how far a shoot's reach follows the years its bearer has had. At 0 every shipped preset is the same to the byte.
- **R3** It acts by degree, tested on the reach of shoots along one limb: the mean reach rises from the youngest piece inward at every value above 0, and the steps between neighbouring years shrink as the shoots near their full reach.
- **R4** Paired shoots and the growing states between years follow the same rule: a shoot does not jump in length when its bearer turns a year older.
- **R5** The parameter is in the schema, the Studio, the authoring tools' lists and the documentation, with a botanical source for the yearly extension of side shoots on conifer limbs. Growth time and memory of spruce, pine and oak are given before and after.

## Boundaries

- No parameter for the shape or angle of a tip, and no branch by species or plant kind.
- A limb's end that lifts again while its side shoots hang is a different gap: the end shoot and the side shoots take their droop from the same rows. It is not part of this.
- No preset is retuned here.

## Decision Context

- 24 Dec 2026, host: filed under the owner's rule that QA lists what the parameters cannot reach and files it ("file any gaps for the engine as an issue or a spec"). Whether 1.0 waits for it is the owner's decision after seeing the fifth round.

## Open Questions

- Should 1.0 wait for this (owner)?
