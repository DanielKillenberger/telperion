# The small shoot as a flat record, stage A: result, 19 Nov 2026

This was built by a dispatched Opus worker to `FLAT-SHOOT-DESIGN.md`, sections 2 to 4 and section 8 (stage A, scope one), between 18 Nov 23:55 and 19 Nov 00:20. Branch `fn-351-flat-shoot` in `.worktrees/flat`, local only. Commits `905e28386` (the build and its tests), `d567a8138` (the timed mode and the member pass's seconds) and `d10abe2d3` (the summary script and the member kinds' rows).

**Tags.** [measured]: a run, with its raw output under `raw/flat/first/` in `.worktrees/flat`. [code]: read in source. [arithmetic]: computed here. [unknown]: not determined.

## In short

- **Instruction bar: killed.** Growth and settle with no member built, on/off = **0.545** (3.813e9 against 7.000e9) [measured]. That is over the 0.50 kill bar, so building stopped there and the on run was profiled (section 3). Measured with the tree's digest left in, the same pair reads 0.469.
- **The denominator question.** The design's expected 0.30 rests on R4's `plain` base of 15.285e9. That base appears to include the example's digest formatting of every phytomer: the off run here is 15.405e9 with the digest and 7.000e9 without. Against a base without the digest, R4's own lean projection is about 0.31 [arithmetic: 0.33e9 + 0.26 x 7.0e9]. The measured 0.545 is above even that.
- **Tree bar: met.** Over twelve seeds of the oak at 40 with every member built, every median moves by 0.27% or less, against a 5% bar.
- **Determinism: met.** One seed gives one tree. A pause at 20 grown on to 40 equals the tree grown at once. One core and four give one tree.
- **Switch off: met.** The oak at 40, seed 1001 keeps digest `8411091564324910132` in the same binary that has the feature on. `catalogue_identity` passes (5 of 5), and so does `count_tests` (3 of 3).

## 1. What was built, against the design's table

The switch is `Paused::flat(build)`, behind the cargo feature `flat-shoot` (also in telperion-core). It is off unless called; every hook is guarded at run time, so one binary runs both sides of the A/B. The code lives in `crates/telperion-space/src/grow/flat.rs` (the record and the kinds), `flat/step.rs` (Units), `flat/passes.rs` (open, balance, allot), `flat/light.rs` (frame, deposit, shade, wood), `flat/build.rs` (the settle), `cycle/working/flat.rs` (the split) and `cycle/retire_flat.rs` (Stand).

| Design line | Built |
|---|---|
| Class (section 8, item 1) | `flat::kinds`: `count::carriable`, and `reach_bound` at most `light::CELL`, with the kind's own lifetime from `lasting` as the horizon. The result is the oak 14, the beech 14, the birch 14 and the spruce 12 [measured]. |
| Record (section 3; section 8, item 2) | `Member`: lineage (key onto the pre-turn kind), PA, slot, whorl, birth, node, birth presence `made`, base, heading and side, `base_scale` apart from `made`, running, rank, light, size, memory, kept, spent, end, failed. Per unit it holds `presence::Unit` (survive, persist, share, size), the shade size and the whole leaf, plus the chord tip, `[T, S]`, open_to and the year's leaf. It has no `Axis`, `Draws`, `Pencil`, phytomers or working-set entry. |
| Birth | In `grow_unit`, a lateral of a member kind is pushed as a record onto its bearer's list in the share (`Shoot::born`) and merged in apex order. |
| Balance | The bearer's totals take each living member's surplus `max(0, q - c)`, with its light at its base and its height at its base. After the walk, each member either inherits its bearer's shed, or decides by `contract::shed::balance` with its keyed `SHED` draw and its bearer's kept share. |
| Allot (section 8, items 5 and 6) | A living member's lit presence always enters its bearer's `sub` and the split at its node, with the axis children first and then the members in list order (`share_flat`, the arithmetic of `share`). Its size comes from the PA normaliser; where `shade_size` is 0 its size is 1 and it is left out of the sums. |
| Units | The one `advance`, `stop` and `move_on`, on a scratch home that borrows the record's unit lists, with no copy. `grow_unit` takes a lean branch (`grow_lean`): node presences and `laid` only, with no place, bud or order draw. The unit is then sized by `draw::size_node`, which `size_unit` now also calls, and summed into its leaf and chord. |
| Sketch | Nothing is laid. Members made this cycle are framed from their bearer's laid node (`geometry::frame_lateral`, which wraps `lateral`), and their `base_scale` is taken as `draw::pencil` takes it. |
| Deposit | One deposit at the base, of the leaf of every unit by its age (`Member::leaf_in`), whenever the member stood open that cycle. |
| Shade | Light is read at the base, from the same field the living tips read. |
| Wood | The year's leaf is handed in at the bearer's node (`girth::lay_with`). The member's own base `[T, S]` takes `ring` under that leaf, at the tree's height that year. |
| Height (section 8, item 4) | The tree's height reads every held member's chord tip. The yearly heights are kept for the build's wood replay. |
| Open and retire (section 8, item 3) | A living member holds its bearer open. A closed subtree's evaluation counts each member's presence-weighted `Living` as a `Stand`. An ended member on an open bearer becomes a `Stand` once `faded` gives none, and its list keeps its order. Let-go and compaction move the members with their bearers. |
| Settle, unbuilt | Every held member stands on its bearer, a living one at its apex's living share, through the settle's `shed_past` stands. |
| Settle, built | On the settle's copy, each member becomes an ordinary axis after the axes: `Shoot::regrow` grows its nodes again from its key, `size_node` gives the scales, and `count::wood` replays its wood. |
| Tests | `grow::flat::tests`: one seed twice gives one tree, a pause at 20 grown on to 40 equals the tree grown at once, one core and four give one tree, and the oak's members are its short alone. All pass. |

