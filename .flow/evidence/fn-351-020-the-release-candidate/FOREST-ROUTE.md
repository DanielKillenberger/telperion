# A forest of individual trees: the route on paper, 14 Nov 2026

By a Fable agent (a fork of the host), read-only. Nothing was built, run or measured for this file. Code was read at `.worktrees/cand` (`3f06c3be6`); records are in this directory unless a worktree is named.

**Tags.** [measured] a number in a named record. [code] read in source under `crates/telperion-space/src/`. [arithmetic] computed here from tagged inputs. [estimate] a guess, named as one. [unknown] not determined. [interpretation] the author's reading, not a finding.

**The owner's frame (RULINGS.md, 14 Nov 2026).** Fast means a forest in a procedural world walked in real time: reasonable loading, no stutter, botanically accurate trees. Twigs as counts until the camera is near is accepted. Every tree is an individual, unless a reason from fundamental physics forbids it. A tree grows under its neighbours' shade if the grower can. Rendering in an engine is partly the consumer's. No forest benchmark now: first a confident route to many trees.

**The hypothesis tested.** Cost follows what is observable, in three levels: L0 the stand (a crown envelope a tree a year, which also gives neighbours' shade), L1 the skeleton grown one by one with twigs counted, L2 twigs made explicit near the camera.

## The verdict in short

- **L1 and L2 stand on evidence for young trees.** The tree holds when twigs are carried without geometry (medians move 0.004 to 0.032 % on twelve seeds [measured: COUNTED-MEMBERS.md]). The time is about 0.26 to 0.30 s for the oak at 40 on one thread, 3.5 times today's 1.06 s [arithmetic, section 3]. That is enough for individual young trees within about 50 m of a walker on one core.
- **"Counts" must mean records with their keyed draws, not expectations.** Cohorts in expectation were built and failed (trunk 10 to 36 % thick, leaf 0.81 at 120 [measured: fn-339, fn-340, quoted in COUNTING-PROPOSAL.md section 4]). The host's wording "counts by age" is right for what the passes read and wrong if it means a mean replaces a draw. This contradicts the simplest form of the hypothesis.
- **L0 is unproven and is where the route can fail.** Two seeds of one oak differ by a factor of two in leaf at 120 (990 against 2,014 m² [measured: OAK-DECADE-CENSUS.md]). A few numbers from the species and the age cannot predict an individual's crown to better than that. L0 must itself carry the chance events that make the difference, and whether those events live at limb scale or twig scale is [unknown].
- **Old growth is the hard case and L1 does not solve it.** A 300-year oak at L1 is tens of seconds at best [estimate, section 3]; a walk through such a stand needs about twelve cores at L1 within 50 m [arithmetic, section 5].
- **No physical law forbids individual trees.** The obstacle is causal: small chance events grow into crown-scale differences, so a coarse tree cannot be computed without the events that shaped it. The open question is how few events that is. Section 7's first probe measures it.

## 1. Where the units and the time are

### Units by kind [measured: COUNTING-PROBE.md, seed 1001 unless stated]

"Members" are laterals of a kind closed by table and shorter than a light cell (the oak's twig and short, the beech's short, the spruce's shoot). The rest is the skeleton.

| Tree | Held phytomers | Members | Skeleton | Held axes | Members | Living tips | Members |
|---|---|---|---|---|---|---|---|
| Oak 40 | 379,729 | 85.8 % | 14.2 %, about 54,000 | 75,700 | 96.9 % | 26,454 | 96.0 % |
| Oak 80 | 2,272,583 | 82.4 % | 17.6 %, about 400,000 | 478,871 | 96.3 % | 133,607 | 96.5 % |
| Beech 40 | 358,890 | 76.6 % | 23.4 % | 31,210 | 78.3 % | 19,176 | 84.6 % |
| Spruce 40 | 1,320,821 | 61.6 % | 38.4 % | 426,085 | 92.3 % | 119,019 | 83.1 % |
| Telperion 82, seed 1 | 4,349,871 | 73.3 % | 26.7 % | 344,706 | 76.3 % | 186,809 | 86.0 % |

- **By branch order:** no record splits units by order [unknown]. By kind, on the older build of 12 Nov, the oak's trunk, limbs and boughs together are 1.1 to 1.5 % of held phytomers and the branch kind 23.5 % at 80 and 28.8 % at 120 [measured: PHASE5-CENSUS.md, through COUNTING-PROPOSAL.md section 1].
- **Oak 120:** 11,558,758 held phytomers, 5,081,676 held axes of which 57.9 % are retired placeholders, on seed 1002 at `48edda0a7`, before fn-357, fn-358 and fn-363 [measured: PHASE5-CENSUS.md]. On the candidate: [unknown].
- **Oak 300:** no count by kind on any build [unknown]. Its leaf falls from 1,174 m² at 150 to 603 m² at 300 on seed 1001 [measured: OAK-DECADE-CENSUS.md], so its living population shrinks after 150 while its wood does not.

### Unit-years of work [measured: COUNTING-PROBE.md]

| Tree | Apex-units grown, all years | Phytomers laid, all years | Member-years | Grow, one thread, s | Six yearly passes, s | Settle and the rest, s |
|---|---|---|---|---|---|---|
| Oak 40 | 220,117 | 912,157 | 276,230 | 1.06 | 0.77 | 0.29 |
| Oak 80 | 2,237,893 | 9,276,877 | 2,994,618 | 13.78 | 11.75 | 2.03 |
| Beech 40 | 153,596 | 613,186 | 144,906 | 0.76 | 0.55 | 0.21 |
| Spruce 40 | 1,413,611 | 2,885,613 | 1,339,202 | 5.80 | 4.31 | 1.49 |
| Telperion 82 | 4,188,347 | 16,702,100 | 4,235,419 | 20.42 | 17.62 | 2.80 |

- **The cost of a unit of work is nearly constant:** 1.16, 1.49, 1.24, 2.01 and 1.22 µs a phytomer laid on the five rows [arithmetic]. Laurelin's film loop reads 0.75 µs a phytomer grown on four threads and "no pass is superlinear" [measured: TWO-TREES-TIME.md]. So a tree's time is its phytomers laid, to a factor of two. The oak's rise from 40 to 80 (13 times the time) is ten times the phytomers laid.
- **Oak 120:** 97.2 s in the pipeline's grow on the 12 Nov build [measured: PHASE5-CENSUS.md, M2]. On the candidate: [unknown].
- **Oak 300:** the decade census, which also reads every year and settles every decade, took 351 s on seed 1001 and 498 s on seed 1007 on four threads, at 3.4 and 7.2 GiB [measured: OAK-DECADE-CENSUS.md]. The grow alone: [unknown].

### Time by population

- **Only one pass is split by kind.** Inside `grow_unit` (part of Units) the member kinds take 91.1 % on the oak at 40, 92.8 % at 80, 73.2 % on the beech, 61.7 % on the spruce and 77.1 % on Telperion [measured: COUNTING-PROBE.md]. The other five passes are not split [unknown].
- **A skeleton axis costs more than a twig.** fn-245 measured 900 to 2,270 ns a cycle for a scaffold axis against 115 to 347 ns for a short-lived one [measured, quoted in COUNTING-PROPOSAL.md section 1]. So the skeleton's share of time is larger than its share of units.
- **The profile is flat:** the largest function is 7.4 %, the allocator and its moves 16.9 % [measured: SPEED-ROUND-2.md].
- **Dead wood:** 53.6 to 57.9 % of the oak's held axes at 80 and 120 are retired placeholders [measured: PHASE5-CENSUS.md]. A closed subtree is skipped by the wood pass [code: `girth.rs`, `lay`]. Their share of the six passes: [unknown].

## 2. What couples a twig back to the skeleton

Each row is a path by which one twig's individual fate reaches the structure that bears it. Read in COUNTING-PROPOSAL.md section 2 and COUNTED-MEMBERS.md section 2, checked against the files named.

| Path | What the skeleton reads | Does a sum over twigs give it exactly? | What is lost if a mean replaces the draws |
|---|---|---|---|
| Leaf into the light [code: `grow/deposit.rs`, `light/field.rs`] | leaf area at lattice nodes, in integer quanta, order-free | Yes for the area. The point moves by under half a unit when one deposit a unit replaces one a phytomer. | The cell-to-cell unevenness of leaf inside a crown. Light is `exp(-k L)`, convex in L, so even leaf reads darker than clumped leaf of the same area: a bias, not only lost variance [interpretation]. |
| Light read by a twig [code: `grow/cycle.rs`, `read_light`] | nothing; it sets the twig's own survival | A chord tip stands 0.2 to 2.3 mm from the true tip and flips at most 0.003 % of deaths [measured: COUNTING-PROBE.md]. | None at this accuracy. |
| Leaf for girth [code: `girth.rs`, `lay`] | each lateral hands its leaf sum to its bearer's node | Yes, to the bit for a leaf that lasts one year [measured: COUNTED-MEMBERS.md]. | Nothing in the mean. fn-340's thick trunk came from pipes entered into a mean, which a sum avoids. |
| Balance [code: `grow/cycle/passes.rs`, `working.rs`, `totals`] | each open child's surplus `max(0, light - cost)` added to its bearer | Yes but for float order. | `max(0, x)` is convex: the mean of surpluses is not the surplus of the mean. An expectation needs the distribution, not the mean. |
| Allotment [code: `working.rs`, `split`; `allocation.rs`] | lit presence by node; sizes `(v/p)^psi` | Yes in the bearer's own order. Dormant where `shade_size` is 0 (beech, spruce, birch); live on the oak's twig kinds. | On the oak the sizes read each twig's vigour. |
| Held open, retirement [code: `grow/cycle/retire.rs`] | one living lateral holds its bearer open | Yes: a count of living members. | The time a branch stays open is the maximum over its twigs' lives, an extreme, which a mean cannot give. |
| Tree height [code: `girth.rs`, `height`] | the highest tip, read by the oak's sapwood rows | A twig is never the highest point in any run recorded; nothing rules it out [measured as absence: COUNTED-MEMBERS.md]. | None expected. |
| Wake, relay | none on a closed kind [code: `grow/wake.rs`] | n/a | n/a |
| Keyed draws | survival, shedding, node counts, bud places, all a function of the key | Kept as they are by a record a member. | Everything an expectation was shown to lose (below). |

**What was tried.** Expectation in place of draws: fn-245 form (a) left the oak 14 to 17 % over in kept phytomers; fn-339 and fn-340 left the trunk 10 to 36 % thick, the leaf at 0.81 at 120 and a fifth fewer living tips [measured, quoted in COUNTING-PROPOSAL.md section 4]. A record a twig with its own draws: the tree holds to 0.03 % [measured: COUNTED-MEMBERS.md]. The three convex or extreme paths above (light, surplus, held open) are a sufficient reason for the first result [interpretation].

**Why the in-place member gained only 1.13 times.** It let go the phytomers, their layout and their wood, which were a seventh of a short's cost. It kept the twig's `Axis`, `Draws`, `Pencil` and working-set entry, and every pass still visited it. The unit's own decisions cost about 0.5 µs a unit against the 0.28 µs the paper had taken for a whole member-year [measured: COUNTED-MEMBERS.md section 4]. A flat record drops the axis records and the pass visits. It does not drop the keyed decisions, and those are now the larger part.

## 3. L1 on paper

**The oak at 40.** COUNTED-MEMBERS.md's estimate after its measurement, for twigs and shorts both carried as flat records: structure 0.12 s, the members' draws 0.11 s, their balance, allotment and light 0.03 s, so 0.26 s in the six passes [estimate there]. The settle with no twig built is 0.04 s [arithmetic there]. **Total about 0.30 s, 3.5 times.** Building every twig of the tree adds about 0.17 s and returns the settle to 0.25 s, which is L2's price for one whole tree [arithmetic there].

**The other trees, by the same method** [arithmetic and estimate here; none measured]. Structure is taken as the six passes times one less the members' share of `grow_unit` time, times 1.5 for a skeleton axis's greater cost; the member step as member-years times 0.5 µs; the settle by the skeleton's share of held phytomers.

| Tree | Today, s | Structure | Member step | Settle, twigs unbuilt | L1 total, s | Gain |
|---|---|---|---|---|---|---|
| Oak 40 | 1.06 | 0.12 | 0.14 | 0.04 | 0.30 | 3.5 |
| Oak 80 | 13.78 | 1.3 | 1.5 | 0.36 | 3.2 | 4.3 |
| Beech 40 | 0.76 | 0.22 | 0.07 | 0.05 | 0.34 | 2.2 |
| Spruce 40 | 5.80 | 2.5 | 0.67 | 0.57 | 3.7 | 1.6 |
| Telperion 82 | 20.42 | 6.1 | 2.1 | 0.75 | 8.9 | 2.3 |

- **The spruce gains least.** Its branchlet reaches 0.73 m and its spur is never a lateral, so neither is a member by the rule [measured: COUNTING-PROBE.md]. Counting kinds that leave a cell is COUNTING-PROPOSAL.md's open question 2.
- **Oak 120 and 300:** the inputs do not exist on the candidate [unknown]. By the oak at 80's gain, the 12 Nov build's 97 s at 120 would be about 23 s [estimate]. After counting, what an old oak holds is mostly the branch kind, which relays and is not closed [measured: PHASE5-CENSUS.md, 28.8 % at 120]. So the gain should fall with age, not rise [interpretation]. A 300-year oak at L1 under 20 s is not supported by anything on record.
- **The floor of this level.** The structure alone was 0.104 s on the oak at 40 on the older grower [measured: fn-340, quoted in COUNTING-PROPOSAL.md]. L1 cannot go under the skeleton's own unit-years.

**The smallest probe that confirms the time.** Feature-gated, no product change: from one real run of the oak at 40, write each member-year's inputs (key, kind, cycle, light, carried share) to a flat array; then time the existing decision (`advance`'s survival and `grow_unit`'s draws with a counter in place of each push) over that array on one thread. Expected 276,230 member-years at 0.4 to 0.5 µs, 0.11 to 0.14 s. **Kill over 0.20 s:** the decisions alone would then put L1 over 0.35 s on the oak. This probe gives the member step; the structure's 0.12 s stays an estimate until the flat record is built.

## 4. Neighbours' shade and L0

**Today the grower cannot.** `Light` carries an extinction and a sky and nothing else [code: `light.rs:32-45`]. Each year `Grower::read_light` builds the lattice from the tree's own leaves, `Field::quantised(&light, &self.leaves, tips, ..)` [code: `grow/cycle.rs:76-88`]. No argument, request field or preset row brings in leaf or shade from outside the tree.

**Where it would enter.** Two places, both small:

1. **As leaf:** points and areas appended to the list `quantised` takes. The lattice then spans them and sweeps them as its own. The box grows to hold the neighbours, and the sweep's cost follows the box's nodes. The lowest sky ring stands at 30 degrees [code: `light.rs:24`], so a neighbour shades from as far as 1.7 times the height it stands above the point.
2. **As a boundary condition:** each sky direction's optical depth where its ray enters the tree's own box, computed from the neighbours' envelopes in closed form. The light tests already hold a sphere of even leaf density along any ray to its closed form [code: `light.rs:10-13`, `light/tests.rs`]. The box does not grow. This is the cheaper entry [interpretation]; the sweep's code for a ray's starting depth was not read [unknown].

**What an envelope must carry a year:** the crown's top, its base, its radius (by a few azimuths if crowns are to lean away from each other) and its leaf area, so that a ray through it has a chord and a density. Four to twelve numbers a tree a year.

**Independence.** If the stand is solved once on envelopes and each tree then grows at L1 inside its neighbours' frozen envelopes, no tree's growth reads another's realised crown. Trees can then grow in any order on any core and a seed gives the same tree again. The price: a neighbour shades as its envelope, not as its grown crown [interpretation].

**How well a few numbers predict a grown crown.** Poorly, on the one record there is. Seeds 1001 and 1007 of the oak: leaf at 120 is 990 against 2,014 m²; trunk at 300 is 1.81 against 2.57 m [measured: OAK-DECADE-CENSUS.md, OAK-SAPWOOD-BY-SIZE.md]. Height, spread and crown base across twelve seeds at any age: [unknown]. An envelope computed from the species' rows and the age alone is a mean, and an individual stands up to about 1.4 times either side of it in leaf [arithmetic]. For shade that may be enough. For the tree the walker sees it is not: when the L1 tree replaces its L0 stand-in, a crown may change size by tens of percent, which breaks "a walk from base to hero pose shows no step" (ruling of 18 Sep 2026).

**So L0 has to be the same individual, coarser.** The form that follows [interpretation, not designed]: the same keyed draws for the top of the skeleton (trunk, limbs, boughs: 1.1 to 1.5 % of phytomers), with everything below carried as a law. One fact points to limb scale as the source of the spread: on the oak at 120, two faint limbs hold 3.01 M of the 3.35 M phytomers under faint tops [measured: PHASE5-CENSUS.md]. Against it: everything in section 2 says a law in place of draws biased the tree. At 300 m a 36 m oak is 30 px, 1.2 m a pixel, so a 36 % error on a 1.8 m trunk is half a pixel [arithmetic]. The tolerance L0 must meet is angular and is far looser than fn-245's 5 %. Whether an order-truncated tree with laws below meets it at the distance where it is swapped is [unknown] and is the route's deciding question.

## 5. Arrival arithmetic for a walk

**Assumptions, all the author's.** A tree enters a ring of radius R around a walker at `2 R v` square metres a second times the stand's density. Young stand: 200 trees a hectare (managed young stands run 500 to 1,500; an open woodland under 100). Old oak stand: 40 a hectare. Walking 1.5 m/s, running 5 m/s. One pixel at 1080p and a 60 degree view is about 1 mrad, so a 5 cm branch is a pixel wide at 50 m, a 30 cm limb at 300 m and a 5 mm twig at 5 m. Rings: L0 to 300 m, L1 inside 50 m, L2 inside 15 m.

| | Trees entering a second, walking | Running | Cost a tree | Cores, walking | Cores, running |
|---|---|---|---|---|---|
| Young stand, L1 at 300 m | 18 | 60 | 0.30 s | 5.4 | 18 |
| Young stand, L1 at 50 m | 3 | 10 | 0.30 s | 0.9 | 3 |
| Young stand, L2 at 15 m | 0.9 | 3 | about 0.17 s and the mesh | 0.15 and more | 0.5 and more |
| Young stand, L0 at 300 m | 18 | 60 | [unknown]; needs 5 ms or under for a tenth of a core | | |
| Old oaks, L1 at 50 m | 0.6 | 2 | 20 s or more [estimate] | 12 or more | 40 or more |

[arithmetic.]

- **Loading.** Inside 50 m stand about 157 young trees (0.785 ha): 47 core-seconds at L1, 6 s on eight cores. Inside 300 m stand about 5,650: L0 must cost about a millisecond a tree for a one-second load on eight cores [arithmetic].
- **Memory.** The grower holds 372 MB at its peak for the oak at 40 today [measured: COUNTED-MEMBERS.md]. A forest cannot keep a grower a tree. What a grown tree must keep for drawing, as skeleton and records: about 54,000 skeleton phytomers and about 100,000 member records, a few megabytes [estimate]; 157 trees are then about a gigabyte. The compact form does not exist yet [unknown].
- **The hard case, named.** An old-growth stand of 300-year oaks cannot be grown tree by tree at L1 as the walker arrives: twelve cores at walking pace, on an estimate that is itself optimistic. Three things could meet it, none evidenced: an L1 whose cost follows distance (the skeleton refined order by order as the walker nears, which needs the same question answered as L0); a tree grown once for its place and kept by the application on disk (not a prebaked model: the engine grew it; whether the ruling of 13 Oct allows it is the owner's); or growing ahead over minutes for a world whose trees are known before the walker moves.

## 6. Against the rulings

| Ruling | Step | Reading |
|---|---|---|
| Growth year by year is the product; a year is a state | L1, L2 | Held: every draw is the individual's, and pause equals grown-through is shown on the in-place member [measured]. |
| Counting allowed for "leafy shoots that cannot leave a cell" (AGENTS.md, 11 Nov) | L1 | Held for the oak and beech. The spruce's branchlet and the beech's shoot leave a cell; counting them needs the owner's word. |
| No per-species setting | L0 | An envelope or a law fitted per preset would break it. Any law below the truncation must be computed from the tree's own rows, at run time, for any point of the tree space. |
| Nothing prebaked; offline tables that ship are allowed (13 Oct) | L0 | A shipped table can only cover presets, not the continuous space, so it does not serve [interpretation]. A tree kept on disk by the application after the engine grew it is not covered by any ruling [unknown: the owner's]. |
| No artificial limit | all | No step caps a tree. A ring's radius is the consumer's choice of what to draw, not a cap on growth. |
| Levels of detail show no step (18 Sep) | L0 to L1, L1 to L2 | L1 to L2 holds if a twig is built from the record that grew it. L0 to L1 is at risk, as section 4 says. |
| No cull after growth (3 Oct) | L2 | Held: nothing grown is dropped; what a view builds is chosen by its pixels. |
| A tree grows under neighbours' shade "if it can" (14 Nov) | L0 | It cannot today; the entry is small (section 4). |
| No whole-tree impostor (fn-176's boundary, never ruled in the owner's words) | L0 | An L0 tree drawn as a card or a blob would cross it. An L0 tree drawn as its own top skeleton and leaf counts would not [interpretation]. |
| No forest benchmark now (14 Nov) | all | Every probe below runs on one tree. |

## 7. Probes, cheapest first

Each is read-only or behind a feature, on one tree, with its result derived before it runs.

1. **The spread, twelve seeds (read-only, minutes).** For the oak at 40 and 80, the beech and the spruce at 40, seeds 1001 to 1012: height, crown base, radius by eight azimuths, leaf, living limb and bough tips, each year. It answers what an envelope carries, how wide individuals stand around the mean, and whether leaf follows the count of living limbs. *Expected:* leaf spread near 1.4 times either side on the oak at 80, less at 40. *No kill bar:* it is the measurement sections 4 and 5 lack. If leaf at 80 is predicted within 15 % by the limbs and boughs alive at 40, limb scale carries the spread and L0 by truncation is worth designing; if not, the spread is made below limb scale and L0 is in doubt.
2. **The member step's time (feature-gated, an hour or two).** Section 3's flat-array replay. *Expected* 0.11 to 0.14 s. *Kill over 0.20 s.*
3. **Neighbours' shade as a boundary condition (feature-gated, a day).** One ellipsoid neighbour beside the oak at 40. *Expected:* the lattice pass under 1.2 times its 0.08 s; the crown's leaf on the shaded side falls by degree as the neighbour nears; with the neighbour at infinity the tree is today's to the bit. *Kill* if the pass doubles or the tree answers by a step.
4. **The flat record (a build, days).** Twigs and shorts as records, on the design of COUNTING-PROPOSAL.md with the corrections of COUNTED-MEMBERS.md section 2. *Expected* 0.26 s in the six passes on the oak at 40. *Pass at 0.33 s, kill over 0.45 s.* Twelve-seed medians within 5 %, pause and cores as today.
5. **Truncation (a build, days; only after 1 and 4).** The oak at 40 and 80 grown with keyed draws to the bough and a law below, against the same seed at L1. *Bar:* at the distance where a bough is one pixel, height, crown base and radius by azimuth each within one pixel on twelve seeds, and the trunk within 10 %. *Kill* otherwise.

**What would refute the route.**

- Probe 4 over its kill bar: L1 does not reach three times, and young forests need about three cores a walker in place of one.
- Probe 1 showing the spread is made below limb scale, or probe 5 failing: no coarse tree is the same individual. Then every tree a walker can see must be grown at L1, the young stand at 300 m needs five to eighteen cores, and old growth is out of reach in real time. That would be the reason the owner asked for, and it would be a measured one about this model's chance events, not a law of physics.

## What was not read or run

Nothing was run. Not read: the sweep's ray start (`light/field.rs`, `sweep`), the settle, the conversion and the foliage plan, `grow/advance.rs` and `grow/unit.rs` beyond what the two counting records cite, DISTANT-TREES.md past its first two sections, RELEASE-CHECKS.md and SPEED-ROUND-2.md beyond the figures quoted, HELD-VS-KEPT.md, CROWN-SPREAD.md. The oak at 120 and 300 have no census on the candidate. Section 3's table for trees other than the oak at 40, section 5's densities and rings, and every memory figure in section 5 are estimates.
