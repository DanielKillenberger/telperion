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

## Seasonal plates

![Spring, summer and autumn Yoshino cherry. Winter Norway spruce at right.](cherry-spruce.jpg)

![Japanese maple above Oregon white oak. Spring, summer, mid autumn, partial shed and winter.](maple-oak.jpg)

The matched summer and autumn cherry macros each used 14 calls, 15,958 leaves, 1,668,885 triangles and 345,928 wood caster triangles. The default view comparison above includes the change in blade geometry. Scale is proportional up to 120 mm. The host kept the previous curl for longer blades so narrow palm leaflets retain their original profile. The GPU test covers 5, 120 and 620 mm.

## Verification on 20 Dec 2026

The signed phase in a compiled Studio one-shot packet matched the same worker's retained step within 0.000001 on cherry at bloom (−0.79948), summer oak and spruce (0), and autumn oak (0.425). Full-presence fruit tests now set the terminal share explicitly. A partly evergreen test retained green blades across midwinter. The reduced-detail regression inferred 3,358 source leaves for a winter tree with 1,804 before the fix. Afterwards it matched within one leaf and retained blade size stayed within 1% across completion of budburst.

The MergeFoundry browser returned no hardware adapter. The hardware Vulkan browser runner passed test:render on 11 presets, parameter changes, views, two timing sessions and two orbits. With the local gifts endpoint returning an empty list and a private browser shader cache, test:landscape passed live streaming. The first sapling arrived at 3.827 s, 256 trees grew over 10,120 steps, growth p95 was 50 ms and active motion uploads numbered 11. A 256-tree bench:landscape fly-through measured 55.5 effective fps, 927.1 MB peak VRAM and zero errors. No 1,024-tree capture.

UE 5.9 rebuilt and recooked the materials in isolated staging. The 120-frame Vulkan oak check measured 165.2 fps. The maple close-up remains below the luma floor on both revisions. All shots inspected. No dedicated security review was requested for this generator and shader change.

## Open checks

Independent builds used separate targets. The first full run took 1,698 s against 1,560 s with a full inherited driver cache. It found two stale Rust expectations, two geometry-only tests in the no-geometry build, a fruit presence assumption and the five renderer checks below. The latter also fail on the unmodified base. The host directed that they remain open with their thresholds unchanged. The spec stays open for the draft.

| Check | Base 153fd48ae | Branch 87940b569 | Limit |
|---|---:|---:|---:|
| Bare oak bark p95 | 13 | 13 | ≤12 |
| Lower lobe brightness ratio | 0.82 | 0.82 | <0.80 |
| White petal, backlit RGB | 201,204,191 | 204,207,194 | spread ≤6% |
| Oak quarter-prefix coverage ratio | 1.321 | 1.320 | ≤1.30 |
| Thinned and fine coverage | 0.0513 / 0.0390 | 0.0513 / 0.0389 | difference ≤20% |
| UE maple median daylight luma | 0.203 | 0.202 | ≥0.22 |

## Friction follow-up

The first run inherited a full 4 GiB shader cache. Removing the size override for this process restored the gate's private cache. The empty local gifts response removed a 404 from the standalone landscape run. Consider serving an empty response in isolated browser tests. No production request handling was changed.

## Final check at 87940b569

Both guards passed. The initial full gate ran 1,479 tests with 1,472 passing. After fixes, the gate first reran the failures and new tests. Five core tests passed and the five renderer checks above still failed, so the remaining Rust suites did not rerun. The summary lists all four ungated Rust suites as failed because it grants no receipts after that short circuit. The core without geometry passed 198 tests with 4 ignored. All 767 Node tests passed in 70 files, as did TypeScript. The package ceilings passed with Wasm at 1,337,240 of 1,338,000 bytes and Three.js at 15,973 of 16,000 bytes. Per-PR size growth is checked in hosted CI.

Google gemini-4-neon returned SHIP in round 3 after the Studio, growth validation, UE sentinel, organ isolation, long-blade and mixed-cohort fixes. No findings were declined. The final evidence-only commit requires no additional code review.

## Hosted catalogue check

The first hosted core 4/4 job exposed a stale refusal digest. The local gate's failure-only rerun had stopped before reaching this suite. Running the same 3,560 probes with and without the R1 parser check reproduced both digests. All 189 changed responses involved an invalid bloom row and remained refusals. The wire rejected 151 single-field probes earlier and 38 two-field probes reflected validation order. All non-bloom responses stayed identical. The strict digest now captures this approved parser behaviour. All eight catalogue identity tests passed locally. This correction changes only a test fixture and evidence.