## 2. The bars

### Instructions: growth and settle with no member built (oak at 40, seed 1001, one thread, same binary)

| | Off | On (`flat`) | On/off | Bar |
|---|---|---|---|---|
| User-space instructions, digest excluded (`MEMBERS_TIMED`) | 6.9999e9 | 3.8129e9 | **0.545** | Pass at 0.36 or under, kill over 0.50: **killed** |
| The same pair with the digest in (the first A/B) | 15.405e9 | 7.230e9 | 0.469 | |
| Fixed process cost (oak at age 1) | 0.067e9 | | | |

The five repeats differ by under 15,000 instructions [measured].

### Seconds, medians of five pairs [measured]

| | Units | Sketch | Balance | ShadeField | Wood | Allot | Six | Settle | Six + settle |
|---|---|---|---|---|---|---|---|---|---|
| Off | 0.178 | 0.175 | 0.134 | 0.052 | 0.069 | 0.025 | 0.634 | 0.215 | 0.849 |
| On | 0.117 | 0.069 | 0.042 | 0.038 | 0.024 | 0.028 | 0.316 | 0.107 | 0.423 |

Inside the on run's Units, the members' own pass takes 0.052 s: 233,905 member-years at 222 ns each, against the replay's lean unit at 141 ns. The axes' units take the other 0.065 s. The design expected about 0.32 s against 1.06 s; the measurement is 0.423 s against 0.849 s.

### The tree: oak at 40, seeds 1001 to 1012, every member built at the settle [measured]

| Median | Off | On | Change | Worst single seed |
|---|---|---|---|---|
| Height | 10.5921 m | 10.5877 m | -0.041% | 0.063% |
| Spread | 9.0642 m | 9.0594 m | -0.053% | 8.091% (seed 1005) |
| Trunk diameter at 1.3 m | 0.38716 m | 0.38704 m | -0.032% | 0.087% |
| The year's leaf | 182.359 m² | 182.231 m² | -0.070% | 0.179% |
| Living tips | 46,352 | 46,332 | -0.044% | 0.215% |
| Kept phytomers | 505,004 | 503,624 | -0.273% | 0.329% |

**Bar (5%, kill 10%): met** on every median. Spread is a difference of extreme points, which is why one seed can move by 8% while its median does not.

### Beech, spruce and birch at 40, seeds 1001 to 1003 (no bar) [measured]

| | Instructions on/off (each seed) | Six passes off to on, s (s1001) | Settle off to on, s | Largest median change |
|---|---|---|---|---|
| Beech | 0.478, 0.475, 0.478 | 0.313 to 0.134 | 0.165 to 0.055 | phytomers -0.141% |
| Spruce | 0.464, 0.462, 0.462 | 3.639 to 1.905 | 0.997 to 0.392 | tips +0.014% |
| Birch | 0.516, 0.515, 0.520 | 0.791 to 0.351 | 0.241 to 0.107 | leaf -0.052% |

On the spruce, 1,339,237 member-years take 0.299 s in the members' pass (223 ns each).

### Determinism and the switch off

- One seed twice, a pause at 20 grown on to 40, and one core against four, all on the oak: **met** (`cargo test --profile ci -p telperion-space --lib grow::flat`, 4 passed).
- Switch off: the digest is `8411091564324910132` [measured]. `catalogue_identity` passed 5 of 5 and `count_tests` 3 of 3. **Met.**

## 3. Where the on run's instructions are

This is a sampled profile of the on run with the digest excluded: 2,370 samples, against 4,582 for the off run (`raw/flat/first/sample-timed-*.tsv`). Each sample is matched to the first category whose frames it touches (inline chain only, not the callers).

| Category | On, share | On, samples | Off, samples |
|---|---|---|---|
| The axes' layout and sag (`geometry::`, `sag::`, trig) | 24.7% | 585 | 1,251 |
| Unit decisions (`grow_unit`, `advance`, `shaded`, `node_presences`, presences) | 14.2% | 337 | 458 |
| Allocator and copies | 13.3% | 315 | 811 |
| Member records' own code (`flat::`, `split_flat`, list scans, `retain`) | 8.3% | 197 | about 0 |
| Light (field, grid, sweep) | 6.7% | 159 | 247 |
| Balance and allotment | 6.4% | 152 | 275 |
| Wood | 3.0% | 71 | 302 |
| Settle (assign, fades, place) | 2.4% | 57 | 225 |
| Other (unmapped, the rest) | 19.6% | 464 | 948 |

