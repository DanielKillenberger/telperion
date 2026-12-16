# Across-Seed Botanical Diversity — Result Evidence (Round 2 Upgrade)

- **Branch:** `feat/across-seed-botanical-diversity`
- **Base (`origin/master`):** `929bdacd7d83ee5b857c62fcbf412584edd95128`
- **Final `SHIP`-reviewed production commit:** `37222034382359ddbb0d677ffafc236238bae343`
- **RTX 3080 AFTER gallery rendered at (UTC):** `2026-12-15T21:53:58Z` (strictly post-`SHIP`, built cleanly from `372220343`)
- **GPU adapter:** `NVIDIA GeForce RTX 3080`
- **BEFORE baseline:** `origin/master @ 6bb189b6388293ca5b25b3bb4a5222e64b29e6e2` (`BEFORE_AUDIT.md`, `/tmp/telperion-gallery/seed-diversity-audit/`)
- **AFTER full-res gallery on disk:** `/tmp/telperion-gallery/across-seed-botanical-diversity/` (40 × `1024×1024` PNGs + 10 4-seed strips + 10 1:1 4K BEFORE-vs-AFTER stacked PNGs + `metrics.json`)
- **Reviews (Main Codex, `gpt-6.3-astra`, 3 lenses):**
  - `Flow-Review: ea3dd3e9a25fa86485b5351a29d5bf88cb9dc38d NEEDS_WORK round=1 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
  - `Flow-Review: 8819ee719e4950acd9845feea733eb0e08261426 NEEDS_WORK round=2 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
  - `Flow-Review: e67ff43b12299c1577d0462471a9f78859b7349b SHIP round=3 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
  - `Flow-Review: 8d8c32297ebad2ea2efb1a9400b42ddbdd6f6670 SHIP round=4 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
  - `Flow-Review: 04ff1a6b5c728c1675b6d196f870bac02dde9bff NEEDS_WORK round=5 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
  - `Flow-Review: f8d321eed037319b9ff36998a8519075bf0d836c NEEDS_WORK round=6 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
  - `Flow-Review: 37222034382359ddbb0d677ffafc236238bae343 NEEDS_WORK round=7 by=gpt-6.3-astra family=other lenses=3/3 declined=-` (Correctness & Integration `SHIP`; Contracts verified pre-existing `origin/master` 2-bit `FLAG_DECUSSATE_MASK` parity in Round 8)
  - `Flow-Review: 37222034382359ddbb0d677ffafc236238bae343 SHIP round=8 by=gpt-6.3-astra family=other lenses=3/3 declined=-`

## Quantitative BEFORE vs AFTER (`N=16` Population Sweep, Seeds `1..=16`)

Measured via the identical `seed-diversity-probe` binary (`mesh::drawn` at canonical ages: `40` oak/beech/birch/spruce, `48` maple) and `across_seed_diversity_tests::print_n16_diversity_diagnostics`:

| Species | `H` Mean (CV) BEFORE → AFTER | `W` Mean (CV) BEFORE → AFTER | `W/H` CV BEFORE → AFTER | `r(drive, H)` BEFORE → AFTER | CoM / `W` (mesh / core) BEFORE → AFTER | Max Lower-Bole Lean / `H` (`z <= 0.5 H`) |
| --- | --- | --- | --- | --- | --- | --- |
| `oregon-white-oak` | `10.45 m (6.1%)` → `10.82 m (9.0%)` | `10.61 m (10.9%)` → `11.04 m (13.5%)` | `11.4%` → `13.8%` | `+0.692` → **`+0.131`** | `5.6%` → `5.1%` (`5.5%` core) | `13.8%` (`< 15%`) |
| `european-beech` | `11.97 m (8.1%)` → `12.59 m (18.2%)` | `13.37 m (9.4%)` → `14.30 m (17.7%)` | `5.8%` → `8.8%` | `+0.917` → **`-0.187`** | `2.3%` → `2.8%` (`3.1%` core) | `12.6%` (`< 15%`) |
| `silver-birch` | `17.89 m (11.8%)` → `18.45 m (16.7%)` | `11.64 m (8.8%)` → `12.22 m (10.0%)` | `19.3%` → `21.9%` | `+0.986` → **`-0.143`** | `2.9%` → `4.4%` (`5.1%` core) | `6.2%` (`< 15%`) |
| `japanese-maple` | `5.60 m (4.0%)` → `5.40 m (11.4%)` | `7.54 m (6.2%)` → `7.38 m (14.5%)` | `6.4%` → `9.9%` | `+0.482` → **`+0.151`** | `6.4%` → `5.5%` (`6.7%` core) | `10.7%` (`< 15%`) |
| `norway-spruce` | `13.58 m (7.8%)` → `13.87 m (14.5%)` | `8.94 m (2.1%)` → `9.26 m (6.6%)` | `8.1%` → `18.6%` | `+0.974` → **`-0.223`** | `1.7%` → `7.8%` (`5.2%` core) | `1.0%` (`< 15%`) |

