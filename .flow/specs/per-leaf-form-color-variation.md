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

## Review decisions

The initial law measured distance from the element origin. That overextended the last leaf of a multi-leaf spray. Compute a local axis and transverse distance on each connected sheet once. The shared template adds four floats per vertex in WebGPU and two UV channels in Unreal. Nothing scales with the number of placements. Rigid shoot sheaths keep their attached scales at the same point. Composite sheets share their placement's seed.

Both shadow programs now call the same local offset and curl functions with the same seed as the corresponding depth and colour programs. Keep the old planar caster and receiver mapping at zero form for compatibility. Existing shadow LOD, sampled placement count and limb sway rules still apply. In particular the light uses a coarser mesh and excludes fast flutter. This establishes parity of the new local deformation, without promising identical light and camera tessellation.

The host approved measuring the full gate against the exact base after seven existing GPU failures reproduced there. Keep all seven tests and limits unchanged and require zero new failures. See the table and isolated log paths in [the result](../evidence/per-leaf-form-color-variation/RESULT.md).

## Friction

All nine entries from 16 December 2026 are closed for this change.

- A minute lost to the baseline blue guard led to the camera correction above and independent gallery capture.
- A temporary disk quota cost one minute. Reusing the staged Unreal binary avoided redundant builds. A short temporary path outside the worktree fixed Chromium socket length and Vite reloads after 30 seconds. These were local setup issues.
- Shell cleanup interrupted two gates after roughly three minutes each. A user service kept the queued command alive. The first run also caught the stale rank count, 478 at the time and 403 after #259.
- Seven base failures cost 399 seconds plus roughly five minutes to reproduce. Retaining a baseline by adapter and revision would shorten future diagnosis.
- Two minutes of Landscape deadline misses led to recording worker counts and isolating the three-worker case. Another minute lost to Unreal timing contention suggests keeping renderer builds out of GPU timing windows.
- A dev server exit during the spruce orbit cost one minute. A fresh server for each suite avoids reusing a stale session.
