# The light at a SHORT cluster's root, and the SHORT axes by cluster, 19 Nov 2026

Measured 18 Nov 2026 23:59 to 19 Nov 2026 00:01:42 Zurich time, by a dispatched Opus worker for the host, extending the shoot replay probe (`SHOOT-REPLAY.md`). Load 0.8 to 1.3 throughout. Counts and instruction counts; seconds are context only.

## Definitions

- SHORT and LONG as in `GENERATOR-COUNTS.md`: final laid length (`Pencil::path_end() - Pencil::root`) under `light::CELL` (0.5 m), else LONG. T is SHORT and bore nothing; "SHORT that bore" is SHORT and bore something (a lateral, a continuation, a relay or a sleeping bud).
- **Bearer**: `Origin::parent`, for a lateral, a continuation and a relay alike (the same link `GENERATOR-COUNTS.md`'s "bore" uses). The seed has none.
- **Cluster root** of a SHORT axis: walk up through bearers while the bearer is SHORT; the last SHORT axis reached. A **cluster** is a root and every SHORT axis under it reached without passing a LONG axis.
- **Root-base light**: the same year's field (the light read that gave the record its tip light) read with `Field::at` at the root's `Axis::base`.

## What was added to the probe

Commit `638144f8a` on `fn-351-shoot-replay` (`.worktrees/replay`), local only, on `c9fd70e3d`. Behind the `member-step` feature, off by default.

- `grow/step/tally.rs`: each axis made keeps its bearer's probe id and its base. Each light read (`grow/cycle.rs` `read_light`, beside the existing base read) keeps the field at every held axis's base, by probe id (`Tally::reads`). Bases are placed by the layout after an axis is taken in, so the tally keeps each axis's latest base and counts any that moved between two reads: none on any tree.
- `grow/step.rs`: each record keeps the index of the light read it took its tip light from, and its axis's laid length as the unit began (the pencils the advance reads, laid after last year's unit).
- `grow/step/cluster.rs` (new): R2b, R1 for SHORT that bore, the cluster census and the crossing census, printed by every `run` process after R2.
- `grow/step/report.rs`: a fourth timed pass, `Mode::Bore`, the full copy over the SHORT-that-bore records the full copy replays to their traced digest. `examples/member_step.rs` takes an optional fourth count; `shoot-replay.sh` gains parts `e` (`run 0 0 0 1`) and `f` (`run 0 0 0 11`).

## Commands

- Build: `TELPERION_HEAVY_RESERVE=8 telperion-heavy 8 --threads 4 -- cargo build --profile ci -p telperion-core --features member-step --example member_step`; binary copied to `raw/shoot-replay/member_step-cluster`.
- Runs, per tree: `.flow/evidence/fn-351-020-the-release-candidate/shoot-replay.sh <binary> <preset> 40 <seed> "e f"`, each process its own `telperion-heavy 8 --threads 1` admission, `RAYON_NUM_THREADS=1`, under `count.py`. Output in `raw/shoot-replay/runs/<preset>-40-<seed>-{e,f}.txt`.

## Run check

On every tree, in both processes: the recorded digest is the plain digest of `SHOOT-REPLAY.md` (oak s1001 `8411091564324910132`, oak s1 `2109288929179543215`, birch `924366766141354447`, spruce `3821892227947260491`, beech `8253190247892879843`, ordinary `13696349184730335859`); the records' nodes laid sum to `grown`; T's nodes by records equal T's by pencils; R1 and R2 for T print what `SHOOT-REPLAY.md` printed. Nothing stopped.

