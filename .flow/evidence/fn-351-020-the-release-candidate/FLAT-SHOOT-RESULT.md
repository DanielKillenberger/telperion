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
