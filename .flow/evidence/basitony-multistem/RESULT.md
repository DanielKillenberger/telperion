# Basitony and Basal Reiteration — Evidence (`basitony-multistem`)

- **Production SHIP commit:** `9d7d3b299c5c9003b4806e60a0dc119af5c013da` (branch `feat/basitony-multistem`, base `master` `be789d4d5e171d26818a5897bf23d5b33fee9427`)
- **Date:** 2026-12-16
- **GPU / Render Host:** NVIDIA GeForce RTX 3080 (Linux, native `wgpu` offscreen `1024×1024`, `cargo test --profile ci -p telperion-render --test basitony_multistem_gallery -- --ignored --nocapture`, 15.29 s for all 51 PNGs, asserting `overrun == 0 && scale <= 1.0` on every shot)
- **Full-resolution PNG gallery & 5-panel strips:** `/tmp/telperion-gallery/basitony-multistem/` (51 `1024×1024` PNGs + `walk_birch_strip_{bare,whole,collar}.png`)

## Contact Sheets (Post-VETO Round 6 SHIP)

- [walk-sheet.jpg](walk-sheet.jpg) — River Birch `basitony ∈ {0.00, 0.25, 0.50, 0.75, 1.00}` (`seed = 1`, age 40; bare, whole, collar)
- [river-birch-sheet.jpg](river-birch-sheet.jpg) — River Birch (`basitony = 0.80`, age 40) across seeds `1, 7, 13, 42`
- [common-hazel-sheet.jpg](common-hazel-sheet.jpg) — Common Hazel (`basitony = 0.95`, age 25) across seeds `1, 7, 13, 42`
- [med-olive-sheet.jpg](med-olive-sheet.jpg) — Mediterranean Olive (`basitony = 0.70`, `storageParenchyma = 1.2`, age 45) across seeds `1, 7, 13, 42`

## Measured Metrics (at Production SHIP commit `9d7d3b299c5c9003b4806e60a0dc119af5c013da`)

### Continuous `basitony` walk — River Birch (`seed = 1`, age 40)

| `basitony` | Rendered `H` | Rendered `W` | Curve runs | Leaves | Curve settle (`overrun`, `scale`) | `max_eps_flow` / `stock` |
|---:|---:|---:|---:|---:|---|---|
| `0.00` | `17.84 m` | `14.35 m` | 16,172 | 38,231 | `0`, `<= 1.0` | `< 1e-9` |
| `0.25` | `18.77 m` | `14.63 m` | 19,279 | 48,325 | `0`, `<= 1.0` | `< 1e-9` |
| `0.50` | `18.03 m` | `13.81 m` | 24,031 | 62,645 | `0`, `<= 1.0` | `< 1e-9` |
| `0.75` | `15.73 m` | `14.46 m` | 26,283 | 65,248 | `0`, `<= 1.0` | `< 1e-9` |
| `1.00` | `13.76 m` | `14.06 m` | 26,482 | 59,509 | `0`, `<= 1.0` | `< 1e-9` |

### Across-seed multi-stem gallery (`seeds 1, 7, 13, 42`)

| Specimen | Seed | Rendered `H` | Rendered `W` | Curve runs | Leaves |
|---|---:|---:|---:|---:|---:|
| River Birch (`b=0.80`) | 1 | `15.24 m` | `14.52 m` | 26,369 | 64,374 |
| River Birch (`b=0.80`) | 7 | `15.50 m` | `11.81 m` | 21,604 | 55,119 |
| River Birch (`b=0.80`) | 13 | `13.26 m` | `11.89 m` | 22,915 | 48,557 |
| River Birch (`b=0.80`) | 42 | `18.18 m` | `12.18 m` | 22,361 | 55,979 |
| Common Hazel (`b=0.95`) | 1 | `4.73 m` | `7.03 m` | 19,282 | 26,148 |
| Common Hazel (`b=0.95`) | 7 | `5.06 m` | `7.52 m` | 19,305 | 28,092 |
| Common Hazel (`b=0.95`) | 13 | `4.26 m` | `7.00 m` | 17,335 | 21,800 |
| Common Hazel (`b=0.95`) | 42 | `5.16 m` | `7.03 m` | 18,075 | 25,383 |
| Med. Olive (`b=0.70`, `sp=1.2`) | 1 | `6.78 m` | `11.30 m` | 33,981 | 17,767 |
| Med. Olive (`b=0.70`, `sp=1.2`) | 7 | `6.51 m` | `11.15 m` | 31,130 | 15,874 |
| Med. Olive (`b=0.70`, `sp=1.2`) | 13 | `5.71 m` | `9.93 m` | 27,120 | 13,140 |
| Med. Olive (`b=0.70`, `sp=1.2`) | 42 | `6.41 m` | `9.35 m` | 27,799 | 13,352 |

