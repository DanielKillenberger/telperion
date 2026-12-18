# Thin-stem exfoliation on 18 Dec 2026

A is e33c4a721, B is this change. The base RTX test returned 0 instead of 1 for a 4 mm cane. The software WebGPU probe independently returned 0 at 6 mm and 0.15625 at 10 mm.

## Matched study

Start with European Beech, seed 1, age 12 and the existing `crates/telperion-render/tests/common/stool/rosemary.json` study. It models a branching habit, not a calibrated species. Keep the leaf overrides. Use 4 mm maturity and ridge, 1 mm shoot radius, 5 mm plate cell size, 8 mm plate scale and elongation 16. Set exfoliation, curl and edge lift to 1. Set lichen, plate identity, dome and lenticel strength to 0. Grain strength 0.18, roughness 0.83, depth strength 0.08. Convert fresh, early, late and base RGB f2d6a1, c09670, 945939 and 523c31 to linear with (channel / 255)^2.2.

The fifteenth lateral (curve run 15) measures 14.4 mm at grade. It narrows to 12.3 mm at (−0.122, 0.251, 0.062) m and 6.8 mm at (−0.186, 0.297, 0.089) m. Aim at (−0.15, 0.26, 0.08) from offset (−0.075, 0.01, 0.145) with 38° field of view for 1024² native stills. Hero uses Bare. Forest streams eight shrubs on seeds 1–8 through add_tree_streaming, promotes the full meshes through submit_hero_mesh and runs 36 frames. The camera sees foliage in Forest.

Use the same catalogue floats in the staged Unreal QA component before RebuildSessionFromParams. For shot 3 use a 36° field of view, target (8, 15, 26) cm, offset (17, 8.8, 1.2) cm. Shot 03b turns the sun 95°. The standard oak verifier does not apply to the shrub study. Full-size PNGs live in the worktree under raw/{before,after}, with Unreal in ue/ under each.

## RTX 3080

[Comparison](RTX.jpg) shows A above B. Long, pale fibres follow the bend, with broken dark strips between them. At 9 mm maturity the upper thin tip returns to shoot skin sooner. Forest foliage masks part of the lower bend. The lit part of the cane stays visible. The changed pixel counts are 269,022 for Hero at 4 mm maturity, 240,105 at 9 mm and 132,141 for Forest at 4 mm. Both streamed runs promoted two Hero trees.

All 12 catalogue Hero PNGs at seed 1 matched every byte at 1024², including Ordinary and Scots Pine. SHA-256 of the concatenated binary SHA-256 digests in filename order was `5d1521587e62c1a5e07890db04e0b917ab7c9ca96855abd91ad4013ce15aff7e`. Active 0 and 22 mm maturity controls and the eight-shrub Forest view at zero exfoliation also matched byte for byte. The dormant comparison used the same camera, material overrides and seeds as the active study except for the single named parameter.

## Studio WebGPU

[Studio comparison](STUDIO.jpg) uses the same target in Bare with zero wind and offsets (−0.25, 0.034, 0.48) and (−0.075, 0.01, 0.145) m. Headless Chromium with Vulkan reported NVIDIA and no page errors, console errors or HTTP error responses. The MergeFoundry browser had no WebGPU adapter. Chromium's full-page screenshots showed only the background on both revisions even when the renderer reported draw calls. The 1134×828 canvas PNGs come directly from the running Studio stage capture queue before presentation. The comparison uses canvas1 and canvas3 from each run. The base page loads the saved base renderer Wasm. The full upper fork keeps its old flakes while the narrow diagonal stem changes from smooth to streaked across the bend.

## Verification

The 4 mm assertion failed on base (`left: 0.0`, `right: 1.0`) and passed on the candidate. Both guards passed. On RTX, 16 shader and four bark plate tests passed. All 12 material tests with hlsl passed including generated shader drift. The parameter reference test, npm build, artifact budgets and 674 Vitest tests passed. Wasm is byte-identical at 1,322,571 bytes (SHA-256 bbf394e2690b0b6843137de0c13d79903a4003dc132591e8bf55edb4f92d58a7). The three.js output is 15,973 bytes. The host deferred the full local gate for this unmerged draft while five builds shared the machine. Hosted CI remains required.

## Default timings

RTX 3080 Vulkan. Hold the GPU lock around five ABBA blocks per scene, two resident binaries, GPU timestamps at 1920×1080. Each leg warms 24 frames then takes the lower median of 120 summed selection, shadow, surface and vegetation intervals. Report 100 × ((B1+B2)/(A1+A2) − 1) per block. Hero uses seed 1 European Beech. Forest uses the eight streamed rosemary studies with exfoliation zero. Its camera looks from (2, 1.4, 3) to (2, 0.6, −4) m at 38°.

The first version used a mutable local for the blended maturation fraction. Hero returned −0.0032, −0.2164, −0.7680, −0.6648, −0.2630% (median −0.2630%). Forest returned −0.3530, +0.3868, +0.7118, +1.5182, +11.2155% (median +0.7118%, missed target). Timing alone cannot attribute the change to the local variable.

The host approved restoring immutable bindings in both shaders and one Forest remeasurement. Remove lines ending in `// PEEL` as wood_lit does, concatenate the remaining non-whitespace characters, and compare to e33c4a721. The wood stage SHA-256 is ce08809329af77a462df4a39a1e6627584e5efc01bde8423f750b0e584cc398f and Forest stage SHA-256 is 4a9fc84298a6e4ad3bbfb53378ac5475e9399adfde5143d2043c114004dbbd77 on both revisions. Forest omits the entire changed math module when dormant. Hero includes the module for plate identity without calling the new functions when dormant.

The final Forest ABBA blocks measured +0.1552, +0.1449, +0.1942, +0.3625, +0.1618% (median +0.1618%). This misses the requested ≤0% threshold despite equivalent dormant source. The active Forest PNG matched the first revision, and the dormant PNG matched the base. No additional timing runs were made.

## UE 5.9 and final checks

[Live UE Vulkan comparison](UNREAL.jpg) uses the RTX 3080 in offscreen mode with the 4.7 packaged graphs after recooking. Both directions of light reveal long pale strips on the same 6–14 mm lateral, replacing the flat brown section. Shot 03 changes 208,200 pixels and 03b changes 209,161. The two runs each show 287,551 wood vertices, 429,566 wood triangles and 24,685 leaf instances. Each commandlet finished with zero errors and two warnings. The study uses a temporary override in the QA staging project only.

After restoring immutable bindings, the repeated Hero PNGs (all 12 controls and four active studies), both Forest stills and all four Studio canvas PNGs matched the first candidate byte for byte. The compile size guard, 16 shader tests and four bark plate tests passed again. The host accepted draft delivery with the Forest timing miss open, with no further timing reruns. The Hero timing above predates the immutable binding restoration. Full-resolution repeats are in raw/final. The matched UE pair is in raw/before/ue and raw/after/ue.

The final UE images above include review fix S1. With 4 mm maturity, applying the existing bark clamp to a 1 mm radius gave smoothstep(1.5, 4, 2) = 0.104. Passing the true radius and matching arc gives smoothstep(1.5, 4, 1) = 0. The recooked bark asset contains the UV2.x call. The variant test passed after S2 extended it to cover the maturity call and unindexed shedding access.
