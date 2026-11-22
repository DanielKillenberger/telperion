# The old limb's reduced experiment: the Oregon white oak under V0, V1, E1, E2, E3, 22 Nov 2026

The build of `OLD-LIMB-DESIGN.md` section 7 on a throwaway branch. Measurement only: no verdict on the look and no proposal for the generator; both are the host's. Builder: Opus worker, 15:27 to 16:45 (times from `date`).

## What each switch changes

Branch `fn-351-old-limb` in `.worktrees/oldlimb` (from `fn-351-relay-probe`, `c2cac3b69`), local commits only: `ebecc2741` (the switches and the probe) and `89d3fd352` (runner, summary, still probe, sheets). Both switches sit behind one cargo feature, `old-limb` (`telperion-space`, passed through by `telperion-core`), off by default. Lines are `crates/telperion-space/src/` on `ebecc2741`.

- **Switch 1, a bud does not age asleep.** `dormant.rs` 80 to 92, in `draw`: today's `aged(species, pa, years)?` (which discards a bud whose waking falls past its kind's last stage, 16 years for the oak's PA 9) is compiled out; with the feature the bud is kept if its kind has a lived stage (`species.lived`) and its waking time `years` is at most `species::MAX_DELAY`, else counted as `beyond` and dropped. `grow/wake.rs` 39 to 47: at waking it is aged by `sleeper.sleep` only (the share of its waking cycle it still slept, which the first unit lacks, as today) instead of by its whole sleep, so it wakes as the kind it was drawn, at the start of that kind's life; the slept-through zero-length stages are no longer made.
- **The longest sleep.** `species.rs` 53: `MAX_DELAY = 1_000.0` years, "The longest a bud sleeps before it can wake". Its one reader is the scale table, `species/scale/table.rs` 190, as the upper bound of `zone.delay` (the years before a bud can wake, not the whole sleep). Its visibility was raised from private to `pub(crate)`, the one change outside a `cfg` (no effect on any tree). No bud of any tree here fell beyond it (`beyond` 0 everywhere).
- **Switch 2, a bud wakes on an ended axis.** `grow/wake.rs` 52 to 72 and 80 to 133 (`ended_bearer`): where today's `dormant::carried` finds no axis carrying the bearer on (empty), the bud wakes once on `sleeper.parent`, the axis that bore it, attached at its own node as today, with `carried` 1. Reading: "at the presence its node was laid with" is taken as no factor beyond the node's own laid presence, since the woken shoot's geometry inherits its node's scale and today's `carried` starts with the node's unit's persistence (applied after the node is laid, `presence.rs` 221). If the bearer is retired (`Fate::Root` or `Inside`) it is counted and not woken: never, in any tree (a queued sleeper keeps its bearing path open, `passes.rs` 14). `dormant.rs` 348 to 371: such a `Woken` carries `ended: true` and `Woken::kept` returns 1 for it (today's rule would keep only the waking cycle's share on a bearer with no next unit or successor). "Ended" here is any stopped bearer chain with nothing carrying it on, whatever stopped it; the counts split those whose chain end had its age end (`Draws::outlived`) from those that died otherwise.
- **Counting.** `old_limb.rs` (a process-wide count, `take` empties it), `grow/parallel.rs` 142 to 148 (sleepers queued, by the bearer's PA and the bud's kind), `grow/wake.rs` (each bud woken: cycle, bearer PA, kind, ended, wood age `slept + 1`, the lineage of its axis). The probe test `crates/telperion-core/src/pipeline/space/old_limb_probe.rs` (`old_limb`, `old_limb_repeat`; `old_limb_probe/buds.rs` joins the woken buds to the settled tree by lineage) is `#[cfg(test)]` and `#[ignore]`d.
- **Rows.** Set on the family's engine species at run time, `oregon-white-oak.values` untouched (`rows` in the probe and in the still probe): V1, E1, E2, E3 `relayEnded` 0 on PAs 6, 7, 9 (each asserted 1 first); E2 sets on each of PA 7's three zones `delay` 6, `rate` 0.04, `dormant[9]` 0.1 (asserted equal to PA 6 zone 0's rows, and PA 7's dormant row asserted all 0 first); E3 the same with `dormant[7]` 0.1. Expected-wood tables and presence windows untouched.

## What refused

- **No table, validation or horizon refused** the rows or the longer sleep. `GrowInput::of` accepted E2's and E3's PA 7 rows; the sleep queue grows on demand (`parallel.rs` "however far on"), so no horizon bound was met and none was extended.
- **E3 exceeded memory.** At 120 years both seeds were killed by the queue at the 10 GB cap (exit 143, seeds 1001 and 1007), and seed 1001 again at 16 GB (15:41:48 to 15:43:51). V0 at 120/1001 peaks at 2.8 GiB. Traced at 40, 60, 80 on seed 1001 (8 GB):

