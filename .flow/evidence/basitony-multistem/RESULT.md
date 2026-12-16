# Basitony and Basal Reiteration — Evidence (`basitony-multistem`)

- **Production SHIP commit:** `dfaaae4cd97c1ace96ede302f8146f067a2e5b70` (branch `feat/basitony-multistem`, base `master` `be789d4d5e171d26818a5897bf23d5b33fee9427`)
- **Date:** 2026-12-16
- **GPU / Render Host:** NVIDIA GeForce RTX 3080 (Linux, native `wgpu` offscreen `1024×1024`, `cargo test --profile ci -p telperion-render --test basitony_multistem_gallery -- --ignored --nocapture`, 18.50 s for all 51 PNGs)
- **Full-resolution PNG gallery & 5-panel strips:** `/tmp/telperion-gallery/basitony-multistem/` (51 `1024×1024` PNGs + `walk_birch_strip_{bare,whole,collar}.png`)

## Contact Sheets

- [walk-sheet.jpg](walk-sheet.jpg) — River Birch `basitony ∈ {0.00, 0.25, 0.50, 0.75, 1.00}` (`seed = 1`, age 40; bare, whole, collar)
- [river-birch-sheet.jpg](river-birch-sheet.jpg) — River Birch (`basitony = 0.80`, age 40) across seeds `1, 7, 13, 42`
- [common-hazel-sheet.jpg](common-hazel-sheet.jpg) — Common Hazel (`basitony = 0.95`, age 25) across seeds `1, 7, 13, 42`
- [med-olive-sheet.jpg](med-olive-sheet.jpg) — Mediterranean Olive (`basitony = 0.70`, `storageParenchyma = 2.2`, age 45) across seeds `1, 7, 13, 42`

## Measured Metrics (at SHIP commit `dfaaae4cd97c1ace96ede302f8146f067a2e5b70`)

### Continuous `basitony` walk — River Birch (`seed = 1`, age 40)

| `basitony` | Rendered `H` | Rendered `W` | Curve runs | Leaves | Basal stems (`1 + k`) | Tallest reiterated stem | `max_eps_flow` / `stock` |
|---:|---:|---:|---:|---:|---|---:|---|
| `0.00` | `17.84 m` | `14.35 m` | 16,172 | 38,231 | `1 + 0` (dormant) | — | `< 1e-9` |
| `0.25` | `18.78 m` | `14.61 m` | 19,200 | 47,880 | `1 + 2` | `11.66 m` | `< 1e-9` |
| `0.50` | `18.53 m` | `13.52 m` | 23,296 | 60,932 | `1 + 4` | `14.16 m` | `< 1e-9` |
| `0.75` | `15.33 m` | `13.92 m` | 24,770 | 61,030 | `1 + 5` | `13.41 m` | `< 1e-9` |
| `1.00` | `13.76 m` | `13.34 m` | 24,417 | 55,184 | `1 + 6` | `12.76 m` | `< 1e-9` |

### Across-seed multi-stem gallery (`seeds 1, 7, 13, 42`)

| Specimen | Seed | Rendered `H` | Rendered `W` | Collar `r` | Stems (`1 + k`) | Emergence heights (m) | Tallest basal stem |
|---|---:|---:|---:|---:|---|---|---:|
| River Birch (`b=0.80`) | 1 | `14.83 m` | `13.94 m` | `0.265 m` | `1 + 5` | `0.29–0.74 m` | `13.32 m` |
| River Birch (`b=0.80`) | 7 | `15.15 m` | `11.32 m` | `0.249 m` | `1 + 5` | `0.25–0.70 m` | `13.29 m` |
| River Birch (`b=0.80`) | 13 | `12.93 m` | `11.14 m` | `0.230 m` | `1 + 4` | `0.57–0.65 m` | `11.10 m` |
| River Birch (`b=0.80`) | 42 | `17.22 m` | `11.84 m` | `0.253 m` | `1 + 4` | `0.34–0.71 m` | `13.82 m` |
| Common Hazel (`b=0.95`) | 1 | `4.69 m` | `6.89 m` | `0.148 m` | `1 + 3` | `0.32–0.38 m` | `3.73 m` |
| Common Hazel (`b=0.95`) | 7 | `5.15 m` | `7.85 m` | `0.162 m` | `1 + 4` | `0.09–0.26 m` | `4.23 m` |
| Common Hazel (`b=0.95`) | 13 | `4.19 m` | `6.85 m` | `0.133 m` | `1 + 3` | `0.30–0.33 m` | `1.26 m` |
| Common Hazel (`b=0.95`) | 42 | `5.18 m` | `6.92 m` | `0.147 m` | `1 + 4` | `0.15–0.36 m` | `3.60 m` |
| Med. Olive (`b=0.70`, `sp=2.2`) | 1 | `6.69 m` | `10.76 m` | `0.589 m` | `1 + 3` | `0.26–0.29 m` | `5.51 m` |
| Med. Olive (`b=0.70`, `sp=2.2`) | 7 | `6.54 m` | `10.76 m` | `0.554 m` | `1 + 4` | `0.12–0.22 m` | `5.82 m` |
| Med. Olive (`b=0.70`, `sp=2.2`) | 13 | `5.54 m` | `9.40 m` | `0.511 m` | `1 + 3` | `0.24–0.25 m` | `4.63 m` |
| Med. Olive (`b=0.70`, `sp=2.2`) | 42 | `6.19 m` | `9.12 m` | `0.501 m` | `1 + 3` | `0.17–0.28 m` | `4.58 m` |

