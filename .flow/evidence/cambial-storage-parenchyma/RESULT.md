# Cambial Water-Storage Parenchyma — Result

Spec: [cambial-storage-parenchyma.md](../../specs/cambial-storage-parenchyma.md)
Base commit: `929bdacd7` (`origin/master`)
Production commit: `2b1db78605bb697cbb0dafd45a98860c1acd74ca` (`2026-12-15T22:27:17+01:00`)

## Provenance & Catalogue Surface

- **Two causal `/traits/wood` rows** (catalogue now 475 rows on wires `0..=474`; 28 guarded `/traits/wood` rows):
  - `/traits/wood/storageParenchyma` — wire `473`, unit `m2/m2`, range `[0, 12]`, default `0`.
  - `/traits/wood/storageFocus` — wire `474`, dimensionless, range `[0, 1]`, default `0.5`.
- **Dormancy & shipped trees:** At `storageParenchyma == 0`, `Arena::storage` stays empty, `Collar::WOOD` is returned, `Segment` remains 136 bytes, and all 12 shipped presets grow bit-identically to `929bdacd7` regardless of `storageFocus`. No shipped `.values` file, arena pin, or renderer/shader file changed, so shipped `space_hash` lines are unchanged from `origin/master`.
- **Gallery capture provenance:** All 27 full-resolution `1024×1024` PNGs in `/tmp/telperion-gallery/cambial-storage-parenchyma/` were rendered natively on the NVIDIA GeForce RTX 3080 by `crates/telperion-render/tests/cambial_parenchyma_gallery.rs` (`capture_cambial_parenchyma_gallery`) on `2026-12-15 22:28:41–22:28:48 CET` — strictly after production commit `2b1db78605bb697cbb0dafd45a98860c1acd74ca` (`22:27:17 CET`).

## Measured Metrics

- **Parenchyma physiology & carbon closure** (synthetic pachycaul: European beech wood on Oregon white oak form, seed 42, age 60, `storageFocus = 0.5`; dry density `60 kg/m3` per Chapotin et al. 2006, sapwood respiration rate, green-wood self-weight, zero structural load-bearing):
  - Carbon conservation: `max_eps_flow` and `max_eps_stock` close to `~1e-15` (verified `< 1e-9` across ages 1–60 and across deposit sweeps).
  - Baseline (`storageParenchyma = 0`): collar radius `274 mm`, leaf area `576 m2`.
  - Baobab (`storageParenchyma = 8`): collar radius `515 mm` (**1.9×** dormant baseline collar; **2.9×** its own structural wood), leaf area `236 m2` (honest carbon trade-off: paying for the water-storage cylinder reduces crown mass and height).
  - Upper bound (`storageParenchyma = 12`): collar reaches **3.5×** its own structural wood (tested inside `[2.5, 3.5]` at age 40 without a step off zero).
- **Growth & taper invariants (`parenchyma_tests`, 8/8 passed in `0.34 s` on `2b1db7860`):**
  - Fixed-seed session ages 1–60 lives to 60; every living segment's parenchyma (tracked by `s.key`) is non-decreasing; collar radius never shrinks and grows by `< 25%` per year past age 5.
  - Main-stem radius and swelling are non-increasing up the bole (`1e-9` rounding); no fork `> 2 cm` is wider than its parent (`1e-9`), and thinner twigs stay within `0.5%` (`0.2%` measured at the bound).
  - At `storageFocus >= 0.5`, scaffolds carrying `>= 20%` of crown leaf area retain `> 50%` of their parent stem's swelling.
  - Birch, spruce, oak, palm, synthetic baobab (`focus ∈ {0.0, 0.5, 1.0}`), and a 50/50 birch↔spruce blend build sound wood, roots, and wind rigs; cambium-less `DatePalm` (`secondaryGrowth == 0`) deposits `0` and matches dormant digest bit-for-bit.
  - Swollen collar roots (`collar_tissue`): `wood_radius == 1 / swell < 0.5` and `volume > 1.0`, sizing reach from structural wood and volume from coarse-root carbon in the collar's tissue mix.

## Contact Sheets & Visual Inspection

Every one of the 27 full-resolution `1024×1024` PNGs in `/tmp/telperion-gallery/cambial-storage-parenchyma/` and all four compressed JPEG contact sheets below (`700.2 KiB` total) were inspected directly:

