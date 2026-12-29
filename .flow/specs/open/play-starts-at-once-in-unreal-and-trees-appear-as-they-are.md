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

## Open Questions

- Whether baked species textures should be kept on disk between starts.
