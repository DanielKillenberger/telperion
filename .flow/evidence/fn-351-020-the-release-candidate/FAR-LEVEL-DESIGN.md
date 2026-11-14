# The far level: one grower, a share of its laterals grown, 14 Nov 2026

By a Fable agent (a fork of the host), on paper. No code was changed. Nothing was run but one recut of the envelope probe's TSVs (section 2). Code was read at `.worktrees/cand` (`3f06c3be6`) and `grow/count.rs` at `.worktrees/member`.

**Tags.** [measured] a number in a named record. [code] read in source under `crates/telperion-space/src/`. [recut] computed here from `envelope/tree.tsv` and `envelope/limbs.tsv.gz`. [arithmetic] computed here from tagged inputs. [estimate] a guess, named as one. [unknown] not determined. [interpretation] the author's reading.

**Inputs.** FOREST-ROUTE.md (the route, its couplings, its arrival arithmetic). ENVELOPE-PROBE.md and its per-limb recut (branch `fn-351-envelope-probe`). MEMBER-STEP-TIME.md (branch `fn-351-member-step-time`): 276,230 member-years replayed equal to the real path, 0.099 s at the median, 359 ns each [measured].

## The design in short

- **The coarse tree is the same grower with a share of its small laterals grown.** At a node, a lateral of a kind the rule admits is grown if its lineage key falls in one share in `k` of the key space, and it then stands for `k`: its leaf into the light, its leaf for girth and its surplus are counted `k` times. The rest are not grown. `k = 1` is today's tree to the bit. I call `k` the *thinning*.
- **The top of the tree is never thinned.** Trunk, limbs and boughs are grown one by one with their own draws at every level. The envelope probe says the oak's individual is a handful of limbs (section 2), so the individual lives in what is always grown.
- **The individual is defined once, at one fixed thinning, and finer levels are grown under it.** Every tree is first grown at the engine's coarsest thinning. That run's top skeleton is the tree's. A finer level replays that skeleton and grows more of the laterals under it. Limbs cannot move between levels because they are the same records.
- **Why not a law.** A record that replaces a bough's subtree by a law is the expectation that failed three times (fn-245, fn-339, fn-340). A sample of real shoots with their real draws keeps every convex path a sum of real terms. This is what the 14 Nov finding implies for anything larger than a twig (section 1).

The host's candidate, "membership by degree", survives in changed form: the degree is a share of laterals grown, not a size of subtree turned into a record [interpretation].

## 1. A record for a bough's subtree, and why it is a sample

**What the parts above a subtree read from it** [code, through FOREST-ROUTE.md section 2]:

| Path | What must cross the cut | A law in its place | A one-in-`k` sample at weight `k` |
|---|---|---|---|
| Leaf into the light (`grow/deposit.rs`, `light/field.rs`) | leaf area by lattice node, each year | An even density reads darker than clumped leaf (`exp(-kL)` convex); biased | Unbiased in area a node. Clumpier than the truth, so it reads a little *brighter*; the size is [unknown] and is the first thing the probe measures |
| Leaf for girth (`girth.rs`, `lay`) | the leaf sum at the bearer's node, each year | fn-340's thick trunk came from a mean entered as pipes | A sum of real leaves times `k`: unbiased |
| Balance (`working.rs`, `totals`) | the sum of `max(0, light − cost)` over open children | The mean of surpluses is not the surplus of the mean | Each kept child's own surplus times `k`: unbiased |
| Allotment (`working.rs`, `split`; `allocation.rs`) | lit presence by node, sizes `(v/p)^psi` | needs every child's vigour | The kept children's own; the bearer's shares among its nodes keep their expectation |
| Held open (`grow/cycle/retire.rs`) | whether any lateral lives | an extreme; no mean gives it | **Biased:** a bearer whose only living laterals are ungrown closes early. Small where a bearer has many laterals, large where it has one or two |
| Tree height (`girth.rs`, `height`) | the highest tip | n/a | Unchanged: the top is never thinned |
| Relays, forks, wakes inside the subtree | none outside it, but they decide its size | A law would have to state each | Kept: every grown lateral runs its own stops, relays and wakes with its own keys |
| Keyed draws | everything | lost | Kept for what is grown |