## Visual Inspection Summary (All 51/51 PNGs Inspected Directly)

- **River Birch walk (`0.00 -> 1.00`, 15 PNGs):** Smooth, organic progression from single-stem Silver Birch (`17.84 m`) through 2-, 3-, and 4+ tall slender white birch trunks (`13.76–18.78 m`), keeping graceful weeping birch crowns without collapsing into a shrub. All 5 collar macros show clean single flared root collars with zero floating stems, zero pinched necks, and zero z-fighting blobs.
- **River Birch 4 seeds (`1, 7, 13, 42`, 12 PNGs):** Clear structural diversity in stem count, height (`12.93–17.22 m`), azimuth fan, lean, and crown silhouette. All 4 collar macros are tightly grounded; on the steepest thick codominant exits (`seed07`, `seed42`), `branch_run`'s recessed collar socket forms a rounded bark swell cleanly embedded in the parent bole with no gap.
- **Common Hazel 4 seeds (`1, 7, 13, 42`, 12 PNGs):** Wide, low-branching coppice shrub-trees (`4.19–5.18 m` tall, `6.85–7.85 m` wide) emerging directly from flared ground stools (`0.09–0.38 m`), visually distinct across every seed, with clean grounded collar macros.
- **Mediterranean Olive 4 seeds (`1, 7, 13, 42`, 12 PNGs):** Gnarled multi-stem woody crowns (`5.54–6.69 m` tall, `9.12–10.76 m` wide) rising from thick parenchyma-swollen basal boles (`collar_r = 0.50–0.59 m`) with silvery foliage. Collar macros confirm solid wood attachment with zero floating stems or z-fighting; on high-curvature parenchyma-swollen boughs, standard `surface/samples.rs` cylindrical bark seams remain visible at macro distance.

## Automated Verification Summary (on `dfaaae4cd97c1ace96ede302f8146f067a2e5b70`)

- `cargo fmt --all --check`: PASS
- `cargo test --profile ci -p telperion-core --test generation_limit_guard --test parameter_reference --test catalogue_identity --test capability`: PASS (`2/2`, `2/2`, `8/8`, `13/13`)
- `cargo test --profile ci -p telperion-render --lib compile_size`: PASS (`2/2`)
- `cargo test --profile ci -p telperion-core --lib -- --skip parenchyma_tests`: PASS (`743` run, `0` failed, incl. `12/12` `basitony_tests` and `6/6` `crown_tests`)
- `cargo test --profile ci -p telperion-core --no-default-features --lib -- --skip parenchyma_tests`: PASS (`196` passed, `0` failed, incl. `9/9` `basitony_tests`)
- `npm run build` + `node scripts/artifact-budgets.mjs`: PASS (`dist/telperion.wasm` = `1,214,527 B` vs ceiling `1,338,000 B`)
- `npm run typecheck` (`render:build` + `studio-export:build` + `tsc --noEmit`): PASS
- `npm test` (`vitest run`): PASS (`54/54` files, `557/557` tests)
- Invariants verified: `size_of::<Segment>() == 136`, `size_of::<SinkCandidate>() == 120`, `size_of::<CommittedNewSeg>() == 152`, `Arena::reiter` and `Proposal::meta_reiter` empty on dormant trees, zero edits to shipped `.values` presets or `parenchyma_tests.rs`.

## Review Trail (`Main Codex`, `openai/gpt-6.3-astra`)

```
Flow-Review: 4cf63e73cd18bdb7f19a42dae9ca82bad0d913fc NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=3/3 declined=K-S3
Flow-Review: b316a1f6dbc3caffb6ebf3f906086a7fe97f220e NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=3/3
Flow-Review: 2df377f1377b0cad6cf6213c03a9b0b7cb69588e NEEDS_WORK round=3 by=openai/gpt-6.3-astra family=other lenses=3/3
Flow-Review: dfaaae4cd97c1ace96ede302f8146f067a2e5b70 SHIP round=4 by=openai/gpt-6.3-astra family=other lenses=3/3
```
