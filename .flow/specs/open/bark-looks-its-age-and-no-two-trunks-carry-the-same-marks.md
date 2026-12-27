---
id: bark-looks-its-age-and-no-two-trunks-carry-the-same-marks
title: Bark looks its age, and no two trunks carry the same marks
---

# Bark looks its age, and no two trunks carry the same marks

## Goal

Bark reads as the right species at the right age from 0.3 m, 2 m and 10 m, and two trees of one species standing side by side do not carry the same marks.

Owner, 26 Dec 2026, choosing between this and fallen leaves: "Both, bark faults first".

## What is known

Seen on 26 Dec 2026 in stills of our own trees on one trunk shape, light and camera, beside photographs of real trees:

- **F1:** Two weeping willows of different seeds carry the same marks at the same height.
- **F2:** A 12-year weeping willow, 4.4 cm in radius, already has old, deep bark with black patches. Young willow bark is smooth.
- **F3:** The furrows of the grown weeping willow are too black and too even. From 10 m the trunk reads as black stripes. Real ones have deep, blocky ridges, so the structure is near and the tone is wrong.
- **F4:** The Scots pine is too smooth low on the trunk. Real ones have thick plates with dark furrows there, and turn orange higher up. The orange we have.
- Our Oregon white oak looks good and is the measure for the others.

Unknown, to be found out before a fix is chosen: whether F1 holds for every species and in every place we draw bark (Studio, our forest, the three.js package, Unreal), and whether F2 and F3 come from the species' rows, from the rule by which bark matures, or from how the shade of a furrow is computed. `matureFurrowStrength` and the height-graded maturation in `material/params.rs` are the first places to look.

## Acceptance Criteria

- **R1:** Each fault is reproduced first, with its cause named from a run, for the two species above and for a wider look at the bark of all shipped presets and at least 20 library species at 12 years and at full age. The other species that show a fault are listed.
- **R2 (F1):** The marks of a trunk follow its seed. Twenty trees of one species side by side do not repeat each other: at most a few of their 190 pairs show one similar patch at the same height (willow 3, pine 9, oak 2 measured, all 190 before). The same seed gives the same trunk. No map is made or stored per tree.
- **R3 (F2):** Bark matures with the wood that carries it. A species' young stem has its young bark, and it changes by degree along one trunk and over the years, without a jump. Checked at 5, 12, 25 and 50 years for at least four species whose bark changes much with age.
- **R4 (F3):** Furrows are dark because little light reaches them, not because black is painted into them. From 10 m the willow no longer reads as stripes.
- **R5 (F4):** Scots pine has thick plates low on the trunk that go over into thin orange bark higher up, as one continuous change.
- **R6:** The oak and every species not listed in R1 look the same as before, apart from where their marks sit. Shown by pictures. Except wood thinner than about two of its own ridges, whose furrows open with its thickness (R3): it gets smoother in every furrowed species, because a species' young stem has not split yet.
- **R7:** Studio, our forest, the three.js package and Unreal agree, or the ones that do not are named with the reason.
- **R8:** Time and card memory of the 1,000-tree forest do not grow, measured before and after.
- **R9:** The owner sees pictures before the merge: each fault before, after and in a photograph, large, one at a time.

## Boundaries

- No new way of making bark. Splits driven by girth are a later test of their own.
- No scanned bark and no species branch.
- Seam or scale faults of other species found on the way are listed, not fixed here.

## Decision Context

- 26 Dec 2026, host: F1 comes first among the four, since every tree being its own is what we promise and it touches every species.
- 26 Dec 2026, host: the seed turns and shifts the bark and a small warp bends it, at most 0.2 ms on the 1,000-tree lit pass, and marks do not wander as the tree grows. F2 is a rule of thickness by degree, with R6's exception for thin wood, plus rows for the willow. Rows change in presets only; library species at fault are listed.
- 26 Dec 2026, host: two pull requests, F1 alone and then F2 to F4. The spec stays open after the first.
- 27 Dec 2026, owner: yes to F1's look, the few similar patches included. A stronger warp visibly bends the furrows, so it stays at 0.02 of a tile. R2 is worded to that.
- 27 Dec 2026, host: `plateElongation` sets how high the bark map lies on the wood, so one row shapes the plates in every drawing. 3.44 is what every bark drew before and is the new default; presets take it unless photographs of their bark say otherwise (pine 1.2). A tree saved before this carries a value that did nothing on bark that does not peel, so opening it must give it 3.44.
- 27 Dec 2026, host: the row is renamed, since it now works for every bark: under the old name nobody could tell an old tree from a new choice. It is `plateStretch`, how much longer than wide, so 3.44 draws plates 4.44 times as long as wide. Opening a tree that states `plateElongation` carries the value over where its bark peels and gives 3.44 where it does not. A Studio link with the old name opens by the same rule, and a tree whose bark does not peel keeps its species' plates. Everywhere else the old name is refused, with what to state instead.
- 27 Dec 2026, host: a plate has one length and its tone in Studio and three.js follows it, so the oak's and the spruce's patches of tone get as long as their plates; the owner sees that before and after. A strip that curls on bark that sheds nothing runs across the wood and is another thing: it keeps its own length, by degree. Birch and cherry come out bit for bit as before.
- 27 Dec 2026, owner: yes to the bark of willow, pine and larch, to the tone of oak and spruce, and saved redwoods and larches may change (R9).
- Rows of a species' bark are fitted by eye against photographs, as the tuning harness's runbook allows for surface rows.

## Open Questions

- A find claimed in the explorer before `plateStretch` is live keeps a mark made with the old row's name, so the same tree could be claimed a second time. The public library held no claimed find on 27 Dec 2026, the day the explorer went live, so no migration is built (review finding S14, declined). Ask the library again just before this merges (`/api/trees?tag=found-in-explorer`): a find that stands there by then has its mark worked out anew.
- Our forest draws neither the patches of tone from plate to plate nor the curling strips that Studio and three.js draw (R7). To draw them there takes the bark's plate rows (cell width, dome, rim, identity, furrow width) in the forest's material record, 32 bytes a material more, and one read of the plate network per lit bark pixel, whose time on the 1,000-tree forest is unmeasured. Not built here.
