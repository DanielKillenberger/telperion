---
id: the-tree-maker-is-ready-for-a-series
title: The tree maker is ready for a series
after: [an-agent-makes-a-tree-of-a-named-species-in-one-to-five]
---

## Goal

About 180 species are made one after another once the growth rules and the bark have landed. What would go wrong, or be done by hand, 180 times is mended first (host, 28 Dec 2026).

Of 30 trees made so far 16 lacked fruit or cones their sheet names, and mostly the maker had not tried them. The tool named fruit as something to give "only where it marks the plant from afar", and showed the first three sayings of a sheet on flowers and fruit together, so 34 of 191 sheets lost every word on fruit.

## Acceptance Criteria

- **R1** The maker is asked for fruit or cones of every tree, as for any other part: `start` is refused without them or one of two reasons (out of season, too small to see), the sheet's words on fruit are always shown, and `finish` asks how they stand.
- **R2** Where no parameter can bear them, the server finds it out from the tree it drew and says so plainly at that look, in the record and in the belief, whatever the maker answers. Palms are the case known.
- **R3** The species still to be made stand in one list in the order they are to be made, one line each, in batches of a kind; those that need a missing engine part are named by it and come last.
- **R4** One page shows each species' tree large beside its photographs with its state and the reason, has a link of its own for each, and fills by itself while the series runs. It stands outside the repository, since it shows photographs.
- **R5** [inferred] Reading the starts anew waits for the graphics card once, not once for each start.
- **R6** A dropped connection costs no look (host, 28 Dec 2026): the server keeps a tree's state after every look, `finish` can be called again without harm, and a new agent takes up an unfinished tree by its name. A test drops the client after look 2.
- **R7** A tree given both flowers and fruit shows both in one look: the whole tree in flower, the close spray in fruit.

## Boundaries

- No engine change, and no species is made for keeps here.
- Time and tokens stay as they were: median at most 3 minutes and 40,000 new tokens.

## Decision Context

- **No test by species or by build for R2.** All 19 starts were asked for fruit: the 17 with branches bore 70 organs and more, the two palms none. The drawn tree is asked, so a palm that one day flowers is met without a change. A tree that bore at one look and not at the next has lost it to a move, which is said, and is no gap.
- **A flat spray is marked as needles (host, 29 Dec 2026, #531), an exception to "no engine change".** `build_conifer_frond` sets `FoliageUnit::Needle` whatever the roundness of its needles, since a spray is needles. For a flat spray (hinoki or cedar kind) each reader changes so:
  - Measures (`species_metrics/leaves.rs`): `leaf_hang_deg` takes each needle's own direction instead of the spray's as one leaf. This was the purpose, and the maker fits towards that number.
  - Measures (`species_metrics/mod.rs`): `foliage_unit` says needle, `needle_surface_area_m2` and `projected_area_m2` are added and `foliage_geometry_note` is the needles' one, as for a spruce. The maker keeps the two areas among a start's measured numbers (`telperion-maker/src/measure.rs`, the shipped readings), but never fits towards them. Nothing else outside the tests reads them.
  - `geometry_benchmark/metrics.rs`: the report's `unit` says needle. Nothing decides by it.
  - Wasm (`generate.rs`): `anatomy.unit` says "needle" to a user of the package. No code in the web, `telperion/three`, the Studio or the maker reads it.
  - Tree wire (`forest/wire.rs`): the tag is 2 instead of 1, written and read back into the element. The renderer, forest and exports never ask for it.
  - Bake key (`telperion-materials/src/inputs.rs`): the key differs, so the leaf's picture is baked again once. The numbers it is baked from do not hold the unit, so the picture is the same.
  - No reader changes the picture or the light.
- **A bunch is told by how many hang together** (`together`). A start of 30 florets would else hang 30 apples on one stalk. A large cluster keeps few of its flowers, a small one gets more.
- **R5.** On 28 Dec 2026 `--learn` read all 19 starts in 9 minutes and then took 48 more for their one picture, because it queued for the card before every tree. It runs again before the series.
- **R6.** `begin` hands the newest unfinished tree on by itself, with every look, so the next agent needs to know nothing; its looks and seconds stay counted. Two agents never write one tree, in one process or two, since each holds a lock on its folder: the second waits up to 30 s for a look half done, then begins its own. A tree left by another build of the engine is not taken up, since its measures would not repeat.
- The page is written by `~/.cache/telperion-species/_tools/series_page.py`, beside the tools that made the sheets. The list is `.flow/evidence/the-tree-maker-is-ready-for-a-series/SERIES.md`, which the page reads.

## Open Questions

None.
