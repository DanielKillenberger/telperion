---
id: organic-sympodial-twigs
title: Organic sympodial twigs with natural nodal curvature and woody taper
after: [smooth-organic-twigs]
---

## Goal

Replace ruler-straight `0.36 m` wire-like carried twigs and single-segment secondary needles in `crates/telperion-core/src/pipeline/grow/twigs.rs` with living, organically curved sympodial woody shoots across all shipped species — eliminating the stiff straight-wire / needle-brush look in close-up `Bare` and `Whole` views while keeping coarse LOD unchanged, spatial contact exact (`< 0.5 mm`), and wood memory tightly bounded.

## Acceptance Criteria

- **R1 — Shorter acropetal internodes & smooth organic curvature (`twigs.rs`):**
  - Replace the fixed `0.36 m` step length and hardcoded `clamp(2, 4)` step ceiling with adaptive, trait-driven internode stepping (`0.175 + 0.075 * reach_extra + 0.155 * evergreen`) and botanical acropetal internode shortening (`acropetal = 0.48 * (1 - evergreen)` on `>= 3`-step primaries, `0.28 * (1 - evergreen)` on 2-step primaries, and `0.26 * (1 - evergreen)` on multi-step secondary sub-twigs) so mature deciduous primaries carry 3–4 curved internodes with lively outer tips and deciduous secondary sub-twigs (`>= 0.16 m`) curve across `>= 2` segments instead of sticking out as 1-segment straight needles — while keeping coarse LOD collapse at `twig_reach_m >= 0.36 m` and `floor > r0` unchanged.
  - Introduce continuous, parameter-driven `ShootMotion` steering (zero species branches, zero new catalogue parameters): coherent lateral arch + eye-level vertical S-wave undulation, alternating/spiral sympodial nodal zig-zag around the curving spine (driven by `phyllotaxis_rad`, `sympodial_abort`, `wander`, and `planarity`), sunlit `sky_deficit`-bounded phototropic tip lift on non-weeping broadleaves, silky undulating catenary droop on high-droop weeping shoots, unilateral fork recoil, and natural fork angle variation with conserved expected fork density.
  - Retain the `18°` per-node maximum (`BEND_FROM`) with compact C¹ cubic filleting (`BEND_MOST = 0.18`), so bud nodes under `18°` inflect crisply across short internodes while every harder turn rounds smoothly without polygonal kinks or shortened bearing spans.
  - Apply progressive shoot-to-bud taper with collar flare and pipe-model girth step-down past forks, never thickening outward or thinning below the living shoot radius.
  - Keep every twig rooted to its bearer and every leaf/spray seated on the exact curved twig centerline (`< 0.5 mm` gap across all catalogue presets at both `floor = 0.0` and `floor = 0.014`).
- **R2 — Quantitative & cross-species verification (`crates/telperion-core/tests/organic_twigs.rs`):**
  - Verify non-zero mid-shoot organic bow, multi-segment secondary sub-twigs (`>= 50%` on Maple, Oak, and Beech), and bounded natural tortuosity across Japanese Maple, Oregon White Oak, Silver Birch, European Beech, Weeping Willow, and Norway Spruce with zero joint/cubic turns over `18°` and no corkscrewing.
  - Verify zero twig-to-bearer or leaf-to-twig spatial contact detachment (`< 0.5 mm`).
  - Verify bounded wood vertex, triangle, and curve-point footprint at both full detail (`floor = 0.0`) and coarse LOD (`floor = 0.014`) across all six species.
  - Verify bit-exact deterministic seeded output.
  - Pass `generation_limit_guard`, `compile_size`, `telperion-core --lib`, `telperion-core --tests`, `telperion-core --no-default-features`, `telperion-wasm`, and Wasm artifact budgets (`npm run build && node scripts/artifact-budgets.mjs`).
- **R3 — Real GPU close-up visual proof:**
  - Capture matched before (`d834c2460`) and after Studio Daylight close-up and whole-tree stills (`Bare` and `Whole`) on the local RTX 3080 across Japanese Maple, Oregon White Oak, Silver Birch, European Beech, and Weeping Willow.
  - Inspect every captured PNG directly, store full-resolution before/after PNGs in `/tmp/telperion-gallery/organic-sympodial-twigs/`, and commit compact JPEG comparison contact sheets plus `RESULT.md` under `.flow/evidence/organic-sympodial-twigs/`.

## Boundaries

