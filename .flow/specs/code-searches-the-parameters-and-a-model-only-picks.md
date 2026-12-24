---
id: code-searches-the-parameters-and-a-model-only-picks
title: Code searches the parameters and a model only picks
---

## Goal

Bringing a species closer costs a small part of what it costs today, so that all 200 can go through QA. The tree space is searched by code, which is nearly free; a model reads the photograph once and picks from a few finished candidates.

Owner, 24 Dec 2026, on one repair at 17 minutes and 250,000 new tokens: "how can it be so expensive? that's crazy".

Where the cost comes from, measured on 24 Dec 2026 in the log of the session that retunes the pilot species: 142 model calls, 117 pictures looked at, 630,000 characters of command output read, 1.06 M new tokens and 29 M re-read ones. That is about 200,000 tokens of old conversation read again at every call. The model turns one group of parameters, draws, looks, and turns again, in one session for all species. Growing and drawing small trees takes well under a second (`docs/tuning-harness.md`, "Timings"), so the model is the expensive part and the generator is not.

## Acceptance Criteria

- **R1 Targets once.** From the photographs and facts of a species a model writes one brief: target ranges for metrics `tune` measures, each with the photograph or source it comes from (`seen`), and the open faults in words (`faults`). What a photograph does not show gets no target. Three metrics are added to the one shared measuring function, `species_metrics`: the open share of the crown's outline; the nearly equal stems at half the height, with their lean, and those at the foot; and how far leaves hang. They only measure: no rule of the tree check judges by them, and existing names and values stay.
- **R2 Code searches by number.** `tune search --aim` takes a list of rows with their ranges and tries many points without drawing and without a model, at every seed of the session: plain seeded sampling, no optimiser. It holds to the bounds and never moves `/traits/wood`, records what it tried, gives the same result when repeated, and returns a few candidates that meet the targets best and differ from each other. A refused build counts as a miss, never as a stop. The search itself is plain Rust without files, clock, threads or command line, beside `species_metrics`, so the render module can use it later.
- **R3 A model picks from a sheet.** This carries most of the findings. `tune search` without `--aim` takes one fault, one to three rows with ranges and the photograph. It grows a small spread, drops refused builds and trees that look the same, and returns one sheet: the photograph, today's tree and at most eight numbered candidates at the photograph's view, close up for bark and leaves. The metrics that have a target stand beside every candidate, and one that leaves a target today's tree meets is marked. The model answers with a number or none, and may name rows for one more search. The reply it reads is a few lines.
- **R4 Short sessions.** One session does a few species one after the other, so that its start is divided between them, and finishes one before the next. Command output that a model reads is short; full records stay in files. (Host, 24 Dec 2026; before that, one session for each species.)
- **R5 Compared with today's way.** From the versions before the hand retuning of 24 December, one new session does teak, hawthorn, ghost gum and witch hazel in a row. For each: new and re-read tokens, with and without the session's start, minutes, and which faults moved. The bar is a fifth of today's new tokens, 50,000 per species with the start divided. If the first two miss it, the trial stops there (host). Before, hand-made and searched version are drawn alike for the owner, who judges them. **Measured: 59,459 per species over teak and hawthorn, 41,550 after the start, 2.1 minutes. The bar is missed, the other two were not run, and the search does not replace the hand repair** (`TRIAL.md` in this spec's evidence).
- **R6 Gaps fall out of it.** When a search cannot meet a target anywhere in the ranges, its record is usable as the tries `gap.py` asks for.
- **R7** The estimate for the remaining species is written from R5's numbers, in `scripts/tree-check/README.md`.

## Boundaries

- The search never decides that a tree is good: meeting numbers is not looking right. A pick is always made by eye.
- No learned model, no new dependency for optimising, no service. A plain, seeded search first; anything cleverer only when the plain one is shown to fall short.
- No generator change and no new parameter.
- The six approved species are not touched.

## Decision Context

- The count of 24 December, before any code (`.flow/evidence/code-searches-the-parameters-and-a-model-only-picks/COUNT.md`): of 34 severe findings in `TEN.md` a metric of that day sees 3, the three new metrics 8 more, 20 need a picture and have a row to try, 3 have no row. So the picture part comes first and the search by number stays small (host, 24 Dec 2026).
- "A row to try" was read in `docs/parameters.md`, not shown by growing trees.
- Old trees grow slower than the ones in "Timings"; the number of points tried follows the time a species takes.

- A habit no target names is traded away: the second teak met nine of ten numbers as a cone. So `search` refuses a brief without five habit targets, and no pick may lose one the start met (host, 24 Dec 2026).

- A colour moves from dark to light as one row; its channels tried one by one gave hues no bark has (host, 24 Dec 2026).

## Outcome

**No search of the trial moved more than eight rows, where the hand-made versions differ from the same starts in 45 rows (teak) and 18 (hawthorn).** That explains the small result better than any range does.

- The search is cheap, but not cheap enough: 59,459 new tokens per species against a bar of 50,000. R5 is missed, and ghost gum and witch hazel stay unrun because they would not change that answer.
- It changes little. On the teak the bark, the fork and the hang of the leaves moved; the outline and the pale leaves did not. The hawthorn is the same tree with darker bark, where the hand repair made another and better one. The searched teak holds together better than the hand-made one (host, from the three sheets, 24 Dec 2026). The owner has not judged them.
- So it does not replace a repair by a person or a model. It is a way to find which rows move a named fault: good for one fault that a number sees, not for a tree whose habit is wrong.
- The ranges were not too timid: nine of ten form tries changed the crown's outline or size by a tenth or more (`TRIAL.md`, "Were the ranges too timid?").

## Open Questions

None.
