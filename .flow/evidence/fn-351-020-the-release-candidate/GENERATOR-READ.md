# The generator as read by the host, 16 Nov 2026

Owner, 16 Nov 2026: "let's have you really understand how the generator works right no, where the bottlenecks are for the goals we want to achieve. For each component/process we want a justification for its existence (otherwise we might be able to delete it with an adjustment and gain performance) and if it should exist let's evaluate how we could make it faster."

Read by the host (Fable) from the code at `8aa72c271`, starting 20:13, not through a reader. Nothing was built, run or timed today: the machine's load was 10 to 37. Every time and count below is quoted from an earlier record and says which. Marks: [code] read in the file named; [record] quoted from an evidence file; [paper] the host's arithmetic or reasoning, not run; [unknown].

## What was read, and what was not

- **Read in full:** `telperion-space/src`: `lib.rs`, `grow.rs`, `grow/cycle.rs`, `cycle/passes.rs`, `cycle/working.rs`, `cycle/retire.rs`, `grow/shoot.rs`, `unit.rs`, `advance.rs`, `stop.rs`, `sketch.rs`, `deposit.rs`, `settle.rs`, `draw.rs`, `light.rs`, `light/field.rs`, `girth.rs`, `allocation.rs`, `presence.rs`, `geometry/lay.rs` (to line 420). `telperion-core/src`: `pipeline.rs` (the build), `pipeline/field.rs`. `docs/tree-space.md`, `docs/pipeline.md`. Records: `SPEED-ROUND-2.md`, fn-368's Problem, `FOREST-ROUTE.md` section 1.
- **Read in part:** `cycle/paused.rs`, `cycle/compact.rs`, `parallel.rs`, `wake.rs`, `presence/windows.rs`, `species.rs` (the settings of an age), `pipeline/drawn.rs`.
- **Header comment only:** `lineage*`, `contract*`, `shed.rs`, `sag*`, `dormant*`, `structure*`, `schedule.rs`, `closed_form*`, `unfold.rs`, `fine*`, `upward.rs`, `cores.rs`, `blend.rs`, `chain.rs`, `tolerance.rs`, `transcendental.rs`, `geometry.rs`, `geometry/place.rs`, `stand.rs`, `sagged.rs`, `q.rs`.
- **Not read:** the conversion (`pipeline/space.rs`), the leaf plan (`pipeline/stage.rs`, `foliage/`), the field's cell rule (`field/splat.rs`), the Wasm binding, the renderer. So what the site's call costs after growth is not understood yet.

## 1. What the generator is

A species is a chain of up to 15 physiological ages. An age is a table: how long an apex stays in it, its yearly survival, the zones of a growth unit (how many nodes, how many buds a node, which age each bud becomes and with what probability), angles, internode length, leaf area a node, and about thirty responses (shade, balance, sag, sapwood, relays, sleeping buds) [code: `species.rs`].

A tree is grown as an explicit population. Every living apex grows one growth unit a year: its nodes one by one, each node's bud places one by one. Every lateral bud is a new axis with its own records. Nothing is aggregated: the oak at 40 lays 912,157 nodes on 136,804 axes over its life and keeps 326,166 on 51,271 [record: SPEED-ROUND-2.md].

Growth is not limited by carbon. The tables say how much an apex grows; light and the balance only take away (a shaded apex dies, a lateral in deficit is shed, a bud in shade becomes a shorter kind) or shift size within one age's population. The allotment is normalised so "each group's presence-weighted mean size is 1" [code: `allocation.rs`, `sizes`]. So the tree is a branching process with deaths, and its cost is the number of births.

### A year [code: `grow.rs` `year` and `step`; the files named]

