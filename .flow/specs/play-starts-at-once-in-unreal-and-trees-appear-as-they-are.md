---
id: play-starts-at-once-in-unreal-and-trees-appear-as-they-are
title: Play starts at once in Unreal and trees appear as they are ready
---

## Goal

Pressing Play, or starting a packaged game, does not halt while the level's trees are made. The level runs at once and each tree appears when it is ready.

Who asked: the host, 29 Dec 2026, after the plugin's trial for 0.7.0. The owner wants the plugin ready for games by 1.0.

## Background, measured on 29 Dec 2026 on one Linux PC with an RTX 3080

- Nine trees of seven species halt the game for about 15 s at the start of Play.
- With every tree one year old it is still 9 s, so growing is the smaller part. Baking a species' textures takes about 1.4 s each.
- Growing, meshing and baking all run on the game thread in BeginPlay. This was read in the code by the trial's builder; the builder of this spec checks it again before designing.

## Acceptance Criteria

- **R1** With the same nine trees, no frame after the level has opened is longer than 100 ms because of a tree. The longest frame is measured before and after, in the editor and in a packaged game.
- **R2** Every tree is the same tree as before, by a test that compares what is built.
- **R3** The time until the last tree stands is measured and does not rise by more than a tenth.
- **R4** A game can ask whether a tree is ready, and is told when it becomes so. A cut or another call on a tree that is not ready gives a plain error or waits, as documented.
- **R5** Stopping Play, or removing a tree while it is being made, leaves nothing running and nothing leaked.

## Boundaries

- One grower and one pipeline. No simpler tree stands in while the real one is made.
- The bake itself is not made coarser.

## Decision Context

- 100 ms (host, 29 Dec 2026) is a first bar for a start; the running game's own bars are elsewhere.

- Where the time went (packaged game, nine trees of seven species, 0.7.0, all on the game thread in BeginPlay, 11.3 s in the quietest run): growing 0.1 s, meshing 2.1 s, bark maps 6.8 s, leaf maps 0.8 s, filling the buffers 1.2 s, making the engine's objects 0.23 s. A species was baked once for all its trees already.
- BeginPlay opens the family and queues the tree. The worker that StepGrowthYearAsync already had makes it, session included; no second path. One tree is in work at a time and the next begins once it is shown: a bake uses every core, and a second tree of the species then finds its maps made (parent chat, 29 Dec 2026).
- Unreal forbids making textures, meshes, materials, components and bodies off the game thread. Those stay there; a texture's texels are laid out on the worker.
- The tree nearest the player comes first, else the level's order. A tree that cannot be made answers too, so no game waits forever. A stop drops the queue, and the tree in hand ends in the background without touching an object of the engine (parent chat, 29 Dec 2026).
- Maps of a species whose trees were garbage-collected used to be baked again on the game thread when a year was committed. The worker now asks whether the textures still live, and keeps them until its tree wears them.
- Keeping baked textures on disk between starts is left out here (parent chat, 29 Dec 2026). It would take about two thirds off every later start and gets a spec of its own.
