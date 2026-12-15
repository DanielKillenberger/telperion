# Result: `multistem-and-caudex-trunk`

## Summary

Four continuous `/traits/form` rows (`stemFork`, `stemForkHeightM`, `trunkSwell`, `trunkSwellAt`, wires `471–474`) fork a tree into codominant stems at any height and swell a stem's clear bole by a C² bell. The first build's stem counter at the ground (`basalStems`, `basalSpreadRad`, `grow/basal.rs`) is removed, as the owner asked on 15 Dec 2026. All four rows are dormant at their defaults: every shipped preset grows the tree it grew, and no `.values` preset or arena pin changed. `capability::EXPRESSED` names `multistem-clump`, `codominant-stems` and `caudex-swell`.

## Tests (`cargo test --profile ci -p telperion-core --lib multistem_caudex_tests`, 12 passed)

| Test | What it shows |
|---|---|
| `every_shipped_preset_is_dormant_and_grows_the_tree_it_grew` | all 12 shipped presets hold the four defaults; the 11 pinned arenas digest as before |
| `fork_height_and_peak_are_dormant_while_their_rows_sleep` | `stemForkHeightM` and `trunkSwellAt` change nothing while `stemFork` and `trunkSwell` are zero (birch, spruce, date palm); a fork at 20 m, above the 14.8 m birch, leaves its arena digest as it was |
| `a_stronger_fork_grows_thicker_and_taller_stems` | at 1.5 m, `stemFork 0 → 0.35 → 0.70 → 1.00`: the three thickest stems' section rises by over 15% and their reach by over 0.08 of the tree's height at every step; a fork of `1e-6` moves the tree's wood by under 0.2%; ten steps of 0.002 each move the wood under 3% and the height under 1.5% |
| `the_fork_height_is_where_the_stems_leave` | at `stemFork 0.9`, the stems' seat follows `stemForkHeightM` at 0, 1.5 and 4 m (under 0.4 m, 1.1 to 1.9 m, 3.4 to 4.6 m), at least three stems stand over 0.7 of the tree's height, every stem of share over 0.3 is seated inside the band, carbon closed to 1e-11 |
| `stems_at_the_collar_stand_on_its_wood` | fork at the ground: at least three thick stems leave the collar under 0.3 m, the collar's girth only falls along its rings, the wood and wind are sound |
| `every_fork_builds_sound_wood_roots_and_wind` | strengths × heights on the birch, a spruce, a date palm and an oak, and swollen forks: `Tree::validate`, finite mesh, unit normals, roots and 90 steps of `WindSolver` |
| `a_cut_through_a_reiterated_stem_leaves_the_tree_growing` | `damage::sever` through a stem forked at the collar and at 1.5 m: the stem goes, the tree grows four more years alive with its carbon closed to 1e-11 |
| `a_sprout_on_a_stem_is_a_branch_above_the_fork` | on a topped forked tree a sprout on a stem's uncut wood takes its share from the fork's law at its height, and one replacing a cut axis keeps that axis's share (red before review round 1's S1: a sprout carried 0.83 where the law gives 0) |
| `the_bell_is_twice_continuously_differentiable`, `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown`, `a_walk_of_the_swelling_has_no_pop` | the swell as the first build proved it: C² bell, foot 2.4× and peak 2.7–3.0× at `trunkSwell = 2`, crown nodes bit for bit, a 40-step walk without a jump |
| `the_vocabulary_names_the_stems_and_the_swollen_bole` | the three names in `capability::EXPRESSED` |

`blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` covers the coupled rows in `mixed` and `centroid`.

## Measured (silver birch, age 40, seed 42; the grower's arena, radii from sections)

| `stemFork` | `stemForkHeightM` | Tree height | Collar radius | Three thickest stems: seat, radius, top |
|---|---|---|---|---|
| 0 | – | 14.8 m | 0.208 m | none |
| 0.9 | 0 | 12.2 m | 0.268 m | 0.08 m, 0.124 m, 10.4 m · 0.21 m, 0.114 m, 9.9 m · 0.09 m, 0.109 m, 10.0 m (a fourth: 0.18 m, 0.107 m, 9.7 m) |
| 0.9 | 1.5 | 11.5 m | 0.234 m | 1.56 m, 0.120 m, 10.8 m · 1.18 m, 0.107 m, 9.7 m · 1.80 m, 0.100 m, 9.7 m |
| 0.9 | 4.0 | 10.1 m | 0.185 m | 3.67 m, 0.074 m, 9.0 m · 3.94 m, 0.073 m, 9.2 m · 4.21 m, 0.063 m, 9.5 m |
| 0.35 | 1.5 | 14.6 m | 0.240 m | 1.63 m, 0.084 m, 8.4 m · 1.19 m, 0.082 m, 7.5 m · 1.94 m, 0.080 m, 6.3 m |
| 0.70 | 1.5 | 13.0 m | 0.237 m | 1.57 m, 0.109 m, 10.7 m · 1.18 m, 0.101 m, 9.6 m · 1.83 m, 0.091 m, 9.4 m |
| 1.00 | 1.5 | 10.6 m | 0.228 m | 1.54 m, 0.128 m, 10.6 m · 1.18 m, 0.105 m, 9.5 m · 1.76 m, 0.104 m, 9.7 m |

Along the strength walk at 1.5 m the thickest stem's radius goes 0.084 → 0.109 → 0.128 m and its top 8.4 → 10.7 → 10.6 m while the tree's own height falls 14.6 → 13.0 → 10.6 m: the stems take the leader's place by degree.

## Stills

Rendered from the reviewed production commit once its review ends in `SHIP`, and added here with their sheets in the evidence commit that follows it. The first build's sheets showed the removed stem counter and are deleted.

## Checks

Recorded in the PR body with their counts.
