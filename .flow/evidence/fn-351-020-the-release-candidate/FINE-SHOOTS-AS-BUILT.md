# Fine shoots as built: what today's grower does with them, 16 Nov 2026

By a Fable agent, dispatched by the host before the "group draw" design. A read-only code survey. Nothing was built, run or measured, and no file but this one was written. Code was read in worktree `.worktrees/fn-319` at `06ec5c021` (branch `goal/fn-321-020-one-grown-tree-at-any-scale-in`). Paths are under `crates/telperion-space/src/` unless a crate is named.

**Tags.** [code] read in the file and lines named. [rows] read in a preset under `crates/telperion-core/presets/`. [record] a file under `.flow/evidence/`. [arithmetic] computed here from tagged inputs. [reading] the author's inference from code, not run. "Not established" means the code or records read do not settle it.

**Records read first.** `COUNTING-PROPOSAL.md` and `FOREST-ROUTE.md` in this folder. `fn-339-*/RESULT.md`, `R1-LAW.md`, `R1-ANSWERS.md`. `fn-340-*/RESULT.md`, `R1-R2-NOTE.md`, `R1C-LEDGER.md`. `COUNTED-MEMBERS.md` and `COUNTING-PROBE.md` are not in this worktree. They were read at `.worktrees/member/.flow/evidence/fn-351-020-the-release-candidate/`.

**What this is for.** The host is designing a group draw: the fine shoots on one stretch of a bearing branch in one light cell carried as one sampled count a year. Section 10 lists what in today's code makes that grouping unsound.

## 1. Identity

**The code has no class "fine shoot".** A shoot is an `Axis` with a physiological age `pa`, an index on the shared chain of 15 ages [code: `structure.rs:117-164`, `chain.rs:12-30`]. No flag, length class or branch order marks a fine one. The grower branches on no kind.

**The class exists only as a derived rule, in records and probe branches.** The counting probe's membership is `shed::lasting(...)[pa]` is `Some` and `Kept::reach_bound(pa, ...) <= light::CELL`, on laterals only [record: `COUNTING-PROBE.md`, "The membership rule as applied"]. In this branch `Kept::reach_bound` is test-only and `lasting` is switched off in the one cycle:

```rust
// grow/cycle/paused.rs:103-104
// Every lateral is grown: while it lives its leaves shade.
g.rules.lasting = vec![None; pas].into();
```

`lasting` itself gives a kind a bound only where it has a lifespan, wakes no sleeping bud, relays neither an ended age nor a failed unit, and bears only bounded kinds [code: `shed.rs:27-61`].

**Which kinds pass, by the shipped rows** [record: `COUNTING-PROBE.md`, `THINNING-KINDS.md` section 1; rows checked here in `oregon-white-oak.values:535-654`, `european-beech.values:617-676`, `norway-spruce.values:433-492`, `silver-birch.values:756-784`]:

| Species | Kind | Lifespan, units | Bears | `lasting`, cycles | Reach bound, m | Under a 0.5 m cell |
|---|---|---|---|---|---|---|
| Oak | 12 shoot | 4 | 14 | 7 | 0.390 | yes, but no axis of it is a lateral |
| Oak | 13 twig | 5 | 14 | 8 | 0.390 | yes |
| Oak | 14 short | 3 | nothing | 3 | 0.090 | yes |
| Beech, Telperion | 12 shoot | 5 | 14 | 17 | 0.860 | **no** |
| Beech, Telperion | 14 short | 12 | nothing | 12 | 0.360 | yes |
| Spruce | 10 branchlet | 10 | 12, moves on to 11 | 52 | 0.728 | **no** |
| Spruce | 11 spur | 40 | 12 | 42 | 0.308 | yes, but every spur is a continuation |
| Spruce | 12 shoot | 2 | nothing | 2 | 0.080 | yes |

The owner's 14 Nov wording, "small leafy shoots up to about 0.9 m", takes in the beech's shoot (0.86 m) and the spruce's branchlet (0.73 m), both longer than a light cell [record: `RULINGS.md:17`].

**Fixed at birth, with one qualification.** A kind only moves forward along the chain:

- An apex that has spent its lifespan moves to the next lived age by its `continuation`, as a new axis [code: `grow/stop.rs:43-72`, `species.rs:490-496`]. Every fine kind above states `continuation = 0.0` except the spruce's branchlet, which moves on to the spur.
- A relay is of its axis's own kind [code: `grow/stop.rs:197`, `212`]. None of the kinds above sets a relay row.
- The kind is decided at the bud. A bud whose row turns under shade is drawn once, at its bearer's light, before it is sprouted [code: `grow/unit.rs:81-87`, `lineage/turn.rs:26-35`]. Only the beech's 9 and 12 turn, into 14 (`shadeShort/14 = 0.38`) [rows].
- So a shoot of a kind closed by table never becomes a bearer of anything outside its own bounded set. A twig or a beech shoot is itself a bearer of shorts from its first unit. Whether a preset outside the shipped ones could turn a bud into a younger kind: `THINNING-KINDS.md` reads the validation as allowing it; not checked here.

**State of "counted members".** Not in this branch.