**What breaks.** Two things, both named above. *Held open* is an extreme and a sample undercounts it. *The light* gets the right area in the wrong grain. Neither is fixable by a constant without fitting one, so each is measured and the design dies if either moves the tree (section 7).

**What the 14 Nov finding implies.** Per-member keyed draws held the tree to 0.03 % and expectations did not [measured: COUNTED-MEMBERS.md, COUNTING-PROPOSAL.md section 4]. A subtree record that is not made of draws is an expectation. So the only records this design admits above a twig are real axes at a weight [interpretation].

**Keys allow it.** An axis's `lineage` is "the hash of the bud's path from the root: the same bud under any settings at the same seed" [code: `structure.rs:118-120`]. A lateral's key does not depend on which siblings exist, so the laterals grown at `k = 8` are a subset of those grown at `k = 4`, and each has the same draws at both. Whether every draw inside `grow_unit` is free of sibling order (a shared counter, a running index) was not read to the end [unknown]; the member replay's equality on 276,230 member-years is evidence for twigs only.

**Which kinds may be thinned.** By table, never by name: a kind whose own states cannot carry it up the reference axis to a limb. `carriable` already states the strict form (bears nothing, relays nothing, sleeps nothing, has no successor) [code: `count.rs`, `.worktrees/member`]. The far level needs the looser form, a kind whose subtree can never reach above a stated share of the tree, and no such bound is stated in the species' rows today [unknown]. The oak's branch kind relays [measured: PHASE5-CENSUS.md]; whether a branch can become a bough by relay or succession decides whether it may be thinned and must be read in `species.rs` and `grow/stop.rs` before the slice [unknown].

## 2. How much of the oak sits under its leading limbs

**The TSVs hold leaf, not units.** `limbs.tsv.gz` gives each trunk lateral's reach and the leaf in its subtree every year; no file gives phytomers or unit-years by limb [unknown: needs a census by limb, a recut of nothing on record]. Leaf-years are the nearest proxy: FOREST-ROUTE.md section 1 shows time follows phytomers laid, and leafy shoots are 82 to 86 % of the oak's phytomers.

**Recut, oak, twelve seeds, every trunk lateral living at the age** [recut]:

| | At 40 | At 80 |
|---|---|---|
| Limbs carrying 90 % of the leaf, min / median / max | 11 / 16 / 19 | 5 / 7 / 11 |
| Share of all leaf-years to that age under those limbs | 0.66 / 0.71 / 0.78 | 0.82 / 0.86 / 0.90 |
| Leaf on trunk laterals over the tree's leaf | 1.00 | 1.00 |

- These counts take every limb living at the age. The host's recut (ENVELOPE-PROBE.md) took only limbs already living at the earlier age and reads 7 to 15 and 5 to 7.
- **Reading** [interpretation]: by 80 a median of seven limbs hold 86 % of everything the tree has ever spent on leaf. The top that is never thinned is small in count and holds nearly all the tree under it, so the cut between "always grown" and "thinned" must fall *inside* each leading limb, between its boughs and its branches, not between limbs.

## 3. Cost on paper

