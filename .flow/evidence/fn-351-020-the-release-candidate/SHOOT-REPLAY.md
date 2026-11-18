# The small shoot replayed alone: plan and bars, 16 Nov 2026

Host's plan (Fable), written 16 Nov 2026 at about 20:48, before the probe exists. A measurement on a throwaway branch; nothing enters the candidate. It follows `GENERATOR-READ.md` section 6.

## The question

`GENERATOR-COUNTS.md` found that short axes bearing nothing hold 74 to 87% of the nodes six of the seven branching presets lay. The reading says such a shoot's whole life is decided by a handful of its own inputs, and that everything else the grower does for it a node at a time serves nothing. Two things are not known:

1. Whether that is true to the shoot: given only its key, its kind, its birth, its height and the light it stands in each year, does it live, grow, shed and die exactly as it did in the tree?
2. What its decisions cost in a loop written for them. Inside today's machinery they were measured at about 0.5 µs a shoot-year (`COUNTED-MEMBERS.md`, quoted in `FOREST-ROUTE.md`), and the flat record's estimate of 0.26 to 0.30 s for the oak at 40 rests on that.

## The class

**T**: an axis whose laid length at the end of its growth is under 0.5 m and that never bore a lateral, a continuation, a relay or a sleeping bud. It is known only at the end, which is enough for a replay. A design would need the class at birth, so the probe also reports, for each physiological age, the axes made and how many were T.

## The probe

