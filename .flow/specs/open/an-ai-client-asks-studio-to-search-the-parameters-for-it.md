---
id: an-ai-client-asks-studio-to-search-the-parameters-for-it
title: An AI client asks Studio to search the parameters for it
---

## Goal

Somebody connects their own AI to the website, says "make me a hemlock", and watches the tree take shape in the page within one to five minutes, as good as the repository's own tree maker makes it. Then they name it and put it in the library.

The tree maker (`docs/tree-maker.md`, #469) does this today for the repository only: five tools of `tune serve`, a solver that fits every number at once, and an agent that only looks and names causes. The website's MCP server (`docs/remote-mcp-deploy.md`) has none of it: its AI moves parameters by hand, with `try_parameters` trying one row at four values.

Owner, 24 Dec 2026: "what about the mcp server? can it apply there too?" Owner, 28 Dec 2026: "is the mcp updated? i want the video to be with the website ui and the agent connected to it adding species".

## Acceptance Criteria

- **R1:** The five steps of the tree maker (begin, start, causes, improve, finish) are tools of the website's MCP server, and work on the tree in the visitor's own tab. They run the maker's own code (`crates/telperion-tune/src/make/`), compiled for the page where it can be, not a second copy.
- **R2:** A species needs no target sheet in the repository: the AI gives the numbers it read (height, trunk, crown, leaf, season) with a source each, and its photographs stay with the AI. A species that has a sheet starts from it. An imaginary tree starts from the person's words.
- **R3:** It is fast in a browser: on the owner's desk a named species in at most five minutes and at most 60,000 new tokens of the AI, median of ten species the server has not seen. Measured first, before anything else is built: how long one solving step takes in the tab, in as many workers as the page may use. If that alone rules out five minutes, the builder stops and says so.
- **R4:** The person sees it happen. The large tree in the Studio changes with each step, one line in plain words says what the AI is doing and why ("The branches hang too little"), and every step stands in the timeline and can be undone. The page stays usable, and the person can stop the AI or take over at any moment.
- **R5:** A look comes back as one picture that keeps to the relay's size limit and is large enough to judge by.
- **R6:** `finish` says what it believes (ready, second look, not reached because of a named part), and the person decides. The tree goes on to the library by the existing way: name, maker, the visitor's own human check. Nothing is published by the AI alone.
- **R7:** Three species and one imaginary tree are made through a live session from an empty start, recorded, and compared blind with the same species from `tune serve`. No systematic loss against it.
- **R8:** The connect panel and the site's texts say what a visitor can now ask for, and how, in two sentences. README and landing page follow.
- **R9:** The existing tools go on working. Those that the new ones replace are named, and the instructions tell an AI the short way first.

## Boundaries

- Nothing is grown or drawn on the server, and no model is called by it for this.
- Rows under `/traits/wood/` are never fitted.
- No copy of a stage, no species branch, no cap on growth. A phone may be told that this needs a computer.
- Sessions, codes, limits and the human check keep their protection.

## Decision Context

- Host, 28 Dec 2026: rewritten. The first version waited for `tune search`, which #469 removed because the maker's solver replaced it. The owner wants this in the film of 1.0, so it comes before other work on the website's agent.
- For the film the session runs against the local rehearsal library (`docs/public-library-deploy.md`, "Rehearse and film a live MCP session"), so filming publishes nothing.
- Known from #469: a solving call takes 8 to 16 s natively, more for a heavy tree, and each tried tree grows in a process of its own. In the page that means workers with their own memory.

## Open Questions

- How much of the maker compiles for the page as it stands is unknown: the crate depends on the renderer and reads files. R3's first measurement answers it.
