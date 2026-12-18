---
id: thin-stem-shrub-exfoliation
title: Thin-Stem Fibrous Shrub Bark Exfoliation (4–20 mm Radius)
after: [bark-exfoliation-branch-continuity]
---

## Goal

Show upright peeling fibres on woody shrub canes and retain smooth young shoots.

## Acceptance Criteria

- **R1** With active shedding and mature radius m in (0, 22) mm, fade in between max(1.5, 6 × hi / 22) and hi = max(3, m) mm. Otherwise preserve the exact 6–22 mm response. Let the mature surface through the shoot blend at small radii.
- **R2** Keep one procedural field in materials, unchanged wires, uniforms, geometry, growth and seed variation. Regenerate HLSL and the packaged bark graph. Inspect matching close-ups on RTX Hero, streamed Forest, Studio WebGPU and live UE 5.9 Vulkan.
- **R3** Compare all 12 shipped presets and dormant controls byte for byte. Require median default GPU changes ≤0% on both renderers over five locked ABBA blocks. Keep Wasm ≤1,322,600 bytes and three.js unchanged at 15,973 bytes.
- **R4** Document the parameters. Obtain Piniburger SHIP and green CI. Leave a draft for independent visual QA with [evidence](../evidence/thin-stem-shrub-exfoliation/RESULT.md).

## Decision Context

Main Codex Astra 6.3 high builds by operator request. On e33c4a721 the shared WGSL returned zero at 4 and 6 mm, 0.15625 at 10 mm and 0.31641 at 12 mm in a standalone WebGPU compute probe. The renderer also returned shoot skin before evaluating peel at 4 mm. The host approved raising the mature fraction by the greater of its existing value and peel coverage weighted by one minus smoothstep from 12 to 22 mm of m. Only active wood needs this. Unreal already applies the peel independently and exposes m but no shoot radius. Use the shared 1.5 mm floor. Scots Pine sets m to 12 mm with shedding off.

## Digest

No inferred requirements or open questions. Test the smaller fade on the existing rosemary study, preserve dormant trees and keep presets and growth outside the change.
