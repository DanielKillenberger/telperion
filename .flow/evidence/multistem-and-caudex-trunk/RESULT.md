# Result: `multistem-and-caudex-trunk`

## Summary

Four continuous `/traits/form` rows (`stemFork`, `stemForkHeightM`, `trunkSwell`, `trunkSwellAt`, wires `471–474`) fork a tree into codominant stems at any height and swell a stem's clear bole by a C² bell. The first build's stem counter at the ground (`basalStems`, `basalSpreadRad`, `grow/basal.rs`) is removed, as the owner asked on 15 Dec 2026. All four rows are dormant at their defaults: every shipped preset grows the tree it grew, and no `.values` preset or arena pin changed. `capability::EXPRESSED` names `multistem-clump`, `codominant-stems` and `caudex-swell`.

## Tests (`cargo test --profile ci -p telperion-core --lib multistem_caudex_tests`, 15 passed)

| Test | What it shows |
|---|---|
| `every_shipped_preset_is_dormant_and_grows_the_tree_it_grew` | all 12 shipped presets hold the four defaults; the 11 pinned arenas digest as before |
| `fork_height_and_peak_are_dormant_while_their_rows_sleep` | `stemForkHeightM` and `trunkSwellAt` change nothing while `stemFork` and `trunkSwell` are zero (birch, spruce, date palm); a fork at 20 m, above the 14.8 m birch, leaves its arena digest as it was |
| `a_stronger_fork_grows_thicker_and_taller_stems` | at 1.5 m, `stemFork 0 → 0.35 → 0.70 → 1.00` on one seed: the stems' section, their reach and the number standing with the leader never fall, and the section rises over 15% on each of the last two steps; a fork of `1e-6` moves the tree's wood by under 0.2%; ten steps of 0.002 each move the wood under 3%, the stems' section under 10% and the height under 1.5% |
| `the_fork_height_is_where_the_stems_leave` | at `stemFork 0.9`, the stems' seat follows `stemForkHeightM` at 0, 1.5 and 4 m (under 0.4 m, 1.1 to 1.9 m, 3.4 to 4.6 m), at least three stems stand over 0.7 of the tree's height, carbon closed to 1e-11 |
| `seeds_of_one_species_fork_at_their_own_heights` | seeds 42, 7, 13 and 99 at `stemFork 0.85`, 1.5 m: at least three different counts of standing stems, lowest seats over 0.3 m apart and all between 0.5 and 2.6 m, each seed's arena digest the same on a second growth; seed 7 with the height dragged in eight steps of 2 mm moves its wood under 5%, its stems' section under 3% and its height under 1.5% |
| `stems_at_the_collar_stand_on_its_wood` | fork at the ground: at least three thick stems leave the collar under 0.3 m, the collar's girth only falls along its rings, the wood and wind are sound |
| `a_branch_born_on_the_collar_stands_where_it_is_born` | `stemFork 0.3` and `0.6` at the ground, seeds 42, 7, 13 and 99: no shoot under 3 m hangs more than 0.15 m below the node it is joined to (red before review round 3's fix, where branches that drew no share hung 0.42 to 0.75 m from the collar's tip; 0.09 m at most after it, as on the unforked tree) |
| `a_fork_out_of_reach_leaves_the_skeleton_alone` | birch at age 12 with `stemFork 0.5` at 20 m against `stemFork 0`, four seeds: the same skeleton node for node, in parent, position and radius (red on round 3's first fix, which seated the trunk's own continuation: 4,278 nodes for 4,256) |
| `every_fork_builds_sound_wood_roots_and_wind` | strengths × heights on the birch, a spruce, a date palm and an oak, and swollen forks: `Tree::validate`, finite mesh, unit normals, roots and 90 steps of `WindSolver` |
| `a_cut_through_a_reiterated_stem_leaves_the_tree_growing` | `damage::sever` through a stem forked at the collar and at 1.5 m: the stem goes, the tree grows four more years alive with its carbon closed to 1e-11 |
| `a_sprout_on_a_stem_is_a_branch_above_the_fork` | on four topped forked trees a sprout on a stem's uncut wood has the share the law gives its key at its height, none above 1.5 m, and one replacing a cut axis keeps that axis's share (red without review round 1's S1 fix: a sprout carried 1 where the law gives 0) |
| `the_bell_is_twice_continuously_differentiable`, `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown`, `a_walk_of_the_swelling_has_no_pop` | the swell as the first build proved it: C² bell, foot 2.4× and peak 2.7–3.0× at `trunkSwell = 2`, crown nodes bit for bit, a 40-step walk without a jump |
| `the_vocabulary_names_the_stems_and_the_swollen_bole` | the three names in `capability::EXPRESSED` |

`blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` covers the coupled rows in `mixed` and `centroid`.

## Measured (silver birch, age 40; the grower's arena, radii from sections)

Stems standing over 0.7 of the tree's height, each as seat / radius / top in metres.

| Seed | `stemFork` | `stemForkHeightM` | Tree height | Collar radius | Standing | Stems |
|---|---|---|---|---|---|---|
| 42 | 0 | – | 14.8 m | 0.208 m | 0 | |
| 42 | 0.9 | 0 | 11.7 m | 0.265 m | 3 | 0.08/0.137/10.7 · 0.18/0.133/10.7 · 0.09/0.101/9.3 |
| 42 | 0.9 | 1.5 | 11.1 m | 0.235 m | 3 | 1.55/0.137/11.1 · 1.77/0.127/11.0 · 1.18/0.082/8.0 |
| 42 | 0.9 | 4.0 | 9.5 m | 0.180 m | 6 | 3.31/0.081/8.9 · 3.67/0.078/9.4 · 3.94/0.067/8.8 · 4.36/0.047/9.4 · 4.51/0.047/9.5 · 3.72/0.046/8.9 |
| 42 | 0.35 | 1.5 | 15.5 m | 0.233 m | 0 | |
| 42 | 0.70 | 1.5 | 12.6 m | 0.231 m | 2 | 1.86/0.128/11.8 · 1.59/0.113/10.7 |
| 42 | 1.00 | 1.5 | 10.0 m | 0.227 m | 4 | 1.52/0.115/10.0 · 1.17/0.113/9.7 · 1.72/0.110/9.9 · 1.94/0.071/9.1 |
| 7 | 0.9 | 1.5 | 11.2 m | 0.228 m | 6 | 1.16/0.102/11.0 · 1.59/0.100/10.9 · 1.24/0.090/10.9 · 1.78/0.081/10.8 · 1.45/0.080/11.1 · 1.33/0.073/8.9 |
| 13 | 0.9 | 1.5 | 10.8 m | 0.230 m | 5 | 1.16/0.116/10.7 · 1.15/0.105/10.5 · 1.55/0.101/10.8 · 1.40/0.078/7.9 · 1.74/0.073/10.7 |
| 99 | 0.9 | 1.5 | 9.1 m | 0.224 m | 8 | 1.27/0.092/8.8 · 1.39/0.091/8.9 · 1.50/0.088/9.0 · 1.65/0.086/8.9 · 1.80/0.075/9.1 · 1.98/0.067/8.8 · 2.28/0.055/9.1 · 2.13/0.052/9.0 |

Seed 42 draws high lots: at `stemFork 0.35` no bud of its zone passes, and the tree is a single stem 0.7 m taller for the buds the zone released; at 0.70 two pass, at 1.00 four.

## Stills

Rendered on the RTX 3080 from the reviewed production commit `06ae29450e081ef86537a2c2e6a148dba9edc8c0` (both reviewers `SHIP`, round 5), tree clean: `target/ci/examples/headless` built 15 Dec 2026 18:35:57 CET, 30 stills at 1024×1024 written 18:36:04 to 18:36:25 CET to `/tmp/telperion-gallery/multistem-and-caudex-trunk/` after its older PNGs were deleted. Silver birch age 40, baobab from the Oregon white oak at age 80 with `trunkSwell 2.2`, `trunkSwellAt 0.45`. Every PNG was opened; three are the same render under two names (`birch_h15_s42-*` is `birch_h15-*`, `birch_morph_000-bare` is `birch_base-bare`), checked byte for byte.

| Sheet | Stills |
|---|---|
| [birch-fork-height-sheet.jpg](birch-fork-height-sheet.jpg) | whole and bare: no fork, then `stemFork 0.9` at 0, 1.5 and 4 m (seed 42) |
| [birch-fork-closeups-sheet.jpg](birch-fork-closeups-sheet.jpg) | the unforked trunk; the collar at 0 m from two sides and in clay; the forks at 1.5 and 4 m, bare and clay |
| [birch-strength-morph-strip.jpg](birch-strength-morph-strip.jpg) | `stemFork` 0, 0.35, 0.70, 1.00 at 1.5 m, seed 42 |
| [birch-seed-diversity-strip.jpg](birch-seed-diversity-strip.jpg), [birch-seed-diversity-sheet.jpg](birch-seed-diversity-sheet.jpg) | seeds 42, 7 and 13 at the same `stemFork 0.9`, `stemForkHeightM 1.5`: whole bare trees, and their forks close up |
| [baobab-sheet.jpg](baobab-sheet.jpg) | the swollen bole whole, bare, and its trunk close up in bark and clay |

What they show:

- **Height.** At 0 m four white stems and a thinner fifth leave one stout stool at the ground; at 1.5 m three stems leave a clear bole; at 4 m a single trunk carries a rounded crown of six slender stems.
- **Seeds.** At one setting the three seeds are three trees: seed 42 forks into three wide-set stems near 1.5 m, seed 7 into six from 1.2 to 1.8 m fanned like a vase, seed 13 into five from 1.2 to 1.7 m held closer and taller.
- **Strength.** 0 and 0.35 are single-stemmed (seed 42 draws high lots, so nothing passes at 0.35, and that tree is a little taller); 0.70 has two stems beside the leader, 1.00 four. The trunk's first branches are the same in all four.
- **Baobab.** A bottle bole about three times the stem above it, seated on buttress roots, the oak's crown unchanged above.

Not clean, for the visual gate to weigh:

- The clay close-ups of the forks keep the leaves, which hide most of the wood at 1.5 and 4 m; the bare close-ups are the ones that show the junctions.
- At 0 m a thin dark shoot leaves the stool, arches up and hooks back down across the collar (`birch_h00-collar_bare_az235`).
- At 1.5 m (seed 42) and 4 m a dark branch from the fork hangs down close along the trunk beneath it.
- At 4 m the six stems leave within about a metre as a tight broom, thinner and more alike than the forks lower down.
- The baobab's bark shows a ring where the bole's shoulder meets the stem above it, and the bark's horizontal bands stretch across the swelling.

## Checks

Recorded in the PR body with their counts.
