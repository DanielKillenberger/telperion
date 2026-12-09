---
id: fn-393-high-fidelity-forest-landscape-overhaul
title: High-fidelity forest landscape overhaul
after: fn-392-forest-landscape-demo-app-and-real-time
---

# fn-393 — High-fidelity forest landscape overhaul (CSM shadows, planar river reflections, clouds, instanced undergrowth, dense woodland)

## Goal & Context

`fn-392` proved a 1,024-tree valley landscape running at 224 FPS mean GPU (`4.46 ms`), but visual inspection showed the surrounding environment still read low-fidelity: bare smooth `2.8 m` heightfield with no bump mapping or ground vegetation, blocky `~35 cm` shadow texels from a single valley-wide shadow map, sparse park-like tree spacing, flat gradient sky, and procedural sine water without real tree reflections.

This overhaul uses our massive RTX 3080 headroom to raise the landscape scene to genuine high-fidelity real-time visuals (`>= 60–120 FPS` at 1080p) across 7 pillars while keeping `set_terrain(None)` and single-tree `Renderer` 100% backwards-compatible:
1. **2-Cascade Shadow Maps (`CSM`):** Texel-snapped `2048×2048` near cascade (`~75 m` around camera look-ahead, `~3.6 cm/texel` — 10× sharper dappled leaf shadows!) smoothly blended with the wide valley cascade (`Cascade 1`).
2. **Dense Interlocking Woodland (`3.4×` denser):** Pack 1,024 genuinely unique seeded trees (including understory young trees `age 10–24` + ancient `age 45–68` giants) into a tighter `~360 m × 420 m` river gorge with `max_heroes = 8` and procedural bark ridge detail on `forest_wood.wgsl`.
3. **Normal-Mapped Terrain & Contact AO (`forest_terrain.wgsl`):** World-space analytical bump/normal perturbation for rough grassy soil, stratified granite rock, and worn mossy trail edges, plus strong root-base humus contact AO.
4. **Real Planar River Reflections & Shallow Depth Refraction:** Half-resolution mirrored planar reflection pass (`y = 0`) capturing real swaying trees, hills, and clouds in the flowing alpine creek, blended via Schlick Fresnel over translucent shallow pebble beds and shoreline foam.
5. **Procedural Golden-Hour Volumetric Cloud Sky & Mie Sun Scattering (`forest_sky.wgsl`):** Multi-layered sunlit cumulus & wispy cirrus clouds drifting in wind + directional golden atmospheric scattering toward the low sun.
6. **Instanced 3D Forest Floor Ecosystem (`forest/undergrowth.rs` + `shaders/forest_undergrowth.wgsl`):** ~150,000 swaying backlit 3D grass tufts, woodland ferns, and shoreline reeds + ~1,200 mossy granite boulders & partially submerged creek stones (casting near-cascade shadows).
7. **Filmic Sunlit Bloom & Tone Grading (`forest/post.rs`):** Subtle warm thresholded bloom around backlit foliage & water sun-glints with crisp filmic contrast, wired into both native `forest_flythrough` and live browser `landscape.html`.

## Acceptance Criteria

- **R1:** 2-cascade shadow maps produce sharp near-field leaf shadows (`~3.6 cm/texel`) seamlessly blended into wide valley shadows without shimmer or cascade seams; `forest_wood.wgsl` carries vertical bark micro-detail.
- **R2:** Dense interlocking valley terrain (`~360×420 m`, 1,024 unique trees) renders with normal-mapped soil/rock/moss, real half-res planar reflections of trees & sky in the creek, translucent shallow riverbanks, and volumetric golden-hour clouds (`forest_sky.wgsl`) with zero regression to `set_terrain(None)` or single-tree `Renderer`.
- **R3:** Instanced 3D undergrowth (grass tufts, woodland ferns, shoreline reeds, mossy boulders) populates the valley floor, creek banks, and tree bases cleanly in `<= 4` instanced draw calls, sways with wind, and casts near-cascade boulder shadows.
- **R4:** Host inspects all 8 `1920×1080` keyframes via `read_file` confirming major visual fidelity jump over `fn-392`, and re-renders the 26-second 1080p60 real-time `.mp4` (`demos/telperion-forest-flythrough-1080p60.mp4`) at real-time GPU frame rates (`mean <= 14 ms`, `>= 70 FPS`).
- **R5:** Live `http://127.0.0.1:5173/landscape.html` serves the overhauled valley within artifact budgets (`telperion-render.wasm <= 3.70 MB`, `module.js <= 63 KB`).
- **R6:** Zero forbidden anatomy words in `.wgsl` (`conformance`), zero family names in `telperion-render`, `compile_size` clean, Codex review `SHIP`, and `scripts/gate.py` `gate: green`.
