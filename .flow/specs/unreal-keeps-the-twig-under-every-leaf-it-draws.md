---
id: unreal-keeps-the-twig-under-every-leaf-it-draws
title: Unreal keeps the twig under every leaf it draws
---

## Goal

In Unreal no leaf hangs in the air. Today the plugin's coarser wood levels drop all wood under 20 mm and then under 52 mm, and the coarsest is in use as soon as the whole tree is in view, while the leaves stay. On the first tree a new user sees, the 30-year oak, leaf clusters float beside the trunk (`floating-leaves.jpg` in the evidence of `release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip`). In the Studio the same tree shows its twigs.

## Acceptance Criteria

- **R1:** At every distance where a leaf is drawn as a leaf, the wood that carries it is drawn too. An ordinary test measures, for each wood level and preset, the largest gap between a drawn leaf's foot and drawn wood.
- **R2:** The leaves are not thinned to reach that.
- **R3:** Twigs get cheaper with distance by degree (fewer sides, joined rings, less than a pixel wide not at all), so that no level change is seen. Before and after pictures of the oak, the birch and the pine at 5, 15 and 40 m.
- **R4:** Frame time and memory of one oak close up, one whole tree and the forest of the launch film, before and after, alternated on a quiet machine at 1080p. The forest's frame time does not rise by more than 5 %; if it must, the numbers go to the host before the design is fixed.
- **R5:** The packaged game shows the same as the editor.

## Boundaries

- Unreal plugin and, if needed, the core's existing level data for it. No change to the grown tree.
- `bEnableMultiLodWood` stays; turning it off is not the fix.

## Decision Context

- Measured by the release build on 23 Dec 2026: the twig is about 5 mm thick with 9 leaves; with the levels off it is drawn. For the oak at 30, every twig with three-sided rings costs 124,472 triangles where 10,940 are drawn now, full detail 453,736. Frame time is not measured.
- Live look in UE 5.9 with screenshots is required for plugin changes.

## Open Questions

None.
