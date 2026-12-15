# Result: `scale-conifer-sprays`

## Summary

Implemented the continuous, dormant-at-zero **`scale-spray`** botanical capability on `feat/scale-conifer-sprays` via two new wire rows (`466`–`467`, catalogue count `468`), adding `"scale-spray"` to `capability::EXPRESSED` while leaving all 12 shipped `.values` presets and pin files completely untouched and bit-identical at `0.0`:

- **`/element/scaleAppress`** (`[0, 1]`, default `0.0`, wire `466`, `crates/telperion-core/src/pipeline/foliage/{element.rs, outline.rs}`): continuously morphs any blade or 4-sided needle into a broad-based, dorsally keeled, forward-appressed diamond/triangular conifer scale or awl with zero exposed bare petiole gap (`y_base = connector_length * (1 - s)` -> `0.0` at `s = 1.0`), preserving `Element::validate`, nested LOD levels, and Path B procedural leaf synthesis (`telperion-materials`).
- **`/canopy/sprayFlatten`** (`[0, 1]`, default `0.0`, wire `467`, `crates/telperion-core/src/pipeline/foliage/{canopy/params.rs, station.rs, leaflet.rs, prepared.rs}` and `crates/telperion-core/src/pipeline/grow/{spray.rs, foliage_pack.rs}`): continuously flattens both direct shoot placements and composite conifer shootlets from 3D radial scatter into planar, overlapping, forward-imbricated branchlet sprays (2-ranked flat comb when `scaleAppress = 0`; 14-pinna shingled scale frond with guaranteed >= 50% scale overlap when `scaleAppress > 0`) while conserving optical area and retaining full multi-level shoot LOD ladders.

## RTX 3080 WebGPU Studio Proof Renders (`1024×1024`, 4× MSAA, Seed `42`)

All full-resolution `1024×1024` PNG stills are archived in `/tmp/telperion-gallery/scale-conifer-sprays/` (`whole.png`, `closeup_whole.png`, `macro_spray.png`, `morph_strip.png`, `cedar_*.png`, `cypress_*.png`, `morph_macro_0..4.png`) and inspected visually. Compact contact sheets live beside this report:

1. **5-Step Continuous Morph Strip (`0.00 -> 0.25 -> 0.50 -> 0.75 -> 1.00`, `NorwaySpruce`, seed `42`):**
   - `0.00`: 3D radial 4-sided needle bottlebrush (`5,789` instances, bit-identical baseline).
   - `0.50`: broad-based, forward-appressed Giant Sequoia / Araucaria keeled awl branchlet (`5,814` instances).
   - `1.00`: planar, tightly shingled, zero-gap imbricate flat scale-spray fan (`5,996` instances).
   - ![Continuous morph strip 0.00 to 1.00](morph-strip.jpg)

2. **Synthetic Western Red Cedar (`Thuja plicata`, `scaleAppress = 0.85, sprayFlatten = 0.95`) vs `0.0` Baseline (same seed `42`, Age `38`):**
   - Rendered with `30,006` foliage instances (`59.3M` triangles) vs `29,870` baseline (`58.0M` triangles).
   - Baseline shows narrow radial cylindrical shootlets with airy gaps; Cedar fills into unmistakably flat, lush, overlapping plagiotropic frond fans clothing the entire crown from base to leader tip.
   - ![Western Red Cedar vs 0.0 baseline](cedar-vs-baseline.jpg)

3. **Synthetic Italian Cypress (`Cupressus sempervirens`, `scaleAppress = 1.0, sprayFlatten = 0.75`, Age `42`, seed `42`):**
   - Rendered with `20,617` foliage instances (`29.8M` triangles) in a narrow fastigiate Tuscan columnar flame silhouette clothed in dense ascending imbricate cypress scale plumes.
   - ![Italian Cypress columnar flame sheet](cypress-sheet.jpg)
