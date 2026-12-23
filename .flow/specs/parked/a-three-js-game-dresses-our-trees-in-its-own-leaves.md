---
id: a-three-js-game-dresses-our-trees-in-its-own-leaves
title: A three.js game dresses our trees in its own leaves
---

## Goal

A game keeps our tree, where the leaves grow, how they are turned, their seasons and wind, and brings its own leaf or needle spray and its own material. Today it must throw away our foliage and work out its own placement.

Owner, 23 Dec 2026, on a game that uses only the branches: "Is there smth fundamentally wrong structurally that we could solve to make this easier?", and then "we'll do lod and looks in parallel".

## Acceptance Criteria

- **R1 One option.** A game passes its own piece of foliage, a geometry and a material, when it builds a tree or a forest, and the tree is drawn with it. Position, turning, size, limb and season come from us. Flowers can be replaced or left out the same way. Nothing else about the tree changes.
- **R2 Pieces of any size.** A piece may be one leaf or a spray standing for many. The tree places a large piece where a group of its own shoots stands, along the twig they grow on and turned as they are, and places correspondingly fewer. The crown hides about as much as with our leaves: its covered area seen from 8 directions differs by no more than 10 % for the pieces in R4, or the result says by how much and why. The game may scale the density by one number.
- **R3 Measured, not typed.** How much a piece hides, its size and its attachment axis are worked out from its mesh and, where it has one, its alpha mask. The game may state the attachment point and axis if the mesh does not follow our convention, which the docs show in one picture.
- **R4 Tested with real shapes.** Spruce dressed in folded, double-sided, alpha-masked needle sprays of 1.15 x 0.78 m, 1.8 x 1.2 m and 2 to 3 m, with side shoots of 0.54 x 0.30 m; an oak in single leaves and in crossed cards of 0.5 to 1 m. Stills whole and close for each, looked at by the host: no spray floats free of its twig, sticks through the trunk or stands on bare old wood, and the crown keeps its shape.
- **R5 Only what is used.** A tree dressed in own pieces never builds or transfers our leaf meshes. Asking for placements alone, without three.js, is possible through the npm package, for other engines.
- **R6 Mixed sizes.** A game can give a main spray and a smaller side spray; the tree uses the large one on strong shoots and the small one on weak ones, by degree of the shoot's size and without a species branch.
- **R7 Seasons and wind.** Leaves that have fallen are not placed, a flushing leaf is smaller, autumn colour is offered to the game's material as a colour per piece, and pieces move with their limb.
- **R8 Errors.** A piece without triangles, a malformed mask or an axis of zero length is refused by name.
- **R9 Docs.** README and `packages/three/README.md` show it in a few lines, with one runnable example that uses alpha-masked sprays made for this repository.

## Boundaries

- Choosing detail by distance belongs to `a-three-js-forest-of-whole-trees-runs-at-game-speed`. The seam: a piece of foliage is a ladder of meshes from coarse to fine, each with a deviation in metres, plus one material. This spec supplies ladders, including one of a single step.
- No tool for drawing leaf cards, no asset import, no Unreal version, no change to how a tree grows.
- The line-of-sight function is held until this and the forest spec are clean, and then reads whatever the tree is dressed in.

## Decision Context

- **Checked in the code by the host, 23 Dec 2026:** `buildThreeTree` accepts no option for geometry or material. The placements in the output are per leaf or per shoot (`leaves`, three words each) with a limb id only when motion is asked for. The WebGPU forest already groups neighbouring leaves by 4, 16 and 64. Whether those groups follow a twig closely enough for a 1 to 3 m spray is unknown and is the first thing to find out, because grouping by nearness alone could join two twigs.
- **First user's facts (23 Dec 2026):** folded, double-sided, alpha-masked needle sprays, median 1.15 x 0.78 m, side shoots about 0.54 x 0.30 m, the main spray of a mature tree about 1.8 x 1.2 m.
- A Norway spruce places 71,341 shoots at full detail. One spray of the user's size stands for many of them, so replacing each of our shoots with one of theirs would bury the tree. This is why R2 exists.
- The builder sends the host a short design note on R2 and R6 before building them.
- 10 % is the host's choice of bar.

## Open Questions

None for the owner.
