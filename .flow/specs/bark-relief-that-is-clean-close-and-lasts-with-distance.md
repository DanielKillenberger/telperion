---
id: bark-relief-that-is-clean-close-and-lasts-with-distance
title: Bark relief that is clean close and lasts with distance
---

# Bark relief that is clean close and lasts with distance

## Goal

Deep bark looks right with the nose at the trunk and keeps its depth when stepping back. Owner, 22 Dec 2026, with Studio pictures: "on the bark there's artifacts when close and depth completely disappears when slightly further out", "something is really off with the texturing", "look at this noise".

## Findings (host, 22 Dec 2026, on master 5b27c9cec)

What the pictures show, on an oak:
1. Close: dotted black lines along the furrows, and black slits.
2. A few metres back: a smooth cylinder with a flat pattern of plates on its lit side. The furrows look painted.
3. From below, at a flare or fork: jagged spikes, smeared stripes along the furrow walls, and black patches.

Read in the code, not run:
- The relief in the geometry (#311) ends at a distance of ten times the trunk's radius, held between 2.35 and 9 m (`near_hi` in `material_math.wgsl`, `bark.wgsl`, `curve_walk.wgsl`, `curve_emit.wgsl`, `forest_curve.wgsl`, `forest_shadow.wgsl`, `forest_wood.wgsl`, `shadow.wgsl`). It starts to fade at 0.7 of that. A trunk of 30 cm radius loses it between 2.1 and 3 m, when it still fills the screen.
- The traced depth in the shader fades from 3.5 to 8 m, and is weakened where the surface is seen at a slant.
- Both limits are distances in metres. They do not ask how many pixels a furrow still covers.
- The cause of the dotted lines, the spikes and the stripes is unknown. Candidates: displaced triangles too coarse for the height they carry, geometry and traced depth both applied to the same furrow, shadows from a different shape than the one drawn, and coordinates stretched on steep walls.

## Acceptance Criteria

- **R1** Each of the three pictures is reproduced, with species, seed, age and camera stated, and each fault's cause is named from a run.
- **R2** Close, from 0.3 to 2 m: no dotted lines, no spikes, no smeared stripes, no holes, on the trunk, at the flare, at forks and from below.
- **R3** Stepping back from 0.5 to 20 m, the depth of the bark fades with its size on the screen, not at a fixed distance. In a strip of stills at 0.5, 1, 2, 3, 5, 8, 12 and 20 m no step loses the relief, and in a moving shot no change is visible.
- **R4** Shadow, silhouette and shading agree on one shape.
- **R5** Tests hold R2 and R3 on the oak and the Scots pine, and fail on the base. Smooth barks (beech, birch, cherry) stay as they are.
- **R6** Frame time is stated before and after, in the Studio and in the forest. A cost that would break the existing budgets goes to the host with the options.
- **R7** The Unreal plugin shares the maths and is checked for the same faults; what is found is reported.

## Boundaries

- No species branch. Deleting the faulty layer is allowed if one layer does the job better than two.
- Lowering the relief until the faults no longer show is not a fix.

## Decision Context

- Owner, 22 Dec 2026: "pls address all these issues in parallel".
- #311 was reported as visually checked. Its sheets did not cover these views.
- Causes, from runs (oak, seed 7, age 40; cameras in the evidence): the furrow was cut twice, once in the mesh and again by the traced ray from a mesh normal already tilted, which gave the dots and black slits. The sun's map held a third, coarser shape, which gave the black patches. Rings 75 mm apart carried the doubled depth, which gave the spikes and stripes. The fillets at roots and forks were fitted to an older sine furrow that near bark does not draw, so their skirts stood about 12 mm proud and left a seam. Both layers let go of the relief at distances in metres.
- One relief replaces the two layers (builder): a point stands `bark_relief_metres * height` off the smooth wood; the mesh carries it on furrowed trunks and limbs, the ray only what the mesh leaves. Vertices stand four pixels apart, never closer than 5 mm, so what limits the relief is the size of a ridge on the screen. From the pixel where fewer than two vertices stand on a ridge the ray takes the relief back, until a ridge has less than one (review, round 1). Two pixels looked the same and cost two and a half times the frame at 3 m.
- Papery and smooth bark keep the ray (builder): this spec says they stay as they are. So does its reach in metres, and the turn of the grain where a smooth root joins: only bark with furrows takes the new rules, by degree. That degree is the share of the relief the mesh takes. The depth is one formula for the mesh and the ray, so bark that peels a little has one shape too (review, round 2).
- The sun's map holds the smooth wood, and the bark shades itself by its march to the sun (builder). A map texel is wider than a furrow, so a displaced map could only disagree with the bark it shades.
- A root's skirt read the trunk's bark without the turn the trunk gives it towards its roots, up to 0.22 rad, so two reliefs lay over each other and tore (builder, from a run tinted by the bearer's share). It now reads the bearer's bark where the bearer draws it, and stands no lower than the bearer until it has left it.
- A furrow's shaded wall read black: nothing sent it light but the sky (builder). It takes the light of the sunlit wall across it, on bark whose relief stands in the mesh only.
- The view cuts what it cannot see eight times coarser (builder): a cluster is surfaced whole, and at arm's length most of the trunk is above or below the picture.
- The relief yields to the ray on palm leaf bases, on the coarse wood of a distant forest tree and next to a felling cut (builder): there the mesh has no rings to carry it.
- The Unreal plugin showed the same double cut, so it takes the same rule (builder): its finest wood carries the relief at half a ridge's spacing under smooth normals, and its bark material traces what the mesh leaves. The share travels in what `UV1.y` holds past its whole limb number, because the growing tree's procedural mesh carries only the first three channels and all six of their values are taken. The limb is still read by the documented `floor(UV1.y + 0.5)`, and `UV1.x` keeps the bark maturation a custom material may read (review, round 1).

- The Oregon white oak's `depthStrength` goes from 0.5375 to 1 (host, 23 Dec 2026, from side-lit stills in one colour at 3, 6 and 12 m). With the furrow cut once, 0.5375 gives 28 mm from the deepest point to the highest on a mature trunk; 1 gives 53 mm, in the Studio, the forest and Unreal alike. The Studio alone used to cut plated bark a tenth deeper; furrowed bark no longer does (review, round 1). The doubled relief before gave up to 99 mm within about 1.6 m, and 31 mm beyond. It is fitted by eye: no source read gives the depth of a furrow for Quercus garryana. Virginia Tech's fact sheet calls the mature bark "thin (less than 1 inch)" with "shallow irregular furrows", which is shallower than either value.

## Friction

`FRICTION.md` holds five entries.

1. Waiting for an 8 GB slot of `telperion-heavy` (two entries, about 25 minutes): answered during the build. The host set 3 GB for stills and narrow tests and 4 GB for builds.
2. `/tmp` full (7 minutes): a setup problem of this machine, reported and not specced. Scratch went to `~/.cache`.
3. The graphics lock held through rebuilds (14 minutes for 4 of work): answered during the build. Tests are built with `--no-run` first, and the lock is taken per test file.
4. No timing covers the forest while its camera moves: `examples/bark_close.rs` with `FOREST=1 TIME=1` now does. A moving view in `forest_grove` is proposed to the host as its own spec.

## Open Questions

- None.
