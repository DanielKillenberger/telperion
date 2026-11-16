# The website's per-tree call by stage, in Wasm

Measured 16 Nov 2026, 20:22 to 20:44 CET. A mechanical measurement for the host; no design judgment is made here.

## What was built and run

- **Commit built:** `0b9d12ff4` (head of `goal/fn-321-020-one-grown-tree-at-any-scale-in` at the start), in a separate worktree `/home/daniel/Projects/telperion/.worktrees/sitecall`, branch `fn-351-sitecall-probe`. The probe and formatter are committed there as `abaf70d6a` and `268507b2f`; the code under test is unchanged from `0b9d12ff4`.
- **Node:** v26.12.1. CPU: not read here (fn-329 recorded a Ryzen 9 5950X on this desk).
- **Install and build:** `npm ci` (succeeded from the lockfile; the relcheck `node_modules` was not needed), then `telperion-heavy 8 --threads 4 -- npm run build`.
- **Timed runs:** `telperion-heavy 8 --threads 1 -- taskset -c 10 node scripts-probe/site-call.mjs dist <preset> <seeds> <warm> <cold> <field|none>`. `telperion-heavy --help` fails on this machine (`line 18: $1: unbound variable`), so its options were read from the script header. Presets run in the order oak, spruce, birch, ordinary, beech, date-palm, with the field and then without, then telperion and laurelin with and without the field. Oak, spruce and birch ran seeds 1, 1234 and 5678; the others ran seed 1. Warm was five builds (three for telperion and laurelin); cold was three fresh instances (one for telperion and laurelin).
- **Script:** `/home/daniel/Projects/telperion/.worktrees/sitecall/scripts-probe/site-call.mjs`, table formatter `scripts-probe/format.mjs` beside it. Raw JSON lines are in the session scratchpad, not in the repository.
- **The call:** `engine.build(family, { field: { n: 36 } })` with `family = presetById(id)` and only `family.skeleton.seed` set; `family.fidelity` is not touched. Each preset ran at the age the preset carries, which the script reads and prints. It printed 40 for the first six presets, 82 for telperion and 80 for laurelin.
- **Warm:** one engine from `TreeEngine.create(compiledModule)`, one build discarded, then the timed builds, `engine.release()` after each.
- **Cold:** for each build, a new `TreeEngine.create(compiledModule)` (a fresh `WebAssembly.Instance` from a module compiled once in the process), then the first build on it. The compile of the module is not in the cold number; see the limits below.
- **No field:** the request options allow it. `{ structure: true }` asks for no field, no surface and no foliage, and the stage record shows plan and field at zero. This is the nearest the entry has to "growth alone"; there is no option that returns nothing.

## What the stages are

The entry returns the core's timers in `tree.diagnostics.timings`: `growthMs`, `surfaceMs`, `planMs`, `foliageMs`, `fieldMs`, `coreMs`, `transferMs` and `buildMs` (`src/browser/core.ts`, filled in `crates/telperion-wasm/src/generate.rs`). `growthMs` is `skeleton_ms` and holds growth, the settle, the conversion and the clothing together; neither the entry nor the script gives a finer split, and no instrumentation was added. `surfaceMs` is the rings plus the wood step, `foliageMs` is placement plus cull plus the leaf rings. A field-only request asks for no surface and no foliage, so those two read zero in every row here: the site call does not build the wood or the leaves. The shares below are each stage's median over the wall median measured around the call (`performance.now()`); `other` is the wall less the five stages (request JSON, metadata parse, transfer, and anything the timers do not cover).

## Warm, with the field

Milliseconds, median of the warm builds, min to max beside the wall. Load is the 1-minute load average read from `/proc/loadavg` at the start and the end of the preset-seed run. Medians of the parts do not have to sum to the median of the wall, so `other` can be slightly negative.