- [compare-sheet.jpg](compare-sheet.jpg) (`1848×1142`, `224.4 KiB`) — Baseline (`deposit = 0.0`) vs Baobab (`deposit = 8.0, focus = 0.5`) at age 60, seed 42: whole, bare, trunk bark close-up, trunk clay close-up.
- [age-sheet.jpg](age-sheet.jpg) (`1848×1142`, `166.3 KiB`) — Ages `5, 15, 30, 60` whole (top) and bare (bottom) in the matched age-60 hero camera.
- [walks-sheet.jpg](walks-sheet.jpg) (`1848×1142`, `207.9 KiB`) — `storageParenchyma` sweep (`0.0 → 2.5 → 6.0 → 12.0` at `focus = 0.5`) top; `storageFocus` sweep (`0.0 caudex → 0.5 bottle → 1.0 baobab` at `deposit = 8.0`) bottom.
- [seeds-sheet.jpg](seeds-sheet.jpg) (`1848×618`, `101.5 KiB`) — Four independent seeds (`1, 7, 13, 42`) bare at age 60, `deposit = 8.0`, `focus = 0.5`.

### Honest Visual Observations

- **Baseline vs Baobab:** The swollen specimen reads immediately as a monumental bottle/baobab trunk with thick, fleshy primary boughs tapering cleanly out of the upper bole (no pinched neck) and a proportionally shorter, more compact crown reflecting the real carbon cost.
- **Growth over time (`age 5 → 15 → 30 → 60`):** The swelling accumulates continuously from a human-height sapling through a bottle-trunked young tree (age 15–30) to a broad mature pachycaul at 60, with persistent lower scaffolds carrying cleanly from year to year.
- **Deposit & focus walks:** Walking `storageParenchyma` from `0.0` to `12.0` widens the bole smoothly without popping while gradually compacting the crown; walking `storageFocus` clearly shifts form from a basal onion/pear caudex (`0.0`, normal upper bole and tall crown), through a bottle bole (`0.5`), to a column-and-scaffold baobab (`1.0`).
- **Seed diversity (`1, 7, 13, 42`):** All four seeds diverge organically in bole height, girth, crown breadth, and primary limb architecture rather than looking like clones.
- **Minor flaws observed (honest record):**
  - **Horizontal crease / step at major branch whorls:** Visible on the wider boles (e.g., upper bole on `compare_baobab_trunk_bark`, mid-bole on `seed_13_bare`, upper whorls on `seed_01_bare`, `seed_07_bare`, `deposit_12.0_bare`, `focus_1.0_bare`). As noted in the spec's Decision Context ("The step at a fork"), conversion draws each segment at its own cross-section; the dormant baseline exhibits the same proportional step at its top whorl, magnified in millimetres by the swollen radius. Easing runs across forks is general conversion work outside this spec.
  - **Blunt/plump root toes in trunk close-up:** In `compare_baobab_trunk_bark` and `compare_baobab_trunk_clay`, the roots read solidly grounded and proportional to the wide collar rather than sprawling or floating, though individual foreground root toes look shorter and plumper than baseline's long slender laterals, and the sweep junction line at the flared collar is visible under flat clay shading.

## Verification & Pre-Existing Master GPU Notes

- **Local checks green on `2b1db7860`:** `cargo fmt --all --check`, `generation_limit_guard`, `compile_size`, `parenchyma_tests` (8/8 in `0.34 s`), `telperion-core --lib`, `telperion-core --no-default-features --lib`, `telperion-tune`, `npm run build` + `node scripts/artifact-budgets.mjs`, `npm test` (557 passed), `npm run typecheck`.
- **Pre-existing local-only `telperion-render` GPU failures (logged in [FRICTION.md](FRICTION.md)):** Five GPU tests fail identically on untouched `master` `929bdacd7` (verified in a separate worktree and `target/`): `forest::felling::tests::gpu::the_log_is_drawn_lying_where_the_fall_put_it`, `forest::foliage_select::tests::fresh_close_view_sizes_output_without_frame_zero_clipping`, `forest` `batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low`, `prefix_lod` `crown_coverage_is_preserved_across_prefixes`, and `thinning` `a_crown_of_small_leaves_draws_fewer_and_covers_the_same`. CI runs without a GPU adapter and verifies all non-adapter suites on the Draft PR.

## Independent Cross-Family Review (`openai/gpt-6.3-astra`)

- `Flow-Review: 77cdd9c763f906281628fd1163840179c7477572 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=4/4 declined=I-S3`
- `Flow-Review: 4c214f701b2367486cc9e88181b39341d341bc30 NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-`
- `Flow-Review: 2b1db78605bb697cbb0dafd45a98860c1acd74ca SHIP round=3 by=openai/gpt-6.3-astra family=other lenses=2/2 declined=-`
