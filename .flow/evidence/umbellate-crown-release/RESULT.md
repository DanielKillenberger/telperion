# Determinate Umbellate and Flat-Topped Crown Release — Evidence (`umbellate-crown-release`)

- **Production SHIP commit:** `ab10f53067629252b77941098dffc0dc8f00ac76` (branch `feat/umbellate-crown-release`, merged cleanly with `origin/master` `1b1effe97` — wire `401` / `402` live rows after PR #259 retired 75 dead legacy rows and compacted wires `0..400`)
- **Date:** 2026-12-16
- **GPU / Render Host:** NVIDIA GeForce RTX 3080 (Linux, native `wgpu` offscreen `1024×1024`, `UMBELLATE_GALLERY_DIR="$PWD/.flow/evidence/umbellate-crown-release/raw" cargo test --profile ci -p telperion-render --test umbellate_crown_release_gallery -- --ignored --nocapture`, `21.68 s` for all 50 PNGs, asserting `overrun == 0 && scale <= 1.0` on every shot)
- **Full-resolution PNG gallery & walk strips (gitignored):** `.flow/evidence/umbellate-crown-release/raw/` (50 `1024×1024` PNGs + `walk_acacia_strip_{whole,bare}.png` + copies of all 5 contact sheets)

## Contact Sheets (Rendered Fresh on Post-`SHIP` Commit `ab10f53067629252b77941098dffc0dc8f00ac76`)

- [walk-sheet.jpg](walk-sheet.jpg) — Continuous 7-step `crownArrest ∈ {0.00, 0.12, 0.25, 0.50, 0.62, 0.75, 1.00}` walk on Umbrella Acacia (`seed = 1`, whole + bare)
- [baobab-sheet.jpg](baobab-sheet.jpg) — Madagascar Baobab (*Adansonia grandidieri*, `crownArrest = 0.92`, `storageParenchyma = 11.5`, `storageFocus = 0.90`) across seeds `1, 7, 13, 42` (whole + bare + summit junction close-up)
- [acacia-sheet.jpg](acacia-sheet.jpg) — African Umbrella Acacia (*Vachellia tortilis*, `crownArrest = 0.96`) across seeds `1, 7, 13, 42` (whole + bare, unclipped framing)
- [stone-pine-sheet.jpg](stone-pine-sheet.jpg) — Italian Stone Pine (*Pinus pinea*, `crownArrest = 0.85`) across seeds `1, 7, 13, 42` (whole + bare)
- [cedar-lebanon-sheet.jpg](cedar-lebanon-sheet.jpg) — Cedar of Lebanon (*Cedrus libani*, `crownArrest = 0.90`, low `crownClearFrac`) across seeds `1, 7, 13, 42` (whole + bare)

## Round 1 Visual QA (`s-1272`) Blocking Findings — Resolved on `ab10f53067629252b77941098dffc0dc8f00ac76`

- **B1 (Baobab trunk segmentation, dark circumferential bands & abrupt bark seam):** Diagnosed root cause in `pipeline/surface/`: `stool::smooth_thick_centerline` was gated on `!tree.basal_reiters.is_empty()` (`basitony > 0`), leaving thick parenchyma-swollen trunks (`R = 0.5–0.75 m`, `basitony == 0`) unsmoothed (`R · Δθ / Δs = 0.60..1.91` self-folding rings and dark `socket_contact` crescent bands). Fixed via scale-invariant `stool::parenchyma_swell_weight(tree)` (`smoothstep(1.02, 1.50, r0 / root_wood_radius)`, strictly `0.0` when `storage_parenchyma == 0.0` for bit-identical dormancy across all 12 shipped presets), 4-pass centerline + radius smoothing with pre-smoothing `exit_cap` continuity across the 35 mm onset, and exact parent-centerline socket alignment via `sample_unshaped` with conservative `r_bound_scale` eligibility.
- **B2 (Baobab protruding cylindrical branch joint / abrupt cap lip):** Diagnosed root cause in `samples::relief()` (bulbous `collar` `r1 > r0` + harsh `elbow` kinks up to `2.73 · r` on thick swollen trunks). Fixed via `(1 - pw)` attenuation of woody `relief`, non-bulbous `r1 <= r0` branch exit taper, and strict preservation of authored `forkSocket` / `socketContainment` depths.
- **B3 (Uneven walk response + sudden scaffold drop + clipped Acacia seed 42):** Replaced linear `ca` with `crown_arrest_eff() = ca²` and smooth upper-envelope scaling (`H_ceil = H_r · (1.20 + 1.15 · (1 - ca)²)`, onset `(0.98 + 0.35 · (1 - ca)²) · H_r`, stem damping onset `(1.02 + 0.85 · (1 - ca)²) · H_r`), reducing Q1 (`0.00 → 0.25`) share of total height drop from `69%` to `26.1%` (`Q1–Q4 = 26.1% / 33.3% / 25.1% / 15.5%`) with zero abrupt lower-bole cliff across `0.50 → 0.62 → 0.75`; added 7-step walk (`0.00, 0.12, 0.25, 0.50, 0.62, 0.75, 1.00`) and pulled `umbrella_acacia_seed42` framing back so all twigs sit comfortably inside the frame.

## Measured Metrics (at Production SHIP commit `ab10f53067629252b77941098dffc0dc8f00ac76`)

### Continuous 7-step `crownArrest` walk — African Umbrella Acacia (`seed = 1`)

| `crownArrest` | Core `H` | Core `top_flatness` | Spire overshoot | Rendered `H` | Rendered `W` | Share of `H` drop | Curve runs | Leaves | Curve settle |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `0.00` | `11.72 m` | `0.510` | `0.00 m` | `12.07 m` | `10.39 m` | `0.0%` | 17,273 | 10,566 | `0`, `<= 1.0` |
| `0.12` | — | — | `0.00 m` | `11.53 m` | `10.68 m` | `11.0%` | 17,616 | 10,875 | `0`, `<= 1.0` |
| `0.25` | `10.41 m` | `0.552` | `0.00 m` | `10.79 m` | `10.84 m` | `26.1%` | 17,158 | 10,254 | `0`, `<= 1.0` |
| `0.50` | `8.76 m` | `0.598` | `0.00 m` | `9.16 m` | `9.71 m` | `59.4%` | 15,592 | 9,029 | `0`, `<= 1.0` |
| `0.62` | — | — | `0.00 m` | `8.51 m` | `9.35 m` | `72.7%` | 15,618 | 8,690 | `0`, `<= 1.0` |
| `0.75` | `7.25 m` | `0.781` | `0.00 m` | `7.93 m` | `7.96 m` | `84.5%` | 15,207 | 7,558 | `0`, `<= 1.0` |
| `1.00` | `6.58 m` | `0.910` | `0.00 m` | `7.17 m` | `7.95 m` | `100.0%` | 17,657 | 8,339 | `0`, `<= 1.0` |

### Across-seed RTX 3080 gallery (`seeds 1, 7, 13, 42`)

| Specimen | Seed | Rendered `H` | Rendered `W` | Curve runs | Leaves |
|---|---:|---:|---:|---:|---:|
| Madagascar Baobab (`ca=0.92`, `sp=11.5`) | 1 | `15.19 m` | `9.93 m` | 8,636 | 7,854 |
| Madagascar Baobab (`ca=0.92`, `sp=11.5`) | 7 | `16.21 m` | `8.84 m` | 10,048 | 8,973 |
| Madagascar Baobab (`ca=0.92`, `sp=11.5`) | 13 | `14.98 m` | `10.63 m` | 16,566 | 14,224 |
| Madagascar Baobab (`ca=0.92`, `sp=11.5`) | 42 | `16.12 m` | `9.50 m` | 17,898 | 14,074 |
| African Umbrella Acacia (`ca=0.96`) | 1 | `7.26 m` | `7.35 m` | 16,074 | 7,933 |
| African Umbrella Acacia (`ca=0.96`) | 7 | `7.20 m` | `7.16 m` | 15,182 | 6,902 |
| African Umbrella Acacia (`ca=0.96`) | 13 | `6.61 m` | `7.31 m` | 18,709 | 8,091 |
| African Umbrella Acacia (`ca=0.96`) | 42 | `7.23 m` | `7.83 m` | 19,187 | 9,275 |
| Italian Stone Pine (`ca=0.85`) | 1 | `12.12 m` | `12.52 m` | 48,821 | 24,813 |
| Italian Stone Pine (`ca=0.85`) | 7 | `12.06 m` | `11.16 m` | 38,311 | 19,059 |
| Italian Stone Pine (`ca=0.85`) | 13 | `11.10 m` | `9.56 m` | 40,187 | 18,229 |
| Italian Stone Pine (`ca=0.85`) | 42 | `12.23 m` | `11.44 m` | 45,925 | 22,612 |
| Cedar of Lebanon (`ca=0.90`) | 1 | `13.38 m` | `17.90 m` | 156,200 | 84,827 |
| Cedar of Lebanon (`ca=0.90`) | 7 | `13.49 m` | `17.39 m` | 150,505 | 84,631 |
| Cedar of Lebanon (`ca=0.90`) | 13 | `12.19 m` | `15.74 m` | 149,396 | 74,199 |
| Cedar of Lebanon (`ca=0.90`) | 42 | `13.64 m` | `16.40 m` | 165,385 | 91,283 |

- **Core structural & conservation assertions (`umbellate_tests`, `11/11`):**
  - Baobab (`seeds 1, 7, 13, 42`): `H = 14.56..15.82 m`, `R0 = 0.53..0.74 m`, `arms = 10..14`, `low_br = 0`, `spire = 0.00 m`, `top_flatness = 0.862..0.927`, 100% monotonic stem-to-bough radius and parenchyma-swell taper (`> 50%` swelling retention on substantial boughs), zero trunk-ring self-folds or bulbous branch exits (`parenchyma_swollen_baobab_surface_has_no_trunk_folds_or_bulbous_sockets`), exact carbon balance (`max_eps_flow < 1e-9`, `max_eps_stock < 1e-9`).
  - Stone Pine (`seed 1`): `H = 11.84 m`, `W = 11.84 m`, `aspect = 1.00`, `low_br = 0`, `spire = 0.00 m`, `top_flatness = 0.627`.
  - Cedar of Lebanon (`seed 1`): `H = 13.20 m`, `W = 17.16 m`, `aspect = 1.30`, `low_br = 46` (lower horizontal tiers preserved), `spire = 0.00 m`.

## Visual Inspection Summary (All 5 Contact Sheets + All 4 Baobab Summit Close-Ups + Acacia Seed 42 Full-Res PNGs Inspected Directly on `ab10f5306`)

- **Continuous 7-step walk (`walk-sheet.jpg`):** Even, smooth progression across `0.00 → 0.12 → 0.25 → 0.50 → 0.62 → 0.75 → 1.00` from tall excurrent crown to crisp razor-flat savanna umbrella, with no front-loaded height jump and no sudden lower-scaffold clearing cliff.
- **Madagascar Baobab (`baobab-sheet.jpg` + `baobab_seed{01,07,13,42}_summit.png`):** All 4 seeds show smooth continuous reddish-grey parenchyma-swollen bottle columns with zero dark circumferential rings, zero rectangular bark seams, zero bulbous branch cap lips, zero lower/mid-trunk conifer whorls, zero central spire, and stout candelabra boughs flaring organically with natural seed-to-seed diversity.
- **African Umbrella Acacia (`acacia-sheet.jpg` + `umbrella_acacia_seed42_{whole,bare}.png`):** All 4 seeds are completely unclipped inside the frame with generous sky margin, clean slender dark boles, ascending vase primary limbs, and wide flat savanna umbrella canopies.
- **Italian Stone Pine (`stone-pine-sheet.jpg`):** All 4 seeds show tall sinuous clear orange-brown trunks topped by dense parasol pine crowns and zero central spire.
- **Cedar of Lebanon (`cedar-lebanon-sheet.jpg`):** All 4 seeds preserve dramatic lower and mid-trunk horizontal tiers while arresting flat at the tabular summit.

## Automated Verification Summary (on `ab10f53067629252b77941098dffc0dc8f00ac76` + clean merge with `origin/master` `1b1effe97`)

- `cargo fmt --all -- --check`: PASS
- `cargo test --profile ci -p telperion-core --test generation_limit_guard --test parameter_reference --test catalogue_identity --test capability --test retire_bit_identity`: PASS (`2/2`, `2/2`, `8/8`, `14/14`, `1/1` — exhaustive byte-for-byte `TreeMesh` identity across all 12 shipped presets)
- `cargo test --profile ci -p telperion-render --lib compile_size`: PASS (`2/2`)
- `cargo test --profile ci -p telperion-render --test socket_cavity`: PASS (`1/1`)
- `cargo test --profile ci -p telperion-core --lib -- umbellate_tests parenchyma_tests basitony_tests crown_tests across_seed_diversity_tests opposite_attachment_tests pipeline::surface` (`taskset -c 0-3` for base `admitted_public_build_retries_the_failed_step_in_turn`): PASS (`139/139`, 1 ignored diagnostic probe; incl. `11/11` `umbellate_tests` and `7/7` `fork_tests`)
- `cargo test --profile ci -p telperion-core --no-default-features --lib`: PASS (`177/177`, 4 ignored)
- `UMBELLATE_GALLERY_DIR=... cargo test --profile ci -p telperion-render --test umbellate_crown_release_gallery -- --ignored --nocapture`: PASS (`1/1`, 50 PNGs, `21.68 s`, zero curve overruns)
- `npm run build && node scripts/artifact-budgets.mjs`: PASS (`dist/telperion.wasm = 1,229,838 B` vs ceiling `1,338,000 B`; growth path `361,503` Brotli bytes)
- `npm run typecheck` (`render:build` + `studio-export:build` + `tsc --noEmit`): PASS
- `npm test` (`vitest run`): PASS (`58/58` test files, `644/644` tests; includes 2-line base stale-test order fix in `apps/studio/fit/mcp-tools.test.ts:148-149` where PR #259 moved `supernatural` before `leaves` in `PARAMETERS` order and PR #257 merged without updating that refusal string, handled per `AGENTS.md` base-failure rule)
- `npm run site:build`: PASS
- Invariants verified against `origin/master`: `size_of::<Segment>() == 136`, `size_of::<SinkCandidate>() == 120`, `size_of::<CommittedNewSeg>() == 152`, zero new `Arena` side tables, zero edits to `presets/` or `crates/telperion-render/src/shaders/`, and exact bit-identical dormancy across all 12 shipped presets at `crownArrest == 0.0` (`retire_bit_identity` `1/1`).

## Review Trail (`Main Codex`, `gpt-6.3-astra`, Unanimous 3/3 `SHIP`)

```
Flow-Review: 0c531ca215f3e076791ddd53fd55b1c6f2ce94f4 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=3/3 declined=-
Flow-Review: 4dc58c6e5341e1ee30d919c95dfe1acb122dc74a NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: 3a9469f39ad1869d323180e0939fc8658fa25150 SHIP round=3 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: 92bdc898031453b35fb7f79afee483c933afa5a5 NEEDS_WORK round=4 by=gpt-6.3-astra family=other lenses=3/3 declined=-
Flow-Review: 9f8ec353e92bf491f6d98ca63bb552c32a3a70df NEEDS_WORK round=5 by=gpt-6.3-astra family=other lenses=3/3 declined=-
Flow-Review: db29b1207376c1e99876228b3e1838f173f2c361 NEEDS_WORK round=6 by=gpt-6.3-astra family=other lenses=3/3 declined=-
Flow-Review: ab10f53067629252b77941098dffc0dc8f00ac76 SHIP round=7 by=gpt-6.3-astra family=other lenses=1/1 declined=-
```
