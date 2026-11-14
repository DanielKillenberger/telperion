# Which kinds may be thinned, and the first slice's three questions: a reading of the code, 14 Nov 2026

By the host's fork (Fable). Nothing was run and no code was changed. Read at `fn-351-thinning-slice-1` (`e0171995f`, worktree `.worktrees/member`); paths below are under `crates/telperion-space/src/` unless they start with `presets/` (`crates/telperion-core/presets/`). It answers FAR-LEVEL-DESIGN.md's "whether any kind above a twig may be thinned" and THINNING-SLICE-1.md's three stopped questions. Marks: [code] read in the file named, [rows] read in the preset, [arithmetic] worked here, [interpretation] the fork's reading, [unknown] not settled by the code.

## In short

- **A branch cannot become a bough, on any shipped real species.** Kinds only move forward along the chain: by continuation, by lateral table, by a sleeping bud's ageing. So thinning a kind never removes a limb or a bough that would have been.
- **No row bounds what stands under a branch.** On the oak, beech and birch the branch bears its own kind; on the oak it also relays; on the spruce it wakes sleeping buds. The code's own table (`shed::lasting`) gives these kinds no bound.
- **The twig is left out only because `carriable` asks that a kind bear nothing.** The rule that includes it exists in code under another name: the counting probe's membership, `shed::lasting` with `reach_bound` at most a light cell.
- **Thinning a kind that bears a thinned kind needs one decision first:** the weight into the light does not compound down a thinned subtree today, while the weights into girth and surplus do.
- **The subset effect is not a sibling-order draw.** A bearer's unit is another unit when its survival, read at a light the weights changed, falls the other side of its draw. A replayed top removes it for the axes in the record and leaves it on every bearer below them.

## 1. The kinds, what each bears, and what bounds them

The chain is one order for every species, lower index first: 2 trunk, 3 low fork, 4 leader, 5 top fork, 6 limb, 7 bough, 8 sprig, 9 branch, 10 branchlet, 11 spur, 12 shoot, 13 twig, 14 short [code: `chain.rs:12-28`].

**Forward only, four ways** [code]:
- A lateral table refuses a kind younger than its bearer: `species/validate.rs:298-303` ("a lateral bud is never younger than its parent").
- An age that ends moves on to the next lived age up the index: `species.rs:490-496` (`successor`, through `lived(pa + 1)`, `species.rs:472-485`).
- A relay is of its axis's own kind: `grow/stop.rs:197`, `212` (`sprout(key, pa, ...)` with the stopped axis's `pa`).
- A sleeping bud ages along `successor` while it sleeps: `dormant.rs:170-181`.
- **One gap:** the shade turn's table is refused only on its own index (`species/validate.rs:278-284`), so a preset could turn a bud into a younger kind. No shipped preset does: the only turning rows are the beech's 9 and 12 into 14 [rows: `presets/european-beech.values`, `shadeShort/14 = 0.38`].

**The bound the code already computes.** `shed::lasting` (`shed.rs:27-61`) gives a kind the cycles by which every apex under a fresh bud of it has stopped, or none: none where it bears its own age, where a sleeping bud wakes, where an ended age relays, or where a failed unit relays with viability under 1. `Kept::reach_bound` (`closed_form/kept/bound.rs:27-35`) gives the longest path under it at base scale 1.