The new all-axes read at an axis's own base equals the record's base light (R2's) on every record except those whose axis had no pencil yet, where the probe's existing rule gives tip and base 1.0 and the field reads something else: oak s1001 426, oak s1 460, birch 215, spruce 7,237, beech 2, ordinary 8,559 records (all of the differences on every tree). For those records the root-base light is the field's read, not 1.0.

## 1. R2b, the light at the cluster root

Each SHORT record the full copy replays to its traced digest, replayed by the full copy at three lights: tip (R1), own base (R2), root base. A record "changes" if its fate or its nodes laid differ from the tip replay's. "No root light": the root was not held at that read, or the record's base light was unread. "Lateral made changes": the digest's lateral-made stream differs at root light. Light and distance spreads are over compared records; distance is zero where the axis is its own root.

### T (bore nothing)

| tree | records | not replayable | no root light | compared | own root | changed at base (R2) | changed at root | share | shoots | shoots changed at root | share | nodes laid tip → root | change | mean / max abs(root − tip light) | mean / max distance to root base, m |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| oak s1001 | 234,715 | 0 | 0 | 234,715 | 27,055 | 442 | 5,946 | 2.53% | 112,163 | 5,677 | 5.06% | 675,237 → 659,577 | −15,660 (−2.32%) | 0.0342 / 0.415 | 0.166 / 1.295 |
| oak s1 | 256,959 | 0 | 0 | 256,959 | 24,404 | 417 | 6,639 | 2.58% | 121,462 | 6,384 | 5.26% | 747,750 → 736,984 | −10,766 (−1.44%) | 0.0369 / 0.814 | 0.207 / 1.903 |
| birch | 277,956 | 0 | 9 | 277,947 | 252,579 | 82 | 275 | 0.099% | 76,147 | 273 | 0.36% | 602,428 → 602,005 | −423 (−0.07%) | 0.0033 / 0.279 | 0.017 / 1.037 |
| spruce | 1,232,825 | 0 | 40 | 1,232,785 | 143 | 355 | 4,913 | 0.40% | 681,167 | 4,891 | 0.72% | 2,150,017 → 2,141,299 | −8,718 (−0.41%) | 0.0377 / 0.271 | 0.163 / 0.579 |
| beech | 196,890 | 0 | 0 | 196,890 | 13,430 | 105 | 508 | 0.26% | 44,799 | 501 | 1.12% | 693,899 → 692,492 | −1,407 (−0.20%) | 0.0378 / 0.372 | 0.173 / 1.720 |
| ordinary | 40,412 | 1 | 130 | 40,281 | 6,024 | 3 | 39 | 0.097% | 20,112 | 39 | 0.19% | 89,995 → 89,933 | −62 (−0.07%) | 0.0386 / 0.668 | 0.144 / 0.819 |

Lateral made changes at root light, T: oak s1001 15, oak s1 34, beech 1, ordinary 1, birch and spruce 0. No T record left the replay's reach at root or base light.

### SHORT axes that bore

| tree | records | not replayable | no root light | outside at root/base light | compared | own root | changed at base | changed at root | share | shoots | shoots changed at root | share | nodes laid tip → root | change | lateral made changes | mean / max abs(root − tip light) | mean / max distance, m |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| oak s1001 | 45,963 | 607 | 111 | 33 | 45,212 | 29,317 | 178 | 329 | 0.73% | 11,729 | 324 | 2.76% | 195,685 → 194,704 | −981 (−0.50%) | 324 | 0.0393 / 0.903 | 0.094 / 1.137 |
| oak s1 | 49,980 | 706 | 105 | 25 | 49,144 | 28,601 | 93 | 284 | 0.58% | 12,444 | 278 | 2.23% | 213,512 → 213,069 | −443 (−0.21%) | 276 | 0.0433 / 0.869 | 0.146 / 1.571 |
| birch | 4,888 | 542 | 163 | 0 | 4,183 | 3,084 | 28 | 41 | 0.98% | 1,920 | 41 | 2.14% | 15,713 → 15,587 | −126 (−0.80%) | 41 | 0.0269 / 0.727 | 0.052 / 1.004 |
| spruce | 223,738 | 11,003 | 7,043 | 0 | 205,692 | 120,480 | 50 | 76 | 0.037% | 29,776 | 76 | 0.26% | 442,336 → 442,170 | −166 (−0.04%) | 74 | 0.0332 / 0.720 | 0.116 / 0.470 |
| beech | 32,387 | 140 | 0 | 0 | 32,247 | 25,010 | 16 | 32 | 0.10% | 8,251 | 32 | 0.39% | 112,248 → 112,159 | −89 (−0.08%) | 191 | 0.0372 / 0.862 | 0.063 / 1.730 |
| ordinary | 43,393 | 9,387 | 275 | 0 | 33,731 | 4,358 | 4 | 25 | 0.074% | 13,877 | 25 | 0.18% | 100,151 → 100,095 | −56 (−0.06%) | 8 | 0.0496 / 0.620 | 0.126 / 0.811 |

"Outside at root/base light": the tip replay is exact but the replay at base or root light draws a relay or a move it cannot follow; these are not counted as changed. "Lateral made changes" counts records whose laterals made differ at root light, whether or not fate and nodes do; on the beech it exceeds the records changed (191 against 32).

## 2. R1 for SHORT axes that bore

The full copy at the traced tip light, size and kept share, against the traced digest.

| tree | apex-years | equal | not replayable | of which: relay drawn at failure | relay drawn at abortion | moved on | sleeping bud's draw | mismatches |
|---|---|---|---|---|---|---|---|---|
| oak s1001 | 45,963 | 45,356 | 607 | 385 | 12 | 188 | 22 | 0 |
| oak s1 | 49,980 | 49,274 | 706 | 424 | 17 | 238 | 27 | 0 |
| birch | 4,888 | 4,346 | 542 | 12 | 6 | 0 | 524 | 0 |
| spruce | 223,738 | 212,735 | 11,003 | 0 | 0 | 10,902 | 101 | 0 |
| beech | 32,387 | 32,247 | 140 | 3 | 107 | 30 | 0 | 0 |
| ordinary | 43,393 | 34,006 | 9,387 | 72 | 6 | 8,014 | 1,295 | 0 |

No replayable record differs from its trace on any tree. Records with no axis joined (`SHOOT-REPLAY.md`'s "joined to none") are outside both classes.

## 3. Cluster census

| tree | clusters | SHORT axes | SHORT nodes laid | grown | share | axes per cluster: mean / median / p90 / max | nodes per cluster: mean / median / p90 / max |
|---|---|---|---|---|---|---|---|
| oak s1001 | 19,843 | 135,937 | 874,947 | 912,157 | 95.92% | 6.85 / 1 / 15 / 1,699 | 44.1 / 11 / 118 / 8,861 |
| oak s1 | 18,356 | 145,931 | 965,696 | 999,935 | 96.58% | 7.95 / 1 / 15 / 7,086 | 52.6 / 12 / 122 / 35,334 |
| birch | 73,561 | 86,581 | 622,235 | 737,052 | 84.42% | 1.18 / 1 / 1 / 357 | 8.46 / 7 / 16 / 2,296 |
| spruce | 21,201 | 765,622 | 2,646,147 | 2,658,308 | 99.54% | 36.1 / 37 / 61 / 325 | 124.8 / 127 / 230 / 712 |
| beech | 10,366 | 58,811 | 807,008 | 832,091 | 96.99% | 5.67 / 4 / 10 / 3,111 | 77.9 / 30 / 179 / 55,377 |
| ordinary | 9,065 | 38,147 | 210,619 | 231,981 | 90.79% | 4.21 / 2 / 8 / 2,120 | 23.2 / 7 / 52 / 13,190 |

Nodes laid are `Pencil::laid` per axis. The SHORT axes and nodes, and the share, equal `GENERATOR-COUNTS.md` A1 on all six trees (oak s1001 135,937 axes, 874,947 nodes, 95.9%; spruce 765,622 and 2,646,147, 99.5%; beech 58,811 and 807,008; birch 86,581 and 622,235; ordinary 38,147 and 210,619; oak s1 145,931 and 965,696).

## 4. Crossing census

For each LONG axis: its records in cycle order with the laid length as each unit began; the crossing year is the first apex-year after which the length is CELL or more (the next record's starting length, or the final length after the last). Years since birth are that record's cycle less `Axis::birth`. "Before" is nodes laid in the apex-years before the crossing year; "in the crossing year" is that year's own nodes, laid partly below CELL. No LONG axis started a record at CELL or more on its first record, none lacked records, and no axis's starting length ever fell.

| tree | LONG axes | crossing year, years since birth: axes | nodes laid before | in the crossing year | after | share of grown before | before and crossing year |
|---|---|---|---|---|---|---|---|
| oak s1001 | 867 | 2:6 3:57 4:149 5:285 6:146 7:107 8:60 9:23 10:22 11:3 12:9 | 19,865 | 4,357 | 12,963 | 2.18% | 2.66% |
| oak s1 | 780 | 2:5 3:62 4:137 5:256 6:142 7:91 8:39 9:21 10:20 11:6 12:1 | 17,383 | 3,960 | 12,846 | 1.74% | 2.13% |
| birch | 3,522 | 1:8 2:1,523 3:1,579 4:278 5:109 6:16 7:3 8:1 9:2 10:2 14:1 | 31,095 | 18,346 | 65,358 | 4.22% | 6.71% |
| spruce | 274 | 2:1 3:24 4:136 5:26 6:86 9:1 | 4,005 | 1,104 | 7,052 | 0.15% | 0.19% |
| beech | 553 | 1:3 2:16 3:265 4:121 5:37 6:15 7:55 8:37 9:3 10:1 | 11,016 | 3,563 | 10,504 | 1.32% | 1.75% |
| ordinary | 314 | 2:14 3:34 4:40 5:148 6:45 7:13 8:6 9:4 10:1 14:1 17:1 18:1 20:3 21:2 22:1 | 7,089 | 1,705 | 12,562 | 3.06% | 3.79% |

Before, crossing year and after sum to LONG's nodes laid in `GENERATOR-COUNTS.md` A2 exactly on the spruce (12,161) and the beech (25,083), and short of it on the other four by fewer nodes than the records joined to no axis hold at most: oak s1001 37,185 against 37,210, oak s1 34,189 against 34,239, birch 114,799 against 114,817, ordinary 21,356 against 21,362. That those missing nodes are the unjoined records' was not checked [unknown]. The share columns are over `grown`.

## 5. Cost

User-space instructions of the whole process, (`run 0 0 0 11` − `run 0 0 0 1`) / 10 / records, the trace in memory, as R3. Seconds are the one timed pass of the `e` process, context only.

| tree | records (SHORT that bore, replayed exactly) | instructions, e | instructions, f | instructions per apex-year | seconds, one pass |
|---|---|---|---|---|---|
| oak s1001 | 45,356 | 26,538,756,487 | 31,392,444,157 | 10,701 | 0.035 |
| oak s1 | 49,274 | 29,030,689,894 | 34,725,704,673 | 11,558 | 0.041 |
| birch | 4,346 | 21,063,126,915 | 21,369,425,579 | 7,048 | 0.0024 |
| spruce | 212,735 | 111,325,112,674 | 128,466,053,397 | 8,057 | 0.121 |
| beech | 32,247 | 26,256,048,901 | 28,813,746,891 | 7,932 | 0.019 |
| ordinary | 34,006 | 17,068,691,462 | 21,691,910,512 | 13,595 | 0.036 |

The run-to-run noise of these counts was 0.2 to 0.3 instructions a record over a whole T set in `SHOOT-REPLAY.md`; the birch's difference rests on its 4,346 records, 306 million instructions, [unknown] how its noise compares at that size.

## Not measured

- The change in leaf area deposited under root-base light [unknown]; nodes laid are given, as in R2.
- R2b by year [unknown]; only each run's total was printed.
- The distance to the root base is over records, with the latest base of each axis; bases did not move between reads on any tree, so it is each base as laid.
- For SHORT that bore, which of its laterals made differ at root light, and how that would move the cluster below it [unknown]: each record is replayed alone, never its subtree in sequence.
- Cluster sizes are counted at the end of growth, not by year [unknown].
