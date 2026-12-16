# Botanical Parameter Catalogue Audit (Phase B)

- **Base commit:** `origin/master` @ `98fd21bf037c19f80e3716cca3204cd4a945c849`
- **Audit baseline note:** The initial audit counted **473** rows (`opposite-attachment` #245); subsequent merges `#250` (`cambial-storage-parenchyma`, +2 rows: `/traits/wood/storageParenchyma`, `/traits/wood/storageFocus`) and `#255` (`basitony-multistem`, +1 row: `/traits/form/basitony`) brought `origin/master` to **476** rows before this PR.
- **Row count reduction:** **`476 → 401`** (`-75` retired dead legacy rows; wire ranks compacted contiguously `0..400`).
- **`dist/telperion.wasm` byte delta:** **`1,230,981` → `1,215,396` bytes (`-15,585` bytes, `-1.27%`)**.

---

## Executive Summary of the 4 Audit Buckets

| Bucket | Scope | Count (at `98fd21bf`) | Disposition |
|---|---|---:|---|
| **Bucket 1 — Dead legacy scaffold / radii / cull rows** | Rows marked `"read by no stage of the direct build"` under `/skeleton/*`, `/radii/*`, `/shellDepth` | **75 retired** (+5 false-positive live rows fixed) | **Completed in Phase B (this PR).** 75 truly dead rows retired into `catalogue::RETIRED`; 5 live `/skeleton/bias/supernatural/*` rows retained and corrected from `=> []` to `=> [Grow]`. |
| **Bucket 2 — Post-hoc `/surface/` geometry hacks** | `/surface/lobes`, `/surface/lobeDepth`, `/surface/twistRate` (Phase A) and `/surface/flareRadius`, `/surface/flareFalloff`, `/surface/flareDepth` (Phase C) | **6** | **3 owned by Phase A in parallel** (untouched here); **3 flare rows deferred to Phase C** (replace with biomechanical root-buttress / growth causes). |
| **Bucket 3 — Legacy switches, deprecated canopy & orphaned namespaces** | 3 deprecated `/canopy/{spacing,clump,clumpSpan}`, `/canopy/limbClumping`, `/element/card`, `/element/palmate` 7-ray cap, plus 4 orphaned live rows (`/radii/trunkRadius`, `/skeleton/twigs/twig/{diameter,internodeLength,stationsPerInternode}`) and `/skeleton/seed` | **~10** | **Deferred to Phase C** (`.flow/specs/parked/continuous-botanical-flowering-and-legacy-canopy-cleanup.md`). |
| **Bucket 4 — `/supernatural/*` age-indexed tables & duplicate mirrors** | `/supernatural/flowering/age0..age14` (15), `/supernatural/internode/age0..age14` (15), `/supernatural/primary/age0..age14` (15), plus `/supernatural/bloom/*` (20), `/supernatural/material/*` (9), `/supernatural/canopy/size` (1) mirrors & `/supernatural/enabled` gating natural flowering | **75** (of 98 `/supernatural/*` rows) | **Deferred to Phase C** (replace `age0..age14` flowering with a continuous 2-parameter botanical flowering curve free of `/supernatural/enabled`, and audit mirror tables). |

---

## Detailed Breakdown of Bucket 1 (80 Candidate Rows Audited Against Source)

Every row marked `"read by no stage of the direct build"` in `docs/parameters.md` at `98fd21bf` (83 total = 80 candidates + 3 already-deprecated `/canopy/*` rows) was checked against every production stage in `crates/telperion-core/src/`:

### 1. Five Live Rows Saved from Retirement (Stale `=> []` Annotation Fixed to `=> [Grow]`)

Auditing `crates/telperion-core/src/pipeline/input.rs:72` and `crates/telperion-core/src/pipeline/grow/convert.rs:71-95` (`apply_writhe_bias`, invoked by `tree_from_parts`, `tree_from_parts_with_env`, and `tree_with_owners`) proved that all 5 rows under `/skeleton/bias/supernatural/*` are **live in production**:

1. `/skeleton/bias/supernatural/enabled`
2. `/skeleton/bias/supernatural/writheAmplitude`
3. `/skeleton/bias/supernatural/writheWavelength`
4. `/skeleton/bias/supernatural/spiralRate`
5. `/skeleton/bias/supernatural/maxWritheMagnitude`

They remain live, their `rows!` declaration in `crates/telperion-core/src/pipeline/bias.rs` was fixed from `=> []` to `=> [Grow]`, and they are mapped to `Group::Supernatural` in `catalogue/group.rs`.

### 2. Seventy-Five Truly Dead Legacy Rows Retired (`catalogue::RETIRED`)

| Group | Retired Count | Paths Retired | Replacement / Reason in `catalogue::RETIRED` |
|---|---:|---|---|
| `/shellDepth` | **1** | `/shellDepth` | Leaf cull removed in fn-212; read by no stage past validation. |
| `/radii/*` | **7** | `forkExponent`, `lengthTaper`, `maxTaperExponent`, `lateralShare`, `forkBalance`, `girthHold`, `girthFall` | Replaced by closed-loop cambial pipe model (`/traits/wood/*`). (`/radii/trunkRadius` kept live.) |
| `/skeleton/*` (top-level) | **3** | `attractors`, `samplingAttemptsPerAttractor`, `step` | Legacy space-colonization scaffold replaced by closed-loop grower (`/traits/*`). (`/skeleton/seed` kept live.) |
| `/skeleton/habit/*` | **25** | `reachProbeSteps`, `apicalDominance`, `whorlStrength`, `leaderInternode`, `lateralsPerStation`, `lateralPitch`, `pitchVariation`, `pitchByHeight`, `raggedReach`, `risePrimary`, `riseSecondary`, `crookedness`, `lateralSpacing`, `lateralLengthRatio`, `lateralOrders`, `attractorWeight`, `twigTipTaper`, `sheddingThreshold`, `codominance`, `forkHeight`, `forkHeightSpread`, `forkWays`, `forkDivergence`, `forkLean`, `forkLeanSpread` | Legacy scaffold habit replaced by `/traits/form/*`. (Also subsumes the 5 previously retired `/skeleton/habit/stem*` paths via prefix matching.) |
| `/skeleton/envelope/*` | **7** | `height`, `crownBase`, `spread`, `fullness`, `shoulder`, `irregularity`, `lobeScale` | Crown shape emerges from closed-loop grower (`/traits/form/*`); `Envelope` kept as runtime struct computed by `grown_envelope(tree)`. |
| `/skeleton/bias/*` | **2** | `gravitropism`, `lean` | Replaced by `/traits/form/tropism`, `/traits/form/tropismHi`. (`/skeleton/bias/supernatural/*` kept live.) |
| `/skeleton/twigs/twig/*` | **2** | `length`, `bearingDiameter` | Replaced by `/traits/form/fineShootLenM`, `/traits/form/twigReachM`, `/canopy/shootRadius`. (`diameter`, `internodeLength`, `stationsPerInternode` kept live.) |
| `/skeleton/twigs/*` | **22** | `lengthRatio`, `ratioPower`, `internodeFactor`, `maxInternodes`, `laterals`, `generations`, `limbRadius`, `reach`, `angle`, `angleVariation`, `vigourVariation`, `divergence`, `hang`, `pendulousLength`, `pendulousRadius`, `curtainSeparation`, `sag`, `pendulousVariation`, `curtainDrop`, `curtainClearance`, `maxDroop`, `curtainStepClearance` | Legacy twig-layer & curtain law replaced by closed-loop grower (`/traits/form/*`, `/traits/wood/*`). |
| `/skeleton/growth/*` | **6** | `influenceRadius`, `killDistance`, `stepDistance`, `trunkHeight`, `maxNodes`, `maxTurnPerStep` | Legacy space-colonization overrides replaced by closed-loop grower (`/traits/*`). |
| **Total retired** | **75** | | **170 dead preset lines removed across `crates/telperion-core/presets/*.values`.** |

---

## Surviving 401-Row Catalogue Breakdown

| Top-level Group | Rows | Notes |
|---|---:|---|
| `/age` | 1 | Live (`Grow`) |
| `/bloom/*` | 21 | Live (`Expand`, `Draw`) |
| `/canopy/*` | 50 | 47 live + 3 explicitly deprecated (`spacing`, `clump`, `clumpSpan`) deferred to Phase C |
| `/element/*` | 18 | Live (`Plan`, `Expand`, `Draw`) |
| `/material/*` | 113 | Live (`Draw` / `Plan`) |
| `/radii/*` | 1 | Live (`/radii/trunkRadius` — namespace consolidation deferred to Phase C) |
| `/skeleton/*` | 9 | Live: `seed` (1), `bias/supernatural/*` (5), `twigs/twig/{diameter,internodeLength,stationsPerInternode}` (3) |
| `/supernatural/*` | 98 | Live (`Grow`, `Plan`, `Expand`, `Draw` — Bucket 4 audit deferred to Phase C) |
| `/surface/*` | 10 | Live (3 lobe/twist rows in Phase A, 3 flare rows in Phase C, 4 socket/radial rows) |
| `/traits/*` | 80 | Live closed-loop physiology, form, and root traits (`wood`: 28, `form`: 45, `roots`: 7) |
| **Total** | **401** | **Only the 3 deprecated `/canopy/*` rows have empty `reads`.** |

---

## 100% Bit-Identical Output Verification (All 12 Shipped Presets)

Proven by `crates/telperion-core/tests/retire_bit_identity.rs` comparing exact FNV-1a hashes of `curve`, `wood`, `foliage`, and flower `organ` outputs recorded BEFORE edits (`origin/master` `98fd21bf`) against AFTER edits:

| Preset | Curve Hash | Wood Hash | Foliage Hash | Flower Organ Hash | Match |
|---|---|---|---|---|---|
| `ordinary` | `0x133ea05fe13e5e13` | `0xdcc02d549be3f390` | `0xa62ffef0e093938a` | `0x0000000000000000` | ✅ 100% |
| `oregon-white-oak` | `0x5e54479fb0a25d56` | `0x3ebffcea384a4805` | `0xfbd195dcfd11d457` | `0x0000000000000000` | ✅ 100% |
| `norway-spruce` | `0x38dade6aa4241d9d` | `0x81a0c125d96a6993` | `0xb0cbe5a3ef579ab4` | `0x0000000000000000` | ✅ 100% |
| `scots-pine` | `0x9f4e7b8267683178` | `0xc2806e2012740c0f` | `0x8c2e58e72bd27686` | `0x0000000000000000` | ✅ 100% |
| `japanese-maple` | `0x6544a099b57c66aa` | `0x22db9a0505d68483` | `0x79c1c887736fcecc` | `0x0000000000000000` | ✅ 100% |
| `european-beech` | `0xc95593ace1d39ff3` | `0x71707948b43f0e09` | `0x856e15a60935a11e` | `0x0000000000000000` | ✅ 100% |
| `silver-birch` | `0x8054321490832515` | `0x619f58f5688845a6` | `0x4a892eee561b72aa` | `0x0000000000000000` | ✅ 100% |
| `weeping-willow` | `0x77877a52c65acc8a` | `0x8f29c7353fd34470` | `0x9ed0c7a05af4158a` | `0x0000000000000000` | ✅ 100% |
| `date-palm` | `0xa5f5104d436a3f0e` | `0x013257a4ed6039b9` | `0xa52d5d7cf4f296e9` | `0x0000000000000000` | ✅ 100% |
| `yoshino-cherry` | `0x23053c7244b46c2d` | `0x8d07a469f6f339a3` | `0x2577175ee49edd75` | `0x8b1d1985f724d826` | ✅ 100% |
| `telperion` | `0x7a82b6ae239882db` | `0xe2aac8d2de72a55c` | `0x1d01517174edce32` | `0x9a1e4607b5e6af85` | ✅ 100% |
| `laurelin` | `0x68416cbaed510636` | `0xd901c132f92c4db2` | `0x0ac294135f83c83e` | `0x2f58b38ee596c970` | ✅ 100% |
