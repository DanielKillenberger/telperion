---
id: shared-pbr-bark-and-pom
title: Resolve fibrous bark and close-range parallax in Studio and Forest
after: [photoreal-bark-and-materials]
---

## Goal

Show torn, fibrous bark and shallow peeling skin at inspection distance through the same material in both renderers.

## Acceptance Criteria

- R1. Bake bark at 1024² with eleven mips and linear 8× anisotropy where supported, falling back to one. Account for Studio and 1,024-tree Forest bytes.
- R2. Use the existing continuous inputs for warped fissures, subordinate scales, fibres, pores and raised lips. Couple height, normal, cavity, roughness and colony response. Keep smooth and peeling regimes distinct.
- R3. March four to six steps with a short sun horizon and smooth fade to no trace by 8 m. Use GGX with a shared energy budget.
- R4. Compare locked RTX 3080 Studio frames (less than 0.5 ms added) and matched 1080p roots and whole trees for Oregon white oak, silver birch, Scots pine and weeping willow. Run requested Rust, shader and package checks, Main Claude review and CI on an unmerged draft.

## Boundaries

No species branches, new parameters, leaf changes, new export path, geometry or streaming changes. Update the bark probes and byte assertions for the new mip chain. Outside the owned atlas and shaders the coordinator authorized only the Forest streaming test's byte expectations.

## Decision Context

Main Codex Astra implements and Main Claude Fable reviews by operator request. The base already marches up to 13 iterations across two charts and approximates GGX visibility. Retain the charts and improve that shared implementation. The leaf integral uses 512 times the footprint as its sample count, so the coordinator approved keeping leaf at 512 and checking the full suite in CI alongside focused local checks.

[Measurements and inspection](../evidence/shared-pbr-bark-and-pom/RESULT.md)

## Digest

No inferred requirements. Inspect bark at 1080p, verify filtered distance and measure GPU cost. Changes stop at shared bark shading and atlas sizing. No open decisions.

## Friction

The 512-only leaf integration and a fixed streaming byte test cost about a minute to check. Separate pair sizes now preserve that integration and the test checks the two sizes independently. Heavy admission added a minute to the timing queue and two browser wrappers exited 143 after about 105 and 45 seconds. A dedicated user service completed the locked browser run in 53 seconds. Both waits are local scheduling issues.
