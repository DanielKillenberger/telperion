# Result: `multistem-and-caudex-trunk` (caudex swell only)

## Summary

Two continuous `/traits/form` rows, `trunkSwell` (wire `473`) and `trunkSwellAt` (wire `474`), swell a stem's clear bole by a C² bell laid on it at conversion: the bottle trunk of a pachycaul. Both are dormant at their defaults: every shipped preset grows the tree it grew, and no `.values` preset or arena pin changed. `capability::EXPRESSED` names `caudex-swell`.

The owner dropped the stem fork on 15 Dec 2026, 18:59 CET: `stemFork`, `stemForkHeightM`, `stemForkSpreadM`, `Segment::stem_share`, `FLAG_SEATED`, the capabilities `multistem-clump` and `codominant-stems`, and every birch test, still and sheet are deleted. The grower's files are master's again. The fork's last state, reviewed and with its stills, is at `19336b977`.

The brief named wires `471` and `472`. Master moved to `929bdacd7` (opposite-attachment, #245), which took them, so the swell's rows are `473` and `474` and the catalogue has 475 rows.

## Tests (`cargo test --profile ci -p telperion-core --lib caudex_tests`, 7 passed)

| Test | What it shows |
|---|---|
| `every_shipped_preset_is_dormant_and_grows_the_tree_it_grew` | all 12 shipped presets hold `trunkSwell 0`, `trunkSwellAt 0.45`; the 11 pinned arenas digest as before |
| `the_peak_is_dormant_while_the_swelling_sleeps` | `trunkSwellAt` at 0.1, 0.3 and 0.85 on an unswollen birch, spruce and date palm: the same nodes bit for bit, the same roots |
| `the_bell_is_twice_continuously_differentiable` | the bell is `FOOT` (0.7) at the collar, one at its peak, zero from the crown's base, with no jump in value, slope or curvature |
| `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown` | at `trunkSwell 2` the foot is 2.4× and the peak 2.7 to 3.0× the grown wood; every crown node stands bit for bit where it stood; a one-year seedling and a scaled tree hold |
| `a_walk_of_the_swelling_has_no_pop` | 40 steps of 0.05: the same nodes and triangles each step, no radius or vertex moving more than the step's share of the girth |
| `every_swelling_builds_sound_wood_roots_and_wind` | swellings 1e-4 to 3 at peaks 0.1, 0.45 and 0.85 on the birch, and 2.2 on a spruce, a date palm and an oak: `Tree::validate`, finite mesh, unit normals, roots, 90 steps of `WindSolver` |
| `the_vocabulary_names_the_swollen_bole` | `caudex-swell` in `capability::EXPRESSED` |

`blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` covers the coupled `trunkSwellAt` in `mixed` and `centroid`.

## Stills

Rendered on the RTX 3080 from the reviewed production commit `0003f366787d381caa069cdccc6a3ab28ba5d323` (both reviewers `SHIP`, round 8), tree clean: `target/ci/examples/headless` built 15 Dec 2026 19:55:26 CET, nine stills at 1024×1024 written 19:55:27 to 19:55:33 CET to `/tmp/telperion-gallery/multistem-and-caudex-trunk/` after every older PNG there was deleted. Oregon white oak at age 80, seed 42, with a spreading crown set by eye; the baobab adds `trunkSwell 2.2`, `trunkSwellAt 0.45`, the baseline is the same rows without them. Every PNG was opened.

| Sheet | Stills |
|---|---|
| [baobab-sheet.jpg](baobab-sheet.jpg) | above, the unswollen tree: whole, bare, trunk close up in bark and clay; below, the same four swollen |

`baobab-trunk_closeup.png` (in leaf) is not on the sheet: no leaf is in its frame and it reads as the bare close-up.

What they show:

- **The bole.** A bottle about three times as wide as the stem it was, broad at the ground, widest a little below its middle, drawing in to the grown girth where the first boughs leave. In clay its outline is one smooth curve.
- **The crown.** Bough for bough the baseline's: the same shadow, the same leaf count (92,527 instances in both).
- **The roots.** Laid out for the swollen foot: thicker and longer than the baseline's, the same number, leaving the foot as buttresses.

Not clean, for the visual gate to weigh:

- A step in the bark rings the stem where the bole meets the crown's first wood. It is on the baseline too, at the same place; the swelling makes it wider and easier to see.
- The bark's pale horizontal bands read as stripes across the swollen bole.
- One root (front, centre) is drawn as a thick kinked arm.

## Checks

Recorded in the PR body with their counts.
