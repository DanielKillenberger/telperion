# Bark exfoliation realism, 17 Dec 2026

Daniel found the [first set of close-ups](../multi-age-bark-exfoliation/peel.jpg) too graphic. This pass follows `39def77ad` on Draft PR #280. The seven material rows at 406–412, the preset files and the mesh pipeline are unchanged.

## What to inspect

- [Hero close-ups](peel.jpg) use the four studies below in order. The rows show the original renderer at seed 1, then the revised active field at seeds 1 and 7.
- [Context](context.jpg) shows the same seed 1 pair under low sun. The bottom row compares Silver Birch and European Beech on the base to the same two dormant controls on the candidate.
- [Mixed Forest](forest.jpg) shows the grove and a close approach to the birch. Columns show base, dormant and four active materials on eight streamed trees.
- [UE5.9](unreal.jpg) compares the default oak with a dynamic material using the revised Eucalyptus exposure colours under the same rotated sun.

The Hero studies use Silver Birch geometry at age 31. Use the [original cameras](../multi-age-bark-exfoliation/RESULT.md#camera-and-controls). Convert the hex channels to linear values with (channel / 255) raised to 2.2. The colours describe study overrides, not new species presets.

| Study | Cell size (m) | Elongation | Fresh / early / late / mature |
| --- | ---: | ---: | --- |
| Rainbow Eucalyptus | .012 | 16 | 668956 / b97b40 / 834c49 / 584b43 |
| Broad-leaved Paperbark | .034 | 1.3 | ecdbb6 / d1b185 / af805b / 7b5c48 |
| London Plane | .043 | 3.3 | e2d4af / b7ad80 / 85805f / 655e4c |
| River Birch | .034 | 0 | f2daba / d69d78 / ab684b / 694735 |

Use 1 for exfoliation, curl and edge lift. Set mature radius, lichen strength, plate identity and dome to zero. Ridge scale .023, grain strength .22, plate scale .035, roughness .83, depth strength .08, lenticel tint −.25 and lenticel strength .015 (.11 for River Birch). Omit exfoliation and both intermediate pigments for the reference.

## Surface

Early trials still drew thin, even contour lines on River Birch. The final field varies how far the sheet lifts along each edge. It turns the normal through a crest and reverse slope on the older face, bleaches the dry fibres and shades the younger face beneath. The roughness response keeps fresh tissue smoother than the crest. The grain keeps its vertical direction even where the tear runs across the stem. All detail is filtered in rest coordinates. A grazing view still has the original silhouette because these are surface normals and contact shadows. No sheet geometry, texture assets or draw passes were added.

## Checks

Both generation and compile-size guards passed. The 16 focused renderer checks cover shader validation, material table layout, streaming replacement and rollback, dormant call sites, age filtering and anisotropy. On the RTX probe at 0.1 mm per pixel, the lifted side reaches a slope above .65 and the shadowed side exceeds .55. With all four pigments set to the same grey and lift at zero, the variation across the grain exceeds 1.5 times the axial variation. At the distant footprint the field returns uniform grey. All 12 material tests passed, including generated-header drift.

UE5.9 DXC compiled the generated HLSL to validated Vulkan SPIR-V. Comparing 512 axial positions spaced 21 mm apart with the WGSL compute probe gave maximum absolute error 4.29 × 10⁻⁶ and p95 2.24 × 10⁻⁸ across 4,096 pigment, freshness, slope, shadow and amount components. Graph 4.4 updates the bark grain path. Both cooked defaults carry the same graph version sentinel.

The [earlier local gate](../multi-age-bark-exfoliation/RESULT.md#round-1-checks-17-dec-2026) recorded seven GPU failures reproduced on the base. This pass ran the targeted checks above and leaves those thresholds unchanged. [Queue notes](FRICTION.md) record interruptions.

## Dormant comparison

The original 21 pairs match `eaac34859` byte for byte at 1024² on the RTX 3080. They include eleven preset RGBA frames, eight original zero-strength studies and two Forest views. All eight additional controls using the revised study overrides also match. The 11-preset SHA-256 manifest including authored values, generation records, atlas keys, draw counts and fresh pixels is `c72564213cd66b1729ec4345e7f716ec1063c31eec84533a12930c0eae652b5c`. Generation digests carry forward from the previous revision because the generator is unchanged. The grove and close-up match the previous [Forest hashes](../multi-age-bark-exfoliation/RESULT.md#round-1-checks-17-dec-2026), with 12 and 13 draws respectively at both settings.

Eucalyptus now shows narrow, broken ribbons with ochre and muted green streaks. The second seed still shares some markings on similarly sized stems because rest coordinates drive the exposure. Paperbark shows the clearest undercut at the bottom of a sheet. London Plane has broad interlocking edges with partial lift. The horizontal River Birch layers carry finer, lower-contrast rims. In the low sun the fine lines recede and the larger sheets remain visible. The Forest approach shows darker bark in shade and the original silhouette on both sides of the fork.

Raw PNGs and comparison logs are local under `.flow/evidence/multi-age-bark-exfoliation/raw/`. Use `real-before`, `real-after`, `real-context-before`, `real-context-after`, `forest-base`, `real-forest-dormant`, `real-forest-active` and `real-ue`.

## Live consumers

UE5.9 live Vulkan verification passed with the final generated shader. The standard 120-frame age-40 Oregon white oak test measured 73.7 fps (13.578 ms GPU). The separate active comparison shows fine, irregular grain in the coloured strips. It uses a dynamic instance on the same oak and is a visual check only.

The built-in browser had no WebGPU adapter. Headless Chromium with Vulkan reported NVIDIA and no fallback adapter. Live Studio passed Exfoliation 0 → 1 → 0 on Silver Birch in wind, including a camera approach and retreat. The Studio approach entered the leaves. The separate WebForestRenderer probe resolved the trunk at close range. It streamed eight trees in wind, approached the active material, retreated, cleared the forest and approached the dormant replacements. All three views used nine draws, with no page or console errors.

## RTX timing

The original ABBA protocol compares `eaac34859` (A) with the dormant candidate (B) at 1920 × 1080 in the Vulkan ci profile. Each of five blocks uses 120 timed frames per leg. Compute 100 × ((B₁ + B₂) / (A₁ + A₂) − 1) from each leg’s median GPU time and report the median of the five blocks. Active cost compares the same candidate with the field off and on. The scenes use a bare Silver Birch close-up and the eight-tree establishing camera. Four trees activate in the mixed cost test.

The first idle check timed out after 80 GPU utilization readings between 12% and 55%. No timed frame was taken during that wait. Relative to `39def77ad`, removing the active-only lines leaves identical Hero and Forest wood stages and the same legacy plate network.

The second idle check also timed out, with 80 readings from 6% to 97%. Neither window met the two readings at or below 5% separated by five seconds. The new ABBA result remains pending. The earlier 0.000% Hero and −0.0143% Forest measurements belong to the [previous implementation](../multi-age-bark-exfoliation/RESULT.md).