**Method** [arithmetic, on FOREST-ROUTE.md section 3's rows]. A tree's L1 time is structure + member step + settle. The member step is measured at 359 ns a member-year on the oak at 40, 0.099 s; the other trees' member steps are scaled by 0.099 / 0.14 from that table's 0.5 µs. The top (trunk, limbs, boughs) is taken as a tenth of the structure's time: 1.1 to 1.5 % of held phytomers [measured: PHASE5-CENSUS.md, 12 Nov build] at up to seven times a short axis's cost a cycle [measured: fn-245]. That tenth is an [estimate] and the weakest number here.

- **Cut-off A:** twigs and shorts thinned by `k`, the whole skeleton grown. Time = structure + member / k + settle.
- **Cut-off B:** everything under the boughs thinned by `k`. Time = structure × (0.1 + 0.9 / k) + member / k + settle × (0.1 + 0.9 / k).

| Tree | Today | L1 (`k = 1`) | A, `k = 8` | B, `k = 8` | B, `k = 32` |
|---|---|---|---|---|---|
| Oak 40 | 1.06 | 0.26 | 0.17 | 0.047 | 0.024 |
| Oak 80 | 13.78 | 2.7 | 1.8 | 0.48 | 0.25 |
| Beech 40 | 0.76 | 0.32 | 0.28 | 0.064 | 0.036 |
| Spruce 40 | 5.80 | 3.5 | 3.1 | 0.71 | 0.41 |

Seconds, one thread. Spruce and beech at cut-off B assume their branchlets and shoots may be thinned, which the present counting rule excludes and needs the owner's word (FOREST-ROUTE.md section 6).

- **Cut-off A does not carry the far level:** 1.8 s for the oak at 80. The gain has to come from the branch kind.
- **The floor is the top's own unit-years:** about 0.13 s on the oak at 80 [estimate]. No thinning goes under it.

**Arrival, at FOREST-ROUTE.md section 5's assumptions** (200 trees a hectare, walking 1.5 m/s, 18 trees a second entering 300 m, 3 a second entering 50 m) [arithmetic]:

| Stand | Far ring, B at `k = 32` | Near ring, `k = 1` | Cores, walking |
|---|---|---|---|
| Oaks of 40 | 18 × 0.024 = 0.43 | 3 × 0.26 = 0.78 | 1.2 |
| Oaks of 80 (at 100 a hectare: 9 and 1.5 a second) | 9 × 0.25 = 2.3 | 1.5 × 2.7 = 4.1 | 6.4 |
| Spruce of 40 | 18 × 0.41 = 7.4 | 3 × 3.5 = 10.5 | 18 |

- **Young broadleaf stands fit a desktop. Stands of 80-year oaks are at its edge. The spruce does not fit** at these costs, at either ring.
- **Loading:** 5,650 oaks of 40 inside 300 m at 0.024 s are 136 core-seconds, 17 s on eight cores; at 150 m, 4 s.
- A middle ring (`k = 8` between 50 and 150 m) adds its own regrow unless refinement only adds what is missing (section 4).

## 4. Refinement

**Regrown under a replayed top, not continued.** A thinned tree holds no history for the laterals it did not grow, so a finer level grows them from their birth year. What it does not regrow is the top: the coarsest run's trunk, limbs and boughs are kept with each phytomer's cycle [code: `Phytomer.cycle`], and a finer run lays them year by year from that record in place of drawing them.

**What guarantees the limbs stay.** They are not recomputed. A finer level's sums differ from the coarse run's by the sample's error, and that difference is never fed back into the top. The price is a small inconsistency: the trunk's girth is the coarse run's leaf, not the fine tree's. At a sample error of a few percent that is under a tenth of the trunk's radius [arithmetic]; visible only if the error is large, which the probe's bar excludes.

**Path independence.** The top comes from the one fixed coarsest thinning whichever way the walker came, so a tree seen first at 5 m is the tree seen first at 300 m. A tree needed close at once is still grown coarse first; the coarse run is a tenth or less of the fine one's cost (section 3).

**Can refinement grow only what is missing?** If the grown laterals' states at `k` stay valid at `k / 2`, refinement costs only the added half and the whole ladder costs L1 once. It holds only if their inputs do not change, and their light does change when their neighbours appear. Replayed exactly it would need the year's light for every year, which is not kept [code: `grow/cycle.rs`, `read_light` rebuilds the lattice a year]. So the plain form regrows each level in full under the replayed top, and the ladder costs the sum of its levels, about 1.3 times the last [arithmetic]. The cheaper form is [unknown].

**The visible difference, and its measure.** At 300 m a 20 m oak is about 20 px [arithmetic: 1 mrad a pixel]. Expected: the silhouette within a pixel, since every bough is where it was; the crown's density off by the sample's error in leaf. Measured headless, with the stills tool the film and the bark test already use: the same seed drawn at the thinning of a ring and at the next finer one, at the ring's boundary distance, compared as the bark test compares resolutions (mean and 95th percentile of the difference in code values over the crown's mask) and by the silhouette's area and bounding box in pixels. The bar is the present leaf fade's own measure between its levels [unknown: not read], so the far level is held to what the engine already accepts.

