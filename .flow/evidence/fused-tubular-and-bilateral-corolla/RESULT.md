# Fused and bilateral corollas

Integrated baseline `f6c7290aa` includes #275, #276, #277 and #280. Main Codex gpt-6.3-astra built the feature on the host's instructions. The three new parameters use wires 424–426 on this base. Older Studio library records fill missing values with zero. No renderer, shader, FFI, UE or budget file changed.

## Checks

The integrated run passed 45 bloom tests, including a new case checking a closed fruit skin through four fusion shares, and all 669 Node tests. The 257-step tip walk includes both endpoints. A second sweep checked opposite directed edge uses and consistent inward wall faces at five positive fusion shares, six symmetry settings and seven petal counts, with notches and stamens. That includes filament emergence and near-integer regression cases. The eight catalogue identity checks pass after recording the additional fields in the preset, walk, override and refusal text. Both generated references, all ten catalogue unit checks, the wire sweep, generation-limit guard and shader size guard passed.

Wasm measured 1,335,646 bytes on f6c7290aa. The earlier corolla build on 19192a79b exceeded the ceiling at 1,346,011 bytes. Setting only the package build’s Cargo release optimisation to level 2, with the leaf binding still at s, produced 1,300,238 bytes in a 26.02 s build after the margin correction. The ceiling stays 1,338,000. Native profiles are unchanged. [Wasm check](wasm.mjs) takes an esbuild Node bundle of the revision's browser/core.ts and the revision's release Wasm. It hashes surface, foliage, organ and structure output arrays at seed 42. All twelve SHA-256 lines matched between raw/bark/wasm.txt and raw/candidate/wasm.txt. The active Yoshino organ changed. The presets themselves gained three zero-valued metadata fields.

## Capture protocol

[Native probe](proof.rs) runs as a temporary telperion-render example under the ci profile, compiled with `cargo rustc -- --cfg corolla` for the candidate and without the flag on the baseline. Arguments are output directory, mode (capture, digest, time) and optional scene names. The captures use flower parameter studies on a flowering Yoshino host, with a single floret per stalk for inspection. Each camera looks at an exterior floret chosen by position and direction. These are flower morphology studies and do not add species presets. Forest uses add_tree_streaming and supplies requested Hero meshes. The native mesh digest covers chunk positions, indices, normals, coordinates, sky visibility, leaf and flower element data, placement reference, packed instances and sky visibility.

