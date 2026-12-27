# A growing tree needs a fraction of today's memory: result

27 Dec 2026, a MacBook shared with other work. **Planting 1,024 trees now takes at most about 2.3 GiB (2.4 GB), where it took 7.6 (8.2 GB).** Now: 2,245 MiB for the page's process by the system's own record of its peak, and 31 for the browser's others. Before: 7,754 to 7,832 MiB, read once a second on base ec36a29a8, so its true peak may be higher. The parts below were measured as they were built, by readings a second or 300 ms apart unless they say otherwise, and are compared only within their own table. Planting takes about 5 s longer. On the owner's desk 1.2 to 1.3 GB are left 2 s after the last tree, so the 1.5 GB bar is met there (R8); while planting it is not. The desk was read before the trees waited small and workers were replaced, and nothing here was measured again after the rebase onto the first landing.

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

Between years only the neighbours' crowns are held twice, as the last year took them and as the next will: a few numbers for each neighbour. The work buffers were let go only at a tree's last year, so the table of the standing forest never showed them.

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
- `generation_digest` for all 12 shipped species, two seeds each: every line equal, after 4 and after 6 as well (for 6 the base was given the new, empty field, since the digest reads field names).
- The packed bytes, which that digest does not cover: passing, last and with the near mesh, 12 species, two seeds, 28 cases, all equal across 5 and 6. They missed one: a tree of thin wood alone, at one to four years, lost its thinner runs from afar in 6. Found in review and repaired; `a_tree_of_thin_wood_alone_is_packed_with_every_run` holds it for every species at 1, 2 and 4 years.
5. A far crown is grouped without a matrix and a spread kept for every leaf; all level sizes are laid in one pass over the leaves.
6. A tree drawn only to be packed gets clusters for the wood the far tree is drawn with (14 mm and up) and one box round the rest.

5 and 6 bring the most a last pack has alive from 178 to 114 MB for a birch of 68 years, and from 167 to 141 for a spruce.

- Three tests' digests read the raw list, shed rows included, and were taken anew. One rosemary test looked for laterals that had since been shed; it now looks in the year they grow.
- `a_session_between_years_holds_only_its_living_tree` holds it.
- `a_year_whose_creep_ran_out_of_memory_ends_as_any_other` holds the retry after memory ran out: the creep is made up with the traits of its own year. It fails when the creep is lost or the session's traits are kept for it in place of the year's. The two differ only in a trait creep never reads, so the test cannot tell which of them creep is handed, and no tree was ever drawn wrong by the old way.

## R4: speed

The valley, natively, on 4 threads: 152.4 s of processor time before, 149.5 after 1 to 3. One run each. A pack takes as long after 5 and 6 as before, within about 2 % (birch 629 to 618 ms, spruce 659 to 652, best of five). The page's time to the last tree is in the next table.

## R5: the page

`GROW=1 node tests/browser/landscape-memory.mjs`, 1,024 trees, 1920x1080: the sum of `footprint` over the browser's processes, without the graphics process. The same page with each build's Wasm, MiB:

| run, in order | highest while planting | 2 s after the last tree | last tree, s |
|---|---|---|---|
| cuts 1 to 3 | 3,873 | 2,034 | 205 |
| cuts 1 to 4 | 3,720 | 2,469 | 187 |
| cuts 1 to 4 | 3,939 | 1,037 | 187 |
| base | 7,832 | 817 | 168 |
| cuts 1 to 4 | 3,846 | 995 | 171 |
| base | 7,754 | 1,369 | 178 |

- The last three ran in turn: 171 s stands between the base's 168 and 178. The first three ran earlier and slower, with no base beside them.
- Cut 4 shows no gain in the page: its runs lie on both sides of the run without it.
- The next table reads every 300 ms instead of every second (`EVERY=300`), so its peaks lie higher and are compared only with each other. Same page, MiB:

| run | highest while planting | 2 s after | highest later | last tree, s | at rest |
|---|---|---|---|---|---|
| cuts 1 to 4 | 4,746 | 868 | 1,022 | 245 | 407 |
| cuts 1 to 4 | 4,621 | 906 | 1,178 | 216 | 412 |
| cuts 1 to 6 | 3,312 | 982 | 1,433 | 208 | 453 |
| cuts 1 to 6 | 3,355 | 856 | 2,226 | 209 | 508 |