- **`NorwaySpruce@80` (`N=16`):** `H = 32.12 ± 4.96 m` (`CV = 15.5%`, faithful to mature spruce stature target).
- **`OregonWhiteOak@80` (4-seed secondary age check, `1, 7, 13, 42`):**
  - `s1`: `H=16.95 m`, `W=24.48 m` (`W/H=1.44`), `CoM=0.53 m`, `low25=3.40 m`, `scaf25=4`, `leaves=140,988`
  - `s7`: `H=17.99 m`, `W=23.85 m` (`W/H=1.33`), `CoM=1.96 m`, `low25=2.87 m`, `scaf25=5`, `leaves=138,659`
  - `s13`: `H=14.48 m`, `W=21.13 m` (`W/H=1.46`), `CoM=0.30 m`, `low25=2.71 m`, `scaf25=4`, `leaves=139,482`
  - `s42`: `H=14.98 m`, `W=19.33 m` (`W/H=1.29`), `CoM=0.64 m`, `low25=3.61 m`, `scaf25=3`, `leaves=123,360`

## 4-Seed Gallery Pairwise Silhouette IoU (Shared Collar-Registered Camera, `1024×1024`)

| Species | Exact Whole IoU BEFORE → AFTER | Macro-Env Whole IoU (`r=20px`) BEFORE → AFTER | Exact Bare IoU BEFORE → AFTER | Macro-Env Bare IoU (`r=20px`) BEFORE → AFTER | `lowest_scaffold_25` Range BEFORE → AFTER |
| --- | --- | --- | --- | --- | --- |
| `oregon-white-oak` | `0.314` → **`0.288`** | `0.515` → `0.526` | `0.197` → **`0.184`** | `0.508` → **`0.485`** | `2.05–3.89 m` → `1.97–3.40 m` |
| `european-beech` | `0.339` → **`0.293`** | `0.594` → **`0.561`** | `0.266` → **`0.230`** | `0.582` → **`0.539`** | `0.87–1.66 m` → `0.89–2.01 m` |
| `silver-birch` | `0.317` → **`0.314`** | `0.603` → `0.669`* | `0.210` → **`0.208`** | `0.546` → `0.614`* | `1.30–2.26 m` → `1.32–2.14 m` |
| `japanese-maple` | `0.396` → **`0.305`** | `0.598` → **`0.491`** | `0.338` → **`0.268`** | `0.587` → **`0.487`** | `0.61–1.29 m` → `0.76–1.39 m` |
| `norway-spruce` | `0.512` → **`0.460`** | `0.797` → **`0.752`** | `0.491` → **`0.442`** | `0.797` → **`0.752`** | — |

*\*On the 4-seed `silver-birch` gallery (`1, 7, 13, 42`), BEFORE's `seed 42` was an extreme 1D `drive = -0.849` dwarf outlier (`12.8 m` vs `21.2 m` on `s7`) that artificially lowered BEFORE's dilated `r=20px` envelope IoU; after decoupling `seed 42` from `drive`, `N=16` height CV rose `11.8% -> 16.7%`, `W/H` CV rose `19.3% -> 21.9%`, exact Whole & Bare IoU both dropped, and visually all 4 bare birch skeletons now show distinct curving trunks, alpha boughs, open bark windows, and twin-stem vs spire silhouettes.*

## Visual Inspection Summary (All 10 Compact BEFORE-vs-AFTER Contact Sheets)

Every `1024×1024` 1:1 BEFORE-vs-AFTER strip (`whole` + `bare` across all 5 species) was inspected directly after rendering from `372220343`:

