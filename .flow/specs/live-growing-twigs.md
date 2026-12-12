---
id: live-growing-twigs
title: Keep foreground twigs through live annual growth
after: [continuous-tree-space-r3]
---

## Goal

The operator saw bare stems during growth. At Creekside on the live base page, Year 6 showed 0 Heroes and 0 uploads at step 1,479.

## Acceptance Criteria

- **R1** Register each sprout immediately. Refine the committed year with full detail. Reject mismatched ages and replace foreground detail with the matching annual mesh without a coarse frame.
- **R2** Keep real fine runs through Year 12 even outside the 16 Hero slots. Preserve mature coarse packing and the 1,100 MiB ceiling.
- **R3** Prove immature Heroes and connected twigs in two live 256-tree growth views. Require zero browser errors, moving p95 ≤17 ms, zero prewarm shadow changes and zero stopped MAD. Pass the requested narrow checks, independent review and clean gate.

## Boundaries

No species rules, shader edits, 1,024-tree captures, push or merge.

## Decision Context

Use the session's committed year and the existing slot pool. Keep showing the previous year while replacement detail is being drawn on its owning worker. The operator selected Main Codex gpt-6.3-astra high for build and review.

## Digest

R1–R3 cover the live valley, growth packing and verification. [Evidence](../evidence/live-growing-twigs/SUMMARY.md). No open questions.

## Friction

Host memory pressure delayed the first build by five minutes. Group jobs in one queue admission. The built-in browser lacked WebGPU, so use headless Vulkan for GPU checks. The cold Vitest setup took 150 seconds to build native helpers. Reuse the local build within this worktree. These are local setup costs.
The final tour first hit its 180 s timeout during concurrent host load. The unchanged test passed after 14½ minutes waiting for an 8 GB queue slot. Schedule an idle window with at least 10 GB available. Shared-readonly reviewers could not open the queue lock. Keep heavy commands on the queued builder and give reviewers read-only access to results. Both are local setup issues.

## Review decisions

Full sapling base curves use the detail packer and the same effective fine radius across promotion. At the final age, even for a Year 12 recruit, restore ordinary base packing. Carry the resident Hero's effective fine radius into the glide. A failed replacement keeps its old slot and GPU row and returns the storage error. Annual replacements share the admission clock and the renderer's frame budget with ordinary promotions. A 2 ms growth packing window left more time for drawing in the live probe.
