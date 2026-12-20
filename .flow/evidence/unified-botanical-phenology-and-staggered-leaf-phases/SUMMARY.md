# Seasonal leaf and bloom proof

On 20 Dec 2026 Main Codex gpt-6.3-astra high implemented the owner-approved clock. Whole ages use displayPhase plus seasonAdvance. Fractional age adds elapsed time from that point. The default summer is 0.5. Yoshino cherry uses 0.26, after flowering starts at 0.23 and budburst at 0.235. The grow-in animation keeps its dedicated smooth shoot unfolding. The host retained the shipped burgundy Japanese maple. Its shaded leaves remain burgundy while oak and cherry show green interiors beneath exposed gold and red foliage.

The winter regression counted 25,184 flower instances on the base and zero after the fix. The carried oak test compares every surviving packed transform against the summer cohort at three autumn phases. The RTX transmission test checks WGSL senescence against Rust and compares curl displacement and slopes on 120 and 5 mm blades. The generated UE HLSL uses the same shader source. Both narrow guards, forest material offsets, streaming replacement and the FFI flower element check passed.

## Native stills

The host requested PNG delivery in `/home/daniel/Videos/telperion-launch-story/phenology_proof/`. All stills inspected. Reproduce with the native headless example on RTX 3080, seed 42, default ages, 900×900, no figure. Use a partial family JSON setting bloom.seasonAdvance. Cherry uses fill 2.4, targetHeight 0.7, advance 0, 0.24 and 0.46 for bloom, summer and autumn. Maple and oak use 0.85, 0, 0.215, 0.26 and 0.5. Spruce uses 0.5.

| Species | Spring | Summer | Mid autumn | Late autumn | Winter |
|---|---:|---:|---:|---:|---:|
| Japanese maple | 19,425 | 20,064 | 20,064 | 19,303 | 0 |
| Oregon white oak | 25,307 | 26,096 | 26,096 | 22,439 | 0 |
| Norway spruce | | | | | 61,819 |

Cherry has 2,525 small spring blades among 24,736 flower instances, then 15,958 leaves and zero flowers in summer and autumn. The first spring attempt had too few blossoms because the large blades reduced axillary sites. Combining terminal clusters with axillary buds restored the pink canopy. The final spring macro shows sparse emerging leaves and no spike clusters.

Native 120-sample default cherry median total dropped from 10.416 to 2.999 ms. Leaf storage stays at three words plus existing sky data. The shared forest material grows from 432 to 448 bytes. The seasonal shader adds no pass. Actual default cherry draw count changed from 24 to 28 with the more detailed blade's two additional geometry levels. No template branch or extra per-leaf attribute was added.

## Friction

The session browser had no adapter, so the hardware browser runner used headless Vulkan. Local setup only. The shader review caught a stale caster row stride and a duplicate binding. Run forest_surface_rows_match_all_shader_layouts together with compile_size for future shared uniform changes. This is a verification recommendation.