1. **Compact** (`cycle/compact.rs`): drop retired subtrees' records once a quarter are loose.
2. **Open** (`working.rs`): mark every axis on the way from the root to a living apex or sleeping bud.
3. **Retire** (`retire.rs`): each subtree that just closed is copied, run through the settle's own code, and freed if its fade is none.
4. **Balance** (`passes.rs`): each living tip earns size × light and is charged size × (height / potential height)²; sums go up the open tree; every open lateral subtree gets one keyed draw on its remembered balance and is shed or kept.
5. **Allot** (`passes.rs`, `working.rs`): the tree's lit presence is split at every fork by apical control; each living apex gets a relative size.
6. **Units** (`advance.rs`, `unit.rs`, `stop.rs`, `parallel.rs`): each living apex: survival draw under its light, then its unit's zones, nodes, buds, kinds, then abortion, end of age, relays.
7. **Wake** (`wake.rs`): sleeping buds due this year sprout.
8. **Sketch** (`draw.rs`, `geometry/lay.rs`): the year's new nodes are laid in space, one `Layer::step` a node.
9. **Deposit** (`deposit.rs`): each node in leaf puts its area at its tip into a list.
10. **Shade** (`light/field.rs`): the list goes onto a 0.5 m lattice (8 corners a leaf), is swept from 9 sky directions, and read at each living tip for next year.
11. **Wood** (`girth.rs` `lay`): tips down, every node of every open axis gets the leaf above it and lays the sapwood it is short of.

### The settle, once [code: `settle.rs`]

Widen every node record (72 to 136 bytes), assign presences, shed by fade, scale, radius from section, then lay every kept node in space again (`place`), gather the sag's loads, and lay every kept node a third time under sag.

### The site's call [code: `pipeline.rs`, `drawn.rs`, `field.rs`]

`build(family, { field })`: grow and settle, convert to the pipeline's tree, clothe, prepare the leaf plan, then write every wood sweep and every leaf record into the 36-cell grid. The field is read from the drawn tree, never from the grower.

## 2. The cost, as the records give it

- **Time is births.** 1.16 to 2.01 µs a node laid across the oak at 40 and 80, the beech, the spruce and Telperion [record: FOREST-ROUTE.md]. About 16,400 instructions a node laid on the oak at 40, of which the example's digest is about 40% [record: SPEED-ROUND-2.md; the division is the host's].
- **Most births die.** On the oak at 40, 64% of nodes laid are gone by 40 [paper, from 912,157 laid and 326,166 kept].
- **Most of what lives is small shoots.** 85.8% of held nodes, 96.9% of held axes, 96.0% of living tips on the oak at 40 are twig and short-shoot kinds; the spruce 61.6%, 92.3%, 83.1% [record: FOREST-ROUTE.md].
- **The yearly passes are three quarters.** Oak at 40: six passes 0.77 s, settle and the rest 0.29 s; spruce 4.31 and 1.49 s [record: FOREST-ROUTE.md].
- **No pass dominates.** Oak at 40 on four threads, 0.98 s: Balance 0.23, Sketch 0.18, Units 0.14, Wood 0.07, ShadeField 0.07, Allot 0.05. Spruce, 4.67 s: Sketch 1.04, Balance 1.03, Wood 0.42, Units 0.41, ShadeField 0.41, Allot 0.25 [record: fn-368]. "Balance" there is everything from the last report to the balance's end, so it holds compact, open and retire as well [code: `Paused::cycles`, `tick`].
- **No function dominates.** Largest 7.4%; the allocator and copies 16.9%; `Layer::step` 9.6%; the deposit 8%; pinned libm 6.2%; the wood 5.3%; the contract's logs 4.3% [record: SPEED-ROUND-2.md].
- **The gap.** The site's call against 0.1.4: oak 9 to 17 times, birch 3 to 6, ordinary 5 to 8, spruce 43 to 51, Two Trees 35 to 325 [record: RELEASE-CHECKS.md]. How the candidate's call splits between growth, conversion, plan and field: [unknown]; on the 3 Nov grower growth was 88 to 95% [record: fn-329].

So one number sets the cost: nodes laid, at about a microsecond each. A tenfold gain needs a node to cost a tenth, or a tenth of the nodes, or both by three.

## 3. Each part: why it exists, what it costs, whether it could go, how it could be cheaper

Shares are of the oak at 40's grow unless said. "Could go" is the host's reading of the code and is a question for a test, never a finding.