| age | variant | year's leaf m2 | living apexes | kept phytomers | axes | grow s | peak MiB | buds queued on PA 7 | woken (of kind 7) | on ended |
|---|---|---|---|---|---|---|---|---|---|---|
| 40 | V0 | 155 | 26,454 | 326,166 | 51,271 | 0.35 | [unknown] | | | |
| 40 | E2 | 161 | 27,521 | 332,465 | 53,310 | 0.36 | [unknown] | | | |
| 40 | E3 | 179 | 31,033 | 345,484 | 59,244 | 0.38 | [unknown] | 449 | 56 (40) | 0 |
| 60 | V0 | 361 | 66,757 | 918,741 | 135,358 | 1.64 | 627 | | | |
| 60 | E2 | 400 | 73,375 | 984,032 | 149,548 | 1.75 | 698 | | | |
| 60 | E3 | 1,071 | 175,218 | 1,703,146 | 384,874 | 2.77 | 1,576 | 4,297 | 595 (541) | 1 |
| 80 | V0 | 709 | 133,607 | 1,885,934 | 275,877 | 4.54 | 1,416 | | | |
| 80 | E2 | 814 | 154,803 | 2,131,944 | 321,966 | 5.13 | 1,624 | | | |
| 80 | E3 | 3,036 | 572,194 | 5,572,020 | 1,310,992 | 15.76 | 5,301 | 30,018 | 4,879 (4,770) | 1,498 |

  E3's queued PA 7 buds grew about sevenfold every 20 years. E3 at 200 and 300 was not attempted (the 120-year tree already exceeds 16 GB); its cells on the sheets are labelled "not drawn" with this reason.
- **Nothing else refused.** Every E1 and E2 tree grew at its first request; none died (fewest living apexes: E1 300/1001, 44,080).

## Reuse, checks

- **V0 and V1 reused** from `RELAY-CHAIN.md`'s runs (`.worktrees/relay`, `raw/relay-chain/{v0,v1}`, the five trees 120/1001, 120/1007, 200/1007, 300/1001, 300/1007, copied by `old-limb/run.sh reuse`), with their stills. Justified by the plain binary of this branch: the oak at 40, seed 1001 gives `8411091564324910132`, and V0 at 120/1001 regrown gives `7168638765296541750`, the digest `RELAY-CHAIN.md` recorded. Peak memory for V0 and V1 is from that run's log.
- **One seed one tree, switches on** (`old_limb_repeat`, 120/1001, one process, three growths): E1 `1411315275596078666` twice, and paused at 60 (settled there) then grown to 120: the same, **equal**. E2 `8290166882473387444` twice and paused at 60: **equal**. Both equal the main runs' digests. Not run for E3 (memory); one core against four not run (superseded bar).

## At 300, the two seeds (no verdicts)

Turning and relays over the ten longest limbs; slenderness the median over living runs of 10 cm basal or more; buds woken over the tree's whole life.

| seed | variant | height m | spread m | year's leaf m2 | slenderness | deg/m | relays per limb | buds woken | on ended wood |
|---|---|---|---|---|---|---|---|---|---|
| 1007 | V0 | 38.3 | 54.6 | 1,530 | 176 | 90.1 | 140 | [not counted] | [not counted] |
| 1007 | V1 | 38.1 | 50.8 | 651 | 80 | 31.2 | 32 | [not counted] | [not counted] |
| 1007 | E1 | 40.5 | 52.3 | 754 | 86 | 33.0 | 24 | 8,321 | 3,140 |
| 1007 | E2 | 40.3 | 56.5 | 1,106 | 82 | 28.5 | 27 | 52,829 | 28,866 |
| 1007 | E3 | not grown | | | | | | | |
| 1001 | V0 | 35.8 | 43.4 | 690 | 178 | 132.2 | 206 | [not counted] | [not counted] |
| 1001 | V1 | 36.6 | 38.3 | 200 | 58 | 41.3 | 14 | [not counted] | [not counted] |
| 1001 | E1 | 37.5 | 42.6 | 176 | 65 | 29.9 | 18 | 2,326 | 676 |
| 1001 | E2 | 38.2 | 47.6 | 433 | 75 | 33.2 | 14 | 18,527 | 9,002 |
| 1001 | E3 | not grown | | | | | | | |

