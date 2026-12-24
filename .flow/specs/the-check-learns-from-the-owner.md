---
id: the-check-learns-from-the-owner
title: The tree check asks about what the owner saw
after: the-check-is-a-tool-of-the-mcp-server
---

## Goal

The judges of the tree check look for the faults the owner named and they missed: how the leader divides, how leaves and twigs hang, how full and dark the crown is, how the bark changes from the ground up, and leaves where none belong. They compare with the photograph first and with what they know of the species second. A fresh session can screen the waiting species from one page.

## Acceptance Criteria

- **R1 New questions.** `scripts/tree-check/rubric.md` asks them, with two new letters: D, how leaves hang and lie, and N, amount. W covers leaves too. `verdict.py` and the server's judge know every letter.
- **R2 Photograph first.** A judge writes for each of the six questions what the photograph shows and what ours shows, before any finding. The server's judge has to fill this in before its findings.
- **R3 Tested before use.** Old and new questions judge the same pictures under a protocol fixed before the first run, with real plants in the place of ours as controls.
- **R4 One try with the form of the answer.** Each comparison line says what the drawn tree must become. Its bar is fixed beforehand. It goes in only if it meets the bar, and there is no second try.
- **R5 Runbook.** `docs/screen-a-species.md` says how to screen the species still waiting, and names what the check cannot do.

## Boundaries

- The bar for refusing a tree does not move: one fatal or major fault, or minor faults in three of the six questions.
- No species is judged, repaired or published here.

## Decision Context

- 24 Dec 2026, parent: the new questions go in as tested.
- 24 Dec 2026, R4: the form failed its bar and stays out. Both judges still ask the teak for spreading limbs. The teak is an open gap.
- On the three trees no question was made from, the new questions show no gain: 5 of the owner's 7 points named by both judges together, 7 with the old ones. They go in because they raise no false alarm and reach more of the faults they were made from.
- Nothing yet shows that a good drawn tree passes. The first species the owner calls good enough goes through the check before it screens the rest.
- Wind and the darkening of the trunk at the foot are found by nobody. They stay on the owner's list.
- The questions were not run through the server's judge, because no model key is set there. Its request and its reading of an answer are tested against a stand-in.

## Open Questions

None. Evidence: [RESULT.md](../evidence/the-check-learns-from-the-owner/RESULT.md).