1. **Trace.** In a normal growth, for every axis that ends as T: its lineage key, age (PA), birth cycle, bearer and node, its base's place and height above the root collar; and for each year it is open: the light read at its tip, its size from the allotment, its kept share, its balance terms (light, cost, memory before and after, the verdict), whether its unit survived, the nodes it laid, the leaf area it deposited, and how and when its apex ended. Also each year's light lattice.
2. **Replay.** A standalone loop over the trace that recomputes each T shoot's life from its key, PA, birth, height and the yearly inputs, with the grower's own arithmetic (the contract's thresholds, `lineage`'s draws, `contract::shed`'s walk for one lateral), holding no axis, no phytomer, no pencil and no working-set entry: a fixed-size record a shoot.
3. **Compare** every recomputed fate with the traced one.

## Bars, written before the run

- **R1, a function of its own inputs.** With the traced tip light, size and kept share as inputs, the replay gives every T shoot's traced fate (each year's survival, nodes laid, leaf, shed verdict, and its end) exactly, on every T shoot. Expected: all of them [paper: the code read shows no other input]. Any mismatch is a coupling the reading missed, and is listed by its cause. R1 failing on more than a handful of shoots with no cause found stops the route.
- **R2, the light at the base.** The same replay with the light read from that year's lattice at the shoot's base. Reported: the share of T shoots whose fate changes at all, and the change in total leaf deposited a year. Expected: under 1% of shoots [estimate, the host's, from the 0.0073 mean difference in `GENERATOR-COUNTS.md` C]. Over 5% means the base is not a good enough place and the tip must be estimated; that is a finding, not a stop.
- **R3, the cost.** User-space instructions a T shoot-year in the replay loop, the trace already in memory: the loop run once and eleven times, the difference over ten. Expected: 300 to 1,000 [estimate, the host's: a few keyed hashes, eight lattice loads, two of the contract's logs]. Over 2,000 a shoot-year gains nothing on today's measured cost and ends this as a route to the website's time.
- **R4, the projection, arithmetic only.** For each tree: T shoot-years times R3, plus today's instructions for the same growth times the share of nodes laid that are not T, against today's instructions. It is a projection from two measured numbers and is labelled as one.
- **R5, the class at birth.** For each PA: axes made, and how many ended T.

## Trees

Oregon white oak at 40, seeds 1001 and 1; Norway spruce, silver birch, European beech and the ordinary tree at 40, seed 1.

## Correction before any run, 16 Nov 2026 20:49: R1 and R3 were already measured on the oak

The host found `MEMBER-STEP-TIME.md` (14 Nov 2026, in `.worktrees/member`, branch `fn-351-member-step-time`, not in this checkout) after writing the bars above. It is this probe for the oak by kind (kinds 13 and 14, twig and short):

- **R1 on the oak: met.** 276,230 member-years replayed from a flat 112-byte record with the recorded light, size and kept share; 276,230 equal to the real path's. With the light set to 1.0 the check fails on 45,960, so it bites.
- **R3 on the oak: 359 ns a member-year**, 0.099 s for the tree's decisions, on one thread at load 7, by `advance`, `persists` and `grow_unit` copied line for line. Not in it: the light's read, the balance, the allotment, the deposit and the wood.

So the bars above are not run again as written. What is still unknown, and what the probe is narrowed to:

- **R2**, the light at the base in place of the tip: not measured on any tree.
- **R3 for a shoot that bears nothing.** The 359 ns holds every node's place and bud draws, their order draw and sort, and each bud's presences. For a kind whose tables make no bud that lives and no sleeping bud, those draws decide nothing the tree reads while it grows; the node order is read only when the shoot is drawn. How many instructions a shoot-year of such a kind costs with only what its life reads (survival, abortion, the end of its age, its node count and its leaf): [unknown]. Estimate, the host's: a third of 359 ns or less.
- **R1 and R3 on the spruce, the birch, the beech and the ordinary tree**, whose small kinds differ (the spruce's shoot lives two years, the birch's and the ordinary tree's shoots bear and relay).
- **R5**, the class at birth, by PA.

## Results

(Appended by the probe's builder.)

Measured 16 Nov 2026, 20:57 to 21:03:50 Zurich time, by a dispatched Opus worker for the host, and finished 18 Nov 2026, 23:48 to 23:50, by a second Opus worker after the machine's reboot: the spruce's `run 1 1 11` pass had been cut off by the stop (its partial output kept as `norway-spruce-40-1-d.interrupted.txt`) and was run again; every other tree's five processes were complete and are reused. The binary was rebuilt with the command below on 18 Nov: cargo found nothing to do and the binary is byte-identical (`cmp`) to `member_step-bin`, built from the tree committed as `14bb5f81d`.

**Digest.** The probe branch's grower gives the oak at 40, seed 1001 the digest `8411091564324910132`, today's base's, with recording on and off.

### Probe and commands

- Branch `fn-351-shoot-replay` in `.worktrees/replay`, from `fn-351-member-step-time` (`08a085062`); probe commit `14bb5f81d`, local only. Behind the existing `member-step` feature, off by default.
- What it adds: every apex-year of every axis is recorded at `advance` (both call sites and `carry_on`'s nested call), with its full digest, its lean digest, the nodes it laid and the light read at its axis base (`Axis::base`) from the same year's field (`grow/cycle.rs` `read_light`, the same `Field::at`; the reads move with their axes at compaction). Every axis made is tallied with a probe id renamed at compaction, as `fn-351-genread-probe`'s `genread.rs` does (rewritten slim in `grow/step/tally.rs`, not cherry-picked): its PA, its length (`Pencil::path_end() - Pencil::root`) when let go at compaction or at the settle, and whether it bore (a child of any origin, or a sleeper with it as parent; GENERATOR-COUNTS.md's "bore"). T is: length under 0.5 m (`light::CELL`) and bore nothing. A record is joined to its axis by the predicted probe id, else by the one axis with its lineage, PA and birth.
- The replay (`grow/step/replay.rs`) is the existing line-for-line copy with its panics turned into "not replayable" with a reason, and three additions copied from `stop.rs`: an apex's end with its move draw failing (`move_on`, then `stop` as an age that ended), each stop's relay draw that makes none, and `relayed` where a relay share is drawn but no relay made. A relay made, a move made, or a sleeping bud's draw (any zone with nodes whose `node_wood` gives a sleeping share) is "not replayable". The lean replay (`grow_lean`) keeps the survival test and its draw, the abortion and its draw, the end of the age and the move draw, the unit's share and size, and each zone's `node_presences` and `laid`; it skips each node's place and bud draws, the order draw and sort, and every bud's presences.
- Build: `TELPERION_HEAVY_RESERVE=8 telperion-heavy 8 --threads 4 -- cargo build --profile ci -p telperion-core --features member-step --example member_step`, binary copied to `raw/shoot-replay/member_step-bin`.
- Runs: `.flow/evidence/fn-351-020-the-release-candidate/shoot-replay.sh <binary> <preset> 40 <seed>` on the probe branch: five processes a tree, each its own `telperion-heavy 8 --threads 1` admission, `RAYON_NUM_THREADS=1`, under `count.py`: `plain` (one grow and settle, nothing recorded), and `run F B L` with the timed passes (full copy over all replayable T records, full copy over barren kinds' T records, lean over barren kinds' T records) taken (1,1,1), (11,1,1), (1,11,1), (1,1,11). Each pass's cost is the difference from (1,1,1) over 10, divided by its records. The analysis (R5, R1, the lean check, R2) is printed by every `run` process and is the same in each.
- Instructions are user-space instructions of the whole process from `count.py`. Seconds are from the one timed pass of the (1,1,1) process, context only.

### Run check

On every tree run so far: the records' nodes laid sum to the engine's `grown`; T's nodes laid summed over its records equal T's nodes laid read from the axes' pencils (`Pencil::laid`); and T's axes and nodes equal GENERATOR-COUNTS.md's SHORT less A3's "any of the three" (oak s1001: 124,057 axes, 675,237 nodes; birch: 84,364 axes and 602,433 nodes). Records joined by key are those the predicted probe id missed (axes made and carried on inside one `advance`); records joined to none had a lineage, PA and birth shared by two axes.

| tree | digest (recorded) | records | axes made | joined by id | joined by key | joined to none | nodes laid, records | grown | T axes | T apex-years | T nodes, records | T nodes, pencils |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| oregon-white-oak 40 s1001 | 8411091564324910132 | 288,142 | 136,804 | 287,657 | 438 | 47 | 912,157 | 912,157 | 124,057 | 234,715 | 675,237 | 675,237 |
| oregon-white-oak 40 s1 | 2109288929179543215 | 313,798 | 146,711 | 313,291 | 455 | 52 | 999,935 | 999,935 | 133,336 | 256,959 | 747,750 | 747,750 |
| silver-birch 40 s1 | 924366766141354447 | 306,920 | 90,103 | 306,903 | 12 | 5 | 737,052 | 737,052 | 84,364 | 277,956 | 602,433 | 602,433 |
| norway-spruce 40 s1 | 3821892227947260491 | 1,459,573 | 765,896 | 1,459,573 | 0 | 0 | 2,658,308 | 2,658,308 | 734,894 | 1,232,825 | 2,150,024 | 2,150,024 |
| european-beech 40 s1 | 8253190247892879843 | 233,301 | 59,364 | 233,297 | 2 | 2 | 832,091 | 832,091 | 50,504 | 196,890 | 693,899 | 693,899 |
| ordinary 40 s1 | 13696349184730335859 | 87,936 | 38,461 | 82,662 | 5,236 | 38 | 231,981 | 231,981 | 22,340 | 40,412 | 90,352 | 90,352 |

The recorded digest equals the plain process's on every tree. T's axes and nodes equal GENERATOR-COUNTS.md's A1 SHORT less A3's "any of the three" on all six trees (spruce 765,622 − 30,728 = 734,894 axes, 2,646,147 − 496,123 = 2,150,024 nodes; beech 50,504 and 693,899; ordinary 22,340 and 90,352; oak s1 145,931 − 12,595 = 133,336 axes). The check held on every tree; nothing was stopped.

**Repeatability of the instruction counts.** The `run 1 1 1` process was run again on 18 Nov at load 2 for two trees: the oak s1001 counted 20,649,100,792 against 20,649,063,047 on 16 Nov at load 19 (37,745 apart, 0.2 instructions a record), the spruce 87,284,648,775 against 87,288,678,100 at load 42 (4,029,325 apart, 0.3 a record). Files `*-a-repeat.txt`. Instruction differences below are well above that noise.

### R1: a T shoot's fate from its own inputs

The full copy, given each record's traced tip light, size and kept share, against the traced digest (each year's survival, nodes laid, leaf, shed verdict and end).

| tree | T apex-years replayed | equal to the traced fate | not replayable | mismatches |
|---|---|---|---|---|
| oregon-white-oak 40 s1001 | 234,715 | 234,715 | 0 | 0 |
| oregon-white-oak 40 s1 | 256,959 | 256,959 | 0 | 0 |
| silver-birch 40 s1 | 277,956 | 277,956 | 0 | 0 |
| norway-spruce 40 s1 | 1,232,825 | 1,232,825 | 0 | 0 |
| european-beech 40 s1 | 196,890 | 196,890 | 0 | 0 |
| ordinary 40 s1 | 40,412 | 40,411 | 1 (a sleeping bud's draw) | 0 |

**Bar: met on all six trees.** No record differs from its traced fate. One ordinary-tree record is outside the replay's reach by its stated rule (a zone whose `node_wood` gives a sleeping share), not a mismatch.

### The lean check

On barren kinds' T records that the full copy replays, the lean replay's survival, abortion, end of age, node count and leaf (`Lean::sum`) against the traced lean digest.

| tree | barren kinds' T records | lean equal to the full trace |
|---|---|---|
| oregon-white-oak 40 s1001 | 233,897 | 233,897 |
| oregon-white-oak 40 s1 | 256,099 | 256,099 |
| silver-birch 40 s1 | 277,287 | 277,287 |
| norway-spruce 40 s1 | 1,232,266 | 1,232,266 |
| european-beech 40 s1 | 196,203 | 196,203 |
| ordinary 40 s1 | 26,016 | 26,016 |

The lean replay agrees on every record of every tree. The barren kinds' records are 99.65 to 99.96% of T's apex-years on five trees and 64.4% on the ordinary tree (26,016 of 40,412), whose PAs 10 to 13 also end T but are not barren by their tables (R5).

### R2: the light at the axis base

Each T record replayed with its tip light and with its base light (`Axis::base`, the same year's field); a record "changed" if its fate or its nodes laid differ. The probe compares nodes laid, not leaf area: **the change in total leaf deposited is [unknown]**; the change in nodes laid is given in its place. "T shoots" counts the T axes that have at least one record (the "axes" of the probe's R2 line).

| tree | records compared | records changed | T shoots with records | shoots whose fate changes | share | mean abs(base − tip light) | nodes laid, tip → base | change, whole run | change a year (÷40) |
|---|---|---|---|---|---|---|---|---|---|
| oregon-white-oak 40 s1001 | 234,715 | 442 | 112,163 | 441 | 0.393% | 0.003523 | 675,237 → 674,025 | −1,212 (−0.179%) | −30.3 |
| oregon-white-oak 40 s1 | 256,959 | 417 | 121,462 | 416 | 0.342% | 0.003202 | 747,750 → 746,528 | −1,222 (−0.163%) | −30.6 |
| silver-birch 40 s1 | 277,956 | 82 | 76,156 | 82 | 0.108% | 0.001085 | 602,433 → 602,367 | −66 (−0.011%) | −1.6 |
| norway-spruce 40 s1 | 1,232,825 | 355 | 681,207 | 355 | 0.052% | 0.003127 | 2,150,024 → 2,149,658 | −366 (−0.017%) | −9.2 |
| european-beech 40 s1 | 196,890 | 105 | 44,799 | 104 | 0.232% | 0.007842 | 693,899 → 693,597 | −302 (−0.044%) | −7.5 |
| ordinary 40 s1 | 40,411 (1 not replayable) | 3 | 20,150 | 3 | 0.015% | 0.002042 | 90,347 → 90,341 | −6 (−0.007%) | −0.1 |

No record lacked a base light. The "a year" column is the whole run's change divided by 40, not a per-year measurement; the per-year series was not printed [unknown]. **Bar (expected under 1%; over 5% a finding): under 1% on all six trees**, highest on the oak s1001 at 0.393% of shoots.

### R3: instructions a T shoot-year

User-space instructions of the whole process, (11-pass run − 1-pass run) / 10 / records, the trace in memory. Seconds are the one timed pass of the (1,1,1) process on 16 Nov at load 18 to 42, context only (the 18 Nov repeats at load 2 in brackets).

| tree | full, all replayable T | records | full, barren kinds' T | lean, barren kinds' T | records | seconds full / barren / lean |
|---|---|---|---|---|---|---|
| oregon-white-oak 40 s1001 | 3,203 | 234,715 | 3,159 | 1,408 | 233,897 | 0.060 / 0.060 / 0.033 (0.059 / 0.059 / 0.033) |
| oregon-white-oak 40 s1 | 3,323 | 256,959 | 3,190 | 1,419 | 256,099 | 0.071 / 0.067 / 0.038 |
| silver-birch 40 s1 | 2,789 | 277,956 | 2,786 | 1,493 | 277,287 | 0.127 / 0.119 / 0.067 |
| norway-spruce 40 s1 | 2,530 | 1,232,825 | 2,433 | 1,396 | 1,232,266 | 0.456 / 0.415 / 0.243 (0.232 / 0.224 / 0.148) |
| european-beech 40 s1 | 3,882 | 196,890 | 3,767 | 1,623 | 196,203 | 0.111 / 0.109 / 0.047 |
| ordinary 40 s1 | 12,716 | 40,411 | 6,846 | 5,434 | 26,016 | 0.077 / 0.024 / 0.019 |

The process counts behind them (instructions): oak s1001 a 20,649,063,047, b 28,167,560,107, c 28,038,497,164, d 23,942,346,813; oak s1 a 22,534,702,111, b 31,073,803,826, c 30,705,236,871, d 26,169,603,077; birch a 17,976,252,366, b 25,727,550,927, c 25,701,223,712, d 22,115,172,887; spruce a 87,288,678,100, b 118,475,100,044, c 117,267,851,289, d 104,490,692,620 (d run 18 Nov); beech a 22,162,256,720, b 29,805,267,670, c 29,553,361,861, d 25,347,355,373; ordinary a 11,843,253,984, b 16,981,938,994, c 13,624,427,618, d 13,256,875,418.

**Bar (expected 300 to 1,000; over 2,000 gains nothing on today's cost and ends this as a route): the full copy is over 2,000 on all six trees** (2,530 to 3,882, the ordinary tree 12,716), and so is the full copy over barren kinds alone (2,433 to 3,767, the ordinary tree 6,846). **The lean replay is under 2,000 on five trees (1,396 to 1,623) and over it on the ordinary tree (5,434); it is inside the expected 300 to 1,000 on none.** The host's estimate for the lean shoot-year, a third of 359 ns or less, is not met: the lean pass takes 43 to 57% of the full copy's instructions over the same records on the five trees (1,408 / 3,159 on the oak s1001) and 79% on the ordinary tree, and 141 ns a record on the oak s1001 at load 2.5.

### R5: the class at birth

Axes made and how many ended T, per PA that made any; "barren" is the probe's `barren()` from the tables (no lateral that lives, no sleeping bud). PAs not listed made no axis.

| tree | PA: made / T (barren marked *) | PAs barren by their tables |
|---|---|---|
| oregon-white-oak 40 s1001 | 2: 1/0; 3: 1/0; 4: 1/0; 6: 27/0; 7: 63/4; 8: 26/2; 9: 1,868/104; 12: 459/156; 13: 12,307/1,740; 14*: 122,051/122,051 | 0, 1, 5, 10, 11, 14 |
| oregon-white-oak 40 s1 | 2: 1/0; 3: 1/0; 4: 1/0; 6: 30/1; 7: 57/5; 8: 33/2; 9: 1,879/90; 12: 513/176; 13: 12,886/1,752; 14*: 131,310/131,310 | 0, 1, 5, 10, 11, 14 |
| silver-birch 40 s1 | 2: 1/0; 3: 1/0; 4: 1/0; 5: 1/1; 6: 46/3; 7: 457/41; 8: 79/5; 9: 6,476/1,273; 14*: 83,041/83,041 | 0, 1, 10, 11, 12, 13, 14 |
| norway-spruce 40 s1 | 0*: 1/0; 1: 1/0; 2: 1/0; 8: 173/5; 9: 146/4; 10: 21,669/945; 11: 11,137/1,172; 12*: 732,768/732,768 | 0, 3, 5, 6, 7, 12, 13, 14 |
| european-beech 40 s1 | 2: 6/0; 4: 15/0; 6: 34/1; 7: 122/10; 8: 36/2; 9: 1,068/169; 12: 9,217/1,456; 14*: 48,866/48,866 | 0, 1, 3, 10, 11, 13, 14 |
| ordinary 40 s1 | 0*: 1/0; 1: 2/0; 2: 3/0; 3: 1/0; 4: 5/0; 6: 6/1; 7: 17/1; 8: 42/2; 9: 514/32; 10: 5,972/635; 11: 5,059/1,772; 12: 10,337/4,314; 13: 1,479/560; 14*: 15,023/15,023 | 0, 14 |

On every tree the one barren PA that makes axes in number ends T on every axis it makes (oak and beech and birch and ordinary PA 14, spruce PA 12). The spruce's and the ordinary tree's PA 0 is barren by its tables and its one axis is short and bore something; what it bore is not printed [unknown] (the `barren()` test reads laterals that live and sleeping buds only). No PA on any tree reports a lateral that lives as none and turns under shade (`turns-to-none false` throughout). No axis on any tree was left unharvested.

### R4: the projection (arithmetic only, a projection, not a measurement)

Today's instructions are the `plain` process's (one grow and settle, process start included). Full: T apex-years × R3 full + today × (1 − T nodes / grown). Lean: barren kinds' T records × R3 lean + the other T records × R3 full + today × (1 − T nodes / grown).

| tree | today | share of nodes not T | today × that share | T apex-years × R3 full | projected, full | full / today | projected, lean | lean / today |
|---|---|---|---|---|---|---|---|---|
| oregon-white-oak 40 s1001 | 15.285e9 | 25.97% | 3.970e9 | 0.752e9 | 4.722e9 | 0.309 | 4.302e9 | 0.281 |
| oregon-white-oak 40 s1 | 16.505e9 | 25.22% | 4.163e9 | 0.854e9 | 5.017e9 | 0.304 | 4.529e9 | 0.274 |
| silver-birch 40 s1 | 12.416e9 | 18.26% | 2.268e9 | 0.775e9 | 3.043e9 | 0.245 | 2.683e9 | 0.216 |
| norway-spruce 40 s1 | 63.796e9 | 19.12% | 12.198e9 | 3.119e9 | 15.317e9 | 0.240 | 13.920e9 | 0.218 |
| european-beech 40 s1 | 16.954e9 | 16.61% | 2.816e9 | 0.764e9 | 3.580e9 | 0.211 | 3.137e9 | 0.185 |
| ordinary 40 s1 | 8.983e9 | 61.05% | 5.484e9 | 0.514e9 | 5.998e9 | 0.668 | 5.809e9 | 0.647 |

The projection assumes today's instructions scale with nodes laid, which was not measured [unknown], and it does not count what replaces T's place in the tree for drawing, the light and the wood [unknown]. R4 has no bar.

### Not measured

- The change in leaf area deposited under R2 [unknown]; nodes laid are given.
- R2 by year [unknown]; only the run's total was printed.
- Whether the plain process's instructions are proportional to nodes laid, which R4 assumes [unknown].
