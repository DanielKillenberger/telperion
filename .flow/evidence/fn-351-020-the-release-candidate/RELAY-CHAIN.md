# The relay chain broken two ways: the Oregon white oak at 120, 200 and 300, 19 Nov 2026

A diagnostic experiment on a throwaway branch. Measurement only: nothing here says how the generator should work or what should change, and no verdict is given on the look; both are the host's. No preset file, rule or product path was changed on the candidate; the V2 switch is a cargo feature that is off by default.

## Why

`LIMB-PATHS.md` measured the candidate's oak at 300 as a chain of one-year relays: an apex that has spent its age's `lifespan` stops as ended, the oak's `relayEnded` is 1 on PAs 6, 7 and 9, the relay carries the apex's time in its PA on, so it ends the next cycle and is relayed again, a kink every 0.19 m. The owner on that tree: "no limb grows like that". This page grows the same trees with that chain broken two ways.

## What an ended apex does, today and under each variant

Lines are `crates/telperion-space/src/` on the candidate (`3f06c3be6`; the probe branch adds lines only inside `#[cfg(feature = "relay-probe")]`).

- **Today (V0).** When a unit spends the age's lifespan, `grow/advance.rs` 219 to 227 sets the axis's `apex_end` and calls `move_on`. With no successor age (`continuation` 0, PAs 6 and 7) `grow/stop.rs` 47 to 55 calls `stop` as `Stop::Ended`; PA 9 has `continuation` 1, so its draw always moves on (57 to 62) and an ended relay is grown only on the all-but-stopped branch (76 to 88). `stop` (257 to 260) records the apex's time in its PA (`units`) and that the age ended; its relay share is `relay_ended` (263); at 0 it returns with no relay (264 to 266). Otherwise a relay is drawn (267 to 285) and made `whole`. `make_relay` (197 to 216) sprouts it: `sprout` gives a relay its parent's `units` as its own time spent (`grow/shoot.rs` 357 to 358), so it starts at or past its PA's lifespan; it also carries the time the axis has grown (`aged`, line 199), counts one more ended relay (200, which keys its draws apart), and is marked to grow a whole first unit (216). Its first unit is then a whole cycle whose age ends with it (`schedule.rs` 68 to 86: `left = lifespan - spent` is 0 or less, `ends` is true), so it stops as ended again and is relayed again: one relay a cycle.
- **V1, no relay after an ended age.** The oak's `relayEnded` is 0 on PAs 6, 7 and 9, set on the family's engine species at run time (`relay_probe.rs`, the still probe's `main.rs`); `oregon-white-oak.values` is untouched. `stop` returns at line 264: the apex's `apex_end` stays set and the axis has no successor. Its wood and the laterals on it stay. Its sleeping buds no longer wake (they wake only while their axis lives, through its continuations and relays, `dormant.rs` line 10). The axis does not close by this rule; it is shed, with all it bears, only once its subtree has held no living apex for more than its PA's `shedding` delay (`shed.rs` header; PA 6: 5, PA 7: 4, PA 9: 3 years). The relays of aborted and failed apexes (`relay`, `relayFailed` 1) are unchanged. PA 10 also reads `relayEnded` 1 (from the defaults, not the values file; its `lifespan` is 0 and it drew no axis in these trees) and was left at 1 as the brief names only 6, 7 and 9.
- **V2, an ended age's relay starts its own time.** Behind the `relay-probe` feature, `make_relay` (the probe's lines 215 to 221, after `line.axis.blend = blend`) sets the new relay's `units` and its apex's `spent` to 0 when the stop was `Ended`. Nothing else in `stop.rs` changes: it still carries `aged`, counts the ended relay, grows a whole first unit and takes the same blend. It then lives its PA's whole lifespan (60 years for PA 7) unless it fails or aborts first, and is relayed again when that age ends. With the feature off, the oak at 40, seed 1001 has digest `8411091564324910132` [measured, plain binary]; with it on, the same tree has the same digest (no apex reaches an ended age by 40), and the trees part from 120 on.

## Method as run

- **Branch** `fn-351-relay-probe` in `/home/daniel/Projects/telperion/.worktrees/relay`, from `fn-351-slender-probe` (`e924ae8fe`: candidate `3f06c3be6` plus the slender and limb-path readers). Commits, local only: `29a8907a2` (the feature, the probe `crates/telperion-core/src/pipeline/space/relay_probe.rs`, `#[cfg(test)]` and `#[ignore]`d; `slender_probe.rs` and `limb_paths.rs` opened as writers it calls, their tests unchanged in what they write; runner `relay-chain/run.sh`), `28e3c294c` (`relay-chain/summarise.py`, the still probe `relay-chain/stills/`), `c2cac3b69` (the sheet draws a refused cell).
- **The tree** is the pipeline's grown and converted tree, as in `OLD-OAK-LIMBS.md`: the family's species and request (`asked`), `Paused::begin(.., Retiring::AtAge, false)`, `grow_to(age)` (timed as growth), `settle()` (timed as settle), `Establishing::apply`, `unfolded(.., Unfolding::WHOLE)`, `scaled`. The settled structure's digest is printed beside each tree; V0's equals the candidate's at 40/1001.
- **V0 was grown again**, not reused: every V0 number here comes from this run. Checked against the earlier pages: V0's height, spread, DBH, slenderness medians, fit and ten longest limbs equal `OLD-OAK-LIMBS.md`'s in every tree compared (for example 300/1007: 38.27 m, 54.59 m, 257.06 cm, 176, 0.39), and its turning over the 10 cm set equals `LIMB-PATHS.md`'s glance table (300/1007 129.5 deg/m, 300/1001 145.9, 200/1007 83.2, 120/1007 34.1, 120/1001 46.4).
- **Tree measures.** Height, spread (largest width of wood nodes over 360 directions, and across it) and trunk at 1.3 m are `slender_probe`'s. The year's leaf is `telperion_space::floor::bearing_area` on the settled structure at the tree's age, times scale squared (scale 1): the grower's leaf, as the still probe reads it. Living apexes: axes whose `apex_end` is none; living tips as `OLD-OAK-LIMBS.md`. Kept phytomers: phytomers in the settled structure. Wood volume: each drawn edge as a frustum from its node's `start_radius` to its `radius` (wood under 0.2 mm is not drawn).
- **Limb measures.** Slenderness, the fit and the ten longest limbs as `OLD-OAK-LIMBS.md` (`summarise.py` repeats its `fit` and medians). Path measures with `limb-paths/analyse.py`'s own functions on the ten longest limbs (by path to the farthest living tip): turning summed over the ten and divided by their summed path; relays per limb; the share of that turning at relay joins; the median of the ten 3D persistence lengths; path added per 50-year block and the median reach at its end (final positions). The figure over all limbs of 10 cm or more is given beside it, as `LIMB-PATHS.md`'s glance table had it.
- **"Class by timing" under V2.** `analyse.py` counts an apex's years in its PA along its chain of same-PA relays; under V2 each relay's own time restarts, so its "age" class (years at or past the lifespan along the chain) is not the stop's reason there. Reported as printed.
- **Dead trees.** The runner grows a tree again settled at every tenth year if it ends with no living apex or fails. No tree did; no decade growth was needed.
- **Machine.** One tree at a time, `TELPERION_HEAVY_RESERVE=8 telperion-heavy <GB> --threads 8`, 10 GB at 120 and 16 GB at 200 and 300, wall and peak by the scratchpad's `peak.py`. Growths 21:32:52 to 22:41:32, every one exit 0 at its first request. Stills one variant per queue job, `telperion-heavy 12 --gpu 2 --threads 4`, from 22:43:33.

| age | seed | V0 wall, peak | V1 | V2 |
|---|---|---|---|---|
| 120 | 1001 | 66 s, 2,799 MiB | 30 s, 2,368 MiB | 66 s, 2,847 MiB |
| 120 | 1007 | 136 s, 6,134 MiB | 129 s, 5,535 MiB | 112 s, 6,246 MiB |
| 120 | 1012 | 52 s, 4,193 MiB | 53 s, 3,734 MiB | 60 s, 4,211 MiB |
| 200 | 1001 | 140 s, 3,415 MiB | 54 s, 2,007 MiB | 82 s, 3,488 MiB |
| 200 | 1007 | 245 s, 7,225 MiB | 133 s, 4,987 MiB | 265 s, 7,202 MiB |
| 200 | 1012 | 141 s, 7,393 MiB | 117 s, 5,494 MiB | 153 s, 7,616 MiB |
| 300 | 1001 | 112 s, 2,382 MiB | 65 s, 1,455 MiB | 110 s, 2,250 MiB |
| 300 | 1007 | 257 s, 5,533 MiB | 319 s, 3,481 MiB | 309 s, 4,988 MiB |
| 300 | 1012 | 364 s, 8,117 MiB | 191 s, 5,414 MiB | 360 s, 8,098 MiB |

Wall covers growth, settle, conversion and the readers' tables; growth and settle seconds alone are in table 1. Timings are context only: the machine was shared with other sessions' queue jobs, and V1 300/1007 grew in 307 s against V0's 230 s while laying fewer phytomers.

## Commands

