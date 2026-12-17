# Exfoliation after fruit and living shoots, 17 Dec 2026

Draft #280 uses 19192a79b as the comparison base. The [previous review](../bark-exfoliation-realism/RESULT.md) covered 5a66f731d. The host reported SHIP and VISUAL_QA PASS for that revision. Its images, shader timings and source for the peeling field are unchanged.

## Integration

Fruit retains wires 408–416 and material checks 115–118. Exfoliation uses wires 417–423 and checks 119–125. The 421 live catalogue entries still skip the three retired wires. All twelve generated families, including Ordinary, exactly match the base after removing the seven added zero values. The four catalogue digests include those fields in the family, walk, override and refusal descriptions.

The new surface follows the young shoot return and precedes the mature surface blend. Both renderers retain the shoot material. Forest keeps lenticel dimensions and tint in the last two atlas words, writes the four shedding vectors after them, and draws foliage before shading wood. Fruit and exfoliation tests use the same GPU probe.

## Comparisons

The two checkouts used separate Cargo targets in 8 GB scopes with two threads. All eleven native generation and mesh digests matched, with SHA-256 `ade63431a227fa3af10bf2963078066d894b4bc5c5354eb0af2e5f42fd157211` for both manifests. Eleven dormant Hero frames and two eight-tree Forest frames matched in RGBA and PNG. Their raw frame hash manifest is `7acba5a3dbc1bc3245ad6d28ed0804484873f53451523f42690f0eac5fa9a846`. Atlas keys and draw counts matched. The grove and close-up retained 12 and 13 draws with four active trees.

I also compared the eight active Hero studies with the approved seed 1 and 7 frames. All eight trunk regions (x 330–679, y 325–919 in the 1024² images) matched byte for byte. The full frames differ. The Rainbow difference masks follow the thinner shoots crossing the trunk and at the edges. No new timing claim is made for this integration.

The package build grew from 1,334,506 to 1,335,646 bytes, leaving 2,354 bytes below the Wasm ceiling. The build script, native profiles and budgets are unchanged. The artifact check passed. With a fixed clock the base and candidate Wasm modules produced identical diagnostics, surface chunks, foliage, organ, structure and field buffers for all eleven shipped presets. The comparison log SHA-256 is `5fb5d8c75e6202af8a9d4ffd4f577d71604751f09648ff1b700277c5f9b12d4f`.

## Checks

Both guards passed. The focused suites passed 27 core, 8 catalogue identity, 5 material detail, 2 parameter reference, 8 FFI, 19 renderer and 12 materials cases. They include fruit streaming, exfoliation rollback, active and dormant shader validation and exact WGSL-to-HLSL regeneration. The two ignored renderer helpers dump shader sources and run the external Tint release check. The [earlier local gate](../multi-age-bark-exfoliation/RESULT.md#round-1-checks-17-dec-2026) found seven GPU failures on its base. This integration leaves those thresholds alone.

The distribution suite built all 33 cases in Node 26.13.1. It also passed the oversized spruce refusal and recovery, wind, Three.js and field checks.

The first local Node run found one stale count among 669 cases. Studio rendered the two added pigment swatches alongside the fruit colour. European Beech has 22 explicit swatches and three inherited controls. The separate list check names all 25 groups and Laurelin still checks for 25 explicit swatches.

The generated 56,063-byte Unreal include contains the fruit, petal and exfoliation functions. The UE5.9 harness recooked both default materials and the existing identity limb pose asset. Its live Vulkan check passed at 101.47 fps (9.8554 ms GPU, 120 frames) for the standard age-40 Oregon white oak. The rotated sunlight and active exfoliation close-ups were identical PNGs to the approved revision. Two maple frames differed slightly and passed the verifier. I inspected the shots and saw no change to the bark exposure, leaf shapes or colour.

Local comparison files are in `.flow/evidence/multi-age-bark-exfoliation/raw/r4/`. [Queue notes](FRICTION.md) record the wait.
