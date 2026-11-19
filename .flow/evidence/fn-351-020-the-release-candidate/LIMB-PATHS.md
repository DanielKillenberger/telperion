# The old Oregon white oak's limb paths: where a limb turns and why, 19 Nov 2026

Measurement only. Nothing here says how the generator should work or what should change; that is the host's. No preset, rule or product code was changed.

## Why

The owner, on the release candidate's oak at 300: "so much of this seems unnatural. no limb grows like that". `OLD-OAK-LIMBS.md` measured limbs running 42 to 74 m along their path with tips a few metres to some 25 m from their bases. This page takes each limb's path apart by the axes that laid it and the joins between them, and counts where its turning is.

## Method as run

- **Code.** Branch `fn-351-slender-probe` in `/home/daniel/Projects/telperion/.worktrees/slender` (candidate `3f06c3be6` plus the earlier reader `b532581cd`, `10d7bf92e`), commit `e924ae8fe`, local only. It adds `crates/telperion-core/src/pipeline/space/limb_paths.rs` (`#[cfg(test)]`, `#[ignore]`d) and opens five helpers of `slender_probe.rs` to it (`grown_by` is `grown` with a hook that changes the engine's species for the growth alone). `space.rs` gains one `#[cfg(test)] mod` line. Analysis: `.flow/evidence/fn-351-020-the-release-candidate/limb-paths/analyse.py` there (Python, standard library, counts and arithmetic only); runner `limb-paths/run.sh`.
- **The tree** is the pipeline's grown and converted tree, as in `OLD-OAK-LIMBS.md`: `telperion_space::grow`, `Establishing::apply`, `unfolded(.., Unfolding::WHOLE)`, `scaled` (scale 1). Wood under 0.2 mm is not drawn; internodes under 1 mm are merged.
- **Runs, living tips, "limb".** As `OLD-OAK-LIMBS.md`: a run is the nodes sharing one `Node::branch`; a living tip is the last drawn node of an axis whose `apex_end` is none. A limb here is every run but the trunk with basal diameter 5 cm or more and a living tip beyond it. Its **path** runs from its attachment node (its bearer's node) to its farthest living tip, through sub-runs. "Ten longest" = by that path; the summaries are over the limbs of 10 cm basal or more.
- **Which axis drew each node.** `unfolded` returns each axis's drawn nodes per phytomer place; the first place listing a node is the phytomer that drew it (a merged phytomer lists the node before it). A relay's join node, drawn inside its parent's span, is given its parent node's axis and flagged. A node's PA is its axis's, its cycle its phytomer's `cycle`.
- **Stretches and joins.** The path's segments (node to node) are grouped into stretches of one axis and one run. A join between stretches is named by the axes between them (walking the later axis up to the earlier through any that drew no node): any `Lateral` origin on that chain is a **lateral step**, else any `Relay` a **relay**, else a **continuation**; the same axis in another run is a **head** (the path going on along a stopped module's head that `aside` made its own run). None occurred as a head.
- **What ended an apex before a relay.** The settled structure does not record the reason (`grow/stop.rs` `Stop` lives in the grower's draws only). Recorded and reported: the replaced axis's PA, its `apex_end`, the relay's `blend`, and the replaced apex's years in its PA along its chain of same-PA relays (apex end minus the chain's first bud's birth). The class "age" means those years reached the PA's `lifespan` minus 1; "failure or abortion" is every other stop (viability failure, which shade raises, and abortion cannot be told apart from the structure). The class is by timing, not a recorded fact.
- **Turning.** At each interior node of a path, the angle between the segment into it and the segment out (zero-length segments skipped). A turn whose two segments are in one stretch is **inside an axis**; it is split into the first 0.5 m after the stretch began at a join and the rest. A turn across stretches is **at a join**, by the join's kind. "sum d-incl" and "sum d-plan" are the sums of the change of inclination and of azimuth times the cosine of the mean inclination at every turn.
- **Persistence.** The path resampled every 0.1 m by segment direction. 3D: lag at which the mean dot product of unit directions falls to 0.5. Horizontal heading: the same on the horizontal unit direction. Inclination: lag at which the normalised autocorrelation of the inclination about the limb's own mean falls to 0.5 (its standard deviation is given beside it). Lags searched to half the path; "> x" means not reached; a median counts an unreached length at its bound.
- **Decades.** A segment's length is added to the decade of its distal node's phytomer cycle (cycles 1 to 10 are y10). "Reach at the end of a decade" is the horizontal distance from the limb's base to the last path node grown by then, **in the final, grown positions** (where that node stood then was not recorded). "order breaks" counts segments whose cycle is earlier than the one before (0 everywhere).
- **Sag.** The tree at 300 on seed 1007 was grown a second time with every PA's `form.sag` at 0. Sag is left out of the rough layout grown with the tree (`grow/sketch.rs` lines 1 to 11) and is only read in the final lay (`grow/settle.rs` 139 to 144), so the grown structure is the same: checked, every axis's origin, PA, apex end and phytomer count, and every phytomer's key and radius, equal. The conversion drew 4 fewer nodes (4,864,852 against 4,864,856; its merge reads positions), so the path's nodes were found in the unsagged tree by identity: 7 of 142,231 path nodes are not drawn there and are left out of those paths, every identity found was unique.
- **Machine.** Each tree its own process, one at a time, `TELPERION_HEAVY_RESERVE=8 telperion-heavy <GB> --threads 8`: 10 GB at 120, 16 GB at 200 and 300. Wall and peak (by `peak.py`): 300/1007 with its unsagged second growth 609.7 s, 5,846 MiB; 300/1001 176.6 s, 2,211 MiB; 200/1007 207.2 s, 6,166 MiB; 120/1007 48.1 s, 5,223 MiB; 120/1001 20.7 s, 2,558 MiB; 40/1007 (8 GB) about 1.5 s. Runs 20:50 to 21:23. The first 300/1007 run (20:52 to 21:05) panicked on an index match of the unsagged nodes and was rerun (`FRICTION.md`). No GPU, no browser.

## Commands

```
cd /home/daniel/Projects/telperion/.worktrees/slender
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --threads 4 -- cargo test --profile ci -p telperion-core --lib --no-run
bash .flow/evidence/fn-351-020-the-release-candidate/limb-paths/run.sh $PWD/target/ci/deps/telperion_core-71f9d19efd7c6d3e
E=.flow/evidence/fn-351-020-the-release-candidate
python3 -I $E/limb-paths/analyse.py $E/raw/limb-paths <fn-319 evidence>/limb-paths 300-1007 300-1001 200-1007 120-1007 120-1001 40-1007
```

One tree by hand: `LIMB_AGE=300 LIMB_SEED=1007 LIMB_OUT=<dir> LIMB_UNSAGGED=1 <test binary> limb_paths --ignored --nocapture`. Raw TSVs (gitignored) in the probe worktree's `raw/limb-paths/`: `limb-runs`, `limb-nodes`, `limb-axes`, `limb-species`, `limb-unsagged` per tree, `summary.md`, `logs/`.

## Counted at a glance (no verdicts)

Limbs of 10 cm basal or more; turning in degrees per metre of path, its shares of the total.

| tree | limbs | deg/m | inside axes, past 0.5 m of a join | inside axes, first 0.5 m after a join | at relay joins | at lateral steps | at continuations | relay join turn median / p90 deg | lateral step turn median deg | persistence 3D / plan / inclination m (median) | reach / path (median) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 40/1007 | 5 | 21.5 | 40.1% | 8.5% | 25.6% | 25.9% | 0.0% | 11.2 / 24.4 | 34.3 | 2.9 / 2.9 / 0.4 | 0.59 |
| 120/1001 | 43 | 46.4 | 13.5% | 45.7% | 28.1% | 12.7% | 0.0% | 10.5 / 13.0 | 57.1 | 6.3 / 4.8 / 1.0 | 0.56 |
| 120/1007 | 91 | 34.1 | 21.8% | 33.1% | 21.6% | 23.5% | 0.0% | 9.8 / 13.0 | 57.2 | 6.0 / 5.4 / 1.3 | 0.54 |
| 200/1007 | 162 | 83.2 | 5.7% | 53.1% | 34.9% | 6.3% | 0.0% | 11.9 / 14.7 | 57.1 | 4.7 / 3.0 / 0.8 | 0.43 |
| 300/1001 | 63 | 145.9 | 1.9% | 51.9% | 43.1% | 3.1% | 0.0% | 14.1 / 17.8 | 57.2 | 1.6 / 1.3 / 0.7 | 0.26 |
| 300/1007 | 124 | 129.5 | 2.7% | 49.9% | 41.9% | 5.5% | 0.0% | 13.9 / 18.2 | 57.2 | 2.0 / 1.6 / 0.7 | 0.36 |

- **The old paths are chains of one-year relays.** On the ten longest limbs at 300 there are 1,359 (seed 1007) and 1,918 (seed 1001) relays: 16 to 233 per limb on seed 1007 and 111 to 229 on seed 1001. 91% and 97% of those relay axes ended their apex in the cycle after their bud (median 1 cycle), each grew a median 6 phytomers and laid a median 0.19 and 0.17 m of path, and 92% and 97% have blend 1. The apexes they replaced were PA 7 in 1,275 of 1,359 and 1,899 of 1,918; 1,220 of 1,359 and 1,855 of 1,918 had spent 60 or more years in PA 7 along their relay chain (median 143 and 153), PA 7's `lifespan` being 60. At 120 the same paths hold 53 relays (seed 1007, median 8 cycles, 1.27 m each) and 230 (seed 1001, median 1 cycle, 0.21 m).
- **Inside a PA 7 axis the path turns about ten times what it turns inside PA 6 or PA 9:** 127 and 138 deg/m (300/1007, 300/1001) against 13 and 12 (PA 6) and 17 and 15 (PA 9). Those PA 7 axes are the one-year relays, so the "first 0.5 m after a join" column is nearly all of them.
- **Sag's part on the ten longest limbs at 300/1007:** total turning 47,869 deg before sag and 47,993 after (+0.3%), path length the same to the 0.1 m; tortuosity (path over straight base-to-tip) median 1.70 before and 1.90 after, the largest rise on run 274 (1.46 to 2.31).
- **Laying against reaching (300/1007, 124 limbs of 10 cm or more):** they laid 11 m (y20) rising to 205 m (y300) of path a decade between them; the median tip reach stood at 5.7 m at y130 and 9.2 m at y300. Of the ten longest, six are farther out at y300 than at y250 and four nearer (runs 408 by 3.0 m, 1985 by 3.3 m, 110 by 3.4 m, 1201 by 3.3 m; final positions); per 50-year block each of the ten laid 7 to 13 m of path from y51 on.

## Drawings

`limb-paths/` beside this page: the three longest limbs of 300/1007 (`longest-1-run408`, `longest-2-run117`, `longest-3-run1985`) and the three most tortuous of 10 cm or more (`tortuous-1-run35928` 9.5, `tortuous-2-run46637` 6.7, `tortuous-3-run17423` 3.5), each `.svg` (written by `analyse.py`) and `.png` (`rsvg-convert`). Plan and side view at one scale per drawing with a 5 m bar; colour by how the stretch was entered (black the limb's own axis, orange after a relay, blue after a continuation, green after a lateral step); an orange dot at each relay join; `yN` at the first node grown in each 50-year block; dashed the straight base-to-tip line. The side view is the vertical plane through base and tip.

## The rows that bend or direct a shoot, and what the code does with them

The oak's values as the engine reads them (`limb-species-*.tsv`, the same in every tree), for the PAs on these paths (6, 7, 9, 12, 13, 14; 2 to 4 are the trunk's). Every PA's `form.plane`, `dominance`, `insertion_spread`, `tropism_spread`, `internode_spread` and `erection` is 0; every `relay_at` is 1; `divergence` 2.513 everywhere.

| row | PA 6 | PA 7 | PA 9 | PA 12 | PA 13 | PA 14 | what the code does with it |
|---|---|---|---|---|---|---|---|
| `form.tropism` | 0.5 | 0.48 | 0.33 | 0.8 | 0.4 | 0 | Each node turns the running direction in its vertical plane by the share 1 - e^(-tropism x turning x length) of its gap to `elevation` (`geometry/lay.rs` 237 to 246, `toward_elevation` 460). |
| `form.elevation` (deg) | 60.2 | 51.6 | 11.5 | 11.5 | 11.5 | 0 | The inclination that turn closes on (`lay.rs` 239, 476 to 480). |
| `form.wander` (rad/m) | 0.5 | 0.35 | 0.4 | 0.4 | 0.4 | 0 | Each node draws a signed turn of up to wander x length about a keyed pivot square to the running direction (`lay.rs` 249 to 257). |
| `form.bend_length` (m) | 3.0 | 1.5 | 0 | 0 | 0 | 0 | Above 0, the draw kicks a curvature that relaxes by e^(-length / bend_length) each node and the node turns by curvature x length (`lay.rs` 258 to 274); at 0 each node's own turn, independent (275 to 282). A continuation or relay starts with its bearer's curvature (`geometry/place.rs` 138 to 141). |
| `insertion` (rad) | 0.5 | 0.6 | 1.0 | 0.8 | 0.8 | 0.9 | The angle a lateral bud leaves its bearer's heading at (`geometry.rs` 326 to 333); a relay's own bud too, at its own PA's angle, its heading then blended from the bearer's running line by `blend` (`geometry.rs` 211 to 225). |
| `form.roll` (rad) | 0.8 | 0.8 | 1.2 | 1.2 | 1.2 | [default 0] | A lateral's azimuth about its bearer turned by up to roll either way, keyed (`geometry.rs` 319 to 325). |
| `divergence` (rad/rank) | 2.513 | 2.513 | 2.513 | 2.513 | 2.513 | 2.513 | The azimuth step from node to node a lateral stands at (`geometry.rs` 322 to 325); a relay runs its parent's phase on by 1 - blend (`phase_by`, 363 to 379). |
| `epitony` | 0.2 | 0.2 | 0.2 | 0 | 0 | 0 | A relay bud's azimuth turned towards its bearer's upper side (`geometry.rs` 217 to 219, `turned` 384 to 398). |
| `takeover` | 0 | 0.75 | 0.75 | 0 | 0 | 0 | A relay's direction runs back onto its parent's running line by takeover x blend at its base, fading as its own pull fades over its reach (`geometry.rs` 238 to 253, `lay.rs` 323 to 332). |
| `straightening` | 0.15 | 0 | 0 | 0 | 0 | 0 | A lateral's base pulled towards the vertical, fading to none over the axis's scaled reach; a relay carries its parent's pull by 1 - blend (`geometry.rs` 107 to 120, `lay.rs` 299 to 336, `handed` 151). |
| `erection` | 0 | 0 | 0 | 0 | 0 | 0 | Adds 1 - e^(-erection x years) to that pull (`geometry.rs` 109 to 111). Dormant in the oak. |
| `form.sag` | 5e-6 | 5e-6 | 5e-6 | 5e-6 | 5e-6 | 5e-6 | In the final lay only, each phytomer turns down by sag x its moment over radius^4 (`lay.rs` 286 to 298, `geometry/sagged.rs` 15 to 65). |
| `lifespan`, `continuation` | 500, 0 | 60, 0 | 12, 1 | 4, 0 | 5, 0 | 3, 0 | An apex that spends its lifespan with no successor (continuation 0) stops as `Ended` (`grow/stop.rs` 47 to 56). |
| `relay`, `relayEnded`, `relayFailed` | 1, 1, 1 | 1, 1, 1 | 1, 1, 1 | 0 | 0 | 0 | The share of an aborted, ended or failed apex a relay bud takes over (`stop.rs` 28 to 34, 262 to 286). An ended age's relay "grows a whole first unit" and carries the apex's time in its PA on (`stop.rs` 199 to 216). |
| `abortion`, `viability` | 0.15, 1 | 0.1, 0.999 | 0, 0.98 | 0, 0.93 | 0, 0.98 | 0, 0.9 | The other stops a relay takes over; shade raises the viability hazard (`shadeHazard` 1). |
| `internode` (m) | 0.035 | 0.03 | 0.017 | 0.015 | 0.012 | 0.006 | A node's step length, times its scale (`lay.rs` 235 to 236). |
| relay `blend` (not a row) | | | | | | | The stop's presence (`stop.rs` 123, 278): how far a relay is its own bud rather than the continuation it replaces; it scales the relay's turn from the line, its take-over, and what it inherits. |

The wander-alone and tropism-alone columns in each tree's item 5 table: wander with memory gives an RMS curvature of wander / sqrt 3 rad/m (each kick's spread is the draw's, `lay.rs` 263 to 267: `keep` and `rest(keep)`), wander without memory a mean turn of wander / 2 rad/m (the draw is uniform on -1 to 1); tropism alone is each measured node's gap to its elevation times 1 - e^(-tropism x length), summed over the nodes' length, at the measured inclination (an estimate of tropism's turn on that path, not a run with the other rows off). Straightening, take-over, epitony and the relay's own insertion act at or near a join and are not computable node by node without the walk's state; they were not separated.

## Not measured

- Which stop ended each apex is not in the settled structure; the classes are by timing only.
- Where a node stood in an earlier year: the decade reach uses final positions.
- Turning with straightening, take-over or epitony off: no tree was grown with those rows changed.
- Sag's part at any tree but 300/1007; 7 path nodes not drawn in the unsagged tree.
- Seed 1012, and 40/80 years on seed 1001; 80 years on any seed.
- The mesh, leaves and twig expansion.

## Tables, every tree, as `analyse.py` printed them

### 300-1007: the ten longest limbs, the path taken apart (item 1)

| run | order | basal cm | path m | reach m | stretches | relays | continuations | lateral steps | heads | m own axis | m relay | m continuation | m lateral | m head | PAs along (PA:m) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 124.3 | 60.3 | 22.5 | 132 | 129 | 0 | 2 | 0 | 2.4 | 56.0 | 0.0 | 1.9 | 0.0 | 6:26.8 7:33.5 |
| 117 | 1 | 121.0 | 57.1 | 28.9 | 201 | 199 | 0 | 1 | 0 | 5.6 | 50.9 | 0.0 | 0.6 | 0.0 | 6:7.4 7:49.7 |
| 1985 | 2 | 66.9 | 55.9 | 20.9 | 130 | 128 | 0 | 1 | 0 | 0.2 | 54.0 | 0.0 | 1.6 | 0.0 | 6:22.4 7:33.5 |
| 274 | 1 | 92.6 | 55.1 | 23.3 | 63 | 44 | 1 | 17 | 0 | 1.5 | 29.7 | 0.6 | 23.3 | 0.0 | 6:16.5 7:14.7 9:23.3 12:0.6 |
| 5038 | 1 | 84.7 | 54.2 | 19.4 | 42 | 16 | 0 | 25 | 0 | 3.7 | 28.2 | 0.0 | 22.4 | 0.0 | 6:21.5 7:10.5 9:22.2 |
| 6799 | 2 | 59.6 | 50.5 | 18.7 | 41 | 16 | 0 | 24 | 0 | 0.7 | 28.2 | 0.0 | 21.7 | 0.0 | 6:17.9 7:10.5 9:22.2 |
| 110 | 1 | 82.2 | 50.0 | 8.4 | 235 | 233 | 0 | 1 | 0 | 0.2 | 48.8 | 0.0 | 1.0 | 0.0 | 6:0.2 7:49.8 |
| 1067 | 1 | 46.4 | 50.0 | 18.0 | 212 | 210 | 0 | 1 | 0 | 0.2 | 49.2 | 0.0 | 0.6 | 0.0 | 6:4.3 7:45.7 |
| 1384 | 2 | 83.7 | 49.9 | 20.7 | 162 | 151 | 0 | 10 | 0 | 0.2 | 36.6 | 0.0 | 13.1 | 0.0 | 6:0.2 7:37.4 9:12.3 |
| 1201 | 2 | 22.9 | 49.8 | 8.5 | 234 | 233 | 0 | 0 | 0 | 1.0 | 48.8 | 0.0 | 0.0 | 0.0 | 7:49.8 |

300-1007: what the structure records of each apex a relay on these ten paths replaced (PA, years in that PA along its relay chain against the PA's lifespan; the reason is not recorded, the class is by timing):

| PA replaced | class by timing | relays | years in PA, median | min | max |
|---|---|---|---|---|---|
| 6 | failure or abortion | 72 | 27 | 1 | 105 |
| 7 | age | 1220 | 143 | 60 | 284 |
| 7 | failure or abortion | 55 | 31 | 3 | 57 |
| 9 | failure or abortion | 12 | 3 | 2 | 7 |

Relays on these ten paths: 1359; cycles from bud to apex end, median 1, share ending in 1 cycle 0.91, still living 0; phytomers per relay axis, median 6; path per relay stretch, median 0.192 m.

Relay blend on these paths: median 1.000, min 0.003, share at 1: 0.92 (n 1359).

### 300-1007: where the turning is (item 2)

| run | path m | total turn deg | deg/m | inside axes, past 0.5 m of a join | inside axes, first 0.5 m after a join | at relays | at continuations | at lateral steps | at heads | inside share (both) | sum d-incl deg | sum d-plan deg |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 60.3 | 3960 | 65.6 | 261 | 2131 | 1504 | 0 | 63 | 0 | 0.60 | 2503 | 2547 |
| 117 | 57.1 | 6339 | 111.1 | 167 | 3558 | 2579 | 0 | 34 | 0 | 0.59 | 4001 | 4018 |
| 1985 | 55.9 | 3877 | 69.3 | 231 | 2129 | 1482 | 0 | 34 | 0 | 0.61 | 2456 | 2491 |
| 274 | 55.1 | 2582 | 46.8 | 413 | 705 | 585 | 2 | 877 | 0 | 0.43 | 1784 | 1614 |
| 5038 | 54.2 | 2161 | 39.9 | 432 | 241 | 174 | 0 | 1314 | 0 | 0.31 | 1276 | 1503 |
| 6799 | 50.5 | 2085 | 41.3 | 392 | 233 | 174 | 0 | 1286 | 0 | 0.30 | 1214 | 1468 |
| 110 | 50.0 | 7405 | 148.1 | 81 | 3912 | 3383 | 0 | 29 | 0 | 0.54 | 4724 | 4807 |
| 1067 | 50.0 | 6737 | 134.8 | 97 | 3902 | 2704 | 0 | 34 | 0 | 0.59 | 4058 | 4614 |
| 1384 | 49.9 | 5474 | 109.6 | 182 | 2408 | 2336 | 0 | 547 | 0 | 0.47 | 3609 | 3261 |
| 1201 | 49.8 | 7373 | 148.2 | 111 | 3879 | 3383 | 0 | 0 | 0 | 0.54 | 4709 | 4780 |
| all 124 runs >=10 cm | 3694.3 | 478275 | 129.5 | 13062 | 238624 | 200215 | 7 | 26367 | 0 | 0.53 | 300536 | 311797 |
| the same, deg per m of path | | | 129.5 | 3.54 | 64.59 | 54.20 | 0.00 | 7.14 | 0.00 | | | |

300-1007: the turn at a join, degrees (all runs >=10 cm; joins counted once per path they lie on):

| join | n | median | p90 | max |
|---|---|---|---|---|
| relay | 14318 | 13.9 | 18.2 | 35.7 |
| continuation | 7 | 1.5 | 1.5 | 1.5 |
| lateral | 499 | 57.2 | 57.6 | 59.9 |
| head | 0 | | | |

### 300-1007: how long a heading is kept (item 3)

| run | path m | persistence 3D m | horizontal heading m | inclination m | inclination sd deg | net horizontal reach m | horizontal path m | reach / horizontal path | reach / path |
|---|---|---|---|---|---|---|---|---|---|
| 408 | 60.3 | 5.40 | 5.60 | 0.80 | 24.9 | 22.5 | 46.7 | 0.48 | 0.37 |
| 117 | 57.1 | 8.50 | 2.10 | 0.70 | 23.8 | 28.9 | 44.8 | 0.64 | 0.51 |
| 1985 | 55.9 | 5.00 | 5.00 | 0.80 | 25.1 | 20.9 | 43.9 | 0.48 | 0.37 |
| 274 | 55.1 | 4.50 | 3.00 | 10.00 | 43.6 | 23.3 | 40.0 | 0.58 | 0.42 |
| 5038 | 54.2 | 3.10 | 2.20 | 5.70 | 36.7 | 19.4 | 41.7 | 0.46 | 0.36 |
| 6799 | 50.5 | 2.90 | 2.40 | 5.20 | 36.1 | 18.7 | 40.0 | 0.47 | 0.37 |
| 110 | 50.0 | 1.90 | 1.20 | 0.70 | 27.7 | 8.4 | 37.4 | 0.22 | 0.17 |
| 1067 | 50.0 | 1.80 | 1.00 | 1.10 | 28.8 | 18.0 | 37.6 | 0.48 | 0.36 |
| 1384 | 49.9 | 1.90 | 1.60 | 0.90 | 27.3 | 20.7 | 41.4 | 0.50 | 0.41 |
| 1201 | 49.8 | 1.90 | 1.10 | 0.70 | 27.4 | 8.5 | 37.3 | 0.23 | 0.17 |
| median of 124 runs >=10 cm (an unreached length counted at its bound) | 30.0 | 2.00 | 1.60 | 0.70 | | 9.2 | 23.7 | 0.46 | 0.36 |

### 300-1007: when it was laid (item 4): path m added in each decade / tip's horizontal distance from the base at its end, m

| run | y10 | y20 | y30 | y40 | y50 | y60 | y70 | y80 | y90 | y100 | y110 | y120 | y130 | y140 | y150 | y160 | y170 | y180 | y190 | y200 | y210 | y220 | y230 | y240 | y250 | y260 | y270 | y280 | y290 | y300 | order breaks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 |  | 1.5/0.7 | 2.2/2.2 | 2.3/3.8 | 2.4/5.6 | 2.7/7.9 | 2.7/10.4 | 2.7/11.3 | 2.7/11.4 | 1.8/12.1 | 1.5/13.0 | 1.4/14.0 | 1.5/14.7 | 1.5/15.1 | 1.5/15.8 | 1.8/15.8 | 1.8/16.1 | 1.9/16.9 | 1.9/18.1 | 2.1/19.3 | 2.1/20.8 | 2.2/22.4 | 2.4/24.6 | 2.2/26.3 | 2.3/25.5 | 2.2/23.8 | 2.1/22.5 | 2.1/21.6 | 2.3/22.0 | 2.3/22.5 | 0 |
| 117 |  | 1.6/0.7 | 2.1/1.9 | 1.9/3.5 | 2.2/5.5 | 1.3/6.6 | 1.8/8.3 | 2.1/10.2 | 2.1/11.9 | 2.1/13.5 | 2.1/14.8 | 2.0/16.3 | 2.1/17.8 | 1.9/18.5 | 1.9/19.6 | 2.0/20.7 | 1.9/20.1 | 2.0/19.7 | 2.0/20.1 | 1.8/20.8 | 1.9/20.1 | 1.7/20.9 | 1.9/22.4 | 2.0/23.5 | 1.8/24.5 | 1.9/24.7 | 2.2/25.4 | 2.1/25.4 | 2.3/27.1 | 2.3/28.9 | 0 |
| 1985 |  |  |  | 1.7/1.0 | 2.4/2.8 | 2.7/5.1 | 2.7/7.6 | 2.7/8.5 | 2.7/8.8 | 1.8/9.6 | 1.5/10.6 | 1.4/11.7 | 1.5/12.4 | 1.5/12.9 | 1.5/13.6 | 1.8/13.9 | 1.8/14.4 | 1.9/15.4 | 1.9/16.7 | 2.1/18.0 | 2.1/19.4 | 2.2/21.0 | 2.4/23.2 | 2.2/24.9 | 2.3/24.2 | 2.2/22.6 | 2.1/21.2 | 2.1/20.3 | 2.3/20.7 | 2.3/20.9 | 0 |
| 274 |  | 1.1/0.5 | 2.0/1.3 | 2.0/2.1 | 2.1/2.9 | 1.7/3.4 | 2.0/3.6 | 1.6/3.7 | 1.3/3.9 | 1.2/4.5 | 1.6/5.8 | 1.4/6.8 | 1.7/8.0 | 1.7/8.9 | 1.4/9.8 | 1.7/11.1 | 1.9/12.3 | 2.0/13.7 | 1.9/15.0 | 1.4/15.7 | 1.1/16.5 | 1.8/17.3 | 2.5/19.3 | 3.0/20.0 | 2.2/19.9 | 2.5/18.4 | 2.7/18.9 | 2.7/20.5 | 2.6/21.4 | 2.5/23.3 | 0 |
| 5038 |  |  | 0.8/0.5 | 2.2/1.5 | 2.3/1.6 | 2.5/1.9 | 2.5/3.1 | 2.5/4.9 | 2.6/6.8 | 2.7/7.7 | 2.8/8.2 | 2.4/9.5 | 2.2/11.4 | 2.5/13.7 | 2.3/15.8 | 2.1/17.8 | 1.6/18.3 | 1.7/19.0 | 1.9/20.4 | 1.6/20.6 | 1.9/19.8 | 1.6/18.5 | 1.3/17.4 | 1.3/17.6 | 1.3/18.5 | 1.6/19.3 | 1.7/20.3 | 1.7/21.2 | 1.3/20.5 | 1.4/19.4 | 0 |
| 6799 |  |  |  |  | 1.6/0.4 | 2.5/0.8 | 2.5/1.4 | 2.5/3.2 | 2.6/5.0 | 2.7/6.0 | 2.8/6.8 | 2.4/8.4 | 2.2/10.4 | 2.5/12.7 | 2.3/14.7 | 2.1/16.6 | 1.6/17.2 | 1.7/17.9 | 1.9/19.3 | 1.6/19.6 | 1.9/19.0 | 1.6/17.6 | 1.3/16.6 | 1.3/16.7 | 1.3/17.6 | 1.6/18.4 | 1.7/19.4 | 1.7/20.4 | 1.3/19.8 | 1.4/18.7 | 0 |
| 110 |  | 1.4/1.0 | 1.9/2.5 | 1.8/3.6 | 1.5/4.2 | 1.1/4.4 | 1.2/4.7 | 1.5/4.8 | 1.8/4.9 | 1.9/6.1 | 1.5/7.2 | 1.5/8.3 | 1.7/9.1 | 1.6/9.7 | 1.5/10.5 | 1.5/11.0 | 1.5/11.5 | 1.8/11.6 | 1.8/12.5 | 1.6/13.5 | 1.6/13.1 | 1.7/13.8 | 1.8/14.3 | 2.2/13.0 | 2.2/11.8 | 1.8/10.8 | 2.0/10.4 | 2.1/9.8 | 2.2/9.3 | 2.3/8.4 | 0 |
| 1067 |  | 0.4/0.3 | 2.1/1.8 | 2.4/3.4 | 2.1/4.6 | 2.2/5.8 | 1.5/6.8 | 1.5/7.8 | 1.4/8.8 | 1.4/9.5 | 1.4/9.2 | 1.6/10.4 | 1.4/11.4 | 1.4/11.8 | 1.8/11.7 | 2.1/12.7 | 2.0/11.9 | 2.1/11.6 | 1.8/12.1 | 1.7/12.1 | 1.7/11.7 | 1.7/12.5 | 1.6/12.9 | 1.8/14.1 | 1.8/14.4 | 1.8/15.4 | 1.8/16.7 | 2.0/17.7 | 1.8/18.4 | 1.8/18.0 | 0 |
| 1384 |  |  |  |  | 1.6/1.4 | 1.7/2.7 | 1.8/4.1 | 1.6/5.4 | 2.0/7.2 | 2.6/9.4 | 2.3/10.8 | 1.8/10.9 | 1.5/11.7 | 1.5/11.5 | 1.6/12.7 | 1.5/13.6 | 1.7/14.3 | 1.7/13.8 | 1.7/13.7 | 1.9/14.5 | 1.9/14.9 | 1.8/16.1 | 1.9/15.4 | 1.6/15.7 | 1.9/16.2 | 1.4/16.4 | 2.2/16.4 | 2.0/16.7 | 3.5/17.6 | 3.0/20.7 | 0 |
| 1201 |  | 1.2/1.0 | 1.9/2.5 | 1.8/3.5 | 1.5/4.2 | 1.1/4.4 | 1.2/4.7 | 1.5/4.9 | 1.8/5.0 | 1.9/6.2 | 1.5/7.2 | 1.5/8.4 | 1.7/9.2 | 1.6/9.8 | 1.5/10.6 | 1.5/11.1 | 1.5/11.5 | 1.8/11.6 | 1.8/12.6 | 1.6/13.6 | 1.6/13.1 | 1.7/13.8 | 1.8/14.4 | 2.2/13.0 | 2.2/11.8 | 1.8/10.8 | 2.0/10.5 | 2.1/9.8 | 2.2/9.4 | 2.3/8.5 | 0 |

300-1007, the same in 50-year blocks: path m added in the block / reach m at its end

| run | y1-50 | y51-100 | y101-150 | y151-200 | y201-250 | y251-300 |
|---|---|---|---|---|---|---|
| 408 | 8.4/5.6 | 12.6/12.1 | 7.5/15.8 | 9.5/19.3 | 11.2/25.5 | 11.1/22.5 |
| 117 | 7.7/5.5 | 9.5/13.5 | 9.9/19.6 | 9.9/20.8 | 9.2/24.5 | 10.8/28.9 |
| 1985 | 4.0/2.8 | 12.6/9.6 | 7.5/13.6 | 9.5/18.0 | 11.2/24.2 | 11.1/20.9 |
| 274 | 7.1/2.9 | 7.8/4.5 | 7.8/9.8 | 8.8/15.7 | 10.7/19.9 | 12.9/23.3 |
| 5038 | 5.3/1.6 | 12.9/7.7 | 12.2/15.8 | 8.9/20.6 | 7.3/18.5 | 7.7/19.4 |
| 6799 | 1.6/0.4 | 12.9/6.0 | 12.2/14.7 | 8.9/19.6 | 7.3/17.6 | 7.7/18.7 |
| 110 | 6.7/4.2 | 7.5/6.1 | 7.7/10.5 | 8.2/13.5 | 9.4/11.8 | 10.5/8.4 |
| 1067 | 7.0/4.6 | 8.0/9.5 | 7.6/11.7 | 9.7/12.1 | 8.6/14.4 | 9.1/18.0 |
| 1384 | 1.6/1.4 | 9.8/9.4 | 8.7/12.7 | 8.5/14.5 | 9.2/16.2 | 12.2/20.7 |
| 1201 | 6.4/4.2 | 7.5/6.2 | 7.7/10.6 | 8.2/13.6 | 9.4/11.8 | 10.5/8.5 |
| sum over 124 runs >=10 cm / median reach |  | 11/0.5 | 29/0.8 | 46/1.5 | 57/1.9 | 65/2.2 | 77/2.7 | 81/3.2 | 91/3.7 | 98/4.3 | 96/4.9 | 102/5.2 | 107/5.7 | 113/5.9 | 123/5.7 | 132/5.6 | 137/5.8 | 146/6.2 | 151/6.9 | 154/7.6 | 158/7.7 | 163/7.6 | 177/7.9 | 191/7.7 | 191/7.5 | 191/7.8 | 198/8.0 | 200/8.5 | 203/9.0 | 205/9.2 | |

### 300-1007: node-to-node turning inside an axis, by PA (item 5; all runs >=10 cm, each node once)

| PA | nodes | mean seg m | mean deg/node | p90 deg/node | deg/m (sum/sum) | p90 deg/m per node | mean inclination deg |
|---|---|---|---|---|---|---|---|
| 6 | 6620 | 0.0302 | 0.39 | 0.70 | 13.0 | 21.6 | 43.7 |
| 7 | 67026 | 0.0241 | 3.06 | 7.09 | 127.0 | 354.3 | 29.5 |
| 9 | 8065 | 0.0236 | 0.40 | 0.90 | 17.0 | 37.4 | -4.2 |
| 12 | 48 | 0.0226 | 0.51 | 1.30 | 22.8 | 43.0 | 3.3 |
| 13 | 109 | 0.0252 | 0.38 | 0.69 | 15.3 | 31.7 | -25.8 |
| 14 | 30 | 0.0094 | 0.11 | 0.35 | 11.5 | 270.7 | -3.1 |

### 300-1007: what each row alone gives, where the code makes it computable (item 5)

| PA | wander rad/m | bend_length m | tropism | elevation deg | wander alone, deg/m | tropism alone at the measured inclination, deg/m | measured deg/m |
|---|---|---|---|---|---|---|---|
| 6 | 0.5 | 3.0 | 0.5 | 60.2 | 16.5 (RMS curvature, wander/sqrt 3) | 9.4 | 13.0 |
| 7 | 0.35 | 1.5 | 0.48 | 51.6 | 11.6 (RMS curvature, wander/sqrt 3) | 12.7 | 127.0 |
| 9 | 0.4 | 0.0 | 0.33 | 11.5 | 11.5 (mean, wander/2) | 10.9 | 17.0 |
| 12 | 0.4 | 0.0 | 0.8 | 11.5 | 11.5 (mean, wander/2) | 17.9 | 22.8 |
| 13 | 0.4 | 0.0 | 0.4 | 11.5 | 11.5 (mean, wander/2) | 11.9 | 15.3 |
| 14 | 0.0 | 0.0 | 0.0 | 0.0 | 0 | 0.0 | 11.5 |

### 300-1007: sag's part (item 6), the same ten paths before sag (every form.sag 0) and as grown

| run | path m before | after | chord m before | after | tortuosity before | after | total turn deg before | after | deg/m before | after | inside axes before | after | at joins before | after | reach m before | after |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 60.3 | 60.3 | 39.0 | 36.7 | 1.55 | 1.65 | 3956 | 3960 | 65.6 | 65.6 | 2389 | 2393 | 1567 | 1567 | 20.6 | 22.5 |
| 117 | 57.1 | 57.1 | 40.3 | 39.5 | 1.42 | 1.44 | 6341 | 6339 | 111.1 | 111.1 | 3729 | 3725 | 2613 | 2613 | 26.8 | 28.9 |
| 1985 | 55.9 | 55.9 | 35.4 | 33.2 | 1.58 | 1.69 | 3873 | 3877 | 69.2 | 69.3 | 2357 | 2360 | 1516 | 1516 | 19.1 | 20.9 |
| 274 | 55.1 | 55.1 | 37.8 | 23.9 | 1.46 | 2.31 | 2495 | 2582 | 45.3 | 46.8 | 1032 | 1119 | 1462 | 1464 | 29.3 | 23.3 |
| 5038 | 54.2 | 54.2 | 27.1 | 23.7 | 2.00 | 2.29 | 2166 | 2161 | 40.0 | 39.9 | 679 | 673 | 1488 | 1488 | 20.4 | 19.4 |
| 6799 | 50.5 | 50.5 | 24.4 | 21.4 | 2.07 | 2.36 | 2090 | 2085 | 41.4 | 41.3 | 631 | 625 | 1459 | 1460 | 19.5 | 18.7 |
| 110 | 50.0 | 50.0 | 28.3 | 25.9 | 1.77 | 1.93 | 7400 | 7405 | 148.0 | 148.1 | 3990 | 3993 | 3411 | 3412 | 8.4 | 8.4 |
| 1067 | 50.0 | 50.0 | 29.2 | 29.4 | 1.71 | 1.70 | 6718 | 6737 | 134.4 | 134.8 | 3980 | 3998 | 2738 | 2739 | 8.4 | 18.0 |
| 1384 | 49.9 | 49.9 | 29.7 | 26.6 | 1.68 | 1.87 | 5461 | 5474 | 109.3 | 109.6 | 2579 | 2590 | 2882 | 2883 | 18.9 | 20.7 |
| 1201 | 49.8 | 49.8 | 28.1 | 25.7 | 1.77 | 1.94 | 7368 | 7373 | 148.1 | 148.2 | 3986 | 3990 | 3382 | 3383 | 8.4 | 8.5 |
| ten together | 532.9 | 532.9 | | | | | 47869 | 47993 | 89.8 | 90.1 | 25352 | 25467 | 22517 | 22526 | | |

Drawings (300-1007): longest ['408', '117', '1985'], most tortuous >=10 cm [('35928', 9.52), ('46637', 6.66), ('17423', 3.53)]

### 300-1001: the ten longest limbs, the path taken apart (item 1)

| run | order | basal cm | path m | reach m | stretches | relays | continuations | lateral steps | heads | m own axis | m relay | m continuation | m lateral | m head | PAs along (PA:m) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 69.3 | 53.9 | 15.9 | 192 | 190 | 0 | 1 | 0 | 0.2 | 48.5 | 0.0 | 5.2 | 0.0 | 6:9.9 7:44.0 |
| 120 | 1 | 104.1 | 53.5 | 4.1 | 134 | 117 | 0 | 16 | 0 | 0.2 | 36.8 | 0.0 | 16.6 | 0.0 | 6:5.3 7:31.8 9:16.2 13:0.1 |
| 259 | 1 | 23.7 | 50.6 | 1.1 | 230 | 229 | 0 | 0 | 0 | 2.2 | 48.4 | 0.0 | 0.0 | 0.0 | 7:50.6 |
| 5016 | 2 | 22.7 | 48.2 | 3.3 | 127 | 111 | 0 | 15 | 0 | 0.3 | 31.6 | 0.0 | 16.3 | 0.0 | 7:31.8 9:16.2 13:0.1 |
| 1063 | 2 | 26.6 | 47.3 | 12.5 | 221 | 220 | 0 | 0 | 0 | 3.7 | 43.6 | 0.0 | 0.0 | 0.0 | 7:47.3 |
| 333 | 1 | 19.5 | 46.6 | 3.8 | 229 | 228 | 0 | 0 | 0 | 0.8 | 45.8 | 0.0 | 0.0 | 0.0 | 7:46.6 |
| 362 | 1 | 24.1 | 45.2 | 7.3 | 227 | 226 | 0 | 0 | 0 | 0.2 | 45.0 | 0.0 | 0.0 | 0.0 | 7:45.2 |
| 113 | 1 | 101.4 | 44.7 | 20.9 | 197 | 195 | 0 | 1 | 0 | 0.2 | 40.0 | 0.0 | 4.4 | 0.0 | 6:6.7 7:37.9 |
| 3717 | 2 | 25.9 | 44.0 | 14.5 | 186 | 185 | 0 | 0 | 0 | 5.2 | 38.8 | 0.0 | 0.0 | 0.0 | 7:44.0 |
| 671 | 1 | 23.4 | 42.3 | 6.8 | 218 | 217 | 0 | 0 | 0 | 11.3 | 31.0 | 0.0 | 0.0 | 0.0 | 7:42.3 |

300-1001: what the structure records of each apex a relay on these ten paths replaced (PA, years in that PA along its relay chain against the PA's lifespan; the reason is not recorded, the class is by timing):

| PA replaced | class by timing | relays | years in PA, median | min | max |
|---|---|---|---|---|---|
| 6 | failure or abortion | 17 | 21 | 1 | 37 |
| 7 | age | 1855 | 153 | 59 | 282 |
| 7 | failure or abortion | 44 | 34 | 1 | 58 |
| 9 | failure or abortion | 2 | 3 | 3 | 3 |

Relays on these ten paths: 1918; cycles from bud to apex end, median 1, share ending in 1 cycle 0.97, still living 0; phytomers per relay axis, median 6; path per relay stretch, median 0.165 m.

Relay blend on these paths: median 1.000, min 0.005, share at 1: 0.97 (n 1918).

### 300-1001: where the turning is (item 2)

| run | path m | total turn deg | deg/m | inside axes, past 0.5 m of a join | inside axes, first 0.5 m after a join | at relays | at continuations | at lateral steps | at heads | inside share (both) | sum d-incl deg | sum d-plan deg |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 | 53.9 | 6148 | 114.1 | 205 | 3244 | 2665 | 0 | 34 | 0 | 0.56 | 3730 | 4178 |
| 120 | 53.5 | 4638 | 86.6 | 238 | 1882 | 1632 | 0 | 886 | 0 | 0.46 | 2676 | 3195 |
| 259 | 50.6 | 7246 | 143.2 | 69 | 4138 | 3038 | 0 | 0 | 0 | 0.58 | 4601 | 4681 |
| 5016 | 48.2 | 4457 | 92.5 | 201 | 1857 | 1547 | 0 | 852 | 0 | 0.46 | 2558 | 3074 |
| 1063 | 47.3 | 7067 | 149.5 | 82 | 3614 | 3370 | 0 | 0 | 0 | 0.52 | 4456 | 4493 |
| 333 | 46.6 | 7198 | 154.5 | 65 | 4147 | 2986 | 0 | 0 | 0 | 0.59 | 4601 | 4662 |
| 362 | 45.2 | 7100 | 157.1 | 88 | 3745 | 3267 | 0 | 0 | 0 | 0.54 | 4278 | 4772 |
| 113 | 44.7 | 6140 | 137.5 | 95 | 3251 | 2759 | 0 | 34 | 0 | 0.54 | 4044 | 3865 |
| 3717 | 44.0 | 5958 | 135.3 | 141 | 3221 | 2595 | 0 | 0 | 0 | 0.56 | 3627 | 4035 |
| 671 | 42.3 | 7005 | 165.6 | 114 | 3778 | 3113 | 0 | 0 | 0 | 0.56 | 4481 | 4566 |
| all 63 runs >=10 cm | 1937.7 | 282799 | 145.9 | 5439 | 146812 | 121899 | 0 | 8650 | 0 | 0.54 | 178233 | 183687 |
| the same, deg per m of path | | | 145.9 | 2.81 | 75.76 | 62.91 | 0.00 | 4.46 | 0.00 | | | |

300-1001: the turn at a join, degrees (all runs >=10 cm; joins counted once per path they lie on):

| join | n | median | p90 | max |
|---|---|---|---|---|
| relay | 8686 | 14.1 | 17.8 | 36.4 |
| continuation | 0 | | | |
| lateral | 171 | 57.2 | 57.6 | 58.7 |
| head | 0 | | | |

### 300-1001: how long a heading is kept (item 3)

| run | path m | persistence 3D m | horizontal heading m | inclination m | inclination sd deg | net horizontal reach m | horizontal path m | reach / horizontal path | reach / path |
|---|---|---|---|---|---|---|---|---|---|
| 168 | 53.9 | 2.10 | 2.10 | 1.00 | 31.4 | 15.9 | 41.3 | 0.39 | 0.30 |
| 120 | 53.5 | 2.50 | 1.90 | 1.90 | 31.6 | 4.1 | 40.4 | 0.10 | 0.08 |
| 259 | 50.6 | 1.40 | 0.80 | 0.50 | 26.0 | 1.1 | 34.9 | 0.03 | 0.02 |
| 5016 | 48.2 | 2.30 | 2.20 | 1.30 | 29.9 | 3.3 | 38.4 | 0.09 | 0.07 |
| 1063 | 47.3 | 1.00 | 0.80 | 0.60 | 30.4 | 12.5 | 36.0 | 0.35 | 0.26 |
| 333 | 46.6 | 1.60 | 0.80 | 0.40 | 24.4 | 3.8 | 31.3 | 0.12 | 0.08 |
| 362 | 45.2 | 1.20 | 1.00 | 0.60 | 28.3 | 7.3 | 33.4 | 0.22 | 0.16 |
| 113 | 44.7 | 1.70 | 1.30 | 0.70 | 25.2 | 20.9 | 35.4 | 0.59 | 0.47 |
| 3717 | 44.0 | 1.50 | 1.80 | 0.70 | 29.0 | 14.5 | 36.6 | 0.39 | 0.33 |
| 671 | 42.3 | 1.20 | 1.10 | 0.60 | 26.6 | 6.8 | 33.2 | 0.20 | 0.16 |
| median of 63 runs >=10 cm (an unreached length counted at its bound) | 30.1 | 1.60 | 1.30 | 0.70 | | 6.6 | 23.8 | 0.35 | 0.26 |

### 300-1001: when it was laid (item 4): path m added in each decade / tip's horizontal distance from the base at its end, m

| run | y10 | y20 | y30 | y40 | y50 | y60 | y70 | y80 | y90 | y100 | y110 | y120 | y130 | y140 | y150 | y160 | y170 | y180 | y190 | y200 | y210 | y220 | y230 | y240 | y250 | y260 | y270 | y280 | y290 | y300 | order breaks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 |  | 1.4/0.5 | 2.1/1.6 | 2.4/2.5 | 2.5/3.1 | 2.0/4.4 | 1.8/5.8 | 2.0/7.2 | 2.2/8.6 | 2.2/9.9 | 2.3/11.1 | 2.4/12.1 | 1.9/11.4 | 1.4/11.9 | 1.9/12.8 | 2.1/14.6 | 1.9/16.3 | 2.0/18.2 | 1.7/19.5 | 1.7/20.4 | 1.6/20.6 | 1.1/19.9 | 1.5/19.0 | 1.6/19.9 | 2.0/19.2 | 1.8/18.2 | 1.8/17.0 | 1.6/16.0 | 1.3/16.2 | 1.7/15.9 | 0 |
| 120 |  | 1.4/0.5 | 1.9/0.9 | 1.4/0.9 | 1.6/1.2 | 1.6/1.8 | 1.9/2.5 | 2.1/3.4 | 2.2/5.1 | 2.3/6.9 | 2.3/8.5 | 2.3/9.5 | 2.3/10.2 | 1.8/8.9 | 1.8/8.3 | 1.8/8.7 | 1.8/9.8 | 1.9/10.9 | 1.9/12.1 | 2.0/11.9 | 1.2/10.9 | 1.0/10.5 | 1.6/9.3 | 2.0/8.7 | 1.8/8.4 | 1.9/6.8 | 2.1/5.9 | 2.0/5.8 | 1.8/4.8 | 1.7/4.1 | 0 |
| 259 |  | 0.5/0.3 | 1.8/1.5 | 1.9/2.4 | 1.8/3.4 | 2.0/4.2 | 2.1/5.3 | 2.1/5.9 | 1.7/4.9 | 1.4/4.4 | 1.4/4.2 | 1.9/3.9 | 1.9/4.2 | 1.7/4.1 | 1.8/2.8 | 1.7/2.6 | 1.6/2.3 | 1.7/1.3 | 1.7/2.1 | 1.6/2.5 | 1.6/3.1 | 1.7/2.9 | 1.6/3.1 | 1.8/2.9 | 1.9/2.4 | 1.8/1.8 | 1.8/1.4 | 2.0/0.7 | 2.0/0.5 | 2.1/1.1 | 0 |
| 5016 |  |  |  |  | 1.0/0.8 | 1.6/1.8 | 1.9/2.7 | 2.1/3.8 | 2.2/5.5 | 2.3/7.2 | 2.3/8.9 | 2.3/10.0 | 2.3/10.8 | 1.8/9.6 | 1.8/8.9 | 1.8/9.3 | 1.8/10.4 | 1.9/11.4 | 1.9/12.6 | 2.0/12.3 | 1.2/11.3 | 1.0/10.9 | 1.6/9.6 | 2.0/8.9 | 1.8/8.5 | 1.9/6.9 | 2.1/5.8 | 2.0/5.4 | 1.8/4.2 | 1.7/3.3 | 0 |
| 1063 |  | 0.5/0.4 | 1.6/1.7 | 2.1/3.2 | 2.1/4.9 | 2.1/6.4 | 2.1/7.9 | 2.1/8.3 | 1.9/8.1 | 0.8/8.6 | 1.1/8.8 | 1.2/9.4 | 1.2/9.3 | 1.7/9.5 | 1.6/10.6 | 1.6/11.5 | 1.7/12.8 | 1.6/12.9 | 1.7/11.8 | 1.7/11.2 | 1.7/10.2 | 1.7/10.0 | 1.8/10.9 | 1.6/9.9 | 1.4/10.0 | 1.5/9.9 | 1.7/9.8 | 1.8/11.4 | 1.9/12.1 | 1.7/12.5 | 0 |
| 333 |  | 0.3/0.2 | 1.6/0.8 | 1.8/1.3 | 2.0/2.2 | 1.5/3.0 | 1.2/3.7 | 1.0/4.3 | 1.2/4.7 | 1.5/3.8 | 1.5/3.6 | 1.5/4.6 | 1.5/4.6 | 1.7/3.8 | 1.6/2.7 | 1.7/2.0 | 1.7/2.9 | 1.5/3.0 | 1.9/2.0 | 1.6/1.1 | 1.7/1.4 | 1.7/2.6 | 1.8/2.9 | 1.7/2.7 | 1.8/2.1 | 1.8/1.6 | 1.7/2.2 | 2.0/3.4 | 2.1/2.6 | 1.9/3.8 | 0 |
| 362 |  |  | 1.8/1.1 | 1.9/2.0 | 1.8/3.0 | 2.1/4.4 | 2.1/5.8 | 2.1/6.8 | 2.0/6.8 | 1.5/6.1 | 1.1/6.9 | 1.2/7.0 | 1.3/7.4 | 1.4/8.3 | 1.4/8.7 | 1.2/8.6 | 1.6/7.7 | 1.5/6.7 | 1.5/5.9 | 1.5/6.5 | 1.6/7.5 | 1.6/7.8 | 1.7/7.5 | 1.7/8.4 | 1.6/9.3 | 1.7/8.6 | 1.6/7.7 | 1.4/8.7 | 1.6/8.5 | 1.7/7.3 | 0 |
| 113 |  | 0.9/0.4 | 1.7/1.4 | 1.4/2.1 | 2.1/3.3 | 1.6/4.3 | 1.5/5.2 | 1.8/6.5 | 1.7/7.8 | 1.6/9.3 | 1.8/10.8 | 1.8/12.3 | 1.7/13.1 | 1.6/14.5 | 1.7/15.7 | 1.7/16.8 | 1.6/17.7 | 1.4/18.3 | 1.3/18.8 | 1.4/19.1 | 1.4/19.4 | 1.4/20.1 | 1.5/20.8 | 1.4/20.3 | 1.5/19.9 | 1.4/19.9 | 1.5/19.1 | 1.4/19.1 | 1.4/20.1 | 1.4/20.9 | 0 |
| 3717 |  |  |  |  |  | 0.5/0.5 | 1.8/1.9 | 2.0/3.4 | 2.2/5.0 | 2.2/6.8 | 2.3/8.4 | 2.4/9.7 | 1.9/8.8 | 1.4/9.0 | 1.9/10.1 | 2.1/12.0 | 1.9/13.6 | 2.0/15.5 | 1.7/16.8 | 1.7/17.7 | 1.6/18.0 | 1.1/17.4 | 1.5/16.4 | 1.6/17.3 | 2.0/16.7 | 1.8/15.9 | 1.8/14.8 | 1.6/14.1 | 1.3/14.5 | 1.7/14.5 | 0 |
| 671 |  |  | 1.1/0.7 | 1.9/1.9 | 1.9/3.2 | 1.8/4.7 | 2.0/6.3 | 2.0/8.1 | 1.9/9.7 | 1.7/10.4 | 1.4/11.3 | 1.5/10.3 | 1.4/10.2 | 1.3/11.1 | 1.5/11.4 | 1.6/10.1 | 1.5/10.0 | 1.3/11.0 | 1.5/12.1 | 1.4/11.8 | 1.5/10.8 | 1.5/10.2 | 1.6/9.5 | 1.4/9.0 | 1.3/8.4 | 1.2/8.0 | 1.1/7.4 | 1.2/7.7 | 1.4/6.9 | 1.3/6.8 | 0 |

300-1001, the same in 50-year blocks: path m added in the block / reach m at its end

| run | y1-50 | y51-100 | y101-150 | y151-200 | y201-250 | y251-300 |
|---|---|---|---|---|---|---|
| 168 | 8.4/3.1 | 10.2/9.9 | 10.0/12.8 | 9.4/20.4 | 7.7/19.2 | 8.2/15.9 |
| 120 | 6.3/1.2 | 10.1/6.9 | 10.5/8.3 | 9.4/11.9 | 7.6/8.4 | 9.6/4.1 |
| 259 | 6.0/3.4 | 9.2/4.4 | 8.6/2.8 | 8.4/2.5 | 8.7/2.4 | 9.7/1.1 |
| 5016 | 1.0/0.8 | 10.1/7.2 | 10.5/8.9 | 9.4/12.3 | 7.6/8.5 | 9.6/3.3 |
| 1063 | 6.3/4.9 | 9.1/8.6 | 6.7/10.6 | 8.3/11.2 | 8.3/10.0 | 8.6/12.5 |
| 333 | 5.7/2.2 | 6.3/3.8 | 7.9/2.7 | 8.4/1.1 | 8.8/2.1 | 9.4/3.8 |
| 362 | 5.5/3.0 | 9.7/6.1 | 6.4/8.7 | 7.3/6.5 | 8.2/9.3 | 8.0/7.3 |
| 113 | 6.1/3.3 | 8.2/9.3 | 8.6/15.7 | 7.5/19.1 | 7.2/19.9 | 7.1/20.9 |
| 3717 | 0.0/0.0 | 8.7/6.8 | 10.0/10.1 | 9.4/17.7 | 7.7/16.7 | 8.2/14.5 |
| 671 | 4.9/3.2 | 9.4/10.4 | 7.1/11.4 | 7.4/11.8 | 7.3/8.4 | 6.2/6.8 |
| sum over 63 runs >=10 cm / median reach |  | 5/0.4 | 18/0.9 | 23/1.6 | 29/1.8 | 35/2.2 | 43/2.6 | 50/3.4 | 56/4.2 | 59/4.6 | 62/4.4 | 67/4.3 | 69/4.6 | 69/5.0 | 72/5.6 | 75/5.9 | 78/6.1 | 78/6.2 | 81/6.1 | 81/6.2 | 79/6.7 | 79/6.7 | 81/7.3 | 85/7.5 | 87/7.1 | 92/6.7 | 97/6.3 | 96/6.1 | 96/6.0 | 94/6.6 | |

### 300-1001: node-to-node turning inside an axis, by PA (item 5; all runs >=10 cm, each node once)

| PA | nodes | mean seg m | mean deg/node | p90 deg/node | deg/m (sum/sum) | p90 deg/m per node | mean inclination deg |
|---|---|---|---|---|---|---|---|
| 6 | 2098 | 0.0297 | 0.36 | 0.58 | 12.0 | 18.9 | 48.9 |
| 7 | 41307 | 0.0239 | 3.29 | 7.55 | 138.0 | 319.9 | 32.1 |
| 9 | 3127 | 0.0223 | 0.34 | 0.69 | 15.4 | 27.3 | 1.7 |
| 13 | 39 | 0.0203 | 0.50 | 0.77 | 24.6 | 35.0 | -39.3 |
| 14 | 3 | 0.0078 | 0.05 | 0.07 | 6.8 | 8.4 | -28.3 |

### 300-1001: what each row alone gives, where the code makes it computable (item 5)

| PA | wander rad/m | bend_length m | tropism | elevation deg | wander alone, deg/m | tropism alone at the measured inclination, deg/m | measured deg/m |
|---|---|---|---|---|---|---|---|
| 6 | 0.5 | 3.0 | 0.5 | 60.2 | 16.5 (RMS curvature, wander/sqrt 3) | 7.3 | 12.0 |
| 7 | 0.35 | 1.5 | 0.48 | 51.6 | 11.6 (RMS curvature, wander/sqrt 3) | 11.7 | 138.0 |
| 9 | 0.4 | 0.0 | 0.33 | 11.5 | 11.5 (mean, wander/2) | 9.3 | 15.4 |
| 13 | 0.4 | 0.0 | 0.4 | 11.5 | 11.5 (mean, wander/2) | 20.2 | 24.6 |
| 14 | 0.0 | 0.0 | 0.0 | 0.0 | 0 | 0.0 | 6.8 |

### 200-1007: the ten longest limbs, the path taken apart (item 1)

| run | order | basal cm | path m | reach m | stretches | relays | continuations | lateral steps | heads | m own axis | m relay | m continuation | m lateral | m head | PAs along (PA:m) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 116.6 | 49.5 | 24.0 | 62 | 52 | 0 | 9 | 0 | 2.4 | 32.3 | 0.0 | 14.9 | 0.0 | 6:13.2 7:27.5 9:8.8 |
| 110 | 1 | 78.1 | 47.6 | 31.7 | 61 | 50 | 1 | 9 | 0 | 0.2 | 32.7 | 0.8 | 13.9 | 0.0 | 6:7.4 7:25.1 9:14.3 12:0.8 |
| 7405 | 2 | 78.6 | 44.0 | 22.8 | 59 | 50 | 0 | 8 | 0 | 2.1 | 29.2 | 0.0 | 12.8 | 0.0 | 6:7.7 7:27.5 9:8.8 |
| 2739 | 2 | 61.9 | 43.3 | 23.6 | 45 | 36 | 1 | 7 | 0 | 0.2 | 31.2 | 0.8 | 11.1 | 0.0 | 6:9.5 7:21.3 9:11.7 12:0.8 14:0.0 |
| 7763 | 1 | 81.4 | 42.7 | 18.7 | 43 | 38 | 0 | 4 | 0 | 3.7 | 34.6 | 0.0 | 4.5 | 0.0 | 6:22.4 7:20.4 |
| 10399 | 3 | 70.6 | 42.0 | 21.3 | 58 | 50 | 0 | 7 | 0 | 0.7 | 29.2 | 0.0 | 12.1 | 0.0 | 6:5.7 7:27.5 9:8.8 |
| 1235 | 1 | 42.4 | 41.7 | 11.8 | 94 | 86 | 0 | 7 | 0 | 0.2 | 34.2 | 0.0 | 7.2 | 0.0 | 6:2.5 7:33.3 9:5.1 13:0.6 14:0.1 |
| 12083 | 2 | 21.3 | 40.2 | 28.4 | 55 | 45 | 1 | 8 | 0 | 1.3 | 25.6 | 0.8 | 12.6 | 0.0 | 7:25.1 9:14.3 12:0.8 |
| 8230 | 2 | 22.1 | 39.2 | 13.1 | 91 | 84 | 0 | 6 | 0 | 1.4 | 31.9 | 0.0 | 5.8 | 0.0 | 7:33.3 9:5.1 13:0.6 14:0.1 |
| 11026 | 2 | 59.6 | 39.1 | 17.6 | 42 | 38 | 0 | 3 | 0 | 0.7 | 34.6 | 0.0 | 3.8 | 0.0 | 6:18.7 7:20.4 |

200-1007: what the structure records of each apex a relay on these ten paths replaced (PA, years in that PA along its relay chain against the PA's lifespan; the reason is not recorded, the class is by timing):

| PA replaced | class by timing | relays | years in PA, median | min | max |
|---|---|---|---|---|---|
| 6 | failure or abortion | 39 | 13 | 1 | 46 |
| 7 | age | 426 | 81 | 60 | 137 |
| 7 | failure or abortion | 58 | 27 | 3 | 58 |
| 9 | failure or abortion | 6 | 6 | 3 | 9 |

Relays on these ten paths: 529; cycles from bud to apex end, median 1, share ending in 1 cycle 0.83, still living 0; phytomers per relay axis, median 6; path per relay stretch, median 0.256 m.

Relay blend on these paths: median 1.000, min 0.010, share at 1: 0.87 (n 529).

### 200-1007: where the turning is (item 2)

| run | path m | total turn deg | deg/m | inside axes, past 0.5 m of a join | inside axes, first 0.5 m after a join | at relays | at continuations | at lateral steps | at heads | inside share (both) | sum d-incl deg | sum d-plan deg |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 | 49.5 | 2238 | 45.2 | 341 | 927 | 561 | 0 | 409 | 0 | 0.57 | 1312 | 1551 |
| 110 | 47.6 | 2253 | 47.4 | 287 | 868 | 606 | 1 | 490 | 0 | 0.51 | 1414 | 1552 |
| 7405 | 44.0 | 2129 | 48.4 | 303 | 911 | 534 | 0 | 381 | 0 | 0.57 | 1256 | 1472 |
| 2739 | 43.3 | 1622 | 37.5 | 281 | 543 | 425 | 1 | 372 | 0 | 0.51 | 1024 | 1085 |
| 7763 | 42.7 | 1414 | 33.1 | 279 | 596 | 424 | 0 | 114 | 0 | 0.62 | 878 | 943 |
| 10399 | 42.0 | 2072 | 49.3 | 279 | 909 | 534 | 0 | 350 | 0 | 0.57 | 1212 | 1438 |
| 1235 | 41.7 | 3100 | 74.4 | 164 | 1536 | 1039 | 0 | 361 | 0 | 0.55 | 1965 | 2006 |
| 12083 | 40.2 | 2073 | 51.6 | 233 | 846 | 537 | 1 | 456 | 0 | 0.52 | 1309 | 1430 |
| 8230 | 39.2 | 3007 | 76.8 | 143 | 1526 | 1011 | 0 | 326 | 0 | 0.56 | 1914 | 1945 |
| 11026 | 39.1 | 1338 | 34.2 | 239 | 589 | 424 | 0 | 86 | 0 | 0.62 | 816 | 907 |
| all 162 runs >=10 cm | 3945.6 | 328195 | 83.2 | 18761 | 174214 | 114490 | 7 | 20723 | 0 | 0.59 | 204750 | 214857 |
| the same, deg per m of path | | | 83.2 | 4.76 | 44.15 | 29.02 | 0.00 | 5.25 | 0.00 | | | |

200-1007: the turn at a join, degrees (all runs >=10 cm; joins counted once per path they lie on):

| join | n | median | p90 | max |
|---|---|---|---|---|
| relay | 9750 | 11.9 | 14.7 | 32.7 |
| continuation | 12 | 0.6 | 1.1 | 1.2 |
| lateral | 401 | 57.1 | 57.9 | 101.7 |
| head | 0 | | | |

### 200-1007: how long a heading is kept (item 3)

| run | path m | persistence 3D m | horizontal heading m | inclination m | inclination sd deg | net horizontal reach m | horizontal path m | reach / horizontal path | reach / path |
|---|---|---|---|---|---|---|---|---|---|
| 408 | 49.5 | 13.20 | 5.70 | 2.40 | 31.3 | 24.0 | 36.5 | 0.66 | 0.49 |
| 110 | 47.6 | 18.10 | >23.8 | 5.90 | 32.0 | 31.7 | 37.4 | 0.85 | 0.67 |
| 7405 | 44.0 | 5.50 | 5.70 | 2.50 | 32.2 | 22.8 | 32.8 | 0.69 | 0.52 |
| 2739 | 43.3 | 6.60 | 7.40 | 4.10 | 35.1 | 23.6 | 33.8 | 0.70 | 0.55 |
| 7763 | 42.7 | 9.50 | 3.20 | 2.80 | 23.7 | 18.7 | 32.4 | 0.58 | 0.44 |
| 10399 | 42.0 | 5.30 | 5.50 | 2.50 | 32.5 | 21.3 | 31.4 | 0.68 | 0.51 |
| 1235 | 41.7 | 4.70 | 2.80 | 1.20 | 27.9 | 11.8 | 31.8 | 0.37 | 0.28 |
| 12083 | 40.2 | 16.30 | >20.1 | 5.80 | 31.7 | 28.4 | 32.7 | 0.87 | 0.71 |
| 8230 | 39.2 | 4.60 | 3.10 | 1.20 | 28.4 | 13.1 | 30.0 | 0.44 | 0.33 |
| 11026 | 39.1 | 7.40 | 4.20 | 2.30 | 23.1 | 17.6 | 30.7 | 0.57 | 0.45 |
| median of 162 runs >=10 cm (an unreached length counted at its bound) | 23.1 | 4.65 | 2.95 | 0.80 | | 9.2 | 17.8 | 0.56 | 0.43 |

### 200-1007: when it was laid (item 4): path m added in each decade / tip's horizontal distance from the base at its end, m

| run | y10 | y20 | y30 | y40 | y50 | y60 | y70 | y80 | y90 | y100 | y110 | y120 | y130 | y140 | y150 | y160 | y170 | y180 | y190 | y200 | order breaks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 408 |  | 1.5/0.7 | 2.2/2.2 | 2.2/3.7 | 2.3/4.4 | 2.7/5.3 | 3.1/6.2 | 2.9/7.6 | 2.8/9.0 | 2.5/10.2 | 3.2/12.0 | 2.9/14.4 | 2.9/16.4 | 2.8/18.3 | 2.6/20.4 | 2.4/21.2 | 2.2/21.4 | 2.4/21.1 | 2.9/21.8 | 2.8/24.0 | 0 |
| 110 |  | 1.6/0.9 | 2.0/2.2 | 2.4/3.5 | 2.2/4.9 | 2.4/6.4 | 2.3/8.1 | 2.6/10.1 | 2.7/12.2 | 2.7/14.3 | 2.2/16.2 | 2.6/17.8 | 2.8/19.6 | 2.4/21.1 | 2.1/21.4 | 2.0/22.9 | 3.0/25.4 | 3.0/27.4 | 3.7/29.9 | 2.7/31.7 | 0 |
| 7405 |  |  |  | 0.4/0.3 | 2.3/1.8 | 2.7/2.7 | 3.1/3.6 | 2.9/5.5 | 2.8/7.6 | 2.5/9.3 | 3.2/11.5 | 2.9/13.8 | 2.9/15.7 | 2.8/17.5 | 2.6/19.6 | 2.4/20.7 | 2.2/21.0 | 2.4/20.4 | 2.9/20.6 | 2.8/22.8 | 0 |
| 2739 |  |  |  | 1.7/1.0 | 2.4/2.8 | 2.7/5.2 | 2.7/7.6 | 2.5/8.7 | 2.7/10.6 | 2.6/12.8 | 2.8/15.0 | 2.5/16.9 | 2.5/18.6 | 2.5/19.9 | 2.5/21.2 | 2.0/21.9 | 2.1/23.7 | 3.3/25.8 | 3.6/25.2 | 2.2/23.6 | 0 |
| 7763 |  |  | 0.8/0.5 | 2.2/1.5 | 2.3/1.6 | 2.5/1.9 | 2.5/3.1 | 2.5/5.0 | 2.6/6.8 | 2.7/7.7 | 2.8/8.2 | 2.7/10.2 | 2.5/12.2 | 2.3/14.2 | 2.2/16.1 | 2.4/18.2 | 2.6/20.4 | 2.7/21.4 | 2.4/20.2 | 2.0/18.7 | 0 |
| 10399 |  |  |  |  | 0.7/0.4 | 2.7/1.4 | 3.1/2.3 | 2.9/4.1 | 2.8/6.1 | 2.5/7.9 | 3.2/10.0 | 2.9/12.4 | 2.9/14.3 | 2.8/16.0 | 2.6/18.2 | 2.4/19.3 | 2.2/19.5 | 2.4/18.9 | 2.9/19.2 | 2.8/21.3 | 0 |
| 1235 |  | 0.4/0.3 | 2.3/1.8 | 2.0/2.5 | 2.3/3.5 | 2.6/3.8 | 2.7/3.9 | 2.8/5.1 | 2.8/6.8 | 2.9/7.3 | 2.7/6.5 | 2.4/7.4 | 2.3/8.2 | 2.3/9.4 | 2.2/10.4 | 1.8/8.9 | 1.8/8.6 | 1.9/9.0 | 2.2/10.9 | 1.2/11.8 | 0 |
| 12083 |  |  |  |  | 0.8/0.6 | 2.4/2.5 | 2.3/4.4 | 2.6/6.4 | 2.7/8.4 | 2.7/10.6 | 2.2/12.6 | 2.6/14.3 | 2.8/15.9 | 2.4/17.5 | 2.1/17.9 | 2.0/19.4 | 3.0/21.9 | 3.0/23.8 | 3.7/26.5 | 2.7/28.4 | 0 |
| 8230 |  |  | 0.2/0.1 | 2.0/1.5 | 2.3/2.9 | 2.6/3.7 | 2.7/4.5 | 2.8/6.3 | 2.8/8.3 | 2.9/8.8 | 2.7/8.2 | 2.4/9.1 | 2.3/9.9 | 2.3/11.1 | 2.2/12.0 | 1.8/10.6 | 1.8/10.2 | 1.9/10.5 | 2.2/12.3 | 1.2/13.1 | 0 |
| 11026 |  |  |  |  | 1.6/0.4 | 2.5/0.8 | 2.5/1.4 | 2.5/3.2 | 2.6/5.1 | 2.7/6.1 | 2.8/6.9 | 2.7/9.0 | 2.5/11.1 | 2.3/13.2 | 2.2/15.1 | 2.4/17.2 | 2.6/19.4 | 2.7/20.3 | 2.4/19.0 | 2.0/17.6 | 0 |

200-1007, the same in 50-year blocks: path m added in the block / reach m at its end

| run | y1-50 | y51-100 | y101-150 | y151-200 |
|---|---|---|---|---|
| 408 | 8.3/4.4 | 14.1/10.2 | 14.3/20.4 | 12.8/24.0 |
| 110 | 8.2/4.9 | 12.8/14.3 | 12.1/21.4 | 14.5/31.7 |
| 7405 | 2.8/1.8 | 14.1/9.3 | 14.3/19.6 | 12.8/22.8 |
| 2739 | 4.0/2.8 | 13.2/12.8 | 12.8/21.2 | 13.2/23.6 |
| 7763 | 5.3/1.6 | 12.9/7.7 | 12.4/16.1 | 12.2/18.7 |
| 10399 | 0.7/0.4 | 14.1/7.9 | 14.3/18.2 | 12.8/21.3 |
| 1235 | 7.0/3.5 | 13.8/7.3 | 11.9/10.4 | 9.0/11.8 |
| 12083 | 0.8/0.6 | 12.8/10.6 | 12.1/17.9 | 14.5/28.4 |
| 8230 | 4.5/2.9 | 13.8/8.8 | 11.9/12.0 | 9.0/13.1 |
| 11026 | 1.6/0.4 | 12.9/6.1 | 12.4/15.1 | 12.2/17.6 |
| sum over 162 runs >=10 cm / median reach |  | 11/0.5 | 36/0.9 | 64/1.6 | 95/1.8 | 127/2.4 | 162/3.1 | 188/3.7 | 209/4.6 | 230/5.3 | 252/5.8 | 271/6.3 | 273/6.7 | 276/7.1 | 278/7.7 | 278/8.4 | 289/8.9 | 297/8.9 | 310/9.5 | 301/9.2 | |

### 200-1007: node-to-node turning inside an axis, by PA (item 5; all runs >=10 cm, each node once)

| PA | nodes | mean seg m | mean deg/node | p90 deg/node | deg/m (sum/sum) | p90 deg/m per node | mean inclination deg |
|---|---|---|---|---|---|---|---|
| 6 | 6868 | 0.0348 | 0.44 | 0.79 | 12.7 | 22.8 | 47.5 |
| 7 | 76222 | 0.0299 | 2.17 | 5.17 | 72.6 | 210.1 | 34.0 |
| 9 | 9177 | 0.0289 | 0.52 | 1.03 | 17.8 | 35.6 | -2.6 |
| 12 | 117 | 0.0309 | 0.61 | 1.04 | 19.7 | 34.0 | -7.5 |
| 13 | 105 | 0.0183 | 0.29 | 0.51 | 15.9 | 29.6 | 32.0 |
| 14 | 28 | 0.0099 | 0.06 | 0.09 | 5.9 | 12.2 | 29.4 |

### 200-1007: what each row alone gives, where the code makes it computable (item 5)

| PA | wander rad/m | bend_length m | tropism | elevation deg | wander alone, deg/m | tropism alone at the measured inclination, deg/m | measured deg/m |
|---|---|---|---|---|---|---|---|
| 6 | 0.5 | 3.0 | 0.5 | 60.2 | 16.5 (RMS curvature, wander/sqrt 3) | 7.7 | 12.7 |
| 7 | 0.35 | 1.5 | 0.48 | 51.6 | 11.6 (RMS curvature, wander/sqrt 3) | 10.2 | 72.6 |
| 9 | 0.4 | 0.0 | 0.33 | 11.5 | 11.5 (mean, wander/2) | 10.1 | 17.8 |
| 12 | 0.4 | 0.0 | 0.8 | 11.5 | 11.5 (mean, wander/2) | 17.8 | 19.7 |
| 13 | 0.4 | 0.0 | 0.4 | 11.5 | 11.5 (mean, wander/2) | 11.8 | 15.9 |
| 14 | 0.0 | 0.0 | 0.0 | 0.0 | 0 | 0.0 | 5.9 |

### 120-1007: the ten longest limbs, the path taken apart (item 1)

| run | order | basal cm | path m | reach m | stretches | relays | continuations | lateral steps | heads | m own axis | m relay | m continuation | m lateral | m head | PAs along (PA:m) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 456 | 1 | 86.4 | 36.1 | 5.3 | 13 | 3 | 1 | 8 | 0 | 2.4 | 4.2 | 0.6 | 28.9 | 0.0 | 6:3.3 7:6.6 9:25.7 12:0.6 |
| 3900 | 2 | 12.8 | 32.8 | 4.4 | 11 | 2 | 1 | 7 | 0 | 3.2 | 3.4 | 0.6 | 25.7 | 0.0 | 7:6.6 9:25.7 12:0.6 |
| 165 | 1 | 55.7 | 31.8 | 16.6 | 17 | 7 | 0 | 9 | 0 | 0.5 | 11.1 | 0.0 | 20.3 | 0.0 | 6:0.5 7:9.7 9:21.7 |
| 773 | 2 | 25.1 | 31.4 | 16.5 | 16 | 7 | 0 | 8 | 0 | 0.3 | 11.1 | 0.0 | 19.9 | 0.0 | 7:9.7 9:21.7 |
| 1481 | 1 | 34.8 | 27.7 | 12.4 | 15 | 9 | 0 | 5 | 0 | 0.2 | 16.3 | 0.0 | 11.2 | 0.0 | 6:2.5 7:14.8 9:10.4 |
| 322 | 1 | 37.0 | 27.2 | 9.1 | 17 | 9 | 0 | 7 | 0 | 1.5 | 10.6 | 0.0 | 15.1 | 0.0 | 6:3.5 7:10.4 9:13.3 |
| 158 | 1 | 57.6 | 27.0 | 18.8 | 16 | 10 | 0 | 5 | 0 | 0.2 | 19.0 | 0.0 | 7.7 | 0.0 | 6:7.4 7:12.9 9:6.8 |
| 13325 | 2 | 56.9 | 26.8 | 13.4 | 15 | 4 | 0 | 10 | 0 | 2.1 | 6.8 | 0.0 | 18.0 | 0.0 | 6:8.0 7:4.9 9:13.9 |
| 21525 | 3 | 5.0 | 26.3 | 1.8 | 8 | 0 | 1 | 6 | 0 | 0.9 | 0.0 | 0.6 | 24.8 | 0.0 | 9:25.7 12:0.6 |
| 3994 | 2 | 45.1 | 25.9 | 9.5 | 10 | 2 | 1 | 6 | 0 | 0.2 | 7.8 | 0.7 | 17.2 | 0.0 | 6:0.2 7:9.9 9:15.1 12:0.7 |

120-1007: what the structure records of each apex a relay on these ten paths replaced (PA, years in that PA along its relay chain against the PA's lifespan; the reason is not recorded, the class is by timing):

| PA replaced | class by timing | relays | years in PA, median | min | max |
|---|---|---|---|---|---|
| 6 | failure or abortion | 13 | 10 | 1 | 30 |
| 7 | failure or abortion | 34 | 23 | 2 | 48 |
| 9 | failure or abortion | 6 | 5 | 4 | 9 |

Relays on these ten paths: 53; cycles from bud to apex end, median 8, share ending in 1 cycle 0.11, still living 1; phytomers per relay axis, median 48; path per relay stretch, median 1.269 m.

Relay blend on these paths: median 0.233, min 0.010, share at 1: 0.11 (n 53).

### 120-1007: where the turning is (item 2)

| run | path m | total turn deg | deg/m | inside axes, past 0.5 m of a join | inside axes, first 0.5 m after a join | at relays | at continuations | at lateral steps | at heads | inside share (both) | sum d-incl deg | sum d-plan deg |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 456 | 36.1 | 870 | 24.1 | 368 | 85 | 33 | 0 | 385 | 0 | 0.52 | 534 | 573 |
| 3900 | 32.8 | 790 | 24.1 | 353 | 76 | 10 | 0 | 351 | 0 | 0.54 | 492 | 518 |
| 165 | 31.8 | 915 | 28.8 | 306 | 85 | 28 | 0 | 496 | 0 | 0.43 | 621 | 616 |
| 773 | 31.4 | 878 | 28.0 | 306 | 82 | 28 | 0 | 461 | 0 | 0.44 | 606 | 567 |
| 1481 | 27.7 | 648 | 23.4 | 237 | 64 | 84 | 0 | 263 | 0 | 0.47 | 373 | 434 |
| 322 | 27.2 | 794 | 29.2 | 268 | 86 | 63 | 0 | 377 | 0 | 0.45 | 588 | 418 |
| 158 | 27.0 | 595 | 22.0 | 166 | 60 | 108 | 0 | 262 | 0 | 0.38 | 336 | 412 |
| 13325 | 26.8 | 850 | 31.7 | 241 | 74 | 34 | 0 | 500 | 0 | 0.37 | 457 | 664 |
| 21525 | 26.3 | 656 | 25.0 | 303 | 61 | 0 | 0 | 292 | 0 | 0.55 | 385 | 451 |
| 3994 | 25.9 | 645 | 24.9 | 232 | 69 | 25 | 1 | 318 | 0 | 0.47 | 396 | 452 |
| all 91 runs >=10 cm | 1593.5 | 54301 | 34.1 | 11834 | 17980 | 11721 | 7 | 12759 | 0 | 0.55 | 33875 | 35832 |
| the same, deg per m of path | | | 34.1 | 7.43 | 11.28 | 7.36 | 0.00 | 8.01 | 0.00 | | | |

120-1007: the turn at a join, degrees (all runs >=10 cm; joins counted once per path they lie on):

| join | n | median | p90 | max |
|---|---|---|---|---|
| relay | 1220 | 9.8 | 13.0 | 33.0 |
| continuation | 12 | 0.6 | 0.7 | 1.5 |
| lateral | 237 | 57.2 | 58.6 | 59.7 |
| head | 0 | | | |

### 120-1007: how long a heading is kept (item 3)

| run | path m | persistence 3D m | horizontal heading m | inclination m | inclination sd deg | net horizontal reach m | horizontal path m | reach / horizontal path | reach / path |
|---|---|---|---|---|---|---|---|---|---|
| 456 | 36.1 | 5.40 | 4.90 | 4.90 | 34.4 | 5.3 | 29.6 | 0.18 | 0.15 |
| 3900 | 32.8 | 5.20 | 4.90 | 3.80 | 29.5 | 4.4 | 27.8 | 0.16 | 0.13 |
| 165 | 31.8 | 4.20 | 6.70 | 4.60 | 41.6 | 16.6 | 23.1 | 0.72 | 0.52 |
| 773 | 31.4 | 4.10 | 6.70 | 4.50 | 41.5 | 16.5 | 22.9 | 0.72 | 0.53 |
| 1481 | 27.7 | 8.30 | 4.40 | 3.50 | 16.5 | 12.4 | 21.2 | 0.58 | 0.45 |
| 322 | 27.2 | 4.90 | 2.80 | 5.10 | 44.7 | 9.1 | 17.5 | 0.52 | 0.33 |
| 158 | 27.0 | >13.5 | >13.5 | 2.30 | 23.2 | 18.8 | 21.0 | 0.90 | 0.70 |
| 13325 | 26.8 | 6.00 | 5.80 | 5.40 | 42.2 | 13.4 | 18.1 | 0.74 | 0.50 |
| 21525 | 26.3 | 5.20 | 3.80 | 2.60 | 20.5 | 1.8 | 22.2 | 0.08 | 0.07 |
| 3994 | 25.9 | 5.20 | 4.20 | 5.50 | 41.5 | 9.5 | 19.6 | 0.49 | 0.37 |
| median of 91 runs >=10 cm (an unreached length counted at its bound) | 16.1 | 6.00 | 5.40 | 1.30 | | 8.6 | 11.9 | 0.75 | 0.54 |

### 120-1007: when it was laid (item 4): path m added in each decade / tip's horizontal distance from the base at its end, m

| run | y10 | y20 | y30 | y40 | y50 | y60 | y70 | y80 | y90 | y100 | y110 | y120 | order breaks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 456 |  | 1.5/0.7 | 2.2/2.2 | 2.0/3.5 | 2.2/5.1 | 2.6/7.3 | 3.7/10.7 | 4.4/12.6 | 5.0/14.9 | 4.7/13.1 | 4.3/8.8 | 3.5/5.3 | 0 |
| 3900 |  |  | 0.4/0.4 | 2.0/1.9 | 2.2/3.7 | 2.6/5.9 | 3.7/9.3 | 4.4/11.1 | 5.0/13.6 | 4.7/12.0 | 4.3/7.8 | 3.5/4.4 | 0 |
| 165 |  | 1.3/0.2 | 2.0/1.0 | 2.1/1.9 | 2.4/3.0 | 2.5/4.1 | 1.7/4.9 | 2.2/6.9 | 4.6/9.0 | 5.0/12.2 | 3.5/14.9 | 4.5/16.6 | 0 |
| 773 |  | 0.9/0.2 | 2.0/1.0 | 2.1/1.8 | 2.4/2.9 | 2.5/4.0 | 1.7/4.7 | 2.2/6.7 | 4.6/8.9 | 5.0/12.1 | 3.5/14.8 | 4.5/16.5 | 0 |
| 1481 |  | 0.6/0.4 | 2.1/1.8 | 2.0/2.5 | 2.3/3.6 | 2.6/3.9 | 2.7/4.1 | 2.8/5.3 | 2.7/6.5 | 2.2/7.1 | 3.8/10.2 | 3.8/12.4 | 0 |
| 322 |  | 1.1/0.5 | 2.0/1.3 | 2.0/2.1 | 2.2/2.9 | 2.5/3.1 | 2.4/1.8 | 2.4/0.9 | 2.6/1.7 | 2.8/3.2 | 3.5/5.8 | 3.8/9.1 | 0 |
| 158 |  | 1.6/0.9 | 2.2/2.3 | 2.2/3.5 | 2.2/4.9 | 2.4/6.3 | 2.3/8.1 | 2.6/9.9 | 2.7/11.9 | 2.4/13.7 | 2.9/16.3 | 3.4/18.8 | 0 |
| 13325 |  |  |  | 0.4/0.3 | 2.3/1.8 | 2.7/2.7 | 3.1/3.4 | 3.1/5.1 | 2.7/6.4 | 3.4/8.3 | 4.1/9.0 | 4.9/13.4 | 0 |
| 21525 |  |  |  |  |  | 0.6/0.6 | 3.7/3.9 | 4.4/6.0 | 5.0/8.2 | 4.7/6.5 | 4.3/2.5 | 3.5/1.8 | 0 |
| 3994 |  |  |  | 1.4/0.5 | 2.3/1.6 | 2.5/3.3 | 2.8/5.2 | 3.0/6.8 | 3.9/10.3 | 3.1/10.1 | 4.0/9.0 | 3.0/9.5 | 0 |

120-1007, the same in 50-year blocks: path m added in the block / reach m at its end

| run | y1-50 | y51-100 |
|---|---|---|
| 456 | 7.8/5.1 | 20.5/13.1 |
| 3900 | 4.5/3.7 | 20.5/12.0 |
| 165 | 7.9/3.0 | 16.0/12.2 |
| 773 | 7.4/2.9 | 16.0/12.1 |
| 1481 | 7.0/3.6 | 13.1/7.1 |
| 322 | 7.3/2.9 | 12.7/3.2 |
| 158 | 8.2/4.9 | 12.6/13.7 |
| 13325 | 2.8/1.8 | 15.1/8.3 |
| 21525 | 0.0/0.0 | 18.5/6.5 |
| 3994 | 3.8/1.6 | 15.1/10.1 |
| sum over 91 runs >=10 cm / median reach |  | 12/0.3 | 38/1.0 | 65/1.8 | 95/2.2 | 128/2.8 | 164/3.4 | 200/4.6 | 212/5.7 | 218/6.7 | 230/7.7 | 229/8.6 | |

### 120-1007: node-to-node turning inside an axis, by PA (item 5; all runs >=10 cm, each node once)

| PA | nodes | mean seg m | mean deg/node | p90 deg/node | deg/m (sum/sum) | p90 deg/m per node | mean inclination deg |
|---|---|---|---|---|---|---|---|
| 6 | 2756 | 0.0372 | 0.43 | 0.77 | 11.5 | 21.4 | 54.5 |
| 7 | 25369 | 0.0350 | 0.83 | 3.66 | 23.8 | 107.7 | 41.9 |
| 9 | 5106 | 0.0521 | 0.85 | 1.66 | 16.3 | 32.5 | -4.7 |
| 12 | 102 | 0.0372 | 0.67 | 1.16 | 18.1 | 33.9 | -14.9 |
| 13 | 63 | 0.0279 | 0.41 | 0.80 | 14.7 | 23.6 | -2.5 |
| 14 | 5 | 0.0126 | 0.02 | 0.05 | 1.8 | 4.2 | -8.2 |

### 120-1007: what each row alone gives, where the code makes it computable (item 5)

| PA | wander rad/m | bend_length m | tropism | elevation deg | wander alone, deg/m | tropism alone at the measured inclination, deg/m | measured deg/m |
|---|---|---|---|---|---|---|---|
| 6 | 0.5 | 3.0 | 0.5 | 60.2 | 16.5 (RMS curvature, wander/sqrt 3) | 5.9 | 11.5 |
| 7 | 0.35 | 1.5 | 0.48 | 51.6 | 11.6 (RMS curvature, wander/sqrt 3) | 6.5 | 23.8 |
| 9 | 0.4 | 0.0 | 0.33 | 11.5 | 11.5 (mean, wander/2) | 10.3 | 16.3 |
| 12 | 0.4 | 0.0 | 0.8 | 11.5 | 11.5 (mean, wander/2) | 20.0 | 18.1 |
| 13 | 0.4 | 0.0 | 0.4 | 11.5 | 11.5 (mean, wander/2) | 11.7 | 14.7 |
| 14 | 0.0 | 0.0 | 0.0 | 0.0 | 0 | 0.0 | 1.8 |

### 120-1001: the ten longest limbs, the path taken apart (item 1)

| run | order | basal cm | path m | reach m | stretches | relays | continuations | lateral steps | heads | m own axis | m relay | m continuation | m lateral | m head | PAs along (PA:m) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 50.9 | 26.8 | 10.7 | 16 | 14 | 0 | 1 | 0 | 0.2 | 25.2 | 0.0 | 1.3 | 0.0 | 6:26.8 |
| 120 | 1 | 53.0 | 24.8 | 13.8 | 16 | 7 | 0 | 8 | 0 | 0.2 | 13.0 | 0.0 | 11.6 | 0.0 | 6:1.2 7:11.5 9:11.3 13:0.9 |
| 779 | 2 | 22.5 | 23.6 | 13.3 | 14 | 6 | 0 | 7 | 0 | 3.5 | 12.1 | 0.0 | 8.0 | 0.0 | 7:11.5 9:11.3 13:0.9 |
| 1494 | 2 | 19.9 | 22.6 | 7.3 | 15 | 10 | 0 | 4 | 0 | 3.7 | 9.6 | 0.0 | 9.4 | 0.0 | 7:13.0 9:9.6 |
| 693 | 2 | 19.2 | 21.6 | 11.1 | 47 | 46 | 0 | 0 | 0 | 1.7 | 20.0 | 0.0 | 0.0 | 0.0 | 7:21.6 |
| 7735 | 2 | 19.0 | 21.1 | 14.5 | 16 | 11 | 1 | 3 | 0 | 4.6 | 9.6 | 0.4 | 6.6 | 0.0 | 7:12.7 9:8.1 12:0.4 |
| 113 | 1 | 45.7 | 18.9 | 10.7 | 41 | 39 | 0 | 1 | 0 | 0.2 | 16.6 | 0.0 | 2.1 | 0.0 | 6:2.7 7:16.2 |
| 1100 | 1 | 17.4 | 18.5 | 12.1 | 12 | 2 | 0 | 9 | 0 | 8.9 | 1.2 | 0.0 | 8.3 | 0.0 | 7:8.9 9:9.6 |
| 278 | 1 | 18.4 | 18.5 | 4.1 | 50 | 49 | 0 | 0 | 0 | 2.2 | 16.3 | 0.0 | 0.0 | 0.0 | 7:18.5 |
| 381 | 1 | 18.5 | 17.5 | 6.8 | 47 | 46 | 0 | 0 | 0 | 0.2 | 17.3 | 0.0 | 0.0 | 0.0 | 7:17.5 |

120-1001: what the structure records of each apex a relay on these ten paths replaced (PA, years in that PA along its relay chain against the PA's lifespan; the reason is not recorded, the class is by timing):

| PA replaced | class by timing | relays | years in PA, median | min | max |
|---|---|---|---|---|---|
| 6 | failure or abortion | 17 | 23 | 1 | 54 |
| 7 | age | 157 | 78 | 59 | 102 |
| 7 | failure or abortion | 46 | 32 | 1 | 58 |
| 9 | failure or abortion | 10 | 3 | 1 | 4 |

Relays on these ten paths: 230; cycles from bud to apex end, median 1, share ending in 1 cycle 0.73, still living 1; phytomers per relay axis, median 6; path per relay stretch, median 0.208 m.

Relay blend on these paths: median 1.000, min 0.003, share at 1: 0.73 (n 230).

### 120-1001: where the turning is (item 2)

| run | path m | total turn deg | deg/m | inside axes, past 0.5 m of a join | inside axes, first 0.5 m after a join | at relays | at continuations | at lateral steps | at heads | inside share (both) | sum d-incl deg | sum d-plan deg |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 | 26.8 | 452 | 16.9 | 206 | 49 | 172 | 0 | 25 | 0 | 0.57 | 227 | 358 |
| 120 | 24.8 | 730 | 29.4 | 164 | 79 | 63 | 0 | 424 | 0 | 0.33 | 493 | 477 |
| 779 | 23.6 | 686 | 29.0 | 164 | 74 | 58 | 0 | 390 | 0 | 0.35 | 461 | 448 |
| 1494 | 22.6 | 665 | 29.4 | 190 | 155 | 89 | 0 | 230 | 0 | 0.52 | 432 | 417 |
| 693 | 21.6 | 1376 | 63.6 | 94 | 799 | 484 | 0 | 0 | 0 | 0.65 | 855 | 868 |
| 7735 | 21.1 | 547 | 25.9 | 187 | 103 | 86 | 0 | 171 | 0 | 0.53 | 331 | 351 |
| 113 | 18.9 | 1119 | 59.2 | 76 | 634 | 375 | 0 | 34 | 0 | 0.63 | 675 | 724 |
| 1100 | 18.5 | 754 | 40.7 | 140 | 68 | 31 | 0 | 515 | 0 | 0.28 | 480 | 498 |
| 278 | 18.5 | 1542 | 83.4 | 69 | 906 | 567 | 0 | 0 | 0 | 0.63 | 998 | 999 |
| 381 | 17.5 | 1422 | 81.4 | 86 | 853 | 483 | 0 | 0 | 0 | 0.66 | 925 | 929 |
| all 43 runs >=10 cm | 648.1 | 30045 | 46.4 | 4042 | 13744 | 8452 | 1 | 3806 | 0 | 0.59 | 18498 | 19831 |
| the same, deg per m of path | | | 46.4 | 6.24 | 21.21 | 13.04 | 0.00 | 5.87 | 0.00 | | | |

120-1001: the turn at a join, degrees (all runs >=10 cm; joins counted once per path they lie on):

| join | n | median | p90 | max |
|---|---|---|---|---|
| relay | 836 | 10.5 | 13.0 | 29.0 |
| continuation | 2 | 0.4 | 0.5 | 0.5 |
| lateral | 69 | 57.1 | 58.0 | 58.6 |
| head | 0 | | | |

### 120-1001: how long a heading is kept (item 3)

| run | path m | persistence 3D m | horizontal heading m | inclination m | inclination sd deg | net horizontal reach m | horizontal path m | reach / horizontal path | reach / path |
|---|---|---|---|---|---|---|---|---|---|
| 168 | 26.8 | >13.4 | 4.00 | 1.80 | 11.2 | 10.7 | 13.7 | 0.78 | 0.40 |
| 120 | 24.8 | 4.50 | 4.10 | 1.90 | 36.4 | 13.8 | 17.8 | 0.77 | 0.56 |
| 779 | 23.6 | 3.80 | 3.90 | 1.90 | 36.0 | 13.3 | 17.4 | 0.77 | 0.56 |
| 1494 | 22.6 | 6.40 | 5.20 | 0.90 | 18.3 | 7.3 | 18.1 | 0.40 | 0.32 |
| 693 | 21.6 | >10.8 | 3.50 | 1.00 | 21.3 | 11.1 | 14.6 | 0.76 | 0.51 |
| 7735 | 21.1 | >10.5 | >10.5 | 2.30 | 26.2 | 14.5 | 16.0 | 0.91 | 0.69 |
| 113 | 18.9 | >9.4 | >9.4 | 0.60 | 18.1 | 10.7 | 13.1 | 0.82 | 0.57 |
| 1100 | 18.5 | 4.10 | 4.20 | 2.50 | 30.9 | 12.1 | 15.3 | 0.79 | 0.65 |
| 278 | 18.5 | 8.40 | 1.30 | 0.50 | 16.7 | 4.1 | 11.2 | 0.37 | 0.22 |
| 381 | 17.5 | >8.7 | 1.80 | 0.40 | 17.4 | 6.8 | 11.7 | 0.58 | 0.39 |
| median of 43 runs >=10 cm (an unreached length counted at its bound) | 15.1 | 6.30 | 4.80 | 1.00 | | 7.6 | 10.6 | 0.78 | 0.56 |

### 120-1001: when it was laid (item 4): path m added in each decade / tip's horizontal distance from the base at its end, m

| run | y10 | y20 | y30 | y40 | y50 | y60 | y70 | y80 | y90 | y100 | y110 | y120 | order breaks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 168 |  | 1.4/0.5 | 2.1/1.6 | 2.4/2.5 | 2.5/3.2 | 2.2/4.2 | 2.5/5.1 | 2.6/6.0 | 3.0/6.2 | 2.7/7.3 | 2.8/9.0 | 2.7/10.7 | 0 |
| 120 |  | 1.4/0.6 | 1.9/1.8 | 1.9/3.2 | 2.2/4.7 | 2.3/6.2 | 2.3/7.4 | 2.2/7.5 | 2.5/7.9 | 3.2/9.8 | 2.8/12.0 | 2.3/13.8 | 0 |
| 779 |  | 0.2/0.1 | 1.9/1.4 | 1.9/2.8 | 2.2/4.3 | 2.3/5.8 | 2.3/7.0 | 2.2/7.1 | 2.5/7.5 | 3.2/9.4 | 2.8/11.5 | 2.3/13.3 | 0 |
| 1494 |  | 0.5/0.4 | 1.6/1.7 | 2.1/3.2 | 2.1/4.8 | 2.1/6.2 | 2.1/7.6 | 2.1/8.0 | 1.9/9.0 | 3.0/9.0 | 2.8/8.5 | 2.2/7.3 | 0 |
| 693 |  |  | 1.7/1.0 | 1.6/2.1 | 2.2/3.6 | 2.2/4.9 | 2.5/6.0 | 2.4/5.5 | 2.4/6.2 | 2.1/7.9 | 2.3/9.5 | 2.3/11.1 | 0 |
| 7735 |  |  | 0.9/0.5 | 1.8/1.7 | 2.0/3.0 | 2.2/4.5 | 2.1/5.7 | 2.3/6.8 | 1.9/7.7 | 2.3/9.4 | 2.8/11.9 | 2.8/14.5 | 0 |
| 113 |  | 0.9/0.4 | 1.7/1.4 | 1.5/1.8 | 1.9/2.8 | 1.7/4.0 | 1.7/5.1 | 1.8/6.6 | 1.8/8.0 | 1.9/9.1 | 2.0/9.7 | 2.0/10.7 | 0 |
| 1100 |  |  | 1.1/0.7 | 1.9/1.9 | 1.9/3.2 | 1.8/4.6 | 2.0/6.2 | 1.2/6.9 | 1.3/6.9 | 2.2/7.9 | 2.5/9.9 | 2.5/12.1 | 0 |
| 278 |  | 0.5/0.3 | 1.8/1.5 | 1.9/2.4 | 1.8/3.4 | 2.0/4.2 | 2.1/5.3 | 2.1/6.0 | 1.7/4.9 | 1.4/4.6 | 1.4/4.4 | 1.9/4.1 | 0 |
| 381 |  |  | 1.8/1.1 | 1.9/2.0 | 1.8/3.0 | 2.1/4.4 | 2.1/5.7 | 2.1/6.8 | 2.0/6.7 | 1.5/6.1 | 1.1/6.8 | 1.2/6.8 | 0 |

120-1001, the same in 50-year blocks: path m added in the block / reach m at its end

| run | y1-50 | y51-100 |
|---|---|---|
| 168 | 8.4/3.2 | 12.9/7.3 |
| 120 | 7.3/4.7 | 12.5/9.8 |
| 779 | 6.1/4.3 | 12.5/9.4 |
| 1494 | 6.3/4.8 | 11.2/9.0 |
| 693 | 5.4/3.6 | 11.6/7.9 |
| 7735 | 4.7/3.0 | 10.8/9.4 |
| 113 | 6.0/2.8 | 8.9/9.1 |
| 1100 | 4.9/3.2 | 8.6/7.9 |
| 278 | 6.0/3.4 | 9.2/4.6 |
| 381 | 5.5/3.0 | 9.7/6.1 |
| sum over 43 runs >=10 cm / median reach |  | 5/0.4 | 26/0.9 | 36/1.9 | 47/2.7 | 56/3.2 | 64/3.7 | 72/4.3 | 79/4.9 | 88/6.0 | 89/7.2 | 85/7.6 | |

### 120-1001: node-to-node turning inside an axis, by PA (item 5; all runs >=10 cm, each node once)

| PA | nodes | mean seg m | mean deg/node | p90 deg/node | deg/m (sum/sum) | p90 deg/m per node | mean inclination deg |
|---|---|---|---|---|---|---|---|
| 6 | 1204 | 0.0378 | 0.40 | 0.74 | 10.7 | 17.0 | 55.5 |
| 7 | 14333 | 0.0301 | 1.05 | 4.16 | 34.7 | 148.0 | 43.9 |
| 9 | 1832 | 0.0419 | 0.68 | 1.31 | 16.3 | 28.8 | -0.1 |
| 12 | 25 | 0.0299 | 0.43 | 0.75 | 14.4 | 20.4 | -0.2 |
| 13 | 24 | 0.0339 | 0.43 | 0.73 | 12.7 | 21.7 | -12.1 |
| 14 | 7 | 0.0082 | 0.07 | 0.10 | 8.2 | 11.9 | 41.9 |

### 120-1001: what each row alone gives, where the code makes it computable (item 5)

| PA | wander rad/m | bend_length m | tropism | elevation deg | wander alone, deg/m | tropism alone at the measured inclination, deg/m | measured deg/m |
|---|---|---|---|---|---|---|---|
| 6 | 0.5 | 3.0 | 0.5 | 60.2 | 16.5 (RMS curvature, wander/sqrt 3) | 4.8 | 10.7 |
| 7 | 0.35 | 1.5 | 0.48 | 51.6 | 11.6 (RMS curvature, wander/sqrt 3) | 6.1 | 34.7 |
| 9 | 0.4 | 0.0 | 0.33 | 11.5 | 11.5 (mean, wander/2) | 8.2 | 16.3 |
| 12 | 0.4 | 0.0 | 0.8 | 11.5 | 11.5 (mean, wander/2) | 7.9 | 14.4 |
| 13 | 0.4 | 0.0 | 0.4 | 11.5 | 11.5 (mean, wander/2) | 9.4 | 12.7 |
| 14 | 0.0 | 0.0 | 0.0 | 0.0 | 0 | 0.0 | 8.2 |

### 40-1007: the ten longest limbs, the path taken apart (item 1)

| run | order | basal cm | path m | reach m | stretches | relays | continuations | lateral steps | heads | m own axis | m relay | m continuation | m lateral | m head | PAs along (PA:m) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 719 | 1 | 6.1 | 6.3 | 3.9 | 7 | 2 | 0 | 4 | 0 | 1.3 | 2.6 | 0.0 | 2.3 | 0.0 | 8:1.3 9:4.9 |
| 1328 | 1 | 16.2 | 6.1 | 3.9 | 5 | 3 | 0 | 1 | 0 | 2.4 | 3.4 | 0.0 | 0.2 | 0.0 | 6:6.1 |
| 1003 | 1 | 15.1 | 6.0 | 3.5 | 5 | 4 | 0 | 0 | 0 | 0.2 | 5.7 | 0.0 | 0.0 | 0.0 | 6:6.0 |
| 1010 | 1 | 16.2 | 5.8 | 3.7 | 2 | 1 | 0 | 0 | 0 | 5.6 | 0.2 | 0.0 | 0.0 | 0.0 | 6:5.8 |
| 6083 | 1 | 9.3 | 5.2 | 3.7 | 10 | 6 | 0 | 3 | 0 | 0.2 | 3.7 | 0.0 | 1.3 | 0.0 | 6:3.6 7:0.5 9:1.0 |
| 3857 | 2 | 6.8 | 5.1 | 2.0 | 5 | 3 | 0 | 1 | 0 | 0.6 | 2.4 | 0.0 | 2.1 | 0.0 | 7:3.0 9:2.1 |
| 1194 | 1 | 12.7 | 5.1 | 1.7 | 6 | 3 | 0 | 2 | 0 | 1.5 | 2.4 | 0.0 | 1.2 | 0.0 | 6:3.9 7:1.0 9:0.2 |
| 3721 | 2 | 8.2 | 5.0 | 2.2 | 4 | 2 | 0 | 1 | 0 | 0.3 | 3.8 | 0.0 | 0.9 | 0.0 | 7:4.1 9:0.9 |
| 1239 | 1 | 10.6 | 5.0 | 1.8 | 3 | 1 | 0 | 1 | 0 | 2.8 | 2.0 | 0.0 | 0.2 | 0.0 | 6:4.8 7:0.2 |
| 349 | 1 | 6.0 | 5.0 | 4.0 | 5 | 0 | 2 | 2 | 0 | 1.6 | 0.0 | 0.7 | 2.6 | 0.0 | 8:1.6 9:2.7 12:0.6 |

40-1007: what the structure records of each apex a relay on these ten paths replaced (PA, years in that PA along its relay chain against the PA's lifespan; the reason is not recorded, the class is by timing):

| PA replaced | class by timing | relays | years in PA, median | min | max |
|---|---|---|---|---|---|
| 6 | failure or abortion | 17 | 11 | 1 | 26 |
| 7 | failure or abortion | 6 | 6 | 1 | 15 |
| 9 | failure or abortion | 2 | 4 | 2 | 7 |

Relays on these ten paths: 25; cycles from bud to apex end, median 5, share ending in 1 cycle 0.12, still living 6; phytomers per relay axis, median 31; path per relay stretch, median 0.849 m.

Relay blend on these paths: median 0.436, min 0.010, share at 1: 0.12 (n 25).

### 40-1007: where the turning is (item 2)

| run | path m | total turn deg | deg/m | inside axes, past 0.5 m of a join | inside axes, first 0.5 m after a join | at relays | at continuations | at lateral steps | at heads | inside share (both) | sum d-incl deg | sum d-plan deg |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 719 | 6.3 | 331 | 52.9 | 37 | 34 | 33 | 0 | 227 | 0 | 0.22 | 256 | 168 |
| 1328 | 6.1 | 118 | 19.5 | 35 | 12 | 43 | 0 | 28 | 0 | 0.40 | 72 | 77 |
| 1003 | 6.0 | 132 | 22.1 | 46 | 18 | 68 | 0 | 0 | 0 | 0.48 | 96 | 73 |
| 1010 | 5.8 | 117 | 20.3 | 96 | 3 | 18 | 0 | 0 | 0 | 0.84 | 87 | 66 |
| 6083 | 5.2 | 311 | 60.3 | 35 | 31 | 95 | 0 | 150 | 0 | 0.21 | 200 | 210 |
| 3857 | 5.1 | 169 | 33.3 | 57 | 27 | 27 | 0 | 58 | 0 | 0.50 | 133 | 98 |
| 1194 | 5.1 | 143 | 28.2 | 16 | 12 | 23 | 0 | 93 | 0 | 0.19 | 83 | 136 |
| 3721 | 5.0 | 120 | 23.8 | 36 | 15 | 13 | 0 | 57 | 0 | 0.42 | 88 | 51 |
| 1239 | 5.0 | 88 | 17.6 | 46 | 7 | 1 | 0 | 34 | 0 | 0.60 | 51 | 62 |
| 349 | 5.0 | 173 | 34.9 | 43 | 15 | 0 | 1 | 114 | 0 | 0.34 | 120 | 87 |
| all 5 runs >=10 cm | 27.9 | 598 | 21.5 | 240 | 51 | 153 | 0 | 155 | 0 | 0.49 | 390 | 413 |
| the same, deg per m of path | | | 21.5 | 8.61 | 1.82 | 5.50 | 0.00 | 5.56 | 0.00 | | | |

40-1007: the turn at a join, degrees (all runs >=10 cm; joins counted once per path they lie on):

| join | n | median | p90 | max |
|---|---|---|---|---|
| relay | 12 | 11.2 | 24.4 | 31.3 |
| continuation | 0 | | | |
| lateral | 4 | 34.3 | 51.0 | 58.0 |
| head | 0 | | | |

### 40-1007: how long a heading is kept (item 3)

| run | path m | persistence 3D m | horizontal heading m | inclination m | inclination sd deg | net horizontal reach m | horizontal path m | reach / horizontal path | reach / path |
|---|---|---|---|---|---|---|---|---|---|
| 719 | 6.3 | 2.20 | 2.30 | 0.30 | 20.3 | 3.9 | 5.3 | 0.74 | 0.62 |
| 1328 | 6.1 | >3.0 | >3.0 | 0.80 | 12.7 | 3.9 | 3.9 | 0.99 | 0.64 |
| 1003 | 6.0 | >3.0 | >3.0 | 0.40 | 9.8 | 3.5 | 3.7 | 0.95 | 0.59 |
| 1010 | 5.8 | >2.9 | >2.9 | 1.40 | 25.1 | 3.7 | 4.2 | 0.89 | 0.65 |
| 6083 | 5.2 | >2.6 | >2.6 | 0.30 | 16.2 | 3.7 | 4.0 | 0.91 | 0.72 |
| 3857 | 5.1 | >2.5 | 1.70 | 0.30 | 10.4 | 2.0 | 2.7 | 0.75 | 0.40 |
| 1194 | 5.1 | >2.5 | 2.30 | 0.20 | 8.2 | 1.7 | 2.1 | 0.82 | 0.34 |
| 3721 | 5.0 | >2.5 | >2.5 | 0.60 | 25.9 | 2.2 | 2.5 | 0.86 | 0.43 |
| 1239 | 5.0 | >2.5 | >2.5 | 0.20 | 7.5 | 1.8 | 2.3 | 0.80 | 0.36 |
| 349 | 5.0 | >2.5 | >2.5 | 0.70 | 22.2 | 4.0 | 4.4 | 0.90 | 0.80 |
| median of 5 runs >=10 cm (an unreached length counted at its bound) | 5.8 | 2.90 | 2.90 | 0.40 | | 3.5 | 3.7 | 0.89 | 0.59 |

### 40-1007: when it was laid (item 4): path m added in each decade / tip's horizontal distance from the base at its end, m

| run | y10 | y20 | y30 | y40 | order breaks |
|---|---|---|---|---|---|
| 719 | 0.9/0.6 | 1.1/1.5 | 1.7/2.9 | 2.5/3.9 | 0 |
| 1328 |  | 1.5/0.7 | 2.2/2.2 | 2.3/3.9 | 0 |
| 1003 |  | 1.6/0.9 | 2.2/2.3 | 2.2/3.5 | 0 |
| 1010 |  | 1.6/0.7 | 2.1/1.9 | 2.1/3.7 | 0 |
| 6083 |  | 0.6/0.4 | 2.1/1.9 | 2.5/3.7 | 0 |
| 3857 |  | 0.8/0.3 | 2.0/1.4 | 2.3/2.0 | 0 |
| 1194 |  | 1.1/0.5 | 2.0/1.3 | 2.0/1.7 | 0 |
| 3721 |  | 0.9/0.2 | 2.0/1.0 | 2.1/2.2 | 0 |
| 1239 |  | 1.1/0.4 | 1.9/1.2 | 2.0/1.8 | 0 |
| 349 |  | 1.3/0.9 | 1.6/2.1 | 2.1/4.0 | 0 |
| sum over 5 runs >=10 cm / median reach |  | 7/0.7 | 10/1.9 | 11/3.5 | |

### 40-1007: node-to-node turning inside an axis, by PA (item 5; all runs >=10 cm, each node once)

| PA | nodes | mean seg m | mean deg/node | p90 deg/node | deg/m (sum/sum) | p90 deg/m per node | mean inclination deg |
|---|---|---|---|---|---|---|---|
| 6 | 729 | 0.0351 | 0.38 | 0.76 | 10.9 | 20.8 | 51.8 |
| 7 | 37 | 0.0318 | 0.25 | 0.46 | 8.0 | 15.3 | 69.1 |
| 9 | 5 | 0.0328 | 0.32 | 0.49 | 9.8 | 14.9 | 35.0 |

### 40-1007: what each row alone gives, where the code makes it computable (item 5)

| PA | wander rad/m | bend_length m | tropism | elevation deg | wander alone, deg/m | tropism alone at the measured inclination, deg/m | measured deg/m |
|---|---|---|---|---|---|---|---|
| 6 | 0.5 | 3.0 | 0.5 | 60.2 | 16.5 (RMS curvature, wander/sqrt 3) | 6.3 | 10.9 |
| 7 | 0.35 | 1.5 | 0.48 | 51.6 | 11.6 (RMS curvature, wander/sqrt 3) | 12.1 | 8.0 |
| 9 | 0.4 | 0.0 | 0.33 | 11.5 | 11.5 (mean, wander/2) | 7.7 | 9.8 |

### 40-1007: sag's part (item 6), the same ten paths before sag (every form.sag 0) and as grown

| run | path m before | after | chord m before | after | tortuosity before | after | total turn deg before | after | deg/m before | after | inside axes before | after | at joins before | after | reach m before | after |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 719 | 6.3 | 6.3 | 4.7 | 4.6 | 1.34 | 1.35 | 331 | 331 | 52.9 | 52.9 | 71 | 71 | 260 | 260 | 3.7 | 3.9 |
| 1328 | 6.1 | 6.1 | 5.9 | 5.9 | 1.03 | 1.03 | 118 | 118 | 19.5 | 19.5 | 47 | 47 | 71 | 71 | 3.8 | 3.9 |
| 1003 | 6.0 | 6.0 | 5.8 | 5.8 | 1.03 | 1.03 | 131 | 132 | 22.0 | 22.1 | 63 | 64 | 68 | 68 | 3.5 | 3.5 |
| 1010 | 5.8 | 5.8 | 4.9 | 4.9 | 1.18 | 1.19 | 116 | 117 | 20.1 | 20.3 | 98 | 99 | 18 | 18 | 3.7 | 3.7 |
| 6083 | 5.2 | 5.2 | 4.7 | 4.7 | 1.10 | 1.10 | 310 | 311 | 60.0 | 60.3 | 65 | 66 | 245 | 245 | 3.7 | 3.7 |
| 3857 | 5.1 | 5.1 | 4.7 | 4.7 | 1.09 | 1.09 | 167 | 169 | 32.7 | 33.3 | 82 | 84 | 85 | 85 | 1.9 | 2.0 |
| 1194 | 5.1 | 5.1 | 4.9 | 4.9 | 1.04 | 1.04 | 143 | 143 | 28.2 | 28.2 | 28 | 28 | 115 | 116 | 1.7 | 1.7 |
| 3721 | 5.0 | 5.0 | 4.4 | 4.3 | 1.15 | 1.15 | 119 | 120 | 23.7 | 23.8 | 50 | 50 | 69 | 69 | 2.1 | 2.2 |
| 1239 | 5.0 | 5.0 | 4.8 | 4.8 | 1.05 | 1.05 | 88 | 88 | 17.5 | 17.6 | 53 | 53 | 35 | 35 | 1.8 | 1.8 |
| 349 | 5.0 | 5.0 | 4.3 | 4.2 | 1.17 | 1.18 | 172 | 173 | 34.8 | 34.9 | 58 | 59 | 115 | 115 | 3.9 | 4.0 |
| ten together | 54.3 | 54.3 | | | | | 1694 | 1703 | 31.2 | 31.3 | 612 | 621 | 1082 | 1082 | | |