```
cd /home/daniel/Projects/telperion
git worktree add .worktrees/relay -b fn-351-relay-probe fn-351-slender-probe
cd .worktrees/relay
E=.flow/evidence/fn-351-020-the-release-candidate
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --threads 8 -- cargo test --profile ci -p telperion-core --lib --no-run                         # plain: V0, V1
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --threads 8 -- cargo test --profile ci -p telperion-core --lib --features relay-probe --no-run  # V2
# binaries copied to $E/raw/relay-chain/bin/{plain,probe}
RELAY_VARIANT=v0 RELAY_AGE=40 RELAY_SEED=1001 RELAY_OUT=$PWD/$E/raw/relay-chain/check TELPERION_HEAVY_RESERVE=8 telperion-heavy 8 --threads 8 -- $E/raw/relay-chain/bin/plain relay_chain --ignored --nocapture   # the digest
cd $E && bash relay-chain/run.sh $PWD/raw/relay-chain/bin/plain $PWD/raw/relay-chain/bin/probe "v0 v1 v2" "120 200 300" "1001 1007 1012"
python3 -I relay-chain/summarise.py raw/relay-chain raw/relay-chain/summary.md raw/relay-chain/svg
SVG_TREE=none python3 -I limb-paths/analyse.py raw/relay-chain/<v> <unused dir> 300-1007 300-1001 300-1012   # what the relays replaced
cd relay-chain/stills && CARGO_TARGET_DIR=<raw>/stills-target telperion-heavy 12 --threads 8 -- cargo build --profile ci [--features relay-probe]
TELPERION_HEAVY_RESERVE=8 telperion-heavy 12 --gpu 2 --threads 4 -- bash relay-chain/stills/job.sh <v0|v1|v2> <stills binary>
bash relay-chain/stills/sheet.sh <fn-319 evidence>/relay-chain
```

Raw outputs (gitignored) in the probe worktree's `raw/relay-chain/`: per variant `relay-`, `tree-`, `runs-`, `grower-`, `limb-runs-`, `limb-nodes-`, `limb-axes-`, `limb-species-<age>-<seed>`; `summary.md`; `logs/`; `stills/`.

## At 300, the three seeds (no verdicts)

From the tables below; turning and relays are over the ten longest limbs, slenderness is the median over living runs of 10 cm basal or more.

| seed | variant | height m | spread m | year's leaf m2 | slenderness | deg/m | relays per limb, median (range) |
|---|---|---|---|---|---|---|---|
| 1001 | V0 | 35.8 | 43.4 | 690 | 178 | 132.2 | 206 (111-229) |
| 1001 | V1 | 36.6 | 38.3 | 200 | 58 | 41.3 | 14 (8-41) |
| 1001 | V2 | 35.0 | 63.9 | 624 | 174 | 19.1 | 25 (17-41) |
| 1007 | V0 | 38.3 | 54.6 | 1,530 | 176 | 90.1 | 140 (16-233) |
| 1007 | V1 | 38.1 | 50.8 | 651 | 80 | 31.2 | 32 (16-37) |
| 1007 | V2 | 40.5 | 69.2 | 1,140 | 147 | 26.7 | 29 (17-34) |
| 1012 | V0 | 37.8 | 59.3 | 2,126 | 142 | 64.8 | 76 (8-179) |
| 1012 | V1 | 38.7 | 54.8 | 1,289 | 64 | 29.7 | 18 (5-34) |
| 1012 | V2 | 39.3 | 76.9 | 2,088 | 131 | 24.7 | 20 (13-39) |

