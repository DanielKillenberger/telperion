---
id: a-shoot-in-deep-shade-does-not-flower-like-one-in-the-sun
title: A shoot in deep shade does not flower like one in the sun
after: [in-a-lean-year-a-plant-sheds-its-costliest-shoots-before-it]
---

## Goal

Flowers and fruit sit where the plant has the light to pay for them. Today a starved stub at the foot of the trunk flowers like a sunny tip.

## Background, read in the code on 23 Dec 2026, not yet proven by a run

- `twigs.rs`, about line 1448, passes `flowering_share * amp` and leaves out the shoot's light, which is known there (`light_level`).
- Seen in close-ups of species 78, 29 and 18: single flowers at the trunk's foot. The hawthorn on the quality check's comparison page shows the same.

## Acceptance Criteria

- **R1** A run confirms the cause on one of the three before anything is changed.
- **R2** A shoot's chance to flower falls smoothly with its light, relative to the well-lit shoots of the same plant, down to none in deep shade. The rule has a published source for flower induction and light within a crown.
- **R3** Plants that flower on old wood or the trunk by nature (cacao, redbud) keep it: their old-wood flowering does not depend on the shoot's own leaves.
- **R4** The number of flowers on well-lit shoots of the flowering presets stays within 5 %; stills before and after, whole and close, for the cherries and two flowering shrubs.
- **R5** A test with a red and a green run.

## Boundaries

- No species branch. A new parameter only if one fixed response cannot serve sun and shade species; ask the host first.

## Decision Context

- 23 Dec 2026, host: before 1.0.

## Open Questions

- Whether the shade tolerance the species already has can set the response.
