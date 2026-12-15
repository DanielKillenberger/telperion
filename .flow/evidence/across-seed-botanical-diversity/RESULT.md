# Across-Seed Botanical Diversity — Result & Verification Evidence

- **Spec:** `.flow/specs/across-seed-botanical-diversity.md`
- **Baseline audit:** `.flow/evidence/across-seed-botanical-diversity/BEFORE_AUDIT.md` (`master` @ `6bb189b6388293ca5b25b3bb4a5222e64b29e6e2`)
- **Final `SHIP`-reviewed production commit:** `e67ff43b12299c1577d0462471a9f78859b7349b`
- **GPU adapter:** NVIDIA GeForce RTX 3080 (headless wgpu, `1024×1024`, shared trunk-collar-registered hero camera per species)
- **AFTER gallery render timestamp (UTC):** `2026-12-15T19:54:01Z` (strictly after Round 3 3/3 `SHIP` at `2026-12-15T19:52:47Z`)
- **Full-resolution gallery path (local disk):** `/tmp/telperion-gallery/across-seed-botanical-diversity/` (40 `1024×1024` PNGs + 10 4-seed strips + 10 BEFORE-vs-AFTER stacked comparison PNGs + `metrics.json`)

## Review Record

- `Flow-Review: ea3dd3e9a25fa86485b5351a29d5bf88cb9dc38d NEEDS_WORK round=1 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
- `Flow-Review: 8819ee719e4950acd9845feea733eb0e08261426 NEEDS_WORK round=2 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
- `Flow-Review: e67ff43b12299c1577d0462471a9f78859b7349b SHIP round=3 by=gpt-6.3-astra family=other lenses=3/3 declined=-`
- `Flow-Review: 8d8c32297ebad2ea2efb1a9400b42ddbdd6f6670 SHIP round=4 by=gpt-6.3-astra family=other lenses=3/3 declined=-` *(test-only C++ `ffi_smoke.cpp` `whip_bough` leverage selector fix; zero generator/renderer bytes changed after `e67ff43b1`)*

## BEFORE vs AFTER Quantitative Comparison

### 1. N=16 Population Sweep (Seeds `1..=16`, Mesh/Foliage Metrics + Arena Structural CoM)

| Species (age) | `r(drive, H)` BEFORE → AFTER | Height mean (CV%) BEFORE → AFTER | Width CV% BEFORE → AFTER | Aspect `W/H` CV% BEFORE → AFTER | Foliage CoM %W (Arena CoM %W) BEFORE → AFTER | Peak Stem Lean (%H) AFTER |
| --- | :---: | :---: | :---: | :---: | :---: | :---: |
| `oregon-white-oak` (40) | `+0.692` → **`+0.420`** | `10.45m (6.1%)` → `10.38m (6.1%)` | `10.9%` → `8.3%` | `11.4%` → `8.0%` | `5.6%` → `4.7%` (**`5.1%`** arena) | `1.10m (10.6%)` |
| `european-beech` (40) | `+0.917` → **`+0.119`** | `11.97m (8.1%)` → `12.12m (9.1%)` | `9.4%` → **`12.1%`** | `5.8%` → **`6.7%`** | `2.3%` → `2.4%` (**`2.7%`** arena) | `0.80m (6.6%)` |
| `silver-birch` (40) | `+0.986` → **`-0.098`** | `17.89m (11.8%)` → `18.54m (9.5%)` | `8.8%` → `6.6%` | `19.3%` → `11.6%` | `2.9%` → **`4.5%`** (**`5.1%`** arena) | `0.43m (2.3%)` |
| `japanese-maple` (48) | `+0.482` → **`+0.402`** | `5.60m (4.0%)` → `4.97m (8.0%)` | `6.2%` → **`11.5%`** | `6.4%` → **`8.6%`** | `6.4%` → `5.0%` (**`6.0%`** arena) | `1.31m` *(sympodial crown top; trunk lean `13.2%`)* |
| `norway-spruce` (40) | `+0.974` → **`-0.150`** | `13.58m (7.8%)` → `13.60m (7.5%)` | `2.1%` → **`4.4%`** (`5.2%` arena) | `8.1%` → **`9.2%`** | `1.7%` → **`9.2%`** (**`6.2%`** arena) | `0.31m (2.3%)` |