| Preset | Seed | Age | Builds | Load | Wall | growth+settle+clothing | wood | plan | foliage | field | other |
|---|--:|--:|--:|---|--:|--:|--:|--:|--:|--:|--:|
| oregon-white-oak | 1 | 40 | 5 | 24.82 to 19.83 | 1155 (1128-1184) | 1043 (90.3%) | 0 | 19.9 (1.7%) | 0 | 79.7 (6.9%) | 12.9 (1.1%) |
| oregon-white-oak | 1234 | 40 | 5 | 19.83 to 16.55 | 2115 (2102-2146) | 1920 (90.8%) | 0 | 44.5 (2.1%) | 0 | 145 (6.8%) | 5.5 (0.3%) |
| oregon-white-oak | 5678 | 40 | 5 | 16.55 to 15.42 | 1634 (1627-1669) | 1489 (91.1%) | 0 | 32.5 (2.0%) | 0 | 108 (6.6%) | 4.4 (0.3%) |
| norway-spruce | 1 | 40 | 5 | 15.42 to 7.98 | 5424 (5385-5451) | 4644 (85.6%) | 0 | 245 (4.5%) | 0 | 521 (9.6%) | 14.0 (0.3%) |
| norway-spruce | 1234 | 40 | 5 | 7.98 to 33.46 | 15764 (8480-16882) | 14508 (92.0%) | 0 | 455 (2.9%) | 0 | 859 (5.4%) | -57.8 (-0.4%) |
| norway-spruce | 5678 | 40 | 5 | 33.46 to 15.81 | 5691 (5593-6712) | 4928 (86.6%) | 0 | 246 (4.3%) | 0 | 516 (9.1%) | 1.6 (0.0%) |
| silver-birch | 1 | 40 | 5 | 15.81 to 13.84 | 830 (817-891) | 745 (89.8%) | 0 | 11.9 (1.4%) | 0 | 59.6 (7.2%) | 13.5 (1.6%) |
| silver-birch | 1234 | 40 | 5 | 13.84 to 12.70 | 1149 (1142-1352) | 1066 (92.8%) | 0 | 15.8 (1.4%) | 0 | 64.1 (5.6%) | 3.0 (0.3%) |
| silver-birch | 5678 | 40 | 5 | 12.70 to 11.93 | 648 (645-668) | 595 (91.8%) | 0 | 7.5 (1.2%) | 0 | 40.0 (6.2%) | 5.8 (0.9%) |
| ordinary | 1 | 40 | 5 | 11.93 to 10.63 | 330 (325-345) | 292 (88.6%) | 0 | 2.7 (0.8%) | 0 | 24.0 (7.3%) | 11.0 (3.3%) |
| european-beech | 1 | 40 | 5 | 10.63 to 9.46 | 930 (908-941) | 804 (86.5%) | 0 | 19.7 (2.1%) | 0 | 95.8 (10.3%) | 9.9 (1.1%) |
| date-palm | 1 | 40 | 5 | 9.46 to 9.46 | 41.3 (21.8-62.8) | 9.2 (22.4%) | 0 | 2.9 (7.1%) | 0 | 11.9 (29.0%) | 17.1 (41.6%) |
| telperion | 1 | 82 | 3 | 40.37 to 46.48 | 40737 (39926-41930) | 38791 (95.2%) | 0 | 489 (1.2%) | 0 | 1440 (3.5%) | 17.9 (0.0%) |
| laurelin | 1 | 80 | 3 | 46.48 to 34.72 | 34513 (33369-35714) | 32400 (93.9%) | 0 | 452 (1.3%) | 0 | 1702 (4.9%) | -40.7 (-0.1%) |

Reading: growth, settle, conversion and clothing together are 85 to 95 percent of the call for every preset except the date palm; the field is 3.5 to 10 percent and the leaf plan 1 to 5 percent. The date palm (about 40 ms, with a 22 to 63 ms spread) has a different shape, with the field the largest stage, and its `other` of 17 ms is 42 percent of a very short call.

Load was between 8 and 46 throughout; the warm spread inside a row is the usable noise figure, and the rows that crossed a load swing are visible in it. The spruce seed 1234 row (load 7.98 to 33.46) has an 8,480 to 16,882 ms warm spread and its median is not a stable number; its shares (92.0, 2.9, 5.4 percent) agree with the other two spruce seeds within about 6 points on growth. Telperion and laurelin ran at load 35 to 46 and carry that.

## Cold against warm, with the field