**Why the reading 2 s after the last tree is unsteady.** The camera keeps flying. Each near tree it comes to is grown again from its first year, in a worker of its own, up to twelve at once. Caught twice: 2,144 MiB at 6.3 s with twelve workers of 48 to 175 MiB, and 2,136 at 2 s with eleven or twelve of 85 to 192 (that run had the third cut in, see below). Another 200 to 500 MiB are buffers in the page's JavaScript. So the reading depends on what the camera meets in that moment. The browser is back at 407 to 508 once it rests. Cuts 5 and 6 make each such worker smaller; they do not cure this.

**Now a standing tree is grown again only when it fits.** Its need is taken as 57 times its far pack; four species at five ages needed 27 to 57 times. Those being grown again share 750 MiB, what 1.5 GB leaves beside the page. One always runs, and each frame the most pressing goes first. A worker that still grows the forest takes them as before. Two runs each, 1,024 trees, the camera flying for a minute after the last tree (`EVERY=300 TOUR=60`; these runs were made with a changed copy of the script, before it took the two):

| | before | before | now | now |
|---|---|---|---|---|
| 2 s after the last tree, MiB | 1,022 | 842 | 1,183 | 946 |
| highest in the minute, MiB | 2,404 | 2,367 | 1,331 | 1,243 |
| most workers at once | 12 | 12 | 6 | 6 |
| the nearest tree waits for its mesh, median, ms | 249 | 244 | 318 | 339 |
| the same, nine in ten under | 838 | 745 | 972 | 1,017 |
| the same, longest | 1,116 | 1,195 | 1,366 | 1,781 |
| any tree in view, median, ms | 402 | 381 | 618 | 501 |
| the same, nine in ten under | 1,357 | 1,285 | 3,534 | 3,018 |
| left the view before its mesh came | 77 | 75 | 145 | 162 |
| highest while planting, MiB | 3,192 | 3,243 | 3,170 | 3,241 |
| last tree, s | 179 | 198 | 184 | 190 |

The nearest tree waits about 80 ms longer at the median. Its wait counts from the moment it leads the list. The trees behind it pay: where many come into view at once they show their far mesh up to about 4 s. With 600 MiB the minute stayed under 1,182, and nine in ten waited 3.7 s.

## R6: ordering the large trees

669 of the 1,024 trees grow past 36 years. Each needs its neighbours' crowns of the year before, so all grow in step, and which worker has which tree changes nothing in the sum. Worked out from every tree's size in every year: a wave across the valley, one year later a neighbour, holds 1,033 to 1,091 MiB at its fullest against 1,087, and needs 72 to 84 rounds in place of 68. Not worth building.

## What is left

Twelve workers hold about 90 MiB of growing trees each. On top comes the last pack of each tree, and Wasm keeps its highest mark. In a worker of its own, a spruce of 68 years goes from 43 MiB to 160 for its last pack (205 before 5 and 6) and to 188 for its near mesh (265 before); a birch goes from 11 to 137.

- **The curve in the card's form: not built as proposed.** The far crown's cover, its limb map and the simplification read the curve in full precision, so the card's 32 bytes a point would change trees. Only the frames of thin runs could go without loss: about 24 MB for the spruce, through a public type used in about 50 files. Cut 6 is what came of it instead.
- **Letting the tree go before tracing: not built.** The trace reads the tree. The small form, letting the growing session go before its last drawing, was built, measured and dropped: 160 MiB with and without it, and a pack with its near mesh rose from 192 to 220. The freed room lies between things that live on.
- **Handing emptied buffers back at once in the page: built, measured, dropped.** JavaScript held 290 to 420 MiB with it (one run), 157 to 512 without (two).
- **The large trees in few workers: worked out, not built.** From the valley's own 1,024 trees, grown natively, with the room each one's packs need and the page's own times. All twelve workers are busy for about 200 of 208 s, three quarters of it packing, so a few workers can take only their share of the work.

  | large trees in | workers hold, MiB | busiest worker |
  |---|---|---|
  | all twelve, as now | 2,120 | 1.00 |
  | one | 2,006 | x1.10 |
  | two | 2,037 | x1.00 |
  | three | 2,042 | x1.10 |
  | three | 1,704 | x3.0 |

  No split within a tenth more time saves more than 5 %. The growing trees alone are 1,087 MiB wherever they stand, and the page about 450 beside its workers: with no room at all for packing that is 1.6 GB. Smaller trees in memory are needed for 1.5 GB, and are not enough (next section).
- **Replacing a worker after its largest pack: built since** (below).

## What the growing trees could hold

