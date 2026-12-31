# Telperion 0.8.1 preparation, 31 Dec 2026

**Release blocked.** Package checks passed, but the full release check on `88b26cb5e` failed two stages. The refreshed readings still need verification on the corrected head.

## Baseline and scope

[Registry latest](https://registry.npmjs.org/telperion/latest) returned 0.8.0. The [npm provenance](https://registry.npmjs.org/-/npm/v1/attestations/telperion@0.8.0) lists master commit `81c67123f52b2fa3e057e56ddb2956f576f61369`, also the peeled remote tag v0.8.0. The package at the tag declares 0.8.0. This compares registry metadata, without independently verifying signatures.

`git log v0.8.0..b74db938e3c40cac19fb0311cb43290dfaf63b09` and the corresponding file diff show ten merged changes below and 40 Flow record commits. The separate Rust build tooling had only a spec in this range. Master then added [#633](../a-rust-edit-reaches-its-test-sooner-and-uses-less-cpu/RESULT.md) at 2cac38474, integrated locally at 6d14ec6d0. This eleventh change adds an opt-in Cargo quick profile and alias, development docs and records. It changes gate receipt inputs. Verify the full gate and include this tooling result in host QA. It contributes no npm performance claim. The local patch raises npm, both root lock entries, README and the Unreal descriptor together and collects the unreleased notes. Exports, dependency ranges and the public C header are unchanged. No consumer migration identified from the diff.

## Coverage before the tooling merge

Earlier results below belong to their own revisions. Each needs inclusion in the host's independent Opus 5.6 assessment of the final candidate. The [host log](../../specs/open/telperion-1-0.md) at b74db938e records final Opus passes for all ten changes. It supersedes interim results below, including the #615 timing range.

| Change | Surface, compatibility and risk | Earlier evidence and check to carry forward |
|---|---|---|
| [#623](../growing-the-creek-spruces-takes-less-time/RESULT.md) | Shared growth code in Wasm and native. Four native pairs on one host, 153 independent trees. No browser timing claim. | Opus passed e94e4a314. Final growth bytes matched twice against baseline. Check growth tests and drawing gate. |
| [#615](../../specs/shorter-colliders-where-two-boughs-pass-close-by.md) | C and Unreal cut bodies. Same API. Capsule overlap remains at the plugin radius floor and for intersecting wood. Seven oak pieces changed coverage by over 1%. | [437 cuts and coverage](../shorter-colliders-where-two-boughs-pass-close-by/RESULT.md). Opus passed 9d6f9aebc, Tests 52894343831, 775 drawing tests at 760/1020 CPU seconds. Corrected oak range 1.55–2.36 ms. Check core and FFI cuts explicitly. Drawing tests exclude FFI. Earlier gate overran its budget. |
| [#631](../a-thick-twig-ends-as-wide-as-drawn/RESULT.md) | Shared cut geometry. High cuts cost more. Earlier saved stubs simulated in memory only. Nine shifted-seed misses remain a follow-up. | Opus passed b00d208ae for named cases, Tests 52915454974, 775 drawing tests at 757/1020 CPU seconds. Check width, repeat cut, uncut and compatibility tests. Historical costs and two uncut digests give limited coverage. |
| [#619](../../specs/the-readme-shows-the-release.md) | npm README, docs, Use page and packaging CI. Consumers can copy stale examples or see mismatched pictures. | [Packed examples and viewport checks](../the-readme-examples-fit-the-screen/RESULT.md). Opus passed 09ee68944, Tests 52874513549. Phone panning and Unreal still need verification. Redraw, inspect, run packed examples, distribution and release-page checks. |
| [#627](../../specs/library-portraits-keep-the-tree-s-seasonal-colour-and.md) | Studio portrait raster only. Risk of losing seasonal colour or fine wood at small sizes. | Opus passed 0d074bd31. Check portrait tests and prior desktop and phone proof. |
| [#628](../a-landscape-timeout-reports-growth-progress/RESULT.md) | Landscape test timeout diagnostics only. Stalled reads must preserve the original failure. | Opus passed 4350c8d04 on six fixtures. Check Node fixtures. No live speed claim. |
| [#629](../automatic-site-deployments-cannot-roll-back-a-green-master/RESULT.md) | Deployment workflow and docs. Stale successful runs can race. Site and relay still deploy automatically. | Opus passed 2c1bbb08f. Check offline deployment cases and workflow validation. Prior deployment 52899463603 verified by host. |
| [#632](../../specs/species-qa-sheets-show-single-measurements-without.md) | Internal species measurement labels. Risk of misstating bounds. | Opus passed c6f3571a9 after correction. Check Python reference and tree sheet tests. |
| [#630](../the-drawing-tests-grow-each-bare-birch-once/RESULT.md) | Drawing tests only. Reused test setup must preserve coverage. | Opus passed 1750470e9. Repeat all drawing partitions in the release check. |
| [#620](../astra-builds-and-opus-judges-telperion-releases/RESULT.md) | Internal approval and staffing instructions. A green master push can publish and deploy. | Opus passed 5cd31b699 after the consent correction. Markdown only. Check approval boundaries against current workflows before any merge. |

## Local package proof

On 31 Dec 2026, the package and site Wasm builds passed with an isolated target and CPUs 0–5, 8 and 9. Starting from 7b54dfef5, the working tree included the timing correction and regenerated gallery committed as d3a0e395f. The later tooling merge changes no package entry or Wasm profile.

- With 7,319 MiB free and no competing compute job, `npm run readme:draw` regenerated all four images byte for byte. Only the manifest version changed. The native captures used the RTX 3080. The browser harness ran headless.
- Inspected local Markdown previews with checkout images in the session browser at 1280×900 and 390×844 in light and dark, plus 375×812 dark. Maple, flowers, cones and forest read clearly. Studio’s crown fits. Embedded controls are small on phones, with the steps and Studio link in readable text below. This checks a local stylesheet, not the hosted page.
- `npm pack --json` produced telperion@0.8.1, 79 entries, 1,078,549 bytes packed and 2,698,303 unpacked. The packed manifest exposes eight paths with both three peers at >=0.187.0 <0.189.0. `node scripts/release-page.mjs` printed the 0.8.1 install line, opening and changelog link.
- `npm run test:dist` passed both TypeScript modes, plugin version, 33 Node cases, motion, field and Wasm equivalence. `npm run test:readme` drew oak, forest and cut from a local tarball. npm warned about esbuild’s postinstall policy. No policy was changed.
- Rechecked npm latest 0.8.0 and the same remote tag when master advanced. No package build speed claim follows from #633.

## Full release check on 88b26cb5eba114b205adb751a21aa2ddec63551d

On 31 Dec 2026 the first attempt stopped with exit 143. The complete run of `npm run release:check` in a transient user service took about 124 minutes on CPUs 0–5, 8 and 9 and exited 1. The original checkout retains both logs, the exit status, comparison and refresh manifest under ignored `raw/`.

| Stage | Result | Minutes |
|---|---|---:|
| Drawing gate, full | All 775 tests passed across 14 parts. Processor budget failed at 1,040.941 of 1,020 seconds. | 9.3 |
| Newest three.js | Passed | 6.3 |
| Bare winter tree | Passed | 0.6 |
| WebGL | Passed all 70 cases | 52.2 |
| WebGPU | Passed all 70 cases | 50.2 |
| Sky bake | Passed | 0.5 |
| Tint | Passed | 1.0 |
| Studio starts | All 20 engine stamps were stale | 0.6 |
| Explorer pictures | Passed, 59 pictures and no tree changes | 2.8 |

The service was frozen from 11:33:28 to 11:33:36 UTC during drawing. Elapsed times include the pause. No test timed out. The same 775 tests in the same partitions used 757.271 processor seconds on #631 QA head `b00d208ae`. Parts 5, 2 and 1 accounted for 181.853 seconds of the increase. That earlier checkout predates #630's test edits.

The service omitted the shell's shader cache size setting. This selected the gate's dedicated shader directory, created at service start, instead of the driver's existing cache. The first interrupted run used 118 and 59 processor seconds for parts 1 and 2, compared with 138 and 96 on restart. These observations do not isolate a cause. The full run reused no drawing receipts.

## Refresh and notes correction

Following [the engine refresh procedure](../../../docs/tree-maker.md#when-the-engine-changes), the host authorized an isolated refresh on `88b26cb5e`. The 11 shipped `.tree.json` files were copied byte for byte to `_starts/*.family.json` under a fresh species directory. Eight corresponding shared copies differed and nine extra shared families were excluded. The nine real presets supplied the other starts.

With `TELPERION_SPECIES` pointing there and `TELPERION_TUNE` pointing to an isolated copy of that checkout's CI binary, `bash scripts/tree-maker.sh --learn --ship "$prep/output"` learned and shipped 20 starts in about eight minutes. The run used eight threads and the normal shader environment. No shared library files changed.

The output matched the 32 expected paths. The 11 trees and visually inspected gallery matched byte for byte. Each reading matched its shipped bytes after replacing only the single engine ID `31309a6fe00f3f33` with `0af09853b1225723`. The 20 copied files matched the refresh manifest's SHA-256 values. No measured values changed.

The [twig study](../../specs/a-thick-twig-ends-as-wide-as-drawn.md) reports worst normalized errors. The width test takes the maximum across radius, direction and position, so these results cannot establish a signed 10% loss of width. The release notes now describe the observed thinning without that estimate.

## Pending on the corrected head

Recheck the two shipped-reading tests and live Studio maker path. Reconfirm the baseline and full delta. During preparation npm latest remained 0.8.0 and the local tag still resolved to `81c67123f`. The changes from `2cac38474` to local `origin/master` at `b974bc3af` were confined to Flow records.

1. On a quiet card run `npm run release:check` once. Its drawn stage runs `python3 scripts/gate.py --full`. Record all nine outcomes including newest three.js, winter, WebGL, WebGPU, sky bake, Tint, shipped starts and explorer pictures. Report any asset drift. Keep all budgets unchanged.
2. Host records exact-head GitHub Tests, any uncovered checks above and independent Opus 5.6 QA for the full delta. Reassess on baseline or head changes. Release approval remains open. The host must check merge, publication and site and relay deployment consent separately.
