---
id: an-ai-client-asks-studio-to-search-the-parameters-for-it
title: An AI client asks Studio to search the parameters for it
---

## Goal

Somebody connects their own AI to the website, says "make me a hemlock", and watches the tree take shape in the page within one to five minutes, as good as the repository's own tree maker makes it. Then they name it and put it in the library.

The tree maker (`docs/tree-maker.md`, #469) does this today for the repository only: five tools of `tune serve`, a solver that fits every number at once, and an agent that only looks and names causes. The website's MCP server (`docs/remote-mcp-deploy.md`) has none of it: its AI moves parameters by hand, with `try_parameters` trying one row at four values.

Owner, 24 Dec 2026: "what about the mcp server? can it apply there too?" Owner, 28 Dec 2026: "is the mcp updated? i want the video to be with the website ui and the agent connected to it adding species".

## Acceptance Criteria

- **R1:** The five steps of the tree maker (begin, start, causes, improve, finish) are tools of the website's MCP server, and work on the tree in the visitor's own tab. They run the maker's own code (`crates/telperion-maker/`), compiled for the page, not a second copy.
- **R2:** A species needs no target sheet in the repository: the AI gives the numbers it read (height, trunk, crown, leaf, season) with a source each, and its photographs stay with the AI. An imaginary tree starts from the person's words.
- **R3:** It is fast in a browser: on the owner's desk a named species in at most five minutes and at most 60,000 new tokens of the AI, its client's own opening not counted, median of ten species the server has not seen. Measured first, before anything else is built: how long one solving step takes in the tab, in as many workers as the page may use. If that alone rules out five minutes, the builder stops and says so.
- **R4:** The person sees it happen. The large tree in the Studio changes with each step, one line in plain words says what the AI is doing and why ("The branches hang too little"), and every step stands in the timeline and can be undone. The page stays usable, and the person can stop the AI or take over at any moment.
- **R5:** A look comes back as one picture that keeps to the relay's size limit and is large enough to judge by.
- **R6:** `finish` says what it believes (ready, second look, not reached because of a named part), and the person decides. The tree goes on to the library by the existing way: name, maker, the visitor's own human check. Nothing is published by the AI alone.
- **R7:** Three species and one imaginary tree are made through a live session from an empty start, recorded, and compared blind with the same species from `tune serve`. No systematic loss against it.
- **R8:** The connect panel and the site's texts say what a visitor can now ask for, and how, in two sentences. README follows; the landing page's sentence comes with that page's own work.
- **R9:** The existing tools go on working. Those that the new ones replace are named, and the instructions tell an AI the short way first.

## Boundaries

- Nothing is grown or drawn on the server, and no model is called by it for this.
- Rows under `/traits/wood/` are never fitted.
- No copy of a stage, no species branch, no cap on growth. A phone may be told that this needs a computer.
- Sessions, codes, limits and the human check keep their protection.

## Decision Context

- Host, 28 Dec 2026: rewritten. The first version waited for `tune search`, which #469 removed because the maker's solver replaced it. The owner wants this in the film of 1.0, so it comes before other work on the website's agent.
- For the film the session runs against the local rehearsal library (`docs/public-library-deploy.md`, "Rehearse and film a live MCP session"), so filming publishes nothing.
- The site ships ten accepted trees of the maker's folder and a reading of each of the 19 starts (host, 28 Dec 2026), because the page cannot read that folder and a solver without a reading has to find by trial what every parameter does. They are starting points only: not listed as trees of the library, not shown in Explore, and they carry no species claim to the visitor. A reading names its engine. A reading of a start that has other parameters is refused by name, and one of an older engine only fails the release check, since growth rules and bark still change; `--learn` runs once when both have landed.
- Each of the maker's five steps is a tool of its own, and `look_at_tree` waits for what takes longer than the relay's call may (host, 28 Dec 2026). A solving call goes on in the tab in place of starting again.
- A look stands in summer leaf, or in flower where flowers were asked for, and says so (host, 28 Dec 2026).
- Stopping the AI holds in the page and not only in its panel: an edit under way is dropped and later ones are refused until the person hands the tree back (host, 28 Dec 2026).
- No existing tool is removed (R9). For a named species the maker's tools take the place of `select_preset`, `apply_patch` and `try_parameters`, which stay for changing the tree that is open; the instructions name the short way first.
- Known from #469: a solving call takes 8 to 16 s natively, more for a heavy tree, and each tried tree grows in a process of its own. In the page that means workers with their own memory.

- R2 no longer says that a species with a sheet starts from it (host, 28 Dec 2026): the sheets hold other people's photographs and quotations, which the site does not ship.
- R3's bar leaves out the client's own opening (host, 28 Dec 2026): it differs by client and the page has no say in it.
- The landing page's sentence is written by the work on that page (host, 28 Dec 2026).

## Outcome

- **R1, R2, R4, R5, R6, R9: met.** The proofs are in the pull request (#484).
- **R3: met.** Ten unseen species by name alone: 178 s at the median, 256 s the slowest, 35,700 new tokens at the median. With the client's own opening it is about 71,600.
- **R7: not met, accepted by the host (28 Dec 2026).** Compared blind on equal versions and photographs, the page wins the western hemlock 2 to 1 and loses the horse chestnut and the European rowan 0 to 3; the mean score is 5.0 against 5.8 for `tune serve`. The same calls replayed in both give like trees in like time, so the solver is not the cause. One tree a side was made, and `tune serve` has a prepared sheet with a suggested start and the photographs beside every look. The imaginary tree was made and has no counterpart there. The comparison is looked at again when the readings are redone.
- **R8: met but for the landing page**, whose sentence comes with that page's own work.
- **Still to do:** the readings and the picture of the starts are made again once (`--learn --ship`) when the bark and the growth rules have landed.
- The numbers and how they were taken: `.flow/evidence/an-ai-client-asks-studio-to-search-the-parameters-for-it/MEASUREMENT.md`.

## Friction

What was slow, and what the host decided for each on 28 Dec 2026: all three remedies are accepted. The working record is removed.

- The local relay restarts on every edit under `workers/mcp/` and drops live sessions (6 min): accepted as a habit, no edit there while a session is live.
- A script that holds the card's lock throughout makes short runs wait (up to 5 min each): accepted, a script takes the lock per picture, as the maker does.
- The first blind comparison set trees of unequal versions side by side (6 agents' work lost): accepted, compare on one version, and replay the same calls in both first.

## Open Questions

None. How much of the maker compiles for the page was answered on 28 Dec 2026: all of it but its files, processes and drawing, which `crates/telperion-tune` gives it as hands.
