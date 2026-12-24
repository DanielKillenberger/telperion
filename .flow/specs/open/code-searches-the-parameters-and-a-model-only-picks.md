---
id: code-searches-the-parameters-and-a-model-only-picks
title: Code searches the parameters and a model only picks
---

## Goal

Bringing a species closer costs a small part of what it costs today, so that all 200 can go through QA. The tree space is searched by code, which is nearly free; a model reads the photograph once and picks from a few finished candidates.

Owner, 24 Dec 2026, on one repair at 17 minutes and 250,000 new tokens: "how can it be so expensive? that's crazy".

Where the cost comes from, measured on 24 Dec 2026 in the log of the session that retunes the pilot species: 142 model calls, 117 pictures looked at, 630,000 characters of command output read, 1.06 M new tokens and 29 M re-read ones. That is about 200,000 tokens of old conversation read again at every call. The model turns one group of parameters, draws, looks, and turns again, in one session for all species. Growing and drawing small trees takes well under a second (`docs/tuning-harness.md`, "Timings"), so the model is the expensive part and the generator is not.

## Acceptance Criteria

- **R1 Targets once.** From the photographs and facts of a species a model writes one brief: target ranges for metrics `tune` already measures (height, trunk thickness, crown width and profile, clear trunk, leaf area and so on), each with the photograph or source it comes from, and the open faults in words. What a photograph does not show gets no target. A metric that a frequent fault needs and `tune` lacks, such as the number of stems at the foot or how far outer shoots hang, is named with the species that need it; at most three are added here.
- **R2 Code searches.** One `tune` command takes the brief and a list of rows with their ranges and tries many points without drawing and without a model, at every seed of the session. It holds to the bounds and to `/traits/wood` staying put, records what it tried, can be repeated with the same result, and returns a few candidates that meet the targets best and differ from each other. A refused build counts as a miss, never as a stop.
- **R3 A model picks.** One sheet shows the photograph, today's tree and the candidates at the same view. The model picks one, or none, and may name rows for one more search. Looks that no metric sees (bark, colour, leaf form) are handled the same way: a row or two varied on one sheet, one pick.
- **R4 One short session for each species.** No session carries another species' conversation. Command output that a model reads is short; full records stay in files.
- **R5 Compared with today's way.** On hawthorn, ghost gum, witch hazel and teak, starting from the same versions as the hand retuning of 24 December. For each species: new and re-read tokens, minutes, and a blind comparison of both results against the photograph by the process of `qa-brings-a-species-as-close-as-its-parameters-reach`. It replaces the old way when its trees are judged at least as close in three of four, and it costs at most a fifth of the new tokens.
- **R6 Gaps fall out of it.** When a search cannot meet a target anywhere in the ranges, its record is usable as the tries `gap.py` asks for.
- **R7** The estimate for the remaining species is written from R5's numbers, in `scripts/tree-check/README.md`.

## Boundaries

- The search never decides that a tree is good: meeting numbers is not looking right. A pick is always made by eye.
- No learned model, no new dependency for optimising, no service. A plain, seeded search first; anything cleverer only when the plain one is shown to fall short.
- No generator change and no new parameter.
- The six approved species are not touched.

## Decision Context

- `tune` has targets, a `distance` and `sweep` for one row; nothing searches several rows together (read in `docs/tuning-harness.md`, not in the code).
- Not known: how many of the faults the judges name are visible to a metric at all. If most are not, R3 carries the work and the saving is smaller. The first step is to count this on the findings in `.flow/evidence/the-check-learns-from-the-owner/TEN.md`, before any code.
- Old trees grow slower than the ones in "Timings"; the number of points tried follows the time a species takes.

## Open Questions

None.
