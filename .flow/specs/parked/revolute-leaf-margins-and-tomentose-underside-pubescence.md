---
id: revolute-leaf-margins-and-tomentose-underside-pubescence
title: Revolute leaf margins and tomentose underside pubescence
---

---
id: revolute-leaf-margins-and-tomentose-pubescence
title: Revolute leaf margins and tomentose underside pubescence
---

## Goal

Allow leaves to roll their outer edges tightly downward (revolute margins) or upward (involute margins) while keeping a flat or grooved midrib, and independently render dense velvety/hairy (tomentose) epidermal pubescence on the leaf underside alongside a glossy upper cuticle — unlocking Rosemary (*Salvia rosmarinus*), Rhododendron, Oleander, Olive, Silver Poplar, Southern Magnolia, and Sage.

Origin: Codex live MCP authoring audit of Rosemary (`.flow/prospects/rosemary-2026-12-17.md`, citing leaf microscopy DOI `10.1080/11263504.2011.584075` & PROSEA).

## Architecture & Existing Codebase Analysis

Checked against `origin/master` (`85827cfc1`):
- `crates/telperion-core/src/pipeline/foliage/outline.rs::section` (lines 112–121): The flat-blade cross-section is strictly parabolic: `(u * half, p.cup * half * u * u)`. Negative `cup` arches the entire blade uniformly downward rather than rolling only the outer margins (`|u| -> 1`) tightly underneath a flat/grooved upper surface.
- `crates/telperion-materials/src/shaders/material_math.wgsl::leaf_cuticle` (lines 577–581): Currently differentiates front vs back faces (`front: bool`), giving the back face higher roughness (`mix(rough, 1.0, 0.54)`) and lower specular F0 (`0.48 * f0`), **and reduces back-face sheen to `0.35 * sheen_amount`**. There is no velvety/tomentose grazing retro-scatter (hair fuzz / silvery-white underside bloom) independent of upper-surface `cuticleGloss`.
- Any material math addition must live in shared `crates/telperion-materials/src/shaders/material_math.wgsl` (Path B procedural, zero texture files) with byte-synced UE5 HLSL (`TelperionMaterialMath.ush`) and live UE 5.9 verification.

## Proposed Continuous Parameter Surface

Both default `0`, dormant at `0`, zero species branches:
- `/element/marginRoll` (`-1..=1`, default `0`): Continuous outer-margin curl concentrated near `|u| -> 1` (negative = revolute/rolled-under margins as in Rosemary/Rhododendron; positive = involute/inrolled margins). Preserves midrib cross-section and smooth normal continuity.
- `/material/leafBackPubescence` (`0..=1`, default `0`): Continuous tomentose/felted epidermal hair layer on the leaf underside — adds velvety grazing retro-scatter, matte diffuse brightening, and micro-fuzz roughness modulation without dulling upper-surface `cuticleGloss`.

## Acceptance Criteria

- **R1 — Continuous revolute/involute geometry:** Sweep `marginRoll` across `-1, -0.5, -0.1, 0, 0.1, 0.5, 1` with smooth normals, zero self-intersection, and clean LOD nesting in `element.rs`.
- **R2 — Continuous tomentose shading (WGSL + UE5 HLSL parity):** Sweep `leafBackPubescence` from `0` to `1` on leaves with glossy upper `cuticleGloss`; grazing views show velvety silvery-matte undersides while upper faces retain crisp specular cuticle highlights. Live UE 5.9 verification passes.
- **R3 — Botanical proof:** 1024×1024 RTX 3080 close-ups of Rosemary needles/leaves (revolute dark-green glossy top, felted white underside), Rhododendron, and Olive across multiple seeds.
- **R4 — Dormancy & performance:** All shipped presets byte-identical at `0`; `<= 0%` dormant GPU change on Hero and Forest (RTX 3080 ABBA); Wasm under ceiling.

## Boundaries

- **In scope:** Revolute/involute margin geometry in `outline.rs`/`element.rs`, Path B tomentose underside shading in `material_math.wgsl`/`foliage.wgsl`, UE5 HLSL parity, and visual QA.
- **Out of scope:** Physical 3D per-hair geometry, species branches, or texture maps.
