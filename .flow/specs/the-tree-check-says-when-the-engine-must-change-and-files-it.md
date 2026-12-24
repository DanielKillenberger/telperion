---
id: the-tree-check-says-when-the-engine-must-change-and-files-it
title: The tree check says when the engine must change and files it
---

## Goal

Whoever makes a tree, in this repository or through the MCP server, runs the same quality check. Beside "good" and "not yet" it can answer "parameters cannot reach this, the engine must change", and then that finding is filed at once: a spec in this repository, a GitHub issue from the MCP server. It works for real species and for imaginary trees.

Owner, 23 Dec 2026: "that QA process should also have built in to determine if we need an engine change and in the mcp version it should do a tool call to file a gh issue. When we run it in the repo create a spec." Earlier the same day: the check should also be a tool of the MCP server, "The QA skill should work well for real trees but also imaginary ones."

Checked on master: `workers/mcp/src/tools.ts` has `draft_engine_gap_issue`, which only drafts and has no side effect; `.claude/skills/report-engine-gap/SKILL.md` forbids automatic posting. The owner's words above replace that rule for the MCP tool.

## Acceptance Criteria

- **R1 One process.** One measuring function, one rubric file and one check tool serve the repository and the MCP server. No new skill. The copy in `.claude/skills/report-engine-gap` goes; what is still true in it moves to the shared text.
- **R2 Three answers for each fault.** The check sorts every major fault into: repairable with named parameters; needs an engine change; not known yet. "Not known yet" is an honest answer and files nothing.
- **R3 Proof before a gap.** An engine change is claimed only with: the parameters that could plausibly do it, each with its bounds and why it fails; at least one drawn try at the extreme, with its numbers and picture; the missing growth cause, organ or material rule in plain words; and a proposed continuous parameter, never a species branch. The three botanical questions in `AGENTS.md` are answered.
- **R4 In the repository: a spec.** The run searches open, parked and finished specs first. A gap that already has a spec gets a dated line there with the new species and its evidence. A new gap becomes one spec, however many species show it.
- **R5 Through MCP: an issue.** One tool call files the issue in this repository's GitHub, with the proof from R3, and returns its address. It looks for an open issue on the same gap first and adds the new case to it instead of filing a second one.
- **R6 The person knows.** The tool is declared as one that writes to the outside world, so MCP clients ask their person before the call. The issue is public: it carries the tree, its values and pictures, and nothing about the person, their session code or their files. A tree that was not published is named as such, and the person can file without its values.
- **R7 No flood.** Missing proof is refused with what is missing. Filing is limited per address and per day, and the text is treated as untrusted: no mentions of people, no links except to our own site and the cited sources. A failed filing returns the finished draft, so nothing is lost.
- **R8 Real and imaginary.** A real species is judged against photographs and sources of the same stage. An imaginary tree is judged against its maker's description and pictures, and against whether it could have grown and is well made; being unlike any real tree is no fault.
- **R9 Tried.** One real gap runs through both ways: a spec here, and an issue from the live MCP server in a test repository. One repairable fault is shown not to be filed. A second report of the same gap joins the first.

## Boundaries

- The judge is independent of the maker of the tree.
- The check does not build the engine change and starts no builder.
- Filing in this repository's own issue list needs a credential for issues only, made by the owner and kept as a Worker secret, never in a chat or in the code.
- Publishing a tree to the library is not part of this.

## Decision Context

- 23 Dec 2026, a trial on five species: the trunk line was repaired with parameters, the green foot was not, because moss was written into the shader for every species. The second kind is what this must recognise without a person looking for it.
- The rubric is the one the owner's judgements shape (`briefs/owner-bar-draft.md` on `qa/a-gate-decides-when-a-tree-is-good-enough`). This spec is built once the ten pilot species have settled it; the repository half of R2 to R4 is used by hand from the first pilot species on.
- Issues are filed by the project's own credential instead of the visitor's GitHub login, because most people who make a tree have no GitHub account at hand. Host's choice, the owner can change it.

- 23 Dec 2026: the repository half (R2 to R4, and R1 as far as the repository goes) is `the-tree-check-knows-an-engine-gap-and-writes-its-spec`. What is left here is the MCP half.
- 23 Dec 2026: the MCP half is `the-check-is-a-tool-of-the-mcp-server`, and with it this is finished. The parent changed R9: the issue was filed on a stand-in for GitHub, not in a test repository. An issue holds a link that opens the tree instead of pictures (R6), because GitHub's API takes none.

## Open Questions

None.
