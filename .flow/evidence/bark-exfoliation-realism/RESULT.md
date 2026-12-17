# Bark exfoliation realism, 17 Dec 2026

Daniel found the [first set of close-ups](../multi-age-bark-exfoliation/peel.jpg) too graphic. The first realism review on Draft PR #280 found the same patch outlines on seeds 1 and 7, too many continuous stripes and outer bark marks in exposed tissue. These sheets cover the follow-up on `03cec2999`. Branch rosettes and pinna continuation retain wires 406 and 407. The seven bark rows moved to 408–414. Material checks remain 115–121.

## What to inspect

- [Hero close-ups](peel.jpg) use the four studies below in order. The rows show the base renderer at seed 1, then the revised active field at seeds 1 and 7.
- [Context](context.jpg) shows the same three rows under low sun. The bottom row compares Silver Birch and European Beech on the base to the same two dormant controls on the candidate.
- [Mixed Forest](forest.jpg) shows the grove and a close approach to the birch. Columns show base, dormant and four active materials on eight streamed trees.
- [UE5.9](unreal.jpg) compares the default oak with a dynamic material using the revised Eucalyptus exposure colours under the same rotated sun.

The Hero studies use Silver Birch geometry at age 31. Use the [original cameras](../multi-age-bark-exfoliation/RESULT.md#camera-and-controls). Convert the hex channels to linear values with (channel / 255) raised to 2.2. The colours describe study overrides, not new species presets.

| Study | Cell size (m) | Elongation | Fresh / early / late / mature |
| --- | ---: | ---: | --- |
| Rainbow Eucalyptus | .012 | 16 | 668956 / b97b40 / 834c49 / 584b43 |
| Broad-leaved Paperbark | .034 | 1.3 | ecdbb6 / d1b185 / af805b / 7b5c48 |
| London Plane | .043 | 3.3 | e2d4af / b7ad80 / 85805f / 655e4c |
| River Birch | .043 | .38 | f2daba / d69d78 / ab684b / 7f553d |

Use 1 for exfoliation, curl and edge lift. Set mature radius, lichen strength, plate identity and dome to zero. Ridge scale .023, grain strength .22, plate scale .035, roughness .83, depth strength .08, lenticel tint −.25 and lenticel strength .015 (.11 for River Birch). Omit exfoliation and both intermediate pigments for the reference.

## Surface

Early trials still drew thin, even contour lines on River Birch. The final field varies how far the sheet lifts along each edge. It turns the normal through a crest and reverse slope on the older face, bleaches the dry fibres and shades the younger face beneath. The roughness response keeps fresh tissue smoother than the crest. The grain keeps its vertical direction even where the tear runs across the stem. All detail is filtered in rest coordinates. A grazing view still has the original silhouette because these are surface normals and contact shadows. No sheet geometry, texture assets or draw passes were added.

## Seed and surface checks

The high 24 bits of a multiplicatively mixed skeleton seed fit in the unused alpha channel of PeelLate. Each consumer translates the cylindrical rest coordinates by a fixed offset before sampling both broad exposure zones and individual sites. The tangent still uses the original circle. There is no time or camera term. The offset is per specimen, so a clone with the same seed, shape and material can reproduce the same markings. Active Forest rows can now differ by seed. Dormant trees still share zero-valued shedding rows.

Two scales of slowly varying noise and neighbouring sites’ release thresholds leave parts of the trunk mature. The same field compresses and stretches the transverse sheets. Young tissue retains the fine fibre pattern while its coarse surface normal, lenticels, height, cavity and horizon shadow fade together. Unreal graph 4.5 also tapers rim slope with view facing between 0 and 0.6. The two cooked defaults share a graph version sentinel.

The generated browser metadata matches all 12 base entries after removing exactly the seven new zero fields, including the internal Ordinary entry. The catalogue, identity, material-detail and parameter-reference checks passed (14, 8, 5 and 2 cases). The [prior local gate](../multi-age-bark-exfoliation/RESULT.md#round-1-checks-17-dec-2026) recorded seven inherited GPU failures against the earlier base. This follow-up does not change their thresholds. [Queue notes](FRICTION.md) record build and timing delays.

Raw PNGs and comparison logs are local under `.flow/evidence/multi-age-bark-exfoliation/raw/`. Use `real-before`, `real-after`, `real-context-before`, `real-context-after`, `forest-base`, `real-forest-dormant`, `real-forest-active` and `real-ue`.

The eight FFI and twelve sweep checks passed, as did the generation-limit and compile-size guards. The 17 renderer checks include the streaming paths, layout, rollback and shader validation. Over 512 axial samples, more than 80 freshness readings differ by over 0.2 between specimen phases. At least ten adjacent samples keep the full mature surface and smooth tissue attenuates it to under 5%. The repeated field was identical. All 12 material checks passed, including the HLSL drift check. The regenerated header retains the petal surface from #279. Comparing the seeded WGSL and UE5.9 DXC probes at 512 positions gave a maximum absolute error of 1.051 × 10⁻⁶ and p95 zero across 4,096 response values.

The direct generation and mesh SHA-256 manifest for the eleven presets matched `03cec2999` exactly at `2d3e2864a003f71ebeb0733688930611ff8f43a5eed3e97331e48f129e7ff1d8`.

## Dormant proofs and GPU cost

All 21 original 1024² RGBA pairs match the base byte for byte. They include eleven presets, eight zero-strength studies and two Forest views. The eight revised study controls also match. The preset manifest hash including authored values, generation digests, atlas keys, draw counts and raw pixels is `c72564213cd66b1729ec4345e7f716ec1063c31eec84533a12930c0eae652b5c`. Grove and birch close-up retained 12 and 13 draws respectively with four of eight trees active. The dormant Forest hashes are `567ac6ffdd7d58f5fe14dfd6f7c69d35290a13c42c17029f9bc52797d1b38aef` and `e3c8465c219b607fc89649628dfce6f3bb65c9959d0aa0ba81ef80474f523d97`.

The RTX 3080 showed 2% then 0% utilization five seconds apart with the GPU lock held. Separate ci-profile builds rendered 1920 × 1080 on Vulkan. Each leg timed 120 frames after warmup. Each block reports 100 × ((B₁ + B₂) / (A₁ + A₂) − 1) from leg p50 GPU times in ABBA order. Dormant compares the candidate to `03cec2999`. Active compares on versus off in the candidate. All five blocks are included. The dormant medians pass the nonpositive limit. The spread precludes a reliable claim of speedup.

| Scene | Blocks (%) | Median (%) |
| --- | --- | ---: |
| Dormant Hero | +0.0564, −0.2813, −3.6067, −6.4491, +3.7713 | −0.2813 |
| Dormant Forest | −3.8765, −0.6471, −0.4857, −0.0933, −0.3430 | −0.4857 |
| Active Hero | +29.6871, +28.6211, +37.0432, +21.8543, +25.5172 | +28.6211 |
| Active Forest | +18.0401, +3.9241, +3.7487, +3.8137, −0.9834 | +3.8137 |

The timed Hero view is a close approach to bare Silver Birch. The Forest establishing view uses eight streamed trees, five Mid and three Far, with 13 draws and 40,988 instances. Alternate trees activate in the mixed cost probe. These figures cover steady frames in these views. They exclude the one-time shader compilation on first activation.

## Live checks and close inspection

UE5.9 Vulkan QA passed on the cooked graph at 75.2 fps (13.299 ms GPU) over 120 frames for the standard age-40 Oregon white oak. The [active shot](unreal.jpg) is separate from that timing. In the native 1280 × 720 pair, the dark coarse fissures remain in the lower intact bark and fade under the upper green and ochre exposure. The sun, silhouette and camera are unchanged.

I inspected the native 1024² close-ups of both seeds for each study. Seed 1 has a central fan of Eucalyptus ribbons above a quiet lower-left surface. Seed 7 leaves the centre intact and runs down the right side. Paperbark shifts from small pale openings on the left to a broad opening high on the right. London Plane moves its broad smooth sheets from below the centre to above it. A few tiny angular marks persist near the left edge of the seed-1 bole. The foliage-free diagnostic tree also has bare twigs crossing the upper corners.

For River Birch I compared both seeds at 34 mm and 43 mm, including both low-sun views. The narrower setting still resolved into closely spaced stripes below the fork. I kept the broader, less regular sheets at elongation .38. Seed 1 has a broad intact section at centre right and papery curling edges at left. Seed 7 opens a larger pale sheet just above the centre. Both show interruptions between groups of strips under low sun. The additional zero-strength pairs matched the base up close and at low sun.

The built-in browser could not obtain WebGPU. In headless Chromium with Vulkan, [Studio](studio.jpg) passed Exfoliation 0 → 1 → 0 on the seed-1 Rainbow study at age 31, wind .22. I used Bare view, panned to the trunk and zoomed in to inspect the unobstructed exposure. The native screenshot is `studio-close.png` in the raw directory above. The eight-tree browser probe streamed mixed materials, retreated, cleared the forest and approached dormant replacements. All three views used nine draws with no page or console errors.
