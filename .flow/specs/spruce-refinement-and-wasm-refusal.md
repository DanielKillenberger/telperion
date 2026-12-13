---
id: spruce-refinement-and-wasm-refusal
title: Preserve spruce spray density and exercise Wasm refusal after crown refinement
after: [old-tree-creep-and-crown-equilibrium]
---

## Goal

Keep the mature spruce crown in PR #193 compatible with the real twig
supports introduced in PR #188. Keep testing recovery after a genuine
32-bit Wasm allocation failure. Match the CPU ring counts when drawing
nearly vertical wood on the GPU.

## Acceptance Criteria

- R1. Keep the original 25% limit on density change at ages 8, 25 and 50,
  including the short, unforked case. Reconstruct the pre-thinning count
  within 0.01 spray and preserve packed contact.
- R2. An extreme spruce at seed 42 must report the failing allocation and
  its size. The same engine must then build an ordinary spruce. Keep all
  shipped cases under the existing Wasm memory limit.
- R3. Preserve age-80 checks and the age-250 silhouette. Run both narrow
  suites, package tests, guards, gate and independent re-review through SHIP.
- R4. Keep the same camera, error budget, CPU calculation and test
  tolerances. The GPU must draw the same six sides as the reference
  on the near-vertical trunk ring at 40 × 30 and scale 4.

## Boundaries

Limit the change to reduced-detail bearing weights, the refusal fixture
and the GPU ring subdivision decision in `curve_walk.wgsl`.
Keep all assertions, preset values, growth, full-detail geometry and
allocation checks intact. Leave the branch local.

## Decision Context

The host requested this follow-up on the same unmerged branch after
rebasing onto d7240dce0. On d6005ab6e the existing density test failed
at age 50 and the extreme age-70 tree built in Wasm.
[Measurements](../evidence/spruce-refinement-and-wasm-refusal/RESULT.md)
separate the effect of losing fork supports from foliage thinning.

Age alone did not predict peak Wasm memory. Age 250 used fewer bytes
than age 70. The extreme fixture now uses age 80 and lower apical
control to keep laterals productive. The same engine recovers after
the allocation fails.

After the first gate identified a GPU discrepancy, the host approved
testing the oval contribution separately before adding it to one in
the shader. This preserves the CPU curvature bound even when the sum
rounds to one in f32. The existing coarse-view test reproduced the
failure independently.

Review round 5 identified S4 on a still smaller tilt. A two-ring GPU case
reproduced the inverse discrepancy. At one f32 epsilon of tilt, the
computed oval contribution is too small to change the CPU sum.
At twice that tilt, it changes the sum. The shader needs the same
round-to-nearest boundary as the CPU when deciding whether the
curvature bound applies.

## Friction

On 13 Dec, two inline Node probes lost stdin through the local queue
wrapper. Passing the probe by argument took ten seconds. The native
render waited about twenty seconds for a Cargo build lock. Sequence
builds that share a target. Both are local workflow issues.

## Review

The returning Main Codex reviewer inspected all three lenses on the
rebased range. The read-only sandbox could not acquire the queue lock,
so the review was static and the builder ran the queued checks.
The reviewer flagged a pre-existing reference to age 118 in
`docs/native-entry.md` as informational. The fixture previously used 70.

Flow-Review: f7639af7bd05d3f72fbfd20f197f0c0aae867148 SHIP round=4 by=openai/gpt-6.3-astra family=same lenses=1/1 declined=-

Flow-Review: e5e17fb1df2591aa5bc15811f4b855d365180dfa NEEDS_WORK round=5 by=openai/gpt-6.3-astra family=same lenses=1/1 declined=-

Flow-Review: 8af56a470ac370bc4714846a6583153a8117d298 SHIP round=6 by=openai/gpt-6.3-astra family=same lenses=1/1 declined=-

Round 6 verified S4 and confirmed S1–S3 remain resolved. Both guards
and the full local gate passed on the reviewed code. The reviewer's
queue lock was still read-only.

## Digest

Preserve the foliage on existing coarse wood and exercise real memory
pressure. R1 covers contact and counts, R2 covers refusal and recovery,
R3 covers the mature crown and release checks, and R4 covers parity
on the GPU. No open questions.
