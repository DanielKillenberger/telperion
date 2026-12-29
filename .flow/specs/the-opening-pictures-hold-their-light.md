---
id: the-opening-pictures-hold-their-light
title: The opening pictures hold their light at one moment
---

## Goal

Drawing the explorer's opening pictures again changes a file only when its tree or its look changed, so the release check of the pictures can be green.

## What is known

Some trees of the opening pictures carry a light that swells and fades. `bake` (`apps/studio/explore/bake.ts`) never set the moment, so each was drawn at whatever point its light had reached, and two runs of one checkout gave different pictures for nine trees (29 Dec 2026). The film of the opening tree is recorded as it plays and never comes out the same twice.

## Acceptance Criteria

- **R1** Each picture is drawn at the moment the studio opens the tree at: its light at its fullest, or 0 for a tree whose light does not change.
- **R2** Two runs of one checkout give the same files, the film included. The film is written again only when the picture of its tree changed or the film is missing.
- **R3** No shape of the 48 finds changes.

## Boundaries

- A change of the wind alone does not renew the film: it changes no picture. Whoever changes the wind records it again.
- What the pages show and how they look stay as they are, but for the moment of the light.

## Decision Context

- The host asked for it as a small pull request of its own (29 Dec 2026).
- The fullest moment is the one a visitor meets on opening the same tree in the studio, so the picture shows what the click leads to.