Worked out on paper first; what of it is built is in the next section. The valley's 1,024 trees in year 44, their fullest: 5,860,953 segments, 8,945,672 cohorts of shoots, 1,088 MiB. Each rule was compared bit for bit with every segment and cohort, and with all 12 shipped species, two seeds, every fifth year to 60 or to their own age. "Next" is a segment that carries its parent on, 87 % of them.

| what is held | bytes each | rule | holds | bytes after | saves, MiB | risk |
|---|---|---|---|---|---|---|
| cohort: leaf area | 8 | count x a shoot's leaf | all | 0 | 68 | low |
| cohort: wood | 8 | count x a shoot's wood of its year | all | 0, one number a year | 68 | low |
| cohort: count, birth year, padding | 8 | count fits 16 bits | all | 4 | 34 | low |
| dormant buds | 8 | stock x length, decayed once a year | all but 1 in the valley; Japanese maple 99.98 % | 0 | 45 | low |
| key | 8 | hashed from the parent's | all "next" | 0, others 8 | 39 | low |
| length of the path to the ground | 8 | parent's + own length | all "next" | 0, others 8 | 39 | low |
| physiological age | 8 | the parent's, a year on | all "next" | 0, others 8 | 39 | low |
| first cohort | 4 | the cohorts run on in order | all | 0 | 22 | low |
| drive | 4 | from the parent's and the key | all | 0 | 22 | low |
| recruitment | 4 | the parent's | all "next" | 0, others 4 | 19 | low |
| room kept in the segment list | 2 | nobody uses it | | 0 | 13 | low |
| most leaf ever carried | 8 | whole shoots x leaf, and the rounding | all | 6 | 11 | low |
| birth year | 2 | the parent's + 1 | 99.8 % of "next" | 0, others 2 | 10 | low |
| leaf density of the last year | 4 a cell | 77 % of the cells are zero | | 1 | 15 | low |
| **together** | | | | | **about 445** | |
| base, tip, heading, side | 48 | a third coordinate from the other two, and the rounding | 97 to 99 % | about 40, not worked out | up to 50 | middle |
| length, section, sapwood | 24 | none found | | 24 | 0 | |
| creep strain | 12 | none found | | 12 | 0 | |
| parent, order, flags, debt, wound, number of cohorts | 10 | | | 10 | 0 | |
| light of the last year | 4 a cell | none found | | 4 | 0 | |

Shed wood: none is held. The trees would go from 1,088 to about 640 MiB. Making length, section and sapwood 32-bit would save 67 more and change every tree.

A rule only holds where it was looked at. So a tree would be written small between its years and read back whole before the next: what a rule does not give back bit for bit is stored as it is, and no tree can change. The growth itself is not touched.

**What it is worth in the page.** One run with every worker's size read while planting, 1,024 trees, at the highest moment, 3,161 MiB: the workers 2,607 (197 to 269 each), JavaScript's buffers 195, the rest of the page 360. The trees are at most 1,088 of the workers' 2,607. The other 1,500 or more are room that packs and near meshes once took and Wasm never gives back. The workers are nearly that large by 110 s and keep it to the end, when few trees still grow. So the 445 would bring the page to about 2.7 GiB. With the page's own 555 and trees of 640, 1.5 GB leaves 235 MiB for all twelve workers to pack in, and one old tree's pack alone needs up to 116.

## A growing tree waits small

Built: the landscape's workers write a tree small after each job and read it back before the next. All rules of the table's upper part but the last year's leaf density. The valley's 1,024 trees natively, four threads, their fullest year (44):

| step | trees, MiB | read back, s | write, s | growing, s | crowns |
|---|---|---|---|---|---|
| before | 1,087 | 0 | 0 | 143 to 147 | e4e2ef9477f80cbb |
| cohorts | 916 | 1.2 | 1.3 | 143 | the same |
| and segments | **661** | 5.1 | 6.8 | 140 | the same |

All in seconds of processor time. The bud rule alone is 1.7 s for 44 MiB.

The page, 1,024 trees, one command and one definition:

| | highest while planting | its workers | last tree stands |
|---|---|---|---|
| before, one run | 3,161 MiB | 2,607 | 182.3 s |
| after, first run | 2,951 | not all read | 182.3 s |
| after, second run | 2,882 | 2,248 | 182.3 s |