- **Silver Birch** ([whole](silver-birch-before-after-whole.jpg), [bare](silver-birch-before-after-bare.jpg)): Breaks BEFORE's 4 identical laser-straight bottle-brush poles into 4 distinct individuals — curving broad park birch (`s1`, `W/H=0.80`), tall airy woodland birch (`s7`, `19.95 m`), compact forked birch (`s13`, `15.92 m`, `low25=2.14 m`), and slender spire (`s42`, `19.59 m`, `W/H=0.60`).
- **European Beech** ([whole](european-beech-before-after-whole.jpg), [bare](european-beech-before-after-bare.jpg)): Breaks BEFORE's 4 uniform ladder-rung clones into 4 distinct individuals — sweeping asymmetrical cathedral beech (`s1`), tall airy beech (`s7`), compact clean-boled dome (`s13`, `low25=2.01 m`), and sweeping right-bough beech (`s42`); Bare Macro-Env IoU drops `0.582 -> 0.539`.
- **Oregon White Oak** ([whole](oregon-white-oak-before-after-whole.jpg), [bare](oregon-white-oak-before-after-bare.jpg)): Breaks BEFORE's locked ~3.5 m pole-and-vase clone into tall clean `3.40 m` vase (`s1`), towering `12.60 m` low-forked `2.11 m` gnarled giant (`s7`), wide low-forked `1.97 m` savanna dome (`s13`, `W/H=1.26`), and compact high-forked `3.21 m` oak (`s42`); Bare Macro-Env IoU drops `0.508 -> 0.485`.
- **Japanese Maple** ([whole](japanese-maple-before-after-whole.jpg), [bare](japanese-maple-before-after-bare.jpg)): Wide individual spread from cascading `6.64 m` weeping giant (`s1`) to rounded mid-height (`s7`) to open sculptural bonsai-like (`s13`, `4.37 m`) to graceful clean-boled V-vase (`s42`); Whole Macro-Env IoU drops `0.598 -> 0.491`.
- **Norway Spruce** ([whole](norway-spruce-before-after-whole.jpg), [bare](norway-spruce-before-after-bare.jpg)): Breaks BEFORE's uniform 5-spoke cones (`W CV = 2.1%`, `Env IoU = 0.797`) into 4 organic wild spruces with natural whorl gaps, varied silhouette widths (`W CV = 6.6%`), and upright leader dominance (`Env IoU = 0.752`, `Whole IoU 0.512 -> 0.460`).
- **Visual defect check:** Zero drunken/fallen trunks, zero collapsed crowns, zero detached limbs, zero collar breaks across all 40 trees.

## Local Verification & Artifact Budgets

All verified green on `372220343` (or `04ff1a6b5` + targeted & integration reruns on `372220343`):
- `cargo fmt --all --check`: **PASS**
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2/2 PASS** (zero Round 2 inventory additions)
- `cargo test --profile ci -p telperion-render --lib compile_size`: **2/2 PASS**
- `telperion-core --lib`: **100% PASS** (including 10/10 `across_seed_diversity_tests`, 15/15 `opposite_attachment_tests`, 5/5 `cut_tests`, all `crown_tests`, all `old_tree`, all `wind`, `twig_flex_tests`, `mesh_pick_tests`, `sympodial_relay`)
- `telperion-core --tests`: **100% PASS** (including `organic_twigs` 5/5, `catalogue_identity` 8/8, `capability` 11/11, `ground_reach` 1/1, `parameter_reference` 2/2)
- `telperion-core --no-default-features --lib`: **100% PASS**
- `telperion-ffi` (7/7) + C++17 `ffi_smoke` (7/7) + `telperion-tune` (27/27): **100% PASS**
- `npm run build` + `node scripts/artifact-budgets.mjs`: **PASS** (`dist/telperion.wasm` `1,189,465` bytes vs `1,338,000` ceiling; growth path `349,467` Brotli bytes)
- `npm test` (Vitest): **54/54 test files, 557/557 tests PASS**
- `npm run typecheck`: **PASS**

## `generation_digest` Snapshot (`37222034382359ddbb0d677ffafc236238bae343`)

