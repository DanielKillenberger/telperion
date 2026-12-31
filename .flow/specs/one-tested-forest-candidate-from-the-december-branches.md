---
id: one-tested-forest-candidate-from-the-december-branches
title: One tested forest candidate from the December branches
---

## Goal

Recover the useful unmerged work without restarting workers. Own integration for the host.

## Acceptance Criteria

- R1 Reconcile 68085a937 against 81c67123f and open PRs #589 #594 #600 #607 #612–618 #550 #566 #574. Record each exact head, superseded or distinct hunks, tests, exclusions and dependency order. Preserve latest fixes and isolate unrelated work. Ship a coherent independently testable forest change with no duplicate application.
- R2 [inferred verification] Coordinate with #515 owner. First deliver the lighting, memory and motion base including 9d92e07d2 and relevant vegetation fixes. Report conflicts before folding unrelated botany into it. Verify near and far, motion, lighting, memory and timing beside master. Record remaining integration steps.

## Boundaries

Only this outcome. Keep old workers stopped and their worktrees untouched. Preserve the single botanical pipeline. No release or deployment by builders.

## Decision Context

Daniel approved the parallel launch plan 31 Dec 2026. Astra builds, Opus performs independent QA. No code review. Keep evidence under the spec ID. Host owns design and integration decisions.

## Open Questions

None before starting. Escalate product choices to host.

## Integration record

[Inferred] R2 measures the three renderer stages separately so the cost
of the new ground plants can be distinguished from streamed trees.
The host assigned the shared renderer to this branch and kept the creek,
botany, selective foliage, materials and README with their own owners.

| Stage | Included | Left separate |
|---|---|---|
| 2864296cc | Crown fill, shared sky, depth, moving edges and near shadow | Rejected twig composite, stalled loader and shifted-reference analysis |
| 4cba3c0d9 | Trunk and leaf transitions | Joint placement and growth |
| 58ccb1b1f | Curved blades, ferns and stones | Creek adaptation and parked limb proposal |

R1 ownership, tests, source heads and outstanding work, plus R2
measurements and their limits, are in the
[comparison](../evidence/one-tested-forest-candidate-from-the-december-branches/RESULT.md).
Opus 5.6 passed intermediate R2 on
`5b0b865de82962ede1ed232ef746ec171a4d576c` before master integration.
The host accepted +39.34 MiB at this stage for the fern improvement
and lower measured flicker. The desktop timeout, skipped frames, higher
CPU cost and uncertainty about lasting pops remain. No release claim.
Daniel waived code review. No old branch was retired.

## Friction

On 31 Dec 2026 the host settled six reports.

- Dynamic Wasm log redirects cost 15 s. Use literal log paths.
- Possible GPU overlap cost a 2 min 20 s rehearsal and a wait until
  01:49. Reserve an exclusive GPU window.
- CPU contention during that window stretched master load from 50 to
  116 s. Reserve CPU separately and isolate floor cost from arrivals.
- Cargo spent 5 s rejecting a standalone target. Use
  `cargo test --profile ci -p telperion-render --test all -- canopy_terms`.
- The shell guard refused a dynamic move, costing 5 s. Use literal
  paths with `git mv`.
- The 180 s readiness timeout gave no growth counters. Keep the
  deadline. The separate spec `a-landscape-timeout-reports-growth-progress`
  owns timeout diagnostics.
