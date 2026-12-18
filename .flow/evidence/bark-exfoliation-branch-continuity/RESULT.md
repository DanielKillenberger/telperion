# Branch continuity on multi-age bark

Compare the merged #280 baseline f6c7290aa with this branch. Only the active field changes. The material catalogue, geometry and on-wire inputs are unchanged. The [four diagnostic materials](../bark-exfoliation-realism/RESULT.md) use Silver Birch aged 31, seed 1.

## Measured reproduction

The curve from mesh::drawn places the base of run 32 at (0.046, 1.855, 0.118) m with radius 22 mm, on run 2 at 74.3 mm. The third ring is 17.5 mm. This matches the reported dimensions. The original image has no camera coordinates or run ID, so the precise original pixel is unknown.

The new WebGPU probe sampled the shared WGSL every millimetre. Chromium SwiftShader produced these activation weights. This is a math check only.

| Radius | #280, ridge 30 mm | #280, ridge 10 mm | Revised, both |
|---:|---:|---:|---:|
| 6 mm | 0 | 0 | 0 |
| 10 mm | 0 | 0 | 0.15625 |
| 15 mm | 0 | 0.25926 | 0.59326 |
| 20 mm | 0 | 0.74074 | 0.95703 |
| 22 mm | 0 | 0.89600 | 1 |
| 25 mm | 0 | 1 | 1 |

Hero and Forest use mix_skin with the existing parent share. The response stays in each chart's own coordinates, so the transition blends exposure, pigment and relief together without resampling the parent field at the child's radius. At 36 mm and above the additional size multiplier is one. The old positive ridge and cell controls still go dormant at zero.

## Verification

Both generation_limit_guard and compile_size passed on base and candidate. The 12 material tests passed with the hlsl feature, including the generated include drift check. UE 5.9 DXC compiled the generated include into a Vulkan compute shader and spirv-val accepted it. The built-in browser reported no WebGPU adapter.

[Queue notes](FRICTION.md)

## Taper probe

Scaling the seed offset and root distance by a taper-dependent span moved the field by many cells along a short branch. In a 512-point WebGPU walk at 5–5.35 m from the root (radius 22→15 mm, phase 0.61803395, 0.1 mm pixels) the sum of absolute consecutive changes in normalized freshness was 43.768 on the first revision. Scaling only the local circumference brought that to 3.025. This keeps axial strips aligned as their width narrows. At a 5.5 mm footprint all 512 narrower sheets resolve to the mean. Reuse the same fixed axial span and the original seed translation to avoid a second field evaluation.

The generated parameter descriptions say “wood too thin for plates”. A follow-up could specify 6 mm there. This patch keeps the catalogue unchanged and states the onset interval in the README and Unreal guide.

## RTX 3080 Vulkan comparisons

- [Forks](forks.jpg) and [Hero](hero.jpg) show #280 above and the revised field below. From left, Rainbow Eucalyptus, broad-leaved Paperbark, London Plane and River Birch. The camera is 36° vertical, 1024², Bare, no figure. The fork targets (0.08, 1.89, 0.265) from (0.58, 1.825, 0.145) m. The Hero targets (0, 0.82, 0) from (0.64, 0.91, −0.64). Raw PNGs and RGBA buffers live in ignored raw/{before,optimized}/{fork,hero}.
- In all four forks the leftward lateral was plain grey-brown. The new axial ribbons carry green, ochre and ochre-red along that lateral, thinning into grey. The three other studies respectively show tan and cream patches, pale olive plates and transverse rust-coloured strips. Thin crossing twigs still show shoot skin. The exact pixels changed in 236,300, 225,447, 234,679 and 242,579 positions. Mature Hero differs in 1, 1, 4 and 5 pixels respectively, each by at most one 8-bit level.
- [Eight streamed trees](forest.jpg) use forest_grove placements via add_tree_streaming. Both rows show mixed grove, mixed birch, dormant grove and dormant birch. Four active trees change 7,457 grove pixels. The mature birch close-up and both dormant views remain byte-identical. Draw counts remain 12 and 13.
- All eleven shipped presets matched every 1024² RGBA byte at seed 1. SHA-256 of their concatenated binary SHA-256 digests, sorted by preset ID, is 657722ccb0669f1f917349f533ed2b2a0bf15d9f7b5fac88f67073c58ef8daae.
- The standalone shader test failed at “7 mm: 0” on #280 and passed with the new onset. All four bark_plates tests passed. On RTX 3080, the identical dyadic probe compiled through UE 5.9 libdxcompiler and WGSL measured max and p95 absolute errors of zero across 4,096 components. Use 512 samples with radius (1 + i mod 8)/256, along i/1024, footprint 1/8192 and phase 0.5. The initial taper test normalized the far mean by division and hit 0.50000006 on Vulkan. Checking the weighted mean directly avoids the extra rounding.

## RTX 3080 timing and Studio

On the same 1920×1080 views, use five ABBA blocks of 120-frame GPU medians per leg and calculate 100 × ((B₁ + B₂) / (A₁ + A₂) − 1). A is #280. Small changes are within run variation.

| View | Five blocks (%) | Median (%) |
|---|---|---:|
| Hero dormant | +2.90, −3.91, −0.47, −1.27, −3.39 | −1.27 |
| Hero active | −18.30, −17.80, −16.20, −16.46, −16.17 | −16.46 |
| Forest dormant | −4.32, +0.01, −0.90, −1.29, −0.53 | −0.90 |
| Forest active | −0.08, −0.14, −0.09, −0.35, −0.04 | −0.09 |

The first active Hero run was +0.089%. Hero now skips bark_plate_identity where full replacement suppresses lip and base colour and identity tint is zero. Repeating that workload gave the second row above. Removing PEEL lines gives identical dormant source. Forest does not use this Hero path. The final binary passed 15 shader tests with two ignored.

[Studio WebGPU](studio.jpg) shows the same branch on #280 above and this branch below. Headless Chromium reported NVIDIA on both visits. The camera used the live stage orbit with original Wasm substituted for the baseline. A reload interrupted an extra zoom after saving the matched baseline. Only the matched view is shown.

## Unreal 5.9

Recooked defaults with the release FFI and kept only M_TelperionDefaultBark.uasset. The standard offscreen Vulkan run passed check-ue-visual-qa.py (03b median 0.218 against 0.20). Both commandlet runs ended with zero errors and two warnings each.

[Matched UE fork](ue.jpg) shows 03b on the left and 03c on the right, at 1024² each. For this extra visual probe use Silver Birch at 31, seed 1, with shot 3 aimed at UE centimetres (26.5, −8, 189), offset (−12, −50, −6.5), 36° FOV. The same rotated sun lights both views. Coloured ribbons extend from the main limb onto the shaded lateral behind the foreground twigs. Side lighting rolls off without bright raised edges on the silhouette. The normal contribution retains smoothstep(0, 0.6, viewFacing) in TelperionDefaultMaterials.cpp. This is visual agreement under different lighting and foliage. Exact arithmetic agreement is measured by the DXC probe.

The final optimized binary matched all eleven original PNGs and RGBA buffers in a second complete dormant capture.
