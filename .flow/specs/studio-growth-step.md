---
id: studio-growth-step
title: Step through growth and keep the Studio camera on a branch
after: [studio-harness-ui, studio-decoupled-growth-fps]
---

## Goal

Daniel wants to follow one branch through growth and edits without repeatedly finding it again.

## Acceptance Criteria

- **R1** Step one year either way from Age, down to year 1. Reuse compatible forward growth. Keep typing, milestones, keyboard and slider.
- **R2** Grow from here advances from the displayed age, updates Age with each year and pauses on request or another edit. Grow In still replays from 1 and Play Year still plays seasons.
- **R3** Keep the camera fixed through playback, age, seed, parameters and scene edits. Preserve first framing, explicit Reframe and MCP contracts.
- **R4** Inspect legibility and stable layout at 1280×900, 390×844 and 375×812. Run the browser regression, typecheck, tests and site build. [Results](../evidence/studio-growth-step/RESULT.md).

## Boundaries

Studio controls and worker scheduling only. No new botanical parameters, organs, seed rules or renderer algorithms.

## Decision Context

On the base, zooming an 8-year beech at seed 7 and clicking 10y moved camera distance from 3.027 to 7.177 m. Studio requested another frame for age and seed. The worker's one-shot build discards growth. A retained session can grow up to the catalogue age bound and draws at the requested year.

[inferred] Use whole years so Pause can hold a completed tree. Opening another species may frame it. Keep the separate leaf and pair cameras. No open questions.

## Friction

The local queue delayed the dev build by about half a minute and the Rust guards by six minutes. A two-thread, 2 GB scope sufficed for the dev build. Reserve the larger scope for checks that need it. Building Wasm while driving Vite reloaded the page mid-test, costing one browser run. Use a separate server with hot reload off for concurrent checks. Both are local scheduling issues.
