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
| `the_bell_is_twice_continuously_differentiable` | value, slope and curvature continuous over `[-0.05, 1.05]` for three peaks; `0.7` of the peak at and below the collar, 1 at the peak, 0 from the crown's base |
| `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown` | `trunkSwell = 2 @ 0.45`: foot and root 2.4×, peak 2.7–3.0× (2.9–3.0× on a one-year seedling), one rise and one fall, crown nodes bit for bit, trunk rings and bark coords kept, drawn girth above the bole within 0.1% of the unswollen tree, every scaffold on a swelling of exactly one (birch, and a decurrent oak); the widest root as much wider as the root; the roots' budget on grown wood (shoot volume within 0.5%), on a tree at scale 2 (every swollen ring's grown radii exactly twice) and on an establishing date palm (stem wood within 1e-4) |
| `a_stem_is_born_from_nothing`, `a_walk_from_one_stem_to_three_has_no_pop` | 200-step walk `1 -> 3`: wood and height move under a twelfth per step, a new stem starts under 1% of the wood |
| `a_stem_just_begun_is_drawn_inside_its_collar` | at `1 + 1e-4` and `2 + 1e-4` stems, on a seedling and a tree, swollen by 2 and not, and on a 2 mm seedling swollen by 3 (red before a growing stem swelled by its share), the new run is no wider than the root's ring and under 1 cm tall |
| `a_stem_cut_at_its_collar_leaves_the_clump_standing` | cutting one of three stems at its collar returns an outcome, two collars remain, growth goes on with carbon closed; red before the fix (`index out of bounds` in `damage.rs`) |
| `a_walk_of_the_swelling_has_no_pop` | the first swelling only adds rings on the drawn line (lone stem and a spread clump); then a 40-step walk `0 -> 2` keeps nodes and indices, vertex motion bounded by the step |
| `the_vocabulary_names_the_clump_and_the_swollen_bole` | both names in `capability::EXPRESSED` |

`blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` covers the coupled rows in `mixed` and `centroid`, and that a lone awake end at a row's bound validates.

## Stills

Production commit: `3996683922acd9d703bbe51a874db32d3d16f2b7` (code review round 8 and security review both `SHIP` on it). The headless renderer was built from that commit with a clean tree (binary written 2026-12-15 13:59:58 +01:00) and all 24 stills were rendered from it between 14:00:04 and 14:00:24 +01:00 into `/tmp/telperion-gallery/multistem-and-caudex-trunk/`, 1024², seed 42. Only `.flow/` files changed after it. Every PNG was opened and looked at.

| Sheet | Tiles |
|---|---|
| [baobab-sheet.jpg](baobab-sheet.jpg) | swollen tree and its unswollen baseline: whole, bare, trunk close-up in leaf, bare and clay (the swollen one from azimuth 115 and 235) |
| [baobab-neck-sheet.jpg](baobab-neck-sheet.jpg) | the neck enlarged three times, swollen beside unswollen, bark and contrast-stretched clay |
| [birch-clump-sheet.jpg](birch-clump-sheet.jpg) | five-stem clump: whole, bare, trunk close-ups, the low collar views (bare from azimuth 115 and 235, clay from 115, 235 and 355), and the one-stem baseline |

Specimens are in-memory families; no preset file changed.

- **Baobab**: `oregon-white-oak`, age 80, `trunkSwell 2.2`, `trunkSwellAt 0.48`, with `crownClearFrac 0.65`, `crownClearStrength 8`, `apicalRelaxHeightM 5`, `apicalRelax 1.0`, `apicalControl 0.3`, `wanderRadPerM 0.05`, `wanderHi 0.3`, `insertionRad 1.25`, `lateralAngleTarget 0.2`, `lateralPitchHi 0.1`, `boughUpturn 0.15`. The baseline is the same family without the swell. By the law the foot is `1 + 2.2 · 0.7 = 2.54` times the grown girth and the peak `3.2` times (arithmetic, not measured on the still).
- **Birch clump**: `silver-birch` at its preset age, `basalStems 5`, `basalSpreadRad 0.34`, `crownClearFrac 0.3`, `crownClearStrength 6`. The baseline has the same clearing and one stem.

What the stills show, as seen:

- The barrel stands on a broad foot with roots sized to it; no pinched ankle. It is widest near the middle of the bole and eases over a long shoulder into the neck.
- The neck is not free of lines. A thin dark seam crosses it at the lowest scaffold ring in bark, and the clay shows tone steps at the rings above it. The unswollen baseline has the same seam and steps at the same rings (neck sheet), so they are the generator's fork rings as on master, not the bell; the bell's own surface is smooth in both clay views. This change does not remove them.
- The crown is a broad tiered dome on long, near-level boughs with a leader still standing above it. It is not a flat-topped umbrella of stubby boughs.
- All five birch stems leave one collar and can be counted in the bare and clay views from azimuth 235; from 115 one stands behind another, and from 355 two pairs overlap.

## Checks

Recorded in the PR body with their counts.