- Under E1 every bud stands on PA 6 and none of its ended wakes had an age end behind it (PA 6's lifespan is 500): all 3,140 and 676 are on limbs whose chain died otherwise. Under E2, 11,504 and 4,671 of the ended wakes had their bough's age end behind them.
- Woken shoots held at 300 and alive: E1 370 and 159, E2 1,523 and 919 (seeds 1007, 1001); their median length growth in years 2, 3, 4: E1 13.2, 10.9, 9.9 cm and 8.8, 7.8, 7.0 cm; E2 10.8, 9.4, 8.8 and 8.9, 7.7, 7.0 cm (table 7). The longest held woken axis is 2.7 m (E1 1007) and 3.2 m (E2 1007).
- The wood age a bud woke on: median 22 to 23 years over all wakes at 300, 33 on ended wood; the oldest 214 (E1 1007) and 244 years (E2 1007).

## Sheets

In `old-limb/` beside this page, JPEG quality 85, on `RELAY-CHAIN.md`'s frame (box ±32 m, 40 m high, hero pose, 960 x 720 cells, sun 115°, 60°): `sheet-300-1007.jpg` and `sheet-300-1001.jpg` (V0, V1, E1, E2, E3, bare above, in leaf below), `sheet-1007-120-200.jpg` (seed 1007 bare, 120 above, 200 below). Each cell: variant, seed, age, height, trunk at 1.3 m, crown spread of the drawn mesh (x and z extent, so it differs from table 1's wood-node spread) and the grower's year's leaf. E3's cells are grey, "not drawn", with the memory reason above (written by the runner; the renderer was never reached). The mesh runs past the frame (`inside_frame` false) on E1 and E2 300/1007 by its height only: its top at 40.51 and 40.29 m against the frame's 40 m. Each sheet was opened once: none blank or cropped. Stills 16:06 to 16:41, one queue job per variant, 110 to 547 s a tree.

## Commands

```
cd /home/daniel/Projects/telperion/.worktrees/oldlimb
E=$PWD/.flow/evidence/fn-351-020-the-release-candidate
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --threads 8 -- cargo test --profile ci -p telperion-core --lib --features old-limb --no-run   # -> raw/old-limb/bin/limb
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --threads 8 -- cargo test --profile ci -p telperion-core --lib --no-run                       # -> raw/old-limb/bin/plain
LIMB_VARIANT=v0 LIMB_AGE=40 LIMB_SEED=1001 LIMB_OUT=$E/raw/old-limb/check TELPERION_HEAVY_RESERVE=8 telperion-heavy 8 --threads 8 -- \
  $E/raw/old-limb/bin/plain pipeline::space::old_limb_probe::old_limb --exact --ignored --nocapture                                       # the digest
cd $E
bash old-limb/run.sh reuse /home/daniel/Projects/telperion/.worktrees/relay/.flow/evidence/fn-351-020-the-release-candidate/raw/relay-chain "120:1001 120:1007 200:1007 300:1001 300:1007"
bash old-limb/run.sh raw/old-limb/bin/plain raw/old-limb/bin/limb "e1 e2 e3" "120:1001 120:1007"        # 10 GB at 120, 16 GB at 200/300, 8 below
bash old-limb/run.sh raw/old-limb/bin/plain raw/old-limb/bin/limb "v0 e2 e3" "40:1001 60:1001 80:1001"  # E3's trace
bash old-limb/run.sh raw/old-limb/bin/plain raw/old-limb/bin/limb "e1 e2" "200:1007 300:1001 300:1007"
LIMB_VARIANT=e1 LIMB_AGE=120 LIMB_SEED=1001 LIMB_PAUSE=60 TELPERION_HEAVY_RESERVE=8 telperion-heavy 10 --threads 8 -- \
  raw/old-limb/bin/limb pipeline::space::old_limb_probe::old_limb_repeat --exact --ignored --nocapture                                    # and e2
python3 -I old-limb/summarise.py raw/old-limb raw/old-limb/summary.md <relay worktree>/.../raw/relay-chain/logs/runs.txt
cd old-limb/stills && CARGO_TARGET_DIR=$E/raw/old-limb/stills-target telperion-heavy 12 --threads 8 -- cargo build --profile ci --features old-limb
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --gpu 2 --threads 4 -- bash old-limb/stills/job.sh <e1|e2> raw/old-limb/bin/stills-limb
bash old-limb/stills/job.sh reuse <relay worktree>/.../raw/relay-chain/stills
bash old-limb/stills/sheet.sh /home/daniel/Projects/telperion/.worktrees/fn-319/.flow/evidence/fn-351-020-the-release-candidate/old-limb
```

Raw outputs (gitignored) in the oldlimb worktree's `$E/raw/old-limb/`: per variant `relay-`, `tree-`, `runs-`, `grower-`, `limb-*-`, `buds-<age>-<seed>.{json,tsv}`; `logs/` (`runs.txt`, `repeat.txt`, E3's `-10gb` logs); `summary.md`; `stills/`.

## Not measured