- **Time in the page:** a timer in the first run's workers counted 37 s of writing and reading back in 2,076 s of work, 1.8 %, packs' own waking included. The limit was 3 %.
- **Less than was hoped:** 210 to 280 MiB, not the 426 the trees lost. The page is at its highest at 163 s, when few trees still grow, and what the workers then hold is room that packs once took.
- **The same trees:** a test rests all 12 shipped species after every year to 26, and two cut trees, and compares every field with the tree that never rested. Breaking one rule for the segments and one for the cohorts turned it red.
- **Out of memory:** a tree that cannot be written small waits as it is, and one that cannot be read back stays written. No test forces either.

## Ending swollen workers, on paper

Nothing built, and worked out before the trees waited small in the page: of that, 210 to 280 MiB are now had, so ending workers would bring the rest, at best about 1,150 MiB. A worker's memory never shrinks, so one that packed a large tree is ended after that job and a new one takes its place. The model deals 1,024 trees' measured held bytes and pack room to twelve workers, all in the same year, in the page's order. It has every worker ended once it is more than the given room above what it holds.

| ended when this much is spare | peak, trees at 916 MiB | peak, trees at 640 | ended, at 640 | starting them adds |
|---|---|---|---|---|
| never | 1,565 | 1,350 | 0 | 0 |
| 60 MiB | 1,533 | 1,298 | 110 | 0.8 s |
| **40 MiB** | **1,443** | **1,185** | **490** | **3.7 s** |
| 30 MiB | 1,406 | 1,143 | 1,155 | 8.7 s |
| 20 MiB | 1,381 | 1,163 | 3,328 | 25 s |
| after every job | 1,398 | 1,136 | 60,169 | 451 s |

Workers and trees together, MiB; the page's other 555 come on top. Between jobs each tree lies in the page in its small form, goes to whichever worker is free and comes back. That moves 31 GiB each way over the whole planting, 5 MiB for the largest tree (measured below: it costs memory, not time). The other way, trees staying in their worker and moved when it ends, has the same peak (1,187, 397 ended) but holds up to one worker's trees twice at each handover and needs the same portable form.

- **Copying, measured** with twelve workers and buffers of the modelled sizes, no growing: all 60,169 hand-overs take 3 s in and 7 s out of the workers' time. Years 42 to 46 at about the real pace, the page's process at its highest: 743 MiB with nothing copied, 1,376 with every job carrying its tree. About 110 of the difference is trees that grew, about 520 used buffers not collected yet. With 20 % slack and buffers used again about 370 remain. Emptying used buffers by hand took it to 11 GiB in the flat-out run. The real page may collect more often. So trees that stay in their worker and move only when it ends are the better way.
- **Start of a worker, measured:** its first birch of 30 years takes 350 to 361 ms, later ones 265 to 274, so about 0.09 s. One worker alone in a page; with twelve busy it is not measured.
- **What it brings:** about 1,740 MiB for the page at 40 MiB spare, against 3,161 today. **Not 1.5 GB (1,430 MiB):** 310 are missing, and ending workers more often finds at most 50 of them. The rest is the page's own 555 and twelve trees being packed at once.
- **How far to trust it:** never ending a worker gives 1,749 in the model with trees as they were, where the page's workers measured 2,607. The missing 860 are near meshes, holes in the memory and packs the model does not have. Ending a worker by its real size clears what is left of them after a job, not what a job takes while it runs. So 1,740 is the low end.
- **Needs:** a tree's whole state as bytes, the light, strain and random state too. Today `Resting` writes only part of it and the rest stays a Rust value.

## Ending swollen workers, built

A worker that ends a job more than 40 MiB above its trees is replaced. The next worker starts while the old one works on, fetches the trees from it directly between two jobs, and then the old one ends. Two at a time. The page, 1,024 trees, the same command and definition:

| | highest while planting | last tree stands | workers replaced |
|---|---|---|---|
| step 1 only | 2,951 and 2,882 MiB | 182.3 and 182.3 s | 0 |
| and workers replaced | **2,297 and 2,268** | 187.3 and 193.3 s | 716 and 745 |
| neither step, on `near-trees-grow-again-as-room-allows` (ebc4f6f83), one run | 3,203 | 176.9 s | 0 |
| both steps on it, one run | **2,237** | 197.2 s | 704 |

