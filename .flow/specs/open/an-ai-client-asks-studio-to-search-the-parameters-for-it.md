---
id: an-ai-client-asks-studio-to-search-the-parameters-for-it
title: An AI client asks Studio to search the parameters for it
after: [code-searches-the-parameters-and-a-model-only-picks, qa-brings-a-species-as-close-as-its-parameters-reach]
---

## Goal

Somebody who fits a tree through the MCP server gets there in a few calls instead of dozens: their AI states targets once, their own Studio tab searches the parameters, and the AI picks from one sheet of candidates.

Owner, 24 Dec 2026, on the cheaper way of fitting: "what about the mcp server? can it apply there too?"

Checked on master: the visitor's tab already grows trees off the page and measures them with the repository's own function (`try_parameters` in `workers/mcp/src/tools.ts`, `species_metrics` compiled into the render module, `docs/remote-mcp-deploy.md`). `try_parameters` moves one row at a time, at four values. Nothing searches several rows towards targets.

## Acceptance Criteria

- **R1** One new tool takes targets (metric to range), rows with optional ranges, and the open faults in words. It searches in the tab with the same search code as `tune`, not a second copy, and adds no timeline step.
- **R2** It answers like the other long tools: `running` with how far it is, then the best few candidates that differ from each other, each with its values, its distance from every target and, on one picture, how it looks beside the tree as it is. The picture keeps to the relay's size limit and is still large enough to choose by.
- **R3** Picking a candidate is one call and one timeline step that can be reverted. Rows under `/traits/wood/` are never searched.
- **R4** The page stays usable while it searches, the person can stop it, and it stops by a time limit it states. An old or large tree gets fewer tries, and the answer says how many.
- **R5** The tool's text and the server's instructions tell the client the cheap order: photographs to targets once, search, pick, and only then single changes. A target needs a photograph or source, or for an imaginary tree the person's words.
- **R6** The record of a search counts as tries for `file_engine_gap`, so a gap needs no second round of growing.
- **R7** One real species and one imaginary tree are fitted through a live session both ways, by the old tools alone and with the search. Calls, pictures and tokens are compared, and a blind comparison says which result is closer.

## Boundaries

- Nothing is grown or drawn on the server.
- The search does not call a model and does not judge.
- `check_tree` without its verdict is R8 of `qa-brings-a-species-as-close-as-its-parameters-reach`, not this.

## Decision Context

- Unknown: how many tries a browser manages in a minute on an ordinary laptop and on a phone. That is measured first; it decides R4's limits.
- It waits for the search to prove itself on four species. If that fails its comparison, this is not built.

## Open Questions

None.