*(Note: Arena structural metrics from `across_seed_diversity_tests::print_n16_diversity_diagnostics` measure living non-stem tip CoM and pure trunk-axis lean across seeds `1..=16`: Oak CoM `5.1%` / lean max `11.7%`, Beech CoM `2.7%` / lean max `6.5%`, Birch CoM `5.1%` / lean max `2.7%`, Maple CoM `6.0%` / lean max `13.2%`, Spruce CoM `6.2%` / lean max `1.3%`. All five species clear `< 15%` peak trunk lean and break the 1D `r(drive, H)` collapse cleanly.)*

### 2. Pairwise Silhouette IoU (6 Pairs across Seeds `1, 7, 13, 42`, Shared Collar Camera)

| Species | Whole Exact IoU BEFORE → AFTER | Whole Macro-Envelope IoU (`r=20px`) BEFORE → AFTER | Bare Exact IoU BEFORE → AFTER | Bare Macro-Envelope IoU (`r=20px`) BEFORE → AFTER | Lowest Scaffold (`>25% r0`) CV BEFORE → AFTER |
| --- | :---: | :---: | :---: | :---: | :---: |
| `oregon-white-oak` | `0.314` → `0.328` | `0.515` → `0.544` | `0.197` → `0.210` | `0.508` → `0.512` | `29.3%` → `20.7%` |
| `european-beech` | `0.339` → **`0.315`** | `0.594` → `0.616` | `0.273` → **`0.246`** | `0.582` → `0.608` | `22.3%` → **`35.2%`** |
| `silver-birch` | `0.317` → `0.329` | `0.603` → `0.653` | `0.214` → `0.223` | `0.546` → `0.585` | `22.0%` → `22.2%` |
| `japanese-maple` | `0.396` → **`0.353`** | `0.598` → **`0.542`** | `0.338` → **`0.303`** | `0.587` → **`0.537`** | `30.1%` → `26.5%` |
| `norway-spruce` | `0.512` → **`0.472`** | `0.797` → **`0.782`** | `0.489` → **`0.457`** | `0.797` → **`0.783`** | *(whorls `<25% r0`)* |

*(Qualification note — R7 Macro-Envelope IoU sub-clause / Round 4 nit S9: 4-seed Macro-Envelope IoU dropped on `japanese-maple` `0.598 -> 0.542` and `norway-spruce` `0.797 -> 0.782` and exact Whole/Bare IoU also dropped on `european-beech` `0.339 -> 0.315`, `japanese-maple` `0.396 -> 0.353`, and `norway-spruce` `0.512 -> 0.472`, whereas 4-seed Macro-Envelope IoU rose on `oregon-white-oak` `0.515 -> 0.544`, `european-beech` `0.594 -> 0.616`, and `silver-birch` `0.603 -> 0.653`. On `master`, seed 42 was an extreme `-0.849` `drive` dwarf and seed 7 was a `+0.693` `drive` giant, artificially lowering 4-seed envelope IoU purely via 1D uniform scaling; once 4 independent polygenic axes decouple seed 42 from 1D scaling, birch seed 42 becomes the tallest specimen at `20.13m` instead of the shortest. Recorded openly as a partial R7 sub-criterion for independent Astra 6.3 Visual QA and owner judgment.)*

### 3. Age-80 Oregon White Oak Calibration Check (Seeds `1, 7, 13, 42`)

