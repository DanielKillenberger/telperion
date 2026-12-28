---
id: in-a-lean-year-a-plant-sheds-its-costliest-shoots-before-it
title: In a lean year a plant sheds its costliest shoots before it dies
---

## Goal

A bush that shades itself drops its worst shoots and lives on, as a real one does. Today one bad year kills the whole plant, and a visitor who changes the seed may get a bare bush.

## Background, proven by a run on 23 Dec 2026

- `engine.rs`, about line 574: if a year's sugar plus the reserve is less than the upkeep of the living tissue, the plant loses every leaf and stops for good.
- Mountain pine at seed +100, year 7: income 1.36, upkeep 1.52, 1,313 living pieces, dead. Its first seed: 1.57 against 1.42, lives. With eight seeds each, one mugo pine loses four, the other five or six, sage one, and lavender one.
- The code for a smaller shortage (`run_deficit_branch`) exists; this case goes round it.

## Acceptance Criteria

- **R1** In a year of shortage the plant sheds the shoots that cost more than they earn, the most shaded first, until income and reserve cover the upkeep. It dies only when nothing that earns its keep is left.
- **R2** The plants that die today at the seeds above stand in leaf at the requested age, with a crown that looks like the same species at its good seeds. Eight seeds each, stills.
- **R3** A plant that never has such a year is unchanged, byte for byte.
- **R4** A plant that really cannot live (deep shade, no light) still dies.
- **R5** A test with a red and a green run; time to grow measured on two presets.

## Boundaries

- No new parameter unless the existing deficit rule lacks one and the host agrees. No species branch.

## Decision Context

- 23 Dec 2026, host: before 1.0, because everyone may draw another seed of a library species.
- The builder says in a few lines how the shoots are chosen before building it, and waits for the host's answer.

## Open Questions

- Whether shed shoots leave dead wood on the plant for some years, as they do in the smaller shortage.

## Result (23 Dec 2026)

- **How shoots are chosen** (host agreed before the build): every shoot is weighed with all it carries, by earnings per upkeep. The worst goes first, the bearers' sums are corrected, and it ends as soon as income and reserve cover the upkeep. A tie falls to the shoot's own key. The main stem stays; where canes stand on the collar a whole cane may go, the tallest too, while another stands. If the losers do not suffice, the plant dies as before. Shed shoots drop at once and leave no dead wood. No parameter was added. The code is `grow/lean_year.rs`.
- **R1, R2** Eight seeds each of mountain pine (two species rows), sage and lavender: 17 of 32 plants were dead at the requested age, now none. Stills in `.flow/evidence/in-a-lean-year-a-plant-sheds-its-costliest-shoots-before-it/eight-seeds.jpg`.
- **The years after** settle without a margin: 15 of the 17 have one lean year, two have a second. Mountain pine at seed 505, income / upkeep by year: 6: 0.69 / 1.84, shed to 0.41 / 0.41; 7: 2.39 / 0.41; 8: 3.46 / 0.99; 12: 3.82 / 3.78; 16: 6.67 / 2.72. Sage and lavender grown on to age 20 have at most two lean years, none after year 10.
- **R3** The first seed of 202 library rows and all eleven presets keep their bytes, nodes and leaves.
- **R4** `a_plant_in_the_dark_still_dies`: with no income nothing is shed and the plant dies.
- **R5** `a_bush_outlives_its_lean_year` is red on the old rule (no leaf in year 7). Time to grow, median of three: Norway spruce 193 ms before, 194 after; Yoshino cherry 47 and 48; Laurelin 401 and 406.

## Result (27 Dec 2026): the leaves of the last stem too

- **What was missing.** The rule above sheds whole limbs. The last stem's own leaves could not fall by themselves, so where it still fell short all went at once and the plant died. And a dense clump, judged in its own shade, renewed none of its fallen shoots. Such a plant now drops whole leafy shoots, darkest first, until the rest pays and some leaf outlasts the year.
- **The main stem runs to its tip.** A bare stem whose tip drooped below its last bend was no longer the main stem, and its rosette fell though it earned well. Its own commit.
- **Counts** on random points of the tree space, 200 blends / 195 with 3 random rows / 180 with 10, before and after both: without leaves at 40 years 0 / 3 / 11 and 0 / 0 / 3; stunted at 40 years 2 / 12 / 27 and 1 / 9 / 24; stunted at 19 years 3 / 14 / 28 and 2 / 11 / 24. All 12 shipped presets keep their height and leaf area to the last bit at 19, 40 and 80 years.
- **Closed (host, 27 Dec 2026): a longer first stem for seedlings is not needed.** Of the first two groups together 13 of 395 points are stunted at 19 years (3.3 %) and 10 at 40 (2.5 %), under the 5 % set for it. The second group alone has 5.6 % at 19 years and 4.6 % at 40.
- **Left as they are (host, 27 Dec 2026).** 10-row points 1 and 187 cannot live: the one cannot build a single shoot, the other's single shoot does not pay for its stem. 10-row point 178 loses the bud of its unbranched stem about year 21; why was not traced. 10-row point 59 stands in leaf in the mean of its seeds, but where one shoot of 9.8 m2 is left it shades itself. Leaves go in whole shoots; splitting shoots is not worth it for these.
- Measurements and weaknesses: `.flow/evidence/a-lean-year-takes-the-worst-lit-leaf/RESULT.md`.
