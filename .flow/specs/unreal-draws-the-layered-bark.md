---
id: unreal-draws-the-layered-bark
title: "Unreal draws the bark the Studio draws"
after: [scots-pine-bark-is-a-stack-of-layers-its-fissures-cut]
---

# Unreal draws the bark the Studio draws

## Goal

The plugin's bark material put the Studio's bark together a second time, by hand, from the shared formulas. So the pine's layers, and each change before them, reached Unreal late and never quite alike. For 0.7.0 the material calls the Studio's own bark function, generated as HLSL, and the hand-made copy is gone.

## Acceptance Criteria

- **R1** The bark material draws the pine's layers and the plane's flakes from the same parameters and the same function as the Studio and Three.js. No species case and no second version of the maths.
- **R2** The mesh the library hands out stands out by the share the shader leaves to it, also where layered bark is hardly furrowed, and joins its two charts as the shader does.
- **R3** The shipped assets are cooked again by the repository's own script.
- **R4** Scots pine, London plane, dawn redwood, silver birch and oak are seen at 0.9 m, 2.5 m and 8 m in Unreal beside the Studio, from the same cameras.
- **R5** The cost of a frame and the time to compile are measured against graph 6.0. The host decides where a frame costs over 10 % more.

## Boundaries

- No new parameter and no new look. What the Studio's bark lacks, Unreal's lacks too.
- Unreal lights the bark: its sun, sky and shadows are the engine's.

## Decision Context

- **The generated function, not a tidier copy (host, 28 Dec 2026).** Three.js already had one entry that gives the bark unlit (`three_bark.wgsl`). Unreal takes the same one.
- **One call for a limb and its bearer.** Each pixel of a welded foot is the one or the other, as on layered bark in the Studio. Two calls would double the longest shader of the plugin.
- **The sun's shade in a fissure goes into the base colour.** The engine takes no shade of the sun's alone from a material. The base colour carries it by as much of the light as a clear day's sun is.
