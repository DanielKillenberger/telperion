# The small shoot as a flat record, and a field that reads it: design for a throwaway build, 19 Nov 2026

Host's design (Fable), written in the night of 18 to 19 Nov 2026. It is built on a throwaway branch only (owner, 18 Nov 2026 23:48: "1 yes. 2. sure", `RULINGS.md`). Nothing here enters the candidate before the owner has seen the result.

It is a delta on two earlier records, which the builder reads first and in full:

- `COUNTING-PROPOSAL.md` (14 Nov), the flat member as first designed. Its section 2 is the law pass by pass.
- `COUNTED-MEMBERS.md` (14 Nov, in `.worktrees/member` and on this build's base branch), what building it in place taught: section 2's code facts and section 3's table.

**Tags.** [measured] with its record. [code] read in source by the record named. [arithmetic] computed here. [estimate] the host's guess. [unknown]. A design rule carries no tag.

## 1. Why this build, and what is new in it

- The in-place member (14 Nov) kept each shoot's `Axis`, `Draws`, `Pencil` and working-set entry and gained 1.13 times. A short's unit-year costs about 4.4 µs today [arithmetic: 0.74 of 1.06 s over 168,795 short units, `COUNTED-MEMBERS.md` section 1] and its own decisions 0.36 µs [measured: `MEMBER-STEP-TIME.md`]. So nine tenths of a small shoot's cost is the machinery that carries it as an axis, and only a record with no axis removes it.
- The flat record was estimated twice and never built (`ROUTES-LEDGER.md` row 24). What made it "days" was holding it to the individual tree's bits, which needs every member to stand in its bearer's sums in the order its axis would have had (`COUNTED-MEMBERS.md` section 2).
- **This build does not ask for the individual tree's bits.** AGENTS.md, "Generator evolution": a measured gain may change seeded specimens. The tree is held by its statistics over twelve seeds, by one seed giving one tree, by a pause equalling a growth through, and by any number of cores giving one tree. That removes the ordering problem: a bearer's sums over its members are taken in the members' own order.
- **New against the proposal:** the light is read at the shoot's base (section 3, if the probe's R2 allows), a kind that bears nothing draws only what its life reads (the "lean" unit, `SHOOT-REPLAY.md`), and the site's field reads the records and builds no twig (section 5).

## 2. Which laterals are records

Scope one, this build: a lateral whose kind is **barren and short**, both read from the species' tables at load and neither from a name.

- **Barren:** no zone of the kind gives a bud that can live, no sleeping bud, no relay, no continuation and no move to another kind. This is `count::carriable` on the base branch [code: `COUNTED-MEMBERS.md` section 3], which already names the oak's and the beech's short.
- **Short:** the kind's extent bound at base scale 1 is at most `light::CELL` (`Kept::reach_bound`, test-only on the base; the build may call it behind the probe feature).

A bud drawn as such a kind that turns kind under shade is tested at its turned kind. Everything else is an axis as today. No promotion exists in scope one, since a barren kind can make nothing a record does not carry.

Scope two, only after scope one meets its bars and only on the host's word: kinds whose every lateral is a scope-one kind (the oak's twig), carried as a record that holds records.

## 3. The record and its year

A member lives in a list on its bearer `Axis` (`members`), in the order made. It has no `Axis`, `Draws`, `Pencil`, phytomers or working-set entry, and no pass visits it except through its bearer.