**What is drawn far away.** The top's wood and the grown laterals' leaf, each grown leaf drawn at `k` times its area. That is the leaf-thinning law DISTANT-TREES.md already applies at draw time, moved into growth [interpretation]. No card, no blob, no impostor.

## 5. Neighbours' shade

**Entry.** As FOREST-ROUTE.md section 4, the cheaper place: each sky direction's optical depth where its ray enters the tree's box. With coarse trees in hand, a neighbour is not an ellipsoid but its own coarse leaf: the deposits its coarsest run made that year, summed into a few numbers a neighbour (top, base, radius by azimuth, leaf), or kept as its coarse lattice [interpretation]. The sweep's ray start was not read [unknown].

**Does the order matter?** Yes, unless the stand is stepped by year. If tree A is grown to 40 and then B under A's final crown, B was shaded for 40 years by a crown that did not yet exist. The order-free form: every tree of a tile advances one year, each reading its neighbours' envelopes of the year before. A one-year lag makes the result independent of the order inside a year and of the number of cores.

**Tiles.** A neighbour shades from as far as 1.7 times its height above the point [code: `light.rs:24`], about 35 m for a 20 m stand. A tile's trees depend on a halo that wide, whose trees depend on theirs. Cut where the halo's trees are grown without their own neighbours, the result is a function of the tile grid and the seed only, so the same place gives the same trees again. The error of the cut (halo trees a little too large) is [unknown].

**Cost.** Stepping a tile by year means the coarse runs of a tile's trees are interleaved, not that they cost more: each year's envelope is a few sums over deposits already made [estimate]. A grower held open a tree for a tile is the memory cost, 372 MB a tree today at `k = 1` [measured: COUNTED-MEMBERS.md]; at the coarsest thinning [unknown].

**Shade only at the coarse level.** Finer levels replay the top and read the same neighbours' envelopes, so the stand is solved once.

## 6. Old growth, 120 to 300 years

**What the design gives.** The far ring: an old oak's cost at cut-off B is its top's unit-years plus a share of the rest. The oak at 120 took 97 s on the 12 Nov build [measured: PHASE5-CENSUS.md]; at L1 perhaps 23 s [estimate: FOREST-ROUTE.md]; at B, `k = 32`, by this file's formula about 2.5 to 3 s [arithmetic on an estimate]. For 300 years nothing on record supports a number [unknown].

**Where it still fails.**

- **The near ring.** A tree the walker stands under is `k = 1`: 20 s or more for an old oak. At 40 trees a hectare a walker meets a new tree within 15 m every 5.5 s [arithmetic], so four cores do nothing else, on an optimistic estimate.
- **The top grows with age.** Old wood is mostly the branch kind, 28.8 % of held phytomers at 120, and 57.9 % of held axes are retired placeholders [measured: PHASE5-CENSUS.md]. If the branch kind cannot be thinned (section 1), cut-off B does not exist for old trees and the far level's floor is tens of seconds.
- **Retrenchment is made of single events.** The oak's leaf falls from 1,174 to 603 m² between 150 and 300 [measured: OAK-DECADE-CENSUS.md]. If that is limbs dying, the top carries it. If it is many boughs closing because their last laterals died, it is the *held open* path, the one a sample biases.
- **Stepping a stand for 300 years** holds every tree's grower for the whole run.

