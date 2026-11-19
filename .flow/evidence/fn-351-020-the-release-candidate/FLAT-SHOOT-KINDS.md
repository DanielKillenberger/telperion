# The flat shoot: the remaining cost by kind, growth by year, and the twig mark, 19 Nov 2026

Measured by a dispatched Opus worker between 01:17 and 01:35 on 19 Nov, on branch `fn-351-flat-shoot` in `.worktrees/flat` (local only), after `FLAT-SHOOT-RESULT.md` and `FLAT-SHOOT-DESIGN.md` sections 9 to 11. Commits `4f3eb7b8e` (the probe, the classes, the years mode, the twig mark), `22242b324` (the tip-key test and the summary scripts) and `647e9dbb4` (the probe's book on the calling thread). Raw output under `.worktrees/flat/.flow/evidence/fn-351-020-the-release-candidate/raw/flat/kinds/`; the full generated tables are appendices A and B below.

**Tags.** [ticks]: the time-stamp counter summed per axis inside a per-axis loop. [model]: a part's measured ticks split by item counts. [measured]: a run. [arithmetic]: computed here. [code]: read in source. [unknown]: not determined.

## In short

- **Oak at 40/1001 with the switch on (0.444 s: six passes 0.337, settle 0.107).** The twig (PA 13) carries 0.169 s, the branch (PA 9) 0.061 s, the members' own year (PA 14) 0.072 s. Not owned by any axis: retirement 0.027 s (54% of Balance), framing and depositing the members 0.024 s (34% of Sketch), the wood pass's tree walk 0.008 s, the members' allotment scratch 0.008 s, the settle's copy 0.010 s and its reading of the held members 0.010 s, Merge 0.015 s.
- **[arithmetic] If PA 12 and 13 cost nothing** (class (b) on the oak), the on run would take **0.272 s**: an upper bound, since their own record machinery is not added back. If every axis shorter than a cell when last laid cost nothing (ticked passes only), **0.341 s**.
- **Classes from the loaded tables:** (b) admits the oak's 12 and 13, the spruce's 11 and the ordinary tree's 12 and 13; (c) keeps the oak's 12 and 13, the spruce's 11 and the ordinary tree's 12. The beech, birch, date palm, telperion and laurelin have no PA in (b).
- **Growth by year:** cost rises steeply with age; half of the 40 years' time is spent in years 33 to 36 on every 40-year tree, and in year 68 or 69 of telperion's 82 and laurelin's 80. The site's call uses age 40 for six presets, 82 for telperion and 80 for laurelin.
- **Twig mark:** the oak goes from +34.1% to **-2.63%** (bar 1%, still missed), the spruce passes (-0.34%), and the birch now **misses at -1.05%** (it was -0.10%). Foliage flags pass on all three. A test confirms each straight tip node carries the built shoot's last-phytomer key on every kept member (oak at 20 and birch at 15). Per the instruction, I stopped here and did not change the plan.

## Method

**The probe** (`crates/telperion-space/src/kinds_probe.rs`, compiled only with `flat-shoot`; without the feature, `kinds_probe_off.rs` turns every hook into nothing). It is enabled by `FLAT_KINDS=1` in the `members` example. With it off, each hook costs one relaxed atomic load. The switch-off digest of the oak at 40/1001 stays `8411091564324910132` in this binary [measured, twice: before and after the last probe change].

| Pass | Per PA | Method |
|---|---|---|
| Units | apex-years, units that laid a node, nodes laid; members: member-years and nodes decided | [ticks] around each apex's `advance` (`parallel.rs`) and each member's year (`flat/step.rs`) |
| Sketch | axes drawn and phytomers laid, axes framed, leaves deposited | [ticks] around each axis's `draw`, `pencil` and deposit loop |
| Balance | working-set entries | [ticks] around each entry's own terms and its lateral; the members' terms inside `own` are a named part |
| Wood | axes laid and their phytomers | [ticks] around each axis's closure in `girth::lay_with` (the members' leaf handed to their bearer's nodes is inside it) |
| Allot | working-set entries | [model] the split and `sizes` split by entries |
| ShadeField | deposits, reads | [model] the lattice's deposit and sweep split by deposits, the reads by reads |
| Settle | settled axes and phytomers | [model] the steps (Mark to SagPlace) split by settled phytomers |

The parts that no axis owns (open, retire, compact, walk, the members' passes, the settle's copy, and so on) are timed whole. Each pass's residual is the pass less every share and every named part. All shares come from one probe run. They are applied to the medians of five clean pairs run without the probe (`MEMBERS_TIMED`, one thread, the same binary).

**Disturbance:** the probe run's six passes against the clean medians are 1.08 (oak on), 1.30 (oak off), 1.06 and 1.19 (beech on and off), 1.07 and 1.29 (birch), 1.13 and 1.42 (spruce) [measured]. The off runs carry many more per-item stamps. Item counts are exact and match between the two probe builds.

**Ticks to seconds:** the counter ran at 3.40e9 ticks a second over each run [measured, `KCAL`].

**The short-axis arithmetic:** each axis's ticks are also kept by lineage. A key is the lineage mixed with the PA, so a relay of the same PA shares its axis's record. Each record is marked short when its own laid length (`path_end - root`) was under `CELL` = 0.5 m at its last laying. Only the ticked passes count toward it.

**The profile:** `sample.py` on the oak's on run (`MEMBERS_TIMED`, digest excluded), binned by `flat_bins.py` like section 3 of the result file. Retirement and compaction are added to the bins.

## Job 1: the remaining cost by kind

### Oak at 40, seed 1001, switch on (`Flat::Unbuilt`)

The clean medians of five: the six passes take 0.337 s and the settle 0.107 s, 0.444 s in all. Columns give each PA's share of the pass. Seconds is the sum of those shares times the clean pass seconds.

| PA | Apex-years | Units grown | Nodes laid | Phytomers held at 40 | Units | Sketch | Balance | ShadeField [model] | Wood | Allot [model] | Settle [model] | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 2 TRUNK | 12 | 12 | 98 | 98 | 0.0% | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% | 0.1% | 0.0001 |
| 3 FORK | 2 | 2 | 14 | 14 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0000 |
| 4 LEADER | 6 | 6 | 41 | 41 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0001 |
| 6 LIMB | 100 | 100 | 602 | 602 | 0.2% | 0.2% | 0.0% | 0.1% | 0.3% | 0.3% | 0.3% | 0.0009 |
| 7 BOUGH | 342 | 342 | 2,037 | 2,037 | 0.4% | 0.6% | 0.0% | 0.3% | 0.7% | 0.5% | 1.1% | 0.0026 |
| 8 SPRIG | 209 | 198 | 985 | 772 | 0.2% | 0.2% | 0.0% | 0.2% | 0.7% | 0.6% | 0.4% | 0.0013 |
| 9 BRANCH | 9,701 | 9,701 | 51,148 | 47,597 | 11.1% | 11.4% | 0.9% | 8.7% | 15.9% | 12.9% | 26.2% | 0.0614 |
| 12 SHOOT | 1,022 | 785 | 3,514 | 2,849 | 0.9% | 0.9% | 0.1% | 0.6% | 0.7% | 1.2% | 1.5% | 0.0041 |
| 13 TWIG | 42,332 | 39,667 | 178,610 | 100,342 | 38.6% | 39.9% | 3.6% | 31.1% | 38.3% | 49.6% | 51.1% | 0.1687 |
| 14 SHORT (members) | 233,905 | | 674,075 | 49,686 records | 43.6% | 0.0% | 0.0% | 42.9% | 0.0% | 0.0% | 0.0% | 0.0715 |
| All PAs | | | | | 95.2% | 53.1% | 4.7% | 84.0% | 56.7% | 65.1% | 80.8% | 0.311 |

The clean pass seconds: Units 0.127, Sketch 0.072, Balance 0.050, ShadeField 0.038, Wood 0.024, Allot 0.027, settle 0.107. The PA names are the engine species' constants (`oak.rs`, `chain.rs`); the presets do not name PAs.

**Costs no axis owns** (in seconds, on the clean pass):

- **Balance (0.050 s):**
  - Retirement: 0.0269 (54%).
  - The totals' walk up beyond the entries' own terms: 0.0068.
  - Deciding the members: 0.0042.
  - Opening the working set: 0.0037.
  - The members' terms: 0.0034.
  - The laterals beyond their entries: 0.0015.
  - The walk: 0.0002.
  - Compaction: 0.0000. It runs at 0.012 s in the off run but at almost nothing with the switch on [measured].
- **Sketch (0.072 s):**
  - Framing the members: 0.0147 (20%).
  - Depositing the members: 0.0094 (13%).
  - The layout beyond the axes (rounds, generations, the pencils kept): 0.0095.
- **ShadeField (0.038 s):** gathering the tips, 0.0061 (16%). The rest is the lattice and the reads, [model] by PA in the table.
- **Wood (0.024 s):**
  - The tree walk, links and height in `lay_with`: 0.0078 (32%).
  - The members' rings: 0.0026.
- **Allot (0.027 s):**
  - The members sized: 0.0038.
  - The members' light: 0.0023.
  - The member sizes set: 0.0017.
  - Residual: 0.0017.
- **Units:** residual 0.0061.
- **Settle (0.107 s):**
  - The grower's copy: 0.0096.
  - The held members' stands and shots: 0.0097.
  - After the last pass: 0.0012.
  - By step: Assign 0.007, Levers 0.008, Place 0.017, SagPlace 0.047, Shed 0.004, Scale 0.002, Thicken 0.0005, Mark 0.0002 (probe run).
- **Outside the six:** Merge 0.0153, ShadeRead 0.0020, Homes 0.0011, Wake 0.0001 (clean).

**[arithmetic]**
- **Class (b), PA 12 and 13, costs nothing:** 0.444 - 0.173 = **0.272 s**. Of the 0.173 s, 0.090 s is [ticks] and 0.082 s [model]. It is an upper bound for making them records, because a record's own year, framing, deposit and allotment scratch are not added back. The members' own year runs about 0.31 µs a member-year here.
- **Every axis shorter than CELL at its last laying costs nothing** (Units, Sketch, Balance and Wood ticks only; 13,462 of 14,181 lineage records are short): 0.444 - 0.104 = **0.341 s**.

**The profile of the on run** (2,443 samples; first matching bin, inline frames):

| Bin | Share |
|---|--:|
| The axes' layout and sag (`geometry::`, `sag::`, trig) | 23.3% |
| Allocator and copies | 14.9% |
| Unit decisions | 14.6% |
| Member records' own code (`flat::`, `retire_flat`, `split_flat`, `retain`) | 10.6% |
| Light | 6.5% |
| Balance and allotment | 2.8% |
| Wood | 2.8% |
| Settle | 0.6% |
| Retirement (`retire`) | 0.3% |
| Compaction | 0.0% |
| Other | 23.5% |

The top physical function in the member bin is `Vec<Member>::retain` in `stand_members` (2.7% of samples). That is where most of the retirement ticks fall: the retire part's 0.027 s and the 0.3% of samples under `retire` itself disagree only because `retire_flat::` matches the member bin first.

### Beech, birch and spruce at 40, seed 1001, switch on

Summed by PA from appendix A, in seconds on the clean pass (six + settle):

| Tree (on total) | Largest axes' PAs | Members (own year) | Notable unattributed |
|---|---|---|---|
| Beech (0.199 s) | 12 SHOOT 0.076, 9 BRANCH 0.024 | 14: 0.048 | Balance: retire 0.004 (32%); Sketch: members' frame 0.004, deposit 0.003; settle: members 0.005, copy 0.004; Merge 0.006 |
| Birch (0.483 s) | 9 BRANCH 0.185, 7 BOUGH 0.024 | 14: 0.130 | Balance: retire 0.028 (54%); Sketch: members' frame 0.014, deposit 0.015; settle: members 0.010, copy 0.008; Merge 0.015 |
| Spruce (2.388 s) | 10 BRANCHLET 0.803, 11 SPUR 0.223 | 12: 0.372 | Balance: retire 0.187 (50%); Sketch: members' frame 0.127, deposit 0.081; settle: members 0.040, copy 0.029; Merge 0.086 |

**[arithmetic]**
- Spruce: class (b) PA 11 costs nothing, 2.388 - 0.223 = **2.164 s**. Every axis shorter than CELL costs nothing, **1.820 s**.
- Beech: no class (b) PA. The short axes cost nothing, **0.159 s**.
- Birch: no class (b) PA. The short axes cost nothing, **0.452 s**.

### Switch off, same trees (clean six + settle)

| Tree | Total | Largest PAs |
|---|--:|---|
| Oak | 0.854 s | 14: 0.352, 13: 0.143, 9: 0.054 |
| Beech | 0.490 s | 14: 0.274, 12: 0.069 |
| Birch | 1.049 s | 14: 0.513, 9: 0.151 |
| Spruce | 4.657 s | 12: 1.792, 10: 0.698, 11: 0.194 |

Full tables are in appendix A.

### Classes from the loaded tables (`MEMBERS_CLASSES`, `flat/class.rs`)

The columns: (a) is scope one today (`flat::kinds`). (b) holds when `lasting` bounds the PA's life, its reach bound over that life is at most CELL (0.5 m), and every lateral kind it can make, after `laterals()`, a shade turn (`shade_short` of the drawn kind) and `Species::lived`, is an (a) kind. (c) is (b) with no successor, no relay (`relay`, `relay_ended` or `relay_failed`) and no sleeping bud. The windows are each preset's at its preset age.

| Preset | PA | (a) | (b) | (c) | Reach bound, m | Life | Makes | Why it fails |
|---|---|:-:|:-:|:-:|--:|--:|---|---|
| Oak | 12 SHOOT | | yes | yes | 0.39 | 7 | 14 | |
| Oak | 13 TWIG | | yes | yes | 0.39 | 8 | 14 | |
| Oak | 14 SHORT | yes | yes | yes | 0.09 | 3 | | |
| Oak, near miss | 9 BRANCH | | | | 1.22 | none | 9, 13, 14 | lasting none; reach 1.224; makes 9 and 13; successor; relay |
| Spruce | 11 SPUR | | yes | yes | 0.32 | 42 | 12 | |
| Spruce | 12 SHOOT | yes | yes | yes | 0.08 | 2 | | |
| Spruce, near miss | 10 BRANCHLET | | | | 0.80 | 52 | 12 | reach 0.800 > cell; successor |
| Beech | 14 SHORT | yes | yes | yes | 0.36 | 12 | | |
| Beech, near miss | 12 SHOOT | | | | 0.86 | 17 | 14 | reach 0.860 > cell |
| Birch | 14 SHORT | yes | yes | yes | 0.05 | 6 | | |
| Birch, nearest | 9 BRANCH | | | | 7.34 | none | 9, 14 | lasting none; reach; makes 9 |
| Ordinary | 12 | | yes | yes | 0.46 | 6 | 14 | |
| Ordinary | 13 | | yes | | 0.20 | 3 | 14 | successor |
| Ordinary | 14 | yes | yes | yes | 0.07 | 2 | | |
| Ordinary, near miss | 11 | | | | 0.62 | 9 | 12 | reach 0.624 > cell; makes 12; successor |
| Ordinary, near miss | 10 | | | | 0.34 | none | 12 | lasting none; makes 12; successor; relay |
| Telperion, laurelin | 14 | yes | yes | yes | 0.36 | 12 | | |
| Telperion, laurelin, near miss | 12 | | | | 0.86 | 17 | 14 | reach 0.860 > cell |
| Date palm | 2 | | | | 61.0 | 150 | | reach |

So section 11's reading holds: the oak's kind 13 has no successor, relay or sleeping bud by its tables. So does its kind 12. Every line is in `raw/flat/kinds/classes-012647.txt`.

## Job 2: the cost of growth by year

Every shipped preset at its preset age, seed 1, one thread, one run each (not medians). Each figure is the six passes summed, from `MEMBERS_YEARS` (the grower grown a year at a time with `grow_to(y)`, which runs the same cycles as one call).

**The site's ages.** In the package, `presetById(id).family.age` (`src/browser/presets.generated.ts`) is what `scripts-probe/site-call.mjs` passes to `engine.build(family, { field: { n: 36 } })`. It is 40 for ordinary, oregon-white-oak, norway-spruce, european-beech, silver-birch and date-palm, 82 for telperion and 80 for laurelin. The example's `default` age reads the same Rust presets.

**When half the time has passed:**

| Preset | Off: half by year (total, s) | On: half by year (total, s) |
|---|---|---|
| Oak (40) | 34 (0.721) | 34 (0.372) |
| Spruce (40) | 33 (3.353) | 34 (1.834) |
| Beech (40) | 36 (0.477) | 35 (0.213) |
| Birch (40) | 34 (0.515) | 34 (0.243) |
| Ordinary (40) | 33 (0.179) | 33 (0.164) |
| Date palm (40) | 24 (0.002) | 23 (0.002) |
| Telperion (82) | 69 (14.830) | 69 (8.244) |
| Laurelin (80) | 68 (13.006) | 68 (7.220) |

**What that means for a young tree, plainly.** The growth's cost is back-loaded:
- A 20-year oak costs 0.055 s off and 0.032 s on, 7.6% and 8.6% of the 40-year total.
- A 30-year oak costs 0.227 s off and 0.120 s on, about a third.
- Telperion at 40 costs 0.47 s off and 0.25 s on, 3% of its 82 years.
- Telperion's year 82 alone (0.64 s off) costs more than its first 40 years together.

The per-preset tables at years 5, 10, ... are in appendix B. The year's own seconds are the difference between cumulative lines. User-space instructions per year were not measured.

## Job 3: the twig mark

**What was built.** A member's last unit is now drawn straight as two nodes when it has two or more phytomers, and as one node otherwise:
- **The first node:** the unit's length less the tip's. Its scale is the last other phytomer's in index order, and its key is the unit's first key.
- **The tip:** the phytomer the full unit's order draw puts last. That is the least `Key(key).child(0).draw()` within the unit's last zone that has nodes, the last index among equal draws (`unit.rs` sorts each zone stably by the draw reversed). The tip takes its own laid length, scale and key.
- **Both nodes** take the last unit's cycle. The taper runs over the nodes. The tip radius is the tip phytomer's scale.
- **Code:** `Member::tip_drawn` (`flat/step.rs`), `Shoot::lean_zone` (`unit.rs`) and `pieces` (`flat/held.rs`).
- **Check:** the test `a_members_straight_tip_is_its_built_shoots_last_phytomer` passes: 5,134 of 5,134 kept members on the oak at 20, and 3,636 of 3,636 on the birch at 15, have the built shoot's last-phytomer key at the straight tip. `grow::flat` passes 7 tests with 1 ignored, at `RAYON_NUM_THREADS=4`.

**Stage B's field comparison again** (`FLAT_FIELD`, the result file's command, `raw/flat/kinds/field-twig-0131.txt`) [measured]:

