---
id: a-report-says-what-stops-a-tree
title: A report says what stops a tree
---

## Goal

A report about the generator names one specific reason why a tree cannot be reached, and whoever writes it is helped to find that reason. "This tree is missing" tells us nothing we can build.

Owner, 27 Dec 2026, on the live form: "Something is wrong. I think for reporting a gap in the generator we need a specific reason why a certain tree can't be reached. Lack of param or incorrectly implemented one etc."

This replaces R3's "asks for no parameter names" and "without knowing our parameters" of `anyone-can-say-which-tree-cannot-be-grown-yet`.

## Acceptance Criteria

- **R1 One reason.** The form "A tree that cannot be grown" has a required choice of one: *No setting for it*, *A setting does the wrong thing*, *A setting stops too early*. For each it says what to write. There is no "I do not know".
- **R2 What was tried.** The form requires the address of the closest tree reached.
- **R3 The other ways.** The form no longer says that one needs to know nothing about our settings. It leads somebody who only misses a tree to `3-idea.yml`, and a tree that fails or comes out broken to `2-broken.yml`. No fourth form.
- **R4 Every way in fills in what it knows.** Each place in the table below does so, and nothing a person typed is lost when a link gets too long.
- **R5 The agent route says the same.** A gap an agent files or writes carries the reason in the same words, under the form's own headings on GitHub. A defect it finds has a reason too, and a link to the filled-in form.
- **R6 A setting that stops too early can be proven.** `[inferred]` `file_engine_gap` and `gap.py` accept a proposal that widens an existing parameter, with the same proof as before and that parameter among those tried.
- **R7 Tests hold it together.** The words in the form, Studio, the MCP server and `gap.py` are compared, and each link fills only boxes that exist and that GitHub fills.

| Place that opens or feeds the form | What it fills in |
|---|---|
| Tree Studio, "Can't get the tree you want? Tell us" (`apps/studio/Report.tsx`): the "tell us" page is this dialog, not a page of its own | tree, what exactly, closest tree, facts with the reason; links to the two other forms with the tree or the address |
| Tree Studio, last tile of the library (`Library.tsx`) | opens the same dialog |
| MCP server, `file_engine_gap` (`workers/mcp/src/gap.ts`) | everything, through GitHub's API; where it cannot file, and for a defect, a link with tree, closest tree and what exactly |
| fit-tree skill, through `scripts/tree-check/gap.py` | opens no form: it writes a spec, which now holds the reason |
| README, `CONTRIBUTING.md` | plain links that know nothing of the reader; they now open the right form directly |

The landing pages (`apps/about`, `apps/use`, `apps/landscape`) do not mention reports; searched 27 Dec 2026.

## Boundaries

- No generator or renderer change. The proof an agent owes stays as strict as it is.
- No report is sent to GitHub while building or testing.
- `config.yml` stays as it is.

## Decision Context

- **The reason is chosen twice from Studio.** GitHub fills text boxes from a link and leaves a choice open: its docs promise "custom text fields" only, community discussion 5288 is unanswered since 2021, and `aberezin/docker-claudebox#170` saw it on the live form on 25 Dec 2026. Not tried on our own form, because that needs a signed-in browser. A text box would be filled in, and would let the reason go vague again. So the choice stays a choice, Studio says which one to make again, and the reason also stands in the box "From Tree Studio" (parent chat, 27 Dec 2026).
- **`3-idea.yml` for a tree somebody only misses,** not the contact link in `config.yml`: that link leads to adding a tree one has, the opposite case.
- **R6 is an addition.** Before it, an agent whose parameter ended too early had to invent a new one, so its report would have named the wrong reason.
- A finished spec that names an existing parameter built it and is not asked about when that parameter is to be widened; open and parked specs still are.
- A proposed range is not checked for whole numbers where a parameter counts: a person reads it, and nothing computes with it (review round 1, declined).
- "The closest tree you reached" is a box of several lines, because an address too long for the link is pasted there together with the facts.

## Open Questions

None.
