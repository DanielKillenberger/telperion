---
id: basitony-multistem
title: Basitony and Basal Reiteration
after: across-seed-botanical-diversity
---

## Goal

Enable true basal and coppice multi-stem trees and shrub-trees (River Birch *Betula nigra*, Common Hazel *Corylus avellana*, multi-stem Mediterranean Olive *Olea europaea*) inside Telperion's one botanical growth cycle through a single height-free, dormant-at-zero developmental cause: **`/traits/form/basitony`** (wire `475`).

The empirical Multi-Stem Emergence Probe (`s-1148`, measured on `master` at `be789d4d5`) established that mid-trunk multi-stem trees (e.g., Vase Elm) already emerge with zero new parameters, while basal/coppice multi-stem clumps are blocked by four hardcoded single-stem floors in `crates/telperion-core/src/pipeline/grow/`:

1. `segs[0]` (the year-0 root-collar segment) has no apex-flush laterals and never wakes dormant buds on an undamaged healthy tree (`delta_loss == 0`, `wound == 0`).
2. `sinks.rs` gates sympodial leader forking behind a hardcoded `0.70–3.4 m` height ramp (`z_fork_lo..z_fork_hi`).
3. Global `pa_step_branch` creates a bush-collapse trade-off: lowering it globally collapses tall species into low shrubs, while keeping it normal stunts basal stems.
4. `order == 0`-only orthotropic steering (`propose.rs`), `dominance` lateral reach-clipping (`pass2.rs`), lower-bole clear-trunk self-pruning (`pass2.rs`), and lateral creep/ground-clearance rules (`sag.rs`) suppress secondary basal stems before they can grow into full reiterated trunks.

## Botanical Checks (`STRATEGY.md`, "Botanical causes, not sculpted outcomes")

1. **Developmental causes, never geometric outcomes:** `/traits/form/basitony` models proximal collar bud release and reiterative trunk identity—zero `stemCount`, zero `forkHeightM`, zero basal cages, zero species branches, and zero post-hoc mesh warps.
2. **Generalize existing organs before adding new mechanisms:** Basal stems wake from the existing proximal dormant-bud pool on `segs[0]` and early trunk wood, flow through the existing proposal/section-solver/creep/conversion/surface pipeline, and pay honest carbon, water-path, and mechanical load.
3. **Species are propensities, not blueprints:** Stem count, exact emergence height near the collar, azimuth spread, lean, and relative stem thickness emerge organically per seed from keyed bud draws, phyllotactic divergence, and Beer-Lambert light competition, while fixed-seed parameter walks remain strictly continuous.

## Acceptance Criteria

- **R1 — Single causal row (wire 475, 476 total rows):** Add `/traits/form/basitony` (`"share"`, `Bounds::closed(0.0, 1.0)`, default `0.0`, `Blend::Linear`, `Stage::Grow`) on wire `475` in `FormTraits` (`traits_form.rs`, `traits.rs`). Total catalogue rows become `476` (`0..=475`). No shipped `.values` preset is edited.
- **R2 — 100% dormant at zero & `Segment` stays 136 B:** When `basitony == 0.0`, every shipped preset grows bit-for-bit identically to `master` (`be789d4d5`, zero digest regressions, zero allocation on the `Arena::reiter` side table, zero runtime cost). `size_of::<Segment>()` remains `136` bytes.
- **R3 — Height-free proximal collar bud release (`sinks.rs`, `propose.rs`):** When `basitony > 0.0` and `branch_activity() > 0.0`, proximal trunk segments (`segs[0]` and early `order == 0` segments) stochastically release dormant buds during juvenile growth without wounding or defoliation, weighted continuously by collar proximity relative to `shoot_max_m` (`exp(-base_path / (k * shoot_max_m))`), flush units (`length / shoot_max_m`), juvenile bark permeability (`exp(-diam_wood / d_bark_eff)`), light, and hydraulic conductance.
- **R4 — Continuous basal reiteration identity (`arena.rs`, `sinks.rs`, `propose.rs`, `pass2.rs`, `sag.rs`):** A basal bud released by `basitony` carries a continuous reiteration identity `r ∈ [0, 1]` in `Arena::reiter` (inherited along its own axis continuations and returning to `0.0` on its own daughter laterals and sympodial sisters):
  - Its initial PA increment scales smoothly down by `(1.0 - r)` toward juvenile trunk reiteration (`pa ≈ s.pa`).
  - It smoothly inherits orthotropic upright steering, exemption from `dominance` lateral reach-clipping (`(1.0 - r)^2`), exemption from lower-bole clear-trunk self-pruning (`(1.0 - r)`), trunk-like creep compliance / reaction-wood stability / collar ground-clearance relaxation, effective axis order `(1.0 - r) * order` for differentiation (`planarity`, `whorl`), and jointly continuous sympodial order-decay interpolation `d_order + r * (1.0 - d_order)` (where `d_order = (1.0 - sympodial_order_decay)^(order^2)`), which agrees with `relay_prob` at `r = 0`, matches trunk relay at `r = 1`, and is $C^\infty$ across the full closed square `(sympodial_order_decay, r) ∈ [0, 1] × [0, 1]` without the `0^0` discontinuity of `(1 - d)^((o * (1 - r))^2)` at `(d = 1, r = 1)`.
  - Its *own* higher-order laterals (`r == 0.0`) still pay normal `pa_step_branch`, measure lateral reach `junction` from the reiterated trunk they leave, branch radially, droop/weep normally, and self-prune on lower trunks.
