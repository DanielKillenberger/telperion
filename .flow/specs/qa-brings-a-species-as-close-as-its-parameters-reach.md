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
- **R3 The judges can only object.** The maker keeps or drops a change by the photograph and, where a target has a number, by that number. After a round two judges of different model families, neither of them the maker, compare before and after against the photograph: three trees against three, at the same seeds and views, in random order, without being told which is new. Only when both find the older version closer does the change go back. A disagreement or "equal" sends nothing back and is written down. The comparison is a guard against getting worse and no proof of getting better, and the texts say so.
- **R4 The guard is tested on spoiled trees before it is used.** Five of the pilot species' current versions are each spoiled in one way by parameters, clearly enough to be seen at once in the picture, and compared with the unspoiled version, three seeds against three, blind. Beside them stand five pairs where nothing but the seeds differs. The protocol is committed first. The guard is used when both judges object to at least 4 of the 5 spoiled ones and to at most 1 of the 5 unchanged pairs. One try. If it fails, the comparison is dropped altogether and the rest is built without it. (A first test, of older against newer drawings, failed on 24 December; see Decision Context.)
- **R5 Two needs that pull against each other are a gap.** Where mending one fault makes another worse at every value tried, the closest version is kept and the pair of faults goes through `gap.py` as one gap, with both tries as its proof.
- **R6 One list of gaps.** A command writes one page over all species that were run: each gap once, its spec, the species that show it, and how severe it is there, sorted by the number of species. It is made from the run folders and the specs, never kept by hand.
- **R7 First real run.** Hawthorn, ghost gum, witch hazel and teak go through it from start to end, beginning at the versions the retuning of 24 December leaves. The severe findings on the six species the owner called good enough (lime, acacia, rubber tree, crape myrtle, frangipani, windmill palm) are sorted as well, so their gaps are listed; those six trees are not changed. The report gives time and tokens for each species, so the owner can decide on the other 190. Before and after of the four, three trees each and large, go to the owner's page through the host. The owner's pick is what counts there, and it is recorded as the first real check of the maker. *Split on 24 December by the host's word: hawthorn, witch hazel and the six are done here; teak, ghost gum and, with them, Norway spruce are R1 to R3 of `teak-spruce-and-ghost-gum-go-through-the-qa-run`.*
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

- A first test of the comparison failed on 24 December: one older against one newer drawing, where a change was to be kept only if it won. Both judges together picked the newer version in 2 of 5 pairs (needed 4) and one of two seeds of the same version in 2 of 10 (allowed 1). They never agreed on an older version, so their disagreements would have sent real improvements back, and one drawing for each version compares two individuals as well as two versions. That reading is not proven. The host therefore turned R3 round: the judges can only object, and they see three trees against three (`.flow/evidence/qa-brings-a-species-as-close-as-its-parameters-reach/COMPARISON-TEST.md`).
- The guard passed its test on 24 December: both judges objected to 5 of 5 spoiled versions and to 0 of 5 unchanged pairs, so it is used (`.flow/evidence/qa-brings-a-species-as-close-as-its-parameters-reach/GUARD-TEST.md`). The spoiling was coarse; whether it catches a slight loss is not known.
- Known weakness: for the teak both judges ask for spreading limbs although the photographs show steep ones. R1's "not a fault" is meant to catch that; the teak in R7 shows whether it does.
- Rounds: three for each species as today, a proposal until R7 has measured what a round brings. One repair was measured at 17 minutes and 250,000 new tokens (`scripts/tree-check/README.md`), so one round over 190 species is about 60 M tokens. Gaps that many species share should therefore be closed, or parked by the owner, before those species are repaired.
- A softer bar for `major` ran once before the stop arrived, failed its bar, and is not merged. Of four trees the owner calls good enough, two were still refused by both judges, where at most one was allowed. Of the four others three were refused by both, and the hawthorn passed. It is not tried again.

- The first real run (`.flow/evidence/qa-brings-a-species-as-close-as-its-parameters-reach/FIRST-RUN.md`): hawthorn and witch hazel are both "not finished", and the owner calls both "Good enough" (24 December, 15:35). On the hawthorn both judges of the guard found the older version closer. The owner's word stands and nothing was put back. The owner has not yet picked between before and after.
- R7 needed all four species. Teak and Norway spruce were "Not yet" for the owner and are being retuned by another session, so R7 is split instead of waiting. The owner's words are in the new spec.
- R8, decided by the builder: the judge's request keeps its rule that it reads no parameter, so a second request, text only, sorts the severe faults into moves and gaps. The server checks each move against the parameter table. Wood physiology, age, seed and switches are never offered, supernatural rows only for an imaginary tree. The server knows the gaps filed as GitHub issues and not the specs here. It was tried through a live tab against stand-ins, and the sorting question with a real model outside the API (`.flow/evidence/qa-brings-a-species-as-close-as-its-parameters-reach/RESULT.md`).

## Friction

`.flow/evidence/qa-brings-a-species-as-close-as-its-parameters-reach/FRICTION.md` has seven entries. What the builder proposes for each; the host decides:

- The queue, twice: `draw.py` and `closer.py` ask once for a whole run and not once for each step. Worth a small spec.
- A count written as 20.0 is refused after the wait: the family reader takes 20.0 for 20. The same entry stands in the library's friction file; one fix for both.
- A build refused without a card, its exit code hidden by a pipe: nothing to change, a slip.
- Rows that change nothing you can see: already R3 of `a-grown-tree-s-leaves-sit-the-way-its-species-says`.
- Captions cut off in `pairs.jpg`: `draw.py` refuses a caption that does not fit. Small; goes with the queue.
- A second judging needs a new folder: the runbook says so now.

## Open Questions

None.
