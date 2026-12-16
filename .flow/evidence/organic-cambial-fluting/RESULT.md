# Organic Cambial Fluting & Helical Spiral Grain — Result Summary

- **Spec:** `.flow/specs/organic-cambial-fluting.md` (`after: studio-decoupled-growth-fps`)
- **Branch:** `feat/organic-cambial-fluting`
- **Base:** `origin/master` (`e0d4368b9`, incorporating PR #259, PR #257 & PR #258; BEFORE baseline stills captured on `98fd21bf0`)
- **Reviewed code commit:** `3e95f1022fdd55d833a6feae346bb8f748fbe5f8`

## 1. Visual Proof (RTX 3080, 1024×1024)

Every raw BEFORE PNG (10 files in gitignored `raw/before/`, captured on `98fd21bf0`), every fresh post-review AFTER PNG (24 files in gitignored `raw/after/`, captured on `3e95f1022`), and all 4 labeled contact sheets below were visually inspected:

| Contact Sheet | Verified Outcome |
|---|---|
| [`before-after-laurelin.jpg`](before-after-laurelin.jpg) | Laurelin (`H = 28.46 m`, `trunk_r = 0.936 m`, `cambialFluting = 0.62`, `spiralGrain = 0.18`): eliminates the 7-lobe fluted churro tubes on upper limbs and twigs (both bare & clay close-ups are smooth and round) while replacing the machined 7-gear trunk with living irregular musclewood sinew and subtle helical grain; surface roots stay smooth. |
| [`before-after-telperion.jpg`](before-after-telperion.jpg) | Telperion (`H = 35.99 m`, `trunk_r = 1.185 m`, `cambialFluting = 0.58`, `spiralGrain = 0.22`): completely eliminates upper-limb churro fluting (bare & clay close-ups silky smooth), sculpts organic silver sinew flowing gently up the mature trunk and main lower bough, and preserves unfluted exposed roots. |
| [`musclewood-walk.jpg`](musclewood-walk.jpg) | European Beech (`seed = 13`, `H = 11.92 m`, `trunk_r = 0.328 m`) walk at `cambialFluting = 0.00, 0.25, 0.50, 0.75, 1.00`: smooth, continuous progression from round bark to deep irregular *Carpinus*-style musclewood sinew on the mature trunk while slender branches at `1.00` remain completely round and unfluted. |
| [`spiral-and-seed-diversity.jpg`](spiral-and-seed-diversity.jpg) | Helical spiral grain walk (`-0.60`, `0.00`, `+0.60` at `cambialFluting = 0.70`) twists cambial sinew and bark grain coherently left/straight/right with zero axial seams; 4-seed walk (`seeds 01, 07, 13, 42` at `cambialFluting = 0.85, spiralGrain = 0.10`) shows organically distinct ridge/recess morphology per seed. |

## 2. Architecture, Bit-Identity & Budgets

- **Retired rows refused by name:** `/surface/lobes`, `/surface/lobeDepth`, `/surface/twistRate` removed from `SurfaceParams`, registered in `catalogue.rs::RETIRED` (Rust), `library/schema.ts` (`validateFamily`), and `apps/studio/trees.ts` (`hydrate`) with explicit replacement messages pointing to `/surface/cambialFluting` (`0..=1`, wire `402`) and `/surface/spiralGrain` (`-1..=1`, wire `403`). Total catalogue rows: `401` (down from `402` on `e0d4368b9`).
- **10-preset exact dormancy:** `retire_bit_identity` passes byte-for-byte against `98fd21bf` across all 10 non-fluted presets (`curve`, `wood` positions/normals/coords/sky_visibility/indices/run_table, `foliage`, `organ`, `bounds+motion`).
- **Zero hot-struct growth:** `size_of::<Segment>() = 136 B`, `SinkCandidate`, `CommittedNewSeg`, and `ForestTreeGpu = 176 B` unchanged. Forest codecs bumped (`TMW1` v6, `TPK1` v4).
- **WASM artifact budget:** `dist/telperion.wasm = 1,222,094 B` (ceiling `1,338,000 B`, `115.9 KB` headroom); growth path `359,857` Brotli bytes.
- **File size discipline:** All new and trimmed files `< 400` lines (`fluting.rs` 394, `fluting_tests.rs` 356, `fluting_dormancy_tests.rs` 261, `organic_cambial_fluting_gallery.rs` 287, `surface.rs` 398, `attachment.rs` 391).

## 3. Verification & Review Summary

- **Rust & GPU tests (`3e95f1022`):** `fluting` (8/8), `retire_bit_identity` (1/1), RTX 3080 `telperion-render --test curve` (8/8), `generation_limit_guard` (2/2), `compile_size` (2/2), `parenchyma_tests` (11/11), `basitony_tests` (19/19), `catalogue::tests` (10/10), `catalogue_identity` (8/8), `parameter_reference` (2/2), `--no-default-features --lib` (206/206), `suite::surface` (14/14), `tessellate::` (25/25), `telperion-tune` (27/27), `telperion-export` (23/23), `forest::wire` (6/6), `forest::tree::packed` (2/2), `forest::curve_arena::tests` (18/18), `cargo fmt --all -- --check`.
- **TS, WASM & Live Studio WebGPU (`3e95f1022`):** `npm test` (58/58 files, 649/649 tests; re-ran 4 touched suites 83/83 after R3 fix), `npm run build && node scripts/artifact-budgets.mjs`, `npm run typecheck`, `npm run site:build`, and live WebGPU Studio `npm run test:render` (`PASS: 12 presets, dial, views, 2 timing sessions, 2 orbit sessions`, 1.2 ms GPU p50; fallback from MergeFoundry session browser because the session browser reported no hardware WebGPU adapter).
- **Cross-family Main Codex (`gpt-6.3-astra`) Review (4 rounds):**
  - Round 1 (`07f655cc0`): `NEEDS_WORK` (fixed `S1–S9`, `C1–C7`, `I1, I3–I7`).
  - Round 2 (`ab00e8db9`): `NEEDS_WORK` (fixed `S10/C10/I8`, `S11/C9/I9`, `C8`, `I7`, `C11`; escalated `S12/I2` to parent host -> Option A approved in `bc0c3b11`).
  - Round 3 (`f2035e48e`): `NEEDS_WORK` (fixed `S10/I8` spiral-only derivative & `S13/C12/I10` Studio named refusal; declined `S12/I2` per Option A).
  - Round 4 (`3e95f1022`): **Contracts `SHIP`**, **Integration `SHIP`**, **Correctness 0 technical/security findings** (verified Option A works as described; only held `S12` procedurally pending human-signed scope amendment, already explicitly ruled declined by parent host `bc0c3b11`).

## Integration with PR #260 on 16 Dec 2026

Master at `4787486a1` reserves wires 402 and 403 for leaf form and chroma variation.
For the combined catalogue these ranks supersede the original assignments above and
in the design. Cambial fluting and spiral grain occupy 404 and 405 respectively.
The catalogue has 403 rows with 13 through 15 retired. Comparing all 12 generated
families against both parents showed each matches master's material and PR #261's
surface, with all other fields identical. The visual evidence above is from the
original build.
