---
id: exported-flower-stalks-stand-where-the-studio-draws-them
title: "Exported flower stalks stand where the Studio draws them"
---

## Goal

A tree taken out of Studio as a file has its flower stalks where Studio draws them. The spec "A young tree grows on after its first year" found that the test for this fails on 7 of 12 young cherries, and reported stalks off by up to centimetres. This spec finds out how far they are really off, and mends it.

## Acceptance Criteria

- **R1:** Every piece of stalk, axis and cup in the file stands within 5 µm of the one Studio's own vertex stage lays, on cherries of 6 years with seeds 1 to 12 and five sets of flower rows each: forked, hanging, in fruit, supernatural, and with axes of a metre. The test names every tree that misses.
- **R2:** A piece that hangs almost straight down keeps its lean in the file, tested by itself from 0 to 1 radian, up and down.
- **R3:** Every stalk's foot stands on its cluster's seat, on another stalk or on the axis. The test follows seeds 1 and 4; a cluster on the ground may miss by 3 mm (Boundaries).
- **R4:** The file of a cherry as shipped is unchanged, byte for byte.

## Boundaries

- How Studio itself lays stalks is not changed.
- Out of scope: a cluster that would cross the ground is turned onto it, its axis is not (`bloom/ground.rs`). Its lowest stalks then start up to 2 mm beside the axis, in Studio and in the file alike. Seen on 3 stalks of one cluster, in 36 trees with made-up flower rows. On cherries as shipped, seeds 1, 4 and 11, every seventh stalk was looked at and none stood loose.

## Decision Context

- **One real fault.** `up_to` (`capsules.rs`) turns a straight piece from upright onto its direction. It took any piece within 4.5e-5 radian (0.0026°) of straight down for exactly straight down, because `1 + y` has no digits left there. An axis of a metre ends up to 5.5 µm off its place. This is all that was wrong in the file: five of 60 trees, seeds 1, 3, 6, 9 and 11, with axes of a metre. Nobody can see it. The same function turns the collision capsules, which are mended with it.
- **The rest was the test.** It compared the file's pieces with Studio's in order and lost its place in two cases, after which every later pair was wrong: a flower whose stalk has no length yet (seed 3), and an axis on the ground whose last piece is 5 µm long in the file and under 1 µm in Studio (seeds 4, 9 and 10). The "centimetres" reported before were such false pairs. It now pairs these cases rightly, still leaves no piece of either side over, and judges 12 trees where it judged one.
- **On the ground** the file lifts an axis by its own thickness and Studio flattens it. That was decided with "Exported models have flower stalks" and stays.
- Red before the fix, in commit fa44dd4f5: `off Studio's: ["grounded 1: 0.0000053935921467768465 m", "grounded 3: 0.000005536769451981689 m", "grounded 6: 0.000005141612179549709 m", "grounded 9: 0.000005046173437306125 m", "grounded 11: 0.000005221686943013443 m"]`. After it: `test result: ok. 4 passed; 0 failed`.
- **The test is held to its word** (review, 27 Dec 2026). A piece on the ground may be missing only when it has no length sideways; a foot may stand 3 mm off only in a cluster whose stalks end within a petal's length of the ground; and every tree that misses is named, whatever is wrong with it. With pieces under 40 µm taken out of the file it names seven trees, with the old turn the five above.
- **R4** was run on Linux: `telperion-export yoshino-cherry` writes the same 47,581,664 bytes before and after both repairs.

## Open Questions

None.
