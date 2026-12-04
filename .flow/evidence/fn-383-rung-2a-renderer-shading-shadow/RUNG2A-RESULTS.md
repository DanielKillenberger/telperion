# Rung 2A Results (`fn-383-rung-2a-renderer-shading-shadow`)

Date: 2026-12-04  
Branch: `rung-2-020` (worktree `.worktrees/rung2`)  
Viewer: `http://127.0.0.1:8767/viewer-r2a.html?v=r2a2`

## Summary

Rung 2A improves visual fidelity across all five real species (`oregon-white-oak`, `norway-spruce`, `silver-birch`, `european-beech`, `date-palm`) and continuous morphing walks through renderer shadow upgrades, sub-pixel foliage stabilization, and species-calibrated preset materials, with zero species branches in generator or renderer and zero changes to tree geometry.

## Renderer changes (`crates/telperion-render`)

- **`shadow.rs`:** Raised shadow map `RESOLUTION` from `1_024` to `2_048` (16 MB depth map).
- **`scene/row.rs`:** Set default `casterStride` to `1.0` (down from `4.0`, removing `2.0x` area-preserving foliage caster bloat in the shadow map) and default `shadowFilterTexels` to `2.0` (5x5 hardware comparison PCF).
- **`shaders/foliage.wgsl`:** Added sub-pixel footprint stabilization (`subpixel = smoothstep(0.5, 2.0, width)`) to broaden cuticle highlight roughness and attenuate grazing sky sheen on sub-pixel needles and distant leaflets while leaving resolved close-up blades (`width < 0.5`) unchanged.
- **`tests/shadow.rs`:** Updated default caster-count assertions to match `casterStride = 1.0` while retaining explicit `casterStride = 4.0` coverage checks.

## Preset material calibration (`crates/telperion-core/presets/*.values`)

| Preset | Rung 1A/1B defect | Rung 2A polished calibration |
|---|---|---|
| `oregon-white-oak` | Pale cream-tan bark (`0.17/0.138/0.105`), volumetric crown shading off | Weathered grey-brown furrowed bark (`0.092/0.082/0.070`, `furrowStrength=0.72`, `fissureStrength=0.80`), olive-oak green foliage (`0.032/0.058/0.016`), volumetric shading (`canopyNormal=0.60`, `crownShade=0.42`, `lobeShade=0.80`, `interiorDarkening=0.65`) |
| `norway-spruce` | Bright pastel-cyan `leafBack` (`0.077/0.188/0.150`), blue rim fuzz, copper-orange bark | True boreal conifer green (`R > B`: front `0.024/0.055/0.014`, back `0.034/0.068/0.020`), `leafSheen=0.005`, weathered grey-brown scaly bark (`0.056/0.048/0.038`), volumetric tier depth (`crownShade=0.40`, `lobeShade=0.72`) |
| `silver-birch` | Lemon-yellow leaves (`0.227/0.241/0.111`), smooth white base (`matureRadius=0.30` unreached at age 40) | Fresh birch summer green (`0.062/0.125/0.032`), lower bole dark fissures activated (`matureRadius=0.155`, `matureSpan=0.055`, `ridgeScale=0.045`, `plateScale=0.14`, `mature=0.24/0.23/0.21`, `lichenStrength=0.15`), crisp dark lenticels (`lenticelStrength=0.82`), volumetric shading (`crownShade=0.32`, `lobeShade=0.65`) |
| `european-beech` | Muddy bronze leaves (`R > G`: `0.021/0.0158/0.0067`), olive bark, blue sky reflection on walks | Smooth silver-grey bark (`0.135/0.140/0.142`), sunlit summer beech green (`0.042/0.074/0.018`), deeper interior (`interiorDarkening=0.50`, `crownShade=0.34`, `lobeShade=0.80`), low sheen (`cuticleGloss=0.12`, `leafSheen=0.03`) |
| `date-palm` | Pinkish-tan bark (`0.325/0.1975/0.135`, `+0.44` red fissures), smooth base cone (`flareRadius=2.0`), near-black leaflet undersides, pale skirt | Warm weathered brown diamond-boot bark (`0.128/0.098/0.068`, dark fissures), `flareRadius=1.28`, olive-sage leaflets (`R > B`: `0.076/0.102/0.058`) with wrap/translucency (`lightWrap=0.45`, `diffuseTransmission=0.65`, `leafSheen=0.02`), dry grey-brown skirt (`0.155/0.128/0.088`) |

## Opus evaluation and polish pass

- Claude Opus (`claude -p --model opus --effort high`) evaluated the initial Rung 2A sheets side by side against Rung 1A/1B baselines and nature references (`raw/opus-r2a.md`) and returned **PASS WITH POLISH**, identifying four targeted material adjustments:
  1. Remove residual `B > R` teal/mint cast on spruce and date palm needles/leaflets and lower `leafSheen`.
  2. Deepen oak and beech crown interiors (`crownShade`, `lobeShade`, `interiorDarkening`) and warm beech leaves slightly toward spring/summer yellow-green.
  3. Replace speckled grey gravel on the birch base (`lichenStrength=0.45` over uniform `0.05` dark bark) with coarse dark fissures cutting through grey-white plates (`mature=0.24/0.23/0.21`, `ridgeScale=0.045`, `plateScale=0.14`, `lichenStrength=0.15`).
  4. Warm palm trunk bark and desaturate withered skirt fronds toward dry grey-brown.
- All four adjustments were applied, re-rendered across all 5 species and 4 walk strips, and verified visually.

## Verification

- `cargo test --profile ci -p telperion-core --lib material` — 5 passed, 0 failed (`blend.rs` updated to assert exact interpolated midpoint instead of hardcoded `0.625`).
- `cargo test --profile ci -p telperion-render --lib` — 99 passed, 0 failed (including WGSL Naga + Tint rules and shadow kernel hardware probe).
- `cargo test --profile ci -p telperion-render --test shadow --test sun_cache` — 7 passed, 0 failed.
- `cargo test --manifest-path bench/Cargo.toml --release --features stills` — 25 passed, 0 failed.
- Stills + walk-stills render peak RSS: `448.7 MiB`; all age-40 realize times `11.2-15.5 ms` (`6.6k-32.0k` leaf instances).
