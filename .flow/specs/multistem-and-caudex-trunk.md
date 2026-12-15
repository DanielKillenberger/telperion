---
id: multistem-and-caudex-trunk
title: Multi-stem coppice clumps and pachycaul bottle-trunk swell
after: decurrent-crown-apical-relax
---

# Multi-stem coppice clumps and pachycaul bottle-trunk swell

## Context

Two trunk forms had no place in the tree space. A clump of stems on one root collar (coppiced hazel, river birch, multi-stem silver birch, serviceberry) could not be grown: the grower seated exactly one collar segment, and `/skeleton/habit/stems` is a retired legacy row. A swollen water-storing bole (baobab, Queensland bottle tree, silk floss) could not be drawn: the pipe model gives a stem the girth its leaf pays for and nothing more. Both are now degrees of four `/traits/form` rows, named `multistem-clump` and `caudex-swell` in `capability::EXPRESSED`.

## Requirements

- **R1 — four rows, dormant at their defaults** (wires `466–469`, `Site::Traits` ranks `43–46`, catalogue `466 -> 470`):

  | Row | Range | Default | Unit | Blend |
  |---|---|---|---|---|
  | `/traits/form/basalStems` | `[1, 12]` | `1.0` | stems | linear |
  | `/traits/form/basalSpreadRad` | `[0, 1.0]` | `0.0` | rad | coupled |
  | `/traits/form/trunkSwell` | `[0, 3.0]` | `0.0` | multiple | linear |
  | `/traits/form/trunkSwellAt` | `[0.1, 0.85]` | `0.45` | share of bole | coupled |

- **R2 — `basalStems` grows `ceil(basalStems)` stems on one collar.** The tree stays one connected graph on root node 0. Stems `1..floor` grow at full vigour; the stem at the fraction grows from nothing, by a share `basalStems - k` of an axis's extension, first wood and seed shoots, at a bearing fixed by its lineage hash, so a fixed-seed walk has no pop. Every stem stands in the same `LightField` and the same carbon solve. `basalSpreadRad` leans each stem outward from the collar and seats it off the axis by its share.
- **R3 — `trunkSwell` multiplies the clear bole's girth by `1 + trunkSwell · bell(h)`.** The bell is twice continuously differentiable, one at `trunkSwellAt`, seven tenths at the collar (`swell::FOOT`) and zero at the crown's base, so the trunk stands broad on the ground and the boughs leave wood of the girth they grew on. The root swells with the feet of the stems on it, and its roots are laid out for that girth (the run's visual QA gate, 15 Dec 2026, which replaced the brief's bell of one at the collar: that drew an onion on a pinched ankle). The stem `basalStems` is growing in swells by its share of a whole stem (`1 + trunkSwell · share · bell(h)`), so it is born unswollen. Bark is laid in metres along and angle round, so no girth stretches it.
- **R4 — blends.** `blend.rs` mixes all four rows in `mixed` and `centroid`. The two coupled rows follow the ends that are awake: a one-stem end has no spread to give, and an unswollen end has no peak.
- **R5 — proof.** `multistem_caudex_tests.rs` holds the tests; RTX 3080 stills of a synthetic baobab and a synthetic birch clump, each beside its baseline, are in the evidence.
- **R6 — untouched.** No shipped `.values` preset or pin file changes; every shipped preset grows the tree it grew. No species branch, no cap on shoots or leaves.

## Owned Paths

- `docs/pipeline.md` (one sentence), `crates/telperion-core/src/pipeline/grow/{basal.rs,swell.rs}` (new), `{traits_form.rs,traits.rs,arena.rs,engine.rs,propose.rs,sag.rs,convert.rs,damage.rs,mod.rs}`, `multistem_caudex_tests.rs` (new), `crown_tests.rs` (two helpers shared)
- `crates/telperion-core/src/{blend.rs,capability.rs,ranges.rs,tree.rs}`, `pipeline/surface/samples.rs`, `pipeline/roots.rs`
- `crates/telperion-core/src/catalogue/tests.rs`, `suite/sweep.rs`, `tests/catalogue_identity.rs`
- `docs/parameters.md`, `docs/generation-limits-inventory.json`, `src/browser/{parameters,presets}.generated.ts`
- `apps/studio/trees.ts`, `tests/public-library.test.ts`
- `.flow/specs/multistem-and-caudex-trunk.md`, `.flow/evidence/multistem-and-caudex-trunk/`

## Decision Context

