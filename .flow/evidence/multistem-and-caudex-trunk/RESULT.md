# Result: `multistem-and-caudex-trunk`

## Summary

Five continuous `/traits/form` rows (`stemFork`, `stemForkHeightM`, `stemForkSpreadM`, `trunkSwell`, `trunkSwellAt`, wires `471–475`) fork a tree into codominant stems at any height and swell a stem's clear bole by a C² bell. The fork is a normal bell along the trunk: `stemForkHeightM` is its centre and `stemForkSpreadM` (0.3 to 12 m, default 2) its standard deviation, the species' own (owner, 15 Dec 2026, 18:56 CET), replacing the compact `(1 - u²)²` band whose stems left as a tight broom at 4 m. Each tree draws its own centre (up to 0.6 of the spread either way, never under the ground) and width (0.75 to 1.25 of the spread) from its seed. All five rows are dormant at their defaults: every shipped preset grows the tree it grew, and no `.values` preset or arena pin changed. `capability::EXPRESSED` names `multistem-clump`, `codominant-stems` and `caudex-swell`.

Two rules the brief did not state were needed and are the host's to judge (`[inferred]` in the spec):

- **A bud's lot is harder under a wide bell**, by `0.5 m / spread` (never easier than at 0.5 m). The bell as briefed, with the release normalised by the normal CDF, still let every lateral in a 3.5 m bell draw a share: 15 to 23 standing stems at 4 m. With the lot thinned, 2 to 7.
- **The ground folds the bell onto the collar.** A collar-flush bud is spared the thinning by the bell's share under the ground, or a wide fork at the ground lost its basal stems altogether.

## Tests (`cargo test --profile ci -p telperion-core --lib multistem_caudex_tests`, 19 passed)

| Test | What it shows |
|---|---|
| `every_shipped_preset_is_dormant_and_grows_the_tree_it_grew` | all 12 shipped presets hold the five defaults; the 11 pinned arenas digest as before |
| `fork_height_and_peak_are_dormant_while_their_rows_sleep` | `stemForkHeightM`, `stemForkSpreadM` and `trunkSwellAt` change nothing while `stemFork` and `trunkSwell` are zero (birch, spruce, date palm); a fork out of the tree's reach leaves its arena digest as it was |
| `a_fork_out_of_reach_leaves_the_skeleton_alone` | birch at age 12 with `stemFork 0.5` at 20 m against `stemFork 0`, four seeds: the same skeleton node for node (the bell ends at exactly zero six spreads out) |
| `a_stronger_fork_grows_thicker_and_taller_stems` | `stemFork 0 → 0.35 → 0.70 → 1.00` on one seed: section, reach and standing count never fall; small steps move the tree by small amounts |
| `the_fork_height_is_where_the_stems_leave` | at `stemFork 0.9` with a narrow bell, the seats follow `stemForkHeightM` at 0, 1.5 and 4 m |
| `seeds_of_one_species_fork_at_their_own_heights` | seeds 42, 7, 13 and 99 at the default spread: at least two different counts of standing stems, mean seats over 0.3 m apart, each seed's digest the same on a second growth, a 2 mm drag of the height without a pop |
| `a_wider_spread_staggers_the_fork_up_the_trunk` | at 4 m, spread 0.7 against 3.5 across the seeds: the wide bell's seats span more of the trunk and the standing count does not run away |
| `a_wide_fork_at_the_ground_stands_low_and_staggered` | spread 3.5 at the ground: stems both at the base and up the low trunk |
| `a_walk_of_the_spread_has_no_pop` | one seed, spread walked 0.5 → 4.0, then 2 mm steps: wood under 5% and height under 3% a step |
| `stems_at_the_collar_stand_on_its_wood`, `a_branch_born_on_the_collar_stands_where_it_is_born` | a narrow fork at the ground: thick stems leave the collar under 0.3 m; no shoot hangs more than 0.15 m below its join |
| `a_stem_seated_past_the_collar_stands_as_any_branch_does` | review round 6's S7, declined with this measurement: a seat past the collar's interior hangs under 0.15 m, as on the unforked tree (0.12 m at most measured) |
| `every_fork_builds_sound_wood_roots_and_wind`, `a_cut_through_a_reiterated_stem_leaves_the_tree_growing`, `a_sprout_on_a_stem_is_a_branch_above_the_fork` | `Tree::validate`, mesh, roots, 90 wind steps; `damage::sever` through a stem; a sprout's share by the law at its height |
| `the_bell_is_twice_continuously_differentiable`, `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown`, `a_walk_of_the_swelling_has_no_pop` | the swell, unchanged |
| `the_vocabulary_names_the_stems_and_the_swollen_bole` | the three names in `capability::EXPRESSED` |

`blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` covers the coupled rows, the spread among them, in `mixed` and `centroid`.

## Measured (silver birch, age 40, `stemFork 0.9`; the grower's arena)

Stems standing over 0.7 of the tree's height; seats in metres. The unforked birch is 14.8 m.

| `stemForkHeightM` | `stemForkSpreadM` | Seed | Tree height | Standing | Seats |
|---|---|---|---|---|---|
| 4.0 | 0.8 | 42 | 10.0 m | 4 | 3.33 to 4.69 |
| 4.0 | 0.8 | 7 | 11.8 m | 5 | 3.41 to 4.70 |
| 4.0 | 0.8 | 13 | 11.2 m | 3 | 3.47 to 4.40 |
| 4.0 | 0.8 | 99 | 10.8 m | 6 | 3.29 to 5.11 |
| 4.0 | 3.5 | 42 | 11.8 m | 2 | 3.25, 4.99 |
| 4.0 | 3.5 | 7 | 14.4 m | 4 | 4.88 to 8.76 |
| 4.0 | 3.5 | 13 | 10.6 m | 7 | 1.15 to 7.74 |
| 4.0 | 3.5 | 99 | 12.9 m | 3 | 5.27 to 9.37 |
| 1.5 | 2.0 (default) | 42 | – | 3 | 1.16, 2.37, 3.71 |
| 1.5 | 2.0 | 7 | – | 6 | 1.15 to 3.33 |
| 1.5 | 2.0 | 13 | – | 4 | 1.15 to 3.60 |
| 1.5 | 2.0 | 99 | – | 4 | 1.39 to 4.12 |
| 0 | 0.7 | 42, 7, 13, 99 | 12.3 to 14.3 m | 2 to 3 | all 0.08 to 0.29 |
| 0 | 3.5 | 42 | 11.1 m | 3 | 1.16, 2.46, 3.85 |
| 0 | 3.5 | 7 | 13.4 m | 3 | 0.87, 0.91, 3.60 |
| 0 | 3.5 | 13 | 11.5 m | 5 | 1.14 to 4.76 |
| 0 | 3.5 | 99 | 14.3 m | 2 | 0.48, 4.39 |

At 4 m the seats span 0.9 to 1.8 m under a 0.8 m bell and 1.7 to 6.6 m under a 3.5 m one. Heights at 1.5 m were not recorded.

## Stills

Rendered on the RTX 3080 from the reviewed production commit `7f90dd759d71552fff8ec96384a64a9addf469d8` (both reviewers `SHIP`, round 7), tree clean: `target/ci/examples/headless` built 15 Dec 2026 19:29:34 CET, 40 stills at 1024×1024 written 19:29:35 to 19:30:15 CET to `/tmp/telperion-gallery/multistem-and-caudex-trunk/` after its 32 older PNGs were deleted. Silver birch age 40, `stemFork 0.9` unless named; baobab from the Oregon white oak at age 80 with `trunkSwell 2.2`, `trunkSwellAt 0.45`. Every PNG was opened; three are the same render under two names (`birch_h15_s42-*` is `birch_h15-*`, `birch_morph_000-bare` is `birch_base-bare`), checked byte for byte. The clay close-ups of the forks are leafless (`/canopy/size 0`), so the unions are not hidden.

