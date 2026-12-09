# fn-393 — High-fidelity forest landscape overhaul (Result)

Combined with follow-up spec `generation-time-lod-and-pop-free-streaming` in one PR onto `master`.

## Delivered

- **2-Cascade Shadow Maps (`forest/csm.rs`, `near_pack.rs`, `passes/shadow.rs`):** Texel-snapped `2048×2048` near cascade around camera look-ahead smoothly blended into the wide valley cascade, plus vertical bark micro-detail on `forest_wood.wgsl`.
- **Dense Interlocking River-Gorge Valley (`landscape/{ground,stand,flight}.rs`):** `384×384` terrain over `560 m` (`147,456` vertices), `200 m` dense gorge + `174`-tree skyline ridge ring + headland river bend, 8 hero showcase trees, `35%` understory; `set_terrain(None)` and single-tree `Renderer` remain unchanged.
- **Normal-Mapped Terrain, Planar River Reflections, Volumetric Cloud Sky (`forest/reflection.rs`, `forest/sky.rs`, `forest_{terrain,water,sky}.wgsl`):** Analytical soil/rock/moss normal perturbation, organic worn footpath, half-res mirrored planar creek reflections over translucent shallow banks, golden-hour cumulus/cirrus clouds with unified `aerial_haze`.
- **Instanced 3D Undergrowth & Filmic Bloom (`forest/undergrowth.rs`, `landscape/floor.rs`, `forest/post.rs`, `forest_{undergrowth,post}.wgsl`):** `105,000` grass tufts, `16,000` woodland ferns, `11,000` shoreline reeds, `1,150` mossy boulders (`4.3 MB` GPU, `<= 4` instanced draw calls, boulders cast near CSM shadows and reflect in the creek), plus opt-in quarter-res `Rgba16Float` sunlit bloom (`set_cinema_grade`).

## Verification

- All 8 `1920×1080` keyframes visually inspected (`8.5–16.0 ms` GPU, `62–117 FPS`, cached shadow passes).
- 26-second `1920×1080@60` MP4 recorded (`demos/telperion-forest-flythrough-1080p60.mp4`, `1,560` frames, `330 MB`, **`13.40 ms` mean GPU / `75 FPS`**, `p50 12.96 ms`, `p95 19.49 ms`, `44.7 s` wall, spot-checked visually at `4.0 s` and `17.5 s`).
- Live browser `landscape.html` verified (`HTTP 200`, `telperion-render.wasm` `2,330,056 B` / `3.70 MB` ceiling, `module.js` `61,300 B` / `63 KB` ceiling).
- Zero forbidden anatomy words in `.wgsl`, zero species/family names in `telperion-render/src/`, `compile_size` clean, Codex review `<verdict>SHIP</verdict>`.
