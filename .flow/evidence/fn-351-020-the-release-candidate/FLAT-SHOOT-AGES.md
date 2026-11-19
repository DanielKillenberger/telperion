# The flat shoot: the records' bookkeeping, the ruled straight shoot, and the website's call by age, 19 Nov 2026

Built and measured by a dispatched Opus worker between 01:37 and 02:36 on 19 Nov, on branch `fn-351-flat-shoot` in `.worktrees/flat` (local only), after `FLAT-SHOOT-KINDS.md`. Commits `eefd21f21` (job 1), `8bf576a1b` (job 2) and `2bac03d4d` (the summary scripts). Raw output under `.worktrees/flat/.flow/evidence/fn-351-020-the-release-candidate/raw/flat/ages/`.

**Tags.** [measured]: a run. [code]: read in source. [arithmetic]: computed here. [unknown]: not determined.

## In short

- **Job 1 (the tree kept, every digest unchanged).** On the oak at 40/1001, on, six passes plus settle went from 0.440 to 0.436 s and instructions from 3.942e9 to 3.925e9; the spruce from 2.404 to 2.281 s (-5%); the beech and the birch did not move (0.199, 0.481 to 0.480 s). The scans named in the plan were cut, but they were not where the time was: what remains is the work per record let go (about 7,600 a year on the oak at 39) and per new member framed.
- **Job 2.** (a) A clustered kind's last unit is one straight node again. (b) The record gives the built shoot's radius only at its base, which the first node already takes, so the taper stays and no code changed. Leaves straight against built: oak **-2.63% (missed, 1% bar)**, spruce -0.34%, birch -0.10%; foliage flags 0.54%, 0.03%, 0.04% (all met). The birch's clusters (22,688 against 22,714) differ on 100 shoots 0.2 to 0.3 mm thick that fall on different sides of the conversion's `FINEST` and `SHORTEST` thresholds; the settled trees hold the same 31,895 clustered axes.
- **Job 3, on the build with both (`8bf576a1b`).** The oldest measured age with the on call at or under 0.1.4's time on all three seeds: oak **20**, birch **25**, ordinary **20**; spruce, telperion and laurelin **none measured**; beech has no 0.1.4 figure. On/off runs 0.53 to 0.83 below age 30 and 0.46 to 0.65 from 30 on (the ordinary tree 0.90 to 1.06). No row was killed by the queue's 4 GB cap.

## Job 1: the records' bookkeeping (the tree kept)

### What changed (`eefd21f21`)

- **An ended member's gone age and living, found once.** When a member's apex ends (in `decide_members`, shed with its bearer or on its own balance, or in its Units year), `Member::ended` reads its living once (final from then, since it grows no more) and steps its fade (`shed::faded`) up from its birth to the first age at which it is none. `fade` falls with the age, so the member is gone at every age from then on, and at none before [code: `contract/presence.rs` `fade`]. The record keeps both (`Member::gone`); `Member::living(None)` returns the kept living.
- **A list is visited only in a year one of its members can go.** `Grower::book.due` holds, per bearer, the least gone age of its ended members (`u32::MAX` where none). An end lowers it; a visit sets it again from what stays, on the same pass as the `retain`. It is resized with the lists at a birth and kept with them through compaction. A list with no due entry is visited, as before.
- **The members open in a cycle, by bearer and place.** The members a cycle grows (the Units pass) and the members that end in its balance are pushed to `book.open` and sorted. That is every member alive when the cycle opened, in the lists' order, and nothing between the balance and the wood removes a member. The deposit and the rings read that list; a cycle that did not build it falls back to the old scan.
- **Framing.** The members not yet framed end each list (a member is pushed at the end and every unframed one is framed in the next layout), so `frame_members` walks each list from its end and stops at the first framed one. A bearer's phyllotaxis phase is read once for all its new members (`geometry::frame_lateral` now takes it, `lateral_at` below `lateral`).
- **The probe** gained two parts inside retirement: `retire: stand members` and `retire: evaluate`.

### The tree is unchanged [measured]

| Tree, 40/1001 | Mode | Digest before (`647e9dbb4`) | Digest after (`eefd21f21`) |
|---|---|---|---|
| Oak | off | 8411091564324910132 | 8411091564324910132 |
| Oak | `Flat::Unbuilt` | 3773473662299482953 | 3773473662299482953 |
| Oak | `Flat::Built` | 12857124372672951136 | 12857124372672951136 |
| Oak | `Flat::Straight` | 8093506657747148394 | 8093506657747148394 |
| Spruce | `Flat::Unbuilt` | 9242138123289587195 | 9242138123289587195 |
| Spruce | `Flat::Built` | 15864472311485650257 | 15864472311485650257 |
| Birch | `Flat::Straight` | 17249264431999362241 | 17249264431999362241 |

`grow::flat` passes 7 with 1 ignored (`RAYON_NUM_THREADS=4`, with `--features flat-shoot`); `catalogue_identity` passes 5 of 5.

### Seconds and instructions, medians of five pairs, one thread [measured]

Growth and settle with no member built (`MEMBERS_TIMED`, `flat` = `Flat::Unbuilt`), seconds by pass, and the process's user-space instructions (`count.py`). Before is `647e9dbb4`, after `eefd21f21`.

