# Result: `scale-conifer-sprays`

## Summary

Implemented the continuous, dormant-at-zero **`scale-spray`** botanical capability on `feat/scale-conifer-sprays` via two new wire rows (`466`–`467`, catalogue count `468`), adding `"scale-spray"` to `capability::EXPRESSED` while leaving all 12 shipped `.values` presets and pin files completely untouched and bit-identical at `0.0`:

- **`/element/scaleAppress`** (`[0, 1]`, default `0.0`, wire `466`, `crates/telperion-core/src/pipeline/foliage/{element.rs, outline.rs}`): continuously morphs any blade or 4-sided needle into a sleek, thin, gently keeled, forward-appressed ovate-lanceolate conifer scale or awl (`widest_at = 0.34`, width widening smoothly toward `0.30 * length` for narrow needles, thin convex clasping lens cross-section, zero bare petiole gap `y_base = connector_length * (1 - s)` -> `0.0` at `s = 1.0`), preserving `Element::validate`, nested LOD levels, and exact Path B procedural leaf synthesis (`telperion-materials`).
- **`/canopy/sprayFlatten`** (`[0, 1]`, default `0.0`, wire `467`, `crates/telperion-core/src/pipeline/foliage/{canopy/params.rs, station.rs, leaflet.rs, rosette.rs, prepared.rs}` and `crates/telperion-core/src/pipeline/grow/{spray.rs, spray_lod.rs, foliage_pack.rs}`): continuously unfolds shoot foliage from 3D radial scatter into a wide, planar 2D feathery 11-segment branching conifer scale frond (1 central rachis + 6 alternating primary pinnae + 4 forked secondary sub-pinnae) clothed in 4-ranked decussate braided scales (`8°–15°` forward appression, `>= 50%` axial overlap) clasping continuous tapered green shoot-core sheaths (`0.35 * r_eff` tip inside terminal scale base, C⁰-continuous activation across rachis and lateral thresholds, 1 connected foreground component at every morph step `0.00..1.00`), while `place_carried_sprays` discounts both longitudinal imbricate overlap and planar spray projection (`(1 - 0.60 * scale_appress) * (1 - 0.26 * spray_flatten)` on composite shootlets) and applies a bounded `±0.32 rad` orthonormal shingle bank around each shoot axis so imbricate crowns stay lush all the way into the upper crown.

## RTX 3080 WebGPU Studio Proof Renders (`1024×1024`, 4× MSAA, Seed `42`)

- **Production build SHA:** `1787116146bf2bf2e5ef453f5392d81e010bc6d7` (`Main Codex` `gpt-6.3-astra` Round 9 `<verdict>SHIP</verdict>`)
- **Fresh render window (UTC):** `2026-12-15T12:32:05Z` – `2026-12-15T12:32:25Z` (all 24 full-resolution PNGs in `/tmp/telperion-gallery/scale-conifer-sprays/` generated strictly after the final production commit; zero production files modified afterward)
- **Automated morph connectivity check:** `morph_macro_0.png`..`morph_macro_5.png` each verified at strictly **1 connected foreground component** (`46,481`, `41,710`, `44,012`, `75,705`, `98,854`, `133,030` px — zero detached pixels at `0.40` or any other step).

Compact contact sheets live beside this report:

1. **6-Step Continuous Morph Strip (`0.00 -> 0.20 -> 0.40 -> 0.60 -> 0.80 -> 1.00`, `NorwaySpruce`, seed `42`):**
   - `0.00`: 3D radial 4-sided needle bottlebrush (`5,789` instances, bit-identical baseline, 1 component).
   - `0.40`: sleek forward-appressed Giant Sequoia / Araucaria keeled awl branchlet (`10,192` instances, 1 component).
   - `1.00`: wide, planar 2D feathery 11-segment braided flat scale-spray frond with continuous green shoot-core sheaths (`17,446` instances, 1 component).
   - ![Continuous morph strip 0.00 to 1.00](morph-strip.jpg)

2. **Synthetic Western Red Cedar (`Thuja plicata`, `scaleAppress = 0.85, sprayFlatten = 0.95`) vs `0.0` Baseline (same seed `42`, Age `38`):**
   - Rendered with `223,477` foliage instances (`773.8M` triangles) vs `110,536` baseline (`234.1M` triangles).
   - Upper-crown green share `0.850` vs baseline `0.833` (full-crown `0.832` vs `0.772`; close-up `0.887` vs `0.797`), transforming narrow radial needle shootlets into lush, layered horizontal flat-fan cedar fronds all the way to the top spire.
   - ![Western Red Cedar vs 0.0 baseline](cedar-vs-baseline.jpg)

3. **Synthetic Italian Cypress (`Cupressus sempervirens`, `scaleAppress = 1.0, sprayFlatten = 0.75`, Age `48`, seed `42`):**
   - Rendered with `36,948` foliage instances (`92.8M` triangles) vs `16,118` baseline (`35.5M` triangles), achieving `0.999` upper / `0.992` full green coverage across a continuous, lush velvet-green Tuscan flame column with readable interior foliage texture.
   - ![Italian Cypress columnar flame sheet](cypress-sheet.jpg)
