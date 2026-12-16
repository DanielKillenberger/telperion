---
id: per-leaf-form-color-variation
title: Individual blade expansion and chlorophyll response
after: [studio-decoupled-growth-fps]
---

## Goal

Break repeated silhouettes and pigment patches on neighbouring leaves in Studio, forests and Unreal 5.9 without changing growth or instance cost.

## Acceptance Criteria

- **R1** Two continuous material rows control differential blade expansion and chlorophyll response. Check wire, blend, bounded output, monotonic amplitude, deterministic seeds and exact dormancy. Tune shipped leaves, gently for needles.
- **R2** One shared material law varies length, width, midrib sweep, arch, cup, tip twist and margin wave with analytical slopes. Preserve the petiole, packed contact, organ geometry and invariant depth, lit and shadow positions.
- **R3** Use existing seed and sky visibility for warmth, saturation, flush, depth and mottle. Preserve Beer-Lambert transmission. Check CPU, WGSL and generated HLSL.
- **R4** Keep three words per leaf, growth sizes, buffer and draw counts unchanged. Verify both guards, full gate, formatting, package budgets (1,338,000 B Wasm), TypeScript, node, site and 14 Unreal checks.
- **R5** Compare RTX 3080 frame times (target delta below 0.15 ms) and 1024² macro, front and backlit PNGs on oak, maple, beech, birch and spruce for both engines. Record [results](../evidence/per-leaf-form-color-variation/RESULT.md). Require Main Claude code and security review through SHIP and green draft CI.

## Boundaries

No growth, topology, species branches, extra instance data, additional passes or merge.

## Decision Context

The existing blade already curls and has a seeded pair. Reuse both so the controls express variation in tissue development on existing organs. The host chose sky visibility as the common exposure signal because forest and Unreal lack Studio's local mass grid. Existing packed contact tests resolve gaps below 0.5 mm.

## Digest

[inferred] Replay the Unreal camera poses in WebGPU for comparable views. Vary blade expansion and colour across seeds. Check R1–R5 above within the material and renderer boundary. No open design questions.

## QA camera decision

At 98fd21bf the 40° maple macro failed the existing metallic-wash guard. Of 18,373 pixels flagged, 18,367 lay at x ≥ 940 on the cast ground shadow. Raising the view brought blue sky into the predicate and missed the sunlit surface. Keep the exact pose and cluster and use a 24° lens. The verifier, 1.5% threshold, lighting and separate grazing view stay fixed. Re-run the base and change with identical framing.