| Tree | Leaves, straight against built (bar 1%) | Foliage flags (bar 3%) | Wood flags | Stage B before the ruling |
|---|---|---|---|---|
| Oak 40, seed 1001 | 38,116 against 39,145: **-2.63%, missed** | 21 of 3,861, 0.54%: met | 17 of 3,851, 0.44% | +34.1%; 1.29% |
| Spruce 40, seed 1 | 3,473,109 against 3,484,995: -0.34%, met | 1 of 3,128, 0.03%: met | 5 of 2,967 | -0.55%; 0.06% |
| Birch 40, seed 1 | 75,314 against 76,109: **-1.05%, missed** | 1 of 2,290, 0.04%: met | 0 of 2,424 | -0.10%; 0.04% |

**Why the oak's leaves miss** [measured, the result file's breakdown]:

| Oak 40/1001 | Straight | Built | Off |
|---|--:|--:|--:|
| Grown wood | 2,689.7 m | 2,688.1 m | 2,684.0 m |
| Bearing runs | 32,649 | 32,596 | 32,607 |
| Nodes with any retention | 32,683 | 50,337 | 50,487 |
| Wood in bearing runs | 580.6 m | 607.0 m | 607.6 m |
| Wood thicker than the plan's slender bound | 2,109.1 m | 2,081.0 m | 2,076.5 m |
| Slender inner wood | 386.2 m | 418.7 m | 419.1 m |
| Kept stations (plan leaves) | 38,116 | 39,145 | 39,252 |

