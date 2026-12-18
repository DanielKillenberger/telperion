---
id: wind-pin-integration
title: Keep aerial-root pins and fruit shadows aligned with Forest wind
after: [aerial-root-integration]
---

## Goal

Integrate the [wind grid and Mid glide](motion-aware-limb-merge-schedule-and-stateless-gpu-2d-wind.md) with master at `7c3697668`.

## Acceptance Criteria

- **R1** Preserve every Hero pin height while packing Mid weight on the first compact joint. An empty compact page contributes zero weight.
- **R2** Apply ground pins to wood only. Use the same pooled wind pose for Forest organs and their moving fruit shadows. Retain the wide map's rest guard and fruit refresh key.
- **R3** Keep rounded shoot endpoints distinct from aerial roots, complementary crown areas, matching Rust and shader layouts, and master's parameter wires and artifact ceilings.
- **R4** Bind only the vertex uniform FruitSun at fruit-shadow group 2. Use the scene's grid at group 0. Solid fruit must change shadow depth and shed fruit must add no casters.

## Boundaries

The operator retained earlier visual and timing evidence. No new captures, generator changes or local full gate.

## Decision Context

The host approved both fixes on 18 Dec 2026. Hero bend.w carries the pin height. The compact joint's direction uses xyz only, leaving w available without growing the buffer. An explicit branch avoids loading beyond an empty page. See [integration checks](../evidence/wind-pin-integration/RESULT.md).

R5 S1 identified that the ordinary light layout now includes three wind bindings absent from the fruit group. The host approved a dedicated layout built only when the developing pipeline is compiled.

## Friction

On 18 Dec 2026, separate Rust queue allocations shared one Cargo lock. The package build waited two minutes for admission during cold compilation. Sequence the narrow checks in one allocation on cold checkouts.

The locked fruit check waited 46 seconds for another GPU job. Leave room for focused checks between capture batches. Pass exact Rust test names as command arguments because the queue expanded a nested shell array to an empty filter, costing one extra invocation.
