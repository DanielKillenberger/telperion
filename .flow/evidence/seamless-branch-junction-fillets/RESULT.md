# Structural branch junctions, 17 Dec 2026

Base 87cd93c21, periodic Hermite implementation following 5958369eb. No growth, seed, preset, parameter, bark material or wind changes. Tests kept their existing thresholds.

## Pictures

Each pair shows base then branch. [Clay](clay.jpg) and [bare](bare.jpg) compare opposite sides of the largest primary bough. [Whole](whole.jpg) pairs a foliated view and a distant bare view. The rows follow the table. Raw 1024² PNGs are local under raw/{before,after} with absolute paths in raw/PNG-PATHS.txt. The junctions test in umbellate_crown_release_gallery captures each set with JUNCTION_DIR and the ci profile. The base capture uses the camera fixture before adding branch-only support counters.

| Specimen | Collars / runs | Base → branch mesh build ms |
|---|---:|---:|
| European beech 13 | 112 / 56,497 | 439.6 → 491.5 |
| Same with musclewood | 112 / 56,497 | 448.7 → 514.5 |
| Oregon white oak | 32 / 8,266 | 47.4 → 57.2 |
| Mediterranean olive 13 | 69 / 27,100 | 1,394.6 → 1,407.1 |
| Madagascar baobab 07 | 69 / 15,689 | 1,854.1 → 1,941.3 |
| African baobab 01 | 63 / 10,357 | 451.8 → 489.6 |
| Telperion | 1,430 / 70,230 | 938.0 → 1,759.8 |
| Laurelin | 686 / 82,399 | 1,048.7 → 1,549.5 |

Three interleaved mesh::drawn builds per specimen and revision under shared load, median milliseconds. The gallery families use identical parameters for both binaries. Each selected bough supports all 32 meridians with positive weight. Each collar takes 2,080 bytes plus directory overhead and 48 bytes of Hero padding. Olive and both baobabs use the existing test families.

The hard dark crescent below the bough disappears in the clay beech, oak and baobab pairs. The fluted beech and legends carry broad relief through the junction. Olive has foreground occlusion. The circular cuts near the top of beech are foreground near-plane intersections in both captures. The collars preserve independent bark UVs, so fine bark markings can still meet abruptly. Horizontal bands crossing the legends away from the bough persist. The distant Madagascar pair does not establish removal of those bands. The child weld cannot change screen-space normal derivatives on remote parent triangles. No masking was applied to socket_contact or real crotch shade.

## Device measurements

RTX 3080 Vulkan 620.85.02, organic_cambial_fluting_gallery vascular_timing at 1024², seed 13 musclewood. Five warmed samples per revision, ABBA ABBA AB, 120 measured frames each, milliseconds. Forest timing uses eight trees. Streaming proof uses 256.

| GPU p50 | Base | Branch | Median change |
|---|---|---|---|
| Hero total | 8.3871, 8.4470, 8.2284, 7.6741, 7.6723 | 7.6608, 7.6593, 7.7002, 7.7007, 7.7018 | 8.2284 → 7.7002 (-6.42%) |
| Forest vegetation | 15.0917, 15.1050, 15.0886, 14.7036, 14.9473 | 14.8449, 14.8275, 14.8931, 14.9156, 14.9371 | 15.0886 → 14.8931 (-1.30%) |

## Checks

The structural exit repro failed at normal dot 0 on base. The 25°, 45°, 90° and 120° fixtures check the wall and normal on supported meridians and midpoints and orientation along the return. A separate oversized cap tests containment. The periodic handoff test checks shared angular derivatives at every meridian including wraparound, verifies monotonicity between anchors and rejects a malformed tangent. The tests bound analytic wood on these fixtures. They cannot guarantee every independent tessellation or post-displacement pixel coincides.

70 focused core tests, 21 renderer tests including streaming and both wires, nine Hero comparisons, eight submission tests, generation_limit_guard, compile_size and 12/12 dormant fluting passed. Build and artifact budgets passed at 1,298,513 / 1,338,000 Wasm bytes. Typecheck and 651 tests in 58 files passed.

Seven RTX assertions failed on both the independent unmodified base checkout and branch. The log landed at 351 then 350 right pixels. Oak grazing bark p95 changed from 12.5 to 12.75, mean 2.9454 to 2.9711. The remaining failures were unchanged at 62,438 close placements, 15 Mid draws, 0.82 lower transmission, 1.435 prefix coverage and 0.0512 vs 0.0395 thinning coverage.

## Live proof

The cockpit browser did not expose a hardware adapter. The headless Vulkan harness identified NVIDIA Ampere and passed Studio with 12 presets, age changes, three views and two 601-frame orbits. The optional clockless orbit skipped on the software-only fallback. Forest reached 256 mature trees in 31.33 s, with 50 growing uploads, 11 motion uploads, 787.53 MB settled, a nonblank image and zero errors. Motion p50/p95/max was 16.7/16.8/133.4 ms. The test reported 116 skipped frames out of 1,832. The live test and update_tree_streaming regression cover changing resident pages as well as stills.

## Review

Three Main Claude Fable 5.2 lenses returned SHIP on d3440f376. Round two returned SHIP on 5958369eb. The updated CPU comparison addresses S6. The follow-up counts all collar rows in the named device-limit check, uses zero as the no-sites header word, and documents the mask and handoff. The Forest pair uses ordinary add_tree with both packs available. Both keep collar marks to prevent a distance-dependent change of shape. Full parent scans during preparation can be costly on very long runs. In particular the nearest centreline assumption has no dedicated test for a parent doubling back against the socket.
