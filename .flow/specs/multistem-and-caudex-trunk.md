---
id: multistem-and-caudex-trunk
title: Pachycaul bottle-trunk caudex swell (caudex-swell)
after: decurrent-crown-apical-relax
---

# Pachycaul bottle-trunk caudex swell (caudex-swell)

## Context

A swollen water-storing bole (baobab, Queensland bottle tree, silk floss) could not be drawn: the pipe model gives a stem the girth its leaf pays for and nothing more. `trunkSwell` and `trunkSwellAt` lay a bell on the clear bole at conversion. Named `caudex-swell` in `capability::EXPRESSED`.

This spec began with a second half, stems of several kinds. It was built three times and is not in this change:

- A stem counter at the ground (`basalStems`, `basalSpreadRad`). The owner declined it (Daniel, 15 Dec 2026: "having a stem number param that just branches at the bottom seems too crude too me. multiple stems are just thick branches really").
- One fork law on the grower's branching (`stemFork`, `stemForkHeightM`, then `stemForkSpreadM`, a share of a stem on every segment). It reached `SHIP` and stills at `19336b977`.
- **Dropped by the owner on 15 Dec 2026, 18:59 CET**, under "question, delete, then optimise" and the botanical check that asks whether an existing organ could express a form if an artificial restriction were lifted: all `stemFork*` rows, `Segment::stem_share`, `FLAG_SEATED`, the collar seating, the capabilities `multistem-clump` and `codominant-stems`, and every birch clump test and still are deleted. The Across-Seed Diversity change first removes the fork wall at `z = 2.0 m`, and how far the existing branching rows then carry multi-stem forms is measured before any new row is proposed. The fork's code and evidence stay recoverable at `19336b977`.

## Requirements

- **R1 — two rows, dormant at their defaults** (wires `473` and `474`, `Site::Traits` ranks `44` and `45`, catalogue `473 -> 475`). The owner's brief named wires `471` and `472` on master `aeef5cdd6`; master `929bdacd7` (opposite-attachment, #245) took those two, so the rows follow them:

  | Row | Range | Default | Unit | Blend |
  |---|---|---|---|---|
  | `/traits/form/trunkSwell` | `[0, 3.0]` | `0.0` | multiple | linear |
  | `/traits/form/trunkSwellAt` | `[0.1, 0.85]` | `0.45` | share of bole | coupled, follows `trunkSwell > 0` |

- **R2 — `trunkSwell` multiplies the clear bole's girth by `1 + trunkSwell · bell(h)`**: the bell is C², one at `trunkSwellAt`, seven tenths at the collar (`swell::FOOT`) and zero at the crown's base; the root swells with the foot and its roots are laid out for that girth; bark is laid in metres, so no girth stretches it.
- **R3 — blends.** `blend.rs` mixes both rows in `mixed` and `centroid`; `trunkSwellAt` follows the ends that are awake, since an unswollen end has no peak to give.
- **R4 — proof.** `grow/caudex_tests.rs` holds the tests; RTX 3080 stills of a synthetic baobab beside the same tree unswollen are in the evidence.
- **R5 — untouched.** No shipped `.values` preset or pin file changes; every shipped preset grows the tree it grew, to the bit. The grower (`arena.rs`, `propose.rs`, `sinks.rs`, `pass2.rs`, `sag.rs`, `trait_curves.rs`) is master's. No species branch, no cap.

## Owned Paths

- `crates/telperion-core/src/pipeline/grow/{traits_form.rs,traits.rs,convert.rs,swell.rs,mod.rs,caudex_tests.rs}`, `crown_tests.rs` (its pins and digest shared with the tests)
- `crates/telperion-core/src/{blend.rs,capability.rs,ranges.rs,tree.rs}`, `pipeline/surface/samples.rs`, `pipeline/roots.rs`
- `crates/telperion-core/src/catalogue/tests.rs`, `suite/sweep.rs`, `tests/catalogue_identity.rs`
- `docs/parameters.md`, `docs/pipeline.md` (one sentence), `docs/generation-limits-inventory.json`, `src/browser/{parameters,presets}.generated.ts`
- `apps/studio/trees.ts`, `tests/public-library.test.ts`
- `.flow/specs/multistem-and-caudex-trunk.md`, `.flow/evidence/multistem-and-caudex-trunk/`

## Decision Context

### The swell

- **The bole is read off the foliage** `[inferred]`. `swell::clear_bole` ends the bole where the leaf the stem still carries has fallen by a twentieth of what it carries at the collar (`BOLE_LEAF_SHARE = 0.05`), at the node that ends that segment. A bole is whole segments.
- **The swelling is drawn, not grown.** The arena keeps its pipe-model sections; `Boles::swell` multiplies node radii at conversion. Carbon, mechanics and light see the stem that grew. The swelling is `1 + trunkSwell · bell(h)`.
- **A swollen axis is straightened**, each bole node toward the collar-to-crown-base chord by `1 / girth²`, and the bell is laid on the bole's drawn length.
- **A swollen bole is drawn with 24 rings** (`BOLE_RINGS`), whole multiples of the segments' own nodes, so every node the tree had keeps its place and key.
- **The surface eases grown wood, not the bell.** `Tree::swollen` carries each bole node's swelling; `surface/samples.rs::girths` eases `radius / swelling` and lays the swelling back.
- **Coupled blends.** `blend::led` weights each end by share times how awake it is (`trunkSwell`), falls back to the shares when no end is awake, and holds its mean between the lowest and highest value it weighed.
- **The roots follow the foot** `[inferred]`: `r0` is the swollen radius, the budget is taken on the radii the wood grew to (`Tree::as_grown`).
- **The rings are reserved** (security round 1 of the rebuild, X1). The nodes a swollen bole adds are counted and reserved fallibly before emission, so the named memory refusal covers them.
- **The catalogue digests move with the rows.** `tests/catalogue_identity.rs` hashes the serialized families; two appended rows re-pin its four digests, as every row-adding change has. The grown trees' pins do not move.
- **Limits inventory.** `docs/generation-limits-inventory.json` is master's plus three sites, two in `swell.rs` and one in `convert.rs`: a fraction's clamp, the bole's end and a ring count's floor. None bounds growth.

