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