| File | Side | n | Units | Sketch | Balance | ShadeField | Wood | Allot | six | settle | six + settle | instructions e9 |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| before/ab-oregon-white-oak-014148.txt | off | 5 | 0.177 | 0.177 | 0.133 | 0.053 | 0.070 | 0.026 | 0.637 | 0.213 | 0.850 | 7.0817 |
| before/ab-oregon-white-oak-014148.txt | flat | 5 | 0.126 | 0.070 | 0.049 | 0.038 | 0.024 | 0.028 | 0.334 | 0.106 | 0.440 | 3.9417 |
| job1/ab-oregon-white-oak-015127.txt | off | 5 | 0.177 | 0.179 | 0.132 | 0.053 | 0.070 | 0.026 | 0.637 | 0.211 | 0.849 | 7.0841 |
| job1/ab-oregon-white-oak-015127.txt | flat | 5 | 0.130 | 0.068 | 0.043 | 0.038 | 0.024 | 0.028 | 0.331 | 0.105 | 0.436 | 3.9250 |
| before/ab-european-beech-014218.txt | off | 5 | 0.109 | 0.084 | 0.037 | 0.034 | 0.039 | 0.010 | 0.314 | 0.163 | 0.478 | 4.2561 |
| before/ab-european-beech-014218.txt | flat | 5 | 0.065 | 0.026 | 0.013 | 0.022 | 0.010 | 0.007 | 0.143 | 0.055 | 0.199 | 2.0930 |
| job1/ab-european-beech-015157.txt | off | 5 | 0.109 | 0.085 | 0.037 | 0.034 | 0.039 | 0.010 | 0.315 | 0.163 | 0.479 | 4.2602 |
| job1/ab-european-beech-015157.txt | flat | 5 | 0.067 | 0.026 | 0.012 | 0.022 | 0.010 | 0.007 | 0.144 | 0.055 | 0.199 | 2.0966 |
| before/ab-silver-birch-014456.txt | off | 5 | 0.236 | 0.223 | 0.147 | 0.074 | 0.099 | 0.024 | 0.804 | 0.240 | 1.042 | 8.3513 |
| before/ab-silver-birch-014456.txt | flat | 5 | 0.161 | 0.070 | 0.051 | 0.056 | 0.024 | 0.016 | 0.377 | 0.104 | 0.481 | 4.4222 |
| job1/ab-silver-birch-015227.txt | off | 5 | 0.237 | 0.224 | 0.145 | 0.075 | 0.100 | 0.024 | 0.804 | 0.239 | 1.045 | 8.3499 |
| job1/ab-silver-birch-015227.txt | flat | 5 | 0.166 | 0.067 | 0.046 | 0.056 | 0.024 | 0.016 | 0.375 | 0.106 | 0.480 | 4.4164 |
| before/ab-norway-spruce-014412.txt | off | 5 | 0.715 | 1.222 | 0.774 | 0.315 | 0.525 | 0.110 | 3.658 | 0.997 | 4.654 | 36.2430 |
| before/ab-norway-spruce-014412.txt | flat | 5 | 0.648 | 0.441 | 0.376 | 0.247 | 0.162 | 0.146 | 2.021 | 0.379 | 2.404 | 17.2977 |
| job1/ab-norway-spruce-015257.txt | off | 5 | 0.710 | 1.216 | 0.766 | 0.314 | 0.524 | 0.111 | 3.636 | 0.985 | 4.621 | 36.1782 |
| job1/ab-norway-spruce-015257.txt | flat | 5 | 0.658 | 0.409 | 0.302 | 0.245 | 0.154 | 0.144 | 1.907 | 0.375 | 2.281 | 17.0524 |

The before rows of the birch and the spruce are second runs (`014456`, `014412`): the first ran beside a build of mine and are not used.

On/off instructions [arithmetic]: oak 0.557 to 0.554, beech 0.492 to 0.492, birch 0.530 to 0.529, spruce 0.477 to 0.471.

### Where the bookkeeping's time went, and why it moved so little

The probe on the oak's on run, before and after (`raw/flat/ages/{before,job1}/probe-oak-flat*.txt`, ticks at 3.4e9 a second):

| Part | Before, s | After, s |
|---|--:|--:|
| `balance: retire` | 0.0314 | 0.0252 to 0.0267 |
| of it, `retire: stand members` | [unknown] | 0.0151 to 0.0167 |
| of it, `retire: evaluate` | [unknown] | 0.0075 to 0.0079 |
| `sketch: frame members` | 0.0159 | 0.0146 to 0.0159 |
| `sketch: deposit members` | 0.0102 | 0.0089 to 0.0101 |
| `wood: member rings` | 0.0030 | 0.0020 to 0.0023 |

A temporary counter (not committed) on the oak at 40/1001: at age 39 the lists number 7,465 holding 46,639 records; 3,701 lists (27,178 records) are visited and 7,624 records are let go. Over the run the visit took 0.0130 s and the stands' sort 0.0024 s. So:
- **Retirement.** The skip halves the lists visited, but in each visited list about a quarter of its records go. What is left is the per-record work: standing each record let go and moving the records behind it (a `Member` is about 400 bytes [code: estimated from its fields, not measured]) and the sort of all stands each year. Cutting it further would need slimmer records or records let go without moving the rest; neither keeps the code as it is, so neither was tried.
- **Framing.** It already framed each member once; its cost is `lateral`'s own work (the phyllotaxis turn) per new member. Reading the bearer's phase once saved nothing measurable.
- **Depositing** reads each open member's leaf (`leaf_in`) and pushes it; the scan it no longer makes was a small part.
- **Not touched:** `light_members` (it sets every record's `lit` and `vigour`, and an ended record's `lit` must read none), the height's fold over every record's tip (a record let go can lower it), the settle's `held_members` (one pass, a `Vec` copied per record), and Merge.