## Known limits, measured or read, not fixed here

- Twigs seated on a swollen bole attach at the unswollen arena radius and are buried in the swelling.
- A root too thin to be drawn on the tree that grew may be drawn under a swollen foot, and with a `coarseRootRatio` near zero the roots' existing refusal can then be reached where the unswollen tree passed (read from the formulas, not run).
- A palm's retained leaf bases are stood out of the bark as drawn, so on a swollen palm they are longer and thicker.
- The foot's share of the peak is a constant (`FOOT = 0.7`), not a row.
- `Tree::swollen` is not stored; a tree rebuilt from stored nodes alone is drawn with the fork easing on its bell.
- The 0-to-first-swelling step adds rings: continuous in shape, not in vertex count.
- The oak the baobab is drawn from carries a step in its bark where the bole meets the crown's first wood; it is on the unswollen tree too (`baobab_baseline-trunk_closeup_*`), and the swelling widens it.

## Reviews

The first build (the stem counter, since removed), on `Main Codex`:

```
Flow-Review: 27364b731fca4dba94775a3e9a4debc82045567d NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S1
Flow-Review: 57c52d4a56ad6d68a43e7783aeb7319b670d10ba NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: f34873115a8d009db0548b48cae0c479b6cdd693 NEEDS_WORK round=3 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 850276e25f419f81308fd21a63cccee7d37b7131 SHIP round=4 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 79f8f9da4afd545b2a0cdf97a21c64a2d9f9c3bf SHIP round=5 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: aacb4dbfeb076ee086cd8011ab9a9b88f416b3c4 NEEDS_WORK round=6 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S9
Flow-Review: c265f4f04bbe49892fb3b19505010b92d18afa1a NEEDS_WORK round=7 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: 3996683922acd9d703bbe51a874db32d3d16f2b7 SHIP round=8 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
```

The rebuild (the codominant fork), a code reviewer and a security reviewer each round, on `Main Codex`. Its rounds are counted from one, for the rebuild's own dispatch; the conducting session owns the counter:

```
Flow-Review: 6b41980ee0382c04f75ce1d5a4b511711d7762e2 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S2
Flow-Review: 82b9ba01877de74555d2f35564e4c2af03de2b46 SHIP round=2 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S2
Flow-Review: 171f0ec94c7de6a69dd62651b19deaf85c8046e4 NEEDS_WORK round=3 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 26f3b494029b0edaedf8890b2d31a1a2967400e7 NEEDS_WORK round=4 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 06ae29450e081ef86537a2c2e6a148dba9edc8c0 SHIP round=5 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
Flow-Review: 60af459535f7593d3037397ae35f78111a17f0b4 NEEDS_WORK round=6 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S7
Flow-Review: 7f90dd759d71552fff8ec96384a64a9addf469d8 SHIP round=7 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=S7
```

Rounds 6 and 7 are the spread's delta review, on the same two reviewers; the conducting session allowed rounds 6 to 8.

The caudex-only change, the same two reviewers; the conducting session allowed two rounds for it and one was needed:

```
Flow-Review: 0003f366787d381caa069cdccc6a3ab28ba5d323 SHIP round=8 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-
```

Evidence: [RESULT.md](../evidence/multistem-and-caudex-trunk/RESULT.md).

## Digest

`[inferred]`: the bole's end is where a twentieth of the stem's leaf has left it; the roots are sized to the swollen foot.

Thesis: a bottle trunk is a bell laid on the clear bole at conversion, on wood that grew as it always did, and it vanishes at its default.

| | Criterion | Proof |
|---|---|---|
| R1 | two rows, wires 473 and 474, dormant | `catalogue::tests`, `catalogue_identity`, `the_peak_is_dormant_while_the_swelling_sleeps` |
| R2 | C² bell, 3× at the peak, crown seated, sound | `the_bell_is_twice_continuously_differentiable`, `a_swollen_bole_is_three_times_as_wide_and_seats_its_crown`, `a_walk_of_the_swelling_has_no_pop`, `every_swelling_builds_sound_wood_roots_and_wind` |
| R3 | coupled blend | `blend::rows_a_dormant_end_cannot_draw_follow_the_end_that_is_awake` |
| R4 | vocabulary and stills | `the_vocabulary_names_the_swollen_bole`, `baobab-sheet.jpg` |
| R5 | shipped presets unchanged | `every_shipped_preset_is_dormant_and_grows_the_tree_it_grew`, `crown_tests` pins |

Out of scope: any `.values` preset, a shipped baobab species, multi-stem forms, renderer, FFI and UE5 changes.
