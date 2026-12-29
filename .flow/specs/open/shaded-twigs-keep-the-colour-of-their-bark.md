---
id: shaded-twigs-keep-the-colour-of-their-bark
title: Shaded twigs keep the colour of their bark
---

## Goal

On one branch some thin shoots are nearly black beside brown ones, so twigs read as wires (owner, 29 Dec 2026: "twigs i don't know they look like wires. Not natural"). Shoots of nearly the same thickness should look alike in the same light, and a shaded shoot should still show its bark's colour near by.

## Acceptance Criteria

- **R1** A shoot's light changes by degree as it grows thicker on screen: a row of shoots from 0.5 to 4 pixels in radius, same bark, same light, shows no step where the way of lighting changes. Red on master.
- **R2** The reflectance of young bark on birch, maple, beech and oak is compared with measured values from a named source, and moves only toward them.
- **R3** The light a shaded shoot gets from sky and ground is checked against the 64-sample reference; near shade is not counted twice.
- **R4** Pictures of birch and maple at 1 m and 3 m beside photographs, sun behind the camera, at the side and opposite: a twig against bright sky may be dark, a twig beside a lit one at the same place may not be black.
- **R5** The creek view and the Studio keep their frame time and their look elsewhere.

## Boundaries

- No change to how shoots grow or how wide they are drawn.
- No light that follows no surface or sky; no outline and no brightening by species.

## Decision Context

- Measured by the twig builder, 29 Dec 2026, maple from the b1m camera with the sun turned: it is shade, not a fault in the normals. On the dark side the sky gives about 0.17, bark reflects about 0.036 of it, and about 0.003 reaches the eye against a sky of about 0.25. Occlusion takes about half of that. Shoots under about 1.5 pixels in radius are lit as the mean of their whole round, sun side included, so they stay brown beside a black neighbour.
- Follows the forest's twig and leaf light change, which touches the same shader; starts after that has merged.

## Open Questions

- Whether 0.036 is too dark for young bark: not checked against a source yet.
