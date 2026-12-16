---
id: backlit-leaf-radiometry
title: Separate transmission tint from optical strength
after: [leaf-translucency-visual-parity]
---

## Goal

Daniel could not see convincing translucency in the paired crown shots.
The live oak controls logged linear RGB (0.24,0.52,0.07) and strength
0.55 from both adapters. At depth 0.65 the baseline GPU test returned
0.1493051 peak transmission. In the isolated Studio frame the midrib
followed the surrounding tissue up to 128 versus 150 display luma.

## Acceptance Criteria

- Use the existing tint for spectral weighting and strength for amplitude.
  Target 0.25–0.45 peak for the three reference broadleaves at nominal
  depth and under 0.003 for spruce. These are artistic calibration targets.
  Preserve zero strength, no light, woody connectors and a single depth law.
- Compare Studio and Forest directional response to UE 5.9 wrapped GGX
  in Lambert-normalized units. Preserve the authored diffuse share.
  Recheck mips, regenerate HLSL and recook the stock graph without
  changing any preset, parameter, FFI, texture count or component.
- Demonstrate the difference with identical on/off macro cameras, sky-only
  controls, red maple, oak and birch crown details and all four whole trees.
  Inspect post-SHIP stills, 14 UE guards, browser and distance sweep.
  Record [measurements](../evidence/engine-agnostic-leaf-translucency/RESULT.md).

## Decision Context

The request for stronger transmission supersedes the initial raw RGB
weighting. There is no sRGB decode in either material adapter. The
directional comparison is in incident irradiance units and cannot imply
equal display values between different lighting systems.

The new contrast crossed the mip threshold on maple (−1.5267/255 at
level 6), superseding the linear-depth decision. Both bakers now average
transmission, then pack effective depth. The original HG comparison
also gives way to matching the UE directional term in Lambert units.
A separate broad term retains the existing diffuse share in WebGPU.

In the first live trial, red-dominant tissue turned orange and 2.72%
of the oak close-up exceeded green 175. Suppress green continuously
with red dominance and halve the earlier UE diffuse lift. The atlas
fixture at strength 0.45 gave near-equal front/back green (181/177).
Use 0.85 to exercise strong backlighting with the same >10 separation
and <2 Studio/Forest error. The live on/off comparison checks the
unmodified reference preset.

## Friction

16 Dec 2026. The chained diagnostic recook and guard check stopped
with exit 143 after rendering. Checking the saved images separately
cost 20 seconds. A paired run also stopped during maple after a minute.
Resuming only maple and replaying Studio after all four camera files
were present completed the set. Use one command per preset and run
the checker separately. No permanent harness change is needed.