## Job 2: the ruled fix to the straight shoot (`8bf576a1b`)

**(a)** The split of the last unit into the nodes before the tip and the tip now applies only where the member's kind states no cluster (`cluster_leaves` 0). A clustered kind's unit is one node, as before the split (`held.rs` `pieces`, which now takes the species).

**(b) What the record can give of the built shoot's radius, without replaying the wood** [code]:
- **The base:** the record's `[T, S]` is its base section, ringed each year it stood open under its year's leaf at the tree's height, as the built shoot's first phytomer is (stage B measured the median ratio at 1.000). The first straight node already takes it (`base`, at `t = 0` of the taper).
- **Nothing else.** Every other built phytomer's section is its primary section `pi * established(scale)^2` plus a ring each year it stood open under the leaf beyond it. The record holds each node's scale, so only the primary section, which is below the built one whenever the phytomer took a ring; even the built tip takes at least one ring under its own leaf (`count::wood`, `girth::lay_axis`). Giving that would be replaying the wood.
- **So the taper stays** for every node after the first. No code changed for (b); the doc comment on `nodes` says what the record gives.

**The field comparison** (`FLAT_FIELD=... flat_field`, `raw/flat/ages/job1/field-job2-015509.txt`) [measured]:

| Tree | Leaves, straight against built (bar 1%) | Foliage flags (bar 3%) | Wood flags | Before this ruling (`FLAT-SHOOT-KINDS.md`) |
|---|---|---|---|---|
| Oak 40, seed 1001 | 38,116 against 39,145: **-2.629%, missed** | 21 of 3,861, 0.544%: met | 17 of 3,851, 0.441% | -2.63%; 0.54% |
| Spruce 40, seed 1 | 3,473,109 against 3,484,995: -0.341%, met | 1 of 3,128, 0.032%: met | 5 of 2,967, 0.169% | -0.34%; 0.03% |
| Birch 40, seed 1 | 76,031 against 76,109: -0.102%, met | 1 of 2,290, 0.044%: met | 0 of 2,424 | -1.05%; 0.04% |

The oak and the spruce are unchanged (their shorts state no cluster). The birch is back to stage B's -0.10%.

**The birch's clusters still differ: 22,688 straight against 22,714 built (26 fewer, 78 leaves).** Cause, found with a test-only diagnostic (`pipeline::flat_field_tests::flat_clusters`, `raw/flat/ages/job1/clusters-birch-2.txt`) [measured]:
- Both trees hold the same 31,895 clustered axes, by lineage. Nothing is missing from the settled structure.
- The conversion draws an axis's first node only while its wood is at least `FINEST` (0.2 mm) thick and once its pieces reach `SHORTEST` (1 mm) (`pipeline/space.rs`). Read that way per axis, the diagnostic gives 22,688 and 22,714, the conversion's own counts.
- 100 axes fall on different sides of those two thresholds: 63 drawn built and not straight, 37 drawn straight and not built.
  - Of the 37, 36 are one-unit shoots: straight, one node of 1.0 to 1.9 mm at a base radius above `FINEST`; built, two or three phytomers whose radius falls under `FINEST` before their pieces reach 1 mm.
  - Of the 63, the straight shoot has two to six nodes: its first unit is shorter than 1 mm, and the taper takes the next node under `FINEST` before the pieces reach 1 mm, where the built shoot's phytomers stay above it a piece longer.
- So the difference is the conversion's thresholds read on one node a unit (the taper's radius and the unit's length) against the built phytomers' own radii and lengths, at shoots 0.2 to 0.3 mm thick. The plan and the field were not changed.

## Job 3: the website's call by age

