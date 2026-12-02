---
satisfies: [R1, R2, R3, R4, R5, R6]
---
# fn-381-rung-1a-convincing-four-species-visual.1 Implement Rung 1A: convincing four-species visual fidelity on the closed-loop bench

## Description
TBD

## Acceptance
Every R-ID in the parent spec's ## Acceptance Criteria is satisfied; judge this task against the spec's criteria directly.

## Done summary
Implemented Rung 1A (`fn-381`) four-species visual fidelity across Oregon white oak, Norway spruce, silver birch, and European beech strictly inside `bench/` and `.flow/` on local branch `fn-376-closed-loop-bench-v2-implementation`.

Key changes:
- PA-continuous architecture (`trait_curves.rs`), continuous radial conifer whorls (`whorl_strength`), bilateral side-bough planarity (`lateral_planarity`), drop-then-rise radial bough upturn (`bough_upturn`), and tapered spire apex (`twig_radial_scale`), with zero species branches in generator or adapter code and all 25 Rust files under 400 lines.
- Retained `LightField` snapshot feeding 2-order light-guided twig realization (`twigs.rs`) anchored directly to subdivided Catmull-Rom bearer polylines (`SegSpan::sample`) with pipe-model twig radii and zeroed leader droop on orthotropic whorl leaders.
- Exact `fn-360` finite-length additive girth holds plus 1-in-1 slope floor, slope-capped (`|dr/dy| <= 0.72`) trunk-only basal flare (`curve_ops.rs`), 248-needle flat 3D conifer fronds and `1..=5`-blade real-scale broadleaf shootlets (`spray.rs`, median scale `<= 1.85x`), and balanced inner/outer optical-area leaf packing (`foliage_pack.rs`, `<= 32,000` instances, 100% optical leaf-area conservation).
- Two rounds of Claude Opus visual evaluation against nature references and PR #163 (`raw/opus-critique/spruce.md`, `broadleaf.md`, `round2-verdict.md`) followed by final fixes in `651d2f23a` and `93cb22738`.
- Measured 12-seed age-40 single-threaded timings (`realize-bench`): oak `23.8 + 12.1 = 35.9 ms`, spruce `44.0 + 13.2 = 57.4 ms`, birch `32.1 + 13.0 = 46.0 ms`, beech `65.0 + 14.8 = 79.8 ms`. Oak age-300 `3,884.2 ms` (`300/120 = 1.268`), Stage 2 midpoint shifts `-0.18%..+2.30%`, `0/12` collapses across all 14 perturbations, `20/20` unit tests passing with zero warnings.
- Full evidence in `.flow/evidence/fn-381-rung-1a-convincing-four-species-visual/RUNG1A-RESULTS.md` and five committed contact sheets.

stage: impl-review
OVERRIDDEN: Terminal Codex impl-review round 2/2 returned NEEDS_WORK on 50fa0ce9a (3 surviving findings: sourced age-40 beech bounds, spruce trunk gaps, birch segment count). All three findings were fixed afterward in aef1ec9cc, e33b61cf1, 00c0ee96b, 651d2f23a, and 93cb22738 with focused regression tests (20/20 passing), two Opus visual critique passes, and explicit owner sign-off on 2026-12-02.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: e9030168afe873464886cc7b1be22224f640d2f7, 4dd6fd81f798a8a533009fec4f959e411bf5e617, 50fa0ce9a75e5c755f5f552977b5f0ed269c436d, aef1ec9ccca101e9534486da392b7c89c5e5f472, e33b61cf1249d66b40abe66d30ff3c07822b20ed, 00c0ee96bc0303a828e0850fb0e5c977f7a80e75, 651d2f23a6e518e0ccaa9d7dbf94d5d8dba1cc4b, 93cb227380121eb23fe170e124b2ea3937b6a78e
- Tests: cargo test --manifest-path bench/Cargo.toml --release, cargo test --manifest-path bench/Cargo.toml --release --features stills
- PRs: