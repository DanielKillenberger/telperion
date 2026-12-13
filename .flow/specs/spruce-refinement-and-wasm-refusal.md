---
id: spruce-refinement-and-wasm-refusal
title: Preserve spruce spray density and exercise Wasm refusal after crown refinement
after: [old-tree-creep-and-crown-equilibrium]
---

## Goal

Keep the mature spruce crown in PR #193 compatible with the real twig
supports introduced in PR #188. Keep testing recovery after a genuine
32-bit Wasm allocation failure.

## Acceptance Criteria

- R1. Keep the original 25% limit on density change at ages 8, 25 and 50,
  including the short, unforked case. Reconstruct the pre-thinning count
  within 0.01 spray and preserve packed contact.
- R2. An extreme spruce at seed 42 must report the failing allocation and
  its size. The same engine must then build an ordinary spruce. Keep all
  shipped cases under the existing Wasm memory limit.
- R3. Preserve age-80 checks and the age-250 silhouette. Run both narrow
  suites, package tests, guards, gate and independent re-review through SHIP.

## Boundaries

Limit the change to reduced-detail bearing weights and the refusal fixture.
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

## Digest

Preserve the foliage on existing coarse wood and exercise real memory
pressure. R1 covers contact and counts, R2 covers refusal and recovery,
and R3 covers the mature crown and release checks. The gate passed
package, core, Wasm, Jev and Node. Only the renderer failed. The host
owns the decision to extend scope to the GPU curve shader for the
measured ring discrepancy.
