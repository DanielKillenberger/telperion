---
id: a-growing-tree-needs-a-fraction-of-today-s-memory
title: A growing tree needs a fraction of today's memory
after: [a-tree-that-stands-costs-its-worker-no-growth-memory]
---

## Goal

A player's browser survives planting 1,024 unique trees. Once they stand it holds about 1 GB; while they grow it held 7.9 GB. The bar for 1,024 trees is 1.5 GB (owner, 26 Dec 2026), and this spec brings the highest moment as near to it as unchanged trees allow (host, 27 Dec 2026).

## Acceptance Criteria

- **R1:** A table of what a session holds while it grows, by part and over the years, for the spruce, the oak and the birch: what later years read, what is only kept, what is held twice, what is wider than it needs to be.
- **R2:** Between years a session holds its living tree and what its next pack reads, and nothing it only worked with. A test fails if it does.
- **R3:** Every tree is the same as before: the state of all 1,024 trees of the valley, and what every shipped species draws, byte for byte.
- **R4:** Growing is not slower: the processor time of growing the valley, and the time from an empty page to the last tree, before and after.
- **R5:** The highest moment while planting 1,024 trees is measured before and after with one command and one definition. Where it stays above 1.5 GB, the result says what holds the rest and what each next cut would save.
- **R6:** What ordering the large trees could save is worked out from the valley's own sizes before anything is built.
- **R7:** The live landscape check passes (`docs/gpu-tests.md`, "Live harness proof").
- **R8:** On the owner's desk the browser holds at most 1.5 GB two seconds after the last of 1,024 trees, in two runs. This takes over R4 of `a-tree-that-stands-costs-its-worker-no-growth-memory`, which read 2,292 and 2,032 MiB there (host, 27 Dec 2026).
- **R9:** The grove asks for near trees by the same rule (host, 27 Dec 2026).

## Boundaries

- Growth stays the product: no shortcut that changes a tree, and no cap.
- No fewer workers as the cure.
- Memory on the card is not part of this.

## Decision Context

- A session's work buffers are let go at the end of each growth call, not shared between sessions: a call that grows many years still reuses them, and nothing outside the session has to know of them.
- Shed wood now leaves the stored list in the year it falls. It was kept until a quarter of the tree fell in one year, which hardly ever happens. Everything that draws already skipped it, so no drawn tree changes; three digests that read the raw list were taken anew.
- Ordering the large trees is not worth building: every tree needs its neighbours' crowns of the year before, so the forest grows in step. A wave across the valley, one year a neighbour, would save 5 % at best and end later.
- A pack holds clusters only for the wood its reader draws, and the crown no record for each leaf. The curve stays in full precision while it is traced, because the far crown reads it; the card's own form would change trees.
- Letting the session go before the last drawing, and handing emptied buffers back in the page, were built, measured without a gain and dropped.
- Standing trees are grown again for their near mesh as their size leaves room, the nearest first and always one, not twelve at once (host, 27 Dec 2026). The pool holds back what a growing forest asks for past the page by the same rule. A standing tree that grows on or leaves while its mesh waits is refined at once, past the room (builder, 27 Dec 2026): no page does either today, and whoever first does it to many trees at once has to bring it under the room. "No fewer workers" holds for the forest's growth.
- A worker with trees still to grow whole takes a near tree at once, as before: the grove would else show no full mesh until a worker had grown its whole share.
- Between its years a growing tree in the landscape is held written small, each field left out only where its rule gives it back bit for bit (host, 27 Dec 2026). The growth code does not know of it. It costs 1.8 % of the workers' time.
- Growing trees stay in their worker and move only when it ends (host, 27 Dec 2026). With every tree in the page between its jobs, about 520 MiB of used buffers waited to be collected. A worker keeps all its trees until the next one has them all.
- A worker is replaced when all that can be replaced have more than 800 MiB of room together, the one with the most first. With each judged alone, past 40 MiB, some 700 were started. One that has to keep its trees does not count: with its room over the limit the others would be replaced again and again for the little a job or two leaves.
- The page compiles the module once for all workers.
- About 5 s more planting is accepted, measured beside other work (host, 27 Dec 2026).
- Finished near meshes that wait for the card stay as they are (host, 27 Dec 2026).
- Keeping standing trees small after they were grown again was built, saved no planting time, cost about 70 MiB and was taken out (host, 27 Dec 2026).
- The large trees are not gathered in few workers: at most 5 % less for a tenth more time (RESULT.md, "What is left").

Result: `.flow/evidence/a-growing-tree-needs-a-fraction-of-today-s-memory/RESULT.md`

### A tree's whole state as bytes

What another worker needs to carry a tree on (`pipeline/grow/carry.rs`):

- **From the family, not written:** the traits with the seed's variation, the model's constants, the site's sky, how near its wall stands, the clearing scale. `begin` gives the same again, so the family goes with the bytes.
- **Not written, nothing of the tree:** the buffers a year works in, let go at its end.
- **Written:** age, whether it lives, the carbon stocks and reserve, the largest balance errors, the climate's state; segments and cohorts in their small form with the wood of a shoot by year; stored water, scars, trunk identity, root frames, trims and twig ends; the creep strain; the neighbours' crowns set and last grown under; the last year's light with its own copy of the crowns.
- **Refused by name:** a tree among occluders, which the landscape has none of, and one whose last year ran out of memory before its creep. Such a tree stays where it is.

**How a test proves nothing is missing** (`carry_tests.rs`):

- The writer names every field of the session, its arena and its light. A new field does not compile until somebody decides about it.
- All 12 shipped species under a moving neighbour, handed over in every year to 26, equal the tree that stayed in every field, before and after each hand-over.
- The same for two cut trees, and for a tree with stored water, scars and root frames, which no shipped species has. That test fails if one of the three is empty.

## Open Questions

None.