| Species | Kind | Bears (lateral rows) | Moves on to | Relays, sleeping buds | `lasting` | Reach bound |
|---|---|---|---|---|---|---|
| Oak | 6 limb | 6, 7, 9, 14 | none | relays all three ways; sleeping 9 | none | unbounded |
| | 7 bough | 9, 14 | none | relays all three ways | none | unbounded |
| | 8 sprig | 9, 13, 14 | 9 | none | none (bears 9) | unbounded |
| | 9 branch | 9 (0.02, top whorl of 3), 13, 14 | 12 | relays all three ways | none | unbounded |
| | 12 shoot | 14 | none | none | 7 | 0.390 m |
| | 13 twig | 14 | none | none | 8 | 0.390 m |
| | 14 short | nothing | none | none | 3 | 0.090 m |
| Beech | 9 branch | 9 (0.08), 12, 14 | 12 | none | none (bears 9) | unbounded |
| | 12 shoot | 14 | none | none | 17 | 0.860 m |
| | 14 short | nothing | none | none | 12 | 0.360 m |
| Spruce | 9 branch | 10 | none | sleeping 10, rate 0.3 | none (wakes) | unbounded |
| | 10 branchlet | 12 | 11 | none | 52 | 0.728 m |
| | 11 spur | 12 | none | none | 42 | 0.308 m |
| | 12 shoot | nothing | none | none | 2 | 0.080 m |
| Birch | 9 branch | 9 (0.005), 14 | none | none | none (bears 9) | unbounded |
| | 14 short | nothing | none | none | 6 [arithmetic] | 0.054 m [arithmetic: 6 units of at most 3 nodes of 0.003 m] |

Rows: `presets/oregon-white-oak.values` 327-624, `european-beech.values`, `norway-spruce.values`, `silver-birch.values`, `/space/ages/*`; the oak's agree with `oak.rs`. `lasting` and the bounds of the oak, beech and spruce are COUNTING-PROBE.md's measured table; the birch was not in it.

**How unbounded the branch is** [arithmetic on the rows, deaths and readiness left out; interpretation]. The oak's branch grows 12 units, then 4 as a shoot, about 1.5 m at scale 1 on its own line. In its 12 years it bears 12 × 3 × 0.02 = 0.72 branches of its own kind on average, so a branch's line of branches is 1 / (1 − 0.72) = 3.6 branches on average, with no ceiling: a mean below one, not a bound. The beech's is 10 × 0.08 = 0.8, a mean of 5. The birch's is 12 × about 4 nodes × 0.005 = 0.24, a mean of 1.3. The spruce's branch lives 300 years and wakes buds for all of them.

**Limbs and boughs are made only by kinds that are never candidates.** On the oak a limb comes from the fork, the leader or a limb, a bough from the leader or a limb [rows]. No kind from 8 up bears or becomes either.

## 2. Why `carriable` gives the short alone, and the rule that gives the twig

`carriable` (`grow/count.rs:51-61`) passes a kind that bears nothing, has no successor, relays nothing and puts no bud to sleep. It was written for the in-place count, which holds no phytomers and so can stand nothing on itself. The oak's twig bears shorts (`ages/13/zones/1/lateral/14 = 0.7`, `zones/2/lateral/14 = 0.3`), so it fails on `bears` alone. So do the oak's and beech's shoot and the spruce's branchlet and spur.

The counting probe counted the twig (42,333 of 276,230 member-years) under a different rule, which still exists: `probe::members` (`probe.rs:45-66`), a kind whose `shed::lasting` is some and whose `reach_bound` is at most `light::CELL`, 0.5 m. It is compiled only under the `counting-probe` feature. It passes the oak's 12, 13 and 14, the beech's 14, the spruce's 11 and 12 [measured: COUNTING-PROBE.md].

