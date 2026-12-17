---
id: living-shoot-bark
title: Give young shoots visible cortical grain and tapered buds
after: [gpu-twig-quality-parity]
---

## Goal

Daniel saw smooth wires in the matched close-ups. At the same scale a twig should read as living wood on every preset, including those without conspicuous lenticels. Keep the attachment and sweep improvements from the first pass.

## Acceptance Criteria

- R1. In Hero and Forest, resolve longitudinal striations, pore flecks, mottling, scar variation, bump and roughness even at 1 mm radius. Fade frequencies with footprint. Ease into mature bark between 4 and 15 mm. Test on a plain shoot with no lenticels.
- R2. Taper a living tip into its original terminal seat with finite analytic normals. Match the CPU curve and both GPU paths. Preserve sockets, continuations, cuts, fixed export and anchoring. No new species logic, limits, wires or parameters.
- R3. Inspect the same six presets at 1024² in both renderers, socket and tip, bare and leafed. Compare directly to 08c645ca5 and disclose obscured targets. Recheck camera motion.
- R4. Repeat the [original protocol](gpu-twig-quality-parity.md) against eaac34859. No positive median GPU frame p50 delta in any of 14 views. Verify CI on draft #275. The host owns Neon review and independent visual QA.

## Decision Context

Owner requested this follow-up on 17 Dec 2026. Continue using the existing arc, bark distance, transported normal and material. Surface marks are procedural, not additional grown organs. Keep the mature relief and distant coverage paths. Stationary wide tied in the first comparison and has no measured margin. [Evidence](../evidence/living-shoot-bark/RESULT.md).
