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

Proven by `crates/telperion-core/tests/retire_bit_identity.rs` using exhaustive struct destructuring across every field of `TreeMesh` (`curve` including `sections` and `collars`, `wood` including `bounds` and chunk `sky_visibility`, `foliage` and flower `organ` including `reference`, `anatomy`, `levels`, `level_indices`, `sky_visibility`, plus `bounds` and `motion`) compared against untouched `origin/master` (`98fd21bf`):

| Preset | Curve Hash | Wood Hash | Foliage Hash | Flower Organ Hash | Bounds+Motion Hash | Match |
|---|---|---|---|---|---|---|
| `ordinary` | `0x5a2613bb53084b47` | `0xc4fb1e8536fed4df` | `0x0c234ab78d8e8b35` | `0x0000000000000000` | `0x75d73bf61c21c628` | ✅ 100% |
| `oregon-white-oak` | `0x518c4929c8a11cdc` | `0xbcf2671a878fe49f` | `0x2cc8c86d9a3fb504` | `0x0000000000000000` | `0xd1b5055bdcfd27c4` | ✅ 100% |
| `norway-spruce` | `0x90b145e4f97e23e2` | `0x9d9baa2d7da0a6dd` | `0xe5e26f08a417e647` | `0x0000000000000000` | `0x88f920d69d15d40b` | ✅ 100% |
| `scots-pine` | `0x3a0dadedfc29dd5e` | `0x2db6bbc976a86748` | `0x98f02ba1e1576009` | `0x0000000000000000` | `0x203fdbae30b86d44` | ✅ 100% |
| `japanese-maple` | `0x1aaf14ddaa8ac9a7` | `0x8dcd280e5f3a314d` | `0xd6427d38a5ac3053` | `0x0000000000000000` | `0x89fb9ee9404e1415` | ✅ 100% |
| `european-beech` | `0xc4cbad5bee353faf` | `0x8a98fda39cfceeb9` | `0x7abb49b1c5932540` | `0x0000000000000000` | `0xe608cde03cf6bad5` | ✅ 100% |
| `silver-birch` | `0xdfb81f949dd68314` | `0x0a5490cd26f09be7` | `0x6a5a63c3bab80675` | `0x0000000000000000` | `0xd13fe6ab1ce3ec94` | ✅ 100% |
| `weeping-willow` | `0x576b98e24ffb8d63` | `0xec811ef674def7fe` | `0xf940e17e13209118` | `0x0000000000000000` | `0xd28d801439943b54` | ✅ 100% |
| `date-palm` | `0xf7e2b95938d18851` | `0xa47571682ffd4a68` | `0x893bdbc977fdd597` | `0x0000000000000000` | `0xdbb65601ed587612` | ✅ 100% |
| `yoshino-cherry` | `0x9e4d1d5c84a01d83` | `0x54a7b94933555a38` | `0xe23020bd08f7d300` | `0x68ac334e37f73297` | `0xb5fbe6494bc22d3c` | ✅ 100% |
| `telperion` | `0x7366aa137eeda0ba` | `0x858800773c44801b` | `0x6656afc094c9478a` | `0xc735e51dc0c53a40` | `0xe58b7386b3d970f3` | ✅ 100% |
| `laurelin` | `0x2fcf5f58041682f4` | `0x0b628a8eb60839e3` | `0x40c74824efaea57b` | `0x70666ce9ce75b6dd` | `0xcd1739ec486ca082` | ✅ 100% |
