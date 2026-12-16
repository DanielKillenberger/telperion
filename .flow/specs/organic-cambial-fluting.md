---
id: organic-cambial-fluting
title: Organic Cambial Fluting and Helical Spiral Grain
after: studio-decoupled-growth-fps
---

## Goal

Retire the rigid pre-botanical periodic cylinder-fluting rows (`/surface/lobes`, `/surface/lobeDepth`, `/surface/twistRate`) that stamped `1 + lobe_depth * cos(lobes * (angle + phase))` uniformly onto every wood ring—including thin upper branches and surface roots, turning Laurelin and Telperion limbs into extruded fluted churro tubes—and replace them with continuous, developmental, seed-driven **organic cambial fluting** (`/surface/cambialFluting`, wire `401`) and **natural helical spiral grain** (`/surface/spiralGrain`, wire `402`).

Baseline RTX 3080 BEFORE captures on `origin/master` (`98fd21bf037c19f80e3716cca3204cd4a945c849`) confirmed the defect directly:
- `before_laurelin_limb_bare.png`, `before_laurelin_limb_clay.png`, `before_telperion_limb_bare.png`, `before_telperion_limb_clay.png`: Laurelin (`H = 28.46 m`, `trunk_r = 0.936 m`) and Telperion (`H = 35.99 m`, `trunk_r = 1.185 m`) both stamp 7 rigid gear-like churro ribs onto every medium and slender crown limb because `section::fluting` forced `mix(smoothstep(0.028, 0.115, r), 1.0, smoothstep(0.075, 0.15, lobe_depth))` toward `1.0` when `lobeDepth = 0.1` + material furrow boost.
- `before_laurelin_trunk_bare.png` / `before_laurelin_trunk_clay.png`: trunks read as machined 7-flute Doric columns, and even thin exposed surface roots carry 7 periodic grooves.

## Botanical Checks (`STRATEGY.md`, "Botanical causes, not sculpted outcomes")

1. **Developmental causes, never geometric outcomes:** Retires the discrete tooth-count knob `/surface/lobes`, periodic amplitude `/surface/lobeDepth`, and rigid turns `/surface/twistRate`. Replaces them with two continuous developmental surface traits: `/surface/cambialFluting ∈ [0, 1]` (secondary cambial sinew propensity) and `/surface/spiralGrain ∈ [-1, 1]` (helical vascular fiber grain index). Zero lobe count knobs, zero species conditionals, zero artificial caps.
2. **Generalize existing organs before adding new mechanisms:** Evaluates organic fluting and spiral grain across the single wood cross-section pipeline (`surface::section` / `surface::build` / `Curve::tessellate` / `curve_emit.wgsl` / `curve_walk.wgsl` / `forest_curve.wgsl`), integrating cleanly with root buttresses (`buttress.rs`), compound stools (`stool.rs`), fork sockets (`samples.rs`), bark grain flow (`coord.y`), and `storageParenchyma`.
3. **Species are propensities, not blueprints:** Cambial ridge phases, harmonic weights, axial swelling phases, and sinuous meander are derived deterministically from the specimen's seed, so different seeds at the same species point express organically distinct musclewood/sinew relief instead of identical clones.

## Acceptance Criteria

- **R1 — Retire cookie-cutter rows cleanly (`catalogue.rs::RETIRED`):** Remove `/surface/lobes`, `/surface/lobeDepth`, and `/surface/twistRate` from `SurfaceParams` and add all three to `catalogue.rs::RETIRED` with replacement messages pointing to `/surface/cambialFluting` and `/surface/spiralGrain`. Any wire JSON or `.values` overlay naming a retired row is refused by name, never silently ignored. Total catalogue rows move from `401` (after `retire-80-dead-legacy-rows` on `origin/master` `1b1effe97`) to `400` (`Site::Surface` ranks contiguous `0..=8`, wires `0..=402` minus retired `13..=15`).
- **R2 — Continuous dormant-at-zero botanical traits (`surface.rs`, `section.rs`):**
  - Add `/surface/cambialFluting` (`0.0..=1.0`, default `0.0`, wire `401`, `reads: [Plan, Expand]`, `group: Bark`, `Dial::Tuned`) and `/surface/spiralGrain` (`-1.0..=1.0`, default `0.0`, wire `402`, `reads: [Expand]`, `group: Bark`, `Dial::Tuned`), with rich botanical `meaning` strings containing `"fluting"`, `"musclewood"`, `"sinew"`, `"spiral grain"`, and `"twisted trunk"` for immediate MCP/Studio dial discovery.
  - **Organic multi-scale fluting:** Synthesize irregular $C^\infty$ vascular sinew from 4 odd angular harmonics ($n \in \{3, 5, 7, 9\}$) with seed-varied phases/weights, incommensurate longitudinal amplitude waxing/waning, gentle sinuous angular meander along `along / height`, and a mean-preserving nonlinear muscle warp (`g(q) = q - 0.24 (q² - 0.14)`, `MAX_FLUTE_AMP = 0.36`) producing broad rounded muscle crests and crisp recessed hollows (never periodic `cos(N·θ)`).
  - **Developmental radius attenuation:** Weight cambial fluting by `cambial_weight(r) = smoothstep(0.06, 0.24, r)` on non-root wood (`0.0` on slender branches and twigs `r <= 6 cm`, smoothly emerging across thickening scaffold boughs, full expression on mature trunks `r >= 24 cm`, and `0.0` on surface root runs).
  - **Natural helical spiral grain:** `phase(along) = 2π · (2.0 · spiral_grain) · (along / height)` turns both cambial flute ridges and bark grain coordinates coherently without seams or backward unwinding on tapered branches.
  - **Exact analytical normals & tessellation bounds:** CPU `Curve::tessellate` and GPU `curve_emit.wgsl` / `forest_curve.wgsl` share exact analytical angular and axial derivatives (including `d(cambial_weight)/ds`) and conservative curvature/twist/lobe bounds (`bend`, `twisting`, `outline`, `lobe`).
