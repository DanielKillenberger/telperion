---
id: games-cut-trees-and-see-real-wood-in-every-engine
title: Games cut trees and see real wood in every engine
after: [a-cut-face-shows-the-rings-of-the-years-the-tree-grew]
---

## Goal

A game says where a tree was hit, with what tool, and gets the right wood back: the notch, the face on the stump, the face on the piece that falls. It takes one call in Unreal, one in three.js and one in the C interface, and looks the same as in our own renderer.

Owner, 27 Dec 2026, on the cut faces of `a-cut-face-shows-the-rings-of-the-years-the-tree-grew`: "those cuts are absolutely awesome!" and then: "can we integrate them smoothly into the plugins so game engines can incorporate this?"

## What is known

Read from the code on 27 Dec 2026, on the branch `a-cut-face-shows-the-rings` at 281b2d047:

- Our renderer draws the faces. `CutTool` describes a tool in eleven numbers (saw, handsaw, axe and break are values of it), and `timber.wgsl` gives the wood's colour at any point inside a limb. It was written so that other renderers can take it over.
- The C interface can cut (`telperion_session_add_cut`), counts blows (`TelperionStrikeResult` with depth and remaining stiffness), says when a limb or trunk breaks off (`TelperionFractureEvent`) and keeps each limb's notch direction and depth. None of these structs names a tool.
- The Unreal plugin's documentation lists axe cuts, pruning and felling. A search of the plugin found no use of the cut tool or the timber shader.
- The three.js package's sources mention no way to cut a tree. The package's `GrowthSession` is documented for native use; whether the browser package exposes a cut was not checked.
- Not known: what the mesh that engines receive looks like at a cut today, and how long an engine waits between a blow and the new mesh.

## Acceptance Criteria

- **R1:** First, from the code and from pictures: what a sawn, an axed and a broken birch, oak and pine look like today in Unreal and in three.js, what data an engine's material needs for the wood (ring years, heartwood, pith, direction of the grain), and what carrying it costs per cut. The host settles the interface from that before anything is built.
- **R2:** A cut takes a tool: one of the named ones or the eleven numbers. A caller who names none gets the saw. The addition to the C interface breaks no existing caller.
- **R3:** The stump and the falling piece both show the face, in Unreal and in three.js, WebGL and WebGPU. The wood's colour comes from the one shared function in `telperion-materials`, generated for each language like the bark, never written a second time.
- **R4:** An axe works by degree: each blow deepens a notch on the side that was hit, the notch shows the right wood, and at the last blow the tree breaks off at that notch with its splinters. The blows, the notch and the break use the damage state the plugin already has.
- **R5:** The falling piece is a mesh of its own with its leaves, a simple collision shape, its mass and its centre of mass, so the engine's own physics can drop it. How it falls belongs to the game.
- **R6:** One call each. Unreal: a Blueprint node and a C++ function on the tree component, which take a hit's place, direction and tool. three.js: one function on the tree. Each comes with a small example that runs: click a tree, chop it, it falls.
- **R7:** Cutting does not make a game stutter. Measured: the longest frame around a cut, the time until the new face is seen, and the memory of a cut, for a young birch and an old oak. Host's bar, to be confirmed with R1's figures: no frame over 33 ms on the owner's computer, and the face is there within 100 ms.
- **R8:** An uncut tree is byte-identical and costs nothing more in every engine. Forty cuts in view are measured.
- **R9:** Several clients can agree on a cut: the same tree, the same list of cuts and the same seed give the same faces, and a cut can be saved and loaded as a few numbers.
- **R10:** Large pictures of the same nine cuts in our renderer, three.js and Unreal side by side, looked at by the host against the accepted ones; Unreal in the running engine, not only a build.
- **R11:** The documentation of both plugins has a short page: cut a tree in your game. README and website mention it once it is released.

## Boundaries

- No felling simulation, no tool models, no sounds, no chips flying. The game brings those; the cut gives it the place, the direction and the wood's colour to use.
- No baked picture of rings.
- Regrowth after a cut stays as the grower does it today.
- Not a condition for 1.0. It ships as soon as it is good, in 1.0 if it is ready by then.

## Decision Context

- 27 Dec 2026, host: a spec of its own, so that the accepted cuts land now in our renderer and do not wait for two more engines. It takes over the engine half of R6 of `a-cut-face-shows-the-rings-of-the-years-the-tree-grew`.
- 27 Dec 2026, host: the tool is an argument of the cut and not a setting of the tree, since one tree can be broken by a storm and then sawn.
- 27 Dec 2026, host: three.js first, then Unreal. The three.js material is generated from the same shader source already, and it runs in the browser where everyone can try it.

## Open Questions

- None for the owner. The host settles the interface after R1.
