---
id: teak-spruce-and-ghost-gum-go-through-the-qa-run
title: Teak, Norway spruce and ghost gum go through the QA run
after: [qa-brings-a-species-as-close-as-its-parameters-reach]
---

## Goal

The rest of R7 of `qa-brings-a-species-as-close-as-its-parameters-reach`. Teak and ghost gum were named there; Norway spruce joins them, because the owner refused it with the teak. The run on hawthorn and witch hazel (`.flow/evidence/qa-brings-a-species-as-close-as-its-parameters-reach/FIRST-RUN.md`) never came to a repair. These trees have open faults the owner named, so here the way back, from a fault to the maker and to the judges again, runs for the first time.

The owner's words, 24 December 2026, 15:35:

- Teak: "Not yet (doesn't fork it's branches and has too many to regular branches directly off the trunk)"
- Norway spruce: "Not yet (big one is too regular and drooping isn't there and it needs to be thinner towards the end of the branch like tips.)"

The ghost gum was "Good enough" at 15:07.

## Acceptance Criteria

- **R1 Teak and Norway spruce run the loop.** They start from the versions the retuning that began on 24 December leaves, and go through `scripts/tree-check/README.md`, "One species, start to end": check, sort, repair, guard, and again, until each is at reach or three rounds are used. Every fault the owner named stands on the list, with an ending or as open, whether or not a judge names it.
- **R2 The ghost gum runs once.** Its severe faults are listed and sorted, and its rows are not changed: a species the owner calls good enough is changed only on their word.
- **R3 The owner picks.** Before and after, three trees each and large, go to the owner's page through the host, and the pick is written beside what the guard said. So do the hawthorn and the witch hazel of the first run, which the owner has judged but not compared with the version before. The report gives time and tokens for each species, the maker's included, since nobody has measured those in the loop.

## Boundaries

- The judges never see the owner's words, and the sorter gets them only as faults.
- No engine change. A fault no parameter reaches goes through `gap.py`.
- Nobody but the owner publishes.

## Decision Context

- For the teak both judges ask for spreading limbs although the photographs show steep ones. The ending "not a fault" is meant to catch that and has not been used yet.
- The young witch hazel "has way too many leaves especially lower down the bush" (owner, same day), on a species that is good enough. The check looks at one age and did not find it. Not part of this spec; it waits for the owner's word.

## Open Questions

- Host: is a joint objection of the guard to a tree the owner approved worth anything? The hawthorn is the only case so far.
