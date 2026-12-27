---
id: phones-open-explore-without-growing-hidden-trees
title: Phones open Explore without growing hidden trees
after: [phones-start-with-a-smaller-valley]
---

## Goal

A phone should be able to browse trees without paying for a forest
before choosing one. On one visit a single background worker reached
2,084 MiB of Wasm while the page kept 896 MiB after the worker ended.

## Acceptance Criteria

- **R1** On phones, avoid starting growth and the graphics device for the
  prepared sheet. Do not grow hidden portraits or a speculative next sheet.
  Keep real generated trees, their addresses and the path into Shape.
- **R2** Record peak page and graphics memory through three new sheets,
  opening five trees, Shape, More like this, a grown Landscape and a
  return to Studio. Separate worker and page Wasm, JS heap and graphics
  allocations. Aim for a combined peak of 700 MiB and identify what
  prevents it where higher.
- **R3** A phone returning after an interrupted heavy visit starts with a
  picture and a Start button, with a plain explanation. Losing the
  graphics device also leaves a calm restart. A normal reload or Back
  still works.
- **R4** Test phone and desktop settings, recovery and navigation. Check
  WebKit for page errors and distinguish emulated and physical devices.

## Boundaries

Leave the generator, packages and rendering unchanged. Desktop keeps
its current start. Opening pictures are of the actual trees.

## Evidence

[Visit and measurements](../evidence/phones-open-explore-without-growing-hidden-trees/RESULT.md)
