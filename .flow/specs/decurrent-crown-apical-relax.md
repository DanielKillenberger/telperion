---
id: decurrent-crown-apical-relax
title: Decurrent crown apical relaxation height, sympodial order decay, and clear-bole strength
after: crown-maturation-and-self-pruning
---

# Decurrent crown apical relaxation height, sympodial order decay, and clear-bole strength

## Context

During `oak-crown-botanical-silhouette` tuning (35+ `/traits/form/*` sweeps), three structural couplings in `crates/telperion-core/src/pipeline/grow/` prevented tall decurrent broadleaves (such as mature Oregon White Oak, English Oak, Elm, and Ash) from achieving both a broad-domed multi-scaffold decurrent crown with a clean `20–30%` clear bole and full `14–17 m` Age-80 stature:

1. **`Traits::matured` (`trait_curves.rs`):** `apical_relax * smoothstep(0.0, self.height_scale, h_tree)` coupled apical relaxation directly to hydraulic `height_scale` (`45–130 m` for tall oaks), applying almost no relaxation at `14–16 m` unless `height_scale` was crushed down (which collapsed mature height).
2. **`build_sink_candidates` (`sinks.rs`):** `p_relay = traits.sympodial_abort * h_ramp * (1.0 - s.pa / mc.relay_pa_max)` applied with equal intensity across every branch order (`0 -> 1 -> 2 -> 3...`), causing exponential relay splitting that starved vertical extension and collapsed Age-80 height to `6–10 m`.
3. **`Traits::clear_be_mult` (`trait_curves.rs`):** Hard-capped lower-bole break-even cost at `1 + 3*u^2 = 4×` at `z = 0`, which could not shed full-sun open-grown lower limbs even at high `crownClearFrac`.

## Requirements

- **R1 — `/traits/form/apicalRelaxHeightM` (continuous, `m`, `Bounds::closed(0.0, 60.0)`, default `0.0`, wire `463`):**
  - In `Traits::matured(h_tree, mc)`: when `apical_relax_height_m > 0.0`, ease `apical_relax` over `smoothstep(0.0, self.apical_relax_height_m, h_tree)` instead of `self.height_scale`; when `0.0`, keep exact `smoothstep(0.0, self.height_scale, h_tree)`.
- **R2 — `/traits/form/sympodialOrderDecay` (continuous, `-`, `Bounds::closed(0.0, 1.0)`, default `0.0`, wire `464`):**
  - In `Traits::relay_prob` (called from `sinks.rs`): when `sympodial_order_decay > 0.0` and `s.order > 0`, multiply `p_relay` by `(1.0 - traits.sympodial_order_decay).powi(o * o)` (`o = i32::from(s.order)`); keep `s.order == 0` untouched so the central trunk leader forks into primary scaffold boughs, keep `s.order == 1` primary boughs vigorous enough to fork into muscular secondary scaffolds, and strongly damp `s.order >= 2` against runaway bush collapse; when `0.0`, remain bit-identical.
- **R3 — `/traits/form/crownClearStrength` (continuous, `-`, `Bounds::closed(0.0, 12.0)`, default `0.0`, wire `465`):**
  - In `Traits::clear_be_mult(z, h_tree, is_main, drive)`: add `self.crown_clear_strength` to the base `3.0` gain (`1.0 + (3.0 + self.crown_clear_strength - 1.2 * f64::from(drive) * self.branch_activity()) * u * u`), collapsing bit-identically to the existing expression at `0.0`.
- **R4 — Proof Tests & Synthetic Tall Decurrent Oak Verification:**
  - All 12 shipped presets keep all 3 new rows at `0.0` and stay bit-identical (zero edits to `.values` or existing pin files).
  - Monotonicity and smoothness tests in `crates/telperion-core/src/pipeline/grow/crown_tests.rs` for each of the 3 parameters.
  - In-memory synthetic tall decurrent oak clone of `OregonWhiteOak` (untouched `/traits/wood/*`) proving Age-80 stature inside `15.75 ± 10%` (`[14.175, 17.325] m`), `crown_base_m / height_m` in `[0.20, 0.35]`, broad-domed upper crown spread, and bounded run count across `seed 42` and `seed 7`, plus single-parameter ablations.
  - 2 RTX 3080 Clay/Bare proof stills inspected visually and recorded in `.flow/evidence/decurrent-crown-apical-relax/RESULT.md`.

## Owned Paths

