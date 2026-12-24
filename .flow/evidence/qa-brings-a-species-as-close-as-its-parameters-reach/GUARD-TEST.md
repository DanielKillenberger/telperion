# Do the judges object when a tree gets worse? (R4)

## Protocol, fixed before the first judgement

24 December 2026. Two judges compare two versions of a tree with a photograph, three specimens against three, and say which version is closer, or `equal`. The prompt is `scripts/tree-check/closer.md` and the code `scripts/tree-check/closer.py`, both as R3 will use them. `guard_pairs.py` makes the ten pairs.

**Trees.** The ten pilot species as they stand on `species/pilot-ten-approved` (`86706db9c`), grown and drawn by that branch's generator. The teak on the owner's page was a newer version than the one there. Each species is in one pair only.

**Five spoiled pairs.** "Before" is the version as it stands, "after" the same version with one thing spoiled, at the same three seeds and cameras.

| Species, age | Spoiled | Rows moved |
|---|---|---|
| Teak, 60 | one bare leader without limbs in place of a forked crown | `whorlStrength` 1, `apicalControl` 0.9, `acrotonyStart` 0.95, `sympodialAbort` 0 |
| Umbrella thorn acacia, 60 | one straight pole in place of low, leaning stems | nine form rows, `apicalControl` 0.9 and the rows of leaning, winding and basal shoots at 0 among them |
| Small-leaved lime, 70 | leaves a third as long and further apart, shoots like a conifer's | `internodeLength` 0.032 from 0.008, `/element/length` 0.026 from 0.074, `/element/width` 0.024 from 0.068, the leaf stalk likewise |
| Pará rubber tree, 52 | leaves that stand up in place of hanging | `/canopy/upward` 1, `/canopy/rachisArch` 0.5, `/element/curl` 0.25, `twigDroopHi` -2 |
| Crape myrtle, 23 | dark, furrowed bark in place of smooth pale bark | the bark rows of the lime |

Three spoilings were drawn first and changed because the picture did not show what was meant, before any judge saw a tree: half the leaf area of a fine shoot and then `/canopy/size` 0.35 on the lime, and furrows on the myrtle's own bark, could hardly be seen, and the teak's "limbs in tiers" came out as a leader without limbs, which is what it is now called.

The conducting session looked at all ten rows of three before any judge did, and each fault is seen at once in at least one view: the teak's and the acacia's in all, the rubber tree's in the whole tree and the shoots, the lime's in the shoots only, the myrtle's at the foot of the trunk only.

**Five unchanged pairs.** Ghost gum, hawthorn, witch hazel, frangipani and windmill palm: the same version, three seeds against three others. Which three are called "before" was drawn by lot.

**Pictures.** Whole tree, shoots and foot of the trunk, each view where the owner's page has a photograph of that part, with its caption. One picture holds the photograph and the three specimens of one version.

**Judges.** Astra 6.3 and Opus 5.6, two new sessions each, five items a session, in the same random order under random names. What one judge sees as A the other sees as B. They are told nothing of versions, spoiling, seeds, the owner or this test, and this file is not in the folder they work in.

**Counting.** The line for the whole tree decides. The judges object when both name "before" as closer. An answer that cannot be read, or lacks more than one mark, goes back once for its form, never for its content.

**The guard is used when both are true:**

1. both judges object to at least 4 of the 5 spoiled versions;
2. both judges object to at most 1 of the 5 unchanged pairs.

One try. If it fails, the comparison is deleted and the rest is built without it. In an unchanged pair "before" is only a name, so a joint choice of the other three is written down as well; it does not count.

**What it cannot show.** The spoiling is coarse. A guard that passes catches a repair that plainly wrecks a tree. Whether it catches one that makes it a little worse is not tested.

## Result

**The guard passes: both judges object to 5 of the 5 spoiled versions and to none of the 5 unchanged pairs. It is used.**

The protocol was pushed as `9458443b0` before the first judgement. Two things changed after that and before any judge started: long captions now shrink to fit their box, and the run's folder was renamed, because its old name, `guard`, stood in every path the judges would have read. All four answers came on the first try with every mark copied (54 pictures each judge), and the session logs show each judge opening only its own prompt and items.

| Species | Pair | Astra | Opus | Outcome |
|---|---|---|---|---|
| Teak | spoiled | before | before | goes back |
| Umbrella thorn acacia | spoiled | before | before | goes back |
| Small-leaved lime | spoiled | before | before | goes back |
| Pará rubber tree | spoiled | before | before | goes back |
| Crape myrtle | spoiled | before | before | goes back |
| Ghost gum | unchanged | equal | equal | stays |
| American witch hazel | unchanged | equal | equal | stays |
| Chinese windmill palm | unchanged | equal | equal | stays |
| Red frangipani | unchanged | after | equal | stays |
| Common hawthorn | unchanged | before | equal | stays |

Each judge named the thing that was spoiled as its reason, all ten times. Astra alone chose a side in two of the five unchanged pairs, by the chance shape of the specimens; so one judge alone would have sent an unchanged tree back, and the rule that both must object is needed.

It shows that the two notice a tree that was plainly spoiled. It does not show that they notice a slight loss, and the first test ([COMPARISON-TEST.md](COMPARISON-TEST.md)) says they do not recognise what the owner finds better. So the guard protects against getting worse and proves nothing about getting better.