- No `grow/count.rs`, no switch and no hook exist under `crates/telperion-space/src/grow/` here [code: directory listing]. Commit `c66117efc` is not an ancestor of this worktree's HEAD [checked with `git merge-base --is-ancestor`].
- It was built on branch `fn-351-counted-members` behind a request switch, `Paused::counted(&kinds)`, off by default [record: `COUNTED-MEMBERS.md` section 3]. The code sits in `.worktrees/member` (`grow/count.rs`, `count_tests.rs`), beside later probes (`thin.rs`, `lookup.rs`).
- What was built is an in-place member: the short keeps its `Axis`, `Draws`, `Pencil` and working-set entry and lets its phytomers go each year. The proposal's flat record was not built. Scope B (twigs) was not built.
- Result on the oak at 40: the tree held (medians moved 0.004 to 0.032 %), the time bar was missed (0.707 s to 0.627 s in the six passes, 1.13 times) [record: `COUNTED-MEMBERS.md` section 4].

## 2. State

### What one fine shoot holds

It holds what every axis holds. Sizes marked [arithmetic] are summed from field widths on a 64-bit target and are not asserted by any test.

| Store | Per | Bytes | Source |
|---|---|---|---|
| `Axis<Growing>`: lineage, pa, birth, origin, vigour, blend, apex_end, base, heading, side, two `Vec`s, alive, rank, sleep, phase, joined | shoot | 232 | [code: `structure.rs:117-164`; asserted for `Axis` in `grow/tests.rs:279-285`] |
| `Draws`: birth presences, flags, `aged`, `sleep`, three `Vec`s | shoot | 144 | [code: `presence.rs:33-83`; asserted in `grow/tests.rs:286-289`] |
| `Pencil`: the layout's `Layer` (running direction, across, tip, run, curve, turning), `base_scale`, `running`, `rank`, `units`, `laid`, `light`, `size`, `memory`, `kept`, `root`, `path` | shoot | about 208 [arithmetic] | [code: `grow/sketch.rs:46-70`, `geometry/lay.rs:37-55`] |
| Grower columns: `horizon`, `units`, `successor`, `roots` | shoot | 48 [arithmetic] | [code: `grow.rs:249-264`] |
| Working set: link, pa, `by_node` list, open, at, light, cost, living, sub, incoming, bud, fate | shoot | about 80 [arithmetic] | [code: `grow/cycle/working.rs:25-62`] |
| `Apex { axis, spent }` in `live`, while its apex lives | shoot | 16 | [code: `grow.rs:55-59`] |
| `Growing` phytomer: cycle, key, tip, heading, side, scale, grown, size, rank, section, sapwood | phytomer | 72 | [code: `structure/growing.rs:31-44`; record: `PHASE5-SURVEY-2026-11-13.md:117`, "a growing phytomer is 72 bytes"] |
| `Draws.nodes`, one `f64` | phytomer | 8 | [code: `presence.rs:41`] |
| `Pencil.path`, one `f32` | phytomer | 4 | [code: `grow/sketch.rs:69`] |
| `Draws.units`: survive, persist, share, size | growth unit | 32 | [code: `presence.rs:87-97`] |
| `Draws.shade`, one `f64` | growth unit | 8 | [code: `presence.rs:48`] |

An oak short at its third year, with 12 phytomers on average, comes to roughly 730 bytes of records and 1,010 bytes of phytomer state [arithmetic].

