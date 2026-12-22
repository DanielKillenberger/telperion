---
id: forested-planet-prototype-on-mote
title: Forested planet prototype on mote
---

# Forested planet prototype on mote

## Goal

Walk through a forest of Telperion trees on a planet the size of the Earth, then fly up to orbit without a cut, in real time in the browser. Owner, 22 Dec 2026: "If we could put a planet with all procedurally generated trees still performing, that would be absolutely bonkers."

The distant forest is a sum of its trees. Owner, 22 Dec 2026: "I think we need an algorithm to average out the multiple trees. But still, the underlying trees should still be the input for how the average looks. I think there should be a way to get an aggregate function on how that looks that isn't too compute-heavy, but still has the unique trees underlying the structure."

Started on 22 Dec 2026 (owner: "ok let's try a prototype then?"), which replaces the earlier wait for 0.6.0. R1 and R2 run first, on the branch `prototype/forest-sums`, with no pull request. The file stays parked so that no unattended run picks up the mote part before their result is read.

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
- Its own rule for detail is the one we want: what is too small to show is averaged into the parent, and a parent slides into its children.

Telperion's side:
- wgpu's web build creates its own device, and no public way to hand it mote's was found in our wgpu 30.0.1 fork. Two devices cannot share a depth buffer. Tree data from our Wasm core drawn by new WGSL inside mote avoids the question.
- `telperion/field` (`crates/telperion-core/src/pipeline/field.rs`) already reads a grown tree to a grid: wood radius, leaf stations and florets per cell. It does not give leaf area, the way leaves face, or colour.
- Growth on one CPU thread with surface and foliage, in Node, from a stale local package build of 10 Dec 2026, machine busy: 4 to 19 ms at age 10, 21 to 57 ms at age 25, 24 to 397 ms at age 50 over the shipped presets. To be measured again on a current build.
- Our forest renderer draws 1,024 unique trees in 13.91 ms mean GPU at 1080p with about 1.2 GB (`unified-continuous-forest-lod-goal`, 11 Dec 2026), its own ground and light included.

Arithmetic, not measured:
- At 400 trees a hectare, a circle of 10 km holds about 12.6 million trees, so distant trees cannot each be grown and stored.
- Walking at 1.5 m/s with a grown circle of 100 m needs about 12 new trees a second. Flying at 40 m/s needs about 320, so fast flight must run on the distant form.
- At 1080p and a 50 degree view, a pixel covers 0.00086 of the distance: 0.35 m at 400 m, 0.86 m at 1 km. A 15 m tree is about 9 pixels tall at 2 km and under 2 at 10 km. One tree's height and crown still show at 2 km.

## Proposed shape

1. **Placement.** A tree's place, species, seed and age follow from its ground cell's number and the climate there. The same place always has the same tree, and nothing is stored.
2. **Near.** Real grown trees, each from its own seed, as geometry written into mote's picture.
3. **Tree summary.** Each grown tree is reduced to a small grid of quantities that add up: leaf area, wood area, flower area, the spread of the ways the leaves face, and how clumped the leaves are. Leaf colour stays out of the sum, by species and season, so a season recolours a forest without new sums.
4. **Adding up.** A cell of forest is the sum of the summaries in it, and a coarser cell the sum of its eight children. Each level costs the same whatever number of trees lies below. The look of a cell (how much light passes, colour, roughness) is worked out from the sums at the end, never averaged from pictures.
5. **Trees not grown yet.** Their summary is predicted from species, age, light and seed, by a function fitted to grown trees. The seed must give the predicted tree the height and crown width it will have when grown. When the real tree is grown, its true summary takes the predicted one's place, and the difference slides in.
6. **Whole regions.** A cell of thousands of trees uses the expected sum for its climate, with the spread that many trees leave. The error falls as the number of trees grows.

What is unproven: step 5, whether height and crown can be predicted from a seed without growing the tree; and clumping in step 4, because gaps do not simply add.

## Acceptance Criteria for a first prototype

- **R1** The sum is right before any planet work. One hectare of 400 grown, unique trees is drawn in full and from its sums, from the same views at growing distance. Cover, brightness and colour are compared, with the tolerance stated, and the pictures are looked at. Tolerance set before the run (host): from the distance where a summed cell is one pixel, mean cover within 0.03, mean brightness within 5 %, and no difference by eye at normal size.
- **R2** The prediction is right. For trees not used in the fit, predicted height, crown width and leaf area are compared with the grown tree, per species. If a seed's height or crown cannot be predicted within a pixel at the distance where the form changes, the result says so and names the next attempt.
- **R3** One Telperion tree stands on mote's ground, hides and is hidden correctly, and takes mote's sun, shadow and air. Looked at from 2 m to 2 km.
- **R4** A stand of 1,000 trees placed by the climate rule holds 60 fps at 1080p on the RTX 3080 while walking, with memory stated and the cost of the sums stated separately.
- **R5** One flight from inside the stand to orbit, no visible jump when trees change form, checked by eye and with mote's pop meter.
- **R6** A written verdict: go on, change the approach, or stop, with the measurements.

## Boundaries

- A prototype. R1 and R2 live on a Telperion branch; from R3 on it is its own repository, a fork of mote with its licence kept. The summary read-out may become a Telperion feature by its own spec.
- No water, no animals, no felling. Wind comes after R5.
- No billboards, and no tree drawn twice under different seeds.

## Decision Context

- Owner, 22 Dec 2026: the distant forest is an aggregate whose input is the unique trees; start the prototype now.
- R1 and R2 need no mote code and little GPU time, and they decide whether the rest is worth building, so they come first (host).
- The Unreal work and 0.6.0 keep priority on the machine: the prototype waits for their timing runs (host).
- Mote's splats are opaque and nearest-wins, while a crown is mostly gaps. A cell that lets light through must be drawn as scattered cover, which may shimmer. R3 tests it.
- Contacting mote's author is optional: the licence allows a fork.

## Open Questions

None before the start.
