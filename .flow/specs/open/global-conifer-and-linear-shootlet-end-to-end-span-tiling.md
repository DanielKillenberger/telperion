---
id: global-conifer-and-linear-shootlet-end-to-end-span-tiling
title: Global conifer and linear-shootlet end-to-end span tiling
---

## Goal

Eliminate foliage clumping across all conifers and linear-leaved species by unifying length-weighted inner span selection and non-stacking end-to-end `[0, room]` shootlet tiling in `crates/telperion-core/src/pipeline/grow/foliage_pack.rs`.

## Context (code-verified)

In `foliage_pack.rs`, `allocate_conifer_spans()` apportions total shootlet counts across bearers proportional to realized woody span length (`sl_sum`), but the inner span selector in `place_carried_sprays()` (and `compute_allometry_norm()`) only weights each span by `sp.weight * len_ramp` without multiplying by span length `sl` when `tile_share == 0`. Equal-weight long and short spans inside the same bearer therefore receive equal slot counts, and independent `Uniform(0.85, 1.15)` scale jitter stacks shootlet pegs into dense clumps on short spans while leaving long spans and terminal tips sparser. Every shipped conifer (`round > 0`: Norway Spruce, Scots Pine, Douglas Fir, Coast Redwood, Western Red Cedar) hits this path today.

## Acceptance Criteria

- **R1 (Unified length-weighted inner span selection & end-to-end tiling):**
  - Unify inner span weighting in `foliage_pack.rs` (`place_carried_sprays()` and `compute_allometry_norm()`) across all tiled shootlets (`round > 0` conifers and `tile_share > 0` opposite-decussate linear shootlets from PR #296) so inner span weights blend continuously toward `sl * sp.weight * len_ramp`.
  - Seat single-slot (`k = 1`) spans distally so shoot tips stay clothed, spread multi-slot (`k >= 2`) spans evenly across `[0, room]`, and blend full-tile slot scale smoothly toward `span_length / (k * axis_length)` bounded by botanical needle scale.
  - Preserve optical area conservation, `basalShedding`, `apicalTuft`, `prefix` thinning, and bit-exact zero-drift for broadleaf presets (`round == 0` and `tile_share == 0`).
- **R2 (Unit & continuity proofs):**
  - Add focused tests proving: (a) broadleaf presets (`round == 0, tile_share == 0`) remain byte-identical; (b) conifers (`round > 0`) apportion inner-span slots proportional to span length with bounded non-stacking inter-slot spacing and clothed tips; (c) smooth continuity across `section_roundness` `0 -> 1` and `leaf_years` `1 -> 4`.
- **R3 (RTX 3080 Hero/Forest/Studio visual QA across all shipped conifers):**
  - Capture before/after RTX 3080 Hero + Forest + Studio stills for Norway Spruce, Scots Pine, Douglas Fir, Coast Redwood, and Western Red Cedar (plus the Rosemary study) demonstrating regular non-clumped branch foliage with clean silhouettes and Hero/Forest parity.
  - Pass an Independent Astra 6.3 Visual QA Gate (`VISUAL_QA: PASS`).
- **R4 (Performance, budgets, review & CI):**
  - Run locked RTX 3080 ABBA performance check on Hero and Forest (no regression on default views; disclose any noise transparently).
  - Pass both sub-second guards (`generation_limit_guard`, `compile_size`), `npm run build` + `artifact-budgets.mjs` (`dist/telperion.wasm <= 1,338,000 B`, `dist/three.js <= 16,000 B`), Piniburger (`gemini-4-neon`) review `SHIP`, and 14/14 hosted CI checks green.

## Boundaries

- Zero new wire parameters and zero species branches.
- No renderer WGSL/HLSL shader changes.
- Broadleaf presets (`round == 0, tile_share == 0`) remain byte-identical; conifer preset visual improvements intentionally update conifer baselines with before/after visual QA evidence.