The tree with no member drawn keeps 13,708 stations, so the members' own stations are 24,408 straight against 25,437 built (-4.0%). The bearing runs now agree to within 0.2%. The deficit is wood: 26.4 m less of it in bearing runs (-4.4%), and 28 m more wood counted thicker than slender. A reading, not checked: the straight tip node's radius is the end of a linear taper from the base section, which may leave some tip nodes above the slender bound that the built shoot's own thinner tip phytomers fall under.

**The birch now misses.** Its straight tree places 22,449 clusters holding 67,347 leaves, against 22,714 holding 68,142 built: 265 fewer clusters. Every kept member's tip key matches the built shoot's (the test above), so a wrong tip key is ruled out. Why the clusters fall is [unknown]. Before the ruling, the birch's straight count was within 0.1%. As instructed, nothing in the plan was changed.

## Commands

All from `.worktrees/flat/.flow/evidence/fn-351-020-the-release-candidate/`, one thread through the queue:
- `flat-kinds.sh build` builds the `members` example with `flat-shoot` (`telperion-heavy 8 --threads 8`).
- `flat-kinds.sh classes`
- `flat-kinds.sh probe <preset> 40 1001`, run with `FLAT_KINDS=1 MEMBERS_TIMED=1`, off and flat.
- `flat-kinds.sh timed <preset> 40 1001 5`
- `flat-kinds.sh profile oregon-white-oak 40 1001`, then `python3 flat_bins.py <tsv>`.
- `flat-kinds.sh years <preset> 1`
- `python3 flat_kinds.py <probe> <timed> [b-kinds]` and `python3 flat_years.py <off> <flat>`. Their outputs are `raw/flat/kinds/summary-kinds-0134.md` and `summary-years-0134.md`.
- Field: `FLAT_FIELD="oregon-white-oak:40:1001 norway-spruce:40:1 silver-birch:40:1" telperion-heavy 8 --threads 8 -- cargo test --profile ci -p telperion-core --features flat-shoot --lib flat_field -- --ignored --nocapture`.
- Tests: `RAYON_NUM_THREADS=4 telperion-heavy 8 --threads 8 -- cargo test --profile ci -p telperion-space --features flat-shoot --lib grow::flat`.
- Switch-off digest: `members-bin oregon-white-oak 40 1001 off` printed `DIGEST 8411091564324910132`.

## Not measured

- **User-space instructions per year** (job 2). Each year's figure is a single run, not a median.
- **The probe's disturbance by pass:** only the six-pass totals are compared. The ShadeField, Allot and settle splits by PA are [model], not [ticks].
- **Per-axis attribution of the settle**, and of the lattice sweep.
- **The short-axis arithmetic covers the ticked passes only.** A relay shares its axis's lineage record.
- **The classes were read at each preset's own windows**, not the probe's seed. Telperion and laurelin share a table, so their rows are one line.
- **The cause of the birch's cluster deficit** after the twig change.
- **The gate:** only the narrow tests named above were run.

## Questions for the host

