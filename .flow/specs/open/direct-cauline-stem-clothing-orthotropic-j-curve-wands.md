---
id: direct-cauline-stem-clothing-orthotropic-j-curve-wands
title: Direct cauline stem clothing, orthotropic J-curve wands, needle splay and blunt linear tips
after: [global-conifer-and-linear-shootlet-end-to-end-span-tiling]
---

## Goal

Give Telperion genuine continuous botanical control over leafy-wand subshrubs and candelabra shrubs (Rosemary, Lavender, Thyme, Heather/Erica, Bottlebrush, Dogwood, Forsythia, young sucker wands): thick central stems wrapped directly in regular outward-splayed needles ("sausages of needles on a stick"), rising in smooth vertical J-curves off arching lower branches.

## Context (code-verified against operator reference photo)

Comparing the operator's rosemary photograph (`/home/daniel/Projects/telperion/.flow/evidence/rosemary-leap-wip/raw/ref-daniel-rosemary.jpg`) against the grower code after PR #296 exposed three coupled architectural limitations:
1. **`twigs.rs:496-500, 1099-1252` (no direct cauline stem clothing):** Grown skeletal canes never enter `CarriedBearer.spans`; every leaf-bearing segment is forced to stay bare and sprout `2–6` separate angled sideways sub-twigs (`min_tw = 2`, `len ~ twigReachM`), turning parallel vertical leafy spires into a crossing hedge of short mini-twigs.
2. **`twig_steer.rs:367-376` & `propose.rs:355-392` (hardcoded upward-bend ceiling):** Twig upward `lift` hard-cuts to `0.0` once `spine[2] >= 0.32` (`18.7°`) and is penalized `72%` for evergreens (`1.0 - 0.72 * evergreen`), preventing arching lower stems from curving smoothly upward into `75–90°` vertical candles (J-curve / epitonic orthotropy).
3. **`spray.rs:661` & `element` bounds (hardcoded tight needle angle + pointed tips):** Opposite-decussate linear shootlets hardcode needle pitch to `52° -> 37°` (narrow upward V-spears) with no continuous control over outward splay (`~65–85°` perpendicular bottlebrush rungs), and `element.tipSharpness` rejects values `< 0.2`, forcing sharp tips instead of blunt rounded linear needles.

## Acceptance Criteria

- **R1 (Direct cauline stem clothing — dormant at `0`, zero species branches):**
  - Add continuous `[0, 1]` parameter `caulineStemShare` (default `0.0`, sequential wire after PR #296's wire 439) that transfers foliage bearing continuously from spawned sideways sub-twigs onto young living grown skeletal canes themselves.
  - At `0.0`: 100% bit-exact identical across all `12/12` shipped presets.
  - As it rises `0 -> 1`: young living skeletal cane segments (within living-wood radius/age bounds, including upright basal renewal canes above `basalShedding`) enter `CarriedBearer.spans` directly using their real skeletal wood nodes (preserving wind, sag, ground contact, `basalShedding`, `apicalTuft`, and axillary `bloom` seating through the one pipeline), while forced lateral sub-twig proliferation (`min_tw`, `max_tw`, lateral twig length) recedes smoothly toward `0`.
- **R2 (Orthotropic J-curve upward shoot bending & epitonic candles — dormant at `0`):**
  - Add continuous `[0, 1]` parameter `shootOrthotropy` (default `0.0`, sequential wire) enabling arching lower stems and lateral buds on their upper side to curve smoothly upward to `75–90°` vertical parallel candles — smoothly lifting `twig_steer.rs`'s `18.7°` / `72%` evergreen lift lock and biasing lateral cane initiation/turning epitonically upward without disturbing any existing preset at `0.0`.
- **R3 (Continuous needle/leaf splay angle & blunt linear tips — dormant at default):**
  - Add continuous needle/leaf splay control (e.g., `leafSplay` in `[0, 1]`, default `0.0` preserving bit-exact existing angles, widening mature linear shootlet needles smoothly up to `~70–85°` perpendicular rungs while keeping young growing-tip needles angled upward `~25–35°` and keeping green adaxial faces upward/inward with silvery undersides underneath).
  - Lower `element.tipSharpness` minimum bound safely below `0.2` (e.g., `0.02` or `0.0` with validated manifold rounded blunt tips, zero drift on all existing presets).
- **R4 (Cross-feature composition & visual proof against operator rosemary photo + Tuscan Blue):**
  - Verify seamless composition with `basalStoolSpread`, `basalBudRelease`, `basalDecumbency`, `basalShedding`, `apicalTuft`, `axillaryFlush`, `flowering` + `axillaryShare`, and thin-stem fibrous bark (`4–20 mm`).
  - Update the Rosemary study (`crates/telperion-core/tests/rosemary.json`) and capture full-res RTX 3080 Hero, Forest, Collar, Sprig, Flower, Lip, and Live WebGPU Studio stills compared side-by-side against `/home/daniel/Projects/telperion/.flow/evidence/rosemary-leap-wip/raw/ref-daniel-rosemary.jpg` and Tuscan Blue references — proving unmistakable J-curving parallel vertical wands with visible pale central stems wrapped directly in regular `~70–80°` blunt matte green needles.
  - Pass an Independent Astra 6.3 Visual QA Gate (`VISUAL_QA: PASS`).
- **R5 (Performance, budgets, review & CI):**
  - Locked RTX 3080 ABBA check on Hero and Forest (no regression on default presets).
  - `12/12` shipped presets byte-identical at default (`0.0`), smooth continuous sweeps `0 -> 0.5 -> 1`, both guards (`generation_limit_guard`, `compile_size`), `npm run build` + `artifact-budgets.mjs` (`dist/telperion.wasm <= 1,338,000 B`, `dist/three.js <= 16,000 B`), Piniburger (`gemini-4-neon`) review `SHIP`, and 14/14 hosted CI green.

## Boundaries

- Zero species branches, zero renderer shader forks, and zero fallback paths.
- Strictly dormant at default (`0.0`) so all 12 shipped presets remain byte-identical.
- Ordered `after: #1` so direct cane spans immediately inherit unified end-to-end span tiling with zero clumping.
