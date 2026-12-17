# Multi-age bark exfoliation — audit, 17 Dec 2026

Phase 1 only, base `eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d`. No build, new capture or performance measurement yet.

The supplied `species-500-gap-audit/RESULT.md` (worktree `30750065-1fb0-4003-a2b5-670de07a11e8`, rank 2, estimated 28/500) reports these outcomes. The companion overrides below preserve the two original probes for replay. Both start with Silver Birch, seed 1. These are diagnostic materials, not calibrated species.

- **7**, age 30, orange at full peel. **7a** with half peel plus tint adjustments gave green/orange islands on the same 7,972 runs, lacking four ages in coherent ribbons.
- **26**, age 31, and **26a** with reduced peel and broader scales gave shallow cream/tan patches. The audit separates free sheet geometry from the requested surface relief.

```
7  /material peelCurl=1 plateEdgeLift=1 plateIdentity=1 plateElongation=16 ridgeScale=0.036 barkRed=0.12 barkGreen=0.44 barkBlue=0.06 peelRed=0.56 peelGreen=0.12 peelBlue=0.035 crestStrength=1 crestBlue=0.27 fissureStrength=1 fissureRed=0.33 matureRadius=0
26 /material peelCurl=1 plateEdgeLift=1 plateIdentity=1 plateElongation=1 ridgeScale=0.036 barkRed=0.64 barkGreen=0.55 barkBlue=0.41 peelRed=0.36 peelGreen=0.24 peelBlue=0.14 plateDome=1
```

## Source checks

- `telperion-render/src/shaders/plates.wgsl` uses a warped circular lattice. Its axial run is cell size × (1 + elongation), circumferential span is cell size × (1 + 3 × curl). `bark_plate_identity` returns identity, coverage and lip. `smooth.wgsl::smooth_colour` has one inner colour. `wood.wgsl` applies this before weathering and computes a separate groove.
- `shaders.rs::forest_wood` includes shared `bark.wgsl` but omits plates and smooth. Forest uses `bark_pigment` and a per-material storage table. Both paths already carry local surface, radius, footprint and bark maturation. Height/radius maturation alone gives no local exposure history.
- `telperion-materials/src/inputs.rs` packs twelve bark bake floats. The CPU and WGSL bakes already supply periodic paper relief. Neither packs a pigment sequence. `src/hlsl.rs` generates the Unreal header from MATERIAL_MATH. The Unreal default bark graph reads along, circle and radius and has peel curl in BarkSkinParams. New pigment inputs need an additive route past the existing FFI layout.
- `telperion-core/src/catalogue/{mount,tests}.rs` and `material/params.rs` show highest wire 405, material validation index 114. `params.rs::wire` emits every row. Generated metadata includes internal Ordinary plus eleven selectable presets. Silver Birch and Yoshino Cherry have nonzero peelCurl (0.30 and 0.12). Existing controls cannot be the sole activation test.
