---
id: global-conifer-and-linear-shootlet-end-to-end-span-tiling
title: Global conifer and linear-shootlet end-to-end span tiling
---

## Goal

Eliminate foliage clumping across all conifers and linear-leaved species by unifying length-weighted inner span selection and non-stacking end-to-end `[0, room]` shootlet tiling in `crates/telperion-core/src/pipeline/grow/foliage_pack.rs`.

## Context (code-verified)

On 2a732be9d in `foliage_pack.rs`, `allocate_conifer_spans()` apportions total shootlet counts across bearers proportional to realized woody span length (`sl_sum`), but the inner span selector in `place_carried_sprays()` (and `compute_allometry_norm()`) only weights each span by `sp.weight * len_ramp` without multiplying by span length `sl` when `tile_share == 0`. Equal-weight long and short spans inside the same bearer therefore receive equal slot counts, and independent `Uniform(0.85, 1.15)` scale jitter stacks shootlet pegs into dense clumps on short spans while leaving long spans and terminal tips sparser. Both shipped conifers, Norway spruce and Scots pine, take this path.

## Acceptance Criteria

- **R1 (Unified length-weighted inner span selection & end-to-end tiling):**
  - Unify inner span weighting in `foliage_pack.rs` (`place_carried_sprays()` and `compute_allometry_norm()`) across all tiled shootlets (`round > 0` conifers and `tile_share > 0` opposite-decussate linear shootlets from PR #296) so inner span weights blend continuously toward `sl * sp.weight * len_ramp`.
  - Seat single-slot (`k = 1`) spans distally so shoot tips stay clothed, spread multi-slot (`k >= 2`) spans evenly across `[0, room]`, and blend full-tile slot scale smoothly toward `span_length / (effective_slots * axis_length)` bounded by botanical needle scale.
  - Preserve optical area conservation, `basalShedding`, `apicalTuft`, `prefix` thinning, and bit-exact zero-drift for broadleaf presets (`round == 0` and `tile_share == 0`).
- **R2 (Unit & continuity proofs):**
  - Add focused tests proving: (a) broadleaf presets (`round == 0, tile_share == 0`) remain byte-identical; (b) conifers (`round > 0`) apportion inner-span slots proportional to span length with bounded non-stacking inter-slot spacing and clothed tips; (c) smooth continuity across `section_roundness` `0 -> 1` and `leaf_years` `1 -> 4`.
- **R3 (RTX 3080 Hero/Forest/Studio visual QA across all shipped conifers):**
  - Capture before/after RTX 3080 Hero + Forest + Studio stills for Norway spruce, Scots pine, three synthetic fir-like, redwood-like and cedar-like overlays on Norway spruce, and the Rosemary study demonstrating regular non-clumped branch foliage with clean silhouettes and Hero/Forest parity.
  - Pass an Independent Astra 6.3 Visual QA Gate (`VISUAL_QA: PASS`).
- **R4 (Performance, budgets, review & CI):**
  - Run locked RTX 3080 ABBA performance check on Hero and Forest (no regression on default views; disclose any noise transparently).
  - Pass both sub-second guards (`generation_limit_guard`, `compile_size`), `npm run build` + `artifact-budgets.mjs` (`dist/telperion.wasm <= 1,338,000 B`, `dist/three.js <= 16,000 B`), Piniburger (`gemini-4-neon`) review `SHIP`, and 14/14 hosted CI checks green.

## Boundaries

- Zero new wire parameters and zero species branches.
- No renderer WGSL/HLSL shader changes.
- Broadleaf presets (`round == 0, tile_share == 0`) remain byte-identical; conifer preset visual improvements intentionally update conifer baselines with before/after visual QA evidence.

## Decision Context

On 18 Dec 2026 the host confirmed the catalogue correction and the six studies listed in [the measurement report](../evidence/global-conifer-and-linear-shootlet-end-to-end-span-tiling/RESULT.md). The host chose the existing combined roundness and linear-leaf weight for length allocation, fit, seating and short-span retention. Keep the optical count budget, water filling, thresholds and preset values. Preserve the existing optical test against the same growth without light modulation.

The host rejected the visible thinning caused by treating overlapping fans as independent lengths. Using the count allocator's stride as a fit constraint still cut the Forest spruce green share to 51.9% at 15 m. The host kept the 60% requirement and chose a minimum separation between consecutive seats. Use `effective_slots = 1 + (k - 1) * (1 - 0.85 * round)`. Fully tiled linear shoots advance by at least one axis, round conifers by at least 15% of one. Apply shade after fitting, enforce the slot ceiling, and blend toward actual occupied slot weights for normalization. At fixed slot assignments test continuity of placement. Whole trees retain discrete growth and allocation steps.

The host accepted one measured exception to R4 under the generator evolution policy. On Norway spruce at age 40 the two locked comparisons recorded 4.8% and 7.6% more Forest time (+0.37 ms with longer warmup) and 16.0% and 12.4% less Hero time. Fitting short spans retains 7.1% more shootlets (35,698 to 38,249). Keep the extra seats and the existing 15 m coverage requirement, which now passes. No shader or broadleaf output changed.

## Friction

[Six reports](../evidence/global-conifer-and-linear-shootlet-end-to-end-span-tiling/FRICTION.md) cover catalogue and adapter checks, the hidden camera control, the shade regression, retention sampling, remote review delay and missed CI coverage. Check catalogue IDs and adapter first, retain the default Studio camera, test shade before captures, and separate fixed-wood spacing from integer growth counts. Include commit metadata in external review briefs so the reviewer can avoid .git access. Run conifer snapshot and distance checks with the targeted suite. The host reviews these dispositions at landing.

## Digest

Length-weighted placement fills the available twig from base to tip while preserving the overlap of conifer fans.

| Criterion | Draft evidence |
|---|---|
| R1 | Four seats on 96 mm and one on 24 mm. Shade, area, attachment and thinning checks pass. |
| R2 | Roundness and retention sweeps, onset checks and ten byte-identical unaffected outputs. |
| R3 | All six studies captured and inspected. The host coordinates independent visual QA after hosted CI. |
| R4 | Locked comparison with the accepted Forest regression above. Both guards and artifact budgets passed. Piniburger review and hosted CI are tracked on the draft. |

The change stays in the core packer. No shader, parameter, preset or growth changes. The host deferred the local full gate to landing and reserved merge for the operator.
