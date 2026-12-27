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
- **R5** Use the other 24 prepared trees for the first two phone turns.
  Thereafter grow one candidate at a time and release its worker. The
  opening and each of the prepared cards open their actual recipes.
- **R6** For random phone cards only, let the browser enforce a 500 MiB
  maximum on each disposable worker's Wasm memory. Pass over an oversized
  candidate without retry. Test the shipped module with the tree that
  reached 2,084 MiB. Warn before opening a shared random find on a phone
  and grow the requested tree unchanged. Include legacy numeric finds.
  Keep the desktop path.
- **R7** If the first graphics request finds no adapter, show the existing
  still gallery with usable pictures and keep the sheet's scroll position.
  Explain a missing WebGPU API from the start.

## Boundaries

Leave the generator, packages and rendering unchanged. Desktop keeps
its current start. Opening pictures are of the actual trees.

## Friction

A trace without the candidate key cost a minute of replay. The comparison
now records the seed and keys. The shared graphics card took several
minutes to become available. Used the wait for device-free checks. No change to machine setup is needed.

## Evidence

[Visit and measurements](../evidence/phones-open-explore-without-growing-hidden-trees/RESULT.md)
