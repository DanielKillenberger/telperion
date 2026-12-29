---
id: a-cut-leaf-keeps-its-size-under-webgpu
title: A cut leaf keeps its size under WebGPU
after: [a-lobed-leaf-s-steps-cover-what-the-tree-covers]
---

## Goal

A Japanese maple in the distance is as full under three.js' `WebGPURenderer` as under its WebGL renderer.

## What is known

Measured on 27 Dec 2026, RTX 3080, headless Chrome, maple of 40 years, its 0.8 m step from one side, percent of the same tree drawn sharp:

| Pixels a metre | 3.75 | 7.5 | 15 |
|---|---|---|---|
| WebGPU, meshes of master (cf354ea7c and before) | 75 | 80 | 91 |
| WebGPU, meshes of `a-lobed-leaf-s-steps-cover-what-the-tree-covers` | 89 | 92 | 98 |
| WebGL, the same meshes | 98 | 98 | 100 |

- The wood and the leaves without their cut cover the same under both renderers. Only the cut leaves lose.
- An Oregon white oak covers 101 to 103 % under WebGPU and 101 to 104 % under WebGL.
- With Chrome's software renderer the maple covers 96 to 100 % under WebGPU, so a run in CI does not show the fault.
- `three-steps` under WebGPU on that card: ten maples cover 89 % at the 1.6 m step, 90 at 1.13 m, 92 at 0.8 m, 95 at 0.57 m and 0.4 m, and are 25 % darker against the sun at the 1.6 m step.
- Likely cause, not tested: the smaller copies of the outline picture, or how the card chooses among them, differ from WebGL's.

## Acceptance Criteria

- **R1:** The cause is shown by a run on a card before anything is changed.
- **R2:** The maple's steps cover the same under both renderers to 2 %, on a card and in software.
- **R3:** The maple's bars for WebGPU alone go from `tests/browser/three-steps.mjs`, and the README's sentence on it.
- **R4:** The oak, the birch, the beech and the willow change by at most 1 % under either renderer.

## Boundaries

- One rule for every cut leaf, no species branch. The steps' meshes do not change.

## Decision Context

- 27 Dec 2026, host: older than the branch that found it, so it is a piece of work of its own.
- 29 Dec 2026, host: the package brings its own smaller copies of every cut leaf's outline. The maple's limits for WebGPU go only where the plain bar then holds, and none is widened.
- 29 Dec 2026, measured: the likely cause above was wrong. The card's copies agree with ours to one level in 255 at every size. The maple's outline fills 50.2 % of its square, and the cut is at one half: the smallest copy, a single texel, falls to one side of it or the other by its rounding.
- 29 Dec 2026, host: the last copy always shows, whatever the outline fills; no other copy is raised. A custom leaf that fills less than half its square would vanish edge-on under both renderers, and the shipped maple passed by one level alone.
- 29 Dec 2026, host: a step whose leaves need no `aAlong` goes without it, in this change too. Fewer than one leaf in a hundred is none.

## Open Questions

None.
