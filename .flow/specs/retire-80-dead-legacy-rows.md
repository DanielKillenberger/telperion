---
id: retire-80-dead-legacy-rows
title: Retire dead legacy scaffold, radii, and shellDepth parameter rows
after: studio-decoupled-growth-fps
---

## Goal

After migrating the generator to the closed-loop botanical grower (`fn-384` / `0.2.0`), 80 parameter rows under `/skeleton/*`, `/radii/*`, and `/shellDepth` remained in the parameter catalogue marked `"read by no stage of the direct build"` in `docs/parameters.md`. Carrying dead legacy rows bloats the parameter catalogue, Wasm metadata, JSON wire, preset `.values` files, and Studio serialization without affecting any generated tree.

Source-level verification of all 80 candidate rows before editing revealed that **5** of the 72 `/skeleton/*` rows (`/skeleton/bias/supernatural/{enabled,writheAmplitude,writheWavelength,spiralRate,maxWritheMagnitude}`) are **live in production** (`crates/telperion-core/src/pipeline/grow/convert.rs::apply_writhe_bias`, wired via `GrowInput::of`) and had a stale `=> []` stage annotation in `bias.rs`. This spec keeps those 5 rows live (fixing their annotation to `=> [Grow]` and placing them in `Group::Supernatural`) and retires all **75** truly dead legacy rows (`67` `/skeleton/*`, `7` `/radii/*`, and `/shellDepth`), reducing the catalogue from **476 → 401** rows with 100% bit-identical curve, wood, foliage, and flower outputs across all 12 shipped presets.

## Acceptance Criteria

- **R1. Source-verified live vs dead classification (zero live rows retired).**
  - Retire all 75 rows confirmed read by zero production stages: `/shellDepth` (1), `/radii/{forkExponent,lengthTaper,maxTaperExponent,lateralShare,forkBalance,girthHold,girthFall}` (7), and 67 dead `/skeleton/*` rows (`attractors`, `samplingAttemptsPerAttractor`, `step`, all 25 `/skeleton/habit/*`, all 7 `/skeleton/envelope/*`, `/skeleton/bias/{gravitropism,lean}`, `/skeleton/twigs/twig/{length,bearingDiameter}`, all 22 non-anatomy `/skeleton/twigs/*`, and all 6 `/skeleton/growth/*`).
  - Keep all live rows untouched and working: `/skeleton/seed`, `/skeleton/twigs/twig/{diameter,internodeLength,stationsPerInternode}`, `/radii/trunkRadius`, and the 5 live `/skeleton/bias/supernatural/*` rows (stage annotation corrected from `=> []` to `=> [Grow]`, grouped under `Group::Supernatural`).
  - Do not touch `/surface/lobes`, `/surface/lobeDepth`, or `/surface/twistRate` (Phase A).
- **R2. Clean retirement with named `catalogue::RETIRED` refusals.**
  - Remove dead fields, structs (`HabitParams`, `GrowthOverrides`, `GrowthBias`, dead legacy `#[cfg(test)]` space-colonization scaffold modules), preset `.values` lines (170 lines across shipped presets), and stale `docs/generation-limits-inventory.json` entries.
  - Compact surviving wire ranks contiguously (`0..400` across 401 rows) preserving relative wire order.
  - Add crisp prefix/path entries to `catalogue.rs::RETIRED` with segment-boundary prefix matching in `catalogue::retired(path)` so any external JSON (`params::parse`, `params::overlay`) or `.values` file (`presets::values::read`) naming any retired row or group receives a clear named refusal rather than being silently ignored.
  - Hydrate frozen pre-retirement Public Library entries in `apps/studio/trees.ts::hydrate` by stripping only the exact known retired keys before validation, while `library/schema.ts::validateFamily` continues to refuse any new submission naming a retired key.
- **R3. Regenerated reference docs, TS bindings, and Wasm size reduction.**
  - Regenerate `docs/parameters.md`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts`, and `dist/telperion.wasm`.
  - Record exact `dist/telperion.wasm` byte reduction (`1,230,981` → `1,215,396` bytes, `-15,585` bytes).
- **R4. 100% bit-identical outputs across all 12 shipped presets.**
  - Automated integration test `crates/telperion-core/tests/retire_bit_identity.rs` pins pre-retirement (`98fd21bf`) FNV-1a hashes of `curve`, `wood`, `foliage`, and flower `organ` outputs for all 12 shipped presets and proves 100% bit-for-bit equality after retirement.
- **R5. Audit trail and Phase C parked spec recorded in repo.**
  - `.flow/evidence/retire-80-dead-legacy-rows/AUDIT.md` records the complete botanical parameter audit (Buckets 1–4) and exact row count reduction (`476 → 401`).
  - `.flow/specs/parked/continuous-botanical-flowering-and-legacy-canopy-cleanup.md` records the Phase C follow-up plan.

## Decision Context

- **Keeping `/skeleton/bias/supernatural/*` (5 rows) live:** `pipeline/grow/convert.rs::apply_writhe_bias` reads all five fields on every grown tree conversion when `enabled` is true (`GrowInput::of` in `pipeline/input.rs`, tested by `pipeline/grow/tests.rs` and `mesh_pick_tests.rs`). Its `=> []` annotation in `bias.rs` was stale metadata from before `apply_writhe_bias` was ported into `convert.rs`. Keeping these 5 rows live and updating their annotation to `=> [Grow]` preserves the supernatural bias field mandated by `AGENTS.md`.
- **Migrating `capability::derived` (`tiered-secondary`):** `capability.rs` previously inspected dead `skeleton.habit.rise_secondary < 0.0`. Replaced with live `traits.form.twig_droop_hi >= 1.5`, which matches the hanging/tiered secondary habit of `norway-spruce` (`2.15`), `silver-birch` (`3.4`), `weeping-willow` (`4.6`), and `laurelin` (`2.3`) while staying false on `oregon-white-oak` (`0.28`) and `european-beech` (`0.28`), preserving every existing capability test.
- **Retiring dead `#[cfg(test)]` scaffold modules alongside their 75 parameters:** The pre-0.2.0 space-colonization scaffold (`branching/{limbs,local,scaffold,specimen}`, `colonization`, `radius::{solve,hold}`) existed solely under `#[cfg(test)]` and could not compile once its 75 parameters were removed. All live-stage tests in `src/suite/` (`field_plan`, `rosette`, `skirt`, `leaf_bases`, `leaf_base_lattice`, `organs`, `limb_clumping`, `twig_extent`, `sweep`, `species`, `mesh`, `geometry_benchmark`, `generation_limits`) were preserved and migrated to the production closed-loop grower.

## Evidence

- `.flow/evidence/retire-80-dead-legacy-rows/AUDIT.md` — full 476-row botanical parameter audit (Buckets 1–4), exact before/after counts, bit-identity hashes, and Wasm byte delta.
- `crates/telperion-core/tests/retire_bit_identity.rs` — automated 12-preset bit-identity test (curve, wood, foliage, flowers).