| Part | Why it exists | Cost | Could it go? | Could it be cheaper? |
|---|---|---|---|---|
| **The age tables and the unit, node and bud loop** (`unit.rs`, `advance.rs`) | The botany: the product. | Units 14%; `grow_unit` 4.4% | No. | It visits every node and every bud place. Whether a small shoot needs its nodes while it grows is the question below (A). |
| **Keyed draws** (`lineage.rs`) | A draw is a hash of the bud's path, so a branch added anywhere moves no other draw, cores do not change the tree, and a parameter walk is continuous [code]. | Not split out [unknown] | No: order independence is what lets the cores and any skipping work at all. | A hash a decision is already cheap; the count of decisions is the cost. |
| **Presences and windows** (`presence.rs`, `windows.rs`, `contract/`) | "Continuity by construction": an element grows in from nothing as a setting crosses its draw, so a slider or a blend between species never pops (docs/tree-space.md, claim 3; Phase B). | Logs 4.3%, `assign_one` 2.1%, `node_wood` 2.4% before speed round 2, plus a share of every decision [record]. Extra axes: an apex that "all but stopped" also grows the relay it would have had [code: `stop.rs`, `advance.rs`]. How many axes exist only as such faint twins: [unknown] | Not without the owner: it is one of the programme's four claims. A fixed tree at a fixed setting does not need it; the studio's sliders and `blend` do. | Measure the faint twins first (B). |
| **The rough layout** (`draw.rs`, `Layer::step`) | Light needs a place for each leaf, and each new lateral needs its bearer's frame. | Sketch 18% (spruce 22%); `draw` 7.4% | Not while light is spatial. | It runs the full walk a node: 3 keyed draws, a sin and cos, an exponential, two rotations, the lifts, the ground rules. The light lattice is 0.5 m; a short shoot is a few centimetres. And the settle lays everything again, differently (sag, bending at the final age), so the light is already read on places the tree does not end at. A coarser layout for light is a change of the tree, not of its principle (C). |
| **The deposit** (`deposit.rs`, `field.rs`) | Leaf area onto the lattice. | 8%, eight corners a leaf, 912,157 leaves | No. | One deposit a growth unit where the unit is shorter than a cell: 3 to 5 times fewer on short shoots [paper] (A). |
| **The sweep and the read** (`light.rs`) | Beer–Lambert shade, the feedback that shapes the crown. | ShadeField 7%; the sweep itself 0.6% | No. | Already small. |
| **The balance** (`passes.rs`, `contract/shed.rs`) | Self-pruning and a bounded tree: fn-197, fn-349, fn-363. | Part of "Balance" 23% [share inside it: unknown] | No. | One keyed draw, a window and a memory for every open lateral every year, 96.9% of them twigs with one tip. Whether a twig needs a draw of its own every year, or its bearer could draw for its twigs, is what the group draw asked and the code answered no to on 16 Nov (`FINE-SHOOTS-AS-BUILT.md`). |
| **The allotment** (`allot_one`, `Working::split`, `sizes`) | The size response to light, ψ (`shadeSize`): fn-197, host decisions 11, 14, 23. | Allot 5% oak, 5.4% spruce, 7.7% beech at 80 [record: fn-368] | **Yes, where no age sets ψ.** `drawn` returns 1 at ψ = 0, and a size is then Σp / Σp = 1 to the bit [code: `allocation.rs`; paper]. `shadeSize` is non-zero only on the oak and the ordinary tree [code: `presets/*.values`, counted by grep]. So the spruce, beech, birch, palm, Telperion and Laurelin run the whole pass every year to write 1.0. It runs because the one cycle runs "every phase every cycle for every species" [code: `allots`]. | Skip it when every ψ is 0: the same tree to the bit, on paper. Not run. |
| **The year's wood** (`girth::lay`) | Sapwood for the leaf above, heartwood that stays: fn-354, the old oak's trunk. | Wood 7% oak, 9% spruce, 10% beech | No. | It visits every node of every open axis every year. Between two laterals the leaf above is constant, so a run of nodes shares one sum; the ring needs one record a run, not a node [paper] (A). |
| **Retirement and compaction** (`retire.rs`, `compact.rs`) | Memory: a dead subtree is freed as the tree grows, so old trees fit (fn-255, fn-333, fn-357). | Evaluation 3.2% and its allocations, perhaps 6%; compaction 1.1% | No for old trees. | It copies each closed subtree and runs the settle's code on the copy. Speed round 2's candidate 7 (one forest a year, no copies) was not built. |
| **Records and the allocator** | Five growing lists an axis (nodes, node draws, path, unit draws, shade), 136,804 axes [record] | 16.9% | The lists, no; their layout, yes. | Speed round 2's candidate 9: shared stores, 6 to 9% on paper. A twig as a fixed-size record (the flat record) is the larger version. |
| **Sleeping buds** (`dormant.rs`, `wake.rs`) | Epicormic shoots and the spruce's branchlets: fn-202. | Not split [unknown] | No. | [unknown] |
| **The settle's two lays and the sag** (`place`, `sag.rs`) | The final geometry: bending at the final age, and limbs that droop under load (fn-200, fn-203). | Settle and the rest 27%; `lay` 5.8% | One of the two lays might: the sag's loads are gathered "on the tree as it stands before it bends", and the grower already holds every kept node's place from the rough layout [code: `sag.rs` header, `structure/growing.rs`]. Whether the loads read from those places give a tree the eye cannot tell apart is a test [unknown]. | Lay once and bend in the same walk needs the loads first; see left. |
| **Widening 72 to 136 bytes, assign, scale, thicken** | The grower's compact record becomes the tree's (fn-358). | `settled` 1.5%, `assign_one` 2.1% | No. | Small. |
| **The contract's own f32 arithmetic and pinned libm** (`contract.rs`, `transcendental.rs`) | A native and a Wasm build grow the same tree to the bit; it also served the GPU grower, deleted in fn-353. | libm 6.2%, logs 4.3%, rounding 3.3% before round 2 | The owner's call: bit equality between native and Wasm is a test convenience and a promise in the docs. | Round 2 took the rounding. |
| **Conversion, clothing, leaf plan, field** (`telperion-core`) | The site's answer. | [unknown] on the candidate | The field could read leaf density from the grower's own lattice, which is finer than the site's grid; PHASE6-SURVEY.md noted nothing does. Not worth it unless this part is a real share. | Measure first (D). |
| **The windows' tables** (`windows.rs`, `closed_form/`) | The expected wood a draw weighs itself against. | Built once per species and year, four kept in the process; "where every age may sleep for centuries one costs seconds" [code]. The site makes a fresh Wasm instance a tree [record: fn-249], so it may pay this on every tree. RELEASE-CHECKS.md timed warm builds only. | With presences. | Measure cold against warm in Wasm (D). |