What the profile and the passes say:

- **The axes that remain cost about twice their node share.** They hold 26% of the nodes laid (the twig, kind 13, and the structure), yet keep 0.36 of the off run's Units time once the members' pass is taken out, 0.39 of its Sketch and 0.47 of its layout samples. R4 assumed that today's instructions scale with nodes laid, and marked that assumption [unknown]. It does not hold: a structural axis's layout and its share of the light sweep cost more per node than a short's.
- **Fixed costs.** The light sweep and the settle shrink less than the nodes do: ShadeField falls only to 0.73 of the off run, the settle to 0.50.
- **The member machinery** is 8.3% of the samples: the per-year scans over every member's list in open, frame, deposit, the vigour reset, `stand_members`' `retain`, and `split_flat`. The member Units pass runs at 222 ns a member-year, not 141 ns. Allot is the one pass that grows (0.025 to 0.028 s).
- **What is left is scope two's target.** The oak's twig keeps its axes, and the design's section 7 already names it as the next 22% of nodes.

## 4. Deviations, and the reading taken for each

1. **The member list is a grower column**, `Grower::members: Vec<Vec<Member>>` indexed by bearer, not a field on `Axis`. This keeps the switch-off `Structure`, its Debug text and its digest untouched.
2. **The normaliser's order.** Section 8, item 6 asks for members counted in the same order the split takes them. Built: the axes' preorder blocks exactly as today, then every sized member after them (bearers in working-set order, each list in its own order). This is a fixed order at any core count and moves only the f32 summation order.
3. **The bearer's totals** add its members' surpluses after its own terms and before its axis children, not at the node. Again only the f32 order changes.
4. **The height reads every held member's chord tip**, living or ended, as `count.rs` did.
5. **Not built: section 8, item 7** (the unbuilt members' wood and foliage carried to the bearer's node through sag's `Borne` load). In the unbuilt settle a bearer therefore sags without its members' load. The look of that settle was not checked, and the extra time is [unknown]. Building stopped at the kill bar before this item.
6. **Not built: section 8, item 8** (the lean unit's table-indexed cache, and no sleeping vector). It is an optional saving; the lean unit uses `Shoot::node_wood` as it is.
7. **A member's base section** is established from its first lean node in index order, not from the node the order draw would put first. It is used only for the record's own `[T, S]`; the build replays the wood from the regrown nodes.
8. **A member never reads the ground** (`rests` is false: it has no layer). This changes what a shoot's life reads on one tree only, the birch, whose member kind 14 has `ground_hazard` 1. The birch's medians move by at most 0.052%. This is question 3 below.
9. **The members of a cycle grow before its axes' units** (the order is free, since none reads the other), and members made in a cycle first grow in the next, as a lateral does.
10. **`rules.grown` leaves the members' nodes out.** They are counted apart: `member_nodes` is 674,075 on the oak at 40, seed 1001, against the replay's 675,237 T nodes. The member-years are 233,905, against the replay's 233,897 barren T records.
11. **Living tips are read from the grower** (living apexes plus living members), not from the settled structure, whose living field is private.
12. **Feature gates.** The `cfg(any(test, feature = "counting-probe"))` items in `closed_form`, `cores`, `lineage` and `dormant` also compile under `flat-shoot`, for `reach_bound`. They are items, not hooks, and change nothing at run time.
13. **File sizes.** `grow.rs` is now 487 lines and `cycle/paused.rs` 473; they were 453 and 429 on the base. `cycle/retire.rs` is 402.

## 5. Commands

- Build: `flat.sh` runs `telperion-heavy 8 --threads 8 -- cargo build --profile ci -p telperion-core --features flat-shoot --example members`.
- Tree rows: `flat.sh first "<preset>:40:<seed>:<off|flat|flat-built> ..."`, then `python3 flat_summary.py raw/flat/first/<preset>-40-*.txt`.
- A/B: `flat-ab.sh first <preset> 40 <seed> <pairs>`, one thread, with `MEMBERS_TIMED=1` (growth and settle only), under `count.py`.
- Profile: `MEMBERS_TIMED=1 python3 sample.py <out.tsv> members-bin oregon-white-oak 40 1001 flat`.
- Tests: `cargo test --profile ci -p telperion-space --lib grow::flat`, `cargo test --profile ci -p telperion-core --test catalogue_identity` and `cargo test --profile ci -p telperion-space count_tests`. The whole gate was not run.
- The scripts are `flat.sh`, `flat-ab.sh` and `flat_summary.py` in `.worktrees/flat/.flow/evidence/fn-351-020-the-release-candidate/`.

## 6. Questions for the host

1. **Which base does the instruction bar read?** Measured without the digest, the ratio is 0.545 (killed). With the digest it is 0.469, and the R4 base the 0.30 came from appears to carry the digest. Is the kill bar to be read against the growth and settle alone, as written? If so, the expectation it was set against was about half the size it seemed.
2. **The remaining axes cost twice their node share.** Is scope two (the twig as a record that holds records) still the next step, given that per-node cost and not node count is what remained?
3. **The birch's member kind reads a ground hazard.** Should a member read the ground at its base, at its chord tip, or not at all? Today it reads none, which changes the birch's law.
4. **Section 8, item 7, the sag load of unbuilt members,** is not built. Is it wanted before any further timing?
5. **The normaliser's member order** (deviation 2): is "after all axes" acceptable, or should members be interleaved at their nodes in the preorder?

## 7. Friction

One entry in this directory's `FRICTION.md`, 19 Nov 00:13: the digest inside the instruction count.

---

# Stage B, 19 Nov 2026, 00:22 to 01:11

This part was built by the same worker after the host's rulings on stage A's five questions, and after the code review (`FLAT-SHOOT-CODE-REVIEW.md`). Same branch, local only. Commits:
- `4345e9dbd`: the review fixes, the ground read, the unbuilt settle's load, the straight members.
- `138e3d262`: the core's field-only path and the field test.
- `61e0c6e06`: the example's modes and the settled measures.
- `a163bc983`: the drawn units in one list, and the split script.
- `67df36815`: the Wasm feature, and the site and thread scripts.
- `2fa4d3b92`: the site-call summary script.

## B1. What was built

**The settle's modes.** `Paused::flat(Flat::Built | Unbuilt | Straight)` replaces `flat(bool)`. With a mode other than `Built`, the settle reads the members from the grower's own records, with no copy of their histories (`flat/held.rs`). It takes each member's `Stand` (its presence-weighted `Living`), and a shot: its bearer's index, its node, its heading and side in the frame of that node as it was framed, and per unit the laid length, the last node's scale and the first node's key.

**(a) Section 8, item 7: the sag load of members not built.** On the placed, unbent tree, each shot is drawn straight from its bearer's settled node, along its heading turned by that node's settled frame:
- **Its load.** Each unit weighs as sag weighs a phytomer, `length (r^2 + leaves^2)` at its middle, with `leaves = established(form, scale)`. The sum reaches the bearer's node as a `sag::Borne` (`sag::levers_borne`, which is `levers` plus the borne loads), so the tree's lay with levers carries it.
- **Its fade.** A shot whose fade at the age is none is left out. Otherwise it is drawn at `min(bearer's applied share, its own fade)`, and its scale is scaled by that share over the bearer's.
- **Its radius.** The record's base section at that share, tapered linearly to the primary radius of its last unit's scale.
- The bearer is found by the settle's own old-to-kept index (`shed::Shed::index`, now returned). Lineage would not do: a relay carries its axis's lineage.

**(b) Section 9: the field alone.** With the core's `flat-shoot` feature, a request for the field alone (no wood, curve, leaves or structure) grows through `telperion_space::grow_flat(.., Flat::Straight)` (`pipeline::build` → `flat_for`, `GrowInput::flat`). That settle builds no member, carries their loads, and after sag writes each shot into the settled `Structure` as a straight lateral of its bearer, one phytomer a unit:
- Each node's tip is at the unit's end.
- Its radius is the taper's.
- Its key is the unit's first node's key, and its cycle is the unit's.
- Its scale is the one whose `internode x scale x internode_factor(key)` is the unit's laid length, so the conversion lays the unit's grown wood.

The conversion, the plan, the clothing and the field are unchanged and read these axes as they read any. This is the design's "the conversion writes each member" done one step earlier, in the settled structure. No stage is copied.

**Section 9's open point, answered by reading `pipeline/space.rs`.** None of the three differ between phytomers of one unit, so that part went ahead:
- The cluster mark is per axis (`telperion_space::cluster(.., axis.lineage)`, pushed for every node of the axis).
- The bloom row is per axis, at its last drawn node (`rows[axis.pa].flowering`).
- `leafing` and unfolding read only the phytomer's cycle (`unfolding.kept(retention, age, p.cycle)`), and every phytomer of a unit shares it.

**(c) Every other request** grows as before, on the ordinary grower. This is the reading that changes nothing, taken because the ruling says "do not change that path". Note that with the feature on, a mesh is not built from members at all, not even built ones.

**Ruling 3, the ground.** A member that has grown a unit rests when its chord tip's z, as f32, is at or below 0. That is `Layer::rests`' rule on its tip, and the scratch home reads it through `Lean::rests`.

**The review's points, as asked:**
- **(a) Three instruction reductions that keep the tree.**
  - The vigour reset is fused into `light_members`.
  - The lean unit's node wood is a table indexed by `PA x ZONES + zone`, stamped by cycle, with no sleeping list copied (`Shoot::lean_wood`).
  - The unbuilt settle reads stands and shots from the records. `settled_copy` no longer clones members, and only `Flat::Built` clones them.
  - The built tree's digest is unchanged by all three (`12857124372672951136`, oak 40/1001, as at stage A).
- **(b) Finding 3.** A member on a closed, kept bearer now becomes a `Stand` when `faded` gives none; only a bearer let go skips it. `stand_members` runs after the `keep_all` return. On the oak at 40/1001 the held records fall from 51,703 to 49,686, while member-years (233,905) and the built tree stay the same.
- **(c) Finding 5.**
  - The four-core tests assert `cores::pool() >= 4` and are run with `RAYON_NUM_THREADS=4`.
  - The pause test begins from a request for 20, settles there, grows on to 40, and is held to the tree from a request for 40. The growers' digests carry the first age asked, so the trees are compared, not the digests.
  - New: `straight_members_are_one_tree_at_any_cores`.
- **(d) Finding 2.** Each unit's leaf is stored unkept (`light::leaf_area`), so `leaf_in` keeps it by age once. The test `a_members_leaf_is_kept_by_its_age_once` checks it at `leaf_years` 0.5.
- **Tests.** `cargo test --profile ci -p telperion-space --lib grow::flat` with `RAYON_NUM_THREADS=4`: 6 passed, 1 ignored (the kinds' rows).
- **Not done.** The same review's `Retiring::Never` independence holds now that members wait for `keep_all`; no test of it was added.

**Wasm.**
- The binding gains `flat-shoot = ["telperion-core/flat-shoot"]`.
- `scripts/build-wasm.mjs` passes `--features $TELPERION_WASM_FEATURES` where that is set, and nothing otherwise.
- The package's public surface is unchanged: the same entry, request and output. The on build only grows a field request differently.

## B2. The bars

### 1. The field (36 cells a side, one frame over every tree compared) [measured]

Command: `FLAT_FIELD="<preset>:40:<seed> ..." cargo test --profile ci -p telperion-core --features flat-shoot --lib flat_field -- --ignored --nocapture` (`pipeline/flat_field_tests.rs`). The frame is taken over the bounds of the straight, built, off and memberless trees. "Built" is the same flat grower with every member built. "Off" is today's grower.

| Tree | Leaves, straight against built (bar 1%) | Foliage flags differing (bar 3%) | Wood flags differing | Against off: leaves, foliage, wood |
|---|---|---|---|---|
| Oak 40, seed 1001 | 52,511 against 39,145: **+34.1%, missed** | 50 of 3,875, 1.29%: **met** | 22 of 3,853, 0.57% | +33.8%; 275 of 3,962 (6.94%); 192 of 3,937 (4.88%) |
| Spruce 40, seed 1 | 3,465,901 against 3,484,995: -0.55% | 2 of 3,129, 0.06% | 5 of 2,967, 0.17% | -0.55%; 0.06%; 0.17% |
| Birch 40, seed 1 | 76,031 against 76,109: -0.10% | 1 of 2,290, 0.04% | 0 of 2,424 | -0.15%; 0.09%; 0 |

The built tree against off on the oak: leaves -0.27%; foliage flags 6.36%, wood flags 4.63% (the members' small changes to the scaffold move cells).

**Why the oak's leaves miss** [measured, with the reading tagged]:

| Oak 40/1001 | Straight | Built |
|---|---|---|
| Grown wood | 2,681 m | 2,688 m |
| Bearing runs | 32,780 | 32,596 |
| Wood in bearing runs | 771.5 m | 607.0 m |
| Wood thicker than the plan's slender bound | 1,910 m | 2,081 m |
| Kept stations | 52,511 | 39,145 |

- The tree with no member drawn has 13,708 kept stations and 1,558 m of thick wood. So the members' own stations are 38,803 straight against 25,437 built, on the same 952 to 959 m of wood.
- The record's base section matches the built shoot's base section: median ratio 1.000 over 29,343 grown members [measured].
- A taper-free experiment (every node at the base radius) moved nothing (53,128 stations).
- **The reading [inferred from these counts, `plan.rs` `bearing_of`].** A node bears leaves if it is a twig (no child) or within the slender girth. The oak's short is thicker than slender, so built, only its last phytomer (a twig) bears. Drawn a node a unit, its whole last unit is that twig node and bears.
- The spruce's short is slender and the birch's is a clustered short, so both agree.
- So section 9's "the plan then counts ... by its own rules" counts differently on a node a unit wherever a short is thicker than slender. Changing that is a change to what the field counts (section 6). Not done: question B-1.

### 2. The site's call in Wasm [measured]

`flat-site.sh b` runs `build(family, { field: { n: 36 } })` warm, five builds after a discarded one (three for telperion and laurelin). Each line is the median ms of the warm builds; the feature is off (`dist-off`) or on (`dist-on`), with the same package source otherwise. The 0.1.4 column is RELEASE-CHECKS.md's table under "0.1.4", not rerun; it was measured at 0.1.4's own ages and field, so its column is context, not a like-for-like pair. "Plan" and "Field" are the core's stage timers. The wood and the leaves are zero in every row: the call builds neither. Load is the one-minute average at the start and the end of each pair.

| Preset | Seed | Wall off | Wall on | On/off | Growth off | Growth on | Plan off / on | Field off / on | Load | 0.1.4 | On / 0.1.4 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|---|--:|--:|
| oregon-white-oak | 1 | 1,083.9 | 597.9 | 0.552 | 978.0 | 530.2 | 18.4 / 10.8 | 75.4 / 49.1 | 0.86 to 0.97 | 147 | 4.1 |
| oregon-white-oak | 1234 | 2,033.1 | 1,229.4 | 0.605 | 1,848.0 | 1,109.9 | 40.5 / 24.9 | 136.2 / 90.1 | 0.95 to 0.97 | 154 | 8.0 |
| oregon-white-oak | 5678 | 1,513.8 | 871.1 | 0.575 | 1,376.9 | 780.0 | 30.3 / 17.8 | 102.1 / 68.7 | 0.96 to 1.05 | 202 | 4.3 |
| norway-spruce | 1 | 5,198.0 | 2,927.6 | 0.563 | 4,464.5 | 2,384.5 | 230.3 / 195.4 | 495.5 / 340.7 | 1.05 to 1.15 | 134 | 21.8 |
| norway-spruce | 1234 | 5,513.6 | 3,099.9 | 0.562 | 4,771.4 | 2,554.7 | 237.9 / 198.4 | 493.1 / 339.9 | 1.03 to 1.11 | 131 | 23.7 |
| norway-spruce | 5678 | 5,261.9 | 2,965.2 | 0.564 | 4,548.7 | 2,444.9 | 230.2 / 188.8 | 474.0 / 327.9 | 1.37 to 1.13 | 139 | 21.3 |
| silver-birch | 1 | 784.0 | 423.9 | 0.541 | 705.5 | 366.2 | 11.0 / 9.4 | 55.5 / 42.4 | 1.13 to 1.09 | 174 | 2.4 |
| silver-birch | 1234 | 1,067.7 | 543.7 | 0.509 | 986.1 | 481.8 | 13.2 / 10.7 | 59.9 / 45.2 | 1.12 to 1.09 | 239 | 2.3 |
| silver-birch | 5678 | 614.6 | 326.7 | 0.532 | 565.0 | 286.9 | 7.1 / 6.1 | 38.0 / 28.9 | 1.11 to 1.09 | 249 | 1.3 |
| ordinary | 1 | 311.5 | 282.9 | 0.908 | 275.9 | 248.7 | 2.6 / 2.5 | 23.0 / 21.7 | 1.09 to 1.07 | 66 | 4.3 |
| ordinary | 1234 | 385.8 | 343.0 | 0.889 | 346.8 | 308.4 | 3.2 / 3.0 | 28.6 / 26.9 | 1.08 to 1.06 | 55 | 6.2 |
| ordinary | 5678 | 315.4 | 297.7 | 0.944 | 285.1 | 263.9 | 2.5 / 2.5 | 22.3 / 21.3 | 1.07 to 0.93 | 61 | 4.9 |
| european-beech | 1 | 887.5 | 405.7 | 0.457 | 771.9 | 331.1 | 17.9 / 9.9 | 91.8 / 55.7 | 1.14 to 1.25 | none | nan |
| european-beech | 1234 | 544.3 | 251.3 | 0.462 | 473.2 | 201.2 | 8.5 / 5.6 | 56.3 / 36.3 | 1.13 to 1.23 | none | nan |
| european-beech | 5678 | 739.9 | 317.5 | 0.429 | 656.9 | 268.1 | 11.5 / 6.3 | 64.2 / 37.5 | 1.28 to 1.23 | none | nan |
| date-palm | 1 | 33.3 | 29.4 | 0.881 | 6.7 | 5.7 | 1.6 / 1.1 | 12.1 / 10.4 | 1.23 to 1.21 | 5.1 | 5.8 |
| date-palm | 1234 | 22.6 | 22.5 | 0.997 | 6.6 | 8.3 | 1.1 / 1.1 | 9.6 / 9.6 | 1.23 to 1.21 | 5.2 | 4.3 |
| date-palm | 5678 | 18.6 | 19.2 | 1.029 | 3.8 | 3.9 | 1.1 / 1.1 | 9.8 / 9.7 | 1.23 to 1.21 | 5.0 | 3.8 |
| telperion | 1 | 18,556.5 | 10,422.8 | 0.562 | 17,597.4 | 9,777.4 | 189.7 / 139.9 | 762.8 / 488.1 | 1.21 to 1.30 | 470 | 22.2 |
| telperion | 1234 | 15,552.7 | 8,769.2 | 0.564 | 14,668.9 | 8,165.0 | 173.5 / 130.2 | 698.5 / 464.0 | 0.93 to 1.14 | 525 | 16.7 |
| telperion | 5678 | 13,175.8 | 7,701.8 | 0.585 | 12,451.0 | 7,191.9 | 141.8 / 104.9 | 573.7 / 383.1 | 1.05 to 1.30 | 154 | 50.0 |
| laurelin | 1 | 16,729.3 | 9,528.8 | 0.570 | 15,616.1 | 8,727.6 | 174.4 / 128.9 | 917.5 / 662.5 | 1.08 to 1.55 | 128 | 74.4 |
| laurelin | 1234 | 13,892.3 | 7,965.8 | 0.573 | 12,891.4 | 7,213.8 | 156.6 / 118.2 | 838.5 / 623.2 | 1.31 to 1.69 | 54 | 147.5 |
| laurelin | 5678 | 11,567.6 | 6,753.3 | 0.584 | 10,771.7 | 6,158.0 | 123.8 / 93.0 | 661.8 / 496.0 | 1.25 to 1.22 | 56 | 120.6 |

- **Reruns.** Five rows first came back with no line: spruce off at 5678, telperion off at 1234 and 5678, laurelin off at 1234 and 5678. They were run again, one at a time, with their errors kept (`raw/flat/b/rerun-*.txt`, `*-off.txt`). Laurelin off at 5678 was killed by the queue's 4 GB scope (exit 137) and ran in an 8 GB scope; the others completed in 4 GB on the second try. The first run did not keep stderr, so their first failures are [unknown], most likely the same cap. Every on run completed in 4 GB the first time.
- **The ordinary tree at 5678, on,** first read 489 ms (range 289 to 522 within its five builds). A rerun read 297.7 ms (293 to 311), and that row is the one shown. The cause of the first reading is [unknown].
- **On/off, wall:**
  - The oak: 0.55 to 0.61.
  - The spruce: 0.56.
  - The birch: 0.51 to 0.54.
  - The beech: 0.43 to 0.46.
  - Telperion and laurelin: 0.56 to 0.59.
  - The ordinary tree: 0.89 to 0.94.
  - The date palm: 0.88 to 1.03, about 20 to 30 ms, within its noise.
- **Against 0.1.4:**
  - The oak on: 598 to 1,229 ms, 4.1 to 8.0 times 0.1.4's.
  - The spruce on: 2,928 to 3,100 ms, 21 to 24 times.
  - The birch on: 327 to 544 ms, 1.3 to 2.4 times.
  - Every preset with a 0.1.4 number stays above it. The host's projection (section 7, the oak at 450 to 800 ms): seed 1's 598 ms is inside it, seed 5678's 871 ms and seed 1234's 1,229 ms are above it.

### 3. Several cores, native: growth and settle with no member built (`Flat::Unbuilt`), medians of five [measured]

`flat-threads.sh b <preset> 40 1001 5`, `RAYON_NUM_THREADS` and `telperion-heavy --threads` both at N, `MEMBERS_TIMED`, load about 1.

| Tree | Threads | Off: grow + settle, s | On: grow + settle, s | On/off |
|---|---|---|---|---|
| Oak 40/1001 | 1 | 0.655 + 0.213 = 0.868 | 0.352 + 0.107 = 0.460 | 0.530 |
| | 4 | 0.398 + 0.113 = 0.513 | 0.255 + 0.056 = 0.312 | 0.608 |
| | 8 | 0.348 + 0.097 = 0.445 | 0.249 + 0.050 = 0.300 | 0.674 |
| Spruce 40/1001 | 1 | 3.723 + 0.991 = 4.711 | 2.064 + 0.365 = 2.432 | 0.516 |
| | 4 | 2.236 + 0.542 = 2.781 | 1.497 + 0.200 = 1.698 | 0.611 |
| | 8 | 1.994 + 0.475 = 2.470 | 1.426 + 0.176 = 1.603 | 0.649 |

On one core to eight, the off grower's total falls to 0.51 (oak) and 0.52 (spruce) of its one-core time; the flat grower's to 0.65 and 0.66. The flat grower's growth scales less: the oak's grow goes from 0.352 to 0.249 s.

### 4. Stage A's instruction ratio after (a) [measured]

Growth and settle with no member built (`Flat::Unbuilt`, now with the sag load), oak 40/1001, one thread, same binary, five pairs (`flat-ab.sh b`), then counted again after the per-unit lists became one (`flat-split.sh`):

| | Off | On | On/off |
|---|---|---|---|
| Stage A binary (`d567a8138`), growth alone | 5.4986e9 | 3.0442e9 | |
| Stage A binary, growth + settle | 6.9999e9 | 3.8129e9 | 0.545 |
| Stage B before one list, growth + settle | 6.9795e9 | 3.9199e9 | 0.562 |
| Stage B (`a163bc983`), growth alone | 5.4775e9 | 3.0726e9 | |
| Stage B, growth + settle | 6.9794e9 | 3.8429e9 | **0.551** |

- **The settle's part (growth + settle less growth) is 0.7687e9 at stage A and 0.7703e9 now.** So the sag load and reading the records cost about 0.002e9 together; not cloning the histories saved about as much as the load added.
- **The growth's part rose by 0.028e9**, despite the review's reductions. That covers the ground read, the per-unit drawn list, and `stand_members` now visiting kept bearers' lists.
- **Not measured:** each reduction alone.
- **The 0.36 bar** (stage A) stays missed.

### Ruling 3, the birch's medians again, every member built, seeds 1001 to 1003 [measured]

| Measure | Change |
|---|---|
| Height | +0.000% |
| Spread | +0.001% |
| Trunk | -0.031% |
| Grower's leaf | -0.064% |
| Living tips | -0.032% |
| Phytomers | -0.034% |
| Settled leaf | -0.068% |
| Settled living | -0.032% |

The member-years at seed 1001 fall from 402,675 to 402,226: the ground now ends some.

### The review's findings 1, 4 and 7, reported

- **Findings 1 and 4.** The example now prints the settled tree's leaf (`girth::leaf` of every phytomer at the tree's age on its settled scale) and its living axes (`telperion_space::settled_measures`, behind the feature).
  - Oak at 40, seeds 1001 to 1012, every member built: settled leaf median 272.091 off, 271.856 on (-0.086%, worst seed 0.320%); settled living 46,352 against 46,332 (-0.044%).
  - No assertion holds the record's own `[T, S]` against the rebuilt wood (finding 1), beyond the median section ratio of 1.000 above.
- **Finding 7, the feature's cost on the off path.** The example at the base commit `c9fd70e3d`, built without any of this probe, counts 5.3701e9 instructions for the off growth (oak 40/1001, `MEMBERS_GROW_ONLY`, two runs 9,000 apart). This binary's off growth counts 5.4846e9. The hooks cost the off path about **0.115e9, 2.1%**. Against the base's off growth, stage B's on growth is 3.0726 / 5.3701 = **0.572**, against 0.561 in the same binary. The off digest is `8411091564324910132` in both.

## B3. Deviations

1. **Members are written into the settled structure,** not by the conversion: the same nodes, with no stage copied (B1).
2. **With the feature on, only a field-only request grows flat.** Every other request grows on the ordinary grower, not with members built.
3. **A straight node's key and identity** are the unit's first lean node's key (index order), not the built shoot's sorted first phytomer. Its scale is set so the conversion lays the unit's laid length.
4. **The taper,** the record's base section to its last unit's primary radius at the drawn share, is this build's reading of "tapered to its tip's".
5. **A straight member's lengths are the growth-time laid lengths,** scaled by its own drawn share over its bearer's. A built shoot's settled scale also reads the settle's own vigour and bearer scale; that difference is not measured.
6. **A member's sag load** omits the ground's support and a load's far chord, which sag applies to axes it gathers.
7. **The site run uses one cold build a row,** because `site-call.mjs` fails on a cold count of 0. The cold numbers are in the raw lines, not reported.

## B4. Commands

The scripts, all in `.worktrees/flat/.flow/evidence/fn-351-020-the-release-candidate/`:
- `flat.sh b "<rows>"`: example builds and tree rows, binary at `raw/flat/b/members-bin`.
- `flat_summary.py raw/flat/b/*.txt`.
- `flat-ab.sh b oregon-white-oak 40 1001 5`.
- `flat-split.sh <binary> oregon-white-oak 40 1001 off flat`.
- `flat-threads.sh b <preset> 40 1001 5`.
- `npm ci`, then `telperion-heavy 8 --threads 8 -- npm run build`, without and with `TELPERION_WASM_FEATURES=flat-shoot`. Each `dist` was copied to `raw/flat/b/dist-off` and `dist-on`.
- `flat-site.sh b`, which runs the sitecall worktree's `scripts-probe/site-call.mjs` warm (5 builds, 3 for telperion and laurelin) on `taskset -c 10`. Then `flat_site_summary.py raw/flat/b/site.jsonl`.
- The field test command is in B2.1.
- The base binary for finding 7: `git checkout c9fd70e3d`, `cargo build --profile ci -p telperion-core --example members`, copied to `raw/flat/base/members-bin`, and the branch checked out again.

## B5. Questions for the host

1. **B-1, the oak's field bar.** On a short thicker than the plan's slender bound, a node a unit makes the whole last unit a bearing twig. How should that be resolved, given that the remedy changes what the plan counts? For example, a member drawn as two nodes for its last unit, or the plan reading a member's twig node by its phytomers. The bar is missed at +34% on the oak; the spruce and the birch pass.
2. **With the feature on, should a mesh request grow flat with every member built?** That is stage A's path. Today it grows on the ordinary grower (deviation 2).
3. **The flat grower gains less from more cores** (B2.3): 0.53 on one thread, 0.67 on eight, on the oak. Its members' pass and the passes that scan every member's list run on one core in places (open, frame, deposit, stand). Whether that is worth a spec is the host's call.

## B6. Friction

Two entries in `FRICTION.md`. 19 Nov 00:49: the shell guard's refusals, the site script's cold count, and the plan's bearing rule found by four diagnostics. 01:11: the site call's off runs killed by the queue's 4 GB cap.