Cold is the first build on a fresh instance of the already compiled module, median of three (one for telperion and laurelin, so no spread). The last column is the time `TreeEngine.create(module)` itself took, one value per cold build.

| Preset | Seed | Load | Warm ms | Cold ms | Cold / warm | Cold growth ms | Cold field ms | Instantiate ms |
|---|--:|---|--:|--:|--:|--:|--:|--:|
| oregon-white-oak | 1 | 24.82 to 19.83 | 1155 (1128-1184) | 1155 (1151-1156) | 1.00 | 1047 | 79.5 | 0.28 / 0.26 / 0.26 |
| oregon-white-oak | 1234 | 19.83 to 16.55 | 2115 (2102-2146) | 2285 (2201-2293) | 1.08 | 2089 | 144 | 0.26 / 0.24 / 0.25 |
| oregon-white-oak | 5678 | 16.55 to 15.42 | 1634 (1627-1669) | 1684 (1636-1708) | 1.03 | 1537 | 108 | 0.28 / 0.26 / 0.25 |
| norway-spruce | 1 | 15.42 to 7.98 | 5424 (5385-5451) | 6057 (5429-6729) | 1.12 | 5277 | 526 | 0.26 / 0.27 / 0.25 |
| norway-spruce | 1234 | 7.98 to 33.46 | 15764 (8480-16882) | 6984 (6951-6987) | 0.44 | 6145 | 544 | 0.3 / 0.35 / 0.34 |
| norway-spruce | 5678 | 33.46 to 15.81 | 5691 (5593-6712) | 5963 (5886-6017) | 1.05 | 5211 | 497 | 0.27 / 0.42 / 0.24 |
| silver-birch | 1 | 15.81 to 13.84 | 830 (817-891) | 865 (859-876) | 1.04 | 786 | 58.8 | 0.36 / 0.28 / 0.26 |
| silver-birch | 1234 | 13.84 to 12.70 | 1149 (1142-1352) | 1362 (1289-1368) | 1.19 | 1272 | 67.3 | 0.29 / 0.28 / 0.27 |
| silver-birch | 5678 | 12.70 to 11.93 | 648 (645-668) | 747 (712-754) | 1.15 | 694 | 40.3 | 0.31 / 0.26 / 0.26 |
| ordinary | 1 | 11.93 to 10.63 | 330 (325-345) | 873 (863-877) | 2.65 | 839 | 24.1 | 0.26 / 1.6 / 0.26 |
| european-beech | 1 | 10.63 to 9.46 | 930 (908-941) | 1063 (1017-1067) | 1.14 | 932 | 97.0 | 0.35 / 0.31 / 0.3 |
| date-palm | 1 | 9.46 to 9.46 | 41.3 (21.8-62.8) | 28.4 (20.9-45.2) | 0.69 | 9.1 | 11.0 | 0.24 / 0.24 / 0.24 |
| telperion | 1 | 40.37 to 46.48 | 40737 (39926-41930) | 41887 (one build) | 1.03 | 39783 | 1494 | 0.56 |
| laurelin | 1 | 46.48 to 34.72 | 34513 (33369-35714) | 33198 (one build) | 0.96 | 31190 | 1605 | 0.46 |

Reading: for the oak, birch and spruce the cold build is 0 to 19 percent over the warm one (spruce 1234 excepted, as its warm row is disturbed). Instantiating a fresh instance takes about 0.3 ms. The ordinary preset is the exception at 2.65 times (873 against 330 ms); it repeated in the no-field run below (2.18), so it is not one disturbed sample. Its cause is unknown; the extra 540 ms sits in `growthMs`.

## No field (`{ structure: true }`)

This run came after the field run and at much higher and more variable load (7 to 42), so its wall times are not comparable with the table above: a ratio of no-field to field wall of 3.07 for the oak seed 5678 reflects a load jump from 7 to 42 inside that row, not a cost of leaving the field out. The no-field wall minus its own `growthMs` is the only part of it that is comparable (the field, plan and surface timers are zero).

