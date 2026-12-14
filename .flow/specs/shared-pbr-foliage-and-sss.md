---
id: shared-pbr-foliage-and-sss
title: Give leaves, needles and petals depth and two-sided cuticle light
after: [continuous-tree-space-fidelity]
---

## Goal

Make botanical detail legible in backlight and give both sides of foliage a distinct response to sun and sky in Studio and Forest.

## Acceptance Criteria

- R1. Resolve tapering midrib, curved secondary veins, reticulated cells, pigment, margin and optical depth at 512 and 1024. Grade needle and petal thickness smoothly.
- R2. Share dual-lobe GGX between draws. Resolve wax on upper faces, softer lower faces and silk on petals. Filter relief with the moving surface.
- R3. Use thickness, solar visibility and crown depth for luminous blades and dark veins, preserving the material's pigment.
- R4. Inspect locked RTX 3080 1080p pairs for oak, cherry, maple and beech. Keep Studio GPU median delta below 0.5 ms. Run named Rust, shader, package and Node checks.

## Boundaries

Existing material parameters only. No preset branches, new bindings, generator, bark or atlas layout changes. Draft only.

## Decision Context

The existing canopy helper has two GGX lobes but gates sun glints to the front. Use it for both faces. The organ uniform arrives only at draw time and shares the blade atlas. The host approved analytic radial petal depth and silk there to keep leaf detail off flowers. Use native Studio renderer timestamps and focused local checks with full coverage in CI, as directed by the host. The operator assigned Main Codex for implementation and Main Claude for independent review.

[Measurements and inspected comparisons](../evidence/shared-pbr-foliage-and-sss/RESULT.md)

## Friction

The local memory queue held the final renders for two minutes and focused checks for 3½ minutes during parallel Wasm builds. One preliminary timing run was contended. Staggering measurements and builds addresses this local scheduling issue. Retain the exclusive GPU lock and timing validity check.
