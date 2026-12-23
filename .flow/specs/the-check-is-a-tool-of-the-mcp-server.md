---
id: the-check-is-a-tool-of-the-mcp-server
title: The check is a tool of the MCP server
after: the-tree-check-knows-an-engine-gap-and-writes-its-spec
---

## Goal

Somebody who makes a tree through the MCP server, a real species or an imaginary one, can have it checked by a judge that did not make it. When parameters cannot reach what they want, the finding becomes a GitHub issue through a tool call, with proof the server took itself.

This is the MCP half of `the-tree-check-says-when-the-engine-must-change-and-files-it` (R1 and R3 as far as MCP goes, R5 to R9).

## Acceptance Criteria

- **R1 One measure, one rubric.** The Studio tab measures with `species_metrics`, compiled into the render module. The Worker's judge reads `scripts/tree-check/rubric.md`. The rules over tries, sizes and the judge's answer exist in Python and in TypeScript, and one file of cases is run by the tests of both.
- **R2 `check_tree`.** The tab measures three specimens and draws them and four close views. One fixed model sees the pictures, the numbers, the sources and the rubric in a request of its own, and nothing of the maker's conversation. The answer is good, not yet, or in doubt, with each fault. Without a judge configured the tool says so and gives numbers only; it never passes a tree by itself.
- **R3 Real and imaginary.** A real species is judged beside the photographs and sources given. An imaginary tree is judged against its maker's description and against whether it could have grown; being unlike any real tree is no fault.
- **R4 `try_parameters`.** The tab grows each named parameter at both ends and at two values between, off the page, and keeps the shape's digest. On request it draws the tree beside both ends of one of them. The AI client cannot state a result of its own.
- **R5 `file_engine_gap`.** It replaces `draft_engine_gap_issue`. It files only with the same proof as the repository, read from the tab: tries of the tree as it stands, the nearest drawn at its ends, and a fault that is fatal or major. A judge that found no such fault in the tree stops it. Missing proof is named and nothing is filed. A parameter that should act and does not is answered as a defect, not filed as a gap.
- **R6 One issue a gap.** The proposed parameter is the issue's key. An open issue with it gets one comment for the new tree; the same tree is not added twice. Reports are filed one after another, so two at once cannot make two issues.
- **R7 The person knows.** The tool is declared as writing to the outside world and not read-only, returns the text first with a code, and files exactly that text when the code comes back as `confirm`. The issue holds the tree, its values unless left out, and the proof. It never holds the session code or anything about the person. An unpublished tree is named as such.
- **R8 No flood.** Filing is held to 2 an address and 20 in all a day, judging to 10 an address and 200 in all. Mentions are taken apart, and every address but the site's own link is written as text that links nowhere. A refused or failed filing returns the finished text.
- **R9 Tried.** One real gap and one defect go through a live Studio tab and the Worker, against a stand-in for GitHub and one for the model. No real issue is filed.

## Boundaries

- No tree is stopped from being published by this.
- Needs from the owner before it works in public: a model key with a monthly limit (`JUDGE_KEY`), and a GitHub credential for issues only (`GITHUB_TOKEN`), as Worker secrets. Until then `check_tree` measures and `file_engine_gap` returns the text to file by hand.
- Two judges, as in the repository, are not run here: the answer is advice to the maker, and nothing hangs on it.

## Decision Context

- 23 Dec 2026, parent: one check tool for real and imaginary trees with the same measuring function and rubric and an independent judge; a gap is filed as an issue through a tool call; prove it against a stand-in, never file a real issue while testing.
- The Worker holds the judge, because a judge the maker's own AI starts is told what the maker wants to hear.
- Tries and the check run longer than one call may take. Each tool starts its work and answers when done, or says how far it is; calling it again with the same input fetches the rest.
- The tab asks the Worker with its own token, so a day's count hangs on the person's address and not on the AI provider's, and no job has to live in the Worker.
- The judge is called over plain HTTP, not through the model maker's package: the Worker deploys from committed sources without an install.
- The proof is taken on one seed. A row that only acts on other seeds would be named a defect; that is said to the person and files nothing.
- An issue cannot carry a picture through the API. It carries a link that opens the very tree in Studio instead, or none when the values are left out.

## Open Questions

None.