- **No tree died.** Every tree of every variant ends with living apexes (fewest: V1 300/1001, 50,212); no decade growth was run.
- **V1** holds the fewest living apexes, leaf, phytomers and wood at 200 and 300 (300/1001: 200 m2 of leaf against V0's 690; 102,052 axes against 344,198), and its 10 cm set is smaller (11, 50, 68 living runs at 300 against 63, 124, 103). Its trunk at 1.3 m is thinner at 200 and 300 (300: 141, 221, 208 cm against 181, 257, 239).
- **V2** holds V0's leaf within about 10% but on 300/1007 (1,140 against 1,530 m2), and its spread is the widest of the three at 300 on every seed (63.9, 69.2, 76.9 m).
- **At 120 the variants differ little** (heights within 0.3 m, slenderness within 7, deg/m 23 to 43); the chain of ended relays builds from there: V0's ten longest limbs carry 12, 6 and 5 relays at 120 and 206, 140 and 76 at 300.
- **What the remaining relays replaced** (`analyse.py`, ten longest limbs at 300, class by timing). V0: 1,220, 1,855 and 695 relays after PA 7 at or past its 60 years (seeds 1007, 1001, 1012), the median relay ending one cycle after its bud. V1: no "age" class; 285, 176 and 177 relays, nearly all after PA 6 failures or abortions (246, 157, 144), median 5 to 6 cycles each, 0.6 to 1.2 m of path each, blend median 0.27 to 0.51. V2: 274, 261 and 234 relays, of which 76, 180 and 103 follow a PA 7 apex counted "age" along its chain, median 6 to 7 cycles each, about 1 m of path each, blend median 0.43 to 0.51.
- **Seed 1012 at 300 under V2 was not drawn:** the renderer refused it by name, "the wood points buffer needs 272018720 bytes, above the device's limit of 268435456" (its mesh measures were read before the refusal and are in the caption). Its growth and every measure here are whole.

## Sheets

In `relay-chain/` beside this page, JPEG quality 85, on `oak-spread/sheet-300.jpg`'s frame (box ±32 m, 40 m high), hero pose, 960 x 720 cells and sun (115°, 60°), the same frame for every age:

- `sheet-300-1001.jpg`, `sheet-300-1007.jpg`, `sheet-300-1012.jpg`: V0, V1, V2 left to right, bare above, in leaf below. Each cell: variant, seed, age, height, trunk at 1.3 m and crown spread of the drawn mesh (its x and z extent, so they differ from the wood-node spread in table 1). V2 on 1012 is the refusal above, on a grey cell.
- `sheet-1007-120-200.jpg`: seed 1007 bare, 120 above and 200 below, V0, V1, V2.
- The mesh runs past the frame (`inside_frame` false) on V0 300/1012 (x to 33.2 m, as on the original sheet), V2 300/1007 (to -34.1 m in z) and V2 200/1007 (to -33.0 m in z).
- `longest-300-1007-v1-run110.{svg,png}` and `longest-300-1007-v2-run408.{svg,png}`: the longest limb of 300/1007 under V1 (run 110, 54.1 m of path, 36 relays) and V2 (run 408, 55.0 m, 34 relays), plan and side as `limb-paths/` draws them (`analyse.py`'s `svg`).

Stills 22:43:33 to 00:15:28: one queue job per variant; growth and mesh per tree 105 to 648 s. Each sheet was opened once to check it is neither blank nor cropped.

## Not measured

- The reason each relay's apex stopped is not in the settled structure; the classes are by timing, and under V2 the "age" class reads chain years, not the stop.
- V2 300/1012 was not rendered (device buffer limit). No lower level of detail was tried.
- Ages other than 120, 200 and 300 (40 only as the digest check); seeds other than 1001, 1007, 1012.
- Sag's part, the persistence of horizontal heading and inclination, and the per-PA turning are in the raw `analyse.py` output only for the trees run there; not tabled here.
- Where a node stood in an earlier year: the 50-year reach uses final positions, as `LIMB-PATHS.md`.
- The whole gate was not run (probe code only, behind `#[cfg(test)]` and an off-by-default feature); only the probe test and the 40/1001 digest were run.

## Questions for the host

1. V1 leaves the relays of aborted and failed apexes (`relay`, `relayFailed` 1): 176 to 285 of them on the ten longest limbs at 300, mostly after PA 6. Is that the V1 meant?
2. V2 keeps the relay's `aged` (the time the axis has grown, which its abortion hazard reads) and its count of ended relays (which keys its draws); only its time in the age restarts. Should a relay that starts its own time also start its own hazard?
3. PA 10 reads `relayEnded` 1 from the defaults (not the values file; `lifespan` 0, no axis drawn). Left at 1 under V1.
4. The renderer refuses V2's seed 1012 at 300 on the device's 256 MiB buffer limit; a V2-like rule would carry that to the product's own still.

## Tables, every tree, as `summarise.py` printed them
#### 1. The tree

| age | seed | variant | height m | spread m (across) | trunk at 1.3 m cm | year's leaf m2 | living apexes | living tips | kept phytomers | axes | wood m3 | grow s | settle s | digest |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 120 | 1001 | v0 | 27.4 | 27.8 (23.5) | 106.4 | 1,272 | 254,633 | 204,019 | 3,984,042 | 537,957 | 16.31 | 48.1 | 2.5 | 7168638765296541750 |
| 120 | 1001 | v1 | 27.2 | 26.1 (22.2) | 101.5 | 1,018 | 208,185 | 165,477 | 3,372,016 | 442,349 | 14.54 | 16.4 | 1.3 | 1997582477782154953 |
| 120 | 1001 | v2 | 27.3 | 30.7 (23.8) | 106.6 | 1,283 | 256,312 | 204,454 | 4,015,771 | 539,284 | 16.38 | 19.2 | 2.8 | 11910543347859596046 |
| 120 | 1007 | v0 | 28.4 | 36.6 (34.9) | 150.1 | 2,852 | 544,332 | 412,750 | 8,025,988 | 1,171,335 | 36.66 | 54.4 | 10.4 | 6805373927746425431 |
| 120 | 1007 | v1 | 28.2 | 36.1 (33.5) | 145.0 | 2,375 | 476,004 | 355,505 | 7,273,579 | 1,025,015 | 33.78 | 50.7 | 9.9 | 5968380472437163939 |
| 120 | 1007 | v2 | 28.3 | 36.8 (36.1) | 150.7 | 2,865 | 549,743 | 417,774 | 8,134,143 | 1,178,058 | 36.86 | 78.8 | 3.6 | 10838460427627651299 |
| 120 | 1012 | v0 | 25.9 | 33.7 (28.4) | 124.0 | 1,919 | 389,855 | 300,559 | 5,738,685 | 823,920 | 23.97 | 28.6 | 2.4 | 11547112986001974103 |
| 120 | 1012 | v1 | 25.6 | 33.1 (25.9) | 120.2 | 1,619 | 338,208 | 261,342 | 5,147,061 | 716,596 | 22.13 | 31.8 | 2.1 | 5142096449786908456 |
| 120 | 1012 | v2 | 25.9 | 38.9 (27.5) | 124.1 | 1,926 | 391,295 | 301,588 | 5,756,192 | 823,112 | 24.00 | 26.5 | 2.6 | 3500865562470123033 |
| 200 | 1001 | v0 | 36.5 | 43.1 (39.2) | 153.0 | 1,281 | 263,978 | 217,145 | 4,311,571 | 560,416 | 45.63 | 121.7 | 1.8 | 1000597859582458211 |
| 200 | 1001 | v1 | 37.0 | 39.8 (28.4) | 130.7 | 638 | 132,259 | 109,717 | 2,199,010 | 280,457 | 28.12 | 44.6 | 0.9 | 5947128992928230405 |
| 200 | 1001 | v2 | 36.6 | 43.0 (42.5) | 154.5 | 1,303 | 270,291 | 221,676 | 4,410,990 | 563,162 | 47.01 | 61.6 | 2.0 | 2345069555992027241 |
| 200 | 1007 | v0 | 36.5 | 56.7 (47.5) | 218.5 | 2,782 | 578,561 | 451,760 | 9,068,912 | 1,242,378 | 99.61 | 194.8 | 7.7 | 13900181411211334502 |
| 200 | 1007 | v1 | 38.4 | 52.1 (43.4) | 199.7 | 1,865 | 397,001 | 312,031 | 6,172,894 | 830,649 | 76.16 | 106.4 | 2.9 | 3553120882867418605 |
| 200 | 1007 | v2 | 37.4 | 63.4 (56.4) | 220.5 | 2,752 | 571,745 | 448,417 | 9,084,805 | 1,206,118 | 103.12 | 225.0 | 4.2 | 15265781524160068027 |
| 200 | 1012 | v0 | 39.0 | 55.0 (47.7) | 192.3 | 2,640 | 628,579 | 471,594 | 9,573,949 | 1,373,124 | 78.90 | 102.8 | 4.2 | 2490431496274231800 |
| 200 | 1012 | v1 | 37.9 | 51.9 (39.9) | 174.4 | 1,852 | 475,235 | 356,607 | 7,127,395 | 1,025,065 | 60.65 | 87.1 | 3.4 | 3344426292567894317 |
| 200 | 1012 | v2 | 38.3 | 57.9 (47.9) | 195.1 | 2,769 | 665,018 | 500,318 | 10,074,684 | 1,428,266 | 81.80 | 110.0 | 4.5 | 13110906208789409737 |
| 300 | 1001 | v0 | 35.8 | 43.4 (35.4) | 181.3 | 690 | 160,989 | 133,187 | 2,625,032 | 344,198 | 57.12 | 99.5 | 1.3 | 1393461799750813464 |
| 300 | 1001 | v1 | 36.6 | 38.3 (17.4) | 141.3 | 200 | 50,212 | 42,847 | 684,374 | 102,052 | 22.99 | 59.0 | 0.5 | 18440635827661535989 |
| 300 | 1001 | v2 | 35.0 | 63.9 (50.7) | 180.3 | 624 | 151,162 | 124,677 | 2,477,814 | 318,228 | 46.76 | 99.7 | 0.9 | 17581168057610496367 |
| 300 | 1007 | v0 | 38.3 | 54.6 (50.6) | 257.1 | 1,530 | 384,053 | 287,049 | 6,324,353 | 840,567 | 122.95 | 230.5 | 2.8 | 13802925100246544312 |
| 300 | 1007 | v1 | 38.1 | 50.8 (37.9) | 220.6 | 651 | 153,708 | 122,185 | 2,387,862 | 325,385 | 70.65 | 307.5 | 1.3 | 9932567032695986272 |
| 300 | 1007 | v2 | 40.5 | 69.2 (56.1) | 251.9 | 1,140 | 305,213 | 232,357 | 5,055,613 | 648,682 | 101.88 | 286.9 | 2.1 | 12089724307188498782 |
| 300 | 1012 | v0 | 37.8 | 59.3 (44.4) | 238.6 | 2,126 | 703,956 | 482,487 | 10,589,928 | 1,513,826 | 111.10 | 321.5 | 4.9 | 10825539840827174797 |
| 300 | 1012 | v1 | 38.7 | 54.8 (43.1) | 208.3 | 1,289 | 432,279 | 341,139 | 6,279,376 | 921,509 | 67.52 | 164.4 | 3.4 | 15128514602713547801 |
| 300 | 1012 | v2 | 39.3 | 76.9 (53.7) | 243.8 | 2,088 | 674,428 | 499,869 | 10,268,649 | 1,440,999 | 110.02 | 319.1 | 4.7 | 15115818872697936132 |

#### 2. Slenderness and the fit (OLD-OAK-LIMBS.md's: living runs, longest path to a living tip over basal diameter)

| age | seed | variant | runs >=10 cm living | slenderness median >=10 cm | exponent | intercept | R2 | order-1 >=5 cm living | slenderness median order 1 | exponent | R2 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 120 | 1001 | v0 | 43 | 101 | 0.54 | 1.60 | 0.53 | 19 | 97 | 0.54 | 0.71 |
| 120 | 1001 | v1 | 42 | 95 | 0.52 | 1.56 | 0.54 | 19 | 92 | 0.56 | 0.75 |
| 120 | 1001 | v2 | 42 | 102 | 0.52 | 1.59 | 0.55 | 19 | 97 | 0.55 | 0.73 |
| 120 | 1007 | v0 | 91 | 115 | 0.46 | 1.58 | 0.45 | 19 | 113 | 0.59 | 0.79 |
| 120 | 1007 | v1 | 86 | 110 | 0.47 | 1.58 | 0.45 | 19 | 110 | 0.62 | 0.81 |
| 120 | 1007 | v2 | 91 | 116 | 0.46 | 1.59 | 0.45 | 19 | 115 | 0.58 | 0.79 |
| 120 | 1012 | v0 | 53 | 103 | 0.54 | 1.60 | 0.53 | 29 | 104 | 0.58 | 0.72 |
| 120 | 1012 | v1 | 55 | 100 | 0.54 | 1.58 | 0.48 | 29 | 99 | 0.58 | 0.74 |
| 120 | 1012 | v2 | 53 | 106 | 0.54 | 1.60 | 0.53 | 27 | 108 | 0.53 | 0.71 |
| 200 | 1001 | v0 | 73 | 149 | 0.37 | 1.64 | 0.38 | 24 | 157 | 0.41 | 0.73 |
| 200 | 1001 | v1 | 32 | 100 | 0.52 | 1.63 | 0.50 | 15 | 131 | 0.60 | 0.58 |
| 200 | 1001 | v2 | 80 | 148 | 0.44 | 1.70 | 0.38 | 22 | 153 | 0.38 | 0.64 |
| 200 | 1007 | v0 | 162 | 167 | 0.37 | 1.65 | 0.27 | 22 | 153 | 0.45 | 0.69 |
| 200 | 1007 | v1 | 85 | 84 | 0.49 | 1.61 | 0.55 | 15 | 65 | 0.62 | 0.92 |
| 200 | 1007 | v2 | 161 | 164 | 0.39 | 1.68 | 0.32 | 22 | 159 | 0.47 | 0.75 |
| 200 | 1012 | v0 | 127 | 139 | 0.38 | 1.59 | 0.21 | 15 | 125 | 0.51 | 0.51 |
| 200 | 1012 | v1 | 84 | 92 | 0.51 | 1.58 | 0.32 | 16 | 66 | 0.69 | 0.76 |
| 200 | 1012 | v2 | 133 | 142 | 0.40 | 1.62 | 0.20 | 24 | 160 | 0.50 | 0.50 |
| 300 | 1001 | v0 | 63 | 178 | 0.42 | 1.75 | 0.25 | 7 | 181 | 0.06 | 0.20 |
| 300 | 1001 | v1 | 11 | 58 | 0.71 | 1.61 | 0.90 | 2 | 48 | [none] | [none] |
| 300 | 1001 | v2 | 56 | 174 | 0.34 | 1.67 | 0.20 | 2 | 47 | [none] | [none] |
| 300 | 1007 | v0 | 124 | 176 | 0.39 | 1.71 | 0.23 | 15 | 74 | 0.52 | 0.56 |
| 300 | 1007 | v1 | 50 | 80 | 0.67 | 1.71 | 0.55 | 5 | 54 | 0.95 | 0.81 |
| 300 | 1007 | v2 | 96 | 147 | 0.43 | 1.72 | 0.29 | 14 | 64 | 0.20 | 0.33 |
| 300 | 1012 | v0 | 103 | 142 | 0.48 | 1.70 | 0.18 | 5 | 51 | 0.87 | 0.94 |
| 300 | 1012 | v1 | 68 | 64 | 0.73 | 1.65 | 0.47 | 3 | 47 | 1.77 | 0.99 |
| 300 | 1012 | v2 | 110 | 131 | 0.42 | 1.64 | 0.19 | 5 | 44 | 0.81 | 0.94 |

#### 3. The limb paths: the ten longest limbs (LIMB-PATHS.md's measures)

Turning is summed over the ten paths and divided by their summed length; relays per limb is the median and range over the ten; persistence is the median of the ten 3D lengths (an unreached length at its bound). The last column is LIMB-PATHS.md's glance figure, over every limb of 10 cm basal or more.

| age | seed | variant | path m, ten (median) | deg/m, ten | share of turning at relay joins | relays per limb, median (min-max) | persistence 3D m, median | deg/m over runs >=10 cm (n) |
|---|---|---|---|---|---|---|---|---|
| 120 | 1001 | v0 | 21.4 | 43.4 | 25.9% | 12 (2-49) | 8.55 | 46.4 (43) |
| 120 | 1001 | v1 | 19.1 | 31.2 | 8.6% | 6 (2-14) | 4.85 | 31.2 (42) |
| 120 | 1001 | v2 | 21.9 | 23.3 | 14.0% | 10 (2-14) | 9.60 | 19.1 (42) |
| 120 | 1007 | v0 | 27.5 | 26.1 | 5.4% | 6 (0-10) | 5.20 | 34.1 (91) |
| 120 | 1007 | v1 | 27.4 | 26.5 | 4.9% | 5 (2-9) | 5.60 | 27.0 (86) |
| 120 | 1007 | v2 | 27.5 | 26.5 | 4.6% | 5 (0-9) | 5.35 | 21.6 (91) |
| 120 | 1012 | v0 | 24.8 | 32.7 | 5.0% | 5 (4-9) | 4.80 | 41.5 (53) |
| 120 | 1012 | v1 | 22.8 | 33.2 | 4.1% | 4 (3-7) | 5.10 | 31.5 (55) |
| 120 | 1012 | v2 | 25.0 | 31.3 | 4.4% | 5 (4-7) | 5.65 | 24.6 (53) |
| 200 | 1001 | v0 | 34.6 | 94.3 | 37.4% | 115 (16-129) | 3.25 | 100.8 (73) |
| 200 | 1001 | v1 | 26.5 | 28.9 | 18.9% | 12 (3-30) | 9.35 | 43.3 (32) |
| 200 | 1001 | v2 | 35.1 | 17.0 | 20.9% | 18 (12-24) | 12.95 | 19.1 (80) |
| 200 | 1007 | v0 | 42.4 | 49.5 | 28.7% | 50 (36-86) | 7.00 | 83.2 (162) |
| 200 | 1007 | v1 | 39.0 | 25.7 | 15.1% | 15 (5-25) | 7.90 | 32.7 (85) |
| 200 | 1007 | v2 | 43.5 | 17.3 | 17.8% | 18 (14-20) | 18.15 | 18.2 (161) |
| 200 | 1012 | v0 | 38.6 | 44.2 | 30.4% | 26 (18-114) | 7.15 | 74.6 (127) |
| 200 | 1012 | v1 | 32.3 | 27.1 | 18.1% | 18 (5-29) | 11.60 | 32.3 (84) |
| 200 | 1012 | v2 | 39.2 | 18.9 | 16.6% | 16 (8-26) | 7.95 | 19.5 (133) |
| 300 | 1001 | v0 | 46.9 | 132.2 | 42.8% | 206 (111-229) | 1.55 | 145.9 (63) |
| 300 | 1001 | v1 | 16.2 | 41.3 | 21.1% | 14 (8-41) | 8.05 | 34.2 (11) |
| 300 | 1001 | v2 | 40.2 | 19.1 | 24.1% | 25 (17-41) | 20.00 | 22.0 (56) |
| 300 | 1007 | v0 | 52.4 | 90.1 | 38.1% | 140 (16-233) | 3.00 | 129.5 (124) |
| 300 | 1007 | v1 | 46.7 | 31.2 | 26.5% | 32 (16-37) | 11.70 | 34.8 (50) |
| 300 | 1007 | v2 | 48.7 | 26.7 | 22.4% | 29 (17-34) | 9.20 | 25.0 (96) |
| 300 | 1012 | v0 | 55.9 | 64.8 | 33.0% | 76 (8-179) | 3.70 | 95.5 (103) |
| 300 | 1012 | v1 | 44.5 | 29.7 | 16.5% | 18 (5-34) | 7.75 | 33.3 (68) |
| 300 | 1012 | v2 | 49.9 | 24.7 | 17.2% | 20 (13-39) | 6.40 | 26.4 (110) |

#### 4. Path added and tip reach by 50 years, the ten longest limbs (sum of path added in the block m / median reach at its end m; final positions)


120 years

| seed | variant | y1-50 | y51-100 |
|---|---|---|---|
| 1001 | v0 | 60.8 / 3.3 | 107.9 / 8.5 |
| 1001 | v1 | 55.9 / 3.3 | 99.8 / 7.8 |
| 1001 | v2 | 60.8 / 3.4 | 105.1 / 8.5 |
| 1007 | v0 | 56.6 / 2.9 | 159.9 / 11.0 |
| 1007 | v1 | 59.8 / 2.9 | 161.3 / 11.1 |
| 1007 | v2 | 56.3 / 3.0 | 161.7 / 11.0 |
| 1012 | v0 | 55.6 / 2.6 | 123.3 / 7.6 |
| 1012 | v1 | 55.1 / 2.5 | 120.5 / 7.7 |
| 1012 | v2 | 54.8 / 2.6 | 122.7 / 8.0 |

200 years

| seed | variant | y1-50 | y51-100 | y101-150 | y151-200 |
|---|---|---|---|---|---|
| 1001 | v0 | 47.0 / 3.1 | 107.5 / 8.0 | 106.1 / 10.3 | 94.4 / 11.4 |
| 1001 | v1 | 20.7 / 0.0 | 55.7 / 2.1 | 103.9 / 6.2 | 94.2 / 7.1 |
| 1001 | v2 | 51.0 / 3.2 | 109.1 / 7.6 | 104.4 / 13.1 | 94.9 / 15.1 |
| 1007 | v0 | 43.1 / 2.3 | 134.5 / 9.0 | 128.5 / 18.0 | 123.1 / 22.1 |
| 1007 | v1 | 48.5 / 1.9 | 117.7 / 5.3 | 115.0 / 11.0 | 117.3 / 19.3 |
| 1007 | v2 | 61.6 / 3.0 | 133.7 / 11.8 | 126.0 / 19.7 | 118.7 / 26.1 |
| 1012 | v0 | 39.2 / 2.1 | 110.2 / 8.0 | 119.6 / 9.2 | 121.7 / 8.7 |
| 1012 | v1 | 31.1 / 1.1 | 90.1 / 7.4 | 120.3 / 9.3 | 112.8 / 11.2 |
| 1012 | v2 | 47.4 / 2.4 | 109.6 / 8.7 | 122.0 / 12.6 | 123.4 / 12.9 |

300 years

| seed | variant | y1-50 | y51-100 | y101-150 | y151-200 | y201-250 | y251-300 |
|---|---|---|---|---|---|---|---|
| 1001 | v0 | 50.3 / 3.1 | 91.0 / 7.1 | 86.4 / 9.5 | 84.8 / 11.8 | 79.1 / 8.9 | 84.7 / 7.1 |
| 1001 | v1 | 12.3 / 0.0 | 17.7 / 0.0 | 27.6 / 0.0 | 35.5 / 2.7 | 45.1 / 4.4 | 71.3 / 7.0 |
| 1001 | v2 | 29.6 / 1.5 | 73.0 / 7.0 | 79.1 / 11.8 | 78.8 / 17.7 | 73.6 / 20.1 | 82.4 / 22.3 |
| 1007 | v0 | 55.9 / 3.5 | 101.0 / 8.5 | 88.7 / 13.2 | 90.1 / 16.8 | 93.7 / 18.1 | 103.6 / 20.0 |
| 1007 | v1 | 34.3 / 1.2 | 65.5 / 4.4 | 80.5 / 8.9 | 85.8 / 11.9 | 85.3 / 15.5 | 96.5 / 19.6 |
| 1007 | v2 | 41.2 / 2.2 | 93.4 / 6.8 | 85.9 / 14.0 | 82.7 / 18.3 | 81.0 / 19.6 | 101.7 / 19.3 |
| 1012 | v0 | 39.0 / 2.6 | 81.9 / 6.8 | 96.9 / 8.8 | 106.7 / 12.8 | 106.4 / 13.6 | 138.3 / 16.5 |
| 1012 | v1 | 18.5 / 0.0 | 50.9 / 1.0 | 56.4 / 4.4 | 101.3 / 11.4 | 104.7 / 16.2 | 137.2 / 22.9 |
| 1012 | v2 | 36.4 / 1.7 | 75.1 / 6.2 | 80.9 / 10.1 | 86.4 / 16.2 | 103.4 / 22.6 | 123.2 / 23.1 |

#### 5. The ten longest limbs, every tree (path to the farthest living tip, its reach, basal diameter, tortuosity of the run's own path as OLD-OAK-LIMBS.md, and of the limb path base to tip)


v0, 120 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 50.9 | 26.8 | 10.7 | 53 | 1.10 | 1.08 | 14 | 16.9 |
| 120 | 1 | 53.0 | 24.8 | 13.8 | 47 | 1.09 | 1.48 | 7 | 29.4 |
| 779 | 2 | 22.5 | 23.6 | 13.3 | 105 | 1.28 | 1.49 | 6 | 29.0 |
| 1494 | 2 | 19.9 | 22.6 | 7.3 | 114 | 1.36 | 1.66 | 10 | 29.4 |
| 693 | 2 | 19.2 | 21.6 | 11.1 | 113 | 1.21 | 1.21 | 46 | 63.6 |
| 7735 | 2 | 19.0 | 21.1 | 14.5 | 111 | 1.18 | 1.18 | 11 | 25.9 |
| 113 | 1 | 45.7 | 18.9 | 10.7 | 41 | 1.10 | 1.16 | 39 | 59.2 |
| 1100 | 1 | 17.4 | 18.5 | 12.1 | 106 | 1.31 | 1.44 | 2 | 40.7 |
| 278 | 1 | 18.4 | 18.5 | 4.1 | 100 | 1.28 | 1.28 | 49 | 83.4 |
| 381 | 1 | 18.5 | 17.5 | 6.8 | 94 | 1.27 | 1.27 | 46 | 81.4 |

v1, 120 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 49.6 | 26.5 | 10.5 | 53 | 1.10 | 1.08 | 14 | 17.0 |
| 120 | 1 | 49.2 | 23.5 | 12.5 | 48 | 1.09 | 1.62 | 5 | 32.6 |
| 779 | 2 | 19.5 | 22.3 | 12.0 | 114 | 1.02 | 1.64 | 4 | 32.4 |
| 693 | 2 | 16.2 | 20.6 | 1.9 | 127 | 1.10 | 1.65 | 9 | 32.2 |
| 7694 | 2 | 16.9 | 19.5 | 12.1 | 115 | 1.03 | 1.41 | 9 | 27.0 |
| 113 | 1 | 43.7 | 18.6 | 11.1 | 43 | 1.10 | 1.14 | 7 | 27.0 |
| 1101 | 1 | 16.7 | 18.3 | 11.9 | 109 | 1.04 | 1.43 | 2 | 41.0 |
| 1495 | 2 | 18.9 | 18.2 | 8.1 | 96 | 1.09 | 1.68 | 6 | 35.4 |
| 34058 | 2 | 14.4 | 17.2 | 9.8 | 119 | 1.05 | 1.75 | 3 | 36.9 |
| 381 | 1 | 17.6 | 17.1 | 10.1 | 97 | 1.06 | 1.44 | 5 | 37.6 |

v2, 120 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 51.2 | 26.7 | 10.7 | 52 | 1.10 | 1.08 | 14 | 16.9 |
| 120 | 1 | 53.1 | 25.1 | 16.6 | 47 | 1.09 | 1.29 | 6 | 25.1 |
| 779 | 2 | 23.6 | 23.9 | 16.3 | 101 | 1.03 | 1.28 | 5 | 24.5 |
| 1494 | 2 | 20.7 | 23.1 | 12.9 | 112 | 1.29 | 1.66 | 5 | 28.6 |
| 693 | 2 | 19.9 | 22.9 | 5.8 | 115 | 1.25 | 1.35 | 9 | 24.7 |
| 8293 | 2 | 18.3 | 21.0 | 14.4 | 115 | 1.10 | 1.17 | 11 | 26.0 |
| 278 | 1 | 18.9 | 19.7 | 5.2 | 104 | 1.22 | 1.22 | 12 | 16.4 |
| 113 | 1 | 45.9 | 18.8 | 11.6 | 41 | 1.10 | 1.04 | 10 | 16.2 |
| 1100 | 1 | 18.0 | 18.5 | 12.1 | 103 | 1.04 | 1.44 | 2 | 40.8 |
| 381 | 1 | 18.6 | 17.8 | 7.6 | 96 | 1.20 | 1.20 | 13 | 13.7 |

v0, 120 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 456 | 1 | 86.4 | 36.1 | 5.3 | 42 | 1.09 | 5.17 | 3 | 24.1 |
| 3900 | 2 | 12.8 | 32.8 | 4.4 | 257 | 1.21 | 3.92 | 2 | 24.1 |
| 165 | 1 | 55.7 | 31.8 | 16.6 | 57 | 1.19 | 1.78 | 7 | 28.8 |
| 773 | 2 | 25.1 | 31.4 | 16.5 | 125 | 1.45 | 1.78 | 7 | 28.0 |
| 1481 | 1 | 34.8 | 27.7 | 12.4 | 80 | 1.06 | 1.37 | 9 | 23.4 |
| 322 | 1 | 37.0 | 27.2 | 9.1 | 74 | 1.10 | 2.10 | 9 | 29.2 |
| 158 | 1 | 57.6 | 27.0 | 18.8 | 47 | 1.09 | 1.17 | 10 | 22.0 |
| 13325 | 2 | 56.9 | 26.8 | 13.4 | 47 | 1.09 | 1.68 | 4 | 31.7 |
| 21525 | 3 | 5.0 | 26.3 | 1.8 | 524 | 1.00 | 2.44 | 0 | 25.0 |
| 3994 | 2 | 45.1 | 25.9 | 9.5 | 57 | 1.25 | 2.68 | 2 | 24.9 |

v1, 120 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 456 | 1 | 84.4 | 35.4 | 6.8 | 42 | 1.09 | 4.34 | 3 | 25.3 |
| 3874 | 2 | 12.7 | 32.1 | 6.4 | 253 | 1.09 | 3.36 | 2 | 25.4 |
| 165 | 1 | 52.3 | 30.7 | 16.8 | 59 | 1.19 | 1.65 | 7 | 29.4 |
| 773 | 2 | 22.4 | 30.2 | 16.7 | 135 | 1.03 | 1.65 | 7 | 28.6 |
| 322 | 1 | 35.5 | 27.4 | 10.3 | 77 | 1.15 | 2.14 | 9 | 29.2 |
| 158 | 1 | 54.9 | 27.4 | 14.2 | 50 | 1.08 | 1.68 | 6 | 22.7 |
| 3968 | 2 | 44.7 | 26.5 | 11.3 | 59 | 1.25 | 2.26 | 2 | 24.3 |
| 13314 | 2 | 56.3 | 26.4 | 13.4 | 47 | 1.09 | 1.61 | 4 | 31.9 |
| 7473 | 3 | 20.0 | 26.3 | 11.5 | 131 | 1.07 | 2.22 | 2 | 23.2 |
| 1481 | 1 | 31.6 | 26.2 | 9.8 | 83 | 1.06 | 1.30 | 9 | 24.6 |

v2, 120 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 456 | 1 | 86.0 | 35.7 | 6.2 | 42 | 1.09 | 4.63 | 3 | 25.0 |
| 3894 | 2 | 12.8 | 32.4 | 5.7 | 254 | 1.09 | 3.54 | 2 | 25.1 |
| 165 | 1 | 57.0 | 31.7 | 18.1 | 56 | 1.19 | 1.63 | 7 | 29.0 |
| 773 | 2 | 26.1 | 31.3 | 18.0 | 120 | 1.07 | 1.63 | 7 | 28.2 |
| 1481 | 1 | 34.2 | 27.6 | 12.4 | 81 | 1.06 | 1.38 | 9 | 23.5 |
| 158 | 1 | 58.2 | 27.4 | 15.2 | 47 | 1.09 | 1.58 | 6 | 22.4 |
| 322 | 1 | 37.6 | 27.2 | 9.0 | 72 | 1.10 | 2.09 | 9 | 29.1 |
| 13362 | 2 | 56.6 | 26.6 | 13.3 | 47 | 1.09 | 1.66 | 4 | 31.9 |
| 3988 | 2 | 43.9 | 26.0 | 9.9 | 59 | 1.25 | 2.55 | 2 | 24.5 |
| 21794 | 3 | 5.0 | 25.8 | 2.8 | 516 | 1.00 | 2.32 | 0 | 26.2 |

v0, 120 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 81.8 | 30.3 | 13.2 | 37 | 1.11 | 1.71 | 7 | 29.8 |
| 316 | 1 | 63.1 | 27.0 | 14.4 | 43 | 1.21 | 1.88 | 7 | 37.4 |
| 2470 | 2 | 25.1 | 25.9 | 13.9 | 103 | 1.23 | 1.86 | 6 | 36.6 |
| 7135 | 2 | 58.6 | 25.7 | 12.0 | 44 | 1.10 | 1.78 | 5 | 32.6 |
| 1090 | 2 | 23.8 | 25.1 | 7.3 | 105 | 1.49 | 1.81 | 9 | 32.0 |
| 708 | 2 | 20.4 | 24.5 | 11.2 | 120 | 1.20 | 1.40 | 4 | 23.8 |
| 1782 | 2 | 21.1 | 22.8 | 2.7 | 108 | 1.20 | 1.85 | 5 | 26.1 |
| 8746 | 2 | 20.0 | 22.2 | 10.4 | 111 | 1.33 | 2.00 | 4 | 33.7 |
| 22155 | 3 | 19.7 | 22.0 | 10.8 | 112 | 1.20 | 1.83 | 4 | 34.1 |
| 2481 | 2 | 17.4 | 21.9 | 10.9 | 126 | 1.22 | 1.81 | 4 | 42.0 |

v1, 120 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 79.6 | 29.8 | 13.2 | 37 | 1.11 | 1.66 | 7 | 30.0 |
| 316 | 1 | 58.6 | 26.7 | 14.2 | 46 | 1.20 | 1.88 | 7 | 37.7 |
| 2477 | 2 | 23.1 | 25.7 | 13.8 | 111 | 1.06 | 1.87 | 6 | 36.9 |
| 7102 | 2 | 58.2 | 25.3 | 11.9 | 43 | 1.10 | 1.73 | 5 | 33.0 |
| 708 | 2 | 18.2 | 23.3 | 11.1 | 128 | 1.03 | 1.31 | 4 | 24.2 |
| 8712 | 2 | 17.7 | 22.2 | 10.5 | 126 | 1.06 | 1.99 | 4 | 33.7 |
| 21992 | 3 | 19.6 | 21.6 | 10.6 | 110 | 1.08 | 1.79 | 4 | 34.5 |
| 2488 | 2 | 15.1 | 21.5 | 10.8 | 143 | 1.14 | 1.78 | 4 | 42.2 |
| 1788 | 2 | 17.2 | 21.5 | 9.9 | 125 | 1.03 | 1.53 | 5 | 27.5 |
| 2337 | 2 | 17.3 | 20.6 | 5.0 | 119 | 1.16 | 2.28 | 3 | 32.8 |

v2, 120 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 82.0 | 30.1 | 13.2 | 37 | 1.11 | 1.70 | 7 | 29.9 |
| 316 | 1 | 63.4 | 27.1 | 18.8 | 43 | 1.21 | 1.26 | 5 | 28.0 |
| 1090 | 2 | 24.3 | 26.5 | 18.6 | 109 | 1.23 | 1.25 | 5 | 27.2 |
| 2470 | 2 | 24.3 | 25.8 | 13.9 | 106 | 1.28 | 1.86 | 6 | 36.7 |
| 7167 | 2 | 58.2 | 25.6 | 12.0 | 44 | 1.11 | 1.77 | 5 | 32.8 |
| 708 | 2 | 21.1 | 24.5 | 11.2 | 116 | 1.12 | 1.39 | 4 | 23.9 |
| 1782 | 2 | 21.4 | 22.9 | 11.1 | 107 | 1.08 | 1.26 | 5 | 26.7 |
| 8823 | 2 | 20.7 | 21.9 | 10.4 | 106 | 1.10 | 1.97 | 4 | 34.0 |
| 22911 | 3 | 19.6 | 21.9 | 10.8 | 112 | 1.16 | 1.82 | 4 | 34.3 |
| 2481 | 2 | 19.1 | 21.7 | 10.8 | 114 | 1.18 | 1.81 | 4 | 42.2 |

v0, 200 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 120 | 1 | 86.6 | 41.2 | 11.6 | 48 | 1.09 | 1.45 | 127 | 96.7 |
| 168 | 1 | 66.9 | 40.9 | 12.2 | 61 | 1.10 | 1.43 | 16 | 27.4 |
| 597 | 2 | 23.9 | 39.6 | 11.1 | 165 | 1.48 | 1.48 | 126 | 99.5 |
| 653 | 2 | 24.8 | 37.7 | 13.0 | 152 | 1.45 | 1.45 | 125 | 105.2 |
| 3329 | 2 | 23.0 | 37.0 | 7.4 | 161 | 1.33 | 1.33 | 124 | 104.6 |
| 269 | 1 | 21.7 | 32.2 | 2.7 | 148 | 1.74 | 1.74 | 129 | 126.5 |
| 8336 | 2 | 19.2 | 32.0 | 10.2 | 167 | 1.45 | 1.45 | 101 | 99.9 |
| 113 | 1 | 68.7 | 31.9 | 16.0 | 46 | 1.24 | 1.38 | 80 | 91.4 |
| 4862 | 1 | 18.6 | 31.4 | 10.5 | 169 | 1.46 | 1.46 | 105 | 101.3 |
| 8720 | 2 | 19.1 | 31.1 | 12.3 | 163 | 1.59 | 1.59 | 106 | 103.5 |

v1, 200 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 59.4 | 40.4 | 1.8 | 68 | 1.12 | 3.05 | 14 | 35.5 |
| 120 | 1 | 69.7 | 36.2 | 7.0 | 52 | 1.09 | 1.13 | 30 | 20.8 |
| 113 | 1 | 59.3 | 27.1 | 12.3 | 46 | 1.25 | 1.28 | 28 | 21.8 |
| 6479 | 2 | 37.1 | 26.9 | 4.4 | 72 | 1.07 | 1.13 | 21 | 18.5 |
| 34502 | 1 | 36.2 | 26.7 | 9.4 | 74 | 1.11 | 1.36 | 11 | 17.4 |
| 4050 | 2 | 35.8 | 26.3 | 6.2 | 74 | 1.08 | 4.19 | 6 | 44.4 |
| 5498 | 3 | 14.6 | 24.7 | 5.1 | 169 | 1.09 | 4.63 | 3 | 45.7 |
| 9414 | 3 | 11.5 | 22.4 | 7.1 | 195 | 1.04 | 2.98 | 4 | 47.3 |
| 89025 | 2 | 27.7 | 22.0 | 10.7 | 79 | 1.28 | 1.29 | 8 | 15.3 |
| 13195 | 2 | 33.9 | 21.8 | 13.8 | 64 | 1.10 | 1.10 | 16 | 22.9 |

v2, 200 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 68.0 | 40.9 | 14.7 | 60 | 1.10 | 1.61 | 13 | 26.6 |
| 120 | 1 | 86.9 | 40.6 | 5.9 | 47 | 1.09 | 1.39 | 22 | 19.4 |
| 589 | 2 | 21.7 | 38.9 | 6.4 | 179 | 1.37 | 1.40 | 21 | 19.1 |
| 645 | 2 | 26.5 | 38.9 | 15.6 | 147 | 1.19 | 1.62 | 17 | 22.1 |
| 3618 | 2 | 22.5 | 35.2 | 17.9 | 157 | 1.14 | 1.14 | 24 | 16.5 |
| 1288 | 2 | 22.8 | 35.1 | 2.0 | 154 | 1.34 | 1.34 | 15 | 11.5 |
| 896 | 1 | 22.8 | 33.3 | 20.8 | 146 | 1.11 | 1.11 | 12 | 12.1 |
| 10291 | 2 | 19.5 | 33.0 | 20.8 | 169 | 1.04 | 1.04 | 20 | 11.9 |
| 113 | 1 | 70.4 | 32.1 | 14.5 | 46 | 1.24 | 1.10 | 17 | 15.9 |
| 5189 | 1 | 17.8 | 31.5 | 19.7 | 177 | 1.07 | 1.07 | 19 | 10.2 |

v0, 200 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 116.6 | 49.5 | 24.0 | 42 | 1.16 | 1.51 | 52 | 45.2 |
| 110 | 1 | 78.1 | 47.6 | 31.7 | 61 | 1.08 | 1.34 | 50 | 47.4 |
| 7405 | 2 | 78.6 | 44.0 | 22.8 | 56 | 1.09 | 1.50 | 50 | 48.4 |
| 2739 | 2 | 61.9 | 43.3 | 23.6 | 70 | 1.20 | 1.65 | 36 | 37.5 |
| 7763 | 1 | 81.4 | 42.7 | 18.7 | 53 | 1.17 | 1.48 | 38 | 33.1 |
| 10399 | 3 | 70.6 | 42.0 | 21.3 | 59 | 1.03 | 1.54 | 50 | 49.3 |
| 1235 | 1 | 42.4 | 41.7 | 11.8 | 98 | 1.06 | 1.88 | 86 | 74.4 |
| 12083 | 2 | 21.3 | 40.2 | 28.4 | 188 | 1.47 | 1.33 | 45 | 51.6 |
| 8230 | 2 | 22.1 | 39.2 | 13.1 | 178 | 1.68 | 1.82 | 84 | 76.8 |
| 11026 | 2 | 59.6 | 39.1 | 17.6 | 66 | 1.13 | 1.51 | 38 | 34.2 |

v1, 200 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 107.7 | 47.4 | 22.2 | 44 | 1.15 | 1.57 | 9 | 26.7 |
| 110 | 1 | 63.3 | 43.8 | 23.5 | 69 | 1.08 | 1.14 | 25 | 19.7 |
| 3686 | 2 | 76.8 | 41.9 | 19.5 | 55 | 1.09 | 1.64 | 7 | 27.6 |
| 4083 | 1 | 72.3 | 41.9 | 12.9 | 58 | 1.18 | 1.75 | 15 | 30.3 |
| 5240 | 3 | 67.9 | 39.9 | 20.4 | 59 | 1.06 | 1.57 | 7 | 27.6 |
| 5925 | 2 | 55.7 | 38.2 | 13.6 | 69 | 1.13 | 1.76 | 15 | 31.2 |
| 319 | 1 | 61.5 | 37.2 | 2.2 | 60 | 1.13 | 1.34 | 24 | 23.3 |
| 117 | 1 | 73.8 | 37.1 | 5.7 | 50 | 1.17 | 1.38 | 17 | 19.6 |
| 274 | 1 | 67.1 | 36.4 | 19.0 | 54 | 1.14 | 1.26 | 16 | 22.6 |
| 12207 | 4 | 50.9 | 34.6 | 21.0 | 68 | 1.09 | 1.48 | 5 | 28.9 |

v2, 200 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 118.2 | 48.6 | 26.8 | 41 | 1.15 | 1.29 | 16 | 14.6 |
| 110 | 1 | 82.2 | 46.2 | 26.9 | 56 | 1.08 | 1.53 | 14 | 24.7 |
| 117 | 1 | 80.0 | 44.8 | 14.7 | 56 | 1.18 | 1.57 | 19 | 17.0 |
| 678 | 2 | 30.3 | 44.3 | 14.6 | 146 | 1.15 | 1.58 | 19 | 16.3 |
| 1336 | 1 | 44.5 | 43.9 | 21.6 | 99 | 1.05 | 1.34 | 20 | 13.1 |
| 8763 | 2 | 79.8 | 43.1 | 25.6 | 54 | 1.10 | 1.26 | 14 | 13.9 |
| 9075 | 1 | 78.9 | 42.8 | 28.3 | 54 | 1.17 | 1.16 | 19 | 15.2 |
| 1199 | 2 | 27.0 | 42.8 | 30.3 | 158 | 1.11 | 1.09 | 17 | 15.6 |
| 3103 | 2 | 62.8 | 42.0 | 26.6 | 67 | 1.21 | 1.28 | 19 | 30.8 |
| 9541 | 2 | 21.9 | 41.4 | 23.3 | 190 | 1.26 | 1.26 | 18 | 11.7 |

v0, 200 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 126.8 | 49.8 | 4.2 | 39 | 1.11 | 1.74 | 21 | 20.7 |
| 4755 | 2 | 94.0 | 45.0 | 3.4 | 48 | 1.03 | 1.82 | 19 | 21.0 |
| 316 | 1 | 97.8 | 44.0 | 10.8 | 45 | 1.21 | 1.51 | 22 | 25.9 |
| 1481 | 2 | 24.7 | 40.6 | 3.3 | 164 | 1.46 | 1.46 | 114 | 90.1 |
| 924 | 2 | 28.4 | 38.6 | 13.3 | 136 | 1.92 | 2.21 | 70 | 74.8 |
| 10183 | 3 | 55.9 | 38.5 | 6.6 | 69 | 1.09 | 1.85 | 18 | 22.7 |
| 8241 | 3 | 21.1 | 34.7 | 11.2 | 164 | 1.57 | 1.54 | 51 | 57.8 |
| 112 | 1 | 77.2 | 33.4 | 17.8 | 43 | 1.54 | 1.21 | 27 | 24.3 |
| 7439 | 2 | 20.5 | 33.0 | 5.6 | 162 | 1.50 | 3.14 | 26 | 48.2 |
| 8206 | 3 | 20.3 | 32.9 | 18.8 | 162 | 1.80 | 1.56 | 63 | 70.4 |

v1, 200 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 112.6 | 48.6 | 5.3 | 43 | 1.11 | 1.63 | 20 | 20.9 |
| 1950 | 2 | 88.8 | 43.8 | 3.8 | 49 | 1.03 | 1.70 | 18 | 21.2 |
| 316 | 1 | 89.8 | 43.0 | 10.4 | 48 | 1.21 | 1.50 | 22 | 26.1 |
| 4809 | 3 | 56.4 | 37.3 | 6.0 | 66 | 1.08 | 1.72 | 17 | 23.0 |
| 112 | 1 | 69.5 | 33.0 | 17.5 | 47 | 1.56 | 1.21 | 29 | 24.5 |
| 2264 | 2 | 17.9 | 31.7 | 17.9 | 177 | 1.06 | 1.75 | 6 | 38.8 |
| 9046 | 3 | 43.7 | 30.9 | 16.6 | 71 | 1.45 | 1.20 | 23 | 24.9 |
| 20091 | 4 | 30.1 | 30.6 | 14.3 | 102 | 1.30 | 1.79 | 5 | 29.4 |
| 37109 | 4 | 24.5 | 27.9 | 12.1 | 114 | 1.22 | 1.41 | 11 | 21.7 |
| 3451 | 3 | 16.3 | 27.5 | 8.7 | 168 | 1.04 | 2.73 | 5 | 49.9 |

v2, 200 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 128.8 | 48.7 | 17.0 | 38 | 1.11 | 1.54 | 13 | 21.2 |
| 4889 | 2 | 95.9 | 43.9 | 14.8 | 46 | 1.07 | 1.61 | 11 | 21.6 |
| 316 | 1 | 98.5 | 43.6 | 20.7 | 44 | 1.21 | 1.18 | 25 | 19.8 |
| 2056 | 2 | 26.9 | 40.8 | 5.5 | 151 | 1.51 | 1.51 | 22 | 16.1 |
| 2067 | 2 | 21.9 | 39.3 | 6.8 | 180 | 1.32 | 1.32 | 26 | 14.3 |
| 923 | 2 | 28.4 | 39.1 | 7.9 | 137 | 1.57 | 1.57 | 20 | 12.9 |
| 5980 | 2 | 25.2 | 38.4 | 26.2 | 152 | 1.07 | 1.07 | 20 | 11.3 |
| 11444 | 3 | 53.2 | 37.4 | 11.0 | 70 | 1.08 | 1.76 | 10 | 23.5 |
| 7866 | 2 | 20.6 | 35.8 | 26.1 | 174 | 1.25 | 1.19 | 8 | 25.2 |
| 15240 | 4 | 19.5 | 35.3 | 9.5 | 181 | 1.14 | 1.81 | 10 | 22.9 |

v0, 300 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 168 | 1 | 69.3 | 53.9 | 15.9 | 78 | 1.04 | 2.03 | 190 | 114.1 |
| 120 | 1 | 104.1 | 53.5 | 4.1 | 51 | 1.09 | 2.43 | 117 | 86.6 |
| 259 | 1 | 23.7 | 50.6 | 1.1 | 213 | 1.71 | 1.71 | 229 | 143.2 |
| 5016 | 2 | 22.7 | 48.2 | 3.3 | 212 | 1.65 | 2.83 | 111 | 92.5 |
| 1063 | 2 | 26.6 | 47.3 | 12.5 | 178 | 2.03 | 2.03 | 220 | 149.5 |
| 333 | 1 | 19.5 | 46.6 | 3.8 | 238 | 1.60 | 1.60 | 228 | 154.5 |
| 362 | 1 | 24.1 | 45.2 | 7.3 | 187 | 1.94 | 1.94 | 226 | 157.1 |
| 113 | 1 | 101.4 | 44.7 | 20.9 | 44 | 1.23 | 1.55 | 195 | 137.5 |
| 3717 | 2 | 25.9 | 44.0 | 14.5 | 170 | 2.29 | 2.29 | 185 | 135.3 |
| 671 | 1 | 23.4 | 42.3 | 6.8 | 181 | 2.15 | 2.15 | 217 | 165.6 |

v1, 300 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 113 | 1 | 77.8 | 45.3 | 8.6 | 58 | 1.30 | 1.40 | 41 | 23.4 |
| 1565 | 2 | 51.8 | 30.0 | 8.9 | 58 | 1.33 | 1.32 | 26 | 24.3 |
| 120 | 1 | 74.3 | 28.2 | 9.9 | 38 | 1.08 | 1.26 | 30 | 60.0 |
| 4037 | 3 | 37.5 | 21.5 | 6.8 | 57 | 1.09 | 1.23 | 16 | 25.3 |
| 1245 | 2 | 44.2 | 16.7 | 8.7 | 38 | 1.10 | 1.23 | 18 | 84.3 |
| 9060 | 4 | 30.9 | 15.7 | 5.8 | 51 | 1.17 | 1.16 | 11 | 26.6 |
| 3537 | 2 | 9.6 | 15.3 | 7.1 | 160 | 1.11 | 1.83 | 8 | 78.1 |
| 13744 | 5 | 24.9 | 14.1 | 6.2 | 56 | 1.07 | 1.13 | 9 | 22.9 |
| 19529 | 6 | 17.1 | 11.8 | 6.9 | 69 | 1.03 | 1.06 | 8 | 20.8 |
| 3971 | 2 | 9.0 | 11.0 | 4.2 | 122 | 1.02 | 1.88 | 9 | 95.6 |

v2, 300 years, seed 1001

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 120 | 1 | 100.8 | 49.5 | 31.6 | 49 | 1.09 | 1.31 | 23 | 30.0 |
| 113 | 1 | 105.8 | 46.8 | 33.1 | 44 | 1.30 | 1.08 | 23 | 11.8 |
| 2958 | 2 | 20.8 | 42.1 | 31.3 | 202 | 1.11 | 1.11 | 26 | 12.9 |
| 1006 | 2 | 20.9 | 40.5 | 23.5 | 193 | 1.18 | 1.18 | 41 | 16.1 |
| 270 | 2 | 21.9 | 40.3 | 5.3 | 185 | 1.50 | 1.50 | 25 | 13.4 |
| 350 | 2 | 19.5 | 40.1 | 20.6 | 206 | 1.16 | 1.16 | 29 | 14.5 |
| 3138 | 2 | 20.1 | 40.0 | 29.4 | 200 | 1.08 | 1.08 | 17 | 10.0 |
| 2997 | 2 | 19.0 | 39.5 | 16.7 | 207 | 1.08 | 1.80 | 17 | 30.6 |
| 283 | 2 | 22.4 | 39.1 | 16.2 | 174 | 1.63 | 1.58 | 35 | 22.6 |
| 2867 | 2 | 21.9 | 38.7 | 21.0 | 177 | 1.16 | 1.37 | 25 | 28.7 |

v0, 300 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 124.3 | 60.3 | 22.5 | 49 | 1.05 | 1.65 | 129 | 65.6 |
| 117 | 1 | 121.0 | 57.1 | 28.9 | 47 | 1.17 | 1.44 | 199 | 111.1 |
| 1985 | 2 | 66.9 | 55.9 | 20.9 | 84 | 1.22 | 1.69 | 128 | 69.3 |
| 274 | 1 | 92.6 | 55.1 | 23.3 | 60 | 1.10 | 2.31 | 44 | 46.8 |
| 5038 | 1 | 84.7 | 54.2 | 19.4 | 64 | 1.09 | 2.29 | 16 | 39.9 |
| 6799 | 2 | 59.6 | 50.5 | 18.7 | 85 | 1.17 | 2.36 | 16 | 41.3 |
| 110 | 1 | 82.2 | 50.0 | 8.4 | 61 | 1.09 | 1.93 | 233 | 148.1 |
| 1067 | 1 | 46.4 | 50.0 | 18.0 | 108 | 1.05 | 1.70 | 210 | 134.8 |
| 1384 | 2 | 83.7 | 49.9 | 20.7 | 60 | 1.25 | 1.87 | 151 | 109.6 |
| 1201 | 2 | 22.9 | 49.8 | 8.5 | 218 | 1.94 | 1.94 | 233 | 148.2 |

v1, 300 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 110 | 1 | 99.4 | 54.1 | 27.3 | 54 | 1.18 | 1.40 | 36 | 22.8 |
| 1119 | 1 | 74.5 | 50.1 | 18.3 | 67 | 1.02 | 2.32 | 17 | 42.8 |
| 312 | 1 | 116.2 | 49.5 | 11.0 | 43 | 1.05 | 1.43 | 37 | 26.0 |
| 554 | 2 | 75.1 | 48.0 | 24.3 | 64 | 1.24 | 1.41 | 35 | 22.6 |
| 267 | 1 | 77.1 | 47.0 | 20.9 | 61 | 1.10 | 1.27 | 35 | 22.3 |
| 1485 | 2 | 55.7 | 46.4 | 17.2 | 83 | 1.17 | 2.42 | 17 | 44.6 |
| 1029 | 2 | 88.1 | 44.0 | 7.6 | 50 | 1.09 | 1.47 | 35 | 26.8 |
| 1573 | 2 | 70.8 | 38.3 | 23.6 | 54 | 1.11 | 1.15 | 30 | 23.8 |
| 3273 | 3 | 41.9 | 38.0 | 26.7 | 91 | 1.19 | 1.19 | 27 | 22.5 |
| 3986 | 3 | 46.6 | 32.3 | 10.7 | 69 | 1.03 | 2.56 | 16 | 66.8 |

v2, 300 years, seed 1007

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 408 | 1 | 126.6 | 55.0 | 20.0 | 43 | 1.05 | 1.74 | 34 | 32.4 |
| 117 | 1 | 105.0 | 53.2 | 18.6 | 51 | 1.13 | 1.39 | 31 | 20.3 |
| 274 | 1 | 87.6 | 51.4 | 26.3 | 59 | 1.10 | 1.32 | 33 | 17.6 |
| 1237 | 2 | 67.3 | 50.6 | 18.4 | 75 | 1.20 | 1.79 | 33 | 33.5 |
| 3342 | 1 | 81.3 | 50.3 | 17.8 | 62 | 1.09 | 2.14 | 17 | 42.1 |
| 1052 | 2 | 67.0 | 47.0 | 17.6 | 70 | 1.10 | 1.36 | 30 | 19.8 |
| 4661 | 2 | 57.8 | 46.6 | 16.8 | 81 | 1.17 | 2.25 | 17 | 43.8 |
| 666 | 2 | 20.1 | 45.2 | 24.2 | 226 | 1.32 | 1.32 | 27 | 13.1 |
| 1029 | 2 | 21.4 | 43.8 | 23.0 | 205 | 1.06 | 1.49 | 24 | 24.8 |
| 5470 | 2 | 69.5 | 42.8 | 25.3 | 62 | 1.15 | 1.28 | 28 | 18.0 |

v0, 300 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 146.2 | 73.9 | 20.1 | 51 | 1.11 | 3.23 | 12 | 33.6 |
| 3166 | 2 | 98.4 | 69.8 | 18.6 | 71 | 1.04 | 3.47 | 11 | 35.0 |
| 9287 | 3 | 48.9 | 58.9 | 16.8 | 120 | 1.45 | 3.51 | 8 | 38.8 |
| 316 | 1 | 104.1 | 57.4 | 15.1 | 55 | 1.27 | 2.72 | 126 | 81.5 |
| 11314 | 4 | 17.3 | 57.3 | 16.3 | 331 | 1.10 | 3.52 | 8 | 38.9 |
| 112 | 1 | 126.4 | 54.5 | 24.3 | 43 | 1.56 | 1.48 | 32 | 27.2 |
| 875 | 2 | 24.6 | 53.1 | 17.9 | 216 | 1.94 | 2.34 | 133 | 100.2 |
| 673 | 2 | 24.2 | 50.7 | 6.8 | 210 | 2.05 | 2.48 | 179 | 120.8 |
| 6740 | 2 | 22.3 | 47.5 | 12.0 | 213 | 1.60 | 3.34 | 120 | 93.2 |
| 6384 | 2 | 19.6 | 46.1 | 11.8 | 236 | 1.88 | 2.06 | 159 | 117.2 |

v1, 300 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 121.5 | 68.5 | 29.2 | 56 | 1.17 | 2.01 | 21 | 30.2 |
| 546 | 2 | 89.2 | 63.7 | 27.1 | 71 | 1.01 | 2.10 | 19 | 31.2 |
| 986 | 3 | 56.7 | 57.2 | 25.6 | 101 | 1.04 | 2.11 | 18 | 33.4 |
| 112 | 1 | 111.7 | 53.0 | 31.9 | 47 | 1.56 | 1.19 | 34 | 21.9 |
| 1339 | 4 | 31.6 | 51.8 | 23.8 | 164 | 1.40 | 2.10 | 15 | 34.0 |
| 6639 | 5 | 11.3 | 37.2 | 18.3 | 329 | 1.04 | 2.02 | 5 | 36.5 |
| 9506 | 2 | 45.7 | 35.4 | 21.9 | 77 | 1.14 | 1.16 | 21 | 21.2 |
| 7906 | 2 | 76.9 | 35.0 | 18.1 | 46 | 1.23 | 1.66 | 13 | 33.2 |
| 16142 | 3 | 53.8 | 34.0 | 18.2 | 63 | 1.19 | 1.63 | 12 | 32.8 |
| 16037 | 3 | 32.7 | 33.2 | 20.8 | 102 | 1.40 | 1.16 | 19 | 19.6 |

v2, 300 years, seed 1012

| run | order | basal cm | path m | reach m | slenderness | tortuosity, own path | tortuosity, limb path | relays | deg/m |
|---|---|---|---|---|---|---|---|---|---|
| 206 | 1 | 146.6 | 64.7 | 24.7 | 44 | 1.11 | 2.31 | 20 | 24.3 |
| 3318 | 2 | 101.5 | 60.6 | 24.0 | 60 | 1.07 | 2.33 | 19 | 25.3 |
| 316 | 1 | 105.1 | 54.8 | 13.8 | 52 | 1.21 | 2.65 | 28 | 32.0 |
| 112 | 1 | 127.6 | 54.4 | 22.2 | 43 | 1.55 | 1.40 | 39 | 22.6 |
| 860 | 2 | 23.2 | 50.2 | 30.2 | 216 | 1.13 | 1.38 | 21 | 20.7 |
| 10542 | 3 | 46.4 | 49.7 | 25.0 | 107 | 1.17 | 1.98 | 16 | 27.7 |
| 4670 | 2 | 19.9 | 43.6 | 8.7 | 219 | 1.51 | 1.86 | 27 | 19.0 |
| 4621 | 2 | 21.0 | 43.1 | 7.9 | 205 | 1.68 | 2.98 | 20 | 25.9 |
| 19789 | 4 | 18.4 | 42.6 | 21.0 | 231 | 1.13 | 2.03 | 13 | 27.8 |
| 7040 | 2 | 20.7 | 41.8 | 24.0 | 202 | 1.18 | 1.31 | 31 | 20.1 |

Drawn: longest-300-1007-v1-run110.svg

Drawn: longest-300-1007-v2-run408.svg