- Strictly scoped to `telperion-core` twig geometry (`crates/telperion-core/src/pipeline/grow/twigs.rs`), twig tests (`crates/telperion-core/tests/organic_twigs.rs`, plus a 1-ULP `f32` tolerance fix in `crates/telperion-core/src/pipeline/grow/attachment_tests.rs`), `docs/generation-limits-inventory.json` (for `generation_limit_guard`), `.flow/specs/organic-sympodial-twigs.md`, and `.flow/evidence/organic-sympodial-twigs/`.
- Do not modify `crates/telperion-core/presets/**`, `crates/telperion-core/src/material/**`, `crates/telperion-render/**`, `crates/telperion-ffi/**`, `plugins/unreal/**`, or `apps/**`.
- Do not modify `crates/telperion-core/tests/pins/oregon-white-oak.json` (owned by sibling `oak-crown-botanical-silhouette`) unless CI requires it.
- GPU 8-slot twig brush-flex and secondary whip shaders are deferred to a follow-up PR after `core-unified-path-b-materials` lands.
- Zero species branches and zero new catalogue parameters or wire-rank changes.

## Decision Context

- **Why a separate curving spine + alternating sympodial offset:** Applying alternating `±α` kicks cumulatively to `dir` cancels back to `0°` every second step, leaving Maple, Oak, and Beech visually straight (`~6 mm` offset over `70 cm`). Separating a smoothly curving `spine` heading (coherent sweep + vertical S-wave + phototropic tip lift / catenary droop + accumulating wander + fork recoil) from the per-node alternating/spiral sympodial deflection around `spine` increased median mid-shoot bow ratio by **2.67×** on Japanese Maple (`0.0467 → 0.1246`), **2.79×** on Oregon White Oak (`0.0386 → 0.1076`), and **2.52×** on European Beech (`0.0321 → 0.0809`), while keeping tortuosity natural (`1.106–1.145`) and max joint turn at `18.0°` (`5.9°` max cubic eighth).
- **Why botanical acropetal shortening + multi-segment secondary sub-twigs were essential (visual proof):** An intermediate `0.22 m` floored step tuning passed all tests and raised 3D primary bow, but inspecting the rendered RTX 3080 close-ups revealed that Maple, Oak, and Beech still read as straight 2-stick V-wires and 1-segment sewing-needle side shoots (`sub_steps = 1`). Switching to `~0.175 m` broadleaf steps with exact-sum symmetric acropetal shortening (sturdier proximal internodes `~0.23–0.27 m` that satisfy conifer `allocate_conifer_spans` continuity across `section_roundness 0.49 → 0.51`, tapering to nimble `~0.08–0.13 m` distal tips) plus `>= 2` curved steps on deciduous sub-twigs `>= 0.16 m` eliminated the needle/wire look across every species.
- **Why vertical S-wave undulation stays active on planar sprays without monotonic upward drift:** On high-planarity species (`twigPlagiotropy = 0.84–0.92`, Beech and Japanese Maple), purely horizontal zig-zag is foreshortened ~7× from eye-level cameras. Using a sinusoidal vertical S-wave (`0.32 + 0.74 * wave`) plus `sky_deficit`-bounded phototropic tip lift (`spine[2] < 0.32`) gives visible eye-level organic brushwork without pushing already-ascending young pruned shoots vertically past `0.75 * height`.
- **Why `BEND_FROM = 18°` and `BEND_MOST = 0.18`:** Keeping C¹ cubic filleting at `> 18°` preserves crisp, woody bud-node inflections at `10°–18°` without merging multi-segment shoots into single runs (keeping `coarse_detail_keeps_the_crown_with_a_share_of_its_parts` green and wood vertex counts tight) while still rounding every hard bend smoothly (`max_joint <= 18.0°`, `max_eighth <= 5.9°`) and preserving `0.00000 mm` spray contact.
- **Why `first_weight` scales inversely with droop (`1 / (1 + droop / 1.10)` floored by `evergreen`):** On baseline `d834c2460`, short 2-step Oak/Maple/Beech primaries carried `first_weight = 1.0`. Keeping non-weeping proximal internodes clothed inversely with droop preserves continuous foliage density across `section_roundness` walks (`0.0 → 1.0`) while leaving weeping Birch and Willow whips lightly clothed near the bough collar.
- **Why `attachment_tests.rs` tolerance accounts for `f32` ULP:** `Instances::source_prefix` is quantized to `f32`; at `423,048` instances on Norway Spruce, 1 ULP of `f32` rounding produces `~0.013–0.05` error in `thinned.len() / f64::from(source_prefix)`, exceeding the previous hardcoded `0.01` threshold on 12 of 15 consecutive counts. Using `coarse * f64::from(f32::EPSILON) + 0.01` keeps the exact prefix-identity contract without false positives from `f32` quantization.
- **Coarse LOD invariant:** `COARSE_COLLAPSE_REACH = 0.36 m` keeps coarse (`floor = 0.014`) curve points **100% unchanged (+0.0%)** across all six hero species.