- **R5 — Continuous relaxation of the sympodial height floor (`sinks.rs`):** Scale `z_fork_lo` and `z_fork_hi` continuously by `(1.0 - basitony)` (bit-identical at `basitony == 0.0`, completely relaxed at `basitony == 1.0`).
- **R6 — Clean grounded collar geometry, conservation & continuity:**
  - Reiterated basal stems born along the interior of `segs[0]` (or lower trunk) attach cleanly to the nearest interior node on the parent segment in `convert.rs` (keeping `segs[0]`'s tip continuation kink-free and swept cleanly into the flared collar by `branch_run` with zero floating stems, zero pinched necks, and zero z-fighting collar blobs).
  - Exact carbon/stock conservation (`max_eps_flow < 1e-9`, `max_eps_stock < 1e-9`) and sound structural sag (`try_sag`).
  - Smooth continuous behavior across `basitony ∈ {0.00, 0.25, 0.50, 0.75, 1.00}` on a fixed seed without collapse; unbranched axes (`branch_readiness == 0`) remain dormant.
  - Across-seed structural diversity on River Birch, Common Hazel, and Mediterranean Olive across seeds `1, 7, 13, 42` (distinct stem counts, emergence heights, azimuths, and relative stem thicknesses; tall slender birch trunks rather than bush collapse).
- **R7 — Full-stack wiring & checks:** Wire `/traits/form/basitony` across catalogue, `capability` (`basal-reiteration`), `suite/sweep.rs`, `catalogue_identity.rs`, `docs/parameters.md`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts`, `apps/studio/trees.ts`, `tests/public-library.test.ts`, and `docs/generation-limits-inventory.json`. Verify `cargo fmt --all --check`, `generation_limit_guard`, `compile_size`, `telperion-core --lib`, `telperion-core --no-default-features --lib`, `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run typecheck`, and `npm test` (without touching `parenchyma_tests.rs`).
- **R8 — Cross-family review & fresh RTX 3080 gallery:** 3-lens code + security review on `Main Codex` (`gpt-6.3-astra`) reaches `<verdict>SHIP</verdict>` on the final production commit before rendering the RTX 3080 `1024×1024` gallery into `/tmp/telperion-gallery/basitony-multistem/` (River Birch `0.00..1.00` walk + 5-panel strip + collar macros; 4-seed River Birch, Common Hazel, and Mediterranean Olive bare + whole + collar macros), with every PNG visually inspected and compact contact sheets recorded under `.flow/evidence/basitony-multistem/RESULT.md`, followed by an unmerged Draft PR against `master`.

## Boundaries

- **Out of scope:** Edits to any shipped `.values` preset, `parenchyma_tests.rs` (pre-existing `master` failure tracked in Draft PR #254), renderer shaders, `Segment` struct widening, `stemCount` or `forkHeightM` knobs.
- **No artificial caps:** No hard stem-count cap or hard year cutoff on basal sprouting; natural bark thickening (`diam_wood`) and Beer-Lambert self-shading govern clump maturity.

## Decision Context

- **Owner approval (2026-12-16):** Daniel approved adding `/traits/form/basitony` (`Bounds::closed(0.0, 1.0)`, default `0.0`, wire `475`, 476 rows) following the empirical Multi-Stem Emergence Probe (`s-1148`) on `be789d4d5`.
- **Side table `Arena::reiter` & zero dormant payload:** Mirrors `Arena::storage` (`cambial-storage-parenchyma`) so `size_of::<Segment>()` stays 136 bytes, `SinkCandidate` stays 120 bytes (`candidate_reiteration()` computes reiteration on demand with an O(1) dormant fast-path), `CommittedNewSeg` stays 152 bytes, and `Arena::reiter` + `Proposal::meta_reiter` remain empty with zero allocation when `basitony == 0.0`.
- **Collar geometry & root buttressing:** Emitting exact projected basal birth stations (`basal_stations`, fallible `try_reserve`, `partition_point` lookup, clamped to `>= 0.01` above `node 0`) along parent collar segments, conserving pipe cross-sectional area smoothly across the stool, recording basal birth node indices in internal `Tree::basal_reiters` (empty at `basitony == 0.0`) and spring-weighted scale-invariant `Tree::basal_maturity` (`None` at `basitony == 0.0`), grounding thick codominant basal stems and low steep codominant trunk forks as continuous compound-stool columns down to `y = root.y` with canonical `ColumnShift` shared across child sockets (`surface/stool.rs`) and `smooth_thick_centerline` filtering, and sizing surface roots and buttresses against structural wood radius `r_wood` (`Tree::root_wood_radius`, identical to `r0` when `storageParenchyma == 0`) eliminate semicircular mid-trunk terminations, hanging tube-ends, trunk crease bands, and olive pedestal skirts with zero shader edits and zero public `RootCollar` API change.
- **Evidence:** The Round 4 (`dfaaae4cd97c1ace96ede302f8146f067a2e5b70`) and Round 6 (`9d7d3b299c5c9003b4806e60a0dc119af5c013da`) galleries were superseded after Astra 6.3 Visual QA Rounds 1–2 (`s-1179`) by the fresh post-Round-10 `SHIP` RTX 3080 gallery (`1040626ef62272c6599a449412490a5bf073efb5`, merged with `origin/master` `36b8ff63b`, 51 `1024×1024` PNGs + 3 walk strips + 4 JPEG contact sheets) recorded in [`.flow/evidence/basitony-multistem/RESULT.md`](../evidence/basitony-multistem/RESULT.md).

## Open Questions

None.

## Digest

- Thesis: `/traits/form/basitony` (wire 475) releases proximal collar buds by shoot-scale proximity and juvenile bark permeability and endows them with continuous trunk-reiteration identity (`Arena::reiter`), while relaxing the sympodial height floor by `(1 - basitony)`.

| | Criterion | Proof |
|---|---|---|
| R1, R7 | wire 475, 476 rows, full-stack wiring & checks | `catalogue::tests`, `catalogue_identity`, `capability`, `parameter_reference`, `public-library.test.ts`, `npm run build` + `artifact-budgets` |
| R2 | dormant at 0.0, bit-identical presets, 136 B `Segment` | `crown_tests`, `basitony_tests`, `environment_tests` |
| R3, R4, R5 | collar release, continuous reiteration, sympodial floor | `basitony_tests` (River Birch, Hazel, Olive, walk, diversity) |
| R6 | grounded collar geometry, carbon `< 1e-9`, sag stability | `basitony_tests` (mesh/collar, flow/stock conservation, `try_sag`) |
| R8 | 3-lens `gpt-6.3-astra` `SHIP` + RTX 3080 gallery | `.flow/evidence/basitony-multistem/RESULT.md` |

In: grower (`arena`, `sinks`, `propose`, `pass2`, `solver`, `sag`, `convert`, `traits*`), catalogue/capability/sweep/Studio/generated tables, tests, RTX 3080 gallery. Out: shipped `.values` presets, `parenchyma_tests.rs`, renderer shaders.