1. **Twig mark, the oak (-2.63%).** The ruling turns +34.1% into -2.63%, still outside the bar. The deficit is wood in bearing runs: 580.6 m against 607.0 m. Should the straight tip's radius follow the tip phytomer's own section rather than the base-to-tip taper, or is a different reading of the plan needed? This is the plan's decision, so I did not touch it.
2. **Twig mark, the birch (-1.05%, was -0.10%).** With the built tip key, the birch's clustered shorts give 265 fewer clusters. Is the ruling meant for clustered kinds too, or only for kinds that bear stations along their length?
3. **What is left on the oak is not mostly the twig.** The twig is 0.169 of 0.444 s. Retirement (0.027 s, mostly `stand_members`' `retain`), framing and depositing the members (0.024 s), the settle's copy and held members (0.019 s) and Merge (0.015 s) are all record or bookkeeping costs that scope two would not remove, and the members' own year is 0.072 s. Does scope two (12 and 13 as records, at most 0.272 s by the upper bound) still come next, or the member machinery first?

## Friction

None recorded. The probe's first build took a lock per item and disturbed the spruce's off run by 49%. Moving the book onto the calling thread (`647e9dbb4`) brought that down to 42%. The cost was my own design choice, not a fixable process fault.

---

## Appendix A: every tree's table, off and on (`flat_kinds.py`)

### oregon-white-oak 40 1001 members off (off); clean medians of 5: six 0.640 s, settle 0.214 s, total 0.854 s; probe run six 0.831 s, settle 0.214 s

| PA | Apex-years | Units grown | Nodes laid | Phytomers held | Units | Sketch | Balance | ShadeField | Wood | Allot | Settle | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 2 TRUNK | 12 | 12 | 98 | 98 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0001 |
| 3 FORK | 2 | 2 | 14 | 14 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0000 |
| 4 LEADER | 6 | 6 | 41 | 41 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0001 |
| 6 LIMB | 100 | 100 | 602 | 602 | 0.2% | 0.1% | 0.0% | 0.1% | 0.1% | 0.1% | 0.2% | 0.0009 |
| 7 BOUGH | 342 | 342 | 2,037 | 2,037 | 0.3% | 0.2% | 0.0% | 0.2% | 0.2% | 0.1% | 0.6% | 0.0025 |
| 8 SPRIG | 209 | 198 | 985 | 772 | 0.2% | 0.1% | 0.0% | 0.1% | 0.2% | 0.2% | 0.2% | 0.0012 |
| 9 BRANCH | 9,701 | 9,701 | 51,168 | 47,611 | 7.3% | 4.3% | 0.3% | 4.4% | 5.6% | 3.5% | 12.6% | 0.0553 |
| 12 SHOOT | 1,022 | 785 | 3,514 | 2,849 | 0.5% | 0.3% | 0.0% | 0.3% | 0.3% | 0.3% | 0.7% | 0.0035 |
| 13 TWIG | 42,333 | 39,658 | 178,569 | 100,407 | 24.8% | 14.7% | 1.4% | 15.7% | 14.4% | 13.5% | 24.7% | 0.1468 |
| 14 SHORT | 233,897 | 168,795 | 675,072 | 225,298 | 62.0% | 41.6% | 5.8% | 63.0% | 28.0% | 54.8% | 49.1% | 0.3640 |
| all PAs | | | | | 95.3% | 61.2% | 7.6% | 83.7% | 48.9% | 72.6% | 88.2% | 0.5744 |

Unattributed (probe ticks scaled to the clean pass seconds):

- Units: residual (the pass less every share above) 0.0083 s (4.7%)
- Sketch: `sketch: layout beyond axes (rounds, generations, pencils kept)` 0.0694 s (38.8% of the pass)
- Sketch: residual (the pass less every share above) 0.0000 s (0.0%)
- Balance: `balance: compact` 0.0134 s (10.0% of the pass)
- Balance: `balance: laterals beyond entries` 0.0068 s (5.1% of the pass)
- Balance: `balance: members' terms` 0.0064 s (4.7% of the pass)
- Balance: `balance: open` 0.0099 s (7.3% of the pass)
- Balance: `balance: retire` 0.0612 s (45.4% of the pass)
- Balance: `balance: totals beyond own terms (the walk up)` 0.0245 s (18.2% of the pass)
- Balance: `balance: walk` 0.0006 s (0.4% of the pass)
- Balance: residual (the pass less every share above) 0.0018 s (1.3%)
- ShadeField: `shade: tips gathered` 0.0084 s (16.2% of the pass)
- ShadeField: residual (the pass less every share above) 0.0000 s (0.1%)
- Wood: `wood: lay beyond axes (links, tree, height)` 0.0360 s (51.0% of the pass)
- Wood: residual (the pass less every share above) 0.0000 s (0.0%)
- Allot: residual (the pass less every share above) 0.0070 s (27.4%)
- Settle: `settle: after the last pass` 0.0013 s (0.6% of the pass)
- Settle: `settle: build` 0.0000 s (0.0% of the pass)
- Settle: `settle: copy` 0.0240 s (11.2% of the pass)
- Settle: `settle: members held or built` 0.0000 s (0.0% of the pass)
- Settle: residual (the pass less every share above) 0.0000 s (0.0%)
- outside the six: `wake` 0.0000 s (probe run)
- outside the six: Pass(Homes) 0.0058 s (clean)
- outside the six: Pass(Merge) 0.0174 s (clean)
- outside the six: Pass(Wake) 0.0001 s (clean)
- outside the six: Pass(ShadeRead) 0.0005 s (clean)

[arithmetic] every axis shorter than CELL at its last laying costs nothing (Units, Sketch, Balance, Wood ticks only; 135,527 of 136,236 lineages): 0.854 - 0.308 = **0.545 s**

### oregon-white-oak 40 1001 members flat (flat); clean medians of 5: six 0.337 s, settle 0.107 s, total 0.444 s; probe run six 0.364 s, settle 0.106 s

| PA | Apex-years | Units grown | Nodes laid | Phytomers held | Units | Sketch | Balance | ShadeField | Wood | Allot | Settle | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 2 TRUNK | 12 | 12 | 98 | 98 | 0.0% | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% | 0.1% | 0.0001 |
| 3 FORK | 2 | 2 | 14 | 14 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0000 |
| 4 LEADER | 6 | 6 | 41 | 41 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0001 |
| 6 LIMB | 100 | 100 | 602 | 602 | 0.2% | 0.2% | 0.0% | 0.1% | 0.3% | 0.3% | 0.3% | 0.0009 |
| 7 BOUGH | 342 | 342 | 2,037 | 2,037 | 0.4% | 0.6% | 0.0% | 0.3% | 0.7% | 0.5% | 1.1% | 0.0026 |
| 8 SPRIG | 209 | 198 | 985 | 772 | 0.2% | 0.2% | 0.0% | 0.2% | 0.7% | 0.6% | 0.4% | 0.0013 |
| 9 BRANCH | 9,701 | 9,701 | 51,148 | 47,597 | 11.1% | 11.4% | 0.9% | 8.7% | 15.9% | 12.9% | 26.2% | 0.0614 |
| 12 SHOOT | 1,022 | 785 | 3,514 | 2,849 | 0.9% | 0.9% | 0.1% | 0.6% | 0.7% | 1.2% | 1.5% | 0.0041 |
| 13 TWIG | 42,332 | 39,667 | 178,610 | 100,342 | 38.6% | 39.9% | 3.6% | 31.1% | 38.3% | 49.6% | 51.1% | 0.1687 |
| 14 SHORT | 233,905 | member | 674,075 | 49,686 records | 43.6% | 0.0% | 0.0% | 42.9% | 0.0% | 0.0% | 0.0% | 0.0715 |
| all PAs | | | | | 95.2% | 53.1% | 4.7% | 84.0% | 56.7% | 65.1% | 80.8% | 0.3109 |

Unattributed (probe ticks scaled to the clean pass seconds):

- Units: residual (the pass less every share above) 0.0061 s (4.8%)
- Sketch: `sketch: deposit members` 0.0094 s (13.2% of the pass)
- Sketch: `sketch: frame members` 0.0147 s (20.5% of the pass)
- Sketch: `sketch: layout beyond axes (rounds, generations, pencils kept)` 0.0095 s (13.2% of the pass)
- Sketch: residual (the pass less every share above) 0.0000 s (0.0%)
- Balance: `balance: compact` 0.0000 s (0.0% of the pass)
- Balance: `balance: decide members` 0.0042 s (8.5% of the pass)
- Balance: `balance: laterals beyond entries` 0.0015 s (3.0% of the pass)
- Balance: `balance: members' terms` 0.0034 s (6.8% of the pass)
- Balance: `balance: open` 0.0037 s (7.5% of the pass)
- Balance: `balance: retire` 0.0269 s (54.3% of the pass)
- Balance: `balance: totals beyond own terms (the walk up)` 0.0068 s (13.8% of the pass)
- Balance: `balance: walk` 0.0002 s (0.4% of the pass)
- Balance: residual (the pass less every share above) 0.0005 s (1.0%)
- ShadeField: `shade: tips gathered` 0.0061 s (15.9% of the pass)
- ShadeField: residual (the pass less every share above) 0.0000 s (0.1%)
- Wood: `wood: lay beyond axes (links, tree, height)` 0.0078 s (32.4% of the pass)
- Wood: `wood: member rings` 0.0026 s (10.9% of the pass)
- Wood: residual (the pass less every share above) 0.0000 s (0.0%)
- Allot: `allot: light members` 0.0023 s (8.5% of the pass)
- Allot: `allot: members sized` 0.0038 s (13.9% of the pass)
- Allot: `allot: set member sizes` 0.0017 s (6.3% of the pass)
- Allot: residual (the pass less every share above) 0.0017 s (6.2%)
- Settle: `settle: after the last pass` 0.0012 s (1.2% of the pass)
- Settle: `settle: build` 0.0000 s (0.0% of the pass)
- Settle: `settle: copy` 0.0096 s (9.0% of the pass)
- Settle: `settle: members held or built` 0.0097 s (9.1% of the pass)
- Settle: residual (the pass less every share above) 0.0000 s (0.0%)
- outside the six: `wake` 0.0000 s (probe run)
- outside the six: Pass(Homes) 0.0011 s (clean)
- outside the six: Pass(Merge) 0.0153 s (clean)
- outside the six: Pass(Wake) 0.0001 s (clean)
- outside the six: Pass(ShadeRead) 0.0020 s (clean)

[arithmetic] class (b) kinds [12, 13] cost nothing: 0.444 - 0.173 = **0.272 s** (of which ticks-attributed 0.090 s, count-modelled 0.082 s)
[arithmetic] every axis shorter than CELL at its last laying costs nothing (Units, Sketch, Balance, Wood ticks only; 13,462 of 14,181 lineages): 0.444 - 0.104 = **0.341 s**

### european-beech 40 1001 members off (off); clean medians of 5: six 0.325 s, settle 0.165 s, total 0.490 s; probe run six 0.389 s, settle 0.164 s

| PA | Apex-years | Units grown | Nodes laid | Phytomers held | Units | Sketch | Balance | ShadeField | Wood | Allot | Settle | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 2 TRUNK | 9 | 9 | 63 | 63 | 0.0% | 0.0% | 0.0% | 0.0% | 0.1% | 0.1% | 0.0% | 0.0001 |
| 4 LEADER | 31 | 31 | 185 | 185 | 0.1% | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% | 0.0% | 0.0002 |
| 6 LIMB | 130 | 130 | 772 | 772 | 0.2% | 0.2% | 0.0% | 0.1% | 0.2% | 0.1% | 0.2% | 0.0009 |
| 7 BOUGH | 173 | 173 | 1,038 | 1,038 | 0.3% | 0.2% | 0.0% | 0.1% | 0.2% | 0.2% | 0.3% | 0.0012 |
| 8 SPUR | 136 | 135 | 813 | 813 | 0.3% | 0.2% | 0.0% | 0.1% | 0.1% | 0.0% | 0.2% | 0.0009 |
| 9 BRANCH | 3,619 | 3,393 | 22,078 | 21,014 | 6.1% | 3.4% | 0.4% | 2.9% | 3.8% | 1.7% | 5.6% | 0.0220 |
| 12 SHOOT | 22,499 | 21,227 | 74,409 | 60,003 | 18.2% | 13.2% | 3.4% | 10.5% | 15.0% | 13.2% | 15.5% | 0.0701 |
| 14 SHORT | 144,906 | 128,498 | 513,828 | 275,002 | 70.0% | 46.0% | 10.8% | 71.6% | 45.2% | 42.7% | 65.6% | 0.2790 |
| all PAs | | | | | 95.1% | 63.1% | 14.8% | 85.3% | 64.6% | 58.0% | 87.6% | 0.3743 |

Unattributed (probe ticks scaled to the clean pass seconds):

- Units: residual (the pass less every share above) 0.0055 s (4.9%)
- Sketch: `sketch: layout beyond axes (rounds, generations, pencils kept)` 0.0327 s (36.8% of the pass)
- Sketch: residual (the pass less every share above) 0.0000 s (0.0%)
- Balance: `balance: compact` 0.0024 s (6.0% of the pass)
- Balance: `balance: laterals beyond entries` 0.0029 s (7.4% of the pass)
- Balance: `balance: members' terms` 0.0020 s (5.0% of the pass)
- Balance: `balance: open` 0.0032 s (8.0% of the pass)
- Balance: `balance: retire` 0.0121 s (30.8% of the pass)
- Balance: `balance: totals beyond own terms (the walk up)` 0.0098 s (24.8% of the pass)
- Balance: `balance: walk` 0.0003 s (0.9% of the pass)
- Balance: residual (the pass less every share above) 0.0010 s (2.4%)
- ShadeField: `shade: tips gathered` 0.0050 s (14.6% of the pass)
- ShadeField: residual (the pass less every share above) 0.0000 s (0.1%)
- Wood: `wood: lay beyond axes (links, tree, height)` 0.0143 s (35.3% of the pass)
- Wood: residual (the pass less every share above) 0.0000 s (0.0%)
- Allot: residual (the pass less every share above) 0.0043 s (42.0%)
- Settle: `settle: after the last pass` 0.0008 s (0.5% of the pass)
- Settle: `settle: build` 0.0000 s (0.0% of the pass)
- Settle: `settle: copy` 0.0197 s (11.9% of the pass)
- Settle: `settle: members held or built` 0.0000 s (0.0% of the pass)
- Settle: residual (the pass less every share above) -0.0000 s (-0.0%)
- outside the six: `wake` 0.0000 s (probe run)
- outside the six: Pass(Homes) 0.0034 s (clean)
- outside the six: Pass(Merge) 0.0068 s (clean)
- outside the six: Pass(Wake) 0.0000 s (clean)
- outside the six: Pass(ShadeRead) 0.0003 s (clean)

[arithmetic] every axis shorter than CELL at its last laying costs nothing (Units, Sketch, Balance, Wood ticks only; 42,169 of 42,520 lineages): 0.490 - 0.187 = **0.304 s**

### european-beech 40 1001 members flat (flat); clean medians of 5: six 0.144 s, settle 0.055 s, total 0.199 s; probe run six 0.153 s, settle 0.054 s

| PA | Apex-years | Units grown | Nodes laid | Phytomers held | Units | Sketch | Balance | ShadeField | Wood | Allot | Settle | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 2 TRUNK | 9 | 9 | 63 | 63 | 0.0% | 0.1% | 0.0% | 0.0% | 0.2% | 0.3% | 0.1% | 0.0001 |
| 4 LEADER | 31 | 31 | 185 | 185 | 0.1% | 0.1% | 0.0% | 0.1% | 0.2% | 0.1% | 0.2% | 0.0002 |
| 6 LIMB | 130 | 130 | 772 | 772 | 0.3% | 0.6% | 0.1% | 0.2% | 0.6% | 0.5% | 0.8% | 0.0010 |
| 7 BOUGH | 173 | 173 | 1,038 | 1,038 | 0.4% | 0.7% | 0.1% | 0.3% | 0.7% | 0.6% | 1.1% | 0.0012 |
| 8 SPUR | 136 | 135 | 813 | 813 | 0.3% | 0.5% | 0.0% | 0.3% | 0.3% | 0.1% | 0.8% | 0.0009 |
| 9 BRANCH | 3,616 | 3,390 | 22,059 | 20,995 | 9.6% | 10.9% | 1.1% | 6.9% | 11.9% | 5.9% | 21.3% | 0.0241 |
| 12 SHOOT | 22,446 | 21,170 | 74,210 | 59,739 | 29.9% | 40.2% | 8.0% | 24.5% | 42.1% | 45.8% | 58.6% | 0.0762 |
| 14 SHORT | 144,563 | member | 512,531 | 20,022 records | 55.1% | 0.0% | 0.0% | 55.6% | 0.0% | 0.0% | 0.0% | 0.0479 |
| all PAs | | | | | 95.7% | 53.0% | 9.4% | 87.9% | 56.0% | 53.4% | 82.9% | 0.1517 |

Unattributed (probe ticks scaled to the clean pass seconds):

- Units: residual (the pass less every share above) 0.0028 s (4.3%)
- Sketch: `sketch: deposit members` 0.0030 s (11.5% of the pass)
- Sketch: `sketch: frame members` 0.0038 s (14.3% of the pass)
- Sketch: `sketch: layout beyond axes (rounds, generations, pencils kept)` 0.0056 s (21.1% of the pass)
- Sketch: residual (the pass less every share above) 0.0000 s (0.1%)
- Balance: `balance: compact` 0.0000 s (0.0% of the pass)
- Balance: `balance: decide members` 0.0019 s (14.4% of the pass)
- Balance: `balance: laterals beyond entries` 0.0008 s (5.6% of the pass)
- Balance: `balance: members' terms` 0.0010 s (7.0% of the pass)
- Balance: `balance: open` 0.0013 s (9.6% of the pass)
- Balance: `balance: retire` 0.0043 s (31.9% of the pass)
- Balance: `balance: totals beyond own terms (the walk up)` 0.0026 s (19.4% of the pass)
- Balance: `balance: walk` 0.0001 s (0.8% of the pass)
- Balance: residual (the pass less every share above) 0.0003 s (1.9%)
- ShadeField: `shade: tips gathered` 0.0026 s (11.9% of the pass)
- ShadeField: residual (the pass less every share above) 0.0000 s (0.1%)
- Wood: `wood: lay beyond axes (links, tree, height)` 0.0035 s (33.8% of the pass)
- Wood: `wood: member rings` 0.0011 s (10.1% of the pass)
- Wood: residual (the pass less every share above) 0.0000 s (0.1%)
- Allot: `allot: light members` 0.0010 s (13.8% of the pass)
- Allot: `allot: members sized` 0.0006 s (8.7% of the pass)
- Allot: `allot: set member sizes` 0.0008 s (11.7% of the pass)
- Allot: residual (the pass less every share above) 0.0009 s (12.4%)
- Settle: `settle: after the last pass` 0.0004 s (0.8% of the pass)
- Settle: `settle: build` 0.0000 s (0.0% of the pass)
- Settle: `settle: copy` 0.0044 s (8.0% of the pass)
- Settle: `settle: members held or built` 0.0046 s (8.3% of the pass)
- Settle: residual (the pass less every share above) -0.0000 s (-0.0%)
- outside the six: `wake` 0.0000 s (probe run)
- outside the six: Pass(Homes) 0.0005 s (clean)
- outside the six: Pass(Merge) 0.0058 s (clean)
- outside the six: Pass(Wake) 0.0000 s (clean)
- outside the six: Pass(ShadeRead) 0.0009 s (clean)

[arithmetic] every axis shorter than CELL at its last laying costs nothing (Units, Sketch, Balance, Wood ticks only; 7,211 of 7,563 lineages): 0.199 - 0.040 = **0.159 s**

### silver-birch 40 1001 members off (off); clean medians of 5: six 0.812 s, settle 0.237 s, total 1.049 s; probe run six 1.048 s, settle 0.242 s

| PA | Apex-years | Units grown | Nodes laid | Phytomers held | Units | Sketch | Balance | ShadeField | Wood | Allot | Settle | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 2 TRUNK | 5 | 5 | 71 | 71 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0001 |
| 3 YOUNG | 9 | 9 | 85 | 85 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0001 |
| 4 LEADER | 26 | 26 | 246 | 246 | 0.1% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.1% | 0.0004 |
| 5 TOP | 0 | 0 | 0 | 0 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0000 |
| 6 LIMB | 237 | 237 | 1,908 | 1,908 | 0.2% | 0.1% | 0.0% | 0.1% | 0.2% | 0.1% | 0.4% | 0.0022 |
| 7 BOUGH | 2,948 | 2,948 | 17,818 | 17,818 | 2.1% | 1.4% | 0.1% | 1.2% | 1.5% | 0.6% | 4.1% | 0.0206 |
| 8 SPRIG | 817 | 784 | 4,705 | 3,465 | 0.5% | 0.2% | 0.0% | 0.3% | 0.5% | 0.2% | 0.8% | 0.0044 |
| 9 BRANCH | 37,710 | 32,820 | 164,400 | 115,306 | 17.4% | 12.6% | 1.3% | 11.5% | 13.6% | 6.8% | 25.1% | 0.1551 |
| 14 SHORT | 402,498 | 346,615 | 866,545 | 298,300 | 73.8% | 45.8% | 9.6% | 66.3% | 39.3% | 49.0% | 56.3% | 0.5266 |
| all PAs | | | | | 94.2% | 60.2% | 11.0% | 79.5% | 55.2% | 56.7% | 86.8% | 0.7094 |

Unattributed (probe ticks scaled to the clean pass seconds):

- Units: residual (the pass less every share above) 0.0138 s (5.8%)
- Sketch: `sketch: layout beyond axes (rounds, generations, pencils kept)` 0.0901 s (39.8% of the pass)
- Sketch: residual (the pass less every share above) 0.0000 s (0.0%)
- Balance: `balance: compact` 0.0103 s (6.9% of the pass)
- Balance: `balance: laterals beyond entries` 0.0090 s (6.0% of the pass)
- Balance: `balance: members' terms` 0.0116 s (7.7% of the pass)
- Balance: `balance: open` 0.0102 s (6.8% of the pass)
- Balance: `balance: retire` 0.0573 s (38.3% of the pass)
- Balance: `balance: totals beyond own terms (the walk up)` 0.0309 s (20.7% of the pass)
- Balance: `balance: walk` 0.0009 s (0.6% of the pass)
- Balance: residual (the pass less every share above) 0.0031 s (2.1%)
- ShadeField: `shade: tips gathered` 0.0151 s (20.5% of the pass)
- ShadeField: residual (the pass less every share above) 0.0000 s (0.0%)
- Wood: `wood: lay beyond axes (links, tree, height)` 0.0453 s (44.7% of the pass)
- Wood: residual (the pass less every share above) 0.0000 s (0.0%)
- Allot: residual (the pass less every share above) 0.0103 s (43.3%)
- Settle: `settle: after the last pass` 0.0014 s (0.6% of the pass)
- Settle: `settle: build` 0.0000 s (0.0% of the pass)
- Settle: `settle: copy` 0.0298 s (12.6% of the pass)
- Settle: `settle: members held or built` 0.0000 s (0.0% of the pass)
- Settle: residual (the pass less every share above) -0.0000 s (-0.0%)
- outside the six: `wake` 0.0013 s (probe run)
- outside the six: Pass(Homes) 0.0089 s (clean)
- outside the six: Pass(Merge) 0.0148 s (clean)
- outside the six: Pass(Wake) 0.0012 s (clean)
- outside the six: Pass(ShadeRead) 0.0010 s (clean)

[arithmetic] every axis shorter than CELL at its last laying costs nothing (Units, Sketch, Balance, Wood ticks only; 124,843 of 129,032 lineages): 1.049 - 0.362 = **0.686 s**

### silver-birch 40 1001 members flat (flat); clean medians of 5: six 0.378 s, settle 0.105 s, total 0.483 s; probe run six 0.406 s, settle 0.105 s

| PA | Apex-years | Units grown | Nodes laid | Phytomers held | Units | Sketch | Balance | ShadeField | Wood | Allot | Settle | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 2 TRUNK | 5 | 5 | 71 | 71 | 0.0% | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% | 0.0% | 0.0001 |
| 3 YOUNG | 9 | 9 | 85 | 85 | 0.0% | 0.0% | 0.0% | 0.0% | 0.1% | 0.0% | 0.1% | 0.0001 |
| 4 LEADER | 26 | 26 | 246 | 246 | 0.0% | 0.1% | 0.0% | 0.0% | 0.1% | 0.0% | 0.2% | 0.0003 |
| 5 TOP | 0 | 0 | 0 | 0 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0000 |
| 6 LIMB | 237 | 237 | 1,908 | 1,908 | 0.3% | 0.5% | 0.0% | 0.2% | 0.7% | 0.4% | 1.2% | 0.0025 |
| 7 BOUGH | 2,948 | 2,948 | 17,818 | 17,818 | 3.4% | 4.9% | 0.3% | 2.3% | 6.1% | 4.0% | 11.1% | 0.0240 |
| 8 SPRIG | 817 | 784 | 4,705 | 3,465 | 0.7% | 0.9% | 0.1% | 0.6% | 2.2% | 1.4% | 2.1% | 0.0051 |
| 9 BRANCH | 37,695 | 32,803 | 164,322 | 115,286 | 30.5% | 44.9% | 3.7% | 21.8% | 49.7% | 46.2% | 68.0% | 0.1852 |
| 14 SHORT | 402,226 | member | 865,822 | 50,003 records | 60.5% | 0.0% | 0.0% | 60.2% | 0.0% | 0.0% | 0.0% | 0.1304 |
| all PAs | | | | | 95.5% | 51.3% | 4.1% | 85.2% | 58.9% | 52.1% | 82.6% | 0.3477 |

Unattributed (probe ticks scaled to the clean pass seconds):

- Units: residual (the pass less every share above) 0.0071 s (4.5%)
- Sketch: `sketch: deposit members` 0.0147 s (20.7% of the pass)
- Sketch: `sketch: frame members` 0.0135 s (19.0% of the pass)
- Sketch: `sketch: layout beyond axes (rounds, generations, pencils kept)` 0.0064 s (9.0% of the pass)
- Sketch: residual (the pass less every share above) 0.0000 s (0.0%)
- Balance: `balance: compact` 0.0000 s (0.0% of the pass)
- Balance: `balance: decide members` 0.0062 s (12.0% of the pass)
- Balance: `balance: laterals beyond entries` 0.0012 s (2.4% of the pass)
- Balance: `balance: members' terms` 0.0044 s (8.5% of the pass)
- Balance: `balance: open` 0.0035 s (6.7% of the pass)
- Balance: `balance: retire` 0.0281 s (54.1% of the pass)
- Balance: `balance: totals beyond own terms (the walk up)` 0.0057 s (11.0% of the pass)
- Balance: `balance: walk` 0.0002 s (0.3% of the pass)
- Balance: residual (the pass less every share above) 0.0004 s (0.9%)
- ShadeField: `shade: tips gathered` 0.0082 s (14.7% of the pass)
- ShadeField: residual (the pass less every share above) 0.0000 s (0.1%)
- Wood: `wood: lay beyond axes (links, tree, height)` 0.0065 s (27.6% of the pass)
- Wood: `wood: member rings` 0.0032 s (13.5% of the pass)
- Wood: residual (the pass less every share above) 0.0000 s (0.0%)
- Allot: `allot: light members` 0.0026 s (16.3% of the pass)
- Allot: `allot: members sized` 0.0016 s (9.7% of the pass)
- Allot: `allot: set member sizes` 0.0021 s (12.9% of the pass)
- Allot: residual (the pass less every share above) 0.0015 s (9.1%)
- Settle: `settle: after the last pass` 0.0011 s (1.0% of the pass)
- Settle: `settle: build` 0.0000 s (0.0% of the pass)
- Settle: `settle: copy` 0.0076 s (7.2% of the pass)
- Settle: `settle: members held or built` 0.0096 s (9.2% of the pass)
- Settle: residual (the pass less every share above) -0.0000 s (-0.0%)
- outside the six: `wake` 0.0013 s (probe run)
- outside the six: Pass(Homes) 0.0009 s (clean)
- outside the six: Pass(Merge) 0.0147 s (clean)
- outside the six: Pass(Wake) 0.0012 s (clean)
- outside the six: Pass(ShadeRead) 0.0025 s (clean)

[arithmetic] every axis shorter than CELL at its last laying costs nothing (Units, Sketch, Balance, Wood ticks only; 4,979 of 9,168 lineages): 0.483 - 0.031 = **0.452 s**

### norway-spruce 40 1001 members off (off); clean medians of 5: six 3.665 s, settle 0.992 s, total 4.657 s; probe run six 5.217 s, settle 0.976 s

| PA | Apex-years | Units grown | Nodes laid | Phytomers held | Units | Sketch | Balance | ShadeField | Wood | Allot | Settle | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 0 SEEDLING | 2 | 2 | 12 | 12 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0000 |
| 1 SAPLING | 8 | 8 | 58 | 58 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0001 |
| 2 TRUNK | 30 | 30 | 249 | 249 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0004 |
| 8 SPRIG | 975 | 973 | 3,892 | 3,892 | 0.2% | 0.1% | 0.0% | 0.2% | 0.3% | 0.1% | 0.3% | 0.0078 |
| 9 BRANCH | 2,268 | 2,266 | 9,064 | 9,064 | 0.9% | 0.2% | 0.0% | 0.5% | 0.4% | 0.1% | 0.7% | 0.0185 |
| 10 BRANCHLET | 141,457 | 139,774 | 419,322 | 403,218 | 19.8% | 8.7% | 1.7% | 24.4% | 13.4% | 8.0% | 29.6% | 0.7085 |
| 11 SPUR | 96,764 | 95,376 | 95,376 | 91,058 | 7.7% | 2.9% | 0.7% | 5.3% | 3.2% | 3.2% | 6.7% | 0.1981 |
| 12 SHOOT | 1,339,202 | 1,167,384 | 2,334,768 | 813,270 | 63.0% | 41.7% | 11.5% | 47.6% | 17.0% | 44.6% | 50.3% | 1.8321 |
| all PAs | | | | | 91.6% | 53.5% | 13.9% | 78.0% | 34.3% | 56.0% | 87.6% | 2.7655 |

Unattributed (probe ticks scaled to the clean pass seconds):

- Units: residual (the pass less every share above) 0.0586 s (8.4%)
- Sketch: `sketch: layout beyond axes (rounds, generations, pencils kept)` 0.5738 s (46.5% of the pass)
- Sketch: residual (the pass less every share above) 0.0000 s (0.0%)
- Balance: `balance: compact` 0.0808 s (10.3% of the pass)
- Balance: `balance: laterals beyond entries` 0.0396 s (5.1% of the pass)
- Balance: `balance: members' terms` 0.0340 s (4.3% of the pass)
- Balance: `balance: open` 0.0486 s (6.2% of the pass)
- Balance: `balance: retire` 0.2861 s (36.6% of the pass)
- Balance: `balance: totals beyond own terms (the walk up)` 0.1675 s (21.4% of the pass)
- Balance: `balance: walk` 0.0033 s (0.4% of the pass)
- Balance: residual (the pass less every share above) 0.0132 s (1.7%)
- ShadeField: `shade: tips gathered` 0.0680 s (22.0% of the pass)
- ShadeField: residual (the pass less every share above) 0.0001 s (0.0%)
- Wood: `wood: lay beyond axes (links, tree, height)` 0.3457 s (65.7% of the pass)
- Wood: residual (the pass less every share above) 0.0000 s (0.0%)
- Allot: residual (the pass less every share above) 0.0493 s (44.0%)
- Settle: `settle: after the last pass` 0.0047 s (0.5% of the pass)
- Settle: `settle: build` 0.0000 s (0.0% of the pass)
- Settle: `settle: copy` 0.1182 s (11.9% of the pass)
- Settle: `settle: members held or built` 0.0000 s (0.0% of the pass)
- Settle: residual (the pass less every share above) -0.0000 s (-0.0%)
- outside the six: `wake` 0.0119 s (probe run)
- outside the six: Pass(Homes) 0.0347 s (clean)
- outside the six: Pass(Merge) 0.0703 s (clean)
- outside the six: Pass(Wake) 0.0121 s (clean)
- outside the six: Pass(ShadeRead) 0.0077 s (clean)

[arithmetic] every axis shorter than CELL at its last laying costs nothing (Units, Sketch, Balance, Wood ticks only; 827,997 of 828,277 lineages): 4.657 - 1.578 = **3.079 s**

### norway-spruce 40 1001 members flat (flat); clean medians of 5: six 2.010 s, settle 0.378 s, total 2.388 s; probe run six 2.276 s, settle 0.379 s

| PA | Apex-years | Units grown | Nodes laid | Phytomers held | Units | Sketch | Balance | ShadeField | Wood | Allot | Settle | Seconds |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 0 SEEDLING | 2 | 2 | 12 | 12 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0000 |
| 1 SAPLING | 8 | 8 | 58 | 58 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0001 |
| 2 TRUNK | 30 | 30 | 249 | 249 | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0004 |
| 8 SPRIG | 975 | 973 | 3,892 | 3,892 | 0.3% | 0.2% | 0.1% | 0.3% | 0.7% | 0.4% | 0.6% | 0.0081 |
| 9 BRANCH | 2,268 | 2,266 | 9,064 | 9,064 | 0.8% | 0.5% | 0.0% | 0.7% | 0.9% | 0.3% | 1.5% | 0.0170 |
| 10 BRANCHLET | 141,457 | 139,774 | 419,322 | 403,218 | 35.4% | 27.2% | 4.7% | 33.9% | 43.6% | 30.0% | 64.0% | 0.8028 |
| 11 SPUR | 96,763 | 95,374 | 95,374 | 91,056 | 10.8% | 8.9% | 2.2% | 7.3% | 10.3% | 12.2% | 14.5% | 0.2233 |
| 12 SHOOT | 1,339,237 | member | 2,334,526 | 314,456 records | 46.3% | 0.0% | 0.0% | 32.4% | 0.0% | 0.0% | 0.0% | 0.3720 |
| all PAs | | | | | 93.6% | 36.9% | 7.0% | 74.7% | 55.6% | 42.9% | 80.6% | 1.4237 |

Unattributed (probe ticks scaled to the clean pass seconds):

- Units: residual (the pass less every share above) 0.0403 s (6.4%)
- Sketch: `sketch: deposit members` 0.0807 s (18.0% of the pass)
- Sketch: `sketch: frame members` 0.1266 s (28.2% of the pass)
- Sketch: `sketch: layout beyond axes (rounds, generations, pencils kept)` 0.0759 s (16.9% of the pass)
- Sketch: residual (the pass less every share above) 0.0000 s (0.0%)
- Balance: `balance: compact` 0.0000 s (0.0% of the pass)
- Balance: `balance: decide members` 0.0488 s (12.9% of the pass)
- Balance: `balance: laterals beyond entries` 0.0065 s (1.7% of the pass)
- Balance: `balance: members' terms` 0.0358 s (9.5% of the pass)
- Balance: `balance: open` 0.0229 s (6.1% of the pass)
- Balance: `balance: retire` 0.1868 s (49.5% of the pass)
- Balance: `balance: totals beyond own terms (the walk up)` 0.0458 s (12.2% of the pass)
- Balance: `balance: walk` 0.0008 s (0.2% of the pass)
- Balance: residual (the pass less every share above) 0.0034 s (0.9%)
- ShadeField: `shade: tips gathered` 0.0622 s (25.3% of the pass)
- ShadeField: residual (the pass less every share above) 0.0001 s (0.0%)
- Wood: `wood: lay beyond axes (links, tree, height)` 0.0451 s (27.7% of the pass)
- Wood: `wood: member rings` 0.0273 s (16.7% of the pass)
- Wood: residual (the pass less every share above) 0.0000 s (0.0%)
- Allot: `allot: light members` 0.0336 s (23.5% of the pass)
- Allot: `allot: members sized` 0.0178 s (12.4% of the pass)
- Allot: `allot: set member sizes` 0.0187 s (13.1% of the pass)
- Allot: residual (the pass less every share above) 0.0117 s (8.1%)
- Settle: `settle: after the last pass` 0.0046 s (1.2% of the pass)
- Settle: `settle: build` 0.0000 s (0.0% of the pass)
- Settle: `settle: copy` 0.0286 s (7.6% of the pass)
- Settle: `settle: members held or built` 0.0400 s (10.6% of the pass)
- Settle: residual (the pass less every share above) 0.0000 s (0.0%)
- outside the six: `wake` 0.0140 s (probe run)
- outside the six: Pass(Homes) 0.0053 s (clean)
- outside the six: Pass(Merge) 0.0856 s (clean)
- outside the six: Pass(Wake) 0.0132 s (clean)
- outside the six: Pass(ShadeRead) 0.0246 s (clean)

[arithmetic] class (b) kinds [11] cost nothing: 2.388 - 0.223 = **2.164 s** (of which ticks-attributed 0.133 s, count-modelled 0.090 s)
[arithmetic] every axis shorter than CELL at its last laying costs nothing (Units, Sketch, Balance, Wood ticks only; 35,366 of 35,646 lineages): 2.388 - 0.568 = **1.820 s**


## Appendix B: growth by year, seed 1 (`flat_years.py`)

Six passes summed; "year" is that year's own seconds, "to it" the cumulative.

### date-palm
| Year | Off: year, s | Off: to it, s | Flat: year, s | Flat: to it, s |
|--:|--:|--:|--:|--:|
| 5 | 0.0000 | 0.000 | 0.0000 | 0.000 |
| 10 | 0.0000 | 0.000 | 0.0000 | 0.000 |
| 15 | 0.0000 | 0.000 | 0.0000 | 0.001 |
| 20 | 0.0000 | 0.001 | 0.0000 | 0.001 |
| 25 | 0.0000 | 0.001 | 0.0000 | 0.001 |
| 30 | 0.0000 | 0.001 | 0.0001 | 0.001 |
| 35 | 0.0001 | 0.001 | 0.0001 | 0.002 |
| 40 | 0.0001 | 0.002 | 0.0001 | 0.002 |

Half the total by year 24 off (0.002 s) and 23 flat (0.002 s).

### ordinary
| Year | Off: year, s | Off: to it, s | Flat: year, s | Flat: to it, s |
|--:|--:|--:|--:|--:|
| 5 | 0.0001 | 0.000 | 0.0001 | 0.000 |
| 10 | 0.0005 | 0.002 | 0.0004 | 0.002 |
| 15 | 0.0013 | 0.006 | 0.0013 | 0.006 |
| 20 | 0.0030 | 0.017 | 0.0025 | 0.016 |
| 25 | 0.0055 | 0.038 | 0.0044 | 0.035 |
| 30 | 0.0069 | 0.069 | 0.0064 | 0.064 |
| 35 | 0.0096 | 0.115 | 0.0090 | 0.104 |
| 40 | 0.0149 | 0.179 | 0.0129 | 0.164 |

Half the total by year 33 off (0.179 s) and 33 flat (0.164 s).

### oregon-white-oak
| Year | Off: year, s | Off: to it, s | Flat: year, s | Flat: to it, s |
|--:|--:|--:|--:|--:|
| 5 | 0.0002 | 0.000 | 0.0002 | 0.000 |
| 10 | 0.0017 | 0.005 | 0.0010 | 0.004 |
| 15 | 0.0046 | 0.022 | 0.0027 | 0.014 |
| 20 | 0.0085 | 0.055 | 0.0044 | 0.032 |
| 25 | 0.0140 | 0.114 | 0.0077 | 0.064 |
| 30 | 0.0267 | 0.227 | 0.0145 | 0.120 |
| 35 | 0.0460 | 0.419 | 0.0232 | 0.216 |
| 40 | 0.0674 | 0.721 | 0.0379 | 0.372 |

Half the total by year 34 off (0.721 s) and 34 flat (0.372 s).

### european-beech
| Year | Off: year, s | Off: to it, s | Flat: year, s | Flat: to it, s |
|--:|--:|--:|--:|--:|
| 5 | 0.0001 | 0.000 | 0.0001 | 0.000 |
| 10 | 0.0006 | 0.002 | 0.0004 | 0.002 |
| 15 | 0.0016 | 0.008 | 0.0010 | 0.005 |
| 20 | 0.0028 | 0.021 | 0.0017 | 0.012 |
| 25 | 0.0063 | 0.044 | 0.0034 | 0.027 |
| 30 | 0.0146 | 0.097 | 0.0071 | 0.055 |
| 35 | 0.0342 | 0.227 | 0.0139 | 0.110 |
| 40 | 0.0599 | 0.477 | 0.0258 | 0.213 |

Half the total by year 36 off (0.477 s) and 35 flat (0.213 s).

### silver-birch
| Year | Off: year, s | Off: to it, s | Flat: year, s | Flat: to it, s |
|--:|--:|--:|--:|--:|
| 5 | 0.0004 | 0.001 | 0.0002 | 0.001 |
| 10 | 0.0021 | 0.007 | 0.0013 | 0.005 |
| 15 | 0.0045 | 0.026 | 0.0028 | 0.016 |
| 20 | 0.0078 | 0.058 | 0.0041 | 0.034 |
| 25 | 0.0108 | 0.105 | 0.0053 | 0.058 |
| 30 | 0.0166 | 0.175 | 0.0080 | 0.092 |
| 35 | 0.0301 | 0.295 | 0.0133 | 0.146 |
| 40 | 0.0556 | 0.515 | 0.0239 | 0.243 |

Half the total by year 34 off (0.515 s) and 34 flat (0.243 s).

### norway-spruce
| Year | Off: year, s | Off: to it, s | Flat: year, s | Flat: to it, s |
|--:|--:|--:|--:|--:|
| 5 | 0.0001 | 0.000 | 0.0001 | 0.000 |
| 10 | 0.0047 | 0.011 | 0.0025 | 0.007 |
| 15 | 0.0186 | 0.071 | 0.0091 | 0.039 |
| 20 | 0.0529 | 0.256 | 0.0239 | 0.126 |
| 25 | 0.0912 | 0.623 | 0.0502 | 0.317 |
| 30 | 0.1453 | 1.253 | 0.0771 | 0.644 |
| 35 | 0.1965 | 2.126 | 0.1161 | 1.139 |
| 40 | 0.2939 | 3.353 | 0.1544 | 1.834 |

Half the total by year 33 off (3.353 s) and 34 flat (1.834 s).

### telperion
| Year | Off: year, s | Off: to it, s | Flat: year, s | Flat: to it, s |
|--:|--:|--:|--:|--:|
| 5 | 0.0001 | 0.000 | 0.0001 | 0.000 |
| 10 | 0.0007 | 0.002 | 0.0005 | 0.002 |
| 15 | 0.0018 | 0.009 | 0.0010 | 0.006 |
| 20 | 0.0031 | 0.022 | 0.0019 | 0.013 |
| 25 | 0.0058 | 0.046 | 0.0036 | 0.027 |
| 30 | 0.0144 | 0.097 | 0.0085 | 0.058 |
| 35 | 0.0334 | 0.219 | 0.0163 | 0.121 |
| 40 | 0.0614 | 0.471 | 0.0314 | 0.245 |
| 45 | 0.1100 | 0.912 | 0.0531 | 0.466 |
| 50 | 0.1745 | 1.629 | 0.0882 | 0.836 |
| 55 | 0.2388 | 2.700 | 0.1267 | 1.393 |
| 60 | 0.3349 | 4.137 | 0.1731 | 2.168 |
| 65 | 0.3841 | 5.962 | 0.2162 | 3.166 |
| 70 | 0.4569 | 8.146 | 0.2647 | 4.397 |
| 75 | 0.5441 | 10.702 | 0.3117 | 5.866 |
| 80 | 0.5774 | 13.598 | 0.3422 | 7.540 |
| 82 | 0.6405 | 14.830 | 0.3545 | 8.244 |

Half the total by year 69 off (14.830 s) and 69 flat (8.244 s).

### laurelin
| Year | Off: year, s | Off: to it, s | Flat: year, s | Flat: to it, s |
|--:|--:|--:|--:|--:|
| 5 | 0.0001 | 0.000 | 0.0001 | 0.000 |
| 10 | 0.0007 | 0.002 | 0.0005 | 0.002 |
| 15 | 0.0018 | 0.009 | 0.0010 | 0.006 |
| 20 | 0.0030 | 0.021 | 0.0019 | 0.013 |
| 25 | 0.0057 | 0.044 | 0.0035 | 0.027 |
| 30 | 0.0135 | 0.094 | 0.0077 | 0.057 |
| 35 | 0.0325 | 0.213 | 0.0155 | 0.116 |
| 40 | 0.0649 | 0.464 | 0.0307 | 0.234 |
| 45 | 0.1074 | 0.891 | 0.0511 | 0.445 |
| 50 | 0.1637 | 1.573 | 0.0861 | 0.804 |
| 55 | 0.2277 | 2.584 | 0.1228 | 1.342 |
| 60 | 0.3181 | 3.947 | 0.1641 | 2.081 |
| 65 | 0.3719 | 5.666 | 0.2075 | 3.035 |
| 70 | 0.4451 | 7.755 | 0.2508 | 4.208 |
| 75 | 0.5151 | 10.211 | 0.3009 | 5.620 |
| 80 | 0.5758 | 13.006 | 0.3272 | 7.220 |

Half the total by year 68 off (13.006 s) and 68 flat (7.220 s).

