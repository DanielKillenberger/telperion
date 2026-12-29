---
id: unreal-keeps-a-species-bark-between-starts
title: "Unreal keeps a species' bark between starts"
---

## Goal

The second start of a game finds the bark and leaf pictures it made the first time. In a level of nine trees of seven species, making them takes about 7.7 of the 11.3 seconds of building (measured in the packaged game, 29 Dec 2026, by the builder of `play-starts-at-once-in-unreal-and-trees-appear-as-they-are`).

## Acceptance Criteria

- **R1:** On a second start with the same species, no bark or leaf picture is made again, and the last tree stands sooner by about the time that making them took.
- **R2:** A changed parameter, seed or plugin version never shows an old picture.
- **R3:** The kept pictures are the same to the byte as those made fresh.
- **R4:** What is kept has a stated size and place and can be cleared; a missing or damaged file is made again.

## Boundaries

- The first start stays as fast as it is.
- Nothing is shipped inside the plugin for this.

## Decision Context

- Parked: after `play-starts-at-once-in-unreal-and-trees-appear-as-they-are` the game no longer halts while trees are made, so this shortens a wait nobody is held up by (host, 29 Dec 2026).

## Open Questions

- Whether Unreal's own store of derived data serves a packaged game, or a file of the plugin's own is needed. Not checked.