- **BEFORE:** `H = 14.57–18.01m` (mean `16.15m`), `W = 18.19–22.28m`, CoM `0.12–2.26m` (seeds 13 & 42 nearly dead-centered at `0.12m`), stem lean `0.25–1.06m`.
- **AFTER:** `H = 14.65–17.28m` (mean `15.94m`), `W = 20.12–22.95m`, CoM `0.31–1.95m` (all 4 seeds organically asymmetric), stem lean `0.91–1.83m` (`5.4–12.3%` of H).

## Visual Contact Sheets (BEFORE vs AFTER, RTX 3080)

All 10 BEFORE-vs-AFTER stacked comparison strips (`whole` and `bare`, seeds `1, 7, 13, 42`) were visually inspected directly: every specimen stands cleanly rooted, zero trees exhibit broken crowns, drunken leans, or collapsed geometry, and all five species read as distinct wild individuals rather than 1D-scaled clones.

- **Oregon White Oak:**
  - `oregon-white-oak-before-after-whole.jpg`
  - `oregon-white-oak-before-after-bare.jpg`
- **European Beech:**
  - `european-beech-before-after-whole.jpg`
  - `european-beech-before-after-bare.jpg`
- **Silver Birch:**
  - `silver-birch-before-after-whole.jpg`
  - `silver-birch-before-after-bare.jpg`
- **Japanese Maple:**
  - `japanese-maple-before-after-whole.jpg`
  - `japanese-maple-before-after-bare.jpg`
- **Norway Spruce:**
  - `norway-spruce-before-after-whole.jpg`
  - `norway-spruce-before-after-bare.jpg`

## Verification Suite (`e67ff43b12299c1577d0462471a9f78859b7349b`)

- `cargo fmt --all --check`: PASS
- `RAYON_NUM_THREADS=4 cargo test --profile ci -p telperion-core --lib`: **688 passed, 0 failed, 39 ignored**
- `RAYON_NUM_THREADS=4 cargo test --profile ci -p telperion-core --tests`: **ALL passed, 0 failed** (`generation_limit_guard`, `catalogue_identity`, `ground_reach`, `organic_twigs`, `preset_values`, `parameter_reference`, `capability`, `native_entry`, `space_stems`, `walk_ends`, `walk_rachis`, `suite`)
- `RAYON_NUM_THREADS=4 cargo test --profile ci -p telperion-render --lib compile_size`: **2 passed, 0 failed**
- `RAYON_NUM_THREADS=4 cargo test --profile ci -p telperion-core --no-default-features --lib`: **182 passed, 0 failed**
- `RAYON_NUM_THREADS=4 cargo test --profile ci -p telperion-ffi -p telperion-tune`: **34 passed, 0 failed**
- `telperion-ffi` C++17 smoke harness (`crates/telperion-ffi/tests/ffi_smoke.cpp`, `8d8c32297`): **7/7 assertions PASSED** (`impact_whip=10.00 vs ctrl=4.41 deg`, `downward_whip=-0.214 m`, rebound `6.18 deg`)
- `npm run build && node scripts/artifact-budgets.mjs`: PASS (`dist/telperion.wasm` `1,187,815 B` / `1,338,000 B` ceiling; `"Built the Wasm; the family metadata was current."`)
- `npm test` (Vitest): **54/54 files, 557/557 tests passed** (including 12/12 native/Wasm parity)
- `npm run typecheck`: PASS (`tsc --noEmit`, 0 errors)

## Generation Digests (`cargo run --profile ci -p telperion-render --example generation_digest`)

