# Result: `scale-conifer-sprays`

## Summary

Implemented the continuous, dormant-at-zero **`scale-spray`** botanical capability on `feat/scale-conifer-sprays` via two new wire rows (`466`–`467`, catalogue count `468`), adding `"scale-spray"` to `capability::EXPRESSED` while leaving all 12 shipped `.values` presets and pin files completely untouched and bit-identical at `0.0`:

- **`/element/scaleAppress`** (`[0, 1]`, default `0.0`, wire `466`, `crates/telperion-core/src/pipeline/foliage/{element.rs, outline.rs}`): continuously morphs any blade or 4-sided needle into a sleek, thin, gently keeled, forward-appressed ovate-lanceolate conifer scale or awl (`widest_at = 0.34`, width widening smoothly toward `0.30 * length` for narrow needles, thin convex clasping lens cross-section, zero bare petiole gap `y_base = connector_length * (1 - s)` -> `0.0` at `s = 1.0`), preserving `Element::validate`, nested LOD levels, and exact Path B procedural leaf synthesis (`telperion-materials`).
- **`/canopy/sprayFlatten`** (`[0, 1]`, default `0.0`, wire `467`, `crates/telperion-core/src/pipeline/foliage/{canopy/params.rs, station.rs, leaflet.rs, rosette.rs, prepared.rs}` and `crates/telperion-core/src/pipeline/grow/{spray.rs, spray_lod.rs, foliage_pack.rs}`): continuously unfolds shoot foliage from 3D radial scatter into a wide, planar 2D feathery 11-segment branching conifer scale frond (1 central rachis + 6 alternating primary pinnae + 4 forked secondary sub-pinnae) clothed in 4-ranked decussate braided scales (`8°–15°` forward appression, `>= 50%` axial overlap) clasping continuous tapered green shoot-core sheaths with zero daylight gaps, while discounting longitudinal imbricate overlap in `place_carried_sprays` (`1 - 0.56 * scale_appress` on composite shootlets) so imbricate crowns stay lush and never thin out.

## RTX 3080 WebGPU Studio Proof Renders (`1024×1024`, 4× MSAA, Seed `42`)

All full-resolution `1024×1024` PNG stills are archived in `/tmp/telperion-gallery/scale-conifer-sprays/` (`whole.png`, `closeup_whole.png`, `macro_spray.png`, `morph_strip.png`, `cedar_*.png`, `cedar_macro_{oblique,side}.png`, `cypress_*.png`, `morph_macro_0..5.png`) and inspected visually across frontal, oblique, side, crown close-up, and whole-tree views. Compact contact sheets live beside this report:

1. **6-Step Continuous Morph Strip (`0.00 -> 0.20 -> 0.40 -> 0.60 -> 0.80 -> 1.00`, `NorwaySpruce`, seed `42`):**
   - `0.00`: 3D radial 4-sided needle bottlebrush (`5,789` instances, bit-identical baseline).
   - `0.40`: sleek forward-appressed Giant Sequoia / Araucaria keeled awl branchlet (`10,176` instances).
   - `1.00`: wide, planar 2D feathery 11-segment braided flat scale-spray frond with continuous green shoot-core sheaths (`15,092` instances).
   - ![Continuous morph strip 0.00 to 1.00](morph-strip.jpg)

2. **Synthetic Western Red Cedar (`Thuja plicata`, `scaleAppress = 0.85, sprayFlatten = 0.95`) vs `0.0` Baseline (same seed `42`, Age `38`):**
   - Rendered with `186,597` foliage instances (`646.2M` triangles) vs `110,536` baseline (`234.1M` triangles).
   - Baseline shows narrow radial needle shootlets; Cedar transforms into unmistakable wide, lush, feathery 2D flat-fan fronds clothing the crown in rich layered green tiers with zero bare gaps.
   - ![Western Red Cedar vs 0.0 baseline](cedar-vs-baseline.jpg)

3. **Synthetic Italian Cypress (`Cupressus sempervirens`, `scaleAppress = 1.0, sprayFlatten = 0.75`, Age `42`, seed `42`):**
   - Rendered with `28,108` foliage instances (`58.0M` triangles) vs `17,619` baseline (`30.8M` triangles) in a narrow fastigiate Tuscan flame silhouette clothed in lush, ascending braided velvet-green scale plumes.
   - ![Italian Cypress columnar flame sheet](cypress-sheet.jpg)
