---
id: every-photograph-has-a-size-and-a-session-starts-from-a-family
title: Every photograph has a size and a session starts from a family
after: [the-tree-check-knows-an-engine-gap-and-writes-its-spec]
---

## Goal

Two handworks stand in the way of taking one species through the tree check without a person (`scripts/tree-check/README.md`, "What still stands in the way"). Photographs of the same stage as our tree are searched by hand, and a species that already has a family file enters a `tune` session as a patch of some 200 rows that loses the rows no stage reads. This removes both, and measures whether the first really saves the handwork.

## Acceptance Criteria

- **R1 A size for every photograph.** Every photograph in a species' facts pack has a size or an age with its source, or "size unknown" with the reason. The source is the photograph's own caption, a page about that very plant, a planting year with the day the photograph was taken, or a person at the plant's foot.
- **R2 Checked by code.** `refs.py check` finds the quote word for word and the number in the quote, counts the years from planting, and works out the height from the person. What it cannot support becomes "size unknown", by name. It writes `stage` and `known_by` as `pairs.json` wants them.
- **R3 Tried.** One helper runs the facts step on three species that are neither pilots nor in t07 to t36: Katsura tree (124), Ponderosa pine (156), Neem (190), and after a repair of the search on three more. Counted: the photographs with a known size, and how many are right when the maker checks each picture and source.
- **R4 From a family file.** `tune init <session> --family FILE` starts from that family: the same tree at the same seeds and age, rows no stage reads and physiology included. A brief may add seeds, age, targets, references and sources. A brief with a `base` beside it, and a file that is no whole family, are refused by name and create nothing.

## Boundaries

- No species is judged, and no judge runs.
- No row's meaning, no generator, renderer or preset changes.
- `promote` still refuses physiology that carries no source, wherever the session started.

## Decision Context

- 24 Dec 2026, parent: "One small spec, one PR"; the count "decides whether it saves the handwork".
- Written before the trial: a size is **right** when its source speaks of the plant in the picture and my own reading of the picture and source differs by no more than a quarter. The step **saves the handwork** when at least two of the three species end with a right photograph of the whole plant, and at most one stated size in ten is wrong. A wrong size does more harm than none.
- **First trial: 0 of 12.** The helper found no photograph of known size and took all twelve from iNaturalist, one of them a hand instead of a trunk. The fault was in the search, not the helper: Commons' search answers "too busy" or finds words, each search threw the last one away, and the species' own category, which the recipe names first, holds many of its files one level down. Trying the same species again by its category and the ones below it brought up a tree of 50.6 m with its trunk, a natural monument and a group 174 years old.
- So `photos` now walks the category, puts captions with a size first, and keeps earlier finds. The second trial uses three fresh species under the same rule, named before it ran: European hornbeam (113), Sitka spruce (142), Rain tree (184). Both counts are reported.
- **Second trial: 4 of 12 stated, all 4 right.** Two of the three species got a right photograph of the whole plant, so the step passes the rule above. It saves the search for a known size, not yet the search for the right stage: `.flow/evidence/every-photograph-has-a-size-and-a-session-starts-from-a-family/TRIAL.md`. The brief was then told the age the tree is sold at, and that an older measurement counts. That wording has not been tried.
- A family file that lacks a row is refused with the missing rows. The parser would take the baseline's value, and the session would start from another tree without saying so.
- The seed in the file is a specimen's, not the species'. The brief states the seeds, so the point keeps none, and `promote` cannot write one into a preset.
- `brief.json` names no `base` for such a session; iteration 0's note names the file.

## Open Questions

None.
