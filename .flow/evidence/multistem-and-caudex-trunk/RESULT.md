# Result: `multistem-and-caudex-trunk`

## Summary

Four continuous `/traits/form` rows (`basalStems`, `basalSpreadRad`, `trunkSwell`, `trunkSwellAt`, wires `466–469`) grow a clump of stems on one root collar and swell a stem's clear bole by a C² bell. All are dormant at their defaults: every shipped preset grows the tree it grew, and no `.values` preset or pin file changed. `capability::EXPRESSED` names `multistem-clump` and `caudex-swell`.

## Tests (`cargo test --profile ci -p telperion-core --lib multistem_caudex`, 12 passed)

| Test | What it shows |
|---|---|
| `every_shipped_preset_is_dormant_and_grows_the_tree_it_grew` | all shipped presets hold the four defaults; the 11 pinned arenas digest as before |
| `spread_and_peak_are_dormant_on_one_unswollen_stem` | `basalSpreadRad` and `trunkSwellAt` change nothing on one unswollen stem |
| `five_stems_share_one_collar_and_compete_for_its_light` | `basalStems = 5`: five stems on node 0, one light field, each stem smaller than the lone stem |
| `every_stem_count_builds_sound_wood_roots_and_wind` | stems `1.0001..12` × spread `0 / 0.28 / 1.0`, date palms, swollen clumps: `Tree::validate`, finite mesh, roots and `WindSolver` |
| `the_bell_is_twice_continuously_differentiable` | value, slope and curvature continuous over `[-0.05, 1.05]` for three peaks |
| `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown` | `trunkSwell = 2 @ 0.45`: peak 2.7–3.0× (2.9–3.0× on a one-year seedling), one rise and one fall, crown nodes bit for bit, bark angle coords equal, drawn girth above the bole within 0.1% of the unswollen tree, every scaffold on a swelling of exactly one (birch, and a decurrent oak with at least one scaffold) |
| `a_stem_is_born_from_nothing`, `a_walk_from_one_stem_to_three_has_no_pop` | 200-step walk `1 -> 3`: wood and height move under a twelfth per step, a new stem starts under 1% of the wood |
| `a_stem_just_begun_is_drawn_inside_its_collar` | at `1 + 1e-4` and `2 + 1e-4` stems, on a seedling and a tree, swollen by 2 and not, and on a 2 mm seedling swollen by 3 (red before a growing stem swelled by its share), the new run is no wider than the root's ring and under 1 cm tall |
| `a_stem_cut_at_its_collar_leaves_the_clump_standing` | cutting one of three stems at its collar returns an outcome, two collars remain, growth goes on with carbon closed; red before the fix (`index out of bounds` in `damage.rs`) |
| `a_walk_of_the_swelling_has_no_pop` | the first swelling only adds rings on the drawn line (lone stem and a spread clump); then a 40-step walk `0 -> 2` keeps nodes and indices, vertex motion bounded by the step |
| `the_vocabulary_names_the_clump_and_the_swollen_bole` | both names in `capability::EXPRESSED` |

`blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` covers the coupled rows in `mixed` and `centroid`, and that a lone awake end at a row's bound validates.

## Stills

Being re-rendered. The visual QA gate vetoed the first stills (an onion on a pinched ankle, a crease at the neck, the birch collar hidden), and the swell's profile, the roots and the surface changed in answer. The two sheets in this folder predate that change and show the vetoed trunk; they are replaced, with measurements, from the final production commit.

## Checks

Recorded in the PR body with their counts.
