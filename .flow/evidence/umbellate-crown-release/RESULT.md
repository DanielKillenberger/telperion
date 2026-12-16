# Determinate Umbellate and Flat-Topped Crown Release — Evidence (`umbellate-crown-release`)

- **Production SHIP commit:** `3a9469f39ad1869d323180e0939fc8658fa25150` (branch `feat/umbellate-crown-release`, based on `origin/master` `98fd21bf037c19f80e3716cca3204cd4a945c849`)
- **Date:** 2026-12-16
- **GPU / Render Host:** NVIDIA GeForce RTX 3080 (Linux, native `wgpu` offscreen `1024×1024`, `UMBELLATE_GALLERY_DIR="$PWD/.flow/evidence/umbellate-crown-release/raw" cargo test --profile ci -p telperion-render --test umbellate_crown_release_gallery -- --ignored --nocapture`, `18.94 s` for all 46 PNGs, asserting `overrun == 0 && scale <= 1.0` on every shot)
- **Full-resolution PNG gallery & walk strips (gitignored):** `.flow/evidence/umbellate-crown-release/raw/` (46 `1024×1024` PNGs + `walk_acacia_strip_{whole,bare}.png` + copies of all 5 contact sheets)

## Contact Sheets (Rendered Fresh on Post-`SHIP` Commit `3a9469f39ad1869d323180e0939fc8658fa25150`)

- [walk-sheet.jpg](walk-sheet.jpg) — Continuous `crownArrest ∈ {0.00, 0.25, 0.50, 0.75, 1.00}` walk on Umbrella Acacia (`seed = 1`, whole + bare)
- [baobab-sheet.jpg](baobab-sheet.jpg) — Madagascar Baobab (*Adansonia grandidieri*, `crownArrest = 0.92`, `storageParenchyma = 11.5`, `storageFocus = 0.90`) across seeds `1, 7, 13, 42` (whole + bare + summit junction close-up)
- [acacia-sheet.jpg](acacia-sheet.jpg) — African Umbrella Acacia (*Vachellia tortilis*, `crownArrest = 0.96`) across seeds `1, 7, 13, 42` (whole + bare)
- [stone-pine-sheet.jpg](stone-pine-sheet.jpg) — Italian Stone Pine (*Pinus pinea*, `crownArrest = 0.85`) across seeds `1, 7, 13, 42` (whole + bare)
- [cedar-lebanon-sheet.jpg](cedar-lebanon-sheet.jpg) — Cedar of Lebanon (*Cedrus libani*, `crownArrest = 0.90`, low `crownClearFrac`) across seeds `1, 7, 13, 42` (whole + bare)

## Measured Metrics (at Production SHIP commit `3a9469f39ad1869d323180e0939fc8658fa25150`)

### Continuous `crownArrest` walk — African Umbrella Acacia (`seed = 1`)

| `crownArrest` | Core `H` | Core `top_flatness` | Spire overshoot | Rendered `H` | Rendered `W` | Curve runs | Leaves | Curve settle (`overrun`, `scale`) |
|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `0.00` | `11.72 m` | `0.510` | `0.00 m` | `12.07 m` | `10.39 m` | 17,273 | 10,566 | `0`, `<= 1.0` |
| `0.25` | `8.21 m` | `0.634` | `0.00 m` | `8.68 m` | `10.02 m` | 16,036 | 9,392 | `0`, `<= 1.0` |
| `0.50` | `7.45 m` | `0.760` | `0.00 m` | `8.02 m` | `9.36 m` | 14,009 | 7,930 | `0`, `<= 1.0` |
| `0.75` | `6.95 m` | `0.835` | `0.00 m` | `7.52 m` | `7.64 m` | 15,260 | 7,662 | `0`, `<= 1.0` |
| `1.00` | `6.58 m` | `0.910` | `0.00 m` | `7.17 m` | `7.95 m` | 17,657 | 8,339 | `0`, `<= 1.0` |

### Across-seed RTX 3080 gallery (`seeds 1, 7, 13, 42`)

| Specimen | Seed | Rendered `H` | Rendered `W` | Curve runs | Leaves |
|---|---:|---:|---:|---:|---:|
| Madagascar Baobab (`ca=0.92`, `sp=11.5`) | 1 | `15.13 m` | `10.27 m` | 8,613 | 7,804 |
| Madagascar Baobab (`ca=0.92`, `sp=11.5`) | 7 | `16.05 m` | `8.25 m` | 11,938 | 10,579 |
| Madagascar Baobab (`ca=0.92`, `sp=11.5`) | 13 | `14.86 m` | `10.22 m` | 15,405 | 14,806 |
| Madagascar Baobab (`ca=0.92`, `sp=11.5`) | 42 | `16.06 m` | `8.41 m` | 15,386 | 11,776 |
| African Umbrella Acacia (`ca=0.96`) | 1 | `7.30 m` | `7.42 m` | 16,665 | 8,125 |
| African Umbrella Acacia (`ca=0.96`) | 7 | `7.24 m` | `7.17 m` | 14,404 | 6,615 |
| African Umbrella Acacia (`ca=0.96`) | 13 | `6.60 m` | `7.06 m` | 16,762 | 7,212 |
| African Umbrella Acacia (`ca=0.96`) | 42 | `7.29 m` | `7.68 m` | 17,718 | 8,646 |
| Italian Stone Pine (`ca=0.85`) | 1 | `11.62 m` | `12.40 m` | 51,303 | 25,161 |
| Italian Stone Pine (`ca=0.85`) | 7 | `11.74 m` | `10.93 m` | 42,618 | 19,939 |
| Italian Stone Pine (`ca=0.85`) | 13 | `10.80 m` | `9.02 m` | 45,348 | 19,518 |
| Italian Stone Pine (`ca=0.85`) | 42 | `11.95 m` | `10.98 m` | 50,857 | 24,351 |
| Cedar of Lebanon (`ca=0.90`) | 1 | `12.94 m` | `17.54 m` | 165,706 | 87,180 |
| Cedar of Lebanon (`ca=0.90`) | 7 | `13.12 m` | `17.17 m` | 161,264 | 88,454 |
| Cedar of Lebanon (`ca=0.90`) | 13 | `11.92 m` | `15.65 m` | 156,716 | 75,887 |
| Cedar of Lebanon (`ca=0.90`) | 42 | `13.36 m` | `15.93 m` | 175,692 | 95,122 |