**It holds:** its lineage key; kind; birth cycle; the node of its bearer it stands on; its base point (the bearer's node tip when it was made) and base heading; `base_scale`, `running`, `kept`; the balance's memory; the year's light; for each unit grown its survive, persist and size, its node count and its leaf; the cycle its apex ended, if it has; its base section and sapwood. The builder packs it; the host asks for no byte count, only that nothing a year allocates.

**Its year, in the grower's existing order of passes.** Each line names the existing function whose arithmetic is used. Nothing in `advance.rs`, `unit.rs` or `stop.rs` is written a second time for the product path: the member calls the same decision with a home that counts where an axis pushes (`COUNTED-MEMBERS.md` section 2, last item but one). The lean unit for a barren kind skips each node's place and bud draws, the order draw and sort, and each bud's presences, as `grow_lean` does on the replay branch; those are drawn only when the shoot is built.

| Pass | A member |
|---|---|
| Balance | Its surplus and charge as an open lateral's today (`passes.rs`, `contract::shed::balance`), the height read at its base. Its bearer's sums add each living member's terms while the bearer is visited. `keep` and `shed` come down from the bearer as the walk gives them to a child. |
| Allot | It stands in its bearer's split as a child at its node (`Working::split`, `allocation.rs`). Where `shade_size` is 0 its size is 1 and nothing is summed. |
| Units | The lean unit: the survival draw against `shaded(viability, hazard, light)`, the abortion draw, the end of its age, the unit's share and size, each zone's node count and presences, the unit's leaf. |
| Sketch | Nothing. No node is laid. |
| Deposit | The year's leaf of all its living units, one deposit, at the point section 4 names. A kind whose leaf lasts past its year deposits each older unit's kept leaf with it, by the same retention the individual uses. |
| Shade | Its light for next year, read trilinearly at the point section 4 names. |
| Wood | It hands its leaf sum to its bearer's node, as a lateral does in `girth::lay`. Its own base `[T, S]` takes `ring` under its whole leaf. |
| Open, retire | A bearer with a living member stays open. A member whose apex ended keeps its end cycle and leaves the list after its kind's shedding delay; its last living enters its bearer's fade as a `Stand`'s does. |
| Compaction | It moves with its bearer. |

**The settle.** For a request that asks only for the field (section 5) no member is built. For any other request every held member is built from its key into an ordinary axis before the settle, by the base branch's `Grower::build` adapted to the record. The second path is needed for the tree's statistics and for the look; its time is reported and is not this build's bar.

## 4. Where a member reads and writes the light

**At its base, both ways.** A member reads next year's light trilinearly at its base point, takes its height there, and deposits its year's leaf there in one deposit.

- Read at the base: 0.015 to 0.39% of small shoots that bore nothing change a recorded year's decision on six trees, and nodes laid fall by 0.007 to 0.18% [measured: `SHOOT-REPLAY.md` R2]. Each recorded year is replayed alone from its recorded state, so a changed death does not remove the later years, and this does not bound changed whole lives or leaf.
- Deposited at the base: the light at living tips moves by 0.0073 on average on the oak, and by more than 0.05 on 9 of 314,077 reads [measured: `GENERATOR-COUNTS.md` C, every short axis's leaf at its base].
- Both together, with the tree answering year after year: [unknown]. The twelve-seed bar of section 7 is the measurement.

The base heading is kept for the field's chord (section 5) and for building the shoot; the growth does not read it.

## 5. The field reads the records

Today the field is a read-out of the drawn tree: each solved node's wood sweep and each leaf-plan descriptor (a leaf-bearing segment with its station count, limb system and reach) written into the cells it meets [code: `pipeline/field.rs`, `field/splat.rs`, `foliage/plan.rs`, read by the host 18 Nov]. The grid is 36 cells a side over the tree's box, so a cell is the tree's largest extent over 34: about a light cell on a tree of 17 m.

For a field-only request the drawn tree holds the axes only, and each living member reaches the field as one record:

- **Wood:** one sweep from its base to its chord tip (base + heading x the length of its units), tapered from its base section's radius to its tip's.
- **Leaves:** one descriptor on that chord whose station count is what the plan would count on the built shoot: `station_count` over its grown wood in whole micrometres, cut by the same retention, with the limb system of its bearer and the reach the plan gives its kind.

So the field's leaves still sum to the plan's total for the tree as built, to within the stations a bent shoot and its chord seat in different cells. The conversion, the clothing and the plan run on the axes alone.

**Not designed here:** a mesh or a view that leaves members unbuilt (Phase 6).

## 6. What the builder may not decide

Anything that changes what a shoot's life reads, which kinds are records, the order of the year's passes, or what the field counts. The builder stops and writes the question into its report.

## 7. Bars, written before the build

### What the probe gave (`SHOOT-REPLAY.md`, 16 and 18 Nov)

- Each recorded year's decision of a small shoot that bore nothing replays exactly from its recorded state, light, size and kept share: every one of 40,411 to 1,232,825 apex-years on six trees, one ordinary-tree record being out of the replay's reach [measured: R1]. This is an exact replay of recorded decisions, not a life reproduced with its balance, allotment and retirement; the build is that test.
- The lean unit agrees with the full unit on every record [measured].
- The lean unit costs 1,396 to 1,623 instructions an apex-year on five trees (141 ns on the oak) and 5,434 on the ordinary tree; the full unit 2,433 to 3,767 [measured: R3]. The host's estimate of a third of the full unit was wrong; it is 43 to 57%.
- The barren kind that makes axes in number ends short and barren on every axis it makes: PA 14 on the oak, beech, birch and ordinary tree, PA 12 on the spruce [measured: R5]. So scope one's class is known at birth from the tables, and it is 74% of the oak's nodes laid, 81% of the spruce's, 82% of the birch's, 83% of the beech's and 39% of the ordinary tree's [measured: R4's share of nodes not T, taken from 1].

### Stage A, the grower. Oak at 40, seed 1001, one thread, the switch off against on, same binary

- **Instructions of the growth and the settle, no member built** (`count.py`, the base branch's `members-ab.sh` adapted). Expected on/off 0.30: the shoots' share of nodes laid, 0.74, goes; their lean decisions come back at 234,715 x 1,408 = 0.33e9; their sums, deposit, light read and `ring` at 1,000 to 2,000 instructions a member-year add 0.2 to 0.5e9 [estimate, the weakest input]. **Pass at 0.36 or under. Kill over 0.50:** a build that removes the axis records and still keeps half the instructions has a cost the reading missed, and the builder stops and reports the profile.
- **Seconds,** medians of five pairs, the six passes and the settle: reported, expected about 0.32 s against 1.06 s [arithmetic from the ratio].
- **The tree, seeds 1001 to 1012, every member built at the settle:** the medians of height, spread, trunk diameter at 1.3 m, the year's leaf, living tips and kept phytomers each within 5% of the individual tree's. **Kill if any is over 10%.** Reported without a bar: the beech, the spruce and the birch at 40 on seeds 1001 to 1003.
- **One seed, one tree:** the same request twice gives one digest; a pause at 20 grown on to 40 gives the tree grown at once; one core and four give one tree. With the switch off, `catalogue_identity` passes and the oak's digest is `8411091564324910132`.

### Stage B, the field (dispatched after stage A meets its bars)

- **The field from records against the field of the same tree with every member built,** oak at 40, seed 1001, 36 cells a side: the leaves summed over the grid within 1%; cells whose `foliage` flag differs at most 3% of the cells either field marks [estimate: a chord and a bent shoot under 0.5 m seat in the same or the next cell]; cells whose `wood` flag differs reported.
- **The site's call in Wasm** (`scripts-probe/site-call.mjs` on `fn-351-sitecall-probe`), every preset, against today's and against 0.1.4's (`RELEASE-CHECKS.md`): reported. The host's projection for the oak, written before any run: the growth's part falls to about 0.3 of today's, the conversion, clothing and plan to the axes' share, the field to its records, so about 450 to 800 ms against today's 1,444 to 2,615 ms and 0.1.4's 147 to 202 ms [estimate]. **Scope one is therefore not expected to meet the website's bar on the oak.** What is left after it is the short axes that bear (the oak's twig, 22% of nodes laid) and the axes themselves (4%); scope two is aimed at the first.

### What scope one cannot give, said before it is built

By the probe's own arithmetic scope one projects to 0.19 to 0.28 of today's instructions on five trees and 0.65 on the ordinary tree [measured inputs, projection: R4]. The website needs 0.059 to 0.112 on the oak and 0.020 to 0.023 on the spruce, seed against the same seed [arithmetic: `RELEASE-CHECKS.md`, checked by the review]. Scope one is the foundation the rest stands on and a gain of three to five times by itself; it is not the bar.

## 8. Corrections after review, 18 Nov 2026 23:58

Astra (`gpt-6-astra`, medium, read-only) reviewed sections 1 to 7 against the code; its text is `FLAT-SHOOT-REVIEW.md`. The host's rulings on its twelve findings follow. **Where this section and an earlier one differ, this section holds.**

1. **The class is `count::carriable`, not the probe's `barren()`.** `carriable` also refuses a relay and a successor. The projections of section 7 subtract every small shoot that bore nothing, of any kind; on five trees the carriable kind holds 99.65 to 99.96% of those apex-years, on the ordinary tree 64%. The build counts the member-years and the nodes its members did not lay, and the expected 0.30 is read against that count. `reach_bound` takes a horizon: it is the kind's own lifetime from `lasting`, never the age asked for.
2. **The record holds whatever `assign` and the build from its key read,** beyond section 3's list: the birth vigour apart from `base_scale`; each unit's `share`, `size` and `shade` as `presence::Unit` holds them; its slot and whorl; and, for a bud turned under shade, its pre-turn key and birth presence.
3. **Retirement is the presence-weighted `Living`, not an end cycle and a delay.** A member gives its bearer the living its record's units give by the same sum an axis's give (`presence.rs`, `shed.rs` `fades`), every time the bearer's living is read: the retirement, the settle, an ancestor's retirement. It becomes a `Stand` when `faded` gives none. Section 3's "Open, retire" row is replaced by this.
4. **The tree's height reads a member's chord tip,** as the base branch does (`grow.rs`, the member's contribution to the height), and the yearly heights are kept for the wood's replay. The balance's height stays at the base.
5. **A member's lit presence always enters its bearer's totals and the split at its node.** Only its own size is skipped where `shade_size` is 0.
6. **One seed, one tree, at any cores:** bearers in the working set's order; at a node the axis children first, then the members in list order; the whole-kind normaliser's blocks fixed as today, members counted into them in that same order; the list's order kept through removal and compaction; members built on a copy.
7. **The settle without members built still carries their loads.** Each member gives its bearer's node its wood and foliage mass and first moment through sag's existing external load (`sag.rs`), so the scaffold sags as it does with the members built. A member's base and heading are kept on its bearer's node and frame, so the settled bearer places it.
8. **The lean unit may be made cheaper where the result is the same:** the `(PA, zone, cycle)` cache indexed by table, and no sleeping vector copied or scanned for a carriable kind.
9. **Section 5 is withdrawn as written.** The plan does not count a clustered short as a run of stations: it leaves clustered shoots out of bearing runs and adds their leaves as point descriptors at their tips; other runs count kept leaflets by a keyed retention that reads the segment's history (`foliage/plan.rs`). Stage B is redesigned after the host has read the plan in full, and it also owes: the member's blooms, one frame built over the records' bounds as well, and the plan's own rule for a lateral's limb system.
10. Section 7's projection of 450 to 800 ms for the oak's site call is the host's estimate with no measured breakdown behind it, and stays labelled so.

## 9. Stage B redesigned: the conversion draws a member straight, a node a unit, 19 Nov 2026

Host read `foliage/plan.rs` from line 80 to its end on 18 Nov at 23:59 (not `cluster.rs`, `clumping.rs`, `organs.rs`, nor the conversion `pipeline/space.rs` past its head). What it shows [code]:

- The plan is a model of its own over the drawn tree. A bearing run's stations follow its grown wood in whole micrometres; each station keeps its leaf by a keyed retention that reads its segment's `leafing` and the run's first node's key; a run keeps leaves at all by a keyed cauline draw; a clustered short shoot is left out of the runs and bears a point descriptor at its tip (`cluster::of`, `cluster::leaves`).
- The field reads the drawn tree's nodes and the plan's descriptors and nothing else (`pipeline/field.rs`).

So a second input to the field, as section 5 had it, would have to copy each of those rules for a record. **The design instead gives the conversion one new thing to draw and leaves the plan, the clothing and the field as they are:**

- For a request that asks only for the field, the settle builds no member (section 8, item 7).
- The conversion writes each held member into the drawn tree as a straight shoot with **one node a growth unit**: its first node on its bearer's settled node, each next node along its kept heading (turned by the bearer's settled frame) by that unit's laid length; each node's grown wood is its unit's, its radius the record's base section tapered to its tip, its key, kind, cluster mark, `leafing` and bloom row what the built shoot's nodes of that unit would carry.
- The plan then counts its stations, its retention, its cauline draw or its cluster on those nodes by its own rules, and the field reads them as it reads any twig.

**What this costs and loses.** The drawn tree gains a node a unit of each held member, not a node a phytomer: on the oak at 40 about a fifth to a quarter of the 225,298 phytomers its held shorts have today [estimate: 4 to 5 nodes a unit, `COUNTED-MEMBERS.md` section 1]. A member is straight where the built shoot wanders and sags, under half a metre long; in a 36-cell field that is the same cell or the next. Its stations are counted on unit lengths rounded to whole micrometres a unit, not a phytomer, so a count can differ by one where the rounding crosses a station.

**It is one pipeline** (`docs/principles.md`): no stage is copied, the field has no second input, and a member that cannot be drawn fails in the conversion by name.

**Bars for stage B** replace section 7's: on the oak at 40, seed 1001, the field from members drawn straight against the field of the same grower's tree with every member built, both read on one frame taken over both: leaves summed over the grid within 1%; cells whose `foliage` flag differs at most 3% of the cells either marks [estimate]; `wood` flags that differ reported. Then the site's call in Wasm on every preset, reported against today's and 0.1.4's.

**Open, for the build to answer by reading, not by choosing:** whether `leafing`, the cluster mark and the bloom row are the same on every phytomer of one unit (if not, the builder reports which differ and stops that part).

## 10. Scope two: a short axis that bears members is itself a record, 19 Nov 2026 01:15

Host's design after stage A and B's results (`FLAT-SHOOT-RESULT.md`) and the cluster probe (`CLUSTER-LIGHT.md`). Throwaway branch only.

### Why

With scope one the oak at 40 takes 0.423 s. Its members' own year is 0.052 s for 233,905 member-years, 0.22 µs each. The remaining 0.37 s is carried by the axes left: about 56,000 apex-years, of which the twig (kind 13) grows 39,658 units and lives 42,333 years [measured: `COUNTED-MEMBERS.md` section 1]. An axis's year costs about 6.6 µs, thirty times a member's [arithmetic]. The twig bears only shorts (its zones' laterals are kind 14 alone [code: `oregon-white-oak.values`, ages/13/zones]).

### The class

A kind is a **bearing member kind** when, by the tables alone: its reach bound over its own lifetime is at most `light::CELL`; `lasting` bounds it; and every lateral kind its zones can make, after any turn under shade, is a scope-one member kind. Nothing deeper is nested: a bearing member's children are scope-one members only.

A bearing member is **promoted** in the year it draws something a record does not carry: a relay, a continuation, a move to a kind that is not a bearing member kind, a sleeping bud. It is then built from its key into an ordinary axis as the built settle builds it, its children become members on that axis's list at their nodes, and it goes on as an axis. On the oak 1.3% of the twig's recorded years draw such a thing [measured: `CLUSTER-LIGHT.md` R1]. A promotion is the same tree by another carrier, so the tree changes by degree where a table opens a kind.

### The record

What a scope-one member holds, and:

- for each unit, each laid node's length along the shoot, as the lean sizing gives it (a running sum is enough: the distance from the base to each node's tip);
- its children: a list of scope-one members in the order made, each with the node it stands on.

**A child's point** is its bearer's base plus its bearer's heading times the distance along to its node: a point on the chord. Each child reads its light and height and deposits its leaf there (section 4's rule at the child's own point; the cluster probe showed one shared point fails on the oak, 5.1 to 5.3% of decisions changed, while a shoot's own base holds at 0.39%). The bearing member itself reads its light and height at its chord tip, since its apex is what its survival decides, and deposits each unit's leaf at that unit's middle on the chord.

### Its year

As section 3's table and section 8's rulings, with these differences:

| Pass | A bearing member |
|---|---|
| Units | The full unit, not the lean one: the place, bud and order draws are what make its children. A bud of a member kind pushes a child record. No phytomer is pushed and no pencil kept. |
| Balance | It is an open lateral with children: its totals are its own terms and its children's surpluses, in list order; its own shed draw as today; each child inherits its shed or decides by its own draw with the bearing member's kept share, as a member does on an axis. |
| Allot | Its lit presence and its children's enter its bearer's totals and split as one subtree. Inside it, its children split its vigour at their nodes by the same arithmetic (`share_flat`). |
| Wood | Its children hand their leaf to it; it hands its own leaf and theirs to its bearer's node. Its base `[T, S]` takes `ring` under all of it. |
| Height | Its chord tip and its children's chord tips. |
| Retire | Its living is its own units' presence-weighted living and its children's, as a subtree's is. It becomes a `Stand` when `faded` gives none for that subtree. |
| Settle, built | It is regrown from its key into an axis, then each child is built on it as a member is built on an axis. |
| Settle, straight (field only) | It is drawn straight, a node a unit and the tip phytomer its own node (ruling of 01:12 on stage B); each child is drawn straight from its point on that line, turned by its own kept heading in its bearer's frame. Its load and its children's reach its bearer's node through `sag::Borne`. |

### Determinism

As section 8, item 6, one level down: at a bearer's node the axis children first, then members in list order; inside a bearing member its children in list order; a promotion is decided by keyed draws alone, so a pause and any number of cores promote the same members in the same year.

### Bars, written before the build

Oak at 40, seed 1001, one thread, same binary, growth and settle with no member built, against the switch off:

- **Seconds, medians of five pairs. Expected about 0.19 s** against 0.849 s off and 0.423 s with scope one: the twig's 42,333 years leave the axes at 6.6 µs (0.28 s) and return as full units with their sums at about 1.0 µs (0.04 s) [estimate: the full replay's 10,701 instructions a year on short axes that bore, `CLUSTER-LIGHT.md`, doubled for the record's sums as stage A's member was against its replay]. **Pass at 0.24 s or under. Kill over 0.33 s:** scope two would then have removed under a third of what scope one left, and the builder stops, profiles the on run and reports.
- **Instructions on/off:** reported, expected about 0.25.
- **The tree,** seeds 1001 to 1012, every member built, the eight measures of stage B's table (the settled leaf and living included): each median within 5%, kill over 10%.
- **One seed one tree,** a pause begun at 20 and extended to 40, one core against a checked four: one tree. Switch off: digest `8411091564324910132`, `catalogue_identity`.
- **Reported without a bar:** promotions a year and their share of bearing members' years; the beech, the spruce and the birch at 40, seeds 1001 to 1003 (which of their kinds the class admits, the ratio, the medians); the site's call in Wasm on every preset as stage B measured it; the field of the oak drawn straight against built, with the twig-mark ruling in.

### What scope two cannot give, said before it is built

If it meets its expectation the oak's native growth and settle is about 0.19 s and the site's call about 300 ms [estimate: stage B's 598 ms less the growth's share], against 0.1.4's 147 to 202 ms. The spruce's shoot-bearing kinds reach past a cell by their tables, so the class as written admits little there and the spruce stays near 2.9 s against 134 ms. Scope two is the measured answer to how far records go on the oak; it is not expected to reach the website's bar on any tree but perhaps the birch.

## 11. Scope two is not built as section 10 has it, 19 Nov 2026 01:25

Astra reviewed section 10 (`FLAT-SHOOT-SCOPE2-REVIEW.md`, thirteen findings). The host's rulings:

- **The expectation of 0.19 s is withdrawn.** It gave the twig all of the 0.37 s scope one left, and nothing measured splits that between the twig and the structural axes; the settle alone is 0.107 s of it. The kill bar's "a third" was also wrong arithmetic (0.33 s is 22% off 0.423 s). By items alone the twig holds 75% of the nodes the remaining axes lay and 65% of the phytomers they hold [arithmetic: `COUNTED-MEMBERS.md` section 1], and a structural axis costs several times a short-lived one a cycle [measured: fn-245, quoted in `COUNTING-PROPOSAL.md`]. **A measurement of the remaining cost by kind comes before any build.**
- **Section 10's table is incomplete in eight places the review names,** each a coupling the record would get wrong: a promoted axis needs its rough layer, counters and chain root, not what the settle's build restores; a twig's wood cannot be replayed without each child's past leaf at its node; regrowing a twig with the full unit would bear its children again under a light of 1; an ended twig with living children must still walk the balance; the inner split needs the twig's own apex and apical control and the tree-wide normaliser; retirement needs the child-to-parent carry of `shed::fades`, not a sum; a failed unit's partial growth and relay; the ground and the height through a promotion.
- **If it is built, the first build has no promotion:** only bearing kinds that by their tables have no successor, relay or sleeping bud, which the review reads the oak's kind 13 to be (to be confirmed from the loaded tables).

Section 10 stays as the record of the idea. It is not a design a builder may build from.