Built on `feat/multistem-and-caudex-trunk` from `b1c115beb` (#240), where the highest wire is `465`.

- **A clump is more collar segments, nothing else.** `basal::seat_stems` pushes `ceil(basalStems) - 1` segments with `parent == u32::MAX`. Mechanics, sag and the second pass already read that per segment, and `Tree` already draws the children of node 0 as trunk runs, so the wood, the roots (`nodes[0].radius`, now the radius of the collars' summed sections) and the wind needed no clump path. `try_mark_main_stem` marks one main path per collar; with one collar it marks what it marked.
- **A fractional stem is scaled by `recruitment`.** The row that already scales an axis's extension carries the stem's share, so a stem at share 0.01 is a sprout. Its seed shoots are whole, as every axis's are (`round_half_up(share · seedInitShoots)`), which is the model's own grain: the walk test bounds a step's change in wood by a third of a seedling stem.
- **Stems hold their lean.** Order-0 tropism and creep straightened every stem to vertical, which pulled a clump into one bundle. An order-0 axis off the collar's axis now steers and creeps toward `basal::upright`, its collar's lean; on the axis that is `+Z` by the original code path, bit for bit.
- **The bole is read off the foliage** `[inferred]`. The brief ends the bell at "the crown scaffold fork". `swell::clear_bole` puts that where the leaf the stem still carries has fallen by a twentieth of what it carries at the collar (`BOLE_LEAF_SHARE = 0.05`), at the node that ends that segment: the lowest scaffold, with the twigs a bole bears below it carrying less than that between them. A first build used a fifth for a longer bottle, and review round 1 (S2) showed a scaffold carrying 15% of the leaf then left swollen wood, against the brief; the test now finds every bough two fifths as thick as the stem it leaves and requires a swelling of exactly one under it, on the birch and on a decurrent oak. The bole first ended inside a segment, by the leaf's share; a one-year seedling's bole was then a twentieth of its only segment while the 24 rings were spread over all of it, so one ring sampled the bell (review round 2, S5). A bole is now whole segments, which ends it at a node the tree had and removed the interpolation; the seedling's widest ring is 2.9 to 3.0 times its grown girth at `trunkSwell = 2`.
- **The swelling is drawn, not grown.** The arena keeps its pipe-model sections; `Boles::swell` multiplies node radii at conversion. Carbon, mechanics and light see the stem that grew.
- **A swollen axis is straightened.** A tube `girth` times as wide folds on a wander its thin axis carried. Each bole node moves toward the collar-to-crown-base chord by `1 / girth²`, which is the identity at girth one. The bell is laid on the bole's drawn length, node to node, not on the segments' grown lengths: the two differ where a segment bends, and the bell then ended on a slope at the crown's base (0.027 m a ring where it should be flat, measured on the synthetic baobab), which read as a crease.
- **A swollen bole is drawn with 24 rings** (`BOLE_RINGS`). A young stem's bole is four nodes, and a bell sampled four times is a diamond. Segments inside a bole are drawn with whole multiples of their own nodes, so every node the tree had keeps its place and key; the first swelling adds rings and from there the node count is fixed. A ring stands on the line the wood was already drawn along, from the node below it to the next the tree had (`swell::ring`): a clump's stem is seated off the collar, and rings laid from its arena base bent its first edge (review round 1, S4). Measured on the synthetic baobab's trunk close-up: unswollen against `trunkSwell = 1e-6`, 68 of 1,048,576 pixels differ past 2% (PSNR 50.6 dB).
- **The surface eases grown wood, not the bell.** `surface/samples.rs::girths` holds every fall of radius for two radii, a rule for forks. On the bell's falling side it drew the bole fat for a metre past the crown's base (drawn 0.97 m against a node radius of 0.46 m on the synthetic baobab, measured before the fix) and creased it. `Tree::swollen` carries each bole node's swelling, and the root's; the easing runs on `radius / swelling` and the swelling is laid back on the eased girth, so a fall of the grown wood inside the bole stays eased. With no swollen node both are `x / 1.0 · 1.0`, exact. Review round 2 (S1) had the drawing take the wider of the hold and the node's own swollen wood instead, to keep a sprout's inherited hold unswollen; that dropped the easing inside the bole and drew a band at every fall (visual QA). Since a stem growing in swells by its share, the hold it inherits is multiplied by next to one, and the product is safe again.
- **Coupled blends.** A linear mix of `basalSpreadRad` from a one-stem end, or of `trunkSwellAt` from an unswollen end, would drag in a value that end never drew. `blend::led` weights each end by share times how awake it is (`basalStems - 1`, `trunkSwell`), and falls back to the shares when no end is awake.
- **A mean stays between its values.** `blend::led` holds its weighted mean to the lowest and highest value it weighed: the division's rounding put a lone awake end's `trunkSwellAt = 0.85` an ulp past the row's bound, which `Family::validate` refuses (review round 1, S3).
- **A stem just begun is drawn inside its collar** (review round 1, S1, declined as a pop). Every trunk run starts at node 0 at the root's radius and falls no faster than 1 in 1, so a stem a hair long is a ring no wider than the root and no taller than itself, inside the wood already there; its height grows with its share. Round 2 found the claim false for a sprout on a swollen seedling: the root's hold, multiplied by the sprout's swelling, drew a disc wider than the collar. The hold is no longer swollen (above), and `a_stem_just_begun_is_drawn_inside_its_collar` reads the bound off the drawn curve at `1 + 1e-4` and `2 + 1e-4` stems, on a seedling and at 14 years, swollen by 2 and not. Round 3 found it false once more, on a seedling 2 mm thick: conversion's least radius keeps the sprout 1.5 mm wide, and its own wood, swollen four times, passed the collar. Three rounds on one finding had one cause, a stem born at its full swelling, so the rule changed instead of the drawing: **a stem growing in swells by its share** `[inferred]`, `1 + trunkSwell · share · bell(h)`, with the share its collar segment already carries as `recruitment` (exactly one on every whole stem). The sprout is born unswollen as it is born from nothing, and the thin seedling is the test's fifth case, red without the rule.
- **The roots follow the foot** `[inferred]`. `roots.rs` sizes the root plate from the root's radius by `plate · r0³`, and its budget from the shoot's volume. Under a swollen foot `r0` is the swollen radius, so the roots leave the trunk where it is drawn and are sized to it; the budget is taken on the radii the wood grew to (`Tree::as_grown`: `Tree::swollen` keeps the swelling of each swollen edge's start beside its end's, review round 6, S10; as multiples, so a scaled tree's stay true, round 7, S13) and grows with `r0³`, as the roots' volume does. Without that the budget held the roots to stubs under the barrel. The widest root is as much wider as the root is; a wider plate may fork more, as an older tree's does.
- **A cut may take a stem at its collar.** `damage::sever` indexed the wood a removed segment stood on, which a clump's second collar has none of, and panicked (security review round 1, X1). It now skips the wound bookkeeping there; `a_stem_cut_at_its_collar_leaves_the_clump_standing` was red on that panic.
- **Limits inventory.** Five new sites in `docs/generation-limits-inventory.json`, each a fraction's clamp or added detail; none bounds growth.

Known limits, measured or read, not fixed here:

- Twigs and sprays seated on a swollen bole attach at the unswollen arena radius and are buried in the swelling.
- A root too thin to be drawn on the tree that grew may be drawn under a swollen foot, and with a `coarseRootRatio` near zero the roots' existing refusal ("exceeds coarseRootRatio biomass budget") can then be reached where the unswollen tree passed (security review round 6, X2, read from the formulas, not run).
- A palm's retained leaf bases are stood out of the bark as it is drawn (`branching/leaf_bases.rs` reads the stem's girth), so on a swollen palm they are longer and thicker. The roots are laid out in `grow/convert.rs` before `pipeline::clothe` adds those bases, so the roots' budget never counts them; it is the clothed tree whose whole shoot volume differs (date palm at age 6, swollen twofold: 6.03 m³ of 2.59 on the clothed trees, the stem's own wood within 1e-4 of the unswollen palm's; measured in review round 7, worded after round 8's S14).
- The foot's share of the peak is a constant (`FOOT = 0.7`), not a row: a narrower or wider foot is not expressible.
- `Tree::swollen` is not stored, as `sections`, `keys` and `grown` are not; a tree rebuilt from stored nodes alone is drawn with the fork easing on its bell.
- The 0-to-first-swelling step adds rings; it is continuous in shape, not in vertex count.
- A cut that takes the first stem whole is refused ("the cut leaves no tree") while other stems stand: `sever` reads the first collar as the tree, as it did.
- Growth is discrete below a seed shoot: the walk tests bound a step's change at that grain, not at zero.

Evidence: [RESULT.md](../evidence/multistem-and-caudex-trunk/RESULT.md).

## Digest

`[inferred]`: the bole's end is where a twentieth of the stem's leaf has left it, the lowest scaffold; a swollen bole gets 24 rings; a stem growing in swells by its share; the surface's fork easing is laid under the swelling; the roots are sized to the swollen foot.

Thesis: a clump is more collar segments in the one grower, and a bottle trunk is a bell laid on the clear bole at conversion; both vanish at their defaults.

| | Criterion | Proof |
|---|---|---|
| R1 | four rows, wires 466–469, dormant | `catalogue::tests`, `catalogue_identity`, `spread_and_peak_are_dormant_on_one_unswollen_stem` |
| R2 | stems on one collar, one light and carbon, no pop | `five_stems_share_one_collar_and_compete_for_its_light`, `every_stem_count_builds_sound_wood_roots_and_wind`, `a_stem_is_born_from_nothing`, `a_stem_just_begun_is_drawn_inside_its_collar`, `a_walk_from_one_stem_to_three_has_no_pop`, `a_stem_cut_at_its_collar_leaves_the_clump_standing` |
| R3 | C² bell, 3× at the peak, crown seated | `the_bell_is_twice_continuously_differentiable`, `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown`, `a_walk_of_the_swelling_has_no_pop` |
| R4 | coupled blends | `blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` |
| R5 | vocabulary and stills | `the_vocabulary_names_the_clump_and_the_swollen_bole`, two contact sheets |
| R6 | shipped presets unchanged | `every_shipped_preset_is_dormant_and_grows_the_tree_it_grew`, `crown_tests` pins |

Out of scope: any `.values` preset, a shipped baobab or clump species, renderer, FFI and UE5 changes. No open questions.
