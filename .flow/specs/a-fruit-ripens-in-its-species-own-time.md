---
id: a-fruit-ripens-in-its-species-own-time
title: A fruit ripens in its species' own time
---

## Goal

A cherry is ripe weeks after it flowers, an apple in autumn, a witch hazel's capsule about a year later. In Telperion every fruit takes about half a year, so a tree with the right harvest date flowers in the wrong month, and the other way round. How long a fruit takes becomes a property of the species.

Found while making the orchard apple (28 Dec 2026).

## Today

Read in the code on 28 Dec 2026, then run as a test: an apple that flowers at the end of April (0.33 of the year) hung ripe at 0.87, in the middle of November.

- `crates/telperion-core/src/pipeline/foliage/bloom/fruit.rs`, `develop()`: the time from three quarters of the flower's own life to one year after it opened is `u` from 0 to 1. The fruit has its full size at 0.45, its ripe colour at 0.5, begins to go at 0.65 and is gone at 0.8. All four are fixed numbers, the same for every species.
- No row changes them. `/bloom/opens` and `/bloom/lasts` only move flower and fruit together.
- `crates/telperion-maker/src/starts.rs`, `ripens()` and `RIPE = 0.55`, copies the rule to set the flowers back from the harvest. An apple that is to hang ripe in late September, with flowers open for three weeks, is made to flower around 10 March in place of late April or May.
- No shipped preset bears fruit, so none changes.

## Acceptance Criteria

- **R1:** Two new rows in `/bloom`: how long a fruit takes from its flower to ripe (`fruitRipening`), and how long it then hangs (`fruitHang`), each as a share of the time to the next year's flower. The first is a time of development, moves size and colour together by degree, and does nothing where no fruit sets.
- **R2:** At their defaults every tree is what it was, compared with the tree before the change in one run.
- **R3:** With flowers in the same week, a fruit of two months, one of five and one of ten each reach full size and ripe colour at their own time, and none jumps from one day to the next. The year's end between flower and harvest makes no difference.
- **R4:** The maker states flower and harvest apart: `ripens()` reads the rows and its copy of the rule goes. A sheet that gives both dates gets both; one that gives only the harvest keeps today's behaviour, and the answer says that the flowering month is a guess.
- **R5:** An apple, a cherry and a fruit that still hangs after the leaves have fallen are made and looked at in the flowering month and in the harvest month. Their durations carry a source.

## Boundaries

- No species branch, no new organ, no change to when leaves fall.
- Bare twigs under ripe fruit in a picture taken after leaf fall are right for some species; which month a picture shows is not this spec's.
- Fruit that takes longer than a year (many pine cones, some oaks' acorns) stays out: `develop()` counts within one year and cannot hold two years' crops at once.

## Decision Context

- Host, 28 Dec 2026: a species' own property, drafted now and not built.
- Botanical checks (AGENTS.md): the row is a duration of development, a cause and not a count or a shape. No existing row can express it, because the numbers are constants.
- The readings of the maker's starts are redone after a change of the growth rules. If this lands before that, one reading serves both.

- Host, 28 Dec 2026: the second row belongs to the same change, and both defaults change no tree.
- The rows are shares of the time from a flower's end to the next year's flower, not of the whole year, because the four numbers were. So the defaults 0.5 and 0.3 are exactly the old rule, and a fruit can never overlap the next year's.
- A fruit begins to go halfway through the time it hangs, as before, and is gone at the latest when the next flower opens, however long it is told to hang.
- R5 named a fruit that ripens after the leaves have fallen. The hawthorn, ripe in autumn and still hanging in the bare crown, shows the same season and tests the second row too.
- `fruit` of the maker takes `flowers` and `until` beside `at`, since most flowers are too plain to be asked for as showy ones.
- Every renderer takes the fruit's state from `develop()`; none repeats its numbers.
- The Studio's short list of sliders is left as it is; that page's look is other work. The rows are in the full parameter list and in the maker.

- The last fruit of all falls on the date told, not the middle one. Where harvest and fall cannot both be met the harvest keeps its date, and the maker names the gap.

## Result

All five criteria are met; the three trees, the sources and what is not right yet are in `.flow/evidence/a-fruit-ripens-in-its-species-own-time/RESULT.md`.

## Friction

- The three makings waited about 20 minutes for the graphics card behind other programs' long runs. The remedy is the one already accepted: hold the lock for a picture, not for a script.
- GitHub's page test of the blend shares failed once by chance (15 min to find). It measured the sheet and the shares in two frames, and the bar grows once in between while the page loads. Fixed here: both are read in one frame.
- One GitHub job hung on fetching the repository until its 15 minutes were over, before any test. Nothing to mend here; it is run again.

## Open Questions

None.
