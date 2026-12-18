# Wind integration checks, 18 Dec 2026

Compared the merge to PR #285 at `97b6a815a` and master at `7c3697668`. The two new aerial-root packing tests now supply the same empty owner map as other public curve fixtures.

- R1. The CPU regression preserves a 2.5 m Hero pin alongside a 0.75 Mid weight. The shader reads dir.w only inside a nonempty compact page.
- R2. Studio and Forest organ colour and fruit shadow call the same foliage pose function. Forest uses the pooled group in both passes. Base and detail leaves select the bearer, wood selects the pinned limb. Fruit membership still invalidates the shadow cache. The wide fruit pass keeps its rest guard.
- R3. Compared field order and widths after expanding Lighting. All 67 Uniforms fields start on 16-byte boundaries. Volumetric starts at 944, contact at 1184, twig at 1200, shedding at 1584 and wind_frame at 1648. The block ends at 1664 bytes. All five ForestTreeGpu shaders match the 13 Rust vectors (208 bytes). The pipeline parameter catalogue and curve_walk shader match master. Forest counts, slopes and emission retain the 136 mask distinguishing shoots (128) from aerial roots (136).

Formatting and both guards passed. Core filters motion, wind, aerial and shoot passed 73 tests. The exact CPU/Naga selection passed 23 tests covering packing, glides, shadow sampling, layout and shader validation. An earlier substring filter also selected a device-capable sapling test without the outer GPU lock. It reported success and is excluded from the count. No captures, timing repeats or full local gate.

The build and unchanged artifact budgets passed. Core Wasm is 1,314,360 bytes, render Wasm 3,975,058 bytes and Three.js 15,973 bytes. Both material and pipeline parameter declarations match master, including wires 417–429.

R5 S1 identified a four-entry ordinary light layout used with just one fruit binding. With a dedicated vertex-only FruitSun layout, the locked wgpu test `solid_fruit_casts_and_shed_fruit_adds_no_casters` passed in 14.56 seconds without skipping. Formatting, both guards and all 23 CPU/Naga checks passed again.