- V0 and V1 bud counts (the counters are on the old-limb build only); "sleeping buds drawn" counts buds queued (that will wake within `MAX_DELAY`), not every place drawn.
- Whether the settle shed wood a bud later woke on (section 7 says it is not checked); a woken shoot the settled tree no longer holds counts as woken, not held.
- The yearly growth is read from the settled tree's held woken axes (their own axis, final positions), not from every woken shoot during growth.
- E3 at 120, 200 and 300 (memory); one core against four; the whole gate (probe code only, behind `#[cfg(test)]` and an off-by-default feature); presences near a waking are priced by the unchanged tables (section 7).
- Peak memory of the 40-year trees (not wrapped by `peak.py` on the check run).

## Questions for the host

1. Switch 2 wakes a bud wherever nothing carries its bearer on, whatever stopped it. Under E1 none of those had an age end behind them (failures, abortions, balance sheds on PA 6). Is "ended axis" meant to include these, or only an age that ended?
2. "The presence its node was laid with" was read as `carried` 1 (no factor beyond the node's laid scale) and `Woken::kept` 1. The alternative, today's first factor (the node's unit persisting), would make such shoots smaller.
3. E3 multiplies (PA 7 buds on PA 7 wood, now unaged, waking as fresh boughs); it does not reach 120 within 16 GB.

## Tables, every tree, as `old-limb/summarise.py` printed them

### 1. The tree

| age | seed | variant | height m | spread m (across) | trunk at 1.3 m cm | year's leaf m2 | living apexes | living tips | kept phytomers | wood m3 | grow s | settle s | peak MiB | digest |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 120 | 1001 | v0 | 27.4 | 27.8 (23.5) | 106.4 | 1,272 | 254,633 | 204,019 | 3,984,042 | 16.31 | 48.1 | 2.5 | 2799 | 7168638765296541750 |
| 120 | 1001 | v1 | 27.2 | 26.1 (22.2) | 101.5 | 1,018 | 208,185 | 165,477 | 3,372,016 | 14.54 | 16.4 | 1.3 | 2368 | 1997582477782154953 |
| 120 | 1001 | e1 | 27.1 | 26.2 (22.1) | 102.4 | 1,039 | 214,975 | 170,275 | 3,471,072 | 14.75 | 17.3 | 1.6 | 2433 | 1411315275596078666 |
| 120 | 1001 | e2 | 27.3 | 26.8 (22.4) | 109.4 | 1,286 | 271,767 | 212,396 | 4,263,654 | 16.69 | 20.8 | 2.0 | 3023 | 8290166882473387444 |
| 120 | 1001 | e3 | not grown (exit 143) | | | | | | | | | | | |
| 120 | 1007 | v0 | 28.4 | 36.6 (34.9) | 150.1 | 2,852 | 544,332 | 412,750 | 8,025,988 | 36.66 | 54.4 | 10.4 | 6134 | 6805373927746425431 |
| 120 | 1007 | v1 | 28.2 | 36.1 (33.5) | 145.0 | 2,375 | 476,004 | 355,505 | 7,273,579 | 33.78 | 50.7 | 9.9 | 5535 | 5968380472437163939 |
| 120 | 1007 | e1 | 28.3 | 36.3 (33.7) | 146.1 | 2,441 | 487,945 | 365,705 | 7,387,720 | 34.21 | 41.9 | 3.8 | 5742 | 1707032641119723995 |
| 120 | 1007 | e2 | 28.5 | 36.7 (36.0) | 152.7 | 2,894 | 588,342 | 430,178 | 8,616,646 | 37.28 | 48.8 | 4.8 | 6722 | 4351323206186431107 |
| 120 | 1007 | e3 | not grown (exit 143) | | | | | | | | | | | |
| 200 | 1007 | v0 | 36.5 | 56.7 (47.5) | 218.5 | 2,782 | 578,561 | 451,760 | 9,068,912 | 99.61 | 194.8 | 7.7 | 7225 | 13900181411211334502 |
| 200 | 1007 | v1 | 38.4 | 52.1 (43.4) | 199.7 | 1,865 | 397,001 | 312,031 | 6,172,894 | 76.16 | 106.4 | 2.9 | 4987 | 3553120882867418605 |
| 200 | 1007 | e1 | 38.8 | 52.1 (44.7) | 203.5 | 2,011 | 424,602 | 338,689 | 6,614,336 | 80.19 | 117.4 | 3.4 | 5333 | 12609911220165203691 |
| 200 | 1007 | e2 | 39.6 | 51.9 (41.8) | 215.5 | 2,443 | 541,782 | 417,364 | 8,619,163 | 95.45 | 141.2 | 4.1 | 7013 | 3782994799603147936 |
| 200 | 1007 | e3 | not grown (exit [unknown]) | | | | | | | | | | | |
| 300 | 1001 | v0 | 35.8 | 43.4 (35.4) | 181.3 | 690 | 160,989 | 133,187 | 2,625,032 | 57.12 | 99.5 | 1.3 | 2382 | 1393461799750813464 |
| 300 | 1001 | v1 | 36.6 | 38.3 (17.4) | 141.3 | 200 | 50,212 | 42,847 | 684,374 | 22.99 | 59.0 | 0.5 | 1455 | 18440635827661535989 |
| 300 | 1001 | e1 | 37.5 | 42.6 (25.6) | 144.4 | 176 | 44,080 | 37,376 | 634,733 | 33.25 | 57.3 | 0.2 | 1555 | 13966831533675544315 |
| 300 | 1001 | e2 | 38.2 | 47.6 (35.1) | 170.2 | 433 | 103,872 | 86,775 | 1,693,701 | 53.61 | 84.9 | 0.7 | 2007 | 5911223380285439010 |
| 300 | 1001 | e3 | not grown (exit [unknown]) | | | | | | | | | | | |
| 300 | 1007 | v0 | 38.3 | 54.6 (50.6) | 257.1 | 1,530 | 384,053 | 287,049 | 6,324,353 | 122.95 | 230.5 | 2.8 | 5533 | 13802925100246544312 |
| 300 | 1007 | v1 | 38.1 | 50.8 (37.9) | 220.6 | 651 | 153,708 | 122,185 | 2,387,862 | 70.65 | 307.5 | 1.3 | 3481 | 9932567032695986272 |
| 300 | 1007 | e1 | 40.5 | 52.3 (45.8) | 227.7 | 754 | 173,547 | 139,689 | 2,804,153 | 99.54 | 167.6 | 1.1 | 3607 | 907339234932837188 |
| 300 | 1007 | e2 | 40.3 | 56.5 (51.9) | 249.9 | 1,106 | 267,586 | 204,274 | 4,602,757 | 127.40 | 223.8 | 2.2 | 4658 | 8432967046938943515 |
| 300 | 1007 | e3 | not grown (exit [unknown]) | | | | | | | | | | | |

### 2. Slenderness and the fit (OLD-OAK-LIMBS.md's)

| age | seed | variant | runs >=10 cm living | slenderness median >=10 cm | exponent | R2 | order-1 >=5 cm living | slenderness median order 1 |
|---|---|---|---|---|---|---|---|---|
| 120 | 1001 | v0 | 43 | 101 | 0.54 | 0.53 | 19 | 97 |
| 120 | 1001 | v1 | 42 | 95 | 0.52 | 0.54 | 19 | 92 |
| 120 | 1001 | e1 | 41 | 94 | 0.51 | 0.52 | 19 | 93 |
| 120 | 1001 | e2 | 47 | 91 | 0.57 | 0.57 | 19 | 87 |
| 120 | 1007 | v0 | 91 | 115 | 0.46 | 0.45 | 19 | 113 |
| 120 | 1007 | v1 | 86 | 110 | 0.47 | 0.45 | 19 | 110 |
| 120 | 1007 | e1 | 88 | 111 | 0.47 | 0.45 | 19 | 111 |
| 120 | 1007 | e2 | 94 | 108 | 0.52 | 0.49 | 19 | 108 |
| 200 | 1007 | v0 | 162 | 167 | 0.37 | 0.27 | 22 | 153 |
| 200 | 1007 | v1 | 85 | 84 | 0.49 | 0.55 | 15 | 65 |
| 200 | 1007 | e1 | 97 | 86 | 0.52 | 0.59 | 12 | 60 |
| 200 | 1007 | e2 | 175 | 104 | 0.52 | 0.35 | 25 | 98 |
| 300 | 1001 | v0 | 63 | 178 | 0.42 | 0.25 | 7 | 181 |
| 300 | 1001 | v1 | 11 | 58 | 0.71 | 0.90 | 2 | 48 |
| 300 | 1001 | e1 | 20 | 65 | 0.80 | 0.90 | 6 | 59 |
| 300 | 1001 | e2 | 43 | 75 | 0.67 | 0.80 | 11 | 87 |
| 300 | 1007 | v0 | 124 | 176 | 0.39 | 0.23 | 15 | 74 |
| 300 | 1007 | v1 | 50 | 80 | 0.67 | 0.55 | 5 | 54 |
| 300 | 1007 | e1 | 97 | 86 | 0.74 | 0.51 | 9 | 62 |
| 300 | 1007 | e2 | 110 | 82 | 0.66 | 0.61 | 11 | 58 |

### 3. The limb paths, the ten longest limbs (LIMB-PATHS.md's measures)

| age | seed | variant | path m, ten (median) | deg/m, ten | share of turning at relay joins | relays per limb, median (min-max) | persistence 3D m, median | deg/m over runs >=10 cm (n) |
|---|---|---|---|---|---|---|---|---|
| 120 | 1001 | v0 | 21.4 | 43.4 | 25.9% | 12 (2-49) | 8.55 | 46.4 (43) |
| 120 | 1001 | v1 | 19.1 | 31.2 | 8.6% | 6 (2-14) | 4.85 | 31.2 (42) |
| 120 | 1001 | e1 | 19.1 | 31.2 | 8.6% | 6 (2-14) | 4.50 | 33.0 (41) |
| 120 | 1001 | e2 | 21.8 | 36.4 | 5.6% | 2 (2-14) | 3.10 | 34.2 (47) |
| 120 | 1007 | v0 | 27.5 | 26.1 | 5.4% | 6 (0-10) | 5.20 | 34.1 (91) |
| 120 | 1007 | v1 | 27.4 | 26.5 | 4.9% | 5 (2-9) | 5.60 | 27.0 (86) |
| 120 | 1007 | e1 | 27.6 | 26.4 | 4.9% | 6 (2-9) | 5.30 | 28.3 (88) |
| 120 | 1007 | e2 | 29.1 | 25.8 | 4.5% | 6 (0-10) | 5.05 | 28.8 (94) |
| 200 | 1007 | v0 | 42.4 | 49.5 | 28.7% | 50 (36-86) | 7.00 | 83.2 (162) |
| 200 | 1007 | v1 | 39.0 | 25.7 | 15.1% | 15 (5-25) | 7.90 | 32.7 (85) |
| 200 | 1007 | e1 | 40.1 | 20.7 | 25.9% | 17 (5-30) | 15.00 | 30.0 (97) |
| 200 | 1007 | e2 | 39.3 | 28.1 | 23.4% | 22 (5-27) | 13.60 | 42.5 (175) |
| 300 | 1001 | v0 | 46.9 | 132.2 | 42.8% | 206 (111-229) | 1.55 | 145.9 (63) |
| 300 | 1001 | v1 | 16.2 | 41.3 | 21.1% | 14 (8-41) | 8.05 | 34.2 (11) |
| 300 | 1001 | e1 | 29.6 | 29.9 | 25.1% | 18 (7-40) | 13.95 | 32.5 (20) |
| 300 | 1001 | e2 | 31.5 | 33.2 | 15.9% | 14 (4-40) | 12.05 | 41.2 (43) |
| 300 | 1007 | v0 | 52.4 | 90.1 | 38.1% | 140 (16-233) | 3.00 | 129.5 (124) |
| 300 | 1007 | v1 | 46.7 | 31.2 | 26.5% | 32 (16-37) | 11.70 | 34.8 (50) |
| 300 | 1007 | e1 | 47.7 | 33.0 | 18.7% | 24 (16-27) | 6.60 | 36.1 (97) |
| 300 | 1007 | e2 | 46.4 | 28.5 | 22.1% | 27 (17-33) | 9.55 | 37.2 (110) |

### 4. Sleeping buds queued, by the PA of the wood they stand on and their kind

Buds whose waking falls past the longest sleep are never queued ('beyond'); 'retired' and 'lost' never woke (bearer retired; no line made).

| age | seed | variant | queued (on PA -> kind: n) | beyond | retired | lost |
|---|---|---|---|---|---|---|
| 120 | 1001 | e1 | PA 6 -> 9: 514 | 0 | 0 | 0 |
| 120 | 1007 | e1 | PA 6 -> 9: 1,574 | 0 | 0 | 0 |
| 200 | 1007 | e1 | PA 6 -> 9: 5,469 | 0 | 0 | 0 |
| 300 | 1001 | e1 | PA 6 -> 9: 2,864 | 0 | 0 | 0 |
| 300 | 1007 | e1 | PA 6 -> 9: 9,157 | 0 | 0 | 0 |
| 120 | 1001 | e2 | PA 6 -> 9: 514, PA 7 -> 9: 4,210 | 0 | 0 | 0 |
| 120 | 1007 | e2 | PA 6 -> 9: 1,512, PA 7 -> 9: 11,530 | 0 | 0 | 0 |
| 200 | 1007 | e2 | PA 6 -> 9: 4,583, PA 7 -> 9: 33,083 | 0 | 0 | 0 |
| 300 | 1001 | e2 | PA 6 -> 9: 2,843, PA 7 -> 9: 19,022 | 0 | 0 | 0 |
| 300 | 1007 | e2 | PA 6 -> 9: 6,851, PA 7 -> 9: 49,256 | 0 | 0 | 0 |

### 5. Buds woken: totals, on ended wood, and the age of the wood

'On ended' woke by the second switch (nothing carried the bearer on); of those, 'aged out' had the end of the bearer's chain end its age, the rest died otherwise. Wood age is the years from the node's growth to the waking.

| age | seed | variant | woken | on ended | of which aged out | wood age all, median (max) | wood age on ended, median (max) | woken by bearer PA |
|---|---|---|---|---|---|---|---|---|
| 120 | 1001 | e1 | 282 | 0 | 0 | 17 (101) | [none] ([none]) | PA 6: 282 |
| 120 | 1007 | e1 | 863 | 47 | 0 | 17 (81) | 19 (62) | PA 6: 863 |
| 200 | 1007 | e1 | 3,927 | 861 | 0 | 19 (151) | 27 (151) | PA 6: 3,927 |
| 300 | 1001 | e1 | 2,326 | 676 | 0 | 21 (146) | 31 (143) | PA 6: 2,326 |
| 300 | 1007 | e1 | 8,321 | 3,140 | 0 | 22 (214) | 33 (214) | PA 6: 8,321 |
| 120 | 1001 | e2 | 2,631 | 574 | 513 | 17 (101) | 27 (83) | PA 6: 282, PA 7: 2,349 |
| 120 | 1007 | e2 | 7,221 | 1,746 | 1,207 | 17 (100) | 26 (100) | PA 6: 855, PA 7: 6,366 |
| 200 | 1007 | e2 | 27,545 | 11,772 | 5,955 | 20 (151) | 30 (151) | PA 6: 3,334, PA 7: 24,211 |
| 300 | 1001 | e2 | 18,527 | 9,002 | 4,671 | 22 (180) | 33 (180) | PA 6: 2,285, PA 7: 16,242 |
| 300 | 1007 | e2 | 52,829 | 28,866 | 11,504 | 23 (244) | 33 (244) | PA 6: 6,503, PA 7: 46,326 |

### 6. Buds woken by decade of waking (all / on ended wood)


120 years

| seed | variant | y1-10 | y11-20 | y21-30 | y31-40 | y41-50 | y51-60 | y61-70 | y71-80 | y81-90 | y91-100 | y101-110 | y111-120 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1001 | e1 | 0 / 0 | 0 / 0 | 3 / 0 | 13 / 0 | 18 / 0 | 20 / 0 | 30 / 0 | 25 / 0 | 27 / 0 | 37 / 0 | 45 / 0 | 64 / 0 |
| 1007 | e1 | 0 / 0 | 0 / 0 | 7 / 0 | 19 / 0 | 37 / 0 | 59 / 0 | 76 / 0 | 90 / 0 | 114 / 0 | 138 / 13 | 143 / 25 | 180 / 9 |
| 1001 | e2 | 0 / 0 | 0 / 0 | 5 / 0 | 51 / 0 | 72 / 0 | 147 / 0 | 199 / 0 | 243 / 5 | 357 / 90 | 468 / 150 | 499 / 153 | 590 / 176 |
| 1007 | e2 | 0 / 0 | 0 / 0 | 13 / 0 | 72 / 0 | 192 / 0 | 341 / 0 | 545 / 0 | 730 / 48 | 1066 / 213 | 1259 / 391 | 1451 / 517 | 1552 / 577 |

200 years

| seed | variant | y1-10 | y11-20 | y21-30 | y31-40 | y41-50 | y51-60 | y61-70 | y71-80 | y81-90 | y91-100 | y101-110 | y111-120 | y121-130 | y131-140 | y141-150 | y151-160 | y161-170 | y171-180 | y181-190 | y191-200 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1007 | e1 | 0 / 0 | 0 / 0 | 7 / 0 | 19 / 0 | 37 / 0 | 59 / 0 | 76 / 0 | 90 / 0 | 114 / 0 | 138 / 13 | 143 / 25 | 180 / 9 | 217 / 22 | 246 / 26 | 341 / 30 | 364 / 47 | 406 / 84 | 476 / 176 | 521 / 226 | 493 / 203 |
| 1007 | e2 | 0 / 0 | 0 / 0 | 13 / 0 | 72 / 0 | 192 / 0 | 341 / 0 | 545 / 0 | 730 / 48 | 1066 / 213 | 1259 / 391 | 1451 / 517 | 1552 / 577 | 1820 / 774 | 2054 / 935 | 2195 / 950 | 2556 / 1177 | 2641 / 1309 | 2856 / 1491 | 3088 / 1700 | 3114 / 1690 |

300 years

| seed | variant | y1-10 | y11-20 | y21-30 | y31-40 | y41-50 | y51-60 | y61-70 | y71-80 | y81-90 | y91-100 | y101-110 | y111-120 | y121-130 | y131-140 | y141-150 | y151-160 | y161-170 | y171-180 | y181-190 | y191-200 | y201-210 | y211-220 | y221-230 | y231-240 | y241-250 | y251-260 | y261-270 | y271-280 | y281-290 | y291-300 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1001 | e1 | 0 / 0 | 0 / 0 | 3 / 0 | 13 / 0 | 18 / 0 | 20 / 0 | 30 / 0 | 25 / 0 | 27 / 0 | 37 / 0 | 45 / 0 | 64 / 0 | 78 / 3 | 64 / 7 | 94 / 4 | 112 / 8 | 130 / 6 | 109 / 14 | 131 / 40 | 120 / 37 | 135 / 67 | 134 / 82 | 99 / 57 | 94 / 49 | 97 / 49 | 108 / 51 | 107 / 44 | 125 / 41 | 139 / 32 | 168 / 85 |
| 1007 | e1 | 0 / 0 | 0 / 0 | 7 / 0 | 19 / 0 | 37 / 0 | 59 / 0 | 76 / 0 | 90 / 0 | 114 / 0 | 138 / 13 | 143 / 25 | 180 / 9 | 217 / 22 | 246 / 26 | 341 / 30 | 364 / 47 | 406 / 84 | 476 / 176 | 521 / 226 | 493 / 203 | 485 / 193 | 490 / 214 | 498 / 221 | 463 / 247 | 476 / 264 | 432 / 210 | 445 / 239 | 440 / 250 | 339 / 236 | 326 / 205 |
| 1001 | e2 | 0 / 0 | 0 / 0 | 5 / 0 | 51 / 0 | 72 / 0 | 147 / 0 | 199 / 0 | 243 / 5 | 357 / 90 | 468 / 150 | 499 / 153 | 590 / 176 | 659 / 247 | 725 / 304 | 799 / 296 | 862 / 319 | 1003 / 383 | 1012 / 454 | 1034 / 545 | 1050 / 602 | 1009 / 626 | 990 / 615 | 922 / 601 | 784 / 494 | 773 / 493 | 799 / 502 | 718 / 455 | 824 / 478 | 897 / 409 | 1036 / 605 |
| 1007 | e2 | 0 / 0 | 0 / 0 | 13 / 0 | 72 / 0 | 192 / 0 | 341 / 0 | 545 / 0 | 730 / 48 | 1066 / 213 | 1259 / 391 | 1451 / 517 | 1552 / 577 | 1820 / 774 | 2054 / 935 | 2195 / 950 | 2556 / 1177 | 2641 / 1309 | 2856 / 1491 | 3088 / 1700 | 3114 / 1690 | 3186 / 1729 | 3248 / 1897 | 3331 / 2084 | 3187 / 2183 | 3008 / 2240 | 2555 / 1894 | 2209 / 1735 | 1810 / 1340 | 1461 / 1053 | 1289 / 939 |

### 7. Woken shoots at the end, and their yearly length growth

A woken shoot is held where the settled tree keeps its axis; alive where it or an axis carrying it on has a living apex. Length is its own axis's. Years 2, 3, 4 are its second to fourth cycles of growth (its first is partial): the median over held woken axes that grew in that year, in cm (n).

| age | seed | variant | held | alive | alive on ended | longest held m | longest alive m | year 2 cm (n) | year 3 cm (n) | year 4 cm (n) | year 2 on ended cm (n) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 120 | 1001 | e1 | 135 | 73 | 0 | 1.14 | 1.14 | 5.4 (127) | 5.3 (111) | 4.7 (97) | [none] (0) |
| 120 | 1007 | e1 | 412 | 196 | 14 | 1.29 | 1.23 | 5.0 (392) | 4.6 (328) | 4.2 (277) | 4.6 (35) |
| 200 | 1007 | e1 | 1,037 | 534 | 247 | 2.48 | 2.06 | 9.2 (968) | 7.8 (870) | 7.0 (777) | 10.4 (414) |
| 300 | 1001 | e1 | 224 | 159 | 85 | 2.05 | 1.44 | 8.8 (194) | 7.8 (170) | 7.0 (147) | 9.3 (97) |
| 300 | 1007 | e1 | 685 | 370 | 259 | 2.66 | 2.44 | 13.2 (651) | 10.9 (596) | 9.9 (548) | 14.2 (442) |
| 120 | 1001 | e2 | 1,442 | 729 | 233 | 2.40 | 2.40 | 7.1 (1368) | 6.6 (1180) | 6.1 (1034) | 9.6 (407) |
| 120 | 1007 | e2 | 3,688 | 1,873 | 750 | 3.36 | 2.71 | 6.9 (3491) | 6.2 (2978) | 5.7 (2501) | 7.2 (1203) |
| 200 | 1007 | e2 | 5,947 | 3,225 | 1,920 | 3.29 | 2.89 | 9.9 (5557) | 8.6 (4915) | 7.8 (4375) | 10.7 (3363) |
| 300 | 1001 | e2 | 1,521 | 919 | 610 | 2.16 | 2.16 | 8.9 (1371) | 7.7 (1214) | 7.0 (1060) | 9.1 (941) |
| 300 | 1007 | e2 | 3,075 | 1,523 | 1,176 | 3.24 | 2.34 | 10.8 (2891) | 9.4 (2627) | 8.8 (2401) | 12.4 (2219) |