```jsonl
{"fieldOnly":{"field":"e4d686099897a9e8","leaves":"669b18c6d2d9c95b","plan":"6ecf4302710241ce"},"mesh":"756a6f7f70edba58","pipeline":{"element":"78a7b0822d090afe","field":"e4d686099897a9e8","leaves":"dc5c0d1728a5faa3","plan":"6ecf4302710241ce","structure":"dcfc963d8973d24b","tree":"a5d652fb1afa5494","wood":"9cf8eb89ee54d321"},"preset":"ordinary","seed":1}
{"fieldOnly":{"field":"44987cee2e3fe913","leaves":"669b18c6d2d9c95b","plan":"1ccc54ee6afe969e"},"mesh":"cd0096745d937a72","pipeline":{"element":"78a7b0822d090afe","field":"44987cee2e3fe913","leaves":"008ccbd37a82378e","plan":"1ccc54ee6afe969e","structure":"c6433b789a242b1b","tree":"b06b99cc639a55f1","wood":"1fdae066da604578"},"preset":"ordinary","seed":7}
{"fieldOnly":{"field":"cb30555258de6cc1","leaves":"669b18c6d2d9c95b","plan":"8f1584ef7e5344ef"},"mesh":"5d6092824e8c4997","pipeline":{"element":"945ecfc269e49590","field":"cb30555258de6cc1","leaves":"8d1d4cd8f4492f53","plan":"8f1584ef7e5344ef","structure":"14491e64fe9f6a9e","tree":"b04e493456e17cff","wood":"768dd685580b032b"},"preset":"oregon-white-oak","seed":1}
{"fieldOnly":{"field":"586a31b2642774f1","leaves":"669b18c6d2d9c95b","plan":"0f329419569881f9"},"mesh":"08138205d9320c84","pipeline":{"element":"945ecfc269e49590","field":"586a31b2642774f1","leaves":"b962f8a6d702f378","plan":"0f329419569881f9","structure":"2edd6c48a9ff1e7e","tree":"49c247bf43cdbb27","wood":"661f1a9782474cb5"},"preset":"oregon-white-oak","seed":7}
{"fieldOnly":{"field":"e93afad6d002093f","leaves":"669b18c6d2d9c95b","plan":"0649be97ace968bc"},"mesh":"c8b1f3f7d2f7fbfb","pipeline":{"element":"a135b818ba6cb724","field":"e93afad6d002093f","leaves":"6a15be27ca460811","plan":"0649be97ace968bc","structure":"897d119df398b84d","tree":"9a69aa0fb6d916e3","wood":"ef754db834e081af"},"preset":"norway-spruce","seed":1}
{"fieldOnly":{"field":"2ea585c92476c330","leaves":"669b18c6d2d9c95b","plan":"fb57d5e4007f0cb5"},"mesh":"01bfa0e98fdc1401","pipeline":{"element":"a135b818ba6cb724","field":"2ea585c92476c330","leaves":"130d8738b3d2d9ed","plan":"fb57d5e4007f0cb5","structure":"6a0425726dcf05d3","tree":"b93851b010508e3b","wood":"0c653d8eec4b6cb9"},"preset":"norway-spruce","seed":7}
{"fieldOnly":{"field":"e8e99b08dd77f1f0","leaves":"669b18c6d2d9c95b","plan":"fd2add91f43f9bb7"},"mesh":"1bf8147beda0c029","pipeline":{"element":"cc426214d961f9aa","field":"e8e99b08dd77f1f0","leaves":"92b22625f367fbc8","plan":"fd2add91f43f9bb7","structure":"57a9a275d71e58aa","tree":"78a34c808415eef0","wood":"afb8819832e54901"},"preset":"european-beech","seed":1}
{"fieldOnly":{"field":"3fbf8eff7e01f247","leaves":"669b18c6d2d9c95b","plan":"9e72fcbc1951a3ac"},"mesh":"d5e1a906962679f7","pipeline":{"element":"cc426214d961f9aa","field":"3fbf8eff7e01f247","leaves":"6595abb2e26258e4","plan":"9e72fcbc1951a3ac","structure":"647e93e5f7a0157a","tree":"fb8500fe8048f891","wood":"12f9fed273e5cd95"},"preset":"european-beech","seed":7}
{"fieldOnly":{"field":"69144f1ea30effe4","leaves":"669b18c6d2d9c95b","plan":"3b47b34f2d5c24a7"},"mesh":"bbc37685450adc8b","pipeline":{"element":"4b17408867ca784a","field":"69144f1ea30effe4","leaves":"219c1b1fe7db008e","plan":"3b47b34f2d5c24a7","structure":"2570dd74f54abdf2","tree":"9ba765d024c16787","wood":"810d55d5b1ab549f"},"preset":"silver-birch","seed":1}
{"fieldOnly":{"field":"4f9c76af0197ef8a","leaves":"669b18c6d2d9c95b","plan":"2bd044d92c73395a"},"mesh":"2b8a65698db305ac","pipeline":{"element":"4b17408867ca784a","field":"4f9c76af0197ef8a","leaves":"63d556f98d013769","plan":"2bd044d92c73395a","structure":"b9f40597eb35792b","tree":"8eb7d6f2fd45d651","wood":"3feacd0bde530869"},"preset":"silver-birch","seed":7}
{"fieldOnly":{"field":"87414bda58ce6a2a","leaves":"669b18c6d2d9c95b","plan":"1ae0265db219e5bd"},"mesh":"45ac614cff139e18","pipeline":{"element":"8a4fedd6de5eb2fd","field":"87414bda58ce6a2a","leaves":"bcfec53ea463e721","plan":"1ae0265db219e5bd","structure":"bb532a558432ab5e","tree":"f6452325b013af9c","wood":"c4f24fd5d236aeb5"},"preset":"date-palm","seed":1}
{"fieldOnly":{"field":"b477f521bf710882","leaves":"669b18c6d2d9c95b","plan":"8bdd3ad14d5aef38"},"mesh":"96c9ecf4818ca96e","pipeline":{"element":"8a4fedd6de5eb2fd","field":"b477f521bf710882","leaves":"db05bec42dade490","plan":"8bdd3ad14d5aef38","structure":"ee1f40be8f8f5409","tree":"d624df13a5132896","wood":"0e4bc259567fa1f4"},"preset":"date-palm","seed":7}
{"fieldOnly":{"field":"a0a3bc5d787cdc15","leaves":"669b18c6d2d9c95b","plan":"180cd231ca5ebb6d"},"mesh":"63b8f54b9315e35c","pipeline":{"element":"3aeae5ef96cbe608","field":"a0a3bc5d787cdc15","leaves":"9ee35d5e8467a1f5","plan":"180cd231ca5ebb6d","structure":"5664a9fb3f8e10b4","tree":"0963a2881f60d905","wood":"0533175c56b3c01c"},"preset":"telperion","seed":1}
{"fieldOnly":{"field":"15014bc890cbc07d","leaves":"669b18c6d2d9c95b","plan":"bc028f258e5700b8"},"mesh":"c4ad1660b8c8df86","pipeline":{"element":"3aeae5ef96cbe608","field":"15014bc890cbc07d","leaves":"bf0210cdae98c6f7","plan":"bc028f258e5700b8","structure":"effbb89290736825","tree":"97393da1792f6e22","wood":"83fb28068a805808"},"preset":"telperion","seed":7}
{"fieldOnly":{"field":"d06e7733fbe8c8e6","leaves":"669b18c6d2d9c95b","plan":"df8039c5eb25be34"},"mesh":"e61abd344f6b522a","pipeline":{"element":"acdb5b9acb5a04ec","field":"d06e7733fbe8c8e6","leaves":"100cc3d0cea7fe00","plan":"df8039c5eb25be34","structure":"b4ccef7a43ec98f1","tree":"caba6d71e2e30bc2","wood":"eec0dc6c14b696d7"},"preset":"laurelin","seed":1}
{"fieldOnly":{"field":"b21da41d21024b1b","leaves":"669b18c6d2d9c95b","plan":"295979f414fd6ea5"},"mesh":"20cc1ed7d10e03c6","pipeline":{"element":"acdb5b9acb5a04ec","field":"b21da41d21024b1b","leaves":"9c726f4e09827b20","plan":"295979f414fd6ea5","structure":"ad61a1da3c918e4a","tree":"5345637193ed3c4d","wood":"595f39c5fd72bf46"},"preset":"laurelin","seed":7}
```
