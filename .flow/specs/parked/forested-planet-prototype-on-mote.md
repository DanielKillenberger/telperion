---
id: forested-planet-prototype-on-mote
title: Forested planet prototype on mote
---

# Forested planet prototype on mote

## Goal

Walk through a forest of Telperion trees on a planet the size of the Earth, then fly up to orbit without a cut, in real time in the browser. Owner, 22 Dec 2026: "If we could put a planet with all procedurally generated trees still performing, that would be absolutely bonkers."

This is an investigation result and a proposal. The owner has not approved a build.

## Findings (host, 22 Dec 2026)

Source: https://github.com/3merillon/mote at `30d4bf3f0`, MIT, TypeScript and WGSL. It makes the ground as Gaussian splats on the GPU from a density field, 6,371 km in radius, from orbit to a pebble.

Run on the desk's RTX 3080 in headless Chrome 159, https://mote.gs at 1920x1080, start view, standing still:
- It starts, and every WebGPU feature it needs is there. 12.3 M splats, passes sum to about 5.5 ms, 60 fps at the screen's cap.
- The canvas came out white in the headless screenshot, so the picture itself was not judged. The figures are the page's own panel. Not measured in motion.
- Its README gives about 5 GB of GPU memory at 1080p.
- It asks for a graphics adapter once and gives up; in headless Chrome the first request here returned none, a retry worked.

Read in its code and docs:
- "Not built yet: crisp solids such as houses, trees, water, digging, and characters." Its plan names a forest with wind as a later step, least proven. Its log speaks of a `trees` branch that is not public.
- `wide.wgsl` already draws hardware triangles into the same nearest-wins 64-bit picture as the splats, and `hull.wgsl` draws a depth buffer first. So triangles can hide and be hidden by its ground. Shading looks a material up by splat number, so a tree needs its own material path there.
- Motion between frames comes from depth and the eye's step only. Trees in wind need motion vectors of their own.
- Climate exists as fields: relief, aridity, snow, altitude, rockiness. Placement of species can read them.
- Places are whole steps of 1/256 m. Tree positions must be taken relative to the eye in the same way.

Telperion's side:
- wgpu's web build creates its own device, and no public way to hand it mote's was found in our wgpu 30.0.1 fork. Two devices cannot share a depth buffer. Tree data from our Wasm core drawn by new WGSL inside mote avoids the question.
- Growth on one CPU thread with surface and foliage, in Node, from a stale local package build of 10 Dec 2026, machine busy: 4 to 19 ms at age 10, 21 to 57 ms at age 25, 24 to 397 ms at age 50 over the shipped presets. To be measured again on a current build.
- Our forest renderer draws 1,024 unique trees in 13.91 ms mean GPU at 1080p with about 1.2 GB (`unified-continuous-forest-lod-goal`, 11 Dec 2026), its own ground and light included.

Arithmetic, not measured:
- At 400 trees a hectare, a circle of 10 km holds about 12.6 million trees, so distant trees cannot each be grown and stored.
- Walking at 1.5 m/s with a grown circle of 100 m needs about 12 new trees a second. Flying at 40 m/s needs about 320, so fast flight must run on the distant form.

## Proposed shape

1. **Placement.** A tree's place, species, seed and age follow from its ground cell's number and the climate there. The same place always has the same tree, and nothing is stored.
2. **Near.** Real grown trees, each from its own seed, as geometry written into mote's picture.
3. **Middle.** The same trees reduced to splats of wood and leaves, with coarser levels that keep coverage and colour.
4. **Far.** Canopy folded into the ground's own splats as height, colour and roughness, from measured trees of the species growing there.

## Acceptance Criteria for a first prototype

- **R1** One Telperion tree stands on mote's ground, hides and is hidden correctly, and takes mote's sun, shadow and air. Looked at from 2 m to 2 km.
- **R2** A stand of 1,000 trees placed by the climate rule holds 60 fps at 1080p on the RTX 3080 while walking, with memory stated.
- **R3** One flight from inside the stand to orbit, no visible jump when trees change form, checked by eye and with mote's pop meter.
- **R4** A written verdict: go on, change the approach, or stop, with the measurements.

## Boundaries

- A prototype in its own repository, a fork of mote with its licence kept. Nothing of it enters the Telperion packages.
- No water, no animals, no felling. Wind comes after R3.

## Decision Context

- Strongest risk: the middle form. A crown is mostly holes, and mote's splats are opaque and nearest-wins, so thin leaves and twigs may shimmer or grow solid. R1 tests that first.
- Telperion's forest rule is no billboards and no cloned trees. The proposed far form is an average of the forest, not a drawn tree. Whether that is within the rule is the owner's call.

## Open Questions

- Does the far canopy as an average of the forest respect the no-clones rule?
- Contact mote's author first, since trees are on their plan and a private branch exists?
- Start after the 0.6.0 release and the launch film, or before?
