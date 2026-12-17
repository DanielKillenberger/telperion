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
