---
id: oak-crown-botanical-silhouette
title: Oregon White Oak Botanical Crown Silhouette
---

## Goal

Replace Oregon White Oak's sparse, pole-dominated stick-figure crown at Age 40 (Studio default) and Age 80 (mature) with a lush, broad-domed, multi-lobed spreading white oak (*Quercus garryana* / *Quercus robur* field habit) strictly through preset parameter tuning in `crates/telperion-core/presets/oregon-white-oak.values` (building on PR #238's dormant-at-zero decurrent crown controls `b722185ae`) with zero generator or renderer species branches.

## Acceptance Criteria

- **R1 (Root-cause diagnosis):** Document baseline `oregon-white-oak.values` behaviour and exact before metrics across ALL FIVE specimens — Age 40 (`seed 42`, `seed 7`, `seed 13`) and Age 80 (`seed 42`, `seed 7`): wood/total height, crown spread/height ratio, clear bole %, crown profile bands, Clay silhouette optical fill, foliage instances, leaf area, wood vertices/triangles, warm build time (ms), peak process RSS (MB), and RTX 3080 frame time (ms).
- **R2 (Botanical crown and foliage tuning):** Tune `/traits/form/*` (using PR #238 wires 463–465 `apicalRelaxHeightM`, `sympodialOrderDecay`, `crownClearStrength`), `/canopy/*`, and `/element/lobeDepth` in `crates/telperion-core/presets/oregon-white-oak.values` within valid catalogue bounds, leaving all 26 `/traits/wood/*` physiology rows untouched, so that:
  - Age 40 (`seed 42`, `seed 7`, `seed 13`) and Age 80 (`seed 42`, `seed 7`) read unmistakably as a stately, broad-domed, multi-lobed spreading white oak in **Clay**, **Whole** Daylight, **Bare**, and **Close-up** views with zero central flagpole and zero pointed conifer apex.
  - Solitary ground-grazing lower stick limbs are eliminated in favour of a stout clear bole (`20–34%` of height across all 5 specimens, unrounded) dividing into gnarled, sinuous spreading primary scaffolds with dense secondary/tertiary crown ramification and authentic sky windows between lobes.
  - Botanical validation holds: `old_tree::broadleaf_and_synthetic_crowns` passes untouched (`H80 s42` inside `[14.175, 17.325] m`), leaf blade dimensions stay inside FNA *Quercus garryana* bounds (`25–120(-140) mm` length, `15–85(-100) mm` width), and `crown_width_height_ratio` stays in the open-grown oak band (`>= 0.90` unrounded across all 5 specimens, `0.90–1.50`).
  - Build time, memory footprint, and RTX 3080 vegetation/frame times remain healthy and measured before/after across all 5 specimens.
- **R3 (Pins and test baselines):** Update `crates/telperion-core/tests/pins/oregon-white-oak.json`, regenerated `src/browser/presets.generated.ts`, and legitimately affected Oak-specific test expectations (`crates/telperion-core/tests/catalogue_identity.rs`, `crates/telperion-core/src/suite/sweep.rs`, `crates/telperion-core/src/pipeline/grow/crown_tests.rs`, `crates/telperion-core/src/pipeline/roots_tests.rs`, `crates/telperion-core/src/wind/physical_tests.rs`) per `AGENTS.md` "Generator evolution", keeping all core, preset, guard (`generation_limit_guard`, `compile_size`), `--no-default-features`, and Wasm artifact budget checks green.
- **R4 (Real GPU visual proof):** Render before/after 1024×1024 Studio stills (`Whole`, `Clay`, `Bare`, and `Close-up`) at Age 40 (`seed 42`, `seed 7`, `seed 13`) and Age 80 (`seed 42`, plus `seed 7` Whole/Clay/Bare) on the RTX 3080 serialized via `flock /tmp/telperion-gpu.lock`, inspect every PNG via `read_file`, archive all 38 full-resolution PNGs under `/tmp/telperion-gallery/oak-crown-botanical-silhouette/`, and commit all 5 compact JPEG comparison contact sheets plus `RESULT.md` under `.flow/evidence/oak-crown-botanical-silhouette/`.

## Boundaries

- **In scope:** `crates/telperion-core/presets/oregon-white-oak.values`, `crates/telperion-core/tests/pins/oregon-white-oak.json`, regenerated `src/browser/presets.generated.ts`, Oak-only test baseline updates required by CI, `.flow/specs/oak-crown-botanical-silhouette.md`, `.flow/evidence/oak-crown-botanical-silhouette/`.
- **Out of scope:** Any production generator, material, renderer, FFI, Unreal plugin, Studio app, or other species `.values` file (`crates/telperion-core/src/pipeline/grow/` production code, `crates/telperion-core/src/material/**`, `crates/telperion-materials/**`, `crates/telperion-render/**`, `crates/telperion-ffi/**`, `plugins/unreal/**`, `apps/**`).

## Decision Context

### Baseline Diagnosis (Measured on `b722185ae`)

Visual inspection of `.flow/references/oak-quercus-robur/` (`S1-robur-field-november.jpg`, `S1-robur-old-open-winter.jpg`, `S2-garryana-wheatfield-leaf.jpg`, `S2-robur-rapeseed-leaf.jpg`, `S3-garryana-tortuous-limbs.jpg`, `S5-garryana-leaf-rosettes.jpg`) against baseline RTX 3080 stills reveals four interacting causes in `oregon-white-oak.values`:

1. **Unrelaxed excurrent leader (`apicalControl = 0.53`, `apicalRelax = 0.0`, `tropism = 0.48`, `sympodialAbort = 0.18`):** Produces a straight central flagpole with a pointed spruce-like top (`crown_profile[8..9] = 0.45 / 0.30` at Age 40 `s42`, `0.23 / 0.14` at Age 40 `s7`, `0.31 / 0.20` at Age 80 `s42`) instead of a decurrent broad oak dome.
2. **Low branching readiness and rapid order aging (`branchReadiness = 1.18`, `paStepBranch = 0.315`):** Produces sparse, flat ladder-like limbs (`seed 7` Clay crown ellipse fill = `20.3%` at Age 40 and `34.9%` at Age 80).
3. **Weak lower-bole self-pruning (`crownClearFrac = 0.19`, `crownClearStrength = 0.0`):** Retains solitary ground-grazing lower limbs (`crown_base_m / height_m = 3.2–10.3%` across all 5 specimens).
4. **Wide, lacy outer twigs and undersized blade scale (`twigReachM = 0.78`, `twigPlagiotropy = 0.34`, `/canopy/size = 0.725`, `/canopy/scatter = 30.0`):** Spreads foliage thinly along bare whips instead of clustering sculpted 5-lobed oak leaf rosettes over gnarled outer boughs.

### Final Tuning Results & Verification

Tuned `crates/telperion-core/presets/oregon-white-oak.values` (`iter 465`, 33 total row changes vs `b722185ae`: 27 `/traits/form/*` [21 modified, 5 added, 1 removed], 5 `/canopy/*`, 1 `/element/lobeDepth`) using PR #238's three dormant-at-zero decurrent controls (`apicalRelax = 1.0`, `apicalRelaxHeightM = 11.0`, `sympodialAbort = 0.56`, `sympodialOrderDecay = 0.92`, `crownClearFrac = 0.42`, `crownClearStrength = 12.0`) paired with decurrent oak branching and foliage clustering (`heightScale = 200.0`, `shootMaxM = 1.59`, `apicalControl = 0.35`, `branchReadiness = 1.72`, `paStepBranch = 0.25`, `paAgingRate = 0.004`, `insertionRad = 0.94`, `insertionPaSlope = 0.45`, `lateralPitchHi = -0.1`, `tropism = 0.12`, `tropismHi = 0.05`, `wanderRadPerM = 0.72`, `wanderHi = 1.58`, `acrotonyStart = 0.54`, `limbLift = 0.08`, `fineShootLeafM2 = 0.036`, `twigDroopHi = 0.28`, `twigReachM = 0.64`, `twigPlagiotropy = 0.62`, `twigForkProb = 0.98`, `/canopy/size = 1.32`, `/canopy/scatter = 68.0`, `/canopy/sizeVariation = 0.24`, `/canopy/upward = 0.14`, `/canopy/shootRadius = 0.014`, `/element/lobeDepth = 0.58`, with `lateralAngleTarget` removed to restore its `0.68` default). Zero `/traits/wood/*` physiology rows and zero production generator/renderer files were modified.

- **Key outcome:** Eliminates the central flagpole, pointed apex, and ground-grazing lower limbs across ALL FIVE specimens including `seed 7` (`clear bole 3.2–10.3% -> 20.88–30.69%` unrounded, `W/H = 0.9055–1.4738` unrounded, upper crown band 8 `+74%` to `3.09×`, Clay ellipse optical fill up across all 5 specimens including `2.15×` on `40s7` and `1.48×` on `80s7`), keeps `old_tree::broadleaf_and_synthetic_crowns` green untouched (`14.725 m` skeleton / `15.15 m` wood height at Age 80 `s42`, dead-center inside `[14.175, 17.325] m`), AND **reduces** build time by `20–62%` (`38.5 ms` at Age 40 `s42`, `287.6 ms` at Age 80 `s42`), peak RSS by `2.7–44%`, wood vertices by `9.6–45%`, and RTX 3080 frame time (`2.07 -> 1.90 ms` at Age 40 `s42`, `3.47 -> 3.06 ms` at Age 80 `s42`).
- **Evidence:** `.flow/evidence/oak-crown-botanical-silhouette/RESULT.md` and contact sheets `age40-s42-compare.jpg`, `age40-s7-compare.jpg`, `age40-s13-compare.jpg`, `age80-s42-compare.jpg`, `age80-s7-compare.jpg`. Full-resolution PNGs archived at `/tmp/telperion-gallery/oak-crown-botanical-silhouette/{before,after}/`.