**What could meet it, none evidenced** [interpretation]: growing ahead along the walker's heading; the application keeping a grown tree for its place (the owner's question in FOREST-ROUTE.md section 6); thinning by distance inside one tree, the far side of a crown coarser than the near.

## 7. The first build, as a probe

**The slice.** Behind a cargo feature, off by default, digests unmoved with it off. One request field, the thinning `k`, and nothing else:

1. At a bearer's node, a lateral of a `carriable` kind (the oak's twig and short: cut-off A's kinds, no new rule) is grown only if its lineage falls in one share in `k`; a grown one's leaf deposit, leaf for girth and surplus are multiplied by `k`. Its allotment, light, draws and death are its own.
2. No replayed top, no refinement, no neighbours, no drawing. One tree, one thread.

Cut-off A's kinds are chosen because the rule for them exists and is exact at `k = 1`. The slice tests the statistics of weighting, not the gain.

**Expected, derived first** [arithmetic]:

- Oak at 40, seed 1001: member-years fall from 276,230 to about 276,230 / k. At `k = 8` the six passes fall from 0.77 s by 7/8 of the members' share of them. With `grow_unit` 91 % members [measured: COUNTING-PROBE.md] and the other passes unsplit, between 0.25 and 0.45 s [estimate]; the member decisions alone are 0.099 s of it [measured], so the time is not the probe's point.
- A trunk lateral bears on the order of hundreds to thousands of twigs. A sample of one in eight of `n` independent twigs has a relative error near `sqrt(7 / n)`: 8 % at 1,000, 26 % at 100 [arithmetic]. Limbs compete, so some seeds' leading limbs may change.
- Twelve-seed medians of height, mean radius, leaf and trunk at 40 and 80: within 5 % of `k = 1` if the two biased paths are small.

**Pass.** At `k = 8`, on the oak at 40 and 80 and the beech at 40, twelve seeds: medians of height, mean radius, leaf and trunk within 5 % of `k = 1`; the spread across seeds (max over min of leaf) within 1.25 times that of `k = 1`; the count of limbs carrying 90 % of the leaf at 80 within one of `k = 1`'s median. At `k = 1` the feature gives today's digests.

**Kill.** Any median off by more than 10 %, or the leaf's spread across seeds more than 1.5 times `k = 1`'s, at `k = 8`. Then weighting biases this grower as expectations did, and the far level has no mechanism on this design. Between pass and kill: repeat at `k = 4` and report; the host decides.

**Second slice, only on a pass.** The same weighting on the branch kind (cut-off B), after the reading of whether a branch can become a bough. Its bars are the same medians plus the silhouette measure of section 4. This is the slice that carries the gain, and the one most likely to die.

**Who builds.** Opus, to this text. It must not decide: which kinds are thinned beyond `carriable`; how a weight enters any path this file does not name; any correction for brightness or for held-open; what `k` an application uses. Each of those returns to the host. The twelve-seed tables are read by the host; a sheet of `k = 1` beside `k = 8` on seeds 1001 and 1007 is viewed by the host before any verdict.

**What refutes the design.**

- The first slice's kill bar.
- The reading showing a branch can become a bough, with no bound in the rows on what a kind's subtree can reach: then nothing above a twig may be thinned by table, cut-off B needs a new sourced rule, and the far level is cut-off A's 1.8 s for the oak at 80.
- A draw inside `grow_unit` that depends on sibling order: then the sample at `k` is not a subset of the sample at `k / 2` and levels are different trees below the top.
- The headless measure showing a visible step at a ring's boundary with the top replayed.

## 8. Against the rulings

