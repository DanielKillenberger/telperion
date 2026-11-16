# The generator counted by axis length, 16 Nov 2026

Measured 16 Nov 2026, 20:25 to 20:44 Zurich time, by a dispatched Opus worker for the host, against GENERATOR-READ.md sections 3 to 5. Counts and instruction counts only; no seconds are reported, as the desk's load was 10 to 30.

## Probe and commands

- Base: `goal/fn-321-020-one-grown-tree-at-any-scale-in` at `0b9d12ff4`.
- Probe branch: `fn-351-genread-probe` in `.worktrees/genread`, last commit `dafa87a45`, local only. `a69bde866` adds the probe; `dafa87a45` adds the twins' cross-check against the grower's `successor` lists.
- The counting sits behind the `telperion-space` feature `genread-probe` (`grow/genread.rs`, `grow/genread_report.rs`, hooks in `grow.rs`, `parallel.rs`, `cycle/passes.rs`, `cycle/compact.rs`, `draw.rs`, `sketch.rs`, `settle.rs`). Each axis made gets a probe id held beside the grower's axes and renamed with them at compaction, so a retired or compacted axis's tallies are kept. The E switch (`GENREAD_SKIP_ALLOT=1`, read once) is not behind the feature.
- Builds, each in the queue: `telperion-heavy 8 --threads 4 -- cargo build --profile ci -p telperion-core --example early --features telperion-space/genread-probe` (probe), and the same without `--features` (plain). The pure base's `early` was built from `0b9d12ff4` in the same worktree.
- A and B: `telperion-heavy 8 --threads 1 -- timeout 1800 env RAYON_NUM_THREADS=1 early-probe three <preset> <age> <seed> cycle`, one tree at a time.
- E: `telperion-heavy 8 --threads 1 -- timeout 1800 env RAYON_NUM_THREADS=1 GENREAD_SKIP_ALLOT=<0|1> python3 .flow/evidence/fn-351-020-the-release-candidate/count.py early-plain three <preset> <age> 1 cycle`, three runs a side, the sides in turn.
- E's test: `telperion-heavy 8 --threads 4 -- env GENREAD_SKIP_ALLOT=1 cargo test --profile ci -p telperion-core --lib every_preset_grows_the_tree_it_grew_at_sixteen` (the test is in `crates/telperion-core/src/pipeline/cycle_cost_tests.rs`).
- C: as A and B, with `GENREAD_C=1`.

## The tree is the same with counting on

Oak at 40, seed 1001: the digest is `8411091564324910132` from the pure base's `early` (`0b9d12ff4`), from the probe branch built plain, and from the probe branch built with `genread-probe`. SPEED-ROUND-2.md's `15453902402947031023` was read at `7685ee85b`; the base has moved since, and that number was not reproduced here. Every other tree's digest under counting is in the run check below; for the seven trees E ran, it equals the plain build's digest in E's table.

On every tree the probe's sum of nodes laid equals the engine's `grown` count, the probe's kept axes and nodes equal the settled tree's, and each year the probe's count of leaf deposits equals the length of the year's leaf list (an assertion). No axis was left without a length.

## Definitions

