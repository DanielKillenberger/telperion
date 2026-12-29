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
- **R3** The last tree stands at most a third later than with the game halted, and the first tree nearest the player no later than before. (Changed by the host on 29 Dec 2026, after 29 % had been measured. It said at most a tenth later. That compared a game that stands still for 11 s with one that runs, and a game that draws its frames meanwhile has to pay for them.)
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
- **Measured on 29 Dec 2026, 18:20 to 18:37**, the same nine trees, 0.7.0 against this change, all 32 threads. The machine was not idle: other work kept the load between 20 and 40, and near 90 in the first pass of the game, so the times compare only within a pass.

  | Start | Longest frame before | after | Last tree before | after | |
  |---|---|---|---|---|---|
  | Game, pass 1 | 33,377 ms | 646 ms | 33.4 s | 43.1 s | +29 % |
  | Game, pass 2 | 11,422 ms | 860 ms | 11.4 s | 14.7 s | +29 % |
  | Editor, pass 1 | 8,180 ms | 79 ms | 8.2 s | 9.0 s | +10 % |
  | Editor, pass 2 | 10,510 ms | 133 ms | 10.5 s | 10.9 s | +4 % |
  | Game, empty driver cache, 1 | 13,997 + 6,829 ms | 8,826 ms | 14.0 s | 30.3 s | |
  | Game, empty driver cache, 2 | 16,708 + 19,193 ms | 12,449 ms | 16.7 s | 33.2 s | |
  | Editor, empty driver cache | 8,466 + 2,823 ms | 3,147 ms | 8.5 s | 13.9 s | |

- **When the first tree stood.** 0.7.0 shows all nine at once, with the last. With this change it was 7.4 and 4.5 s in the game and 1.8 and 2.3 s in the editor; with an empty driver cache 8.9 and 12.5 s in the game and 3.4 s in the editor. It is the tree nearest the player.
- **R3**: the last tree stands 29 % later in the game in both passes. That missed the first bar of a tenth and is inside today's of a third. It was measured before the tree work left the game its cores (below), so R3 stays open until it is timed again, for the first tree too. The steps take longer on the worker than they did with the game halted: 14.3 s against 10.8 s in pass 2.
- **R1 is not met in the game either.** The longest frame is the second one, before any tree stands, and holds the driver's halts. Besides it, frames of 103 to 218 ms fall while the worker meshes, bakes or uploads, without a halt of the driver: ten in pass 1 and seven in pass 2. How much of that is the other load is not known.
- **The driver, with an empty cache.** The level without a single tree halts 15.6 s, so the long halt at the start is the engine's own. New for the player are shorter halts after the picture is there: 236 and 545 ms in the game and 3.1 s in the editor, where 0.7.0 has one of 2.8 s in its sixth frame.
- **What the long frames waited for: a core.** The bench logs, for each long frame, what the kernel counts of its threads. In the game's long frames the game thread computed 5 to 14 ms and stood ready for 20 to 150 ms without getting a core, and the render thread the same (29 Dec 2026, on a machine with other work). A bake took a thread for every core, a mesh takes up to 8, at almost the game's own priority.
- **So the tree work follows the engine's rule for its own background workers** (host, 29 Dec 2026): as many threads as `NumberOfWorkerThreadsToSpawn` gives, and the engine's lowest priority. With hyperthreading that is 2 of 4, 6 of 8, 14 of 16 and 30 of 32 threads; without it, one fewer than there are cores. On Linux the library's threads take the priority over; on Windows only the number holds, and the meshing threads, up to 8, run at normal priority.
- **The halts of 236 and 545 ms with an empty driver cache are not a Telperion material.** The driver compiles the engine's own compute shader that sorts the instances of a draw (`BuildRenderingCommandsDeferred(Culling=On)`), which the level first needs when a tree brings its leaves. The engine had asked for it early, and it was still in the driver's queue. The editor's 3.1 s are the wood's and leaves' own shaders for the main and the shadow pass: the editor does not ask for them ahead, a packaged game does.
- **The lowest priority does not make a cut stall more.** `Cuts` holds every frame of a cut under 100 ms, and failed on a busy machine. Nine runs in turn, in one build, load 13 to 28: with the threads as before 4 of 12 cuts went over, with the engine's number alone 1, with its lowest priority too 1.