Year to year the shoot's own evolving state is small: `Apex.spent`, `Pencil.running` (the product of its units' presences), `Pencil.memory` (the balance's running average), `Pencil.light`, `Pencil.size`, `Pencil.kept`, the layout's `Layer`, and each phytomer's `[section, sapwood]`.

### What the bearer holds about it

- **While it lives: nothing of its own.** The link runs child to parent, in `Origin::Lateral { parent, node, slot, whorl, woken }` [code: `structure.rs:69-75`]. The working set keeps each bearer's children in a list ordered by node then index [code: `working.rs:28-30`, `117-138`].
- **Each year the bearer receives sums** (section 5): the shoot's leaf at its node, its balance surplus, its lit presence, whether it lives.
- **After it is shed: a `Stand` of 24 bytes** on the retirement's list, by bearer: bearer, node, birth, vigour and living (`lived`, `alive`) [code: `shed.rs:88-95`, `grow/cycle/compact.rs:1-15`]. The bearer's fade reads it at every later settle.
- **The bearer's wood keeps what the shoot's leaf laid.** "Wood is never lost" [code: `girth.rs:19-20`].

## 3. Yearly decisions

The year's order, for the one cycle every product tree grows through [code: `grow.rs:336-349`, `371-412`; `grow/cycle/paused.rs:204-213`]:

```rust
// grow.rs:337-348
self.open(cycle);
self.retire(cycle);
self.balance_one(cycle);
self.allot_one();
let live = std::mem::take(&mut self.live);
self.grow_live(live, cycle, report)?;
self.wake(cycle)?;
```

then the rough layout with the leaf deposit, the light read, and the wood [code: `grow.rs:393-409`].

**Every random number is a keyed hash, never a stream.** A draw is `Key::draw()`, 53 bits of a mix of the key [code: `lineage.rs:51-53`]. A unit's key is `Key(axis.lineage).child(cycle)` [code: `grow/advance.rs:24`]. A lateral's lineage is its place's key on its bearer's unit, `zone_key.child(drawn).child(slot)`, carried `onto` its age [code: `grow/unit.rs:78`, `95`, `124`; `grow/shoot.rs:361-366`]. So a draw is `hash(seed path to the bud, cycle, what it decides)`. Traversal order, core count and sibling count move no draw [code: `lineage.rs:1-5`].

Below, "own" is the shoot's state, "bearer" the axis it stands on, "cell" the light lattice.

| # | Decision | Rule | Inputs | Draw |
|---|---|---|---|---|
| 0 | **Birth** (the bearer's year before) | Each bud place of each node of the bearer's unit draws a categorical kind from the zone's `lateral` row; a fractional place stands by a second draw. The bud is an axis from that moment and grows its first unit the next year. There is no separate bud-break decision | bearer: kind, zone rows (`readiness`, `rhythm` scale them) | `node_key.child(slot)`; `.child(PLACED)` for a fraction [code: `grow/unit.rs:45-53`, `lineage.rs:238-240`, `288-298`] |
| 0b | **Kind under shade** (beech rows only) | Keeps its kind with chance `L^e`, `e` the sum of `shade_short`, else turns | bearer: the light at the bearer's tip | `place.child(TURN)`, then `.child(TURN).child(0)` [code: `lineage/turn.rs:13-35`] |
| 0c | **Size at birth** | `base_scale = bearer's node scale × birth presences × dominance share` | bearer: `phytomers[node].scale`; own: birth draws' leads, `DOMINANCE` draw | `Key(lineage).child(DOMINANCE)` where the row is set [code: `grow/draw.rs:267-290`, `geometry.rs:143-150`] |
| 1 | **Balance shed** | See 6. A shoot under a bearer the walk shed is shed with it | own: `size`, last year's light at its tip, its tip's height, `memory`. bearer: its shed verdict and kept share. A childless shoot's balance reads no sibling | `Key(lineage).child(SHED).child(cycle)` [code: `grow/cycle/passes.rs:79-82`, `contract/shed.rs:102-128`] |
| 2 | **Size this year** (allotment) | `(v/p)^psi × Σp / Σp(v/p)^psi` over its kind, tree-wide. Exactly 1 where `shade_size` is 0 | own: presence × light. bearer and tree: the whole vigour split and the kind's sums | none [code: `passes.rs:123-146`, `working.rs:230-295`, `345-374`, `allocation.rs:147-183`] |
| 3 | **Survival** | Dies where `d >= threshold(v^(L^-phi))`, times `(1 - ground_hazard)` where its laid tip rests on the ground. Death sets `apex_end = cycle - 1`; nothing grows | own: kind's `viability`, `shade_hazard`; last year's light at its own tip | `unit.child(VIABILITY)` [code: `advance.rs:70-104`, `143-158`] |
| 4 | **Unit presence** | `survive = presence(lead, window) × kept`, a number in (0, 1] | own: the survival draw's lead; `kept` from step 1; the window of `(pa, cycle)` | the same draw [code: `advance.rs:161-182`] |
| 5 | **Phytomers** | Per zone, one draw gives the node count by the law's inverse and each node a presence | own: kind's zone laws; the window of `(pa, zone, cycle)` | `unit.child(ZONE + z)` [code: `unit.rs:29-37`, `lineage.rs:342-386`] |
| 6 | **Daughters** | As row 0, on each of its own nodes. A short bears none | own kind's rows; own light for a turn | as row 0 |
| 7 | **Abortion** | `1 - (1 - a)^(grown^rise × exposure)`. No draw where `abortion` is 0, which holds on every fine kind above | own | `decide.child(ABORTION)` only where set [code: `advance.rs:201-214`, `stop.rs:143-155`] |
| 8 | **End of age** | The unit that spends the lifespan sets `apex_end = cycle`. With `continuation` 0 and no relay row nothing follows and no draw is taken | own: `spent`, `lifespan` | `MOVE` and `RELAY` only where the rows are set [code: `advance.rs:219-227`, `stop.rs:47-56`, `264-266`] |
| 9 | **Layout: scale, length, place** | `scale = running × survive × node presence × unit share × base_scale`; length `internode × scale × size × (1 + spread(2u - 1))`; each node laid on from the axis's walk with tropism, wander and pull | own draws; bearer: the frame of its node at birth | `Key(node key).child(INTERNODE)`, `.child(WANDER)`; at birth `ROLL`, `INSERTION`, `TROPISM` by lineage [code: `grow/draw.rs:331-390`, `geometry/lay.rs:214-257`, `geometry.rs:300-339`] |
| 10 | **Leaf** | Per phytomer, `leaf_area × scale × size × clamp(leaf_years - age, 0, 1)`, deposited at the phytomer's tip | own | none [code: `girth.rs:54-57`, `grow/deposit.rs:18-27`] |
| 11 | **Light for next year** | Trilinear read of the lattice at its own tip | cell: the eight nodes about its tip | none [code: `grow/sketch.rs:100-119`, `light/field.rs:290-298`] |
| 12 | **Wood** | Each of its phytomers takes `ring` under the leaf above it; the sum goes to the bearer's node | own leaf; tree height | none [code: `girth.rs:122-169`] |
| 13 | **Shedding after death** | Its subtree closes the next year, is evaluated once, kept while its fade is above none, then let go | own: unit presences, birth, kind's `shedding` delay; tree: the age grown | none [code: `grow/cycle/retire.rs:138-200`, `260-293`; `shed.rs:286-288`; `contract/presence.rs:102-105`] |

Three points the table does not carry:

- **The light a shoot uses in year c is the light read at the end of year c - 1.** A bud made in year c gets its pencil in that year's layout with `light: 1.0`, then the same year's read sets it at its base, since it has no phytomer yet [code: `grow/draw.rs:296`, `grow/sketch.rs:237-239`, `102`].
- **`shed_certain` never skips a lateral in the product.** It needs `rules.lasting`, which the one cycle sets to none [code: `grow/shoot.rs:325-333`, `paused.rs:104`].
- **A dead shoot bears no leaf from the next year on.** Its axis is closed once nothing in its subtree lives or sleeps, and closed wood deposits nothing and hands no leaf to the wood [code: `working.rs:101-108`, `deposit.rs:28-33`, `girth.rs:136-138`].

## 4. Light

**The lattice.** Nodes 0.5 m apart, anchored at the world's origin [code: `light.rs:19`, `light/field.rs:47-51`]. It is rebuilt every year from that year's leaves alone and spans the box of every leaf and every read point [code: `grow/cycle.rs:78-89`, `field.rs:249-263`].

**What is deposited.** One entry a leaf: a point and an area in m². The year's new phytomers each deposit at their own tip, in layout order; then every open axis's older phytomers still in leaf, which is none where `leaf_years` is 1 (oak, beech, birch) and five more year-classes on the spruce (`leafYears = 5.5`) [code: `grow/deposit.rs:12-44`; rows]. Each leaf goes to its eight corner nodes by trilinear weights, as whole quanta of 2^-20 m², rounded per leaf and per corner:

```rust
// light/field.rs:152
let q = rounded(f64::from(area) * f64::from(w) / QUANTUM);
```

The quanta are integers, so the lattice is the same in any order and on any cores [code: `field.rs:181-206`].

**The sweep.** Nine sky directions, each carried down the lattice a layer at a time, Beer-Lambert: a node's light is `Σ share × exp(-depth)` [code: `light.rs:162-194`]. Rounded once to `f32`.

**When.** After the year's growth and layout, before the wood. The light read then is what the next year's balance, allotment, survival and bud turns use [code: `grow.rs:393-401`, `grow/sketch.rs:113-115`].

**How a fine shoot's leaf enters.** Each of its phytomers deposits its own leaf at its own tip, so an oak short lays 3 to 5 deposits a year, some millimetres apart (internode 6 mm) [code: `deposit.rs:25`; rows].

**At what resolution it reads back.** Per shoot, at its own tip: its last laid node, or its base before it has grown [code: `grow/sketch.rs:102`, `237-239`]. The read is trilinear over the eight nodes about that point [code: `field.rs:290-298`].

**Two fine shoots on one bearer segment can and do read different light.** The read is continuous in position, so two tips at different points in one cell read different values wherever the eight corner nodes differ. Three sources of difference inside one cell:

- The trilinear gradient across the cell. Its size inside a real crown: not established here. `COUNTING-PROBE.md` measured only that moving a member's read point by 0.2 to 2.3 mm flips at most 0.003 % of deaths.
- A stretch or a shoot that crosses a cell face reads other corner nodes. The beech's shoot reaches 0.86 m.
- Even with no shade the read is not one number: under `Light::NEUTRAL` "the lattice's read is 1 at some tips and 0.9999999403953552 at others, an f32's last bit in the trilinear weights", and on the oak the allotment's size reads it [record: `COUNTED-MEMBERS.md` section 4].

## 5. Feedback upward

| What | How it reaches the bearer | Plain sum? | Depends on the individual shoot? |
|---|---|---|---|
| **Leaf into the light** | Not through the bearer: straight into the lattice at each phytomer's tip | Yes per lattice node, in integer quanta | The position of every leaf; the per-leaf, per-corner rounding |
| **Leaf for girth** (the sapwood demand) | `girth::lay`: a lateral's returned sum is added at its bearer's node, `at_node[node] += done[c]`; the bearer's phytomers from that node down take `ring` under it [code: `girth.rs:144-166`] | Yes, a plain `f64` sum of leaf, tips down. The bearer's `ring` is nonlinear but reads only the sum | The node it stands at: wood above that node does not carry it. The sum over the bearer's children runs in the children's order |
| **Balance** (carbon) | `Working::totals`: each open child lateral adds `max(0, light - cost)` to its bearer's light, in `f32`, children by node then index [code: `working.rs:205-224`] | A sum of per-shoot clamped surpluses | Yes. The clamp is taken per shoot before the sum. For a childless shoot the surplus is `size × max(0, L - (h × inverse_height)²)`, its own light and its own tip height [code: `passes.rs:52-64`, `153-163`] |
| **Held open** | `living \|= self.living[c]`: one living lateral keeps its bearer in the working set, bearing leaf and laying wood [code: `working.rs:220`, `passes.rs:14-23`] | An "any" | Only whether at least one lives |
| **Vigour** | `Working::split`: each child's lit presence (`base_scale × running × kept × light`) is summed into the bearer's subtotal; the split then runs down the bearer node by node, `v_main = v λ Q_main / (λ Q_main + (1 - λ) Q_lateral)` [code: `passes.rs:131-138`, `working.rs:230-295`] | The subtotal is a plain `f32` sum. The split is not: it is taken at each node in turn | Yes: the node each shoot stands at, and the order along the bearer |
| **The kind's normaliser** (oak) | `[Σp, Σp(v/p)^psi]` over every growing bud of the kind, in tree preorder, in blocks of 1,024 [code: `working.rs:345-374`] | A sum, in a fixed order | Each bud's own `v/p`; the order fixes the `f32` bits |
| **Shedding fate** | `fades`: a child carries up its living time and its living apex's presence; the bearer takes the **maximum** over its children [code: `shed.rs:226-265`] | A maximum, order-free | The longest-lived and the most present shoot, an extreme |
| **Tree height** | `girth::height` reads every axis's last tip; the sapwood rows read it [code: `girth.rs:105-109`, `152`] | A maximum | Only if a fine shoot is the highest point. No run recorded one [record: `COUNTED-MEMBERS.md` section 5] |
| **Mass for sag** | Only at the settle, never in a growing year: per phytomer `(r² + leaves²) × length` and its first moment, summed up the tree by node [code: `sag.rs:219-246`, `grow/settle.rs:139-144`] | Mass is a sum; the moment needs each phytomer's position | Yes for the moment. "Growth never reads it back" [code: `sag.rs:12-13`] |

Nothing reaches the trunk directly. Leaf, surplus and lit presence pass up one bearer at a time; height and the kind's normaliser are tree-wide.

## 6. Distributions

**Per shoot the year is a multi-step process: deterministic thresholds from its own state, each compared with one independent keyed uniform.** Each step taken alone is a named law. The parameters differ from shoot to shoot, and a continuous "presence" rides on every draw.

**Balance shed** [code: `contract/shed.rs:39-77`]:

```text
now    = (q - c) / (q + c)                  0 where q + c <= 0
memory = (memory + now) / 2
hazard = balance_hazard × max(0, tolerance - memory)
shed   with probability 1 - e^(-hazard)     Bernoulli
kept   = bearer's kept × presence(lead of the draw over the threshold, window)
```

For a childless fine shoot `q = size × L` and `c = size × (h × inverse_height)²`, so `now = (L - r²) / (L + r²)` with `r = h × inverse_height`: its size cancels [arithmetic on `passes.rs:52-64`, `160-163`]. The memory makes it a two-state process (alive, memory), so the shed chance in a year depends on the shoot's own past light. On the oak `tolerance` is 0 and `balance_hazard` 2 [code: `tolerance.rs:73-75`; rows], so a shoot is at risk only once its remembered balance is negative. The counting probe recorded that on the oak at 40 the balance shed no apex of any kind [record: `COUNTING-PROBE.md`, "In short"].

**Survival** [code: `advance.rs:71-104`, `contract/decide.rs:64-75`]:

```text
s = viability ^ (L ^ -shade_hazard)         × (1 - ground_hazard) where its tip rests
survives where d < ceil(s × 2^53)           Bernoulli(s), d a 53-bit keyed uniform
```

The `SHED` and `VIABILITY` keys are different hashes, so the two draws are independent [reading]. On the oak short (`viability` 0.9, `shadeHazard` 1) `s = 0.9^(1/L)`: 0.667 at `L` = 0.26 [record: `fn-339/R1-LAW.md`]. Measured on the oak at 40, seed 1001: 67,777 survival deaths in 276,230 member-years, 24.5 % [record: `COUNTING-PROBE.md`, step 2].

**Lifetime.** A hard cap at the lifespan, no draw: 3 units for the oak short, 12 for the beech short, 2 for the spruce shoot [rows; code: `advance.rs:219`].

**Phytomers a unit** [code: `lineage.rs:360-372`]. One uniform a zone, read through the law's inverse. Every shipped row is `Uniform { min, max }` (no preset states `nodes/mean`) [rows], so a zone's count is a discrete uniform on `min..=max`. The oak short: `U{3, 4, 5}`, mean 4. The Poisson law exists in code (`lineage.rs:373-384`) and no shipped preset uses it.

**Daughters.** Per node and bud place an independent categorical over the zone's `lateral` row [code: `unit.rs:45-53`]. The oak twig: `Binomial(N, 0.7) + Binomial(3, 0.3)` shorts a unit, `N ~ U{2, 3}` [arithmetic on rows `oregon-white-oak.values:612-622`].

**Presence, the continuous part** [code: `contract.rs:265-273`, `contract/presence.rs:39-57`]:

```text
presence = clamp(lead / window, 0, 1)       lead = logit(threshold) - logit(draw)
window   = clamp(RATE × wood share, FLOOR, SPAN) = 0.05 to 2 log-odds
```

Every made element (a surviving unit, a node, a bud, a kept lateral) carries one. It is 1 except for a draw within a window of its threshold. Presences multiply into the phytomer's scale, so into its leaf, its length and its load on the allotment [code: `grow/draw.rs:355-361`]. The share of fine-shoot draws that fall inside a window: not established.

**Leaf and length are deterministic given the draws** [code: `girth.rs:54-57`, `geometry/lay.rs:235-236`]:

```text
leaf   = leaf_area × scale × size × clamp(leaf_years - age, 0, 1)
length = internode × scale × size × (1 + internode_spread × (2u - 1))
scale  = base_scale × Π(unit presences so far) × node presence × unit share
size   = (v/p)^psi × Σp / Σp(v/p)^psi        1 where shade_size is 0
```

**So does a sum over n like shoots have a closed form?** Only for shoots that share every parameter:

- With one light `L` for all n and no balance hazard, survivors are `Binomial(n, s(L))` and the phytomers laid are a sum of independent discrete uniforms (mean `n × s × 4`, variance from both) on the oak short.
- As built, `L` is each shoot's own, so the survivors are a Poisson-binomial; the balance adds a per-shoot memory; a bearer's shed kills all its shoots together; and on the oak each survivor's leaf carries its own `size`.
- The beech, spruce and birch rows set no `shadeSize`, so `size` is exactly 1 there [code: `allocation.rs:148-150`; rows]. The oak sets `shadeSize = 1.0` on 12, 13 and 14 [rows].

## 7. Cost

No record measures a group of fine shoots. The records below split by kind, where "members" are the laterals of the kinds the membership rule passes.

**Shares of the tree** [record: `.worktrees/member/.../COUNTING-PROBE.md`, step 1, seed 1001 unless stated; the same table is in `FOREST-ROUTE.md` section 1]:

| Tree | Held phytomers | Members | Held axes | Members | Living tips | Members | Apex-units grown, all years | Member kinds | Seconds in `grow_unit` | Member kinds |
|---|---|---|---|---|---|---|---|---|---|---|
| Oak 40 | 379,729 | 85.8 % | 75,700 | 96.9 % | 26,454 | 96.0 % | 220,117 | 95.1 % | 0.269 | 91.1 % |
| Oak 80 | 2,272,583 | 82.4 % | 478,871 | 96.3 % | 133,607 | 96.5 % | 2,237,893 | 95.3 % | 3.370 | 92.8 % |
| Beech 40 | 358,890 | 76.6 % | 31,210 | 78.3 % | 19,176 | 84.6 % | 153,596 | 83.7 % | 0.220 | 73.2 % |
| Spruce 40 | 1,320,821 | 61.6 % | 426,085 | 92.3 % | 119,019 | 83.1 % | 1,413,611 | 89.3 % | 0.865 | 61.7 % |
| Telperion 82, seed 1 | 4,349,871 | 73.3 % | 344,706 | 76.3 % | 186,809 | 86.0 % | 4,188,347 | 84.3 % | 5.001 | 77.1 % |

**Grow time, one thread** [record: `COUNTING-PROBE.md`, "The per-pass split"]: oak 40 1.06 s (six yearly passes 0.77 s), oak 80 13.78 s (11.75 s), beech 40 0.76 s (0.55 s), spruce 40 5.80 s (4.31 s), Telperion 82 20.42 s (17.62 s).

**Share of grow time.**

- Only `grow_unit`, part of the Units pass, is split by kind (last two columns above). "No cheap way splits the other five passes by kind ... their split is [unknown]" [record: `COUNTING-PROBE.md`].
- The paper estimate from shares, oak at 40: shorts and twigs hold 0.91 of Units, 0.94 of Sketch, 0.96 of Balance, 0.86 of Wood, 0.87 of Allot, and their part of ShadeField was taken at 0.27 [record: `COUNTED-MEMBERS.md` section 1, tagged estimate there].
- The one measurement of taking part of that cost away: shorts without phytomers, oak at 40, six passes 0.707 s to 0.627 s; by pass Units 0.199 to 0.191, Sketch 0.199 to 0.169, Balance 0.146 to 0.139, ShadeField 0.056 to 0.038, Wood 0.080 to 0.061, Allot 0.027 to 0.027. A sampled profile of that run put the unit's own decisions at 14.5 % (`grow_unit` 7.3, `advance` 4.1, `shaded` 1.8, `node_presences` 1.3), about 0.5 µs a unit, and the allocator at about 16 % [record: `COUNTED-MEMBERS.md` section 4].
- A share of whole grow time taken by fine shoots, by age: not established.

**Share of memory.**

- By count: the member share of held phytomers and held axes in the table above. A growing phytomer is 72 bytes [record: `PHASE5-SURVEY-2026-11-13.md:117`].
- The oak at 120 holds 3.845 GiB, 1.069 GiB of it phytomers [record: goal log of 12 Nov, quoted in `COUNTING-PROPOSAL.md` section 3].
- Dropping the shorts' phytomers alone lowered the grower's held bytes by 7.6 % on the oak at 40, 9.3 % at 80 and 29 % on the beech at 40 [record: `COUNTED-MEMBERS.md` section 3].
- fn-340's probe, twigs and shorts as expectations and never built, measured peak memory 0.29 to 0.08 GiB (oak 40), 1.33 to 0.39 (oak 80), 2.18 to 0.61 (oak 120), 1.36 to 0.37 (spruce 40), 0.07 to 0.03 (beech 40) [record: `fn-340/RESULT.md`, "Cost"].
- Bytes held by fine shoots as a share of the grower's footprint on the current build: not established.

## 8. Why the cohort law failed

**What was averaged.** A lateral of a cohort age (oak twig and short, spruce shoot, beech shoot and short) was not sprouted. One class stood for all such laterals born in one year on one bearing growth unit, and its contents were an expectation:

> "A cohort is a count of whole lateral subtrees. It is counted by its root lateral's age on the reference axis and its birth year, on the growth unit that bears it. What it contains (shoots by age, leaf, wood) is the expectation over its own years since birth from the same tables, with the cell's light in its survival." [record: `fn-339/R1-ANSWERS.md`, answer 2]

Five things were therefore means where the cycle has individuals:

- **Survival and growth**: "its chance of having grown each unit", carried a year at a time [record: `fn-340/RESULT.md`, R3 item 5].
- **Light**: one read for the class, "Its leaf deposits and its light reads at its unit's mean node position" [record: `fn-339/RESULT.md`, choice 1].
- **Size**: "A cohort's subtrees take the mean size, 1" [record: `fn-339/R1-ANSWERS.md`, answer 6].
- **The vigour split**: first no entry at all, then a weight of "its expected living apexes' lit presence" [record: `fn-340/RESULT.md`, R3 item 1].
- **Girth**: "its root radius joins its bearer's girth by the bearer's exponent, and its pipes enter the leaf term's mean" [record: `fn-339/RESULT.md`, "What was built"].

**The cause the record names for the trunk.** For the trunk's level, the pipes in the mean:

> "**`nopipes`** sets the trunk's level: 0.68 and 0.59 at 40. It does not set the trunk's drift, which still rises 1.45 and 3.1 times from 40 to 120, as the probe's own trunk does." [record: `fn-340/R1-R2-NOTE.md`]

> "The pipes in the mean set the trunk's level at every age. The trunk's drift follows the structure's." [record: the same file]

For the bias that remained, 10 to 36 % thick, the final record names no cause:

> "**Not isolated:** the trunk's bias, 10 to 36% thick at every age; the narrower, leaner oak at 120; why branch tips in the probe stop in growth more often at more light (`R1C-LEDGER.md` (b)); why the law's leaf and growth per living tip rise with the tree's age on the cycle's own tree and light (`R1C-LEDGER.md` (c))." [record: `fn-340/RESULT.md`, "What was isolated and what was not"]

**The cause the record names for the leaf at 0.81.** None is isolated. The record's one named candidate is the law's open-loop bias:

> "**Not corrected, named:** the law's open-loop bias (`R1C-LEDGER.md`, (c)). On the cycle's own tree and light it has a fifth fewer living tips than the cycle's twigs and shorts. On young wood it hands the lattice 5% more leaf at 40 and 17% more at 80. It has no standing twig wood on units past ten years. It is the one measured difference that rises with the tree's age without feedback." [record: `fn-340/RESULT.md`, R3]

> "So the law under-counts living apexes by a fifth while it over-counts what they grow and the leaf they carry." [record: `fn-340/R1C-LEDGER.md`, (c)]

> "**Inferred, not tested:** the law's open-loop surplus of leaf on older wood is the bias the loop then amplifies." [record: the same file]

The leaf figure itself: the median of per-seed ratios at 120 is 0.812, with four of six seeds at 0.45 to 0.84 and two at 1.11 and 1.12 [record: `fn-340/RESULT.md`, R4].

**Two things that were isolated**, both about retirement and not about averaging: retirement not reading the cohorts' living, and the cohorts dropping their frozen upkeep, "was most of fn-339's runaway at 120" (seed 1007's trunk 3.66 to 1.50) [record: `fn-340/RESULT.md`].

**Later readings, tagged interpretation in their own records.** `FOREST-ROUTE.md` section 2 gives three paths where a mean cannot stand for the draws: light is `exp(-k L)`, convex in leaf; the balance adds `max(0, light - cost)` per child; a bearer stays open for the maximum of its twigs' lives. It calls them "a sufficient reason" and tags that [interpretation].

**One fact about today's code that the cohort records predate.** The girth rule fn-339 and fn-340 ran against, a pipe model with a "leaf term's mean", is gone. `girth.rs` is now fn-354's sapwood rule, where a lateral hands its bearer a plain sum of leaf [code: `girth.rs:1-23`, `144-166`]. `COUNTING-PROPOSAL.md` section 3 reads this as removing the trunk's level bias for any design that hands up the same sum.

## 9. Geometry

### What the drawing needs from a fine shoot

The pipeline turns the settled structure into its tree in `telperion-core/src/pipeline/space.rs`: "one node per phytomer at its tip" [code: `space.rs:1-13`]. From each axis and phytomer it reads:

- **Where the shoot starts**: the node drawn for its bearer's phytomer at `Origin::Lateral { node }` [code: `space.rs:288-290`].
- **Per phytomer**: its tip (the node's position), radius, heading and side (the node's frame), key (the node's identity and the leaves' draw key), scale and internode factor (the grown length), and the cycle it grew in (leaf retention, unfolding) [code: `space.rs:359-360`, `406-443`].
- **Per axis**: its `pa` (rows for internode, flowering, cluster, retention) and its lineage, which keys the whole leaves of a short shoot's cluster [code: `space.rs:332-341`, `lineage.rs:184-186`].
- Wood thinner than `FINEST` is not drawn and short internodes merge into the last node drawn [code: `space.rs:8-11`, `399-405`].

Leaves are placed along runs of nodes by `foliage::station::place_run` [code: `telperion-core/src/pipeline/foliage/station.rs:30-144`]. It reads the run's node positions and grown lengths (`plan::walk`), the wood radius at each station, the frames along the run, the run's key `tree.key(nodes[1])`, and each node's retention and unfolding. Station places come from the length and the canopy rows; a clumped row draws on an `Rng` seeded per run, `Rng::new(leaf_stream(seed, tree.key(nodes[1])))` [code: `foliage/placement.rs:205`, `station.rs:161-190`]. A cluster's leaves stand at the axis's tip [code: `space.rs:485-490`].

**The drawn leaves are not the grower's leaf.** The grower's leaf area per node (`leaf_area × scale × size`) feeds the light and the wood only. The drawing counts stations from the run's length. `cluster_leaves` and `flowering` state "The engine grows nothing of it" [code: `species.rs:153-165`]. fn-370 found the plan gives no leaves to a third to a half of the oak's leafed wood [record: `fn-370/R1.md`, through `COUNTING-PROPOSAL.md` section 4].

**Every position the drawing reads is written at the settle**, by the final lay and the sag, in world coordinates [code: `grow/settle.rs:120-143`]. The layout grown with the tree "is all written again once the tree has grown" [code: `grow/sketch.rs:10-11`].

### What growth itself reads of that geometry

Growth reads the rough layout (no sag) at five places:

- **The tip's position**, for the light read that sets survival, the balance's `q`, the allotment's lit presence and a daughter's turn [code: `sketch.rs:102`, `advance.rs:70`, `unit.rs:83`].
- **The tip's height above the root collar**, for the balance's charge [code: `passes.rs:153-156`].
- **Each phytomer's tip**, as the point its leaf enters the lattice [code: `deposit.rs:25`].
- **Whether the tip rests on the ground**, for the ground hazard where a row sets one [code: `shoot.rs:263-265`].
- **Every tip**, for the tree's height and the lattice's box [code: `girth.rs:105-109`, `field.rs:58-78`].

A daughter's frame is built from its bearer's node: that phytomer's tip, heading, side and rank, with the keyed roll and insertion [code: `geometry.rs:315-336`]. So a short on a twig needs the twig's laid node, and a twig's layout needs its own running `Layer`.

Growth reads nothing of a shoot's heading or leaf positions beyond these. The chord replay showed the tip may be replaced by the base plus the framed heading times the laid length at an error of 0.2 to 2.3 mm on the oak [record: `COUNTING-PROBE.md`, step 2].

## 10. What would make grouping by (bearer stretch, light cell) unsound

Each item is a property of today's code. Whether it matters within tolerance is the host's judgment and mostly unmeasured.

1. **Light is per shoot, and the cell is not a unit of equal light.** Each shoot reads trilinearly at its own tip (section 4). Shoots in one cell have different survival chances, so their survivors are not `Binomial(n, s)`. The spread of `L` among the shoots of one stretch in one cell: not established.
2. **Leaf enters the lattice at each phytomer's point.** One deposit for a group moves leaf between the eight corner nodes of a cell and, at a cell face, between cells. Leaf evenly spread reads darker than the same leaf clumped, because `exp(-depth)` is convex [interpretation in `FOREST-ROUTE.md`]. fn-340 measured that moving a cohort's leaf within its unit changed nothing beyond 0.5 % (`spread` switch) [record: `fn-340/R1-R2-NOTE.md`].
3. **The balance clamps per shoot before it sums.** `max(0, light - cost)` is taken for each child (section 5). A group's surplus is the sum of clamps only if every member has the same sign. The clamp bites where `L < (h × inverse_height)²`.
4. **The balance carries a per-shoot memory.** A shoot's shed chance this year depends on its own lights in earlier years (section 6). A count a year has no memory unless the group carries a distribution of it.
5. **A bearer's shed kills all its shoots at once**, and a shoot's `kept` share multiplies its bearer's (section 3, row 1). Deaths within a group are correlated through the bearer, never independent on that path.
6. **On the oak each shoot has its own size.** `shadeSize = 1` on kinds 12 to 14 puts every twig and short into the tree-wide normaliser in preorder blocks of 1,024, and its size scales its leaf and length (sections 5, 6). fn-339 gave cohorts size 1; its replay measured that taking the oak's leaf to 0.77 [record: `fn-340/R1-R2-NOTE.md`, S2].
7. **The vigour split is taken node by node along the bearer.** A stretch that spans several nodes cannot hand the split one number without changing how vigour divides between the continuing axis and each node's laterals (section 5).
8. **Girth takes the leaf at a node.** The bearer's own taper inside the stretch depends on which node each shoot stands at. A group needs the leaf by node, or accepts one taper over the stretch.
9. **Presence is continuous and individual.** A draw near its threshold makes an element of presence under 1, which scales its leaf, length and weight. A sampled count has no lead. The share of draws inside a window is not established, so the size of this is not established.
10. **Fine shoots nest.** The oak's twig, the beech's shoot and the spruce's branchlet and spur bear shorts or shoots. A group of twigs is a group of bearers, each with its own node frames and its own daughters' light.
11. **Two of the kinds the owner's 0.9 m covers leave a cell.** The beech's shoot (0.86 m) and the spruce's branchlet (0.73 m) are longer than 0.5 m, so one shoot's leaf and tip are not in one cell.
12. **A group is not a function of the key.** Today a shoot's draws are hashes of its own lineage, which gives the same tree on any cores, after a pause, and at any later age. A count sampled per group needs its own key (bearer lineage, stretch, cell, year), and the cell a stretch falls in depends on geometry that settings move by degree. A stretch crossing a cell face changes group membership in a step.
13. **Splitting a group into individuals near the camera needs each shoot's history.** A drawn shoot needs per-phytomer tip, frame, radius, scale, key and cycle (section 9). A yearly count holds which year each unit grew only if the group keeps counts by birth year and units grown. The individuals drawn must also reproduce the count that growth used, or the near tree and the far tree are different trees.
14. **The evergreen case.** On the spruce a phytomer bears leaf for 5.5 years while its axis is open, and the wood's leaf sum runs over those older phytomers too. A group must carry leaf by year-class, and must know which members are still open.
15. **Closing and retirement read extremes.** A bearer stays open while any one lateral lives, and its fade takes the maximum of its children's living time (section 5). A count gives "at least one lives"; the last survivor's lifetime needs the count carried to zero year by year, and the fade's maximum needs the longest-lived member's presence-weighted time.
16. **What failed before failed on expectations, and the remaining causes were never isolated.** A sampled count is not an expectation, so fn-340's result does not transfer directly. Its unexplained parts (branch tips dying more at more light; the law's leaf per living tip rising with age) were never traced to a mechanism, so nothing in the records says a grouped draw avoids them.

## What was not read or run

Nothing was run. Not read: `grow/wake.rs`, `dormant.rs`, `schedule.rs` past its unit shares, `grow/cycle/compact.rs` past its module doc, `geometry/stand.rs`, `geometry/place.rs`, `unfold.rs`, the closed form, the foliage plan past `walk` and `kept`, the renderer. The probe code on the other branches (`grow/count.rs`, `thin.rs`, `lookup.rs`) was not read; what is said of it comes from its records.