## 4. What the reading changes

1. **The cost is a count.** Every earlier speed round worked on the cost of a node (3 to 7% a round). The count of nodes was left to "counted foliage", which was built in place at 1.13 times and never as designed.
2. **Three things are done a node that the model cannot resolve a node** on a small shoot: its place in space for a 0.5 m lattice, its own leaf deposit, its own sapwood ring every year. That is (A) below, and it is the flat record's ground, seen from the code: about 86% of the oak's held nodes.
3. **One pass computes nothing on six of eight presets** (the allotment). Small, certain on paper, and the kind of thing the owner asked for.
4. **The light is read on a layout the tree does not end at.** So the rough layout's node-level precision buys consistency with nothing.
5. **The continuity machinery is in every decision** and may be growing faint duplicate axes. Its cost is not known.
6. **What the site pays after growth, and whether it pays the tables cold, is not known.**

None of this reaches ten times by itself. The host does not yet see the fundamentally different approach the owner hopes for; it sees where to look: what a small shoot must be while it grows.

## 6. What the measurements say (16 Nov 2026, 20:22 to 20:46)

`GENERATOR-COUNTS.md` (Opus, probe branch `fn-351-genread-probe`) and `SITE-CALL-STAGES.md` (Sonnet, `fn-351-sitecall-probe`). Counts and shares; the desk's load was 8 to 46. The host has read both files.

**Corrections to section 3, the host's errors:**

- **The allotment is not 5 to 8%.** Skipping it where no age sets `shadeSize` leaves every digest equal on the six presets and the pinned test green, as the paper said, and saves 0.8 to 1.4% of the process's instructions. The 5 to 8% was a pass's seconds on four threads, read as its share of work.
- **The continuity machinery grows no twins.** No tree made an axis with two successors. 1.4 to 4.3% of nodes laid are on axes made at a presence under 1. Its cost is its arithmetic in each decision, nothing more.

**Findings:**