- `crates/telperion-core/src/blend.rs` (coupled mixed-endpoint blending for `apicalRelaxHeightM`)
- `crates/telperion-core/src/pipeline/grow/{traits_form.rs,traits.rs,trait_curves.rs,sinks.rs,crown_tests.rs}`
- `crates/telperion-core/src/catalogue/tests.rs` (catalogue count `463 -> 466`)
- `crates/telperion-core/src/suite/sweep.rs` (3 dormant rows added to `HELD`)
- `crates/telperion-core/tests/catalogue_identity.rs` (4 identity digests refreshed for wires `463–465`)
- `docs/parameters.md`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts` (regenerated)
- `apps/studio/trees.ts`, `tests/public-library.test.ts` (frozen library entry hydration defaults to `0` and legacy round-trip coverage)
- `.flow/specs/decurrent-crown-apical-relax.md`, `.flow/evidence/decurrent-crown-apical-relax/`

## Decision Context

Built on `feat/decurrent-crown-apical-relax-2` from `d834c24606ed2792fe76289b79782aa819364d16`.

- **Wire and check ranks:** Highest existing wire on `d834c2460` is `462` (`/element/*`), so the three new `/traits/form/*` rows append at wires `463`, `464`, and `465` (`Site::Traits` ranks `40`, `41`, `42`), bringing the catalogue to `466` rows (`0..466`).
- **Coupled mixed-endpoint blending for `apicalRelaxHeightM`:** Because `0.0` falls back to `heightScale`, linear blending from `0.0` to a positive value would jump to near zero at tiny `t`. `apicalRelaxHeightM` uses `Blend::Coupled` and `blend.rs` interpolates each endpoint's effective relaxation height (capped to the row's declared upper bound `60.0 m`) directly in both `families` and `centroid` (permutation-invariant across any ordering of mixed dormant/active weights) while keeping `0.0` when every positive-weight point is `0.0`.
- **Quadratic-order R2 attenuation (`powi(order * order)`):** Visual QA against mature `Quercus robur` / `Q. garryana` winter references showed that linear-exponent `powi(order)` coupled `order == 1` and `order >= 2`: damping `order >= 2` enough to preserve `15 m` stature (`decay >= 0.92`) starved `order == 1` primary scaffolds down to `<= 8%` relay forking, producing straight broom-like limbs. Squaring the exponent (`(1 - decay)^(order^2)`) keeps `order == 0` untouched (`1.0`), lets `order == 1` retain substantial secondary-bough forking (`1 - decay`, e.g. `15%` at `decay = 0.85`), and attenuates `order >= 2` strongly (`(1 - decay)^4`, `< 0.1%` at `0.85`), yielding muscular, repeatedly-forked rounded oak domes (`728` stored runs) at full `15–16 m` stature while remaining 100% bit-identical at `0.0`.
- **Branch-free R3 formula avoids an unclassified clamp site:** `clear_be_mult` computes `let gain = 3.0 + self.crown_clear_strength; 1.0 + (gain - 1.2 * f64::from(drive) * self.branch_activity()) * u * u`. Because `crown_clear_strength >= 0.0`, `drive ∈ [0, 1]`, and `branch_activity ∈ [0, 1]`, the parenthesised term is always `>= 1.8 > 0.0`, IEEE-754 exact (`3.0 + 0.0 == 3.0`) at zero, and introduces no extra `.max(0.0)` site in `docs/generation-limits-inventory.json`.
- **Dormancy and bit-identity:** All 12 shipped presets leave all 3 new fields at `0.0`. Every existing pin in `crown_tests::PINS` (8 presets from `4e2cec761`), the 4 newer presets (`ScotsPine`, `JapaneseMaple`, `WeepingWillow`, `YoshinoCherry`), and `suite::catalogue::pins` pass unchanged.
- **Studio hydration:** `apps/studio/trees.ts` hydrates missing `apicalRelaxHeightM`, `sympodialOrderDecay`, and `crownClearStrength` to `0` on frozen library JSON predating these rows, matching `limbLift` and `apicalRelax`.
- **Evidence:** See [RESULT.md](../evidence/decurrent-crown-apical-relax/RESULT.md) for full Age-80 metrics, single-parameter ablation table, and RTX 3080 Clay/Bare proof stills.

## Digest

| | Criterion | Proof |
|---|---|---|
| R1 | `/traits/form/apicalRelaxHeightM` `[0, 60] m`, dormant at 0 | `crown_tests::decurrent_parameters_act_monotonically_and_smoothly` + coupled blend + R1 ablation (`15.21/16.01 m` vs `17.53/18.35 m` overshoot) |
| R2 | `/traits/form/sympodialOrderDecay` `[0, 1]`, dormant at 0, preserves `order == 0` | `crown_tests::decurrent_parameters_act_monotonically_and_smoothly` + R2 ablation (`15.21/16.01 m` vs `7.29/8.11 m`) |
| R3 | `/traits/form/crownClearStrength` `[0, 12]`, dormant at 0 | `crown_tests::decurrent_parameters_act_monotonically_and_smoothly` + R3 ablation (`28%/29%` vs `19%/15%` clear bole on seeds 42 & 7) |
| R4 | 12-preset bit-identity, synthetic tall decurrent oak (`seeds 42 & 7`), 2 RTX 3080 stills | `crown_tests` + `suite::catalogue::pins` + `RESULT.md` stills |

Out of scope: editing any `.values` preset, retuning shipped species, renderer/FFI/UE5 changes. No open questions.
