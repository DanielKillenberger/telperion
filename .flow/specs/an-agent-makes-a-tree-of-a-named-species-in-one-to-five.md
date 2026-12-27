---
id: an-agent-makes-a-tree-of-a-named-species-in-one-to-five
title: An agent makes a tree of a named species in one to five minutes
---

## Goal

A subagent with one MCP server goes from a species' facts and photographs to a tree that is as close as the engine's parameters reach, in one to five minutes. Owner, 27 Dec 2026, on the 190 species still to be made for 1.0: "we should make this work more efficiently. A subagent with an mcp server should be able to do a tree in 1-5 minutes. That needs to work."

Today, measured on 24 Dec 2026: facts and photographs 4 minutes and 79,000 tokens a species, measuring and drawing 2.6 minutes, judging about 1 minute, trying moves 2 minutes, and one repair by hand 17 minutes and 250,000 tokens. A tree itself grows in 0.03 to 1.7 seconds.

## Acceptance Criteria

- **R1 Time.** For ten species of ten habits, none of them used while building the tool: median at most 3 minutes, none over 5, from target sheet and photographs to a finished tree with its record. Facts and photographs are collected before and not counted.
- **R2 Tokens.** Median at most 40,000 new tokens a species.
- **R3 Quality.** Three species the owner has accepted are made from nothing. A judge that does not know which is which finds the new tree no worse than the accepted one in at least two of three, and no new tree has a severe fault. For the ten of R1, a separate judge finds no severe fault that a parameter could mend.
- **R4 The computer does the counting.** Height, crown width, clear trunk, trunk thickness, leaf size, limb angles and number of stems are fitted by a solver inside the server from the target sheet, over several seeds and in parallel. The agent never moves a number to hit a measure; it looks at pictures and names causes.
- **R5 Few, good looks.** One call returns one picture: photographs beside the tree, whole and close, two seeds, one scale. At most six such looks a tree. The process stays warm, so a call answers within a few seconds.
- **R6 Only real causes.** The tool moves the engine's own parameters, within their bounds, by degree. Physiology moves only with a source. No count or outline is set directly. What cannot be reached is returned as a named gap, not hidden by a trick.
- **R7** The tool works on the newest engine without being changed when parameters are added or renamed, because it reads the parameter catalogue.
- **R8** Several agents can work at once, each on its own species, on one computer: at least four without anyone waiting over 10 seconds.

## Boundaries

- It extends what exists (`crates/telperion-tune`, `scripts/tree-check`, the Studio's MCP tools) or replaces it; two tools for the same work do not stay.
- No paid API. The agent that uses the tool is the only model.
- Photographs stay out of the repository.

## Decision Context

- All species are made new, not repaired from the December recipes (owner, 27 Dec 2026: "we said we'd do them again with the new process").
- The rules for a clear trunk among neighbours and for limbs that bend under their weight still move on 27 Dec 2026. The tool is built on master and meets them through the catalogue.
- `tune serve` is the one way a species is made. The older fit by search (`tune search`, `tune pick`, their pictures and `docs/tuning-search.md`) did the same work slower and is removed. `scripts/tree-check` stays: it judges a finished tree and makes none. The Studio's MCP tools and the `fit-tree` skill stay: they serve a visitor's own tree, not a species (host's boundary "two tools for the same work do not stay"; builder, 27 Dec 2026).
- Agents share one server a computer, reached through a small client each. It holds the threads, the trees growing at once and the graphics card in one hand: trees are held once, nobody waits for a whole fit of another, and the card is opened for one picture and given back at once, since opening takes a tenth of a second and an open one kept up to 2.3 GB (host and builder, 27 Dec 2026).
- The solver opens no structure a tree lacks. A leaf's own row at zero, and a growth row whose first step from zero changes the trunk or the leaves' number by more than half (a rosette), is the agent's to open; opened by a measure it made another kind of tree with 400 times the leaves (builder, 27 Dec 2026).
- Trunk and crown widths measured in forests are no aims: the maker grows a tree that stands alone, and in the sheets that hold both, an open trunk is 3.2 times as thick at one height (median of 10 species) and an open crown 2.5 times as wide (16). A height known only of the grown plant is used as it is and told as an estimate: measured heights near the age are 0.98 times its middle (median of 34) (builder, 27 Dec 2026).
- A crown's fullness, as the share of sky seen through it, is measured and kept from the start. Without it the solver thinned a spruce to reach its sizes (builder, 27 Dec 2026).
- A measured tree is built without the leaves' simplified copies and without flowers (`leaves_drawn`), which took up to three quarters of its time and move no measure (builder, 27 Dec 2026).
- A measure moves growth, form, a blade's size and a palm's fronds, and nothing that is seen rather than measured: leaf shape, bark, twigs and roots stay the start's or the agent's. Free to move all, the solver made blades 0.3 mm wide to reach a length, and one such crown took over 6 GB (builder, 27 Dec 2026).
- A limb's angle is measured as a photograph shows it, because every target angle is read off one: 55 degrees in space reads 42 (builder, 27 Dec 2026).
- The tool is internal: `docs/tree-maker.md` describes it, and neither the README nor the site names it.
- **R3 is not met and the trial is closed as it stands** (host, 27 Dec 2026: "good enough to finish, and not good enough to run 190 species unattended … it gets a sorting step instead of more polishing"). `finish` ends in what the maker believes: ready, second look or not reached with the reason. It asks of habit, crown, leaves and bark whether each is right; asked for faults an agent finds some in every tree (`RESULT.md`).
- A mix of starts keeps the wood of its largest share, since values between two species have no source (review, 27 Dec 2026).
- What engine work comes next is decided from the counted list in `RESULT.md` (host, 27 Dec 2026).

## Open Questions

None.
