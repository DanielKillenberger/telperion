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

Measured 16 Nov 2026, 20:57 to (in progress) Zurich time, by a dispatched Opus worker for the host. Partial: written as the runs finish.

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

(Further trees to follow.)
