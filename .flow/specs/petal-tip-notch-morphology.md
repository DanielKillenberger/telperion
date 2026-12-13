---
id: petal-tip-notch-morphology
title: Petal-tip notch morphology for notched blossoms
tracker:
  id: "I_kwDOUOf8Ws8AAAABoFuzqQ"
  identifier: "#214"
  url: "https://github.com/DanielKillenberger/telperion/issues/214"
  snapshot: "sha256:8f69e7c34373972cfa3edc624178b4c5237eadb4af4ffdc6383b5aa582e8f2a2"
---

# Petal-tip notch morphology for notched blossoms

## Context
Filed via Telperion's Proof-of-Unreachability MCP workflow as **GitHub Issue #214** (`[engine-gap] Yoshino cherry (Prunus × yedoensis ‘Somei-yoshino’): Rounded petal tips with a shallow central notch`).

In `crates/telperion-core/src/pipeline/foliage/bloom.rs:95-115`, `element(p: &BloomParams)` builds each petal via `build_element(ElementParams { ..., tip_sharpness: 1.0, lobe_count: 0, lobe_depth: 0.0, axial_segments: 4, cross_segments: 2, card: false })`. No parameter in `/bloom` can form two rounded shoulders around a shallow recessed central cleft at the petal tip (characteristic of Yoshino cherry and other *Prunus* / emarginate blossoms): moving `/bloom/petalWidest` up to `0.95` only shifts the widest point while the tip still converges to a single point.

## Requirements
- **R1 — Continuous `/bloom/petalNotch` (dormant at 0):**
  - Add a continuous `/bloom/petalNotch` parameter in `crates/telperion-core/src/pipeline/foliage/bloom_params.rs` (share of petal length in `Bounds::closed(0.0, 0.5)`, default `0.0`, `[Plan]` stage, exposed in the `FLOWERS` dial group, `docs/parameters.md`, and `src/browser/parameters.generated.ts`).
  - When `petalNotch == 0.0`, `bloom::element(p)` and every shipped preset (including flowering beech / Telperion / Laurelin) produce **byte-identical** petal geometry, vertex/index counts, and LOD levels.
  - When `petalNotch > 0.0`, shape the petal tip smoothly into two rounded shoulders flanking a recessed central cleft of depth `petalNotch * petal_length` in the shared petal mesh builder (using sufficient transverse/axial resolution when active to read cleanly as two rounded shoulders and a central notch without introducing any species branch or affecting leaf geometry).
- **R2 — Whole-tree LOD & triangle budget discipline:**
  - Verify coarse LOD levels drop fine notch detail cleanly at whole-tree distance so whole-tree triangle count stays bounded and smooth without pops across LOD transitions.
- **R3 — Verification & Proof:**
  - Unit tests in `crates/telperion-core` verifying:
    1. Byte-identical petal mesh and LODs at `petalNotch == 0.0`.
    2. Continuous monotonic indentation across a sweep (`0.0`, `0.05`, `0.15`, `0.30`): center-tip axial coordinate sits strictly behind the two left/right shoulder peaks by the expected notch depth, with smooth non-degenerate normals and valid winding (`e.validate()`).
    3. Bounds checks (`< 0.0` and `> 0.5` refused by name).
    4. Triangle-count comparison across LOD levels at fine vs coarse deviation.
  - Visual close-up verification of a 5-petal blossom with `petalNotch > 0` (Yoshino cherry configuration from Issue #214) if GPU is available on the build machine, otherwise geometric outline/CPU check recorded clearly in evidence.
  - Pass both sub-second guards (`generation_limit_guard`, `compile_size`), Wasm/package budgets, cross-family review to `SHIP`, and CI.
  - Open an unmerged **Draft PR** referencing `Closes #214` (do NOT merge).

## Owned paths
- `crates/telperion-core/src/pipeline/foliage/bloom.rs`
- `crates/telperion-core/src/pipeline/foliage/bloom_params.rs`
- Shared petal/element outline helpers under `crates/telperion-core/src/pipeline/foliage/`
- `docs/parameters.md`, `src/browser/parameters.generated.ts` (regenerated)

## Decision Context

The host approved refining only the last two petal triangles. The coarse
levels use the single point with a displacement bound. The catalogue and
preset-walk tests count the new row, and the Wasm build regenerates browser
preset values alongside the two references. Main Codex built the supplied
design. Main Claude reviews it independently.

The tracker bridge was inactive. GitHub supplied #214 directly and the
Flow body hash records that snapshot. See the [CPU outline and checks](../evidence/petal-tip-notch-morphology/RESULT.md).

## Digest

No inferred requirements. A continuous flower dial splits a pointed tip
into two shoulders. R1 preserves the eight preset meshes at zero, R2
checks projected cost, and R3 covers geometry, bounds, packaging, review
and CI. Leaves, renderer and species values stay unchanged. No open
design questions.

## Friction

13 Dec 2026. The catalogue unit filter missed the separate identity
integration test. CI exposed the stale digests about two minutes later.
Run the named catalogue_identity test with the reference generator on
future row additions. The package job also measured growth from before
#212, which the PR records in Decisions.