- **No tree refused** in any of the valley's runs, 64 or 1,024 trees. One that is would be named with its reason in the console, and its worker keeps all its trees and is not tried again until that tree stands.
- **Time: planting is slower, so R4 is not met.** 5 to 11 s more than step 1 alone, and 20 s more, 11 %, for both steps in the one pair of runs on the same base. Handing over holds a worker up for 71 to 74 ms at the median, 48 to 53 s of all workers' time together. The rest is new workers starting beside those that grow.
- **Far from the 1,740 on paper.** The model had no turns, no trees held twice and no buffers waiting to be collected, and a pack leaves room again right after a move. Without turns most of planting ran at about 1,750 to 2,000, but once all twelve were replaced at the same moment and the page stood at 2,828.
- **On the way there:** trees handed over one by one through the page's own thread gave 2,173 MiB and 222 s. Four at a time: 2,257 and 191.5 s, one run, no better than two within what runs differ.
- **After planting** the most in the first seconds of the tour is 1,066 and 1,010 MiB, from 1,279 and 1,264.

**Still above 1.5 GB by about 850 MiB.** What holds it: the page's own 555, trees growing at most 661, and the room of twelve packs at once.

## The time taken out again

Measured on the built site, not the dev server: only the landscape page, built the same way for both versions. The Mac was never quiet; foreign compilers took between a sixth and nearly two of its 14 cores.

- **The compiled module goes to every worker.** The page compiles it once. A new worker starts in 6 ms with 64 trees, before 85 to 142, and in 27 to 42 ms with 1,024.
- **A worker is replaced only when all together are too large**, the one with the most room first, not each by its own 40 MiB.
- **A tree is written small only after a year it grew.** A pack or a full mesh reads it and leaves it small as it was. A standing tree grown again for its near mesh, some 500 times while planting, was written and read after each of its years; now it stays awake.

What a threshold brings, one run each, in this order. The peak is the system's own record for the page's process (`phys_footprint_peak`); add about 31 MiB for the browser's others. The sampled peaks used until now miss short spikes and flattered the cut: 1,040 MiB there, 890 here.

| replaced past, together | peak, MiB | started | trees moved, worker s | last tree, s | a year grown again, ms |
|---|---|---|---|---|---|
| 480 MiB | 2,170 | 520 | 36 | 191.3 | 13.3 |
| 300 MiB | 2,219 | 805 | 59 | 202.3 | 13.6 |
| never | 2,794 | 0 | 0 | 205.4 | 14.4 |
| **800 MiB, built** | **2,245** | **264** | **17** | **208.5** | **14.2** |
| neither step (`fe8647e87`) | 3,183 | 0 | 0 | 203.7 | 14.3 |

The last column is how busy the Mac was: both versions do that work in the same way. Only the last three rows had the same.

Three pairs in alternating order, `56fa371d5` against neither step, sampled peaks:

| pair | last tree, s | peak, MiB | compilers beside it, cores | a year grown again, ms |
|---|---|---|---|---|
| 1, base first | 179.7 → 191.6 | 3,155 → 2,125 | 0.9 → 1.6 | 12.5 → 13.5 |
| 2, base second | 180.2 → 187.5 | 3,132 → 2,060 | 0.5 → 1.4 | 12.4 → 12.8 |
| 3, base first | 184.3 → 194.1 | 3,119 → 2,112 | 0.8 → 1.6 | 13.0 → 13.4 |

- **About 5 s more, measured beside other work, is accepted** (host, 27 Dec 2026). The pairs say 9.7 s more. Every new run of them had more compilers beside it. With each run divided by its own last column the difference is about 5 s, and the one neighbouring pair on an equally busy Mac says 4.8.
- **Where the rest sits,** in worker seconds, twelve to one second of planting: about 30 in the years, of which writing small and reading back is about 24 (9 % of a year, the same build with and without it), and 16 in moving trees. Writing a segment in one piece instead of field by field gained under 1 % and was dropped.
- **The threshold hardly moves the time.** Half the replacements save about 1.6 s on paper, less than two runs differ, and the peaks of 300, 480 and 800 lie within 75 MiB.

## What the page itself holds

At 150 s of planting, from the system's own list of the process, MiB:

| what | size | can it go |
|---|---|---|
| finished full meshes that wait for the card or a near place, 20 of them | 119 | partly: the page asks for as many as twelve while up to 18 wait |
| other buffers and the browser's own, 109 of it still there once every worker has ended | 153 | the 109 no |
| JavaScript of the page: every tree's history and the page | 41 | little |
| JavaScript of the workers | about 60 | little |
| compiled code and the engine's own | about 92 | only with a smaller module |
| the page's own Wasm | 60 | no |
| the browser's other processes | 31 | no |
| **together** | **about 555** | **70 to 120** |

