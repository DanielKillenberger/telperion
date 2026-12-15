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

Production commit: `82b9ba01877de74555d2f35564e4c2af03de2b46` (code review and security review both `SHIP` on it, round 2). The headless renderer was built from that commit with a clean tree (binary written 2026-12-15 17:50:42 +01:00) and all 24 stills were rendered from it between 17:50:47 and 17:51:04 +01:00 into `/tmp/telperion-gallery/multistem-and-caudex-trunk/`, 1024², seed 42, RTX 3080, after the stale PNGs there were deleted. Only `.flow/` files changed after it. Every PNG was opened and looked at. The first build's sheets showed the removed stem counter and are deleted.

| Sheet | Tiles |
|---|---|
| [birch-fork-height-sheet.jpg](birch-fork-height-sheet.jpg) | the birch unforked and forked at 0, 1.5 and 4 m (`stemFork 0.9`): whole above, bare below |
| [birch-fork-closeups-sheet.jpg](birch-fork-closeups-sheet.jpg) | the unforked trunk; the collar of the fork at the ground, bare from azimuth 115 and 235 and clay from 235; the forks at 1.5 and 4 m, bare and clay |
| [birch-strength-morph-strip.jpg](birch-strength-morph-strip.jpg) | `stemFork 0 → 0.35 → 0.70 → 1.00` at 1.5 m, bare (half size; the full strip is the gallery's `birch-strength-morph-strip.png`) |
| [baobab-sheet.jpg](baobab-sheet.jpg) | the swollen oak: whole, bare, trunk close-up bare and clay |

Specimens are in-memory families; no preset file changed.

- **Birch**: `silver-birch` at its preset age (40), with only `stemFork` and `stemForkHeightM` set.
- **Baobab**: `oregon-white-oak`, age 80, `trunkSwell 2.2`, `trunkSwellAt 0.45`, with `crownClearFrac 0.65`, `crownClearStrength 8`, `apicalRelaxHeightM 5`, `apicalRelax 1.0`, `apicalControl 0.3`, `wanderRadPerM 0.05`, `wanderHi 0.3`, `insertionRad 1.25`, `lateralAngleTarget 0.2`, `lateralPitchHi 0.1`, `boughUpturn 0.15`, as in the first build but for the peak (0.48 then).

What the stills show, as seen:

- **Fork at the ground.** Four white stems leave one stool just above the roots and stand apart as a clump, each with its own crown; a fifth, thinner one stands among them. From azimuth 235 all can be counted; from 115 one stands behind another.
- **Fork at 1.5 m.** One bole to about a man's height, then five stems fanning up from it, the middle one the first stem. The bole below the fork carries no stem.
- **Fork at 4 m.** A single trunk with its ordinary low boughs, then a head of several thinner ascending stems from about 4 m; in the whole view it reads as a single-trunked tree with a broad, rounded, many-leadered crown.
- **Strength walk.** At 0 one leader and level boughs; at 0.35 three boughs lift and thicken; at 0.70 they stand as stems beside a leader still a little taller; at 1.00 the stems stand level with it and the crown is as broad as it is tall. Each step is a further degree of the one before.
- **Baobab.** The barrel on its broad foot, widest near the middle, easing into the neck, with its roots sized to it, as the first build's stills showed it.

Not clean, as seen:

- Where the stems leave the stool at the ground their surfaces pass through each other and through the collar; no union is built (a known limit). The stool reads as a knuckle of bark, not as one modelled surface.
- In the collar view from azimuth 115 a thin drooping branch hooks round the left stem in a tight curl.
- At the 1.5 m fork one of the five stems is drawn in the darker young bark while its neighbours are white.
- The clay views are taken in leaf (the renderer's clay view draws foliage), so at 1.5 and 4 m the leaves hide most of the fork; the bare views are the ones that show it. The clay view at the ground is clear.
- The baobab's neck shows the thin seam at the lowest scaffold ring that the first build's baseline also had.

## Checks

Recorded in the PR body with their counts.
