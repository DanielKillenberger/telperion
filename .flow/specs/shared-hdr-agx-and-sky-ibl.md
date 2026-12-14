---
id: shared-hdr-agx-and-sky-ibl
title: Shared HDR, AgX and sky light for every renderer
---

## Goal

Give `crates/telperion-render` one lighting and tone architecture that Tree Studio (`Renderer`), the forest (`ForestRenderer`), headless stills and later scenes all draw through: lit passes write linear radiance into one float picture, one post pass rolls it into the display's range with AgX and a soft glow, and the sky lights the scene from a small baked cube. Before this, each lit shader toned its own output with an ACES fit into an 8-bit target, the forest laid a second grade over that in a pass of its own, and the sky's light was one flat mix of two colours. No pipeline is copied and no shader branches on a species.

## Acceptance Criteria

- **R1:** `src/hdr.rs` and `shaders/hdr_post.wgsl` are the one way a frame leaves either renderer. Lit passes draw linear radiance into `Rgba16Float`, at four samples a pixel resolved into the float picture where the adapter multisamples the colour, the float format and the depth alike, and at one sample where any does not. One post pass applies AgX (inset, sigmoid, outset) and a glow gathered only from light above luminance 1.15, and writes linear display light, which an sRGB target encodes itself. Grey stays neutral, a bright colour rolls toward white on its own hue, and a colour the look carries past the display's brightest is drawn back toward its own grey, so no channel is cut off. The clay view passes through with no curve and no glow, and the collider overlay and obstacle guides are drawn after the tone pass, so the curve never touches them.
- **R2:** `src/ibl.rs` and `shaders/sky_ibl.wgsl` bake a 64×64×6 cube of the sky (Rayleigh gradient and phase, Mie glow) and the sunlit ground under it, with rougher levels down to diffuse light, in under 0.15 ms, and only when the row's sky, ground or sun changes. `ibl_diffuse(n)` and `ibl_specular(r, roughness)` in `common.wgsl` read it; `ambient(n)` and `valley_env_radiance(dir, roughness)` are those, so the ground, terrain, water, undergrowth and every gloss reflection are lit by it.
- **R3:** The Studio floor and sky sit together under the new light: a horizon that pales into the haze, a sky that deepens overhead, a floor with a fine grain and less sky under the crown, no grey wash and no blown white.
- **R4:** Before and after stills at 1920×1080 on the RTX 3080 for Oregon white oak, Yoshino cherry, Japanese maple, Scots pine and the 8-tree grove, each one viewed; the Studio's vegetation time grows by under 0.6 ms a species; the named checks pass.
- **R5:** `[inferred]` A neutral floor still renders neutral under the default daylight (fn-228): the sky's diffuse light on level ground stays the mean of the row's zenith and horizon, whatever shape the sky is drawn in.
- **R6:** `[inferred]` The public surface holds: a caller still makes its targets for `colour_format()` and `samples()`, `tone(colour)` keeps its signature and passes radiance through, and the forest's cinema grade (fn-393) is still switched by `set_cinema_grade`.

## Boundaries

- `material_atlas/{pair,bark,leaf}.rs`, `bark_bake.wgsl`, `bark.wgsl`, `leaf_bake.wgsl`, `leaf.wgsl`, `wood.wgsl`, `forest_wood.wgsl`, `foliage.wgsl`, `forest_foliage.wgsl`, `transmission.wgsl` and `crates/telperion-core/` are not touched.
- No scene-row field is added or re-defaulted. The row's colours stay what an author states.
- No generator change: no tree, seed or mesh moves.

## Decision Context

