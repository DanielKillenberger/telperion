---
id: qa-brings-a-species-as-close-as-its-parameters-reach
title: QA brings a species as close as its parameters reach
---

## Goal

QA stops asking "does this tree pass?". For each species it makes sure the tree is as close to the real plant as today's parameters can bring it, and it lists what the engine cannot reach yet, each gap as a spec (in this repository) or an issue (from the MCP server).

Owner, 24 Dec 2026: "I think what we want is that Quality Assurance makes sure that within the tree space that we currently expose with our parameters we're as close as we can get. And then it lists the gaps that the generator cannot bridge. [...] Just make sure within the parameters that we have, we're there. And file any gaps for the engine as an issue or a spec."

Why the old form failed: on ten trees the owner had judged, the check refused five of the six good ones and was in doubt about the sixth, yet its main findings were real (`.flow/evidence/the-check-learns-from-the-owner/TEN.md`). It finds differences well and grades them badly. So the findings stay and the grade goes.

Most parts exist and stay: the questions (`scripts/tree-check/rubric.md`), the two judges, the sorting (`sorting.md`), the proof and filing of a gap (`gap.py`), the maker's tool (`tune`). New are the ending of every fault, the comparison of two versions, and the list of gaps over all species.

## Acceptance Criteria

- **R1 Every fault gets an ending.** For each species the run keeps one list of the faults the judges call severe (`fatal` or `major`; the same fault from two judges counts once). Each ends as exactly one of: *mended* (which rows moved, from what to what); *engine gap* (which spec, with the proof `gap.py` asks for); *defect* (which report); *not a fault* (the photograph contradicts the judge, with the photograph named). A fault without an ending is *open*. Minor findings stay on the list as notes and need no ending.
- **R2 A species is "at reach" when nothing is open.** That word replaces publish and refuse as the result. A run that used up its rounds with faults still open says "not finished" and names them; it never says "at reach". The text says plainly what the claim means: no move that was tried brings it closer, not that none exists.
- **R3 A change is kept only when it is closer.** After each round a judge who is not the maker sees the photograph and the two versions, without being told which is new, in random order, at the same views and seeds, and says for each open fault and for the whole tree which one is closer to the photograph, or that they are equal. A change that wins on its fault and does not lose on the whole tree is kept; any other goes back. Two judges of different model families; if they disagree on the whole tree, the older version stays.
- **R4 The comparison is tested before it is relied on.** The page of 24 December holds an earlier and a newer drawing of the pilot species, and the owner has said which way they moved. The protocol and the pairs are committed before the first judgement. It is relied on when both judges together pick the version the owner preferred in at least 8 of 10 pairs (or the same share where fewer pairs have a stated preference), and call no pair of two seeds of one version clearly different in closeness more than once. If it misses that, stop and report; do not reword until it passes.
- **R5 Two needs that pull against each other are a gap.** Where mending one fault makes another worse at every value tried, the closest version is kept and the pair of faults goes through `gap.py` as one gap, with both tries as its proof.
- **R6 One list of gaps.** A command writes one page over all species that were run: each gap once, its spec, the species that show it, and how severe it is there, sorted by the number of species. It is made from the run folders and the specs, never kept by hand.
- **R7 First real run.** Hawthorn, ghost gum, witch hazel and teak go through it from start to end, beginning at the versions the retuning of 24 December leaves. The severe findings on the six species the owner called good enough (lime, acacia, rubber tree, crape myrtle, frangipani, windmill palm) are sorted as well, so their gaps are listed; those six trees are not changed. The report gives time and tokens for each species, so the owner can decide on the other 190.
- **R8 The MCP server says the same.** `check_tree` answers with the parameter moves worth trying and the gaps, and no longer with a verdict to publish or not; `file_engine_gap` is unchanged. Real and imaginary trees both work. This is a second pull request, after R7.
- **R9 The texts follow.** `scripts/tree-check/README.md`, `docs/screen-a-species.md` and `.claude/skills/fit-tree/SKILL.md` describe this process and no longer the old one; rules that only served the old verdict are deleted with their tests, not kept beside it.

## Boundaries

- Nobody but the owner publishes. The owner sees the pictures of a batch, with each species' gaps in a line or two, before anything goes to the library.
- A gap does not hold a species back by itself. One whose gap makes it read as another plant is marked for the owner.
- The six approved species are not retuned.
- No engine change is built here, and no species is repaired by a parameter that an open spec is about to change.
- `/traits/wood` rows still move only with a cited source.
- No new skill, no second rubric, no score that sums faults into a number.

## Decision Context

- Asking which of two is closer to a photograph is an easier question than whether one is good enough, and it is the question the goal needs. That it works with these judges is unknown until R4 has run.
- Known weakness: for the teak both judges ask for spreading limbs although the photographs show steep ones. R1's "not a fault" and R3's comparison against the photograph are meant to catch that; the teak in R7 shows whether they do.
- Rounds: three for each species as today, a proposal until R7 has measured what a round brings. One repair was measured at 17 minutes and 250,000 new tokens (`scripts/tree-check/README.md`), so one round over 190 species is about 60 M tokens. Gaps that many species share should therefore be closed, or parked by the owner, before those species are repaired.
- The attempt at a softer bar for `major` was stopped by the owner's new goal before any judgement was made.

## Open Questions

None.
