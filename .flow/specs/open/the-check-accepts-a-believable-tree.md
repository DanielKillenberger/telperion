---
id: the-check-accepts-a-believable-tree
title: The tree check accepts a believable tree
after: the-check-learns-from-the-owner
---

## Goal

The tree check refused five of the six drawn trees the owner calls good. It should refuse a tree only when a person who knows the species would no longer accept it, and hand every other difference to the owner as a note.

## Acceptance Criteria

- **R1 One bar.** `major` has the new meaning in `rubric.md`. No number of minor faults refuses, and no other rule in `verdict.py`, `sorting.md` or the server's judge brings the old bar back.
- **R2 One try.** The new bar, with two accepted trees as examples, judges the other eight under a protocol pushed before the first judgement. There is no second try.
- **R3 What follows.** If the try fails its bar, the new bar is not merged and `docs/screen-a-species.md` says that the check is a list of notes for the owner. If it holds, the new bar waits in a draft for a fresh test on trees the owner has not yet judged.

## Boundaries

- The questions do not change. No tree is grown, drawn, repaired or published here.

## Decision Context

- 24 Dec 2026, parent: until a new bar has passed a fresh test, the check refuses nothing by itself. Its findings go to the owner as notes.
- 24 Dec 2026, parent: lime and windmill palm are the examples, because their faults are real and the owner accepted them all the same.

## Open Questions

None.
