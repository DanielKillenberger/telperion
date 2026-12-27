---
id: our-renderer-draws-unique-trees-inside-a-three-js-game
title: Our renderer draws unique trees inside a three.js game
after: [a-leaf-corner-is-cheap-to-draw-and-the-forest-s-cost-is, near-trees-are-made-ready-off-the-page-s-thread, the-forest-does-no-work-twice-while-nothing-changed, leaf-detail-in-the-forest-goes-only-as-fine-as-the-eye-sees]
---

## Goal

A three.js game on `WebGPURenderer` adds one object to its scene and gets a forest in which every tree is grown from its own seed, on demand, drawn by our renderer with its detail, light and wind, and standing correctly among the game's own things. It is the main way to draw a forest in three.js in 1.0. Owner, 25 Dec 2026: "yes and just go right into developing fully fledged 1.0 once prototypes confirms feasibility".

## What the prototype showed (25 Dec 2026, branch `prototype/native-trees-in-three`, `be2248fb7`)

- Joining works: one device, one picture, right hiding near and far, clean leaf edges at 4 samples, shadows both ways under one sun, wind, trees grown from their seed while running and the same when they return. three.js and the shadow join cost about 0.8 ms on the card.
- Speed does not hold yet: 1,000 trees at 2560x1440 took 66 ms median and 103 ms at 99 % from the high camera, 114 and 148 from the ground. That is our forest renderer, not the joining. Four specs cure it first; they are in `after`.

## Start condition

When the four specs have landed, the host measures the prototype's page again. The builder starts when 1,000 trees at 2560x1440 from the high camera hold 60 pictures a second. If they miss it, the host writes down by how much and why, and tries the next cure first or brings the choice to the owner.

## Acceptance Criteria

- **R1** A small public entry, called `telperion/webgpu` (owner, 27 Dec 2026): create it for a renderer, plant a tree by place, species, age and seed, move, fell and remove it, set sun and wind, update once a picture, dispose. A bad input or a missing WebGPU fails with a named error that points to `telperion/forest`.
- **R2** Trees and the game's things hide each other correctly, with smooth edges, and the game's see-through things in front of trees work or are named as a limit.
- **R3** Shadows in both directions, and the same sun, sky light, fog and colour as the game's own things. Reversed and logarithmic depth work, or are refused by name; in the prototype they broke the shadows without a word.
- **R4** Unique trees grow in the background, nearest first, and leave and return the same, with no picture over 33 ms caused by planting.
- **R5** Wind and seasons.
- **R6** Speed, whole pictures with shadows and wind, camera turning, RTX 3080, 2560x1440: 1,000 trees at 60 pictures a second with 99 % under 16.7 ms, from the high camera and from the ground. The bar for 4,000 trees is set by the host from the measurement in the start condition, before the builder begins, and `telperion/forest` on the same wood is measured beside it.
- **R7** Memory: 1,000 unique trees take at most 1.5 GB in the browser and 1.5 GB on the card. The prototype took about 5 GB and 2.2 GB. First a table of where it goes. What 1,000 and 4,000 trees take is written in the README.
- **R8** Line of sight, `telperion/sight`, answers for these trees too, with the same calls. Today a sight object is made per model, 60 to 180 ms and about 300 KB each, which for 4,000 unique trees would be over 1 GB and minutes of work. The builder proposes to the host how unique trees get theirs, such as made in the growing worker, coarser, or only for trees a line can reach, and what it costs in time, memory and agreement with the drawn tree.
- **R9** One list of trees serves both renderers. A game that keeps place, turn, size, species, age and seed for each tree can give the same list to `telperion/forest` on WebGL and to this entry on WebGPU, and a tree of the same species, age and seed is the same tree in both. The README shows it, and says that the WebGL forest repeats a few models while this one grows each.
- **R10** No private part of three.js is used without a test that fails when it changes. The prototype needs two: `countSamples`, and the game's shadow maps through `renderer.backend.get`. A public way, or a fix sent to three.js with the owner's word, is preferred.
- **R11** Our Studio, landscape page and Unreal plugin draw as before.
- **R12** The README's first forest example uses it, it is tried in an empty project, and the package's size ceilings are set from the measured size. The prototype's renderer module was 1.13 MB with brotli.

## Boundaries

- No stand-ins, copies or pictures of trees; no artificial limits.
- `telperion/forest` stays for WebGL.
- Not part of 0.6.0.
- The host splits this into child specs where one pull request would be too large: first the hosted picture and the entry, then moving, felling and sight, then the README and the size ceilings.

## Decision Context

- The renderer's Wasm is loaded only by games that use this entry.
- 25 Dec 2026, host's verdict on the prototype: joining feasible, speed not yet. The owner's word was to go into the full version once feasibility is confirmed. The host therefore goes at once into the speed work the full version needs, and not yet into the entry. That work helps the landscape page and the film in any case.
- 25 Dec 2026: the first user draws with WebGL 2 and would try this entry in a separate WebGPU scene, with the same placements and the same sight checks. Hence R9 and the wording of R8.
- 25 Dec 2026, owner: speed work goes here and not into `telperion/forest` ("shouldn't we just go to the technique we planned to do for 1.0 instead of trying to optimize threejs way of rendering", then "ok" to the host's plan). The owner finds the time per picture and the memory of the three.js forest too much, so the ground view and the memory get bars here. The bar for the ground is what the owner was told; the memory figures are the host's, to be checked against R7's table.

## Open Questions

None for the owner now.