| Preset | Seed | Load | Warm ms | Cold ms | Cold / warm | Warm growth ms | No-field / with-field warm wall |
|---|--:|---|--:|--:|--:|--:|--:|
| oregon-white-oak | 1 | 9.46 to 8.43 | 1126 (1101-1226) | 1264 (1151-1342) | 1.12 | 1113 | 0.97 |
| oregon-white-oak | 1234 | 8.43 to 7.33 | 2071 (1963-2394) | 2643 (2428-3871) | 1.28 | 2058 | 0.98 |
| oregon-white-oak | 5678 | 7.33 to 41.88 | 5021 (4962-5150) | 4732 (4612-5169) | 0.94 | 4991 | 3.07 |
| norway-spruce | 1 | 41.88 to 32.60 | 7145 (5440-10073) | 5970 (5808-6549) | 0.84 | 7120 | 1.32 |
| norway-spruce | 1234 | 32.60 to 17.57 | 5249 (5179-5393) | 5259 (5223-5290) | 1.00 | 5221 | 0.33 |
| norway-spruce | 5678 | 17.57 to 39.89 | 7170 (4853-10124) | 11194 (10441-12256) | 1.56 | 7108 | 1.26 |
| silver-birch | 1 | 39.89 to 36.97 | 1744 (1531-1981) | 1977 (1874-2045) | 1.13 | 1695 | 2.10 |
| silver-birch | 1234 | 36.97 to 34.95 | 1933 (1735-2225) | 2483 (2103-2854) | 1.28 | 1920 | 1.68 |
| silver-birch | 5678 | 34.95 to 34.37 | 1599 (1541-1822) | 1626 (1576-1685) | 1.02 | 1579 | 2.47 |
| ordinary | 1 | 34.37 to 35.69 | 780 (693-802) | 1698 (1627-1757) | 2.18 | 759 | 2.37 |
| european-beech | 1 | 40.04 to 40.37 | 1775 (1568-2219) | 1677 (1395-1743) | 0.94 | 1745 | 1.91 |
| date-palm | 1 | 40.37 to 40.37 | 39.6 (34.5-69.2) | 37.8 (20.0-55.9) | 0.95 | 19.6 | 0.96 |
| telperion | 1 | 34.72 to 13.47 | 19527 (19199-32315) | 19188 (one build) | 0.98 | 19447 | 0.48 |
| laurelin | 1 | 13.47 to 31.99 | 34524 (20616-39632) | 19625 (one build) | 0.57 | 34196 | 1.00 |

What can be read from it: with no field the call is growth and nothing else (growth is 99 percent or more of the wall in every row; for the oak seed 1 it is 1,113 of 1,126 ms), and where the load was steady across both runs (oak seeds 1 and 1234, load 7 to 25) the no-field wall is 97 to 98 percent of the with-field wall. That is the same size as the field and plan shares of the first table (about 9 percent) only to within the noise of a loaded desk, so the cost of the field through the entry is read from the first table's stage timers, not from this one. A clean pairing would need both modes in the same process at steady load; it was not run.

## Limits and what did not run

- **Load.** The desk was loaded throughout (8 to 46, against the "about 35" stated); `taskset -c 10` pins one core but not its neighbours' cache or memory bandwidth. Shares are the finding; absolute seconds are context. Spruce 1234 (field), oak 5678 and spruce (no field) and telperion and laurelin (both modes) carry visible load swings.
- **Cold is not a cold page.** The module is compiled once per process and each cold build instantiates from it, so the compile cost, and any V8 tier-up state kept with the module, is outside the cold number. A real first visit compiles `telperion.wasm` (1.24 MB) in the browser; that was not measured. Whether the engine's code stays optimised across fresh instances of one module here is unknown.
- **Preset ages.** Every preset ran at its own carried age (40 for six, 82 for telperion, 80 for laurelin). These are not the ages the release-checks 0.1.4 comparison used.
- **Telperion and laurelin:** one seed (1) only, three warm builds and one cold build, so their cold numbers have no spread. Both were admitted at once; nothing was left out.
- **Finer split of `growthMs`:** none is available through the entry or the script; not attempted.
- **Not run:** a browser, WebGPU, native timings, 0.1.4 beside this, and the oak, birch and spruce no-field pairing at steady load.
- `telperion-heavy --help` is broken on this machine (unbound `$1`), reported here and not worked around beyond reading the script. No friction entry was needed otherwise.