- **Length**: `Pencil::path_end() - Pencil::root`, metres, read from the axis's pencil when its records are let go at compaction, or at the settle for those still held: the length at the last time it was laid. SHORT is under 0.5 m (`light::CELL`), LONG is 0.5 m or more. An axis with no pencil, or a pencil that laid nothing, has length 0 and is SHORT. Every count is classed by that final length.
- **Nodes laid**: phytomers added to the axis, read after each year's units. **Units grown**: entries added to its `draws.units`.
- **Leaf deposits**: entries pushed for the axis in `Grower::deposit` (its year's phytomers, and older phytomers still in leaf where an age keeps leaf past a year).
- **Wood visits**: the axis's phytomers in each year's `girth::lay` where the axis is not closed, summed over years.
- **Balance decisions**: the axis as a lateral with `decides: true` in `balance_one`, summed over years.
- **Kept at the settle**: present after `shed_past`, matched in order to the held axes by lineage, birth and PA.
- **Years lived**: the last cycle in which the axis added a node or a unit, minus its `birth`; 0 for an axis that never grew.
- **Bore**: a child axis with `Origin::Lateral` (woken buds included); a child with `Origin::Continuation` or `Origin::Relay`; a `Sleeper` recorded with the axis as `parent`.
- **Vigour at the settle** (B1): `Axis::vigour` after `assign`, before shed, over the held axes not retired (neither a retired root nor inside one); nodes are the phytomers they hold then. **Made presence** (B2): `draws.birth[0] * draws.birth[1]` when the axis is taken into the tree, before `mark` scales a woken bud's share; nodes are those it laid by the end. "1 (whole)" is exactly 1.0; "0.5 to under 1" is 0.5 up to, not including, 1.0.
- **Twins** (B3, B4): axes with two successors, counted from their children's origins and checked against `successor[i].len() == 2` in the grower's lists. A relay's subtree nodes are summed up the probe's parent links at the end, so they include retired and compacted descendants.

## Results: A and B

### Run check

| tree | digest | nodes laid (probe) | grown (engine) | kept nodes | kept axes | axes made | unharvested |
|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 3821892227947260491 | 2,658,308 | 2,658,308 | 1,115,420 | 292,083 | 765,896 | 0 |
| european-beech 40 s1 | 8253190247892879843 | 832,091 | 832,091 | 485,877 | 35,541 | 59,364 | 0 |
| silver-birch 40 s1 | 924366766141354447 | 737,052 | 737,052 | 262,553 | 36,823 | 90,103 | 0 |
| date-palm 40 s1 | 1114696420822288629 | 480 | 480 | 480 | 1 | 1 | 0 |
| ordinary 40 s1 | 13696349184730335859 | 231,981 | 231,981 | 96,110 | 14,992 | 38,461 | 0 |
| oregon-white-oak 40 s1 | 2109288929179543215 | 999,935 | 999,935 | 353,937 | 53,210 | 146,711 | 0 |
| oregon-white-oak 40 s1001 | 8411091564324910132 | 912,157 | 912,157 | 326,166 | 51,271 | 136,804 | 0 |
| oregon-white-oak 40 s1234 | 10487481290484627958 | 1,556,717 | 1,556,717 | 627,310 | 113,650 | 290,305 | 0 |
| oregon-white-oak 80 s1001 | 18216655504935652994 | 9,276,877 | 9,276,877 | 1,885,934 | 275,877 | 1,437,125 | 0 |
| telperion 82 s1 | 2601228955259548084 | 19,297,354 | 19,297,354 | 5,352,548 | 337,133 | 1,113,569 | 0 |
| laurelin 80 s1 | 13525915199661080357 | 17,644,457 | 17,644,457 | 5,109,439 | 324,549 | 1,027,394 | 0 |

### A1. SHORT axes (length under 0.5 m)

| tree | axes made | nodes laid | units grown | leaf deposits | wood visits | balance decisions | axes kept | nodes kept | share of nodes laid | share of deposits | share of wood visits | share of decisions | share of nodes kept |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 765,622 | 2,646,147 | 1,296,278 | 5,694,893 | 7,969,348 | 1,537,281 | 291,809 | 1,103,259 | 99.5% | 98.9% | 98.0% | 99.7% | 98.9% |
| european-beech 40 s1 | 58,811 | 807,008 | 204,401 | 807,008 | 3,793,908 | 260,273 | 35,012 | 461,574 | 97.0% | 97.0% | 94.5% | 97.7% | 95.0% |
| silver-birch 40 s1 | 86,581 | 622,235 | 244,841 | 622,235 | 1,974,078 | 286,572 | 34,430 | 186,160 | 84.4% | 84.4% | 67.6% | 89.4% | 70.9% |
| date-palm 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% | 0.0% | 0.0% | unknown | 0.0% |
| ordinary 40 s1 | 38,147 | 210,619 | 78,727 | 210,619 | 705,022 | 109,353 | 14,689 | 75,481 | 90.8% | 90.8% | 75.2% | 95.7% | 78.5% |
| oregon-white-oak 40 s1 | 145,931 | 965,696 | 234,806 | 965,696 | 2,589,247 | 328,448 | 52,552 | 324,313 | 96.6% | 96.6% | 88.1% | 97.0% | 91.6% |
| oregon-white-oak 40 s1001 | 135,937 | 874,947 | 212,701 | 874,947 | 2,308,569 | 299,035 | 50,521 | 293,846 | 95.9% | 95.9% | 86.2% | 96.5% | 90.1% |
| oregon-white-oak 40 s1234 | 288,462 | 1,488,588 | 358,562 | 1,488,588 | 4,140,044 | 570,186 | 112,067 | 567,388 | 95.6% | 95.6% | 87.2% | 96.6% | 90.4% |
| oregon-white-oak 80 s1001 | 1,428,956 | 8,949,187 | 2,171,425 | 8,949,187 | 26,616,939 | 3,334,260 | 271,803 | 1,703,844 | 96.5% | 96.5% | 86.0% | 96.6% | 90.3% |
| telperion 82 s1 | 1,103,720 | 18,778,918 | 4,757,311 | 18,778,918 | 102,956,038 | 6,352,619 | 329,831 | 4,972,335 | 97.3% | 97.3% | 93.0% | 97.3% | 92.9% |
| laurelin 80 s1 | 1,018,264 | 17,166,867 | 4,349,369 | 17,166,867 | 93,566,695 | 5,798,591 | 317,593 | 4,749,304 | 97.3% | 97.3% | 93.0% | 97.4% | 93.0% |

### A2. LONG axes (length 0.5 m or more)

| tree | axes made | nodes laid | units grown | leaf deposits | wood visits | balance decisions | axes kept | nodes kept | share of nodes laid | share of deposits | share of wood visits | share of decisions | share of nodes kept |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 274 | 12,161 | 3,005 | 64,929 | 160,083 | 5,224 | 274 | 12,161 | 0.5% | 1.1% | 2.0% | 0.3% | 1.1% |
| european-beech 40 s1 | 553 | 25,083 | 3,927 | 25,083 | 218,931 | 6,211 | 529 | 24,303 | 3.0% | 3.0% | 5.5% | 2.3% | 5.0% |
| silver-birch 40 s1 | 3,522 | 114,817 | 22,315 | 114,817 | 947,367 | 33,879 | 2,393 | 76,393 | 15.6% | 15.6% | 32.4% | 10.6% | 29.1% |
| date-palm 40 s1 | 1 | 480 | 40 | 9,840 | 9,840 | 0 | 1 | 480 | 100.0% | 100.0% | 100.0% | unknown | 100.0% |
| ordinary 40 s1 | 314 | 21,362 | 4,043 | 21,362 | 232,265 | 4,905 | 303 | 20,629 | 9.2% | 9.2% | 24.8% | 4.3% | 21.5% |
| oregon-white-oak 40 s1 | 780 | 34,239 | 6,807 | 34,239 | 350,868 | 10,214 | 658 | 29,624 | 3.4% | 3.4% | 11.9% | 3.0% | 8.4% |
| oregon-white-oak 40 s1001 | 867 | 37,210 | 7,416 | 37,210 | 370,530 | 10,847 | 750 | 32,320 | 4.1% | 4.1% | 13.8% | 3.5% | 9.9% |
| oregon-white-oak 40 s1234 | 1,843 | 68,129 | 13,733 | 68,129 | 606,579 | 19,797 | 1,583 | 59,922 | 4.4% | 4.4% | 12.8% | 3.4% | 9.6% |
| oregon-white-oak 80 s1001 | 8,169 | 327,690 | 66,468 | 327,690 | 4,319,197 | 118,617 | 4,074 | 182,090 | 3.5% | 3.5% | 14.0% | 3.4% | 9.7% |
| telperion 82 s1 | 9,849 | 518,436 | 80,242 | 518,436 | 7,796,126 | 173,589 | 7,302 | 380,213 | 2.7% | 2.7% | 7.0% | 2.7% | 7.1% |
| laurelin 80 s1 | 9,130 | 477,590 | 73,928 | 477,590 | 7,033,335 | 157,590 | 6,956 | 360,135 | 2.7% | 2.7% | 7.0% | 2.6% | 7.0% |

### A3. SHORT axes that bear something

| tree | bore a lateral: axes | their nodes | bore a continuation or relay: axes | their nodes | had a sleeping bud: axes | their nodes | any of the three: axes | their nodes |
|---|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 30,491 | 496,113 | 11,138 | 285,532 | 38 | 404 | 30,728 | 496,123 |
| european-beech 40 s1 | 8,303 | 113,092 | 141 | 3,218 | 0 | 0 | 8,307 | 113,109 |
| silver-birch 40 s1 | 2,216 | 19,802 | 110 | 1,422 | 141 | 2,360 | 2,217 | 19,802 |
| date-palm 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ordinary 40 s1 | 11,311 | 98,937 | 8,716 | 48,167 | 110 | 4,905 | 15,807 | 120,267 |
| oregon-white-oak 40 s1 | 12,587 | 217,942 | 700 | 15,727 | 9 | 110 | 12,595 | 217,946 |
| oregon-white-oak 40 s1001 | 11,879 | 199,710 | 599 | 12,381 | 0 | 0 | 11,880 | 199,710 |
| oregon-white-oak 40 s1234 | 27,275 | 430,848 | 2,377 | 47,495 | 6 | 176 | 27,280 | 430,855 |
| oregon-white-oak 80 s1001 | 119,428 | 2,150,756 | 9,316 | 221,358 | 4 | 43 | 119,439 | 2,150,756 |
| telperion 82 s1 | 140,705 | 2,067,761 | 1,532 | 31,282 | 0 | 0 | 140,813 | 2,068,406 |
| laurelin 80 s1 | 130,275 | 1,909,242 | 1,409 | 29,077 | 0 | 0 | 130,370 | 1,909,809 |

### A4. SHORT axes by nodes laid

| tree | 0 | 1 | 2 | 3 | 4 | 5 | 6-10 | over 10 |
|---|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 140,081 | 917 | 115,685 | 2,375 | 480,819 | 714 | 5,846 | 19,185 |
| european-beech 40 s1 | 11,251 | 0 | 0 | 3,223 | 3,197 | 2,591 | 8,716 | 29,833 |
| silver-birch 40 s1 | 18,442 | 0 | 6,675 | 6,790 | 3,039 | 5,836 | 16,843 | 28,956 |
| date-palm 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ordinary 40 s1 | 5,450 | 693 | 1,426 | 2,323 | 4,581 | 6,666 | 12,730 | 4,278 |
| oregon-white-oak 40 s1 | 45,204 | 0 | 0 | 9,613 | 10,626 | 10,501 | 26,734 | 43,253 |
| oregon-white-oak 40 s1001 | 43,969 | 0 | 0 | 8,993 | 9,782 | 9,879 | 24,572 | 38,742 |
| oregon-white-oak 40 s1234 | 122,243 | 0 | 0 | 19,856 | 22,314 | 22,467 | 44,377 | 57,205 |
| oregon-white-oak 80 s1001 | 487,466 | 0 | 0 | 97,056 | 104,257 | 104,456 | 249,334 | 386,387 |
| telperion 82 s1 | 163,274 | 0 | 0 | 49,430 | 48,987 | 42,886 | 143,939 | 655,204 |
| laurelin 80 s1 | 152,221 | 0 | 0 | 45,802 | 45,643 | 39,930 | 134,108 | 600,560 |

### A5. SHORT axes by years lived (last growth cycle minus birth)

| tree | 0 | 1 | 2 | 3 | 4 | 5 | 6-10 | over 10 |
|---|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 140,081 | 117,292 | 482,417 | 2,307 | 2,197 | 2,172 | 15,968 | 3,188 |
| european-beech 40 s1 | 11,251 | 9,165 | 7,562 | 6,220 | 5,088 | 7,615 | 8,712 | 3,198 |
| silver-birch 40 s1 | 18,442 | 14,640 | 11,554 | 8,612 | 6,786 | 5,241 | 21,300 | 6 |
| date-palm 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ordinary 40 s1 | 5,284 | 5,464 | 16,581 | 5,135 | 4,298 | 1,320 | 26 | 39 |
| oregon-white-oak 40 s1 | 45,204 | 30,806 | 20,951 | 41,157 | 1,384 | 6,131 | 247 | 51 |
| oregon-white-oak 40 s1001 | 43,969 | 28,733 | 19,247 | 36,983 | 1,219 | 5,549 | 201 | 36 |
| oregon-white-oak 40 s1234 | 122,243 | 64,845 | 37,478 | 49,995 | 3,039 | 10,074 | 678 | 110 |
| oregon-white-oak 80 s1001 | 487,466 | 306,297 | 198,027 | 359,036 | 11,517 | 62,866 | 2,923 | 824 |
| telperion 82 s1 | 163,274 | 143,034 | 124,062 | 106,145 | 91,116 | 159,787 | 203,182 | 113,120 |
| laurelin 80 s1 | 152,221 | 133,031 | 115,419 | 98,716 | 83,998 | 146,999 | 186,235 | 101,645 |

### B1. Axes at the settle (after assign, before shed, retired ones left out) by assigned vigour: axes / nodes

| tree | under 0.01 | 0.01 to 0.1 | 0.1 to 0.5 | 0.5 to under 1 | 1 (whole) | over 1 |
|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 39 / 111 | 500 / 1,928 | 2,147 / 7,900 | 2,733 / 9,501 | 327,115 / 1,229,433 | 0 / 0 |
| european-beech 40 s1 | 13 / 142 | 78 / 1,095 | 436 / 5,570 | 568 / 7,450 | 37,358 / 517,677 | 0 / 0 |
| silver-birch 40 s1 | 6 / 36 | 50 / 437 | 231 / 2,032 | 260 / 2,616 | 41,275 / 298,074 | 0 / 0 |
| date-palm 40 s1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 480 | 0 / 0 |
| ordinary 40 s1 | 10 / 40 | 75 / 349 | 310 / 1,690 | 490 / 2,577 | 16,140 / 103,188 | 0 / 0 |
| oregon-white-oak 40 s1 | 16 / 132 | 149 / 1,226 | 595 / 4,231 | 789 / 5,825 | 60,973 / 404,901 | 0 / 0 |
| oregon-white-oak 40 s1001 | 21 / 187 | 131 / 894 | 580 / 3,905 | 779 / 6,010 | 58,623 / 368,733 | 0 / 0 |
| oregon-white-oak 40 s1234 | 31 / 163 | 299 / 2,040 | 1,262 / 7,772 | 1,577 / 10,319 | 131,413 / 708,498 | 0 / 0 |
| oregon-white-oak 80 s1001 | 71 / 513 | 755 / 5,884 | 3,246 / 23,982 | 4,076 / 31,164 | 325,694 / 2,211,040 | 0 / 0 |
| telperion 82 s1 | 84 / 1,406 | 1,075 / 17,305 | 4,041 / 66,126 | 5,310 / 85,937 | 365,396 / 5,939,265 | 0 / 0 |
| laurelin 80 s1 | 81 / 1,282 | 1,007 / 16,055 | 3,882 / 62,676 | 5,146 / 82,751 | 351,657 / 5,665,897 | 0 / 0 |

### B2. Every axis ever made, by made presence (birth[0] x birth[1]): axes / nodes laid

| tree | under 0.01 | 0.01 to 0.1 | 0.1 to 0.5 | 0.5 to under 1 | 1 (whole) | over 1 | nodes laid under 1: share |
|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 102 / 340 | 1,086 / 3,763 | 4,983 / 16,781 | 6,325 / 21,020 | 753,400 / 2,616,404 | 0 / 0 | 1.6% |
| european-beech 40 s1 | 18 / 223 | 129 / 1,786 | 688 / 8,990 | 859 / 11,285 | 57,670 / 809,807 | 0 / 0 | 2.7% |
| silver-birch 40 s1 | 8 / 50 | 94 / 819 | 442 / 3,844 | 548 / 5,678 | 89,011 / 726,661 | 0 / 0 | 1.4% |
| date-palm 40 s1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 1 / 480 | 0 / 0 | 0.0% |
| ordinary 40 s1 | 20 / 83 | 170 / 783 | 753 / 3,757 | 1,231 / 5,330 | 36,287 / 222,028 | 0 / 0 | 4.3% |
| oregon-white-oak 40 s1 | 34 / 263 | 313 / 2,356 | 1,354 / 9,909 | 1,757 / 13,131 | 143,253 / 974,276 | 0 / 0 | 2.6% |
| oregon-white-oak 40 s1001 | 39 / 255 | 296 / 2,171 | 1,262 / 8,961 | 1,672 / 12,650 | 133,535 / 888,120 | 0 / 0 | 2.6% |
| oregon-white-oak 40 s1234 | 71 / 378 | 620 / 4,150 | 2,739 / 16,290 | 3,424 / 21,245 | 283,451 / 1,514,654 | 0 / 0 | 2.7% |
| oregon-white-oak 80 s1001 | 346 / 2,563 | 3,076 / 22,095 | 13,583 / 96,205 | 16,986 / 120,710 | 1,403,134 / 9,035,304 | 0 / 0 | 2.6% |
| telperion 82 s1 | 281 / 5,246 | 2,852 / 49,431 | 12,057 / 207,675 | 15,526 / 274,008 | 1,082,853 / 18,760,994 | 0 / 0 | 2.8% |
| laurelin 80 s1 | 264 / 4,846 | 2,601 / 44,673 | 11,116 / 189,711 | 14,326 / 250,820 | 999,087 / 17,154,407 | 0 / 0 | 2.8% |

### B3. Twins (an axis with two successors)

| tree | pairs | continuation + relay | relay + relay | continuation + continuation | over two | relays' own nodes | relays' subtree nodes | subtree share of nodes laid |
|---|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| european-beech 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| silver-birch 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| date-palm 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| ordinary 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| oregon-white-oak 40 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| oregon-white-oak 40 s1001 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| oregon-white-oak 40 s1234 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| oregon-white-oak 80 s1001 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| telperion 82 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |
| laurelin 80 s1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |

### B4. The relay of each twin pair by its made presence: relays / own nodes / subtree nodes

| tree | under 0.01 | 0.01 to 0.1 | 0.1 to 0.5 | 0.5 to under 1 | 1 (whole) | over 1 |
|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| european-beech 40 s1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| silver-birch 40 s1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| date-palm 40 s1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| ordinary 40 s1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| oregon-white-oak 40 s1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| oregon-white-oak 40 s1001 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| oregon-white-oak 40 s1234 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| oregon-white-oak 80 s1001 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| telperion 82 s1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| laurelin 80 s1 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |


## Results: E, the allotment skipped where no age sets `shade_size`

Digests from the plain build under `count.py`; instructions are user-space instructions of the whole process (growth with its census, the settle, and the example's digest of the tree), one thread, median of three runs a side. The oak sets `shade_size`, so there the switch skips nothing.

| tree | digest, allotment run | digest, allotment skipped | equal | runs a side | instructions, run (median) | instructions, skipped (median) | saved |
|---|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 3821892227947260491 | 3821892227947260491 | yes | 3 / 3 | 63,178,386,385 | 62,353,813,534 | 824,572,851 (1.31%) |
| european-beech 40 s1 | 8253190247892879843 | 8253190247892879843 | yes | 3 / 3 | 16,835,489,760 | 16,698,143,569 | 137,346,191 (0.82%) |
| silver-birch 40 s1 | 924366766141354447 | 924366766141354447 | yes | 3 / 3 | 12,304,108,762 | 12,134,019,024 | 170,089,738 (1.38%) |
| date-palm 40 s1 | 1114696420822288629 | 1114696420822288629 | yes | 3 / 3 | 34,826,807 | 34,741,091 | 85,716 (0.25%) |
| telperion 82 s1 | 2601228955259548084 | 2601228955259548084 | yes | 3 / 3 | 231,156,645,227 | 227,835,132,869 | 3,321,512,358 (1.44%) |
| laurelin 80 s1 | 13525915199661080357 | 13525915199661080357 | yes | 3 / 3 | 217,141,809,661 | 214,106,801,627 | 3,035,008,034 (1.40%) |
| oregon-white-oak 40 s1 | 2109288929179543215 | 2109288929179543215 | yes | 3 / 3 | 16,370,786,812 | 16,370,784,084 | 2,728 (0.00%) |

Each run's instructions:

- norway-spruce 40 s1, skip 0: 63,178,430,121, 63,178,386,385, 63,178,364,859
- norway-spruce 40 s1, skip 1: 62,353,851,694, 62,353,801,193, 62,353,813,534
- european-beech 40 s1, skip 0: 16,835,489,760, 16,835,485,686, 16,835,494,748
- european-beech 40 s1, skip 1: 16,698,143,569, 16,698,140,884, 16,698,147,294
- silver-birch 40 s1, skip 0: 12,304,108,762, 12,304,109,346, 12,304,106,132
- silver-birch 40 s1, skip 1: 12,134,011,844, 12,134,019,024, 12,134,020,029
- date-palm 40 s1, skip 0: 34,820,666, 34,826,807, 34,826,950
- date-palm 40 s1, skip 1: 34,741,091, 34,741,699, 34,740,786
- telperion 82 s1, skip 0: 231,156,645,227, 231,156,607,061, 231,156,730,002
- telperion 82 s1, skip 1: 227,835,094,041, 227,835,199,049, 227,835,132,869
- laurelin 80 s1, skip 0: 217,141,809,661, 217,141,839,613, 217,141,788,259
- laurelin 80 s1, skip 1: 214,106,799,594, 214,106,801,627, 214,106,803,994
- oregon-white-oak 40 s1, skip 0: 16,370,786,812, 16,370,800,826, 16,370,782,936
- oregon-white-oak 40 s1, skip 1: 16,370,784,568, 16,370,784,084, 16,370,782,663

`every_preset_grows_the_tree_it_grew_at_sixteen` with `GENREAD_SKIP_ALLOT=1`: passed (1 passed, 0 failed; run at 20:26).

## Results: C, the light with short shoots' leaves at their base

Each year, beside the year's true light read, a second field was built from a second leaf list in which every leaf on an axis whose length so far (after that year's layout) is under 0.5 m is deposited at that axis's base (`Axis::base`) instead of at its node's tip, and read at the same living tips; it is not fed back. Counts are over every tip read over all years. Run with the `dafa87a45` probe build and `GENREAD_C=1`; every A and B line of these runs equals the A and B run's, and every digest equals the plain build's. Shares are rounded to one decimal; the counts beside them are exact.

### C. Light at living tips with SHORT-so-far axes' leaves at their base

| tree | tip reads | differ over 0.01 | share | differ over 0.05 | share | mean absolute difference |
|---|---|---|---|---|---|---|
| norway-spruce 40 s1 | 1,566,615 | 742,299 | 47.4% | 0 | 0.0% | 0.009648 |
| european-beech 40 s1 | 260,641 | 71,713 | 27.5% | 0 | 0.0% | 0.007376 |
| silver-birch 40 s1 | 335,018 | 8,667 | 2.6% | 0 | 0.0% | 0.002343 |
| date-palm 40 s1 | 40 | 1 | 2.5% | 1 | 2.5% | 0.020319 |
| ordinary 40 s1 | 85,961 | 7,450 | 8.7% | 0 | 0.0% | 0.004537 |
| oregon-white-oak 40 s1 | 340,637 | 84,263 | 24.7% | 0 | 0.0% | 0.007142 |
| oregon-white-oak 40 s1001 | 314,077 | 82,982 | 26.4% | 9 | 0.0% | 0.007332 |
| oregon-white-oak 40 s1234 | 600,699 | 161,460 | 26.9% | 144 | 0.0% | 0.007855 |
| oregon-white-oak 80 s1001 | 3,241,690 | 706,420 | 21.8% | 107 | 0.0% | 0.006380 |
| telperion 82 s1 | 5,761,353 | 1,715,229 | 29.8% | 0 | 0.0% | 0.007265 |
| laurelin 80 s1 | 5,278,239 | 1,577,162 | 29.9% | 0 | 0.0% | 0.007290 |

## What did not run, and other notes

- Everything asked ran: A and B on all eleven trees, E on the seven trees and its test, C on all eleven trees. Telperion (82) and Laurelin (80) finished well inside the 30-minute cap in every run.
- Twins: no tree made an axis with two successors. The count from the children's origins and the count from the grower's own `successor` lists (`GENREAD succ2`, printed by the C runs on every tree) are both 0 on every tree, so B3 and B4 hold only zeros.
- No SHORT axis of the oak bears a sleeping bud on seed 1001; seeds 1 and 1234 and the age 80 have a few (A3).
- The date palm grows one axis, LONG, so its SHORT rows are all zero and its share of decisions is unknown (no decision was taken).
- E's instructions include the census `early` always takes and the example's digest of the tree, both the same on the two sides.
- The oak's digest at 40, seed 1001 on this base is `8411091564324910132`; SPEED-ROUND-2.md's `15453902402947031023` is from `7685ee85b` and was not re-read.
- Raw outputs (not committed): the worker's scratchpad `out/` folder, files `ab-*`, `c-*`, `e-*` and `e-test-skip.txt`.
