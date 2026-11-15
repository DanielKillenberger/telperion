# The lookup tree: a survey before any build, 15 Nov 2026

By a Fable agent dispatched by the host, read-only. No crate was built, no test or render run, no grower code changed. One light recut of an existing table was run in Python (section 7). Code was read at `.worktrees/cand` (`3f06c3be6`), paths below relative to `crates/telperion-space/src/`. Records are in this directory unless a worktree is named.

**The idea under test.** The tree as a function `f(parameters, seed; address of a part, age)`. Each skeleton axis gets its life (birth year, curve of length and girth by age, death year) fixed top-down when it is created, from its address, its parent's curve and a coarse light history of the crown, so any part at any age is evaluated without the years before.

**Tags.** [code] read in source, with file and line. [measured] a number in a named record. [recut] computed here from a named record's table. [arithmetic] computed here from tagged inputs. [estimate] a guess. [unknown] not determined. [interpretation] the author's reading. Proposals in section 6 are the author's, for the host to accept or change.

## What is worst for the idea

1. **The input the lookup needs is the tree's least predictable output.** A coarse light history of the crown is the crown's own leaf by place and year. Two seeds of one oak differ by a factor of two in leaf at 120 (990 against 2,014 m²) [measured: OAK-DECADE-CENSUS.md]. Across twelve seeds the oak's leaf at 80 spans 522 to 1,283 m² [measured: `envelope/ENVELOPE-PROBE.md`, worktree `envelope`]. Five to seven limbs carry 90 % of that leaf, and which limbs they will be is not readable at 20: per-limb Pearson of leaf at 20 against leaf at 40 is -0.18 to 0.19 [measured: same record, the host's recut]. A lookup that takes the crown's history as given has to get it from somewhere, and nothing on record computes it without growing the limbs.
2. **Top-down predictors lose the oak's limbs with age** [recut, section 7]. Kind, birth year and height on the trunk explain a trunk lateral's reach on held-out seeds at R² 0.83 five years after birth, 0.71 at ten, 0.42 at twenty and 0.22 at forty. For its leaf, kind alone gives 0.65 to 0.70 and nothing else adds. What is left at forty years is about a factor of four either side in leaf, one standard deviation, within a kind [arithmetic on the recut].
3. **Four of the five decisions about a skeleton axis read below it or the whole tree today** [code, section 2]: its unit's size (a normaliser over every growing bud of its kind in the tree), its survival (light from the whole crown's leaf), its shedding (its subtree's summed surplus), its girth (the leaf of everything above each node, with a ring memory) and its closing (the last living thing among its descendants). Only its node count and bud kinds are its own.
4. **A flipped survival draw changes the address space below it.** A failed unit's relay keys its first unit apart (`unit.child(FAILED)`, `grow/advance.rs:29-34`) [code], so a unit that fails in one light and survives in another bears buds the other tree never made [interpretation in THINNING-KINDS.md section 4, checked against the code]. Measured once, by accident: growing one in 8 of the oak's small shoots at weight 8 changes only the grain of the light and the sums, and of the axes thinning never touched at 80 the matched ones kept the same phytomer count on 0.957 to 0.969, with tips apart by 1.2 to 1.5 m at p95 [measured: FAR-DRAW-PROBE.md run eight, class (a), worktree `member`]. That table could not match 887 of 2,136 such axes at 40 and 24,256 of 40,511 on seed 1007 at 80, because relays share keys (section 4), and the kinds that relay on the oak are the limb, the bough and the branch. So the figure covers the skeleton least where it matters most; how the relayed chains fared is [unknown].
5. **A law in place of draws has failed three times** (fn-245, fn-339, fn-340: trunk 10 to 36 % thick, leaf 0.81 at 120) [measured, quoted in FOREST-ROUTE.md section 2]. A growth curve fitted to mean behaviour is that law again.

Against these, four facts favour the idea (section 7): every draw is already a pure hash of seed, path and year; the node count and bud kinds of a unit read no light on the oak and the spruce; sag is never read back by growth; and the spruce's limbs are nearly the same curve by age.

## 1. What a skeleton axis carries between years, and which passes write it

**The state** [code]. An axis is one development axis of one kind. A botanical limb is a chain of them joined by relays and continuations (`structure.rs:61-79`).

| Store | What it holds per axis | Where |
|---|---|---|
| `Axis<Growing>` | lineage, kind (`pa`), birth, origin (parent, node, slot), `apex_end`, base and frame; per phytomer its cycle, key, tip, heading, side, scale, grown share, size, rank, whole section and sapwood | `structure.rs:116-161`, `structure/growing.rs:32-44` |
| `Draws` | the presences that made it, one record a growth unit (survive, persist, share, size), one a node, the unit sizes under shade, flags (failed, ended, rest, carried, woke), `ended_relays`, `aged`, `sleep` | `presence.rs:33-83` |
| `Apex` and `units` | for a living apex the time spent in its kind; for a stopped one the time a relay carries on | `grow.rs:55-59`, `grow.rs:256-258` |
| `successor`, `roots`, `horizon` | what carries it on, the lineage that began its chain, its shedding bound | `grow.rs:246-264` |
| `Pencil` | its rough layout's walk, base scale, running presence, the path from the root collar to each node, the light at its tip, its unit's size, its balance memory and kept share | `grow/sketch.rs:46-70` |
| `Working` | its link, its children by node, whether it is open, its subtree's light, cost and living from the last balance, its vigour from the last allotment, its retirement fate | `grow/cycle/working.rs:25-62`, `grow/cycle/retire.rs:38-48` |
| `asleep`, `woken` | sleeping buds by the year they wake, and those that woke | `grow.rs:265-267` |

**The passes, in the order a year runs them** (`grow.rs:336-349` and `grow.rs:371-412`) [code].

| Pass | Writes on a skeleton axis | Reads | Direction |
|---|---|---|---|
| Compact (`grow/cycle/compact.rs:71`) | drops retired records and renumbers every held axis; the held order is kept | retirement fates | bookkeeping |
| Open (`grow/cycle/passes.rs:14`, `working.rs:155`) | whether it is open this year | every living apex and sleeping bud, walked to the root | bottom-up |
| Retire (`grow/cycle/retire.rs:138`, `evaluate` at 260) | its fate; a retired subtree's phytomers and draws are let go | the closed subtree's whole record, its kind's shedding delay, the age grown | bottom-up |
| Balance (`passes.rs:43`, `working.rs:205`, `contract/shed.rs:52`) | `Pencil.memory`, `Pencil.kept`; a shed apex's `apex_end` and its leaving the living | its own tips' size times light, its charge by tip height over the kind's potential height (`passes.rs:153`), each open child's surplus, its bearer's kept share, one keyed draw a year | bottom-up for the sums, top-down for the kept share, global through the light |
| Allot (`passes.rs:123`, `working.rs:230`, `working.rs:345`) | `Pencil.size`, this year's unit size | lit presence summed up every subtree, split down from the root by apical control, then normalised against every growing bud of the same kind in the tree | bottom-up, then top-down, then global |
| Units (`grow/advance.rs:17`, `grow/unit.rs:16`, `grow/stop.rs`) | the year's phytomers and their keys, the unit's draws, `apex_end`, every lateral bud, relay and continuation it makes, its sleeping buds | its own key and the year, its own `Pencil.light`, `size` and `kept`, its time spent, its kind's rows | own axis only; the light and size it reads were set globally |
| Wake (`grow/wake.rs:18`) | axes for the sleeping buds whose year has come | the bud's key, its bearer's carriers | own chain |
| Sketch (`grow/draw.rs:81`) and deposit (`grow/deposit.rs:12`) | each new phytomer's place and frame, scale, rank; the pencil's path; the year's leaf points | its own draws and its parent's frame at its node | top-down |
| Shade (`grow/sketch.rs:100`, `grow/cycle.rs:78`) | `Pencil.light` of every living apex | every leaf the tree bears that year, on the lattice | global |
| Wood (`girth.rs:122`) | each phytomer's section and sapwood | the leaf of its own axis beyond it and of every child at or beyond its node, its own section and sapwood of last year, the tree's height (`girth.rs:105`, `girth.rs:152`) | bottom-up, with one global scalar and a memory |
| Settle, once (`grow/settle.rs:38-157`) | presences, fades, radius, final places, sag | the whole grown tree | not carried between years |

Sag is gathered and applied only at the settle (`grow/settle.rs:139-144`), and `sag.rs:12-13` states "Growth never reads it back" [code]. So the path "girth into sag into where a tip stands, and so its light", listed as unread in THINNING-KINDS.md section 4, does not exist during growth.

## 2. The decisions about a skeleton axis, each in one sentence

| Decision | The rule today | Inputs | Bottom-up or global? |
|---|---|---|---|
| **Extension, node count** | Each zone of the unit lays the nodes its law gives for one keyed draw (`grow/unit.rs:36-37`, `lineage.rs:342`). | the unit's key, the kind's zone law, the windows; where a lifespan's fraction cuts the unit, the share laid | Neither. Its own key and year. |
| **Extension, length** | Every phytomer of the unit is scaled by the unit's size, `scale × size` (`geometry.rs:97`), the size from the allotment, `(v/p)^ψ` against its kind's tree-wide mean (`allocation.rs:139-183`). | the vigour split (subtree lit presence, apical control), ψ = `shade_size`, the kind's sums over the tree | Both. Dormant where `shade_size` is 0. The oak preset states 1.5 on the trunk ages and 0.5 on the limb (`telperion-core/presets/oregon-white-oak.values:201, 348`). |
| **Surviving the year** | The apex survives where its keyed draw falls under its kind's viability shaded by the light at its tip, `ln survival = ln viability × light^-φ` (`grow/advance.rs:70-104`). | key and year, `Pencil.light`, `shade_hazard`, the unit's share; the ground where it rests | Global through the light. |
| **Aborting** | After a unit the apex aborts where a keyed draw falls under a hazard that reads the time the axis has grown (`advance.rs:192-213`). | key and year, the kind's abortion rows, time grown | Neither. |
| **Shedding on balance** | A living lateral is shed where a keyed draw falls under `1 - e^-hazard`, hazard the kind's `balance_hazard` times the shortfall of its remembered balance under its tolerance; the memory halves each year toward `(Q - C)/(Q + C)` (`contract/shed.rs:52-77`). | its subtree's light and charge, its memory, its bearer's kept share, key and year | Bottom-up, with a memory of about three years. |
| **Relay and continuation** | A stop of each kind (aborted, ended, failed) leaves a relay where a keyed draw falls under the kind's relay share; an ended age moves on by a keyed draw (`grow/stop.rs:43-87`, `248-288`). | the unit's key, the kind's rows | Neither, given the stop. The oak's limb relays every stop (`relay`, `relayEnded`, `relayFailed` all 1.0, abortion 0.15, lifespan 500; `oregon-white-oak.values:327-336`). |
| **Branching: which buds, what kind** | Each bud place's keyed draw picks a kind from the zone's lateral shares (`unit.rs:44-51`, `lineage.rs:288`); a kind whose rows state `shade_short` may turn under the bearer's light (`unit.rs:79-87`). | the place's key, the zone's shares; the bearer's light only where the kind turns | Neither on the oak and the spruce. On the beech the branch and the shoot turn into shorts by light (`european-beech.values:600, 642`). |
| **Sleeping buds** | A place's sleeping bud and the year it wakes are drawn when its node is laid (`dormant.rs:66-98`); it wakes on whatever carries its bearer on then (`grow/wake.rs:44-51`). | the place's key, the zone's dormant rows; later, whether the bearer's chain still lives | The waking year is top-down. Whether it has a bearer is the bearer's survival. |
| **Girth** | Each year a node's sapwood keeps `S(1 - 1/rings)`, and lays what the leaf above it needs beyond that; the section only grows (`girth.rs:68-72`, `girth.rs:122-169`). The drawn radius is `sqrt(T × share / π)` at the settle (`girth.rs:175`). | the leaf above the node that year, the node's own `T` and `S`, the tree's height for the two rows | Bottom-up, one global scalar, and a memory. A closed subtree lays nothing more (`girth.rs:136`). |
| **Death and retirement** | An axis is closed when nothing in its subtree lives or sleeps (`working.rs:97-108`); a closed lateral that sheds is retired once its fade at the age grown reaches none (`retire.rs:260-293`). | every descendant's state; the kind's shedding delay; a woken bud's kept share, final three cycles after it wakes (`retire.rs:267`) | Bottom-up, an extreme over descendants. |
| **Sag** | A beam bends under the wood and foliage beyond it, at the settle only (`sag.rs:1-13`). | the whole settled tree | Bottom-up, never carried. |

## 3. What a probe can read per axis and year without changing the grower

**The walk exists.** `Paused::begin`, then `grow_to(year)` for every year, leaves the grower between years (`grow/cycle/paused.rs:79`, `178`) [code]. Three probes already read it that way: the oak decade census (`Paused::tips`, `Paused::leaf`; commit `8dc7396d3`, worktree `census300`), the envelope probe (`Paused::axes`, `Paused::nodes`, `Paused::leaf`; commit `62d0bb651`, worktree `envelope`, with `crates/telperion-core/examples/envelope_probe.rs`) and the member step (feature `member-step`, `grow/step.rs` and `grow/step/replay.rs`, worktree `member`). Each proved the tree unchanged by `tree_digest` at 40 and by `catalogue_identity` [measured: the three records]. None of these readers is in `.worktrees/cand` [code].

**With no change to the crate at all** [code]:

- `Paused::settle()` (`paused.rs:219`) gives a full `Structure` at the age grown, from a copy. Its public fields give lineage, kind, birth, origin, `apex_end`, base, and per phytomer the cycle, tip, radius, scale and key (`structure.rs:116-212`). It is the sagged, shed and faded tree in lineage order, without light, size, open or closed, or the raw section. The copy added 3.7 GiB at the oak at 120 on the 12 Nov build [measured: PHASE5-CENSUS.md, M2].
- `grow_census` (`grow/cycle.rs:51`) gives per year the living apexes, held axes and phytomers, leaves, and the lattice's box, nodes and occupied nodes (`grow/cycle/census.rs:41-61`). Nothing per axis.
- `grow_capture_light_at` (`grow/cycle/capture_light.rs:18`) gives one year's leaves, tips, lattice densities and light in full. It regrows the tree from the seed for every year asked.
- The stage callback inside `year` is not reachable from outside: `Paused::cycles` passes its own timer (`paused.rs:202-215`).

**What a probe needs, and where it is.** "Reader" means a read-only method on `Paused` like the two that exist.

| Field | In the per-year state? | Where |
|---|---|---|
| Birth year | yes | `Axis.birth`. A relay or continuation that grows in the year its axis stopped has `birth = cycle - 1` (`grow/shoot.rs:382`), as has a woken bud (`grow/wake.rs:111`). |
| Parent, node on parent, slot | yes | `Axis.origin`. The parent is an index valid for that year only; compaction renumbers (section 4). |
| Kind | yes | `Axis.pa`. The kind its table drew before a turn under shade is not kept; the key holds it (`shoot.rs:349-366`). |
| Chain (which lateral or seed it carries on) | yes, private | `Grower.roots` (`grow.rs:262-264`), or by walking `Origin::Relay` and `Origin::Continuation` as `envelope_probe.rs` does. |
| Length | yes | `Pencil.path` from the root collar to each node (`sketch.rs:65-69`), on the rough layout, no sag. |
| Phytomer and unit counts, by year | yes | `phytomers.len()`, each `Growing.cycle`; `Draws.units.len()`. |
| Girth at base | yes | `phytomers[0].section` and `.sapwood`, m² (`growing.rs:42-43`). The drawn radius also takes the fade share, known only at a settle. |
| Alive, open, closed, retired | yes | `Grower.live`, `Axis.apex_end`, `Working::closed` (`working.rs:101`), `Retirement.fate`. A retired and compacted axis is gone; only a 24-byte `Stand` remains (`compact.rs:8-11`). |
| Light read at the tip | yes for a living apex | `Pencil.light` (`sketch.rs:57-59`), written after the year on that year's layout and read by the next year's decisions (`sketch.rs:113-115`). Stale on a stopped apex. |
| Light anywhere else (an axis's base) | not kept | The lattice is a local of `read_light` and is dropped (`grow/cycle.rs:78-89`). A reader can rebuild it from `Grower.leaves`, which stays until the next deposit (`grow.rs:270`), through `Field::quantised` (`light/field.rs:239`). |
| Unit size, kept share, balance memory | yes | `Pencil.size`, `.kept`, `.memory`; past sizes in `Draws.shade` and each `Growing.size`. |
| Surplus | yes, for the last balance | `Working.light[i]` and `.cost[i]` (`working.rs:38-39`); the surplus is `max(0, light - cost)` (`working.rs:218`). Left from the pass at the start of the year. |
| Vigour received | yes, for the last allotment | `Working.incoming`, `.bud`, `.sub`. |
| Leaf borne in its subtree | not kept | `girth::lay` sums it and discards it (`girth.rs:132-167`). A reader sums `girth::leaf` over open axes, as `envelope_probe.rs` does. |
| Why it stopped (failed, aborted, ended, shed on balance) | partly | `Draws.failed` marks a failure. A shed apex and an aborted one both leave only `apex_end`; the `Stop` reason is not stored (`grow/stop.rs:17-24`, `passes.rs:111`). |
| The draw and its threshold for each decision | not kept | Recomputable from the key, the year and the inputs above. The member step's replay does this for kinds 13 and 14 and panics by name on a relay, a successor or a sleeping bud [measured: MEMBER-STEP-TIME.md, worktree `member`]. |

## 4. Identity across years

**The lineage key is the bud, and a chain shares it** [code]. A lateral's lineage is `key.onto(keyed)`, a hash of its place's path (`grow/shoot.rs:365`). A relay takes its axis's own lineage (`grow/stop.rs:197`, `shoot.rs:363`), so every relay of a limb has the limb's key. A continuation is keyed from the chain's root and the next kind (`stop.rs:67`). A sleeping bud wakes on every axis that carries its bearer on, each with the same key (`grow/wake.rs:44-51`, `80`). Run eight counted the result: keys held by more than one axis are none in the spruce, 25 in the beech at 40, 392 in the oak at 40 and up to 9,953 in the oak at 80 on seed 1007 [measured: FAR-DRAW-PROBE.md run eight]. The oak's limb relays every stop at an abortion hazard of 0.15 a year, so a limb is a new axis about every seven years [arithmetic on the preset rows].

**The index is not stable either.** Compaction drops retired records and moves every held axis down (`compact.rs:1-15`); it runs when the loose axes reach a quarter of those held or 4,096.

**How a probe follows one axis** [interpretation].

- Compaction keeps the held order and new axes are appended (`compact.rs:12-13`), so last year's list and this year's merge in one pass: walk both in order, matching on (lineage, birth, origin kind), and count what is missing as let go. The match is exact as long as two neighbours in the store do not share all three; how often they do is [unknown] and the probe should count it.
- The unit to follow for the lookup idea is the chain: a seed or lateral with every relay and continuation of it, named by its root lineage and its bearer chain's node. A chain's unit in year c is keyed `Key(lineage).child(c)` whichever relay grows it (`advance.rs:24`), except the first unit after a failure (`child(FAILED)`) and the stop decisions after an ended age (`child(ENDED).child(n)`, `advance.rs:29-42`).
- A woken bud that wakes on two carriers is two axes with one key and one birth. They differ by bearer.

## 5. The light field, and what coarse history can be read from it

[code, `light.rs` and `light/field.rs`.]

- **Lattice.** Nodes 0.5 m apart (`light.rs:19`), anchored at the world's origin, in a box that spans the year's leaves and the tips read (`field.rs:58-78`), at most 2^28 nodes (`field.rs:21`).
- **Per node.** Leaf area density as an f32, from a u32 count of 2^-20 m² quanta deposited trilinearly (`field.rs:28`, `239-263`), and the light as an f32. The light sums nine sky directions: overhead, four at 60 degrees and four at 30 (`light.rs:22-24`), each swept down a layer at a time as `exp(-k × depth)` (`light.rs:162-194`).
- **Per year.** Nothing is stored. The field is built after the year's layout, read at the living tips, and dropped (`grow/cycle.rs:78-89`). The grower keeps the year's leaf points and areas (`grow.rs:270`) and each living tip's read.
- **A crown envelope a year** (height, radius by height band and azimuth, leaf by cell on a 2 m or 4 m grid) needs no growth code. A reader bins `Grower.leaves`, or the envelope probe's `Paused::axes` already gives height, crown base, radius by eight sectors and leaf a year [measured: `envelope/tree.tsv`, 1,920 rows].
- **The light at a coarse cell** needs the field rebuilt in the reader from the same leaves, one more sweep a year: 0.08 s of the oak at 40's 1.06 s and 0.83 s of 13.78 s at 80 [measured: COUNTING-PROBE.md, ShadeField].
- **The timing a lookup would have to match.** The light read after year t on year t's leaves decides year t + 1's survival, size and kind turns (`sketch.rs:57-58`, `grow.rs:393-400`).

## 6. The proposed measurement

For the host to accept or change. It is read-only on the present grower.

**Trees and their grow times.**

| Tree | Seeds | Grow, one thread, s | Record |
|---|---|---|---|
| Oak 40 | 1001 to 1012 | 1.06 (seed 1001) | COUNTING-PROBE.md [measured] |
| Oak 80 | 1001 to 1012 | 13.78 (seed 1001) | COUNTING-PROBE.md [measured] |
| Beech 40 | 1001 to 1012 | 0.76 | COUNTING-PROBE.md [measured] |
| Spruce 40 | 1001 to 1012 | 5.80 | COUNTING-PROBE.md [measured] |
| Oak 120 | 1001, 1007, 1012 | 97.2 on the 12 Nov build, seed 1002; on the candidate [unknown] | PHASE5-CENSUS.md [measured] |

- The envelope probe ran the first four rows, all twelve seeds, reading every axis every year, in 45 minutes of wall time on four threads, 11 of them frozen by the desk's watcher [measured: ENVELOPE-PROBE.md].
- The oak to 300 with a read every year and a settle every decade took 351 s and 498 s on four threads at 3.4 and 7.2 GiB [measured: OAK-DECADE-CENSUS.md], so the oak at 120 on the candidate is under that; a few minutes a seed [estimate].
- Seeds 1001 to 1008 fit, 1009 to 1012 test. The oak at 120 has three seeds and is read against the fit from 80, as a check on extrapolation, not fitted.

**The table, one row per skeleton axis per year it is held.** Skeleton means every kind that is not a counted member (FOREST-ROUTE.md section 1). That is about 2,300 held axes on the oak at 40, 17,000 at 80, 6,400 on the beech and 33,000 on the spruce [arithmetic on COUNTING-PROBE.md's shares], so under a few million rows a tree.

- Identity: seed, year, the probe's own running id (section 4), lineage, chain root, kind, birth, origin kind, the parent's id, node on parent, the node's path from the root collar and its height.
- State: phytomers, units, length (pencil path), base section and sapwood, living, `apex_end`, open or closed, fate, `failed`, `ended_relays`.
- What it read: `Pencil.light`, `size`, `kept`, `memory`; subtree light and cost from the balance.
- Derived by the reader: own leaf and subtree leaf; counts of skeleton children by kind; the light at the axis's base from the rebuilt field at 0.5 m and from the same leaves binned at 2 m and 4 m.
- A second table a year: the crown envelope (height, crown base, radius by height band and eight sectors, leaf by 2 m cell).

**Analysis A, what the host asked for.** For skeleton chains by kind, on held-out seeds, the share of variance of (a) log length at age a after birth, (b) log base section at age a, (c) death year (as survival to a, since the run censors it), (d) the count of skeleton children by kind, explained by: kind; then birth year and relative position on the parent; then the parent's length and section at the child's birth and at a; then the coarse light at the axis's base at birth and by year. Binned means first, then a linear fit in logs, each printed with its fit-seed and held-out R². The residual is then cut three ways: its share between trees, its correlation between neighbours on one parent, and its correlation between age a and the gain from a to 2a.

**Analysis B, which the code makes possible and A cannot replace** [interpretation]. Every decision is `draw(key, year) < threshold(inputs)` and the draw is a hash (section 7). So the chance in an axis's life is itself a function of its address, and A's residual mixes that keyed chance with history. B separates them. For every skeleton axis-year, recompute its survival, shedding and kind-turn decisions from its key with the light replaced by (i) the kind's mean light by age, (ii) the coarse light at its place from the 2 m and 4 m envelope, (iii) the light it really read, which must reproduce every decision and is the check. Report by kind and age the share of axis-years whose decision flips, and the leaf at the end age under the axes that flipped. This needs the member step's replay extended to relays, successors and sleeping buds, which it does not cover today [measured: MEMBER-STEP-TIME.md]. It is open loop: a flip's consequences for the light of everything else are not followed.

**What result says the lookup tree is a real route** [the author's bars, for the host to set].

- Under the coarse light of (ii), skeleton decisions flip on under 1 % of axis-years on held-out seeds, and the axes that flipped bear under 5 % of the tree's leaf at the end age, on the oak at 80 as on the beech and spruce.
- A's residual is local: its between-tree share and its neighbour correlation stay under 0.1 at every age, and the gain from a to 2a does not follow the residual at a. That is scatter a keyed draw can carry.
- Section at age a follows from the subtree's leaf curve to within the fn-245 tolerance of 5 % at the trunk, so girth needs a leaf law and no visit of descendants.

**What result says it is not.**

- Coarse light flips decisions on axes that bear more than a fifth of the tree's leaf, or (ii) does no better than (i) while (iii) is needed. Then the light a limb reads is finer than any envelope and the years before cannot be skipped.
- The residual's between-tree share or neighbour correlation rises with age, or the later gain follows the earlier residual. That is feedback through the crown, which is history.
- Subtree leaf, and so girth and shedding, is unexplained by anything known at the axis's birth beyond the factor of four the recut already shows, and B shows that spread is made by flips rather than by the axis's own keys.

**What this measurement cannot tell.**

- Whether a tree generated from fitted laws looks grown, or pops against the grown tree when swapped (the ruling of 15 Nov 2026 on visible change).
- Whether the closed loop holds: a tree grown with every tip reading a recorded coarse history in place of the live lattice, compared to the real one by chain. That is a feature-gated change to the grower and the natural next probe if A and B pass [interpretation].
- What `f` costs to evaluate, and whether girth, balance and closing can be had without summing descendants.
- Anything at 300 years, anything under neighbours' shade, and whether laws computed from a preset's rows at run time can exist for the whole tree space, which the rulings require (nothing per species, nothing hand tuned, nothing prebaked).
- Whether the owner's "growth year by year is the product; a year is a state" admits a tree whose year is looked up. That is the owner's [unknown].

## 7. What already answers part of this, or blocks it

**Nothing read makes the idea impossible. One part of it contradicts the grower as built, and one input is circular.**

- **Contradiction: a death year fixed at creation.** Today an axis's closing is the last death among its descendants, its shedding reads its subtree's surplus, and its girth is a running sum with memory (section 2). A top-down life must replace each by something evaluated from above. The only top-down replacement tried so far is an expectation, and it failed three times.
- **Circular input: the crown's light history.** It is the tree's own output and the envelope probe shows it is set by which few limbs win between 20 and 40 (item 1 at the top). The FOREST-ROUTE.md verdict "L0 is unproven and is where the route can fail" applies unchanged.

**What favours it, already in the code** [code].

- **Every draw is a hash of seed, path and year.** `Key::child` and `Key::draw` are pure (`lineage.rs:37-54`); a unit's key is `Key(lineage).child(cycle)` (`advance.rs:24`); nodes, places, relays, shedding and sleeping buds hang under it (`lineage/keys.rs`). There is no generator state and no draw reads a sibling's order [code for `advance.rs` and `unit.rs`; THINNING-KINDS.md section 4 says the same]. The chance in a part's life is already `f(seed, address, year)`. What is not addressable is the continuous input to each threshold: the tip's light, the unit's size, the balance.
- **The light-free tree is already a function of kind and age.** `closed_form.rs:1-13` computes the expected phytomers of a bud of kind k grown m cycles once per (k, m), "each substructure depends only on its PA and age", and ships as `expected_counts`, `expected_grown`, `expected_kept` and `expected_length` (`lib.rs:55`). It leaves out shedding and light by its own statement. Against it, the realised faint subtrees of the oak at 120 hold 4 to 36 % of the expected scale and wood, the gap being shedding, retirement, shade and allotment together and not split [measured: PHASE5-CENSUS.md, M3].
- **Sag and waking are outside the loop** (sections 1 and 2).

**What favours it, in the records.**

- **A limb that lays, lays the same.** The oak's limb tips laid units of 0.18 to 0.20 m at a mean size of 0.98 to 1.02 in every decade to 300 on seed 1001 [measured: OAK-DECADE-CENSUS.md, table B]. What varies is how many limb tips live: 4 at 40, 11 at 120, 27 at 300.
- **The spruce is close to a lookup already** [recut]. Its trunk laterals' reach at 5, 10 and 20 years after birth has a spread of 0.17 to 0.18 in the log, none of them dead at 20, and thinning its shoots one in 8 left 0.997 to 1.000 of the untouched axes with the same phytomer count [measured: FAR-DRAW-PROBE.md run eight].
- **Leaf at 80 follows leaf at 40** to within 15 % on twelve of twelve oak seeds, and 0.84 to 1.00 of the leaf at 80 sits on limbs alive at 40 [measured: ENVELOPE-PROBE.md]. After about 40 the crown's coarse history is predictable from its own earlier state.

**The recut run for this survey** [recut]. Source: `envelope/limbs.tsv.gz` and `envelope/tree.tsv` (worktree `envelope`, same evidence directory), 99,618 rows, one per living first-order lateral of the trunk per year, twelve seeds. Script: `/home/daniel/.cache/claude-tmp/claude-1000/-home-daniel-Projects-telperion/d6d5cb56-440a-44f4-803a-6a595b8a3532/scratchpad/lookup/recut.py`, pure Python, not in the repository. Least squares in logs, fitted on seeds 1001 to 1008, R² given as fit / held-out (1009 to 1012).

| Tree, quantity, years after birth | n fit / test | sd of the log | kind | + birth year, relative height | + tree's leaf and height that year | residual between trees | residual, neighbours on the trunk |
|---|---|---|---|---|---|---|---|
| Oak reach, 5 | 1017 / 516 | 1.06 | 0.38 / 0.41 | 0.78 / 0.83 | 0.83 / 0.86 | 0.14 | r 0.47 |
| Oak reach, 10 | 922 / 455 | 0.83 | 0.22 / 0.25 | 0.66 / 0.71 | 0.69 / 0.72 | 0.11 | r 0.25 |
| Oak reach, 20 | 634 / 316 | 0.68 | 0.12 / 0.11 | 0.38 / 0.42 | 0.39 / 0.42 | 0.06 | r 0.08 |
| Oak reach, 40 | 291 / 136 | 0.81 | 0.24 / 0.23 | 0.28 / 0.22 | 0.30 / 0.18 | 0.04 | r 0.06 |
| Oak leaf, 10 | 921 / 454 | 1.52 | 0.53 / 0.47 | 0.58 / 0.49 | 0.59 / 0.47 | 0.05 | r 0.15 |
| Oak leaf, 20 | 630 / 313 | 2.34 | 0.68 / 0.65 | 0.69 / 0.63 | 0.70 / 0.63 | 0.04 | r 0.05 |
| Oak leaf, 40 | 290 / 136 | 2.49 | 0.70 / 0.70 | 0.71 / 0.70 | 0.72 / 0.71 | 0.05 | r 0.14 |
| Beech reach, 10 | 379 / 197 | 0.48 | 0.06 / 0.23 | 0.15 / 0.26 | 0.16 / 0.21 | 0.07 | r 0.06 |
| Beech reach, 20 | 222 / 103 | 0.49 | 0.02 / -0.01 | 0.02 / -0.01 | 0.03 / -0.02 | 0.03 | r -0.12 |
| Beech leaf, 10 | 378 / 197 | 1.29 | 0.45 / 0.68 | 0.45 / 0.68 | 0.46 / 0.68 | 0.01 | r -0.08 |
| Beech leaf, 20 | 222 / 103 | 1.72 | 0.35 / 0.47 | 0.36 / 0.49 | 0.37 / 0.48 | 0.02 | r -0.15 |
| Spruce reach, 10 | 1008 / 514 | 0.17 | 0.00 / 0.00 | 0.00 / -0.01 | 0.00 / -0.01 | 0.01 | r 0.04 |
| Spruce leaf, 20 | 636 / 313 | 0.36 | 0.00 / 0.00 | 0.00 / 0.00 | 0.00 / 0.00 | 0.01 | r -0.01 |

- **Persistence.** The oak's reach residual at 10 against 20 years correlates at 0.89, and at 20 against 40 at 0.83; against the residual of the later gain, 0.08 and 0.04. The beech reads 0.83 and 0.05, the spruce 0.97 and -0.07. A lateral keeps the deviation it has, and its later gain does not follow it.
- **Survival** (subtree still in leaf, of laterals seen in their first two years). Oak: 0.69 alive at 5 years, 0.52 at 20, 0.36 at 40. Kind alone explains it at a held-out Brier skill of 0.92, 0.53 and 0.44; birth decade and height on the trunk add nothing. Beech: 0.83 alive at 20, skill 0.42. Spruce: all alive at 20.
- **Reading** [interpretation]. The unexplained part is large on the oak and beech, grows with age, and is local: a tenth or less of it is shared by a tree, neighbours barely share it, and later gain is independent of earlier deviation. That is the pattern independent events on each lateral leave, which is what keyed draws are. It does not show feedback through the crown at this resolution. It also does not show the events are reproducible under coarse light; only analysis B can.
- **Limits.** One generation only (laterals of the trunk, of every kind). Reach is the horizontal distance of the farthest leafy tip in the subtree, a stand-in for length. A row exists only while the subtree bears leaf. No light predictor is in the table. Relative height is near 1 for most laterals, since they are born on the trunk's newest unit, so it carries little.

## What was not read, and what is unknown

- **Not read:** `grow/parallel.rs`, `grow/draw.rs` past line 140, `geometry/`, `presence.rs` beyond `Draws`, `presence/windows.rs`, `shed.rs`, `dormant.rs` beyond `draw`, `schedule.rs`, `contract/decide.rs`, `closed_form/` beyond the module headers, the beech and spruce presets beyond their `shadeShort` rows. COUNTING-PROPOSAL.md, FAR-LEVEL-DESIGN.md, PHASE5-CENSUS.md, COUNTING-PROBE.md, COUNTED-MEMBERS.md and FAR-DRAW-PROBE.md were read in the sections quoted, not in full.
- **Unknown:** the oak at 120 on the candidate (time, memory, counts by kind); whether `Windows` reads anything of the tree's age that a lookup could not; the spread of unit size on skeleton kinds other than the limb; how deaths split by cause; how often two axes share lineage, birth and origin kind; the rate at which coarse light flips a skeleton decision, which is the number the idea turns on.
