---
id: the-browser-renderer-can-blur-what-moves
title: The browser renderer can blur what moves
---

## Goal

Moving leaves and a moving camera look smooth in a film taken from the browser, as they do through a real shutter.

## Acceptance Criteria

- **R1** Blur follows the movement of leaves, twigs and camera, set by a shutter time; at nought the picture is the same to the byte.
- **R2** On the creek view at 2560x1440 the frame stays within the page's limit of 16.7 ms median with blur on.
- **R3** No halo round a still trunk in front of moving leaves, judged on a clip.

## Boundaries

- Off by default outside the film and the landscape page until its cost is known.

## Decision Context

- Waits for the landscape forest, which uses the same frame.

## Open Questions

- Whether twigs thinner than a pixel need it at all.