Package built at `8bf576a1b` without and with `TELPERION_WASM_FEATURES=flat-shoot` (`dist-off`, `dist-on`). `build(family, { field: { n: 36 } })` in Node on one pinned core, one engine, one discarded build, then five warm builds (three for telperion and laurelin); each cell is the median ms of the warm builds. Only `family.age` was set; the preset ages are telperion 82 and laurelin 80. Run 01:59 to 02:30, load 0.89 to 2.14. "0.1.4" is RELEASE-CHECKS.md's per-tree time for that preset and seed, not rerun, measured at 0.1.4's own age (100, 70 for the birch) and field: context, not a like pair. Every row completed in the 4 GB scope on the first run; each row's stderr is under `raw/flat/ages/site/*.err` (42 bytes each, the queue's start line). The sizes are the native example at seed 1 with the switch off (`MEASURES`: height, the larger of the x and y extents of the tips, the stem's diameter at 1.3 m).

**One line per preset: the oldest measured age at which the on call is at or under 0.1.4's on all three seeds.**
- oregon-white-oak: 20 (at 25, seed 1234 reads 171 ms against 154).
- norway-spruce: none measured (at 15 the on call is 138 to 151 ms against 131 to 139).
- silver-birch: 25 (at 30, seed 1 reads 178 ms against 174).
- ordinary: 20.
- european-beech: no 0.1.4 figure.
- telperion: none measured (seeds 1 and 1234 are under to age 40; seed 5678 reads 160 ms at 30 against 154).
- laurelin: none measured (at 30 the on call is 96 to 165 ms against 54 to 128).

### oregon-white-oak

| Age | Seed | Wall off | Wall on | On/off | Growth on | Plan on | Field on | 0.1.4 | On at or under 0.1.4 |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| 15 | 1 | 65.6 | 54.3 | 0.828 | 34.4 | 1.1 | 7.6 | 147 | yes |
| 15 | 1234 | 68.7 | 48.6 | 0.708 | 30.9 | 0.9 | 9.0 | 154 | yes |
| 15 | 5678 | 59.8 | 39.3 | 0.658 | 25.5 | 0.8 | 7.6 | 202 | yes |
| 20 | 1 | 125.0 | 83.2 | 0.666 | 60.4 | 1.5 | 11.4 | 147 | yes |
| 20 | 1234 | 135.2 | 87.6 | 0.648 | 63.9 | 1.6 | 12.9 | 154 | yes |
| 20 | 5678 | 126.9 | 77.9 | 0.614 | 59.1 | 1.6 | 12.7 | 202 | yes |
| 25 | 1 | 223.4 | 136.7 | 0.612 | 106.1 | 2.6 | 17.9 | 147 | yes |
| 25 | 1234 | 281.1 | 171.2 | 0.609 | 139.1 | 3.1 | 22.5 | 154 | no |
| 25 | 5678 | 246.8 | 147.8 | 0.599 | 119.5 | 3.0 | 19.9 | 202 | yes |
| 30 | 1 | 396.4 | 233.8 | 0.590 | 193.0 | 4.2 | 26.2 | 147 | no |
| 30 | 1234 | 595.5 | 358.4 | 0.602 | 301.2 | 6.6 | 39.8 | 154 | no |
| 30 | 5678 | 479.8 | 283.4 | 0.591 | 241.1 | 5.8 | 32.0 | 202 | no |
| 35 | 1 | 673.9 | 387.6 | 0.575 | 329.0 | 6.9 | 38.4 | 147 | no |
| 35 | 1234 | 1,167.1 | 710.0 | 0.608 | 619.8 | 13.9 | 67.9 | 154 | no |
| 35 | 5678 | 890.2 | 525.1 | 0.590 | 456.9 | 11.1 | 51.7 | 202 | no |
| 40 | 1 | 1,087.2 | 620.3 | 0.571 | 544.3 | 11.9 | 55.5 | 147 | no |
| 40 | 1234 | 2,066.0 | 1,276.5 | 0.618 | 1,136.0 | 27.6 | 102.2 | 154 | no |
| 40 | 5678 | 1,531.5 | 901.1 | 0.588 | 798.7 | 19.7 | 76.8 | 202 | no |

Oldest measured age with the on call at or under 0.1.4 on all three seeds: 20

| Age | Height m | Spread m | Trunk diameter m |
|--:|--:|--:|--:|
| 15 | 5.36 | 2.55 | 0.079 |
| 20 | 7.14 | 3.58 | 0.113 |
| 25 | 8.10 | 4.63 | 0.156 |
| 30 | 9.02 | 5.40 | 0.206 |
| 35 | 9.89 | 6.45 | 0.263 |
| 40 | 10.67 | 7.74 | 0.318 |

### norway-spruce

| Age | Seed | Wall off | Wall on | On/off | Growth on | Plan on | Field on | 0.1.4 | On at or under 0.1.4 |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| 15 | 1 | 211.3 | 138.1 | 0.653 | 70.7 | 11.6 | 47.0 | 134 | no |
| 15 | 1234 | 234.8 | 150.7 | 0.642 | 78.2 | 12.8 | 52.8 | 131 | no |
| 15 | 5678 | 223.3 | 142.5 | 0.638 | 74.8 | 12.3 | 51.2 | 139 | no |
| 20 | 1 | 590.0 | 351.3 | 0.595 | 206.6 | 34.8 | 103.1 | 134 | no |
| 20 | 1234 | 661.5 | 395.5 | 0.598 | 237.2 | 37.0 | 113.9 | 131 | no |
| 20 | 5678 | 661.3 | 392.8 | 0.594 | 233.2 | 38.1 | 116.9 | 139 | no |
| 25 | 1 | 1,240.7 | 719.1 | 0.580 | 473.1 | 64.8 | 170.6 | 134 | no |
| 25 | 1234 | 1,414.6 | 821.0 | 0.580 | 545.6 | 74.0 | 188.6 | 131 | no |
| 25 | 5678 | 1,386.5 | 804.4 | 0.580 | 539.1 | 72.4 | 187.6 | 139 | no |
| 30 | 1 | 2,219.4 | 1,283.0 | 0.578 | 918.4 | 109.2 | 247.5 | 134 | no |
| 30 | 1234 | 2,463.3 | 1,415.6 | 0.575 | 1,027.5 | 116.7 | 264.6 | 131 | no |
| 30 | 5678 | 2,374.4 | 1,364.6 | 0.575 | 990.4 | 112.8 | 256.4 | 139 | no |
| 35 | 1 | 3,521.4 | 2,050.0 | 0.582 | 1,550.8 | 158.1 | 333.5 | 134 | no |
| 35 | 1234 | 3,820.6 | 2,233.7 | 0.585 | 1,718.4 | 165.7 | 341.5 | 131 | no |
| 35 | 5678 | 3,645.1 | 2,131.5 | 0.585 | 1,635.0 | 159.4 | 331.6 | 139 | no |
| 40 | 1 | 5,216.7 | 3,105.1 | 0.595 | 2,427.8 | 220.7 | 447.3 | 134 | no |
| 40 | 1234 | 5,491.6 | 3,249.9 | 0.592 | 2,590.0 | 222.6 | 430.8 | 131 | no |
| 40 | 5678 | 5,284.0 | 3,131.0 | 0.593 | 2,486.5 | 219.1 | 415.0 | 139 | no |

Oldest measured age with the on call at or under 0.1.4 on all three seeds: none measured

| Age | Height m | Spread m | Trunk diameter m |
|--:|--:|--:|--:|
| 15 | 3.55 | 2.99 | 0.041 |
| 20 | 5.24 | 4.01 | 0.088 |
| 25 | 6.88 | 4.84 | 0.137 |
| 30 | 8.53 | 5.56 | 0.181 |
| 35 | 10.05 | 6.30 | 0.222 |
| 40 | 11.64 | 7.02 | 0.263 |

### silver-birch

| Age | Seed | Wall off | Wall on | On/off | Growth on | Plan on | Field on | 0.1.4 | On at or under 0.1.4 |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| 15 | 1 | 71.5 | 51.8 | 0.725 | 35.2 | 1.2 | 8.5 | 174 | yes |
| 15 | 1234 | 68.4 | 45.4 | 0.664 | 29.9 | 0.6 | 8.5 | 239 | yes |
| 15 | 5678 | 68.0 | 43.2 | 0.636 | 29.9 | 0.6 | 8.3 | 249 | yes |
| 20 | 1 | 129.9 | 95.3 | 0.734 | 70.3 | 1.4 | 12.7 | 174 | yes |
| 20 | 1234 | 138.6 | 86.9 | 0.627 | 64.5 | 1.5 | 14.3 | 239 | yes |
| 20 | 5678 | 114.8 | 68.4 | 0.596 | 51.5 | 0.9 | 10.6 | 249 | yes |
| 25 | 1 | 199.3 | 126.8 | 0.636 | 99.5 | 1.8 | 15.9 | 174 | yes |
| 25 | 1234 | 253.9 | 147.5 | 0.581 | 117.0 | 2.8 | 19.9 | 239 | yes |
| 25 | 5678 | 160.6 | 95.6 | 0.595 | 78.1 | 1.3 | 11.8 | 249 | yes |
| 30 | 1 | 298.8 | 178.4 | 0.597 | 145.4 | 2.9 | 20.2 | 174 | no |
| 30 | 1234 | 429.7 | 237.2 | 0.552 | 197.0 | 4.7 | 26.0 | 239 | yes |
| 30 | 5678 | 233.9 | 138.3 | 0.591 | 116.9 | 1.9 | 14.5 | 249 | yes |
| 35 | 1 | 476.3 | 273.5 | 0.574 | 229.9 | 5.5 | 29.2 | 174 | no |
| 35 | 1234 | 690.3 | 370.0 | 0.536 | 319.9 | 7.4 | 34.8 | 239 | no |
| 35 | 5678 | 366.7 | 207.8 | 0.566 | 180.2 | 3.3 | 19.3 | 249 | yes |
| 40 | 1 | 841.5 | 449.6 | 0.534 | 390.4 | 9.5 | 42.9 | 174 | no |
| 40 | 1234 | 1,078.6 | 574.6 | 0.533 | 510.4 | 10.9 | 45.9 | 239 | no |
| 40 | 5678 | 626.2 | 333.4 | 0.532 | 293.7 | 6.2 | 28.8 | 249 | no |

Oldest measured age with the on call at or under 0.1.4 on all three seeds: 25

| Age | Height m | Spread m | Trunk diameter m |
|--:|--:|--:|--:|
| 15 | 7.50 | 5.07 | 0.080 |
| 20 | 9.29 | 6.66 | 0.106 |
| 25 | 10.91 | 7.19 | 0.124 |
| 30 | 12.74 | 7.42 | 0.144 |
| 35 | 14.61 | 8.20 | 0.171 |
| 40 | 16.70 | 7.96 | 0.206 |

### european-beech

| Age | Seed | Wall off | Wall on | On/off | Growth on | Plan on | Field on | 0.1.4 | On at or under 0.1.4 |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| 15 | 1 | 37.3 | 30.2 | 0.809 | 18.1 | 0.2 | 3.5 | none |  |
| 15 | 1234 | 31.1 | 23.6 | 0.760 | 11.6 | 0.2 | 3.6 | none |  |
| 15 | 5678 | 35.9 | 25.4 | 0.707 | 15.5 | 0.3 | 4.5 | none |  |
| 20 | 1 | 61.9 | 47.7 | 0.771 | 33.8 | 0.5 | 5.4 | none |  |
| 20 | 1234 | 51.8 | 34.3 | 0.662 | 19.1 | 0.4 | 5.0 | none |  |
| 20 | 5678 | 73.4 | 42.7 | 0.582 | 29.1 | 0.6 | 7.8 | none |  |
| 25 | 1 | 108.0 | 71.5 | 0.662 | 49.9 | 1.2 | 8.9 | none |  |
| 25 | 1234 | 86.0 | 52.4 | 0.609 | 36.8 | 0.6 | 7.1 | none |  |
| 25 | 5678 | 143.7 | 77.2 | 0.537 | 58.8 | 1.2 | 13.3 | none |  |
| 30 | 1 | 217.2 | 124.2 | 0.572 | 95.1 | 2.0 | 18.2 | none |  |
| 30 | 1234 | 148.4 | 83.7 | 0.564 | 64.3 | 1.2 | 11.3 | none |  |
| 30 | 5678 | 273.1 | 136.5 | 0.500 | 108.3 | 2.5 | 20.9 | none |  |
| 35 | 1 | 462.7 | 230.0 | 0.497 | 185.0 | 4.9 | 34.3 | none |  |
| 35 | 1234 | 276.4 | 144.1 | 0.521 | 112.6 | 2.4 | 19.8 | none |  |
| 35 | 5678 | 459.9 | 215.4 | 0.468 | 176.7 | 4.0 | 28.7 | none |  |
| 40 | 1 | 875.6 | 414.4 | 0.473 | 340.5 | 9.9 | 55.9 | none |  |
| 40 | 1234 | 524.4 | 256.9 | 0.490 | 206.2 | 5.6 | 36.2 | none |  |
| 40 | 5678 | 706.3 | 324.9 | 0.460 | 276.0 | 6.2 | 37.6 | none |  |

No 0.1.4 figure for this preset.

| Age | Height m | Spread m | Trunk diameter m |
|--:|--:|--:|--:|
| 15 | 5.03 | 3.41 | 0.047 |
| 20 | 5.90 | 4.75 | 0.063 |
| 25 | 7.10 | 5.36 | 0.081 |
| 30 | 7.98 | 6.06 | 0.113 |
| 35 | 8.98 | 5.91 | 0.154 |
| 40 | 9.99 | 6.63 | 0.201 |

### ordinary

| Age | Seed | Wall off | Wall on | On/off | Growth on | Plan on | Field on | 0.1.4 | On at or under 0.1.4 |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| 15 | 1 | 44.2 | 40.3 | 0.913 | 23.3 | 0.3 | 3.7 | 66 | yes |
| 15 | 1234 | 34.1 | 31.4 | 0.920 | 18.7 | 0.3 | 5.4 | 55 | yes |
| 15 | 5678 | 24.6 | 23.4 | 0.954 | 14.2 | 0.2 | 4.1 | 61 | yes |
| 20 | 1 | 56.9 | 60.3 | 1.061 | 44.4 | 1.4 | 5.7 | 66 | yes |
| 20 | 1234 | 58.1 | 54.4 | 0.935 | 39.5 | 0.6 | 8.2 | 55 | yes |
| 20 | 5678 | 50.5 | 46.9 | 0.929 | 34.5 | 0.5 | 6.4 | 61 | yes |
| 25 | 1 | 92.4 | 88.1 | 0.953 | 65.5 | 1.1 | 8.8 | 66 | no |
| 25 | 1234 | 101.3 | 93.9 | 0.927 | 75.5 | 1.0 | 11.3 | 55 | no |
| 25 | 5678 | 88.5 | 81.8 | 0.924 | 66.2 | 0.9 | 9.4 | 61 | no |
| 30 | 1 | 147.4 | 137.0 | 0.929 | 109.4 | 1.5 | 12.5 | 66 | no |
| 30 | 1234 | 164.7 | 150.2 | 0.912 | 126.8 | 1.5 | 15.4 | 55 | no |
| 30 | 5678 | 141.9 | 130.9 | 0.923 | 111.1 | 1.3 | 12.7 | 61 | no |
| 35 | 1 | 213.8 | 199.6 | 0.934 | 168.1 | 1.7 | 16.1 | 66 | no |
| 35 | 1234 | 253.1 | 230.7 | 0.912 | 201.6 | 2.2 | 20.6 | 55 | no |
| 35 | 5678 | 218.0 | 197.2 | 0.905 | 173.2 | 1.8 | 16.8 | 61 | no |
| 40 | 1 | 313.3 | 286.3 | 0.914 | 250.4 | 2.6 | 22.3 | 66 | no |
| 40 | 1234 | 383.2 | 353.2 | 0.922 | 315.3 | 3.1 | 27.5 | 55 | no |
| 40 | 5678 | 315.1 | 287.6 | 0.913 | 258.3 | 2.4 | 21.4 | 61 | no |

Oldest measured age with the on call at or under 0.1.4 on all three seeds: 20

| Age | Height m | Spread m | Trunk diameter m |
|--:|--:|--:|--:|
| 15 | 5.64 | 3.31 | 0.037 |
| 20 | 7.34 | 4.60 | 0.055 |
| 25 | 8.63 | 5.42 | 0.078 |
| 30 | 9.80 | 6.51 | 0.099 |
| 35 | 11.12 | 7.51 | 0.118 |
| 40 | 12.32 | 8.50 | 0.144 |

### telperion

| Age | Seed | Wall off | Wall on | On/off | Growth on | Plan on | Field on | 0.1.4 | On at or under 0.1.4 |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| 30 | 1 | 216.8 | 136.6 | 0.630 | 106.0 | 2.1 | 22.0 | 470 | yes |
| 30 | 1234 | 150.5 | 91.5 | 0.608 | 71.5 | 1.2 | 12.7 | 525 | yes |
| 30 | 5678 | 279.0 | 159.9 | 0.573 | 123.8 | 2.5 | 22.9 | 154 | no |
| 40 | 1 | 896.6 | 462.3 | 0.516 | 381.4 | 10.3 | 64.2 | 470 | yes |
| 40 | 1234 | 532.6 | 293.0 | 0.550 | 239.8 | 6.1 | 40.5 | 525 | yes |
| 40 | 5678 | 760.2 | 395.8 | 0.521 | 331.0 | 7.3 | 44.8 | 154 | no |
| 50 | 1 | 2,693.2 | 1,456.1 | 0.541 | 1,249.9 | 36.9 | 156.1 | 470 | no |
| 50 | 1234 | 1,755.6 | 911.2 | 0.519 | 781.3 | 21.7 | 101.6 | 525 | no |
| 50 | 5678 | 1,791.6 | 924.6 | 0.516 | 811.0 | 17.2 | 84.2 | 154 | no |
| 60 | 1 | 6,113.7 | 3,274.8 | 0.536 | 2,913.5 | 71.7 | 279.9 | 470 | no |
| 60 | 1234 | 4,156.8 | 2,232.8 | 0.537 | 1,979.2 | 49.4 | 197.4 | 525 | no |
| 60 | 5678 | 3,623.2 | 1,931.1 | 0.533 | 1,734.1 | 37.0 | 151.4 | 154 | no |
| 70 | 1 | 11,139.6 | 6,083.8 | 0.546 | 5,569.1 | 109.6 | 399.4 | 470 | no |
| 70 | 1234 | 8,288.0 | 4,606.8 | 0.556 | 4,192.6 | 84.2 | 320.4 | 525 | no |
| 70 | 5678 | 7,018.8 | 3,955.4 | 0.564 | 3,613.8 | 70.2 | 262.7 | 154 | no |
| 82 | 1 | 18,634.5 | 10,610.8 | 0.569 | 9,982.9 | 139.2 | 477.2 | 470 | no |
| 82 | 1234 | 15,852.7 | 8,978.1 | 0.566 | 8,378.2 | 130.1 | 460.4 | 525 | no |
| 82 | 5678 | 13,403.8 | 7,860.9 | 0.586 | 7,371.0 | 105.1 | 383.1 | 154 | no |

Oldest measured age with the on call at or under 0.1.4 on all three seeds: none measured

| Age | Height m | Spread m | Trunk diameter m |
|--:|--:|--:|--:|
| 30 | 20.72 | 7.81 | 0.229 |
| 40 | 25.79 | 15.11 | 0.416 |
| 50 | 31.28 | 23.16 | 0.681 |
| 60 | 35.80 | 30.05 | 0.959 |
| 70 | 39.55 | 37.63 | 1.196 |
| 82 | 43.81 | 48.26 | 1.401 |

### laurelin

| Age | Seed | Wall off | Wall on | On/off | Growth on | Plan on | Field on | 0.1.4 | On at or under 0.1.4 |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| 30 | 1 | 225.3 | 145.5 | 0.646 | 105.6 | 2.1 | 29.3 | 128 | no |
| 30 | 1234 | 154.7 | 96.0 | 0.621 | 68.5 | 1.2 | 18.2 | 54 | no |
| 30 | 5678 | 286.7 | 164.9 | 0.575 | 118.5 | 2.5 | 32.9 | 56 | no |
| 40 | 1 | 916.3 | 480.9 | 0.525 | 372.6 | 10.0 | 91.8 | 128 | no |
| 40 | 1234 | 550.3 | 306.6 | 0.557 | 232.5 | 5.8 | 58.7 | 54 | no |
| 40 | 5678 | 767.0 | 411.1 | 0.536 | 327.3 | 6.7 | 64.9 | 56 | no |
| 50 | 1 | 2,681.2 | 1,456.0 | 0.543 | 1,192.0 | 35.2 | 222.7 | 128 | no |
| 50 | 1234 | 1,769.6 | 939.0 | 0.531 | 762.8 | 20.8 | 149.5 | 54 | no |
| 50 | 5678 | 1,761.8 | 936.0 | 0.531 | 791.5 | 16.4 | 122.5 | 56 | no |
| 60 | 1 | 5,955.1 | 3,297.9 | 0.554 | 2,825.1 | 68.4 | 397.3 | 128 | no |
| 60 | 1234 | 4,095.2 | 2,275.7 | 0.556 | 1,938.8 | 46.7 | 282.5 | 54 | no |
| 60 | 5678 | 3,515.3 | 1,958.9 | 0.557 | 1,695.6 | 34.8 | 216.6 | 56 | no |
| 70 | 1 | 10,753.8 | 6,075.4 | 0.565 | 5,397.3 | 103.5 | 561.8 | 128 | no |
| 70 | 1234 | 8,144.2 | 4,620.6 | 0.567 | 4,080.1 | 81.1 | 453.9 | 54 | no |
| 70 | 5678 | 6,883.3 | 3,946.8 | 0.573 | 3,497.2 | 65.6 | 372.6 | 56 | no |
| 80 | 1 | 16,645.3 | 9,640.1 | 0.579 | 8,835.8 | 130.2 | 664.7 | 128 | no |
| 80 | 1234 | 13,820.0 | 8,103.0 | 0.586 | 7,345.1 | 118.8 | 632.0 | 54 | no |
| 80 | 5678 | 11,603.4 | 6,877.3 | 0.593 | 6,278.0 | 92.5 | 494.1 | 56 | no |

Oldest measured age with the on call at or under 0.1.4 on all three seeds: none measured

| Age | Height m | Spread m | Trunk diameter m |
|--:|--:|--:|--:|
| 30 | 20.72 | 7.81 | 0.239 |
| 40 | 25.80 | 15.10 | 0.429 |
| 50 | 31.29 | 23.13 | 0.700 |
| 60 | 35.83 | 30.01 | 0.984 |
| 70 | 39.58 | 37.64 | 1.221 |
| 80 | 43.58 | 46.76 | 1.403 |

## Commands

All from `.worktrees/flat/.flow/evidence/fn-351-020-the-release-candidate/`:
- `flat-ages.sh build <tag>`: the `members` example with `flat-shoot` (`telperion-heavy 8 --threads 8`), copied to `raw/flat/ages/<tag>/members-bin`. Tags: `before` (`647e9dbb4`), `job1` (built at `eefd21f21`, used for the sizes).
- `flat-ages.sh digests <tag>`: the oak 40/1001 off, `flat` and `flat-built`, and the spruce 40/1001 `flat` and `flat-built`. The `flat-straight` digests ran the same binary by hand.
- `flat-ages.sh ab <tag> <preset> 5`: five pairs at 40/1001, one thread, `MEMBERS_TIMED`, under `count.py`. Then `python3 flat_ab_summary.py <files>`.
- The probe: `FLAT_KINDS=1 MEMBERS_TIMED=1 RAYON_NUM_THREADS=1 telperion-heavy 4 --threads 1 -- <bin> oregon-white-oak 40 1001 flat`.
- Tests: `RAYON_NUM_THREADS=4 telperion-heavy 8 --threads 8 -- cargo test --profile ci -p telperion-space --features flat-shoot --lib grow::flat`; `cargo test --profile ci -p telperion-core --test catalogue_identity`.
- Field: `FLAT_FIELD="oregon-white-oak:40:1001 norway-spruce:40:1 silver-birch:40:1" telperion-heavy 8 --threads 8 -- cargo test --profile ci -p telperion-core --features flat-shoot --lib flat_field -- --ignored --nocapture`; the same with `flat_clusters` and `FLAT_FIELD=silver-birch:40:1`.
- Wasm: `flat-ages.sh wasm site off` and `flat-ages.sh wasm site on` (`npm run build`, with `TELPERION_WASM_FEATURES=flat-shoot` for on), at `8bf576a1b`, copied to `raw/flat/ages/site/dist-{off,on}`.
- Site: `flat-ages.sh site site <preset> <warm> <ages...>` runs `site-age.mjs` (the sitecall worktree's `site-call.mjs` with `family.age` set and no cold build) on `taskset -c 10` through `telperion-heavy 4 --threads 1`, stderr kept per row. No row needed a rerun.
- Sizes: `flat-ages.sh sizes job1 <preset> <ages...>`, the native example at seed 1, off, at 8 threads.
- `python3 flat_ages_summary.py raw/flat/ages/site/site.jsonl raw/flat/ages/job1/size-*.txt`.

## Not measured

- Each of job 1's changes alone; job 1's effect on the off path's instructions beyond the pairs above (0.002e9 to 0.07e9 apart, within run-to-run spread).
- A `Member`'s size in bytes (estimated from its fields).
- The gate: only the narrow tests named above.
- The Wasm call below age 15 (30 for telperion and laurelin), and at the sizes in Wasm (the sizes are native, off).
- The cold call (one-time instantiation and first build); only warm medians.

## Questions for the host

1. **Job 2 (b) changes nothing.** The record holds only its base section of the built wood, which the first straight node already takes. The oak stays at -2.63% against the 1% bar. Is a record that also keeps its last unit's sections (a ring per unit per year it stands open, which is a replay of the wood on a few phytomers) wanted, or another reading of the plan?
2. **The birch's 26 clusters** fall at the conversion's `FINEST` and `SHORTEST` thresholds on shoots 0.2 to 0.3 mm thick. The leaves are within 0.1%. Is that accepted as the straight shoot's tolerance, or should the straight nodes carry the built radius at those thresholds?
3. **Job 1's remaining bookkeeping** is the work per record let go (about 7,600 a year on the oak at 39) and per new member framed, not the scans. A slimmer record (the per-unit lists moved out, or records let go in place) would cut the moves; is that worth a change to the record's layout?

## Friction

One entry in `FRICTION.md`, 19 Nov 01:52: the kinds probe's whole-pass parts read as scans.