**The cell bound is the count's, not the sample's** [interpretation]. The count read light at a chord, so its shoot had to stay inside a cell. A thinned lateral is grown whole and reads light at its own tips. What the sample costs is clumping (one subtree's leaf deposited k times where k subtrees would stand apart) and sampling error, both of which grow with the subtree. `lasting` alone, without the cell, would add the beech's shoot (0.86 m) and the spruce's branchlet with its spur (0.73 m). The spruce's branchlet is the kind FAR-LEVEL-DESIGN.md says the spruce cannot fit without.

**Before any kind that bears a thinned kind is thinned: the weight must be decided down a thinned subtree** [code]. The weight is by the axis's own kind (`grow/thin.rs:46-56`).
- **Girth compounds:** an axis hands its bearer its whole summed leaf times its weight (`girth.rs:143-150`), so a short on a thinned twig reaches the bough at k × k.
- **Surplus compounds:** a child's light already holds its children's weighted surplus (`grow/cycle/working.rs:209-229`).
- **The light does not:** each axis's leaf is deposited at its own weight (`grow/deposit.rs:26-46`), so the same short enters the light at k.
- Two consistent forms: a bud under a thinned ancestor is never thinned and inherits its ancestor's weight; or every weight is the product along the ancestry. The first lays a whole twig for k twigs; the second is the smaller tree. Which is the host's.

## 3. Woken laterals of a thinned kind

One path makes a woken lateral: `Grower::wake` to `Shoot::woke` (`grow/wake.rs:18-58`, `65-123`), which sets `woken: true` at `wake.rs:73-79`. A bud sleeps as the kind its zone's `dormant` row names and wakes as the kind it has aged to (`dormant.rs:170-181`).

| Species | Sleeps as | Can wake as | Any of them `carriable` |
|---|---|---|---|
| Oak | 9, on the limb's three zones | 9, or 12 after 12 years asleep | no |
| Spruce | 10, on the sprig and the branch | 10, or 11 after 10 years | no |
| Birch | 9, on the bough | 9 | no |
| Beech | none | none | no |

**So in the first slice no woken lateral of a thinned kind can exist on these four** [rows, code]. Telperion's and Laurelin's rows were not read [unknown]. Under the membership rule the oak's 12 and the spruce's 11 are member kinds a bud can wake as. `thin.rs:60-63` leaves a woken lateral unthinned at weight 1: all of them are grown and each stands for itself, so the leaf total is exact and only the saving is lost [interpretation]. Sleeping buds are drawn at the bearer's nodes (`grow/unit.rs:141-145`), and no bearer of one is a candidate kind.

## 4. The subset finding traced

A bearer's node count in a unit is keyed and reads no weight: `node_presences` on the zone's draw (`grow/unit.rs:38-39`), each bud's key by node and slot (`unit.rs:80`). **No draw in `grow_unit` or `advance` reads a sibling's order or count** [code, those two files only; `grow/draw.rs` and `grow/step/replay.rs` not read]. The count changes only when the unit itself is another unit. Three weighted quantities reach that:

1. **Light into survival.** `advance` reads the apex's light (`grow/advance.rs:70`) and shades its viability by it (`advance.rs:71-82`) before the keyed survival draw (`advance.rs:100-104`). The light comes from the lattice the weighted deposits fill (`grow/deposit.rs:33-46`). One short's leaf times k at one place is not k shorts' leaf at k places, so a bearer's light differs by a little and a draw near its threshold falls the other way.
   - Where it then fails and its kind relays (the oak's limb, bough and branch), the relay's first unit is keyed apart (`advance.rs:29-34`, `unit.child(FAILED)`): other node counts and other bud keys. **This is a bud the denser tree never made**, the form the test found.
   - Where it fails and relays, the failed unit lays the share it lived (`advance.rs:140`, `lived_at`), a continuous function of the shaded viability: more or fewer of the same nodes.
   - Where its kind does not relay (sprig, twig, shoot, short), the axis ends a year earlier or later.
2. **Surplus into shedding.** The weighted surplus (`working.rs:223-227`) feeds the balance a lateral is shed on (`balance_hazard`, `species.rs:240-247`). A bearer shed in one tree and kept in the other bears other laterals.
3. **Leaf into girth, girth into sag, sag into where a tip stands, and so its light** [interpretation; the sag path was not read].

Which of the three made the 28 is [unknown]: the test records that the bearer's count differed, not why.

**Does a replayed top remove it?** For an axis whose decisions are replayed from the coarse run's record, yes: its survival, its failed share and its relay are the record's. For every bearer not in the record it stays: the oak's shorts stand on kinds 4, 6, 7, 8, 9, 12 and 13, and a top of trunk, limbs and boughs covers three of those seven. **So it moves down, to branches, sprigs, twigs and shoots** [interpretation]. Only replaying every axis the coarse level grew makes the fine tree hold all of them by construction, and then those axes answer the coarse run's light, the "fine form conditioned on its coarse run" FAR-LEVEL-DESIGN.md already lists as unruled.

**Is it fatal to "same individual across levels"?** Not on the first slice's evidence: 27 of 7,008 shorts (0.4 %) at k = 2 and 1 of 1,741 at k = 8 at age 20, with every median within 1.5 % and leaf rank at 0.993 at 40 and 80 [measured: THINNING-SLICE-1.md]. A short is at most 0.09 m. It is fatal only to the stronger claim, "the same shoots where grown", which FAR-LEVEL-DESIGN.md should now state per bearer. For a thinned branch the same effect is an object of 1.5 m appearing or not between levels; its rate is [unknown] until the second slice counts it, at 40 and 80, and that count belongs in its bars.

## 5. What could be thinned under one rule over the rows

| Rule, no per-species setting | Oak | Beech | Spruce | Birch | In code |
|---|---|---|---|---|---|
| A. Bears nothing, moves on to nothing (`carriable`) | 14 | 14 | 12 | 14 | `grow/count.rs:51` |
| B. Closed by table and within a light cell | 13, 14 (12 is never a lateral) | 14 | 12 (11 is never a lateral) | 14 | `probe.rs:45`, probe feature only |
| C. Closed by table, any length | 13, 14 | 12, 14 | 10 with its spur, 12 | 14 | `shed.rs:27`, shipped |
| D. Every kind past the bough on the chain (8 and up), bounded or not | adds 8, 9 | adds 8, 9 | adds 8, 9 | adds 8, 9 | not written |

**Unit-years left** [arithmetic on COUNTING-PROBE.md's per-kind counters; estimates]:
- **Oak at 40, rule A at k = 8:** the short is about 80 % of apex-units (95.1 % member kinds × 84.7 % of member-years), so about 30 % is left. Measured: grow time 0.26 to 0.34 of k = 1.
- **Oak at 40, rule B or C:** member kinds are 95.1 % of apex-units, so 17 % is left at k = 8 and 8 % at k = 32, if a thinned twig's shorts are settled by section 2's decision.
- **Beech at 40, rule A at k = 8:** 83.7 % member kinds, 27 % left. Measured: 0.26. The shoot's share under rule C is [unknown]: the probe did not split it out.
- **Spruce at 40, rule A:** the shoot is about 82.5 % of apex-units but member kinds are only 61.7 % of `grow_unit` time, so about 46 % of that time is left at k = 8. Under rule C the branchlet's share is [unknown].
- **Birch:** no census [unknown].
- **Rule D** is what FAR-LEVEL-DESIGN.md's 0.25 s for the oak at 80 rests on. No census splits the branch's subtree from the bough's, so its share is [unknown].

**What must be asked of the owner.** His ruling of 14 Nov covers "twigs carried as counts until the camera is near". Rule A is inside it. Rules B and C thin shoots up to 0.39 m (oak), 0.86 m (beech) and 0.73 m (spruce) that a row bounds; rule D thins the branch, which nothing bounds. The question, in his terms:

> For a tree far from the camera, may the engine grow only one in k of (a) every shoot whose whole subtree the species' rows bound, up to about 0.9 m, and (b) the small branches themselves, about 1.5 m each on the oak and without a bound on what they bear, each grown one standing for k? Trunk, limbs and boughs are always grown one by one, and a branch can never become one of them.

(a) needs section 2's weight decision and a slice like the first. (b) is where the gain for old and distant trees is, and is the part most likely to fail its bars.

## Not read

`grow/draw.rs`, `grow/step/replay.rs`, the settle, the sag path, `allocation.rs`, Telperion's and Laurelin's rows, the birch's census. Section 1's branch arithmetic ignores death, shade and readiness. Nothing here was run.
