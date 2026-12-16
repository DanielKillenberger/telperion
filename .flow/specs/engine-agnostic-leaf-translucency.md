---
id: engine-agnostic-leaf-translucency
title: Engine-agnostic leaf translucency
after: [core-unified-path-b-materials]
---

## Goal

A leaf grown from the same inputs transmits the same linear RGB fraction in Studio, Forest and Unreal Engine 5.9. Each engine supplies illumination and shadows.

## Acceptance Criteria

- **R1** Share Beer–Lambert attenuation and face optics in telperion-materials and its Naga-generated Unreal include. Thickness accounts for veins once. Preserve reciprocal transmission, darker veins, thin margins, matte pale undersides and flower geometry. Suppress woody connectors smoothly. Zero strength transmits nothing and unlit leaves stay dark.
- **R2** Measure every mip before changing filtering. Integrate transmission and re-encode effective depth if the peak-channel mean differs from mip zero by more than 1.5/255. Require CPU/GPU mean absolute error below 1.5/255 at every level on the four reference presets.
- **R3** Studio and Forest apply directional and broad transmission once. Shadow visibility controls sunflecks independently of sky exposure. Check the angular response against the Unreal wrapped GGX reference.
- **R4** Version and recook the masked Two Sided Foliage graph on UE 5.9. Supply the coefficient directly to Subsurface Color, retain default Opacity and one-sample Opacity Mask. Verify Substrate conversion, Lumen on/off and the existing daylight, foil and shadow guards.
- **R5** After cross-family code and security SHIP, inspect every RTX 3080 WebGPU and live Unreal PNG. Compare seed 42 maple, oak, birch and spruce front/back, 10 cm leaf faces, outer cluster, interior sunflecks and dark controls. Check an eight-tree WebGPU distance sweep for pumping. Retain compact comparisons and [measurements](../evidence/engine-agnostic-leaf-translucency/RESULT.md).

## Boundaries

Keep the existing botanical inputs, seed diversity, geometry, two procedural RGBA8 atlases, FFI, component and stock engine. No bitmap, species branch, export change or additional VRAM.

## Decision Context

Option C from the owner's research brief uses the authored tint as pigment weighting and neutral extinction. The host approved the mip threshold and retained WebGPU phase shape on 15 Dec 2026. The bake owns the vein multiplier. The previous graph added canopy bounce to the coefficient and applied a separate attenuation law. Unreal supplies its own scattering and indirect illumination.

The baseline peak-channel mip bias was at most 0.363/255, so keep linear
depth filtering. Birch failed CPU parity at the last level (1.625/255).
Increasing the coarse quadrature to 32 by 32 reduced this to 0.625/255.
After deleting the shader relief multiplier, the existing vein contrast
test failed. Calibrating the single baked factor to 2.6 restored contrast
and the peak-channel bias remained below 0.595/255.

The host approved applying volumetric exposure to sky bounce and the far
hemisphere after two overcast tests showed insufficient canopy depth. Unreal
keeps sky exposure in AO. Deleting duplicate crown shading alone left the
oak close-up median at 0.291 against the 0.32 floor. A bounded additive
green-dominance correction calibrates reflected pigment under ACES, leaving
transmission and the zero-light response unchanged.

## Digest

No inferred requirements. Share intrinsic leaf optics and verify the distinct lighting adapters with shader probes, live comparison and a moving forest. No open design questions.

## Friction

- 15 Dec 2026. Comparing the five unrelated red GPU fixtures to a clean
  base cost two minutes. The host confirmed all five on the base and
  reserved fixture work for a separate change. Preserve the assertions
  and reuse those measurements when investigating.
- 15 Dec 2026. The anatomy guard matched “lobes” in a shader comment,
  costing one minute including renewed review. Resolved here by naming
  the two scattering terms unambiguously.
- 15 Dec 2026. Hardware adapter selection and UE configuration cost
  about three minutes. Use headless Chromium shell with Vulkan, isolate
  hot reload from captures, put the Substrate override in RendererSettings
  and verify its runtime value. Local setup only.
- 15 Dec 2026. Cold Substrate shader compilation stopped with SIGTERM
  after about three minutes. Temporary config restored and orphan workers
  stopped. The host deferred the live retry. Use a bounded worker count
  for a future check. Conversion was verified in source only.

## Open

The live Substrate check remains inconclusive. The host requested a
Draft with that limitation and the five inherited GPU assertions disclosed.
The [report](../evidence/engine-agnostic-leaf-translucency/RESULT.md)
also identifies a small stippled area on the isolated Studio blade.