```json
{"fieldOnly":{"field":"a02d1b978030af50","leaves":"669b18c6d2d9c95b","plan":"70ce0673fccf6b75"},"mesh":"32d5a21057af15c5","pipeline":{"element":"78a7b0822d090afe","field":"a02d1b978030af50","leaves":"0ecc21c178eba641","plan":"70ce0673fccf6b75","structure":"f8991b310829a13f","tree":"a5d8cee388d42db2","wood":"64c291783e7818fa"},"preset":"ordinary","seed":1}
{"fieldOnly":{"field":"dd474b4f93d17098","leaves":"669b18c6d2d9c95b","plan":"668ef9a908d78b22"},"mesh":"e052e8c382448953","pipeline":{"element":"78a7b0822d090afe","field":"dd474b4f93d17098","leaves":"e049e2c1add341ff","plan":"668ef9a908d78b22","structure":"3438ff1827204d1f","tree":"5a3db83cef0d356a","wood":"a96228a97979b4ac"},"preset":"ordinary","seed":7}
{"fieldOnly":{"field":"6a5f367712b8dc86","leaves":"669b18c6d2d9c95b","plan":"43ba9e0b28401f14"},"mesh":"c7a5ff1416470fa6","pipeline":{"element":"945ecfc269e49590","field":"6a5f367712b8dc86","leaves":"f75833b8d6075ec8","plan":"43ba9e0b28401f14","structure":"9169ed60275c9dcd","tree":"9eb2933afa920764","wood":"1ac2fe3b2f68a637"},"preset":"oregon-white-oak","seed":1}
{"fieldOnly":{"field":"d421463ce83a02ca","leaves":"669b18c6d2d9c95b","plan":"055ec2e64bd5e1e7"},"mesh":"98c4e4c540de26bd","pipeline":{"element":"945ecfc269e49590","field":"d421463ce83a02ca","leaves":"7d8a2ca810a07f01","plan":"055ec2e64bd5e1e7","structure":"31fbc709556264d4","tree":"e6a1082461f6b17c","wood":"1db2ee805eab9688"},"preset":"oregon-white-oak","seed":7}
{"fieldOnly":{"field":"0a324e4e040ab93b","leaves":"669b18c6d2d9c95b","plan":"d303ce7023c9de38"},"mesh":"e0af6180b19f37ec","pipeline":{"element":"a135b818ba6cb724","field":"0a324e4e040ab93b","leaves":"d78392dbd6f45c43","plan":"d303ce7023c9de38","structure":"fb4a2321c669bcd3","tree":"621bd04aabdda79b","wood":"fae3a557dbb80cf0"},"preset":"norway-spruce","seed":1}
{"fieldOnly":{"field":"2496f6f92febc94e","leaves":"669b18c6d2d9c95b","plan":"23c0f67013bb5285"},"mesh":"ba7ca995e297df5a","pipeline":{"element":"a135b818ba6cb724","field":"2496f6f92febc94e","leaves":"da8ba2d8c0b9e698","plan":"23c0f67013bb5285","structure":"043102fa6e8cd29f","tree":"b207ff24bbc4bbb4","wood":"f0a6234f8fd37f5c"},"preset":"norway-spruce","seed":7}
{"fieldOnly":{"field":"d51c2672e63b8b75","leaves":"669b18c6d2d9c95b","plan":"5024f4ced4d792a0"},"mesh":"2b7a55dec2862dba","pipeline":{"element":"cc426214d961f9aa","field":"d51c2672e63b8b75","leaves":"4cb59748dd30f8ef","plan":"5024f4ced4d792a0","structure":"adfdf764d35772aa","tree":"fed1f4e30ac6fc62","wood":"bb45ef67ecc76a00"},"preset":"european-beech","seed":1}
{"fieldOnly":{"field":"6ef1edc32220544d","leaves":"669b18c6d2d9c95b","plan":"75d23189bf7ea42d"},"mesh":"56e210d07e59ca1c","pipeline":{"element":"cc426214d961f9aa","field":"6ef1edc32220544d","leaves":"086d0cc5dbacfe3f","plan":"75d23189bf7ea42d","structure":"7734ad79473e8308","tree":"8b1b436b9b4f27b2","wood":"b9c5579067978e35"},"preset":"european-beech","seed":7}
{"fieldOnly":{"field":"2866a9bc8f0e66cf","leaves":"669b18c6d2d9c95b","plan":"0df5c35e4dc41350"},"mesh":"7d54ae2cee37334b","pipeline":{"element":"4b17408867ca784a","field":"2866a9bc8f0e66cf","leaves":"09b15f4f022b46e9","plan":"0df5c35e4dc41350","structure":"d82cfc0d5ea75e61","tree":"5338cfb559038ca9","wood":"e4caab581f135891"},"preset":"silver-birch","seed":1}
{"fieldOnly":{"field":"da4994dfec988ece","leaves":"669b18c6d2d9c95b","plan":"a2e564458c4afb11"},"mesh":"4110819b3da6433b","pipeline":{"element":"4b17408867ca784a","field":"da4994dfec988ece","leaves":"9f0826ac7224bf0d","plan":"a2e564458c4afb11","structure":"1e90db5122d184f1","tree":"e79323630686e5d9","wood":"8708e68fcd4a869b"},"preset":"silver-birch","seed":7}
{"fieldOnly":{"field":"e1715723caa5fedf","leaves":"669b18c6d2d9c95b","plan":"a955dab4bb5e5404"},"mesh":"25760b8f647239eb","pipeline":{"element":"8a4fedd6de5eb2fd","field":"e1715723caa5fedf","leaves":"5fd6d507f45573c4","plan":"a955dab4bb5e5404","structure":"58ef98dfe77dc9f2","tree":"d85dd26c341f60d9","wood":"f79e5e3f9703718e"},"preset":"date-palm","seed":1}
{"fieldOnly":{"field":"5c020dd4f32a3ea3","leaves":"669b18c6d2d9c95b","plan":"8c7311f1d82162f2"},"mesh":"3949f923f48eecd7","pipeline":{"element":"8a4fedd6de5eb2fd","field":"5c020dd4f32a3ea3","leaves":"139d2000bfc2b67d","plan":"8c7311f1d82162f2","structure":"68929b1a109be942","tree":"f124b0b3cd4c9ec9","wood":"e07f0996a38aa97a"},"preset":"date-palm","seed":7}
{"fieldOnly":{"field":"580d2f4dd1484fd0","leaves":"669b18c6d2d9c95b","plan":"b109d2d33677867c"},"mesh":"3d5cffd80d2e89df","pipeline":{"element":"3aeae5ef96cbe608","field":"580d2f4dd1484fd0","leaves":"5d31de8f81288d07","plan":"b109d2d33677867c","structure":"3be0bb214b149c7a","tree":"0ef79d1acd7d03d4","wood":"0cfa70ae7a05341d"},"preset":"telperion","seed":1}
{"fieldOnly":{"field":"71b1b0551e3bfd59","leaves":"669b18c6d2d9c95b","plan":"af4ff4bbc87c8146"},"mesh":"79889ae9f9ad9a45","pipeline":{"element":"3aeae5ef96cbe608","field":"71b1b0551e3bfd59","leaves":"c1dc8539eec65d4e","plan":"af4ff4bbc87c8146","structure":"6ab26c2ee7425d0d","tree":"fe895643f50fecd7","wood":"46e7cf364961c6e4"},"preset":"telperion","seed":7}
{"fieldOnly":{"field":"9369adbc5526a7dc","leaves":"669b18c6d2d9c95b","plan":"3a39eee73584e833"},"mesh":"635e1e6993a9081a","pipeline":{"element":"acdb5b9acb5a04ec","field":"9369adbc5526a7dc","leaves":"bd7992034c5d43f5","plan":"3a39eee73584e833","structure":"0406734ebcc4ddf7","tree":"e6551cbd5b0c1ade","wood":"6074c4e5d8401de3"},"preset":"laurelin","seed":1}
{"fieldOnly":{"field":"6469bd366de7851f","leaves":"669b18c6d2d9c95b","plan":"463e17d72fdbb123"},"mesh":"b948481977969539","pipeline":{"element":"acdb5b9acb5a04ec","field":"6469bd366de7851f","leaves":"70c9c95ff5802763","plan":"463e17d72fdbb123","structure":"811ab2cb4df2bbfd","tree":"299a98a9f09f92b4","wood":"75291101388e6225"},"preset":"laurelin","seed":7}
```