Collecting garbage by hand at four moments freed nothing that showed. Packed years waiting for their frame, the first suspect, are 0 to 2 at a time.

**So the page's part does not bring 1.5 GB.** Without the meshes that wait the peak stays near 2.1 GiB. The workers hold about 1,400 of it: at most 661 are trees, the rest is room of packs.

## Standing trees kept small after the first time: no time gained

The tour's lap is 25 s, and each lap asks for the full mesh of the same 140 or so standing trees, 520 times while planting, 270 to 280 worker seconds. That was put down here to growing them again, and keeping them was expected to save 15 s. **That was wrong.** Built (`cac6c75e9`) and measured against the head before it, then taken out again (host, 27 Dec 2026). Three pairs in alternating order, the system's own peak:

| pair | last tree, s | peak, MiB | full meshes made | worker s for them |
|---|---|---|---|---|
| 1, kept first | 197 → 196 | 2,345 → 2,401 | 533 → 596 | 269 → 248 |
| 2, kept second | 212 → 220 | 2,245 → 2,327 | 518 → 628 | 280 → 299 |
| 3, kept first | 209 → 224 | 2,196 → 2,272 | 521 → 625 | 277 → 296 |
| mean | 206 → 213 | 2,262 → 2,333 | | |

- **Most of such a job is the mesh, not the growing.** A kept tree's takes 373 to 428 ms, one grown again 505 to 540. In node at 45 years a birch grows in 53 ms and its full mesh takes 486; a spruce 238 and 444.
- **What is saved is spent at once.** A mesh that is ready sooner leaves its worker free for the next, and the page asks for about 100 more.
- It costs about 70 MiB. Other work ran beside all six runs.
- The trees are the same: a test compares every pack and mesh of a kept tree, moved between workers and grown on, with the tree that never left.
- What would take those 20 s out is not making near meshes of standing trees until planting is done.

## R7: the live check, passed on the desk

`tests/browser/landscape.mjs`, 256 trees: both 55 ms limits missed at 100 ms, everything else passes. Master missed both on this Mac the same night, at 300 and 333 ms under more load. On the desk it passes (27 Dec 2026, 256 trees): 95th percentile between pictures 16.8 ms growing and 16.7 ms on the tour, limit 55, no errors, 16 full trees while moving.

With all steps it passes on the MacBook too: 95th percentile 50 ms while growing and on the tour, before the rebase.

## R8: the owner's desk, met

Read before trees waited small and workers were replaced.

27 Dec 2026, 12:27 to 12:38, `GROW=1 TOUR=40 node tests/browser/landscape-memory.mjs`, 1,024 trees, weighed once a second, MiB. Nothing else drew; another project's tests used the processor. The standing forest alone (#434) and master before it were read the same way that morning:

| | before #434 | #434 | now, run 1 | now, run 2 |
|---|---|---|---|---|
| 2 s after the last tree, bar 1,536 | 9,843 | 2,292 and 2,032 | **1,328** | **1,227** |
| highest while planting | 9,883 | 8,095 and 8,145 | 3,603 | 3,589 |
| highest in the 40 s of tour after | | | 1,499 | 1,529 |
| at rest | 9,783 | 683 and 618 | 723 | 744 |
| last tree, s | 304 | 257 and 299 | 243 | 282 |

Six workers made near trees then, 4 to 108 MiB each. The highest on tour stays under the bar by 7 MiB in the second run, so it has no room to spare there.

The waits of the near trees were not read on the desk: the script written for it took a tree that had come for one that had left. The MacBook's (R5) stand.

## R9: the grove

It asks the pool before each near tree, in order, and stops at the first that does not fit (`grove-forest.test.ts`). While a worker still has trees to grow whole, a near tree goes there at once and passes the ones waiting, as before (`landscape-pool.test.ts`).

## Pictures slow as planted trees pile up, on master too

The desk, 27 Dec 2026, trees planted 20 a round before the ground camera, median milliseconds between pictures while a round is planted. Other work ran beside it, so read the rise and not the single figures.

| planted | master, valley of 256 | #434, valley of 256 | master, valley of 64 | #434, valley of 64 |
|---|---|---|---|---|
| 20 | 33 | 33 | 33 | 33 |
| 40 | 67 | 67 | 67 | 67 |
| 100 | 83 | 100 | | |
| 140 | 100 | 100 | | |
| 180 | 133 | 133 | | |
| 220 | 133 | 150 | | |

Script stays at 2 to 6 ms, so the time goes to drawing. It is not new with the standing trees.