1. **Almost everything grown is a shoot that never reaches the length of one light cell.** Axes under 0.5 m at the end of their growth hold 95.9% of the nodes the oak at 40 lays (seed 1001; 96.6% and 95.6% on seeds 1 and 1234; 96.5% at 80), 99.5% on the spruce, 97.0% on the beech, 84.4% on the birch, 90.8% on the ordinary tree, 97.3% on the Two Trees. They take 96.5% of the oak's balance decisions and 86.2% of its wood visits. The rest, the axes of 0.5 m and more, is 867 axes and 37,210 nodes on the oak, 274 axes and 12,161 nodes on the spruce.
2. **Most of those bear nothing.** Short axes that bore no lateral, no continuation, no relay and no sleeping bud hold 74% of all nodes laid on the oak at 40, 81% on the spruce, 83% on the beech, 82% on the birch, 87% on Telperion, 39% on the ordinary tree [paper: A1 less A3's "any of the three"]. A third of the oak's axes (43,969 of 136,804) never laid a node. Almost no short axis of the oak lives past 5 years.
3. **The light cannot tell where on a short shoot its leaves are.** With every short axis's leaf deposited at the axis's base, the light read at the living tips differs by 0.0073 on average on the oak (of a light between 0 and 1), by more than 0.05 on 9 of 314,077 reads, and by more than 0.05 on no read on the spruce, the beech, the birch or the Two Trees.
4. **The site's call is nine tenths growth, and the tenth left is already the size of 0.1.4's whole call.** In Wasm, warm: growth with the settle, the conversion and the clothing 86 to 93%, the leaf plan 1 to 5%, the field 5 to 10%. On the oak the field is 80 to 145 ms and the plan 20 to 45 ms; 0.1.4's whole call is 147 to 202 ms. On the spruce the field and plan are about 765 ms against 0.1.4's 134 ms. A fresh instance costs 1.00 to 1.19 times a warm one on the oak, birch and spruce, so the tables are not the cost; the ordinary tree's 2.65 is unexplained [unknown].

**What follows, the host's reading:**

- The earlier class, "members" by kind, held 85.8% of the oak's held nodes and 61.6% of the spruce's (`FOREST-ROUTE.md`). By length the class is larger and needs no kind: it is 96% and 99.5% of nodes laid. The spruce's boughs are chains of short axes, so a per-axis class overstates what needs no place in space there; finding 2's class (bears nothing) is the safe one.
- For a shoot of finding 2's class, everything the grower does a node (a place in space each year and twice more at the settle, a leaf deposit at eight lattice corners, a sapwood ring a year, a 72-byte record with its draw and its path) serves nothing the model can resolve. What must stay is what it decides: its survival and its shedding each year under the light at its base, its nodes and buds by their keyed draws, the leaf it hands the light and its bearer's wood, its surplus to its bearer's balance, and that it holds its bearer open while it lives (`FOREST-ROUTE.md` section 2 lists the same couplings).
- This is not a new route. It is the counted shoot the owner accepted on 10 and 11 Nov 2026, built once in place of its design at 1.13 times, and estimated as a flat record at 0.26 to 0.30 s for the oak at 40 against 1.06 s. What is new today is the ground under it: its class by length (finding 1), that light cannot see inside it (finding 3), and that the site's call needs the same thing after growth (finding 4).
- It does not reach 0.1.4's time on paper for every tree. The recorded estimate leaves the oak near twice 0.1.4's call; a shoot-year's own decisions were measured at about 0.5 µs inside today's machinery (`COUNTED-MEMBERS.md`, through `FOREST-ROUTE.md`), and what they cost in a loop written for them is [unknown]. That number decides how far the route goes.

## 5. Measurements to take before any design (counts, not seconds, so the machine's load does not matter)

- **(A)** On each preset: nodes laid and held, split by whether the axis is shorter than a light cell; deposits and wood visits a year for that class; how many such axes bear a lateral or a sleeping bud (what a node-free record would have to keep).
- **(B)** Axes and nodes whose presence is under 0.01, 0.1 and 0.5 at the settle, and how many were made as the twin of an apex that carried on.
- **(C)** The light at living tips with every short shoot's leaf deposited at its base against at its nodes: how many tips change by more than 1%.
- **(D)** The site's call in Wasm by stage (`Stages`), instructions if a counter is to hand, cold instance against warm, on every preset.
- **(E)** The allotment skipped where every ψ is 0: the digests equal, and the instructions saved.