## Visual Inspection Summary (All 17 Collar Macros + Walk Strips + Contact Sheets Inspected Directly)

- **B1 resolved (stem-to-bole unions & circumferential bands):** All 17/17 close-up collar macros (`walk_birch_{000..100}`, `river_birch_seed{01,07,13,42}`, `common_hazel_seed{01,07,13,42}`, `med_olive_seed{01,07,13,42}`) show smooth vertical-stool sockets with zero hanging rounded tube-ends, zero overhang shadows, and zero dark circumferential ring bands or trunk crease shelves — with `crates/telperion-render/src/shaders/bark.wgsl` 100% untouched from `master`.
- **B2 resolved (olive root-buttressed collar):** All 4 Mediterranean Olive seeds (`1, 7, 13, 42`) rise from varied, gnarled surface roots and recessed inter-root valleys rather than a flat circular pedestal skirt, with distinct organic silhouettes at bare, whole, and macro distances.
- **B3 resolved (consistent surface roots across camera distances):** All 5 River Birch walk collar macros (`0.00..1.00`, `walk_birch_strip_collar.png`) and all 12 multi-seed collar macros render every pale/bark surface root consistently with zero camera-jump curve budget overrun (`overrun == 0 && scale <= 1.0`).
- **Common Hazel & River Birch silhouettes:** River Birch grows tall slender white multi-stem clumps (`13.26–18.18 m`) with smooth continuous walk progression (`17.84 → 13.76 m`); Common Hazel forms wide low ground-level coppice clumps (`4.26–5.16 m` tall, `7.00–7.52 m` wide) across all 4 seeds.

## Automated Verification Summary (on `9d7d3b299c5c9003b4806e60a0dc119af5c013da`)

- `cargo fmt --all --check`: PASS
- `cargo test --profile ci -p telperion-core --test generation_limit_guard --test parameter_reference --test catalogue_identity --test capability`: PASS (`2/2`, `2/2`, `8/8`, `13/13`)
- `cargo test --profile ci -p telperion-render --lib compile_size`: PASS (`2/2`)
- `cargo test --profile ci -p telperion-render --test socket_cavity`: PASS (`1/1`)
- `cargo test --profile ci -p telperion-core --lib -- --skip parenchyma_tests --skip suite::species`: PASS (`693` passed, `0` failed, incl. `16/16` `basitony_tests`, `67/67` `pipeline::surface`, `13/13` `pipeline::roots`, `6/6` `crown_tests`, `14/14` `suite::surface`)
- `cargo test --profile ci -p telperion-core --no-default-features --lib -- --skip parenchyma_tests`: PASS (`196` passed, `0` failed)
- `npm run build` + `node scripts/artifact-budgets.mjs`: PASS (`dist/telperion.wasm` = `1,218,336 B` vs ceiling `1,338,000 B`)
- `npm run typecheck` (`render:build` + `studio-export:build` + `tsc --noEmit`): PASS
- `npm test` (`vitest run`): PASS (`54/54` files, `557/557` tests, incl. `12/12` native/Wasm parity)
- Invariants verified: `size_of::<Segment>() == 136`, `size_of::<SinkCandidate>() == 120`, `size_of::<CommittedNewSeg>() == 152`, zero shader diffs, zero `RootCollar` public API diffs, zero edits to shipped `.values` presets or `parenchyma_tests.rs`.

## Review Trail (`Main Codex`, `gpt-6.3-astra`)

```
Flow-Review: 4cf63e73cd18bdb7f19a42dae9ca82bad0d913fc NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=3/3 declined=K-S3
Flow-Review: b316a1f6dbc3caffb6ebf3f906086a7fe97f220e NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=3/3
Flow-Review: 2df377f1377b0cad6cf6213c03a9b0b7cb69588e NEEDS_WORK round=3 by=openai/gpt-6.3-astra family=other lenses=3/3
Flow-Review: dfaaae4cd97c1ace96ede302f8146f067a2e5b70 SHIP round=4 by=openai/gpt-6.3-astra family=other lenses=3/3
Flow-Review: 77451d9c2c0bb357a8921e657f0c8dc161a7d1e9 NEEDS_WORK round=5 by=gpt-6.3-astra family=other lenses=3/3
Flow-Review: 9d7d3b299c5c9003b4806e60a0dc119af5c013da SHIP round=6 by=gpt-6.3-astra family=other lenses=3/3
```