| Ruling (RULINGS.md) | Reading |
|---|---|
| Growth year by year is the product; a year is a state (13 Oct) | Held within a level: a thinned tree is grown year by year and pauses as today's. **Open:** the tree at year `y` is the same at every age asked for, but its fine form depends on the coarse run that defines its top. The owner's "same tree" was said of ages, not of levels; the design adds a second axis it was never ruled on |
| One grower, one pipeline (1 Nov, 5 Oct); a parameter changes the tree by degree, never a switch (docs/principles.md) | Held: `k` is a degree, `k = 1` is today's tree to the bit, and no second chain exists. **At risk:** the replayed top is a second way for a limb to come into being (laid from a record, not drawn). It must be the same code path fed a recorded draw, or it is a switch |
| Nothing per species, nothing hand tuned (3 Nov) | Held if thinned kinds are chosen by a rule over the rows. A constant correcting brightness or held-open would break it; the design has none and dies without one |
| No artificial limit (3 Nov) | Held: nothing caps growth. `k` and the rings are the consumer's |
| Leafy shoots may be counted (10 Nov); twigs as counts until near (14 Nov) | Covers twigs and shorts. **Not covered:** thinning the branch kind, the spruce's branchlet and the beech's shoot. Cut-off B needs the owner's word |
| Levels of detail show no step; the far draw is the near draw minus what the eye cannot resolve (18 Sep) | The design's aim, and its bar in section 4. A thinned tree is not strictly "the near tree minus": its kept leaves are drawn `k` times their area and its crown's density carries the sample's error |
| No cull after growth; growth decides where leaves are (3 Oct) | **In tension:** at `k > 1` growth did not decide where the ungrown leaves are; a grown leaf stands for them. Nothing grown is culled, but not everything is grown |
| Nothing prebaked (13 Oct) | Held: nothing ships. A kept top skeleton is the run's own state |
| Every tree an individual (14 Nov) | Held by construction: every tree has its own seed, top and draws at every distance |
| A tree grows under its neighbours' shade if it can (14 Nov) | Section 5; not in the first slice |
| No forest benchmark now (14 Nov) | Held: both slices are one tree |

## The alternatives, weighed

| | Cost | Same individual | Rulings |
|---|---|---|---|
| **A share of laterals grown, top replayed (chosen)** | 0.024 s oak 40, 0.25 s oak 80 far; the near ring is L1 [arithmetic on estimates] | By construction for the top; below it, the same shoots where grown | One mechanism by degree; needs the owner's word for kinds above a twig |
| **Grow in full once at low priority, keep the coarse result** | L1 for every tree in sight: 5.4 cores walking a young stand at 300 m, old growth out of reach [arithmetic: FOREST-ROUTE.md section 5] | Exact: the coarse tree is the fine tree with detail dropped | Cleanest of the three; no new statistics. Loses on cost alone. It is the fallback for worlds whose trees are known ahead, and the reference the chosen design is measured against |
| **A stand model whose envelope the tree is grown into** | Microseconds a tree far away | No: an envelope from species and age is a mean, and individuals stand 1.2 to 3.5 times apart in leaf [measured: ENVELOPE-PROBE.md]. Growing a tree to fit its envelope needs a force that is not botany | A law per species breaks "nothing per species"; a force toward an envelope is a hand rule and an artificial limit. Kept only as the *form* of neighbours' shade, computed from coarse trees, never as a tree |
| **A subtree turned into a record under a law** (the host's candidate as first stated) | Lowest of all | Only if the law is unbiased, and three attempts were not | The law is a second way of building a bough's subtree |

## Not settled on paper

- The size of the two biases: brightness from clumped deposits, and bearers closing early. Only the first slice gives them.
- Whether any kind above a twig may be thinned: whether a branch can become a bough, and whether the rows bound a kind's subtree. A reading of `species.rs`, `grow/stop.rs` and the oak's rows, an hour.
- Whether every draw is free of sibling order.
- The top's share of the structure's time (taken as a tenth), and with it every number in section 3's cut-off B columns.
- The cost of anything at 120 to 300 years.
- Whether the owner's "same tree" allows a tree whose fine form is conditioned on its coarse run.
