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
- **R2 (F1):** The marks of a trunk follow its seed. Twenty trees of one species side by side show no repeated mark at the same height. The same seed gives the same trunk. No map is made or stored per tree.
- **R3 (F2):** Bark matures with the wood that carries it. A species' young stem has its young bark, and it changes by degree along one trunk and over the years, without a jump. Checked at 5, 12, 25 and 50 years for at least four species whose bark changes much with age.
- **R4 (F3):** Furrows are dark because little light reaches them, not because black is painted into them. From 10 m the willow no longer reads as stripes.
- **R5 (F4):** Scots pine has thick plates low on the trunk that go over into thin orange bark higher up, as one continuous change.
- **R6:** The oak and every species not listed in R1 look the same as before, apart from where their marks sit. Shown by pictures.
- **R7:** Studio, our forest, the three.js package and Unreal agree, or the ones that do not are named with the reason.
- **R8:** Time and card memory of the 1,000-tree forest do not grow, measured before and after.
- **R9:** The owner sees pictures before the merge: each fault before, after and in a photograph, large, one at a time.

## Boundaries

- No new way of making bark. Splits driven by girth are a later test of their own.
- No scanned bark and no species branch.
- Seam or scale faults of other species found on the way are listed, not fixed here.

## Decision Context

- 26 Dec 2026, host: F1 comes first among the four, since every tree being its own is what we promise and it touches every species.
- Rows of a species' bark are fitted by eye against photographs, as the tuning harness's runbook allows for surface rows.

## Open Questions

None.