- **The float picture is the renderer's own.** `Hdr` owns the picture and its glow textures; pipelines are built against `hdr.surface()` and the caller's targets are only what the tone pass writes. This keeps `Frame`, `web.rs` and the timing session as they were. Cost: 8 bytes a texel at each sample count, 81.1 MiB at 1920×1080 and four samples, reported as `post` in `gpu_bytes`. The caller's multisampled colour is written only when an overlay follows.
- **Overlays draw after the curve.** With colliders or guides up, the tone pass lands in the caller's multisampled colour and a last pass draws the overlay over it and resolves; otherwise it lands straight in the single-sample picture. The guides and colliders left the vegetation pass.
- **One post pass, so `forest_post.wgsl` is deleted.** The cinema grade is `Grade.cinema` in the shared pass: the same S-curve, warmth and vignette, with a stronger glow. The creek's mirror textures are float, so `terrain_untone` went with it.
- **The diffuse level's sky is balanced to the row.** The sky drawn is bluer overhead than the mean of zenith and horizon, and the row's sun was set against that mean. The bake scales the sky's share of the diffuse level, a channel at a time, until a surface facing up takes exactly it (R5; `ibl::tests::level_ground_takes_the_sky_light_its_row_states`). The ground's bounce is already of the stated sky and the sun and is not scaled, so a black sky leaves the sunlit ground its bounce (review S4). Rejected: a sky whose picture averages to the mean, which is the old grey sky again; a CPU copy of the sky model to compute the scale.
- **Bark and leaf are not hooked up by name (parent, 14 Dec 2026, "Approved Option A").** `wood_ambient` and the leaf's ambient live in files this spec may not touch while `s-742` and `s-743` are open. Both still light their diffuse sides from the row's two sky colours and its ground, as before this change; only their gloss reads the cube, through `valley_env_radiance`. Calling `ibl_diffuse` and `ibl_specular` from them is the follow-up under Open Questions.
- **The look's constants are fitted by eye** on the four Studio species: exposure 1.25, AgX contrast 1.35 and saturation 1.5, glow strength 0.05 (0.16 under the cinema grade), `RAYLEIGH_DEPTH` 0.1, floor grain 0.5, crown shade 0.6. A CPU model of the curve showed contrast and exposure pairs up to 2.0 and 1.8 move a shaded floor by under 8 levels, so the milder pair stayed.
- **Tests changed to keep their promise.** `environment.rs` compared the sky with a CPU copy of the old curve; it now checks that with no glow a sun twice as bright moves no sky pixel, and that the sky runs from horizon to zenith. Its haze test blacks the floor, because the crown's shade now marks floor pixels the tree changes. `bloom_light.rs` expected a dew error on a float target that cannot blend; the dew now blends in the float picture, so that target draws it. `forest.rs` adds `post` to the memory sum.
- **The clay view is exact to the last bit of a rounding, not to the byte (review S2, declined in part).** The clay room passes the tone pass untouched: no curve, no glow, no encoding by hand, on any target (`hdr::tests::the_clay_room_leaves_the_picture_exactly_as_it_was_drawn`). Against the base, 39 of 2,073,600 pixels of the oak's clay still differ by one level, all on edges, because the samples now resolve in float before the 8-bit encode instead of after. Byte identity would need the clay view drawn straight into the caller's target, which is a second set of every pipeline in the display's format; the brief rules that out ("Zero duplicate pipelines").
- **What review round 1 changed (S1 to S10).** `tone` is the identity, with negative radiance clamped where the post pass reads it. A target that does not encode sRGB takes linear light, as on the base; the encode by hand is gone. Out-of-range colour is compressed toward its grey before the clamp. The bake's key holds only the glow and the valley's sky of the air, so the haze's distance bakes nothing. `crown_radii.w` is the drawn share of the crown, nought in bare wood, and scales the crown's shade on the floor. A failed frame forgets the float picture with the other targets, and the forest stands it up inside the frame's error scopes. The creek mirror's bytes count its float colour.
- **A base failure is left alone.** `prefix_lod::crown_coverage_is_preserved_across_prefixes` fails on `a53cd4e34` at ratio 1.511 against 1.5, failed here at 1.522 before review round 1 and passes since (three runs of three): it measures the crown from drawn pixels and sits on its bound. CI has no adapter and passes it without drawing. The test is not changed.
- **Files beyond the brief's list**, each a line or two the design needs: `forest/terrain.rs`, `forest/undergrowth.rs` (pipelines take `hdr.surface()`), `guides.rs`, `shaders.rs`, `shaders/scene.wgsl`, `shaders/forest_water.wgsl`, `examples/forest_grove.rs` (`--size`), the four test files above and `README.md`.
- **`scripts/gate.py --full` was not run** (parent, 14 Dec 2026); the named checks and the render suite were, and CI runs the rest.
- Results and stills: [RESULT.md](../evidence/shared-hdr-agx-and-sky-ibl/RESULT.md).

## Friction

Four entries in [FRICTION.md](../evidence/shared-hdr-agx-and-sky-ibl/FRICTION.md), for the host to dispose of: the brief's requirement against its boundary; a base failure that looked like this change's; a test pinned to a copy of the old curve (fixed here); local setup.

## Open Questions

- **Hook `wood_ambient` and the leaf's ambient to `ibl_diffuse` and `ibl_specular` by name, about ten lines in `bark.wgsl`, `foliage.wgsl` and `forest_foliage.wgsl`, once `s-742` and `s-743` have merged?** *(owner: host)*
- **Should `prefix_lod::crown_coverage_is_preserved_across_prefixes` be re-bounded or re-measured on master, where it fails at 1.511 (it passes on this branch, by a margin as thin)?** *(owner: host)*
