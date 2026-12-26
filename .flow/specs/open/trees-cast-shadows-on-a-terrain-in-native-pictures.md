---
id: trees-cast-shadows-on-a-terrain-in-native-pictures
title: Trees cast shadows on a terrain in native pictures
---

# Trees cast shadows on a terrain in native pictures

## Goal

In pictures our renderer makes without a browser, a terrain is lit like any other ground: bright in the sun, dark in a tree's shadow. Today the whole terrain is lit as if it lay in shadow.

## What is known, and how

Run on 26 Dec 2026 on master `703292430`, one beech, sun 25 degrees high, each picture against the same one without the tree. Plain ground: 486 darker in the tree's shadow, 0 beside it. Terrain: 213 darker in both places. The browser shows the shadows.

The test is `.flow/evidence/the-forest-does-no-work-twice-while-nothing-changed/terrain-shadow-repro.rs`; `RESULT.md` beside it has the command. In the terrain's shader the near map's flag (`near_cascade.params.x`) read 0 although the renderer had written 1. The cause is not found.

## Acceptance Criteria

- **R1:** The cause is named from a run, and why the browser is not affected.
- **R2:** The repro becomes a test in the render crate: red on master, green after, for the near and the far shadow map.
- **R3:** Pictures without a terrain do not change by a pixel. The landscape page passes its live check.

## Boundaries

- No change to how shadows look where they work today.

## Decision Context

- 26 Dec 2026, host: found while #394 was built, older than it. Native stills with a terrain are used to judge looks, so they must not mislead.

## Open Questions

None.