- **R3 — Exact dormancy at `0.0` across all 10 non-fluted presets:** Preserve internal material-driven bark furrow relief (`furrow_depth` computed in `Inputs::grown` from `family.material`, non-wire) when `cambialFluting == 0.0 && spiralGrain == 0.0`, so all 10 non-fluted shipped presets (`Ordinary`, `OregonWhiteOak`, `NorwaySpruce`, `ScotsPine`, `JapaneseMaple`, `EuropeanBeech`, `SilverBirch`, `WeepingWillow`, `DatePalm`, `YoshinoCherry`) remain bit-identical to `origin/master` (`98fd21bf0`) at `0.0`.
- **R4 — Zero growth to core hot structs & artifact budgets:** `size_of::<Segment>()`, `SinkCandidate`, `CommittedNewSeg`, and `ForestTreeGpu` (`176` bytes) do not grow. `dist/telperion.wasm` stays well inside its `1,338,000 B` ceiling.
- **R5 — Update Laurelin & Telperion presets, Studio UI, docs & generated tables:** Update `laurelin.values` and `telperion.values` to use continuous `/surface/cambialFluting` and `/surface/spiralGrain`. Update Studio Quick Sculpt (`apps/studio/dials.tsx`), hydration (`apps/studio/trees.ts`), forest wire codec (`forest/wire.rs`, `VERSION = 6`), `docs/parameters.md`, `docs/pipeline.md`, `docs/generation-limits-inventory.json`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts`, `catalogue_identity.rs`, `suite/surface.rs`, and all tests.
- **R6 — Unit tests & full verification suite:** Unit tests verify retired-row refusal by name, 10-preset bit-identical dormancy, radius-weighted attenuation (zero fluting on thin branches, strong organic ridges on thick trunks), longitudinal $C^1$ smoothness and analytical-vs-finite-difference normal parity, seed diversity across seeds, blend/wire round-trip, and CPU/GPU curve parity. Pass `generation_limit_guard`, `compile_size`, `parenchyma_tests`, `basitony_tests`, `--no-default-features --lib`, `cargo fmt --all -- --check`, `npm run build && node scripts/artifact-budgets.mjs`, `npm run typecheck`, `npm test`, and `npm run site:build`.
- **R7 — Cross-family Codex review (`SHIP`) & RTX 3080 BEFORE/AFTER visual proof:** 3-lens code + security review on `Main Codex` (`gpt-6.3-astra`) reaches `<verdict>SHIP</verdict>` with zero open blocking findings. Capture and visually inspect fresh post-`SHIP` `1024×1024` RTX 3080 PNGs in `.flow/evidence/organic-cambial-fluting/raw/` + contact sheets in `.flow/evidence/organic-cambial-fluting/` (Laurelin limb/fork + trunk + whole BEFORE vs AFTER; Telperion limb/fork + trunk + whole BEFORE vs AFTER; musclewood fluting walk `0.0, 0.25, 0.5, 0.75, 1.0`; 4-seed diversity check), then push `feat/organic-cambial-fluting` and open an unmerged Draft PR with 14/14 CI green.

## Boundaries

- **Out of scope:** Modifying any of the 28 literature-cited `/traits/wood/*` physiology rows, changing the 10 non-fluted `.values` presets, or modifying `telperion-core` growth-loop mechanics.

## Decision Context

- **Parameter path placement (`/surface/cambialFluting` & `/surface/spiralGrain`):** Placed in `SurfaceParams` (`/surface/`, group `Bark`, `Dial::Tuned`, stages `[Plan, Expand]` / `[Expand]`) rather than `/traits/wood/` because `AGENTS.md` and `telperion-tune` guard `/traits/wood/*` (28 cited physiology rows, `Dial::Excluded`, `Stage::Grow`, refused without literature citation), whereas cambial fluting and spiral grain are visual surface/bark morphology traits fitted by eye across presets, Studio Quick Sculpt, and MCP dials.
- **Preserving internal `furrow_depth`:** `Inputs::grown` already derived subtle material bark-furrow cross-section relief (`0.0..=0.072`) from `family.material` for furrowed-bark presets (`shoulder_tests.rs`). Keeping `furrow_depth` as an internal non-wire field on `SurfaceInput`/`Curve` ensures all 10 non-fluted presets stay bit-identical when `cambialFluting == 0.0 && spiralGrain == 0.0` while eliminating the retired user-facing rows completely.
- **Zero `ForestTreeGpu` growth:** `ForestTreeGpu` (`176` bytes) keeps exact bit-for-bit `f32` `furrow_depth` in `curve_shape.z` when `cambialFluting == 0.0` (zero quantization on all 10 dormant presets), and when `cambialFluting > 0.0` packs `(((flute_seed & 0x3FFF) << 10) | furrow_q) as f32` into `curve_shape.z` (decoded directly via `u32(...)` without `+ 0.5`, lossless for all 24-bit values including `seed >= 8192` with odd `furrow_q`). Both `TMW1` (`VERSION = 6`) and `TPK1` (`VERSION = 4`) reject older packets.
- **Studio Export `WoodDetail` radial caps (host ruling, 2026-12-16, Option A):** `WoodDetail::Full` (`wood_radial_cap: None` — `mesh::build`, `mesh::rigged`, `mesh::drawn`, `export()`) preserves the 20-side grown floor (`GROWN_MIN_SIDES`) on dormant presets (`100%` bit-identical to `origin/master`). Explicit `WoodDetail::Balanced` (`Some(12)`) and `WoodDetail::Light` (`Some(6)`) caps apply to `ring_segments` (`SurfaceExtra::max_sides`) across all species so Studio Export reduces wood triangles cleanly without the retired `/surface/lobes = 0` workaround (explicitly approved by parent host ruling on `S12`/`I2`).
- **Stale base test fix after merging `origin/master` (`1b1effe97`):** `b8bbb9975` (#259) promoted `/skeleton/bias/supernatural/*` to `reach: "mature", group: "supernatural"` (appearing right after `seed`), which preceded `1b1effe97` (#257) whose `apps/studio/fit/mcp-tools.test.ts:148-149` still hardcoded the pre-#259 group order (`size, advanced, leaves, bark, form, flowers, supernatural, branching`). Updated that assertion to match the actual `GROUPS` order (`size, advanced, supernatural, leaves, bark, form, flowers, branching`) and updated `apps/studio/fit/fit.test.ts` bark group count from `106` to `105` (3 retired bark rows minus 2 added).

## Open Questions

None.

## Digest

- Thesis: Replace rigid periodic `/surface/{lobes,lobeDepth,twistRate}` with continuous, seed-driven, radius-attenuated `/surface/cambialFluting` (wire `401`) and `/surface/spiralGrain` (wire `402`) across CPU and GPU wood pipelines, preserving bit-identical dormancy on all 10 non-fluted presets and eliminating fluted churro tubes on Laurelin and Telperion limbs.

| | Criterion | Proof |
|---|---|---|
| R1, R5 | Retire 3 rows, add 2 rows, presets/UI/docs/wire | `catalogue::tests`, `catalogue_identity`, `parameter_reference`, `npm test`, `site:build` |
| R2, R3 | Organic multi-scale fluting, radius fade, spiral grain, 10-preset bit-identicality | `fluting_tests`, `surface` / `curve` / `tessellate` tests, `render/tests/curve.rs` |
| R4, R6 | Zero struct growth, WASM budget, full local checks | `compile_size`, `generation_limit_guard`, `artifact-budgets.mjs`, `typecheck` |
| R7 | `gpt-6.3-astra` `SHIP` + RTX 3080 BEFORE/AFTER gallery + Draft PR CI | `.flow/evidence/organic-cambial-fluting/RESULT.md`, PR CI 14/14 |

In: `telperion-core` surface/curve/catalogue/presets, `telperion-render` curve/forest shaders & wire, Studio dials/hydration, docs/generated TS, tests, RTX 3080 gallery. Out: `/traits/wood/*` physiology rows, 10 non-fluted presets.
