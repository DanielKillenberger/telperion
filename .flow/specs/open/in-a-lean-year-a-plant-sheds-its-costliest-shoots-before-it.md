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