| Sheet | Stills |
|---|---|
| [birch-h40-wide-seeds-strip.jpg](birch-h40-wide-seeds-strip.jpg) | 4 m, spread 3.5 m, seeds 42, 7, 13, bare |
| [birch-h40-tight-vs-wide-sheet.jpg](birch-h40-tight-vs-wide-sheet.jpg) | 4 m, the same three seeds: spread 0.8 m above, 3.5 m below |
| [birch-h40-wide-whole-sheet.jpg](birch-h40-wide-whole-sheet.jpg) | the three wide trees in leaf |
| [birch-ground-narrow-vs-wide-strip.jpg](birch-ground-narrow-vs-wide-strip.jpg) | fork at the ground, spread 0.7 m against 3.5 m, seed 42 |
| [birch-fork-height-sheet.jpg](birch-fork-height-sheet.jpg) | whole and bare: no fork, then 0 m (spread 0.7), 1.5 m and 4 m (default spread 2), seed 42 |
| [birch-fork-closeups-sheet.jpg](birch-fork-closeups-sheet.jpg) | the unforked trunk; the collar at 0 m from two sides and in clay; the forks at 1.5 and 4 m, bare and leafless clay |
| [birch-strength-morph-strip.jpg](birch-strength-morph-strip.jpg) | `stemFork` 0, 0.35, 0.70, 1.00 at 1.5 m, default spread, seed 42 |
| [birch-seed-diversity-strip.jpg](birch-seed-diversity-strip.jpg), [birch-seed-diversity-sheet.jpg](birch-seed-diversity-sheet.jpg) | seeds 42, 7 and 13 at 1.5 m, default spread: bare trees and their forks close up |
| [baobab-sheet.jpg](baobab-sheet.jpg) | the swollen bole whole, bare, and its trunk close up in bark and clay |

What they show:

- **Spread at 4 m.** Under 0.8 m the stems leave together between 3.3 and 4.7 m: a fan on seeds 7 and 13, a compact head on seed 42. Under 3.5 m they leave one after another up the trunk: seed 42 two leaders on a taller tree, seed 7 a tall narrow tree with stems from 5 to 9 m, seed 13 seven stems from 1 to 8 m. The broom is gone at the wide setting and still there at the tight one, as asked.
- **Spread at the ground.** 0.7 m is a clump: four white stems from one stool. 3.5 m is a short bole with stems leaving from 1 to 4 m.
- **Height, default spread.** At 1.5 m a clear bole and three stems leaving between 1.2 and 3.7 m; at 4 m a single bole with staggered leaders high in the crown.
- **Seeds.** At one setting three trees: seed 42 three stems, seed 7 six fanned like a vase, seed 13 four held closer.
- **Strength.** 0 is single-stemmed; 0.35 has one thin second stem; 0.70 two leaders; 1.00 three to four and a low limb.
- **Baobab.** A bottle bole about three times the stem above it, seated on buttress roots, the oak's crown unchanged.

Not clean, for the visual gate to weigh:

- At thumbnail size tight and wide at 4 m differ less than the seats say: seed 42 reads as one trunk with a forked top in both.
- A low stem leans out almost flat as a heavy white limb at about 1 m (`birch_h15-bare`, `birch_morph_100-bare`, `birch_h00-bare`).
- A thin dark shoot runs down along the trunk under the fork at 1.5 m (seed 42, bare and clay); on seed 13 a branch at 1 m leaves the trunk with a hooked foot.
- In clay at 4 m one union carries a stub-like bulge and the trunk below a scar-like mark; in clay at 0 m one stem of the stool ends in a stub.
- At 0 m (spread 0.7) a dark shoot arches across the collar (`birch_h00-collar_bare_az235`).
- The baobab's bark shows a ring where the bole's shoulder meets the stem above it, and the bark's bands stretch across the swelling.
- The default spread of 2 m makes a fork with no spread set a staggered one; the earlier stills' three-stem fork at 1.5 m is now spread 0.45 or so.

## Checks

Recorded in the PR body with their counts.
