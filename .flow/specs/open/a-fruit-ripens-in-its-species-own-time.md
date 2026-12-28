---
id: a-fruit-ripens-in-its-species-own-time
title: A fruit ripens in its species' own time
---

## Goal

A cherry is ripe weeks after it flowers, an apple in autumn, a witch hazel's capsule about a year later. In Telperion every fruit takes about half a year, so a tree with the right harvest date flowers in the wrong month, and the other way round. How long a fruit takes becomes a property of the species.

Found while making the orchard apple (28 Dec 2026).

## Today

Read in the code on 28 Dec 2026, not yet run as a test:

- `crates/telperion-core/src/pipeline/foliage/bloom/fruit.rs`, `develop()`: the time from three quarters of the flower's own life to one year after it opened is `u` from 0 to 1. The fruit has its full size at 0.45, its ripe colour at 0.5, begins to go at 0.65 and is gone at 0.8. All four are fixed numbers, the same for every species.
- No row changes them. `/bloom/opens` and `/bloom/lasts` only move flower and fruit together.
- `crates/telperion-maker/src/starts.rs`, `ripens()` and `RIPE = 0.55`, copies the rule to set the flowers back from the harvest. An apple that is to hang ripe in late September, with flowers open for three weeks, is made to flower around 10 March in place of late April or May.
- No shipped preset bears fruit, so none changes.

## Acceptance Criteria

- **R1:** One new row in `/bloom` says how long a fruit takes from flower to ripe, as a share of the year. It is a time of development, moves size and colour together by degree, and does nothing where no fruit sets.
- **R2:** At its default every tree is what it was, compared with the tree before the change in one run.
- **R3:** With flowers in the same week, a fruit of two months, one of five and one of ten each reach full size and ripe colour at their own time, and none jumps from one day to the next. The year's end between flower and harvest makes no difference.
- **R4:** The maker states flower and harvest apart: `ripens()` reads the row and its copy of the rule goes. A sheet that gives both dates gets both; one that gives only the harvest keeps today's behaviour, and the answer says that the flowering month is a guess.
- **R5:** An apple, a cherry and one fruit that ripens after the leaves have fallen are made and looked at in the flowering month and in the harvest month. Their durations carry a source.

## Boundaries

- No species branch, no new organ, no change to when leaves fall.
- Bare twigs under ripe fruit in a picture taken after leaf fall are right for some species; which month a picture shows is not this spec's.
- Fruit that takes longer than a year (many pine cones, some oaks' acorns) stays out: `develop()` counts within one year and cannot hold two years' crops at once.

## Decision Context

- Host, 28 Dec 2026: a species' own property, drafted now and not built.
- Botanical checks (AGENTS.md): the row is a duration of development, a cause and not a count or a shape. No existing row can express it, because the numbers are constants.
- The readings of the maker's starts are redone after a change of the growth rules. If this lands before that, one reading serves both.

## Open Questions

- How long a ripe fruit hangs is fixed the same way: it begins to go at 0.65 and is gone at 0.8. Rowan and hawthorn keep theirs into winter, a cherry drops within weeks. Proposed: a second row in the same change, since a two-month fruit would otherwise need a rule for how long it stays. The host decides.
- Whether every renderer takes the fruit's state from `develop()` or one repeats the numbers was not checked. The builder checks this first.
