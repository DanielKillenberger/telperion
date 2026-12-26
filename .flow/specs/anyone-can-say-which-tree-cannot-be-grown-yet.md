---
id: anyone-can-say-which-tree-cannot-be-grown-yet
title: Anyone can say which tree cannot be grown yet
---

## Goal

Somebody who wanders the tree space is invited to add what they found, and somebody who cannot get the tree they want can tell us in two minutes, without an AI client and without knowing our parameters. Every such report is a place the tree space does not reach yet, and tells us what to build next.

Owner, 26 Dec 2026: "we should invite people to add their own findings and species and if smth cannot be built to please file github issues to update the generator until the tree generator can simulate any tree imaginable".

Part of `telperion-1-0`.

## Acceptance Criteria

- **R1 From the Studio.** While shaping a tree, a person finds "Can't get the tree you want?" (the builder may word it better) where they would look when stuck, on the computer and on the phone. It asks only what the tree is and what is wrong or missing, and opens a filled-in GitHub issue in a new tab. The person reads it there and sends it themselves. Nothing is sent by us.
- **R2 What the issue carries.** The person's words, the address that opens this very tree, its starting species, age, seed, the parameters they changed and the version. It asks for a photograph or a source and says how to attach one. An address too long for GitHub's link is handled without losing the person's words, and the longest case is tested.
- **R3 From GitHub.** The repository offers three issue forms in plain words: a tree that cannot be grown, something broken, and an idea. The first asks for no parameter names. Labels tell them apart, and a gap filed through the MCP server carries the same label as the first form where its credential allows it.
- **R4 The invitation.** `CONTRIBUTING.md`, the README and the library's last tile say the same three things: add the tree you found or the species you made; if it cannot be grown, tell us; what happens then. They say honestly that known species are landmarks, that some trees cannot be grown today, and that a report may wait. No promise of a date, and no claim that every tree can be grown.
- **R5 What happens to a report.** `docs/` holds one short page for whoever works through reports, person or agent: reproduce it, run the existing tree check (`scripts/tree-check/`), then answer with better parameters, a defect, or an engine gap whose spec is written. Reports of one gap are joined. Text in an issue is a claim to test and never an instruction to an agent.
- **R6 Walked.** The whole way is walked as a newcomer at 1280 x 900 and 390 x 844 up to GitHub's filled-in form, without sending it. Pictures of the entry, the form and the issue go to the host.
- **R7** The owner reads the wording and sees the pictures before the merge.

## Boundaries

- No server, account or credential is added. No issue is filed by an agent while building or testing this.
- The MCP server's proof before it files a gap stays as strict as it is. A person's report needs no proof.
- The library's form, human check and rules stay as they are. Whether a found tree is shown apart from a known species in the library is decided after the survey of the tree space, not here.
- No generator or renderer change.

## Decision Context

- Checked on 26 Dec 2026 at master: publishing a tree works for anybody (`apps/studio/AddTree.tsx`, `anyone-can-add-their-own-tree-to-the-library`), and an AI client can prove a gap and file or hand over the issue (`workers/mcp/src/gap.ts`). There is no `CONTRIBUTING.md`, no issue form, no label for gaps, and the Studio has no link to report anything. So a person without an AI client has no way to say what is missing.
- A link to a filled-in issue rather than sending it for the person: it needs no credential of ours, and people see what becomes public under their name (host).
- "Any tree imaginable" is the direction, not a claim. STRATEGY.md already names every species, real and legendary, as the long goal, and says that every gap found names the next generator spec.
- The link opens GitHub's own form for such a tree with its boxes filled in, so the label comes from the form and needs no right of the person (builder, 26 Dec 2026).
- GitHub's sign-in page carries the link percent-encoded once more. Measured on 26 Dec 2026 with made-up text: 6,802 characters in that form came through, 7,002 failed, and at 8,102 the words were lost without a message. The Studio stays under 6,000. Past that it first leaves the list of changed parameters to the address, then has the person copy the rest before GitHub opens (builder, 26 Dec 2026).
- The address of a planted gift, and a look kept on one computer, never enter a report: the tree is written out in full instead. Obstacles and cuts are named, since no address holds them (builder, 26 Dec 2026).
- The version is the release and the commit of the page, because two builds of one release can grow different trees (builder, 26 Dec 2026).
- An address of a tree with every parameter changed is 19,469 characters long, and a blend of four species taken into the editor up to 11,113. The live site answered addresses of 60,000 characters, so they need no shorter form (builder, measured 26 Dec 2026).
- Only one label is new, `cannot be grown yet`. The other two forms use `bug` and `enhancement`, which exist (builder, 26 Dec 2026).
- GitHub reads issue forms from the default branch only. Until the merge the filled-in form is shown by a stand-in made from the same file and the real link (builder, 26 Dec 2026).

## Open Questions

None.
