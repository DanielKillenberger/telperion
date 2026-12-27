# A growing tree needs a fraction of today's memory: result so far

27 Dec 2026, a MacBook three other workers shared (load 15 to 27). Base ec36a29a8. The highest moment while planting 1,024 trees falls from 7.8 to 3.8 GB. The 1.5 GB bar is not reached.

## R1: what the growing valley holds

All 1,024 trees grown natively in step under their neighbours. Year 40; the fullest is year 43 or 44 with 4,358 MiB before and 1,087 now. MiB:

| part | before | now | who reads it |
|---|---|---|---|
| sag's work buffers | 1,293 | 0 | nobody after the year |
| the solver's work buffers | 1,165 | 0 | nobody after the year |
| leaf deposits, light's work buffers | 212 | 0 | nobody after the year |
| segments that live | 758 | 758 | every later year, and the pack |
| shed segments | 144 | 0 | nobody |
| empty room in the segment list | 459 | 13 | nobody |
| cohorts of shoots | 205 | 205 | every later year, and the pack |
| creep strain | 80 | 67 | every later year |
| last year's light and leaf density | 40 | 40 | the pack only; each year makes its own |
| **all** | **4,357** | **1,084** | |

Nothing is held twice between years. The work buffers were let go only at a tree's last year, so the table of the standing forest never showed them.

One tree, the valley's oldest of each species at the end of a year, MiB before / now, and the most within that year:

| age | spruce | most | oak | most | birch | most |
|---|---|---|---|---|---|---|
| 20 | 1.9 / 0.5 | 2.7 / 2.0 | 0.15 / 0.04 | 0.22 / 0.17 | 0.29 / 0.08 | 0.42 / 0.33 |
| 40 | 13.0 / 2.9 | 18.6 / 12.1 | 1.0 / 0.3 | 1.4 / 1.1 | 1.9 / 0.5 | 2.7 / 2.1 |
| 60 | 28.4 / 6.8 | 42.0 / 28.3 | 2.5 / 0.7 | 3.7 / 2.8 | 4.1 / 1.2 | 5.9 / 4.6 |

Creep now starts after the year has let go of its lists: 33.9 for the oldest spruce at 68, not 36.8 (50.2 at first).

Wider than needed: a segment is 136 bytes, seven of its fields 64-bit. Narrowing them changes the trees, so it was left.

## R2, R3: what was cut, and that no tree changed

1. The work buffers go when a growth call returns: 2,670 MiB.
2. Segments take exactly the room the year needs: about 446.
3. Shed wood leaves the list in the year it falls: 144, and 13 of strain.
4. A pack counts its curve's points and clusters before it takes room for them: 220 to 169 MB for an old spruce, 196 to 178 for an old birch.

- One hash over the living state of all 1,024 trees at their last year, 4f9b4dc690827514 before and after 1 to 3. It covers every field, cohort and strain, and each year feeds the neighbours' next.
- `generation_digest` for all 12 shipped species, two seeds each: every line equal, after 4 as well.
- Three tests' digests read the raw list, shed rows included, and were taken anew. One rosemary test looked for laterals that had since been shed; it now looks in the year they grow.
- `a_session_between_years_holds_only_its_living_tree` holds it.

## R4: speed

The valley, natively, on 4 threads: 152.4 s of processor time before, 149.5 after 1 to 3. One run each. The page's time to the last tree is in the next table.

## R5: the page

`GROW=1 node tests/browser/landscape-memory.mjs`, 1,024 trees, 1920x1080: the sum of `footprint` over the browser's processes, without the graphics process. The same page with each build's Wasm, MiB:

| run, in order | highest while planting | 2 s after the last tree | last tree, s |
|---|---|---|---|
| cuts 1 to 3 | 3,873 | 2,034 | 205 |
| all cuts | 3,720 | 2,469 | 187 |
| all cuts | 3,939 | 1,037 | 187 |
| base | 7,832 | 817 | 168 |
| all cuts | 3,846 | 995 | 171 |
| base | 7,754 | 1,369 | 178 |

- The last three ran in turn: 171 s stands between the base's 168 and 178. The first three ran earlier and slower, with no base beside them.
- Cut 4 shows no gain in the page: its runs lie on both sides of the run without it.
- **The reading 2 s after the last tree is not steady.** Two of four runs were over 1.5 GB; five base runs (two here, three for the spec before) read 0.8 to 1.4. The cause was not found. Near trees grown again in several workers at that moment would explain it, but that was not measured. Ten seconds and more later all are at 370 to 502.

## R6: ordering the large trees

669 of the 1,024 trees grow past 36 years. Each needs its neighbours' crowns of the year before, so all grow in step, and which worker has which tree changes nothing in the sum. Worked out from every tree's size in every year: a wave across the valley, one year later a neighbour, holds 1,033 to 1,091 MiB at its fullest against 1,087, and needs 72 to 84 rounds in place of 68. Not worth building.

## What is left

Twelve workers hold about 90 MiB of growing trees each. The rest is the last pack of each tree: an old spruce grows in 43 MiB of Wasm and climbs to 205 to pack 3.4 MB; a birch goes from 11 to 213. Wasm keeps its highest mark, and every worker packs such trees. 1.5 GB leaves a worker about 100 MiB in all. Estimates for the last pack, from what is alive at its highest moment:

| next cut | saves in a worker | what it takes |
|---|---|---|
| group a crown without a matrix and a spread kept for every leaf, and one level at a time | 60 to 100 MB, broadleaves | rework of `steps/crown.rs`; same bytes possible, time unknown |
| trace the curve in the card's own 32 bytes a point, not 96, a stretch at a time | 50 to 70 MB, spruce | the crown's cover reads the curve too; same bytes to be shown |
| place the leaves, let the tree go, then trace | 30 to 40 MB, spruce | the trace reads the tree, so it needs a slimmer copy |
| replace a worker after its largest pack, its trees carried over | the high mark itself, all species | a session that can be written out and read back; its time is unknown |

The first two together would bring a worker to 110 to 150 MiB and the browser to about 1.6 to 2.1 GB. The fourth on top is what could reach 1.5.

## R7: the live check, open

`tests/browser/landscape.mjs`, 256 trees: both 55 ms limits missed at 100 ms, everything else passes. Master missed both on this Mac the same night, at 300 and 333 ms under more load. It needs the desk.
