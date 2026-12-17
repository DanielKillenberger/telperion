---
id: fused-tubular-and-bilateral-corolla-zygomorphic-flowers
title: Fused tubular and bilateral corolla (zygomorphic flowers)
---

## Goal

Extend Telperion's flower mesh generator so blossoms are no longer limited to radially symmetric, free-petalled flowers. Through continuous developmental parameters (dormant at zero, zero species branches), allow adjacent petal bases to fuse into a continuous corolla tube and open with bilateral two-lipped symmetry (zygomorphy) — unlocking Rosemary (*Salvia rosmarinus*), Sage, Lavender, Jacaranda, Catalpa, Royal Empress (*Paulownia*), Trumpet Trees (*Tabebuia* / *Handroanthus*), Wisteria, Black Locust, Redbud, and Orchid Trees (*Bauhinia*).

Origin: Codex live MCP authoring audit of Rosemary (`.flow/prospects/rosemary-2026-12-17.md`, citing PROSEA & HortFlora).

## Architecture & Existing Codebase Analysis

Checked against `origin/master` (`85827cfc1`):
- `crates/telperion-core/src/pipeline/foliage/bloom.rs::element(p)` (lines 107–148): Currently generates a single symmetric `petal` via `super::element::blade(...)` (4 axial × 2 cross segments) and stamps `j in 0..count` identical copies around `+Y` at uniform azimuth `TAU * j / p.petals`, uniform opening angle `p.open`, and uniform scale (except the fractional last petal).
- **Pure CPU element geometry:** Fused corolla tubes and bilateral lip shaping live entirely inside `bloom.rs::element(p)` and `bloom_params.rs`. Existing Hero, Forest, Wasm, FFI, and UE5 foliage/petal pipelines already render arbitrary flower `Element` meshes with zero shader, draw-call, or UE5 changes required.
- Note on petal shading: `foliage.wgsl` + `material_math.wgsl` petal micro-texture (PR #279, already merged) reads radial/axial petal coordinates from `e.coords`; welded tube seams must preserve smooth, continuous UV/normals across fused junctions without hard creases or inverted winding.

## Proposed Continuous Parameter Surface

All parameters sit under `/bloom` (wire-allocated at build time), default `0`, and are strictly dormant at `0`:
- `/bloom/corollaFusion` (`0..=1`, default `0`): Continuous share of petal length from the receptacle over which adjacent petal basal margins weld into a closed tubular corolla. At `0`, petals remain completely free (byte-identical to current meshes).
- `/bloom/bilateralSymmetry` (`0..=1`, default `0`): Continuous shift from radial symmetry to dorsoventral bilateral (two-lipped / zygomorphic) symmetry around the floral axis — differentiating upper-lip vs lower-lip opening angle, flare, and lip posture smoothly as a function of azimuth around the axis (using gravity/world-up or floret orientation so the lower lip hangs downward).
- `/bloom/lowerLipScale` (`-0.5..=1.5`, default `0`): Signed continuous length/width emphasis of the lower lip relative to the upper lip when bilateral symmetry is active (dormant at `0`).

## Acceptance Criteria

- **R1 — Continuous fusion & zygomorphy:** Sweep `corollaFusion` and `bilateralSymmetry` independently across `0, 0.05, 0.25, 0.5, 0.75, 1.0` with no discrete jump, no open slit or self-intersection along the fused tube, and manifold consistent normals/winding.
- **R2 — Botanical proof:** Render 1024×1024 RTX 3080 front, side, and crown close-ups of five-lobed bilabiate Rosemary (fused tube, two upright upper lobes, three spreading lower lobes with larger central lobe, two protruding stamens), tubular Jacaranda/Catalpa trumpet blossoms, and papilionaceous Wisteria/Redbud across multiple seeds.
- **R3 — Zero shader / renderer / draw-call cost:** No new draw calls, no shader changes, and Hero/Forest visual parity verified.
- **R4 — Dormancy & performance:** At zero, all existing flowering presets (Yoshino, Telperion, Laurelin) and all ordinary controls remain byte-identical; `<= 0%` dormant GPU change on Hero and Forest (RTX 3080 ABBA); Wasm stays under `scripts/artifact-budgets.json` ceiling.

## Boundaries

- **In scope:** Continuous corolla tube fusion, bilateral upper/lower lip opening and scale modulation in `bloom.rs` + `bloom_params.rs`, LOD level nesting, Wasm/preset metadata, and multi-species botanical proof.
- **Out of scope:** Species branches, nectar spurs as separate branching organs, new shipped catalogue presets, or shader changes.

## Decision Context

Daniel authorised building the parked spec on 17 Dec 2026. The host selected Main Codex gpt-6.3-astra for CPU geometry and Piniburger Gemini for review. The floret's local +X is ventral. Lower lip emphasis acts through bilateral symmetry. Each parameter changes a developmental proportion within the existing petal organ. Bearing nodes, flowering draws, opening time and seed variation stay with the existing grower.

[Evidence](../../evidence/fused-tubular-and-bilateral-corolla/RESULT.md)

## Digest

No inferred requirements. R1 checks continuous shared geometry, R2 three botanical forms, R3 the existing rendering paths and R4 dormant cost and compatibility. No species branches, new presets or renderer changes. No open design questions.