## Full local gate

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` ran at b6a283523 before the receptacle adjustment and failed only in rust-render. Nextest ran 1,315 tests in 409 s with 1,308 passes and seven failures, plus 57 skips. The package, 181 no-geometry tests, 667 Node tests and typecheck passed. All seven failures reproduced with the same values in an isolated archive of `03cec2999` on the RTX 3080 under the GPU lock (raw/gate.log, raw/base-final.log).

| Check | Both runs |
| --- | --- |
| Grazing bark | Oak 2.96522 mean, 12.75 p95 |
| Fallen log | 0 left, 350 right |
| Close foliage sizing | 62,438 requested |
| Batched Forest | 15 draws |
| Lower lobe | 0.82 retained |
| Prefix coverage | 1.434 ratio |
| Thinning coverage | 0.0512 against 0.0395 |

The host scope excludes renderer changes. No thresholds or workloads changed.

## Inspection and refinement

The first Rosemary and trumpet front views exposed background through the base, and the free lobes pinched where they met the wall. The revised element closes the common base with a shallow receptacle and carries each sector's breadth into its blade. The filament opens progressively outside the wall. The revised fixture uses a shallow petal notch and a narrower blade to round the lips. Raw first-pass images are under raw/wip/images. All 28 bloom tests and both generation checks passed again, including opposite directed uses for every edge on the basal ring.

The second Rosemary pair showed the filaments in profile but they read as a single horizontal bar from the front. Exposed filament ends now lean toward the upper lip through bilateral symmetry, leaving the enclosed portion unchanged. The second revision passed 28 bloom tests and the generation guard. Capture and timing results follow separately.

## Review and endpoint checks

All three Piniburger reviewers returned NEEDS_WORK on 57ec52ae5. The same correctness reviewer checked the full revised diff and returned SHIP on 5200688d2. Both new tests failed on the previous geometry. At four petals and 0.85 fusion, one fan faced away from the blade. At fusion 1e-9, float packing collapsed the translated arc. At that revision each half blade retracted onto one rim edge. The arc replaces the overlapping connector, and a packed face needs nonzero area. The emerging filament needs four float spacings of exposed length. The 30 bloom tests now pass, including tests of vanishing area, normal agreement and filament emergence. All eight catalogue checks, the reference, the generation and shader guards and the twelve Wasm digests passed again.

## Independent visual veto and correction

The host vetoed dfe263116 after inspecting the trumpet folds, dorsal crossings and angular rim. At 6b190312f the isolated corolla tests gave `test result: FAILED. 8 passed; 2 failed; 0 ignored; 0 measured; 682 filtered out; finished in 0.02s`. Redbud petals 2 and 3 intersected at zero fusion. The trumpet joint had a face dot product of 0.635 at 0.74 fusion. The prior full rim used 20 edges.

The new five-petal rim has 80 edges. Eight curved rows per lip inherit the profile tangent at the weld and turn progressively toward each opening angle. The wall profile rounds each sector and scales that rounding with fractional birth. Opposite dorsal margins roll apart in depth. A shallow raised eye covers the pedicel seat. The free blade supplies the first landmarks as either parameter leaves zero.

The two failures turned green in raw/qa1.log. Additional checks compare the old landmarks with the first active step, check neighbouring faces across every trumpet blade and measure whole-lobe area near closure. On 939e0f322 the bloom suite reported `test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 648 filtered out; finished in 0.53s`. Both guards, the wire walk, ten catalogue tests, eight identity checks and both generated references passed in raw/qa2.log. Piniburger returned SHIP on the fourth round for this correction and the #280 integration. The code review is separate from independent visual QA.

The next profile showed a lower petal folding back on itself. The earlier intersection test compared different petals and the direction test only examined the trumpet. Extending that test reproduced the redbud fold on edge (69, 87) in raw/edge-red.log. Shrinking angular width by row number pulled shorter margins across the centre. Taper now follows distance travelled, keeps angular separation at the margins and fades quadratically near full fusion. The redbud and rosemary tests use the Yoshino host’s 0.62 widest point and compare adjacent faces and all petal pairs at ten fusion shares. Raw/last-bloom.log reported `test result: ok. 45 passed; 0 failed; 0 ignored; 0 measured; 648 filtered out; finished in 0.94s`. Both guards, catalogue and references passed again in raw/qa3.log.

Piniburger reviewed the distance taper on 07857884e and the Studio test on 485d851ca, returning SHIP for rounds five and six. The 60-row table passed 420 visible rows after integration. The only Node failure expected seven pages where eight were required. The updated exact count and unchanged search checks passed in isolation. Package build and artifact budgets passed in raw/package-final.log, then all 669 tests and 33 distribution cases passed in raw/npm-final.log on Node v26.13.1. Seed 42 took 0.1–3.9 s per tree under shared load.

## Zero-rachis comparison

The original study forced the inflorescence axis to zero. All 90 revised frames for that case remain under `raw/qa3/images`, with a dense contact sheet in `raw/qa3/dense.jpg`. They showed extra, angular shading and displaced margins at high fusion. Both native and Wasm positions at the centre of the lower lip measured 18.19 mm from the axis at 0.99 and 17.82 mm at full fusion. That small difference does not explain the large visible displacement. In the existing renderer, `set_family` sets `stalk.x` to the rachis length. In `foliage.wgsl` the vertex stage identifies an organ by `u.stalk.x > 0.0`. A zero-rachis floret therefore receives the leaf curl displacement even though its fragments receive petal shading. No renderer changes were authorised.

The comparison keeps Yoshino’s own 0.008 m rachis and otherwise uses the same flower parameters, seed and camera selection. This is a limitation for authors choosing a zero rachis. The evidence-only rerender uses the same production code as the sixth review.

## RTX 3080 studies

Each row on the first three sheets uses a single specimen. Seeds 42 and 7 run top to bottom. Columns are front, profile, oblique, crown detail, then the same oblique camera through streamed Forest. All six Forest views promoted exactly one Hero and issued 22 draws. The renderer and shaders are unchanged. The 90 active source PNGs are 1024 × 1024 under `raw/candidate/images`. The [fusion](fusion.jpg) and [symmetry](symmetry.jpg) sheets show 0, 0.05, 0.25, 0.5, 0.75 and 1 at seed 42. Rows are front, oblique, profile and crown. The [dense walk](dense.jpg) shows 0.75, 0.90, 0.95, 0.99 and 1 in the same order of views.

- [Rosemary](rosemary.jpg) shows two raised lavender lobes and three spreading ones. The centre of the lower lip extends furthest. Both filaments separate in front view and rise out of the throat in profile.
- [Jacaranda-like trumpet](trumpet.jpg) shows a long flared tube with unequal lobes and an uninterrupted pale eye.
- [Redbud](redbud.jpg) shows a pink upright banner and short keel-like lower lobe. It approximates the silhouette with five petals. The upright pair has a clean overlapping outline in profile. The upper edges still look pointed when viewed edge-on.

Hero and streamed Forest agree on posture and silhouette in each oblique pair. The sweep samples show shortening free lobes as the tube rises, and progressively raised upper lobes with increasing symmetry. The dense sweep shows a rounded, scalloped mouth with no visible jump from 0.99 to 1. The sharp lower corner and dark triangular patches seen with the zero-rachis fixture are absent. A few straight segments remain visible on the outer edges at macro scale. The 257-step numerical walk and area check cover continuity between samples. These stills do not measure motion.

I inspected all refreshed frames on the sheets plus full-resolution crops of the previous problem areas. The six final study sheets cover 90 active PNGs in raw/qa4. The 24 unchanged dormant images and digest there came from raw/qa3, whose digest mode does not call the study fixture. All 114 are 1024². The host’s independent recheck is pending. The final evidence-only commit changes no production or test code and skips further code review under AGENTS.md.

## Dormant output

No shipped tree geometry changed. The old space_hash example named in the retention guide is absent on this base. The native probe above emitted these hashes instead.

```text
mesh ordinary-42-0.00 017eb43d81be8e88
mesh oregon-white-oak-42-0.00 cdf08205eff104fa
mesh norway-spruce-42-0.00 c9e855a02ab7aef7
mesh scots-pine-42-0.00 97e62c0e38186ce9
mesh japanese-maple-42-0.00 dcefb92cc15bbdfe
mesh european-beech-42-0.00 1a2046475b11095e
mesh silver-birch-42-0.00 c0c8d374aa1e0419
mesh weeping-willow-42-0.00 e5033daeb6497e87
mesh date-palm-42-0.00 9e8ec9c52ee99928
mesh yoshino-cherry-42-0.00 50af6cd9382b2187
mesh telperion-42-0.00 ab27820444ebe873
mesh laurelin-42-0.00 8e762a2155dc5dc9
```

The baseline and revised logs match in full including every draw count. Seed 42 matched all 12 native meshes, 12 Wasm outputs and 24 native PNGs across the Hero and Forest paths. SHA-256 of the twelve newline-terminated native mesh records is `4b51d8aca4c2746effeeb149e8755ca1fbce14e00722e18e96002e520f5c2c0a`. Raw results are in `raw/{bark,candidate}/{digest.log,wasm.txt,images}`.

## Integration with fruit maturation and updated shoots

At the earlier integration on 19192a79b, master owned wires 408–416 and bloom validation ranks 21–25. That version used 417–419 and ranks 26–28. Its placement applies gravity orientation after fruit sag. The shared final assembly preserves the pedicel and fruit detail levels. All 78 PNGs and five inspection sheets were regenerated at 86bd213d9 because the shoot update changed the visible surroundings. Independent inspection subsequently rejected those sheets.

`cargo fmt --all --check`, the two guards, ten catalogue unit tests, the wire sweep, eight identity checks and both reference tests passed. `npm run build`, `node scripts/artifact-budgets.mjs`, `npm test` (669 passes in 60 files), and `npm run test:dist` passed. All 33 distribution cases passed on Node v26.13.1 at seeds 1, 7 and 42. The seed 42 builds took 0.1–1.9 s each. The distribution also handled refusal and recovery, motion, Three.js and field checks. Logs are in raw/merged.log and raw/package.log.

## RTX 3080 dormant timing

**R4 measured above zero.** The host accepted the disclosed deviations on 19192a79b without rerunning ABBA after the geometry revision. The median of the twelve per-preset percentage changes was +0.440% for Hero and +0.176% for Forest. Both exceed the requested 0% maximum. Byte-identical output and workload counts do not establish a timing pass.

Each leg ran the native probe at seed 42, 1024², under `telperion-heavy 8 --threads 2` and the shared GPU lock, in master, candidate, candidate, master order. Initial GPU utilisation was 0%, 3%, 2%, 3%. Each preset contributed three accepted 120-frame vegetation timestamp medians per leg, 288 valid sessions total. The renderer’s contention rule rejected eight sessions, which were repeated and logged in raw/merged-abba.log. Each time below is the median of six accepted session medians. The earlier incomplete run on the old base is excluded.

| Path | Preset | 19192a79b ms | 86bd213d9 ms | Change |
| --- | --- | ---: | ---: | ---: |
| hero | ordinary | 0.978944 | 0.983040 | +0.418% |
| hero | oregon-white-oak | 1.336832 | 1.344000 | +0.536% |
| hero | norway-spruce | 1.168896 | 1.166848 | -0.175% |
| hero | scots-pine | 9.985024 | 9.716736 | -2.687% |
| hero | japanese-maple | 1.665024 | 1.672704 | +0.461% |
| hero | european-beech | 2.442752 | 2.411520 | -1.279% |
| hero | silver-birch | 1.738240 | 1.806336 | +3.918% |
| hero | weeping-willow | 2.180608 | 2.244096 | +2.911% |
| hero | date-palm | 0.652800 | 0.646656 | -0.941% |
| hero | yoshino-cherry | 1.385472 | 1.380864 | -0.333% |
| hero | telperion | 4.298240 | 4.413952 | +2.692% |
| hero | laurelin | 3.558400 | 3.608576 | +1.410% |
| forest | ordinary | 0.948224 | 0.949760 | +0.162% |
| forest | oregon-white-oak | 1.342464 | 1.345024 | +0.191% |
| forest | norway-spruce | 2.390016 | 2.388480 | -0.064% |
| forest | scots-pine | 9.060352 | 8.880640 | -1.983% |
| forest | japanese-maple | 1.561600 | 1.568768 | +0.459% |
| forest | european-beech | 2.508288 | 2.509824 | +0.061% |
| forest | silver-birch | 1.350144 | 1.345024 | -0.379% |
| forest | weeping-willow | 2.064384 | 2.078208 | +0.670% |
| forest | date-palm | 0.658432 | 0.676352 | +2.722% |
| forest | yoshino-cherry | 1.297920 | 1.299968 | +0.158% |
| forest | telperion | 5.499904 | 5.628928 | +2.346% |
| forest | laurelin | 4.271104 | 4.614656 | +8.044% |