- **Core structural & conservation assertions (`umbellate_tests`):**
  - Baobab (`seeds 1, 7, 13, 42`): `H = 14.35..15.60 m`, `R0 = 0.52..0.75 m`, `arms = 10..15`, `low_br = 0`, `spire = 0.00 m`, `top_flatness = 0.911..0.954`, 100% monotonic stem-to-bough radius and parenchyma-swell taper (`> 50%` swelling retention on substantial boughs), exact carbon balance (`max_eps_flow < 1e-9`, `max_eps_stock < 1e-9`).
  - Stone Pine (`seed 1`): `H = 11.28 m`, `W = 11.77 m`, `low_br = 0`, `spire = 0.00 m`, `top_flatness = 0.733`.
  - Cedar of Lebanon (`seed 1`): `H = 12.73 m`, `W = 16.77 m`, `aspect = 1.32`, `low_br = 44` (lower horizontal tiers preserved!), `spire = 0.00 m`.

## Visual Inspection Summary (All 5 Contact Sheets + Both 5-Panel Walk Strips + All 4 Baobab Summit Close-Ups Inspected Directly)

- **Continuous walk (`walk-sheet.jpg`, `walk_acacia_strip_{whole,bare}.png`):** Smooth, monotonic progression from a tall excurrent crown at `ca = 0.00` through spreading semi-umbrella crowns at `0.25–0.50` to a crisp razor-flat savanna umbrella at `0.75–1.00`, with zero sudden pops or branch detachments.
- **Madagascar Baobab (`baobab-sheet.jpg` + `baobab_seed{01,07,13,42}_summit.png`):** All 4 seeds exhibit massive smooth reddish-grey parenchyma-swollen bottle columns, zero lower/mid-trunk conifer whorls, zero central spire, and stout fleshy candelabra boughs flaring organically from the summit with continuous junction taper, zero abrupt pipe-to-twig necking, zero floating twigs, and genuinely distinct fork geometry across seeds.
- **African Umbrella Acacia (`acacia-sheet.jpg`):** All 4 seeds show clean slender dark boles, ascending vase primary limbs, and wide flat savanna umbrella canopies with natural across-seed silhouette diversity.
- **Italian Stone Pine (`stone-pine-sheet.jpg`):** All 4 seeds show tall sinuous clear orange-brown trunks topped by dense umbrella parasol pine crowns and zero central spire.
- **Cedar of Lebanon (`cedar-lebanon-sheet.jpg`):** All 4 seeds preserve dramatic lower and mid-trunk horizontal tiers while arresting flat at the tabular summit (zero pointed conifer apex).

## Automated Verification Summary (on `3a9469f39ad1869d323180e0939fc8658fa25150`)

- `cargo fmt --all -- --check`: PASS
- `cargo test --profile ci -p telperion-core --test generation_limit_guard --test parameter_reference --test catalogue_identity --test capability`: PASS (`2/2`, `2/2`, `8/8`, `14/14`)
- `cargo test --profile ci -p telperion-render --lib compile_size`: PASS (`2/2`)
- `cargo test --profile ci -p telperion-core --lib -- umbellate_tests parenchyma_tests basitony_tests crown_tests across_seed_diversity_tests opposite_attachment_tests`: PASS (`71/71`, 1 ignored diagnostic probe; incl. `10/10` `umbellate_tests`)
- `cargo test --profile ci -p telperion-core --no-default-features --lib`: PASS (`216/216`, 7 ignored)
- `UMBELLATE_GALLERY_DIR=... cargo test --profile ci -p telperion-render --test umbellate_crown_release_gallery -- --ignored --nocapture`: PASS (`1/1`, 46 PNGs, `18.94 s`, zero curve overruns)
- `npm run build && node scripts/artifact-budgets.mjs`: PASS (`dist/telperion.wasm = 1,241,618 B` vs ceiling `1,338,000 B`; growth path `364,169` Brotli bytes)
- `npm run typecheck` (`render:build` + `studio-export:build` + `tsc --noEmit`): PASS
- `npm test` (`vitest run`): PASS (`57/57` test files, `628/628` tests)
- `npm run site:build`: PASS
- Invariants verified against `origin/master` (`98fd21bf0`): `size_of::<Segment>() == 136`, `size_of::<SinkCandidate>() == 120`, `size_of::<CommittedNewSeg>() == 152`, zero new `Arena` side tables, zero edits to `presets/` or `crates/telperion-render/src/shaders/`, and exact bit-identical dormancy across all 12 shipped presets at `crownArrest == 0.0`.

## Review Trail (`Main Codex`, `gpt-6.3-astra`)

```
Flow-Review: 0c531ca215f3e076791ddd53fd55b1c6f2ce94f4 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=3/3 declined=-
Flow-Review: 4dc58c6e5341e1ee30d919c95dfe1acb122dc74a NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: 3a9469f39ad1869d323180e0939fc8658fa25150 SHIP round=3 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
```
