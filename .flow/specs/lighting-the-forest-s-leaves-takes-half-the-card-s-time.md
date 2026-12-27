---
id: lighting-the-forest-s-leaves-takes-half-the-card-s-time
title: "Lighting the forest's leaves takes half the card's time"
---

# Lighting the forest's leaves takes half the card's time

## Goal

A forest of 1,000 unique trees at 2560x1440 holds 60 pictures a second on an RTX 3080 while the camera turns, from above and from the ground. The pass that draws and lights leaves and wood is now nearly all that is missing.

## What is known, and how

Measured on 26 Dec 2026, alone on the card, median of 240 pictures, the prototype's wood, slow turn, at `a398b8a58` (`.flow/evidence/the-forest-does-no-work-twice-while-nothing-changed/RESULT.md`):

- Whole picture: 20.6 ms from above, 35.3 on the ground. The bar is 16.7.
- The lit pass: 13.8 ms and 13.2 million triangles from above, 27.2 ms and 39.8 million on the ground. All other passes together: 6.8 and 8.2 ms.
- So with nothing else changed the lit pass may take 9.9 ms from above and 8.5 on the ground.

Measured on 25 Dec, before #391 made leaves coarser, on the ground, by leaving parts out of 52.9 ms: geometry alone 28.0; without leaves 4.5; without wood 50.2; leaves in one flat colour 23.9. Bending near leaves in the wind was about 10 ms of the geometry. The 16 near trees held 23 of 36 million lit triangles on the ground.

Not known: the same split at today's detail; how often a pixel is shaded by a leaf that another leaf then covers; what in the leaf's pixel shader costs most.

## Acceptance Criteria

- **R1:** The split is measured again on today's master, above and ground: geometry against pixels, near trees against the rest, wind, the parts of the leaf's pixel shader (shadow maps, textures, light through the leaf), and how many times a pixel is shaded. The table comes first, with a proposal and an upper bound for each saving. The host chooses before anything is built.
- **R2:** Whole picture, slow turn, 2560x1440: at most 16.7 ms from above. On the ground as near to 16.7 ms as the chosen savings reach, with what still holds the rest named by measurement.
- **R3:** The picture does not get worse. Shading that is only done more cleverly gives the same picture within rounding. A saving that changes the picture is shown to the owner, today beside new, at 2, 5, 10, 25 and 50 m with the sun behind and ahead, and in motion.
- **R4:** Card memory for the same wood does not rise by more than 0.1 GB, or the host is asked first.
- **R5:** Studio, landscape page and Unreal draw as before; the landscape page passes its live check; both gate halves are green.

## Boundaries

- Our own renderer; `telperion/forest` is untouched.
- No stand-ins, no pictures of trees, no limit on trees.
- The leaf detail factor of #391 stays; the owner chose it.
- No species has a rule of its own.

## Decision Context

- 26 Dec 2026, host: the last speed work before `our-renderer-draws-unique-trees-inside-a-three-js-game`, whose start condition is 60 pictures a second from above.
- Candidates to weigh in R1, none tested: shade each visible pixel once instead of every leaf that covers it; work out the wind once for a leaf, not at each of its corners, or fade it where it cannot be seen; a step between 64 and 488 triangles for a conifer shoot (#372 has steps of 32 and 128).

- 26 Dec 2026, host, after R1: build A (a leaf's pose and looks worked out once a picture), B (depth first, then shade what is seen) and C (leave hidden leaves out of the second round). E, F and G change the picture and are not built.
- 26 Dec 2026, host, after measuring: C is left out and D is not built. C's test keeps 95 % of the leaf triangles on the ground and 99 % from above, because a leaf is hidden by many others together and a bound around it shows through the gaps (`RESULT.md`, "What A, B and C brought").
- 26 Dec 2026, host: shapes with very many triangles are placed and shaded at once if that saves 1.5 ms or more on the ground with the same picture. It saved 2.3 ms and is built.
- Outcome of R2, as built: from above the bar is met, 16.3 to 16.7 ms from 19.6, only just on a busy card. On the ground it is not: 27.0 to 28.7 ms from 35.5. What holds it is leaf geometry, first that of the 16 near trees; what to measure next is at the end of `RESULT.md`.

## Open Questions

None.
