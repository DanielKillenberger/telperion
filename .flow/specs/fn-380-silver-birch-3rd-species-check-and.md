---
id: fn-380-silver-birch-3rd-species-check-and
title: Silver birch 3rd-species check and refreshed owner viewer
---

# Third-species generalization check: Silver birch (Betula pendula) and refreshed owner viewer

Child 3 of goal spec `fn-377-closed-loop-bench-overnight-goal` targeting **G5** (Silver birch third-species proof on the exact same zero-branch continuous engine) and **G6** (Fable 5.2 `SHIP` + refreshed side-by-side owner viewer comparing Bench v2.3 oak, spruce, and birch directly against PR #163 stills on `http://127.0.0.1:8766/raw/viewer.html`).

## Context

`fn-378` (oak + Norway spruce) and `fn-379` (Stage 2 `Carried` vs `ExplicitFine` control) validated two contrasting species (broadleaf decurrent oak and evergreen excurrent conifer) on one continuous zero-branch engine. Silver birch (*Betula pendula*) tests a third distinct architecture on the exact same code with zero code branches: a fast-growing, shade-intolerant, diffuse-porous pioneer broadleaf with pendulous weeping fine twigs (`twig_droop`), ascending narrow oval crown, and high sapwood ring count (`40` rings).

## Acceptance Criteria

- **C1 (Zero-branch sourced Silver birch traits):** Add `Traits::birch()` inside `bench/src/traits.rs` (or a sibling presets table if needed to keep every `.rs` file strictly `< 400` lines), sourcing physical constants directly from `crates/telperion-core/presets/silver-birch.values` and primary literature (green wood density `930 kg/m^3` and MOE `9.9 GPa` from Lavers 1983 via Niklas & Spatz 2010; sapwood `4.6 cm^2/m^2` -> `leaf_per_sapwood = 0.217` from Repola 2008 / Hölttä et al. 2013 / Lintunen et al. 2011; `40` sapwood rings from Gebauer et al. 2008; `LMA_C ~ 0.035 kg C/m^2` from SLA `13.55 m^2/kg`; `height_scale = 30.0 m` from European Atlas / Beck et al.; deciduous `leaf_years = 1.0` from Dox et al. 2020; phyllotaxis `2.51327 rad`). Distinguish bench-calibrated architectural traits explicitly. Zero species enums or branches anywhere in `bench/src/`. Add a unit test asserting birch 40-year alive growth and `< 1e-6` carbon conservation.
- **C2 (12-seed birch age-40 suite):** Add CLI command `birch` running 12 seeds (`1001..=1012`) at ages 20 and 40, saving verbatim post-commit log `.flow/evidence/<spec>/raw/birch-12seed.txt`. Verify age-40 median `< 50 ms`, conservation `< 1e-5`, `0/12` collapses, realistic open-grown age-40 *Betula pendula* dimensions (`H ~ 14-21 m`, `DBH ~ 22-40 cm`, `Sprd ~ 5-12 m`), and low RSS (`< 64 MiB`).
- **C3 (Bare + leafed PR #163 stills & refreshed side-by-side owner viewer):** Extend `stills` to render age-40 birch bare + leafed PNGs on PR #163's `silver-birch` preset (`±8 x 14 m` or `±10 x 20 m` frame matching PR #163's `silver-birch.jpg`, checked against `fn-351/age-sheets/silver-birch.jpg` first!), stitch `sheet-birch-40.jpg` (plus refreshed `sheet-oak-bare.jpg`, `sheet-oak-leafed.jpg`, `sheet-spruce-40.jpg` on the post-`fn-379` cell-centered lattice so all viewer sheets come from one single committed SHA!), view EVERY rendered sheet directly with `read_file`, and update `http://127.0.0.1:8766/raw/viewer.html` with side-by-side comparisons against PR #163's existing oak, spruce, and birch stills.
- **C4 (Fable 5.2 audit):** Write `BIRCH-RESULTS.md` matching verbatim post-commit logs, commit, and pass independent Fable 5.2 audit (`claude-fable-5-2` at `--effort high` inside `telperion-heavy 8 --threads 2`) returning `VERDICT: SHIP`.

## Boundaries

- Local bench path only: commit straight onto `fn-376-closed-loop-bench-v2-implementation`; never push, never open a PR, never edit outside `.worktrees/bench/bench/` and `.worktrees/bench/.flow/`.
