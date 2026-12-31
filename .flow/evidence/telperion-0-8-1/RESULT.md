# Telperion 0.8.1 preparation, 31 Dec 2026

**Local draft only.** No candidate build, tests, QA verdict or release action in phase one. Daniel reserved the machine for a benchmark.

## Baseline and scope

[Registry latest](https://registry.npmjs.org/telperion/latest) returned 0.8.0. The [npm provenance](https://registry.npmjs.org/-/npm/v1/attestations/telperion@0.8.0) lists master commit `81c67123f52b2fa3e057e56ddb2956f576f61369`, also the peeled remote tag v0.8.0. The package at the tag declares 0.8.0. This compares registry metadata, without independently verifying signatures.

`git log v0.8.0..b74db938e3c40cac19fb0311cb43290dfaf63b09` and the corresponding file diff show ten merged changes below and 40 Flow record commits. The separate Rust build tooling has only a spec in this range. It contributes no npm performance claim. The local patch raises npm, both root lock entries, README and the Unreal descriptor together and collects the unreleased notes. Exports, dependency ranges and the public C header are unchanged. No consumer migration identified from the diff.

## Coverage of the ten changes

Earlier results below belong to their own revisions. Each needs inclusion in the host's independent Opus 5.6 assessment of the final candidate. “Unconfirmed” means no final pass was found in the cited records.

| Change | Surface, compatibility and risk | Earlier evidence and check to carry forward |
|---|---|---|
| [#623](../growing-the-creek-spruces-takes-less-time/RESULT.md) | Shared growth code in Wasm and native. Four native pairs on one host, 153 independent trees. No browser timing claim. | Opus passed d45dad3fa. Final growth bytes matched twice against baseline. Check growth tests and drawing gate. |
| [#615](../../specs/shorter-colliders-where-two-boughs-pass-close-by.md) | C and Unreal cut bodies. Same API. Capsule overlap remains at the plugin radius floor and for intersecting wood. Seven oak pieces changed coverage by over 1%. | [437 cuts and coverage](../shorter-colliders-where-two-boughs-pass-close-by/RESULT.md). Opus unconfirmed. Check core and FFI cuts explicitly. Drawing tests exclude FFI. Earlier gate overran its budget. |
| [#631](../a-thick-twig-ends-as-wide-as-drawn/RESULT.md) | Shared cut geometry. High cuts cost more. Earlier saved stubs simulated in memory only. Nine shifted-seed misses remain a follow-up. | Opus passed fb1529b08 for named cases. Check width, repeat cut, uncut and compatibility tests. Historical costs and two uncut digests give limited coverage. |
| [#619](../../specs/the-readme-shows-the-release.md) | npm README, docs, Use page and packaging CI. Consumers can copy stale examples or see mismatched pictures. | [Packed examples and viewport checks](../the-readme-examples-fit-the-screen/RESULT.md). Opus recheck unconfirmed. Redraw, inspect, run packed examples, distribution and release-page checks. |
| [#627](../../specs/library-portraits-keep-the-tree-s-seasonal-colour-and.md) | Studio portrait raster only. Risk of losing seasonal colour or fine wood at small sizes. | Opus passed de8eb4d5e. Check portrait tests and prior desktop and phone proof. |
| [#628](../a-landscape-timeout-reports-growth-progress/RESULT.md) | Landscape test timeout diagnostics only. Stalled reads must preserve the original failure. | Opus passed 275933d8b on six fixtures. Check Node fixtures. No live speed claim. |
| [#629](../automatic-site-deployments-cannot-roll-back-a-green-master/RESULT.md) | Deployment workflow and docs. Stale successful runs can race. Site and relay still deploy automatically. | Opus passed 1b0e78ec8. Check offline deployment cases and workflow validation. No deployment rehearsal. |
| [#632](../../specs/species-qa-sheets-show-single-measurements-without.md) | Internal species measurement labels. Risk of misstating bounds. | Opus passed b82fafc93 after correction. Check Python reference and tree sheet tests. |
| [#630](../the-drawing-tests-grow-each-bare-birch-once/RESULT.md) | Drawing tests only. Reused test setup must preserve coverage. | Opus passed 8be4ca2e0. Repeat all drawing partitions in the release check. |
| [#620](../astra-builds-and-opus-judges-telperion-releases/RESULT.md) | Internal approval and staffing instructions. A green master push can publish and deploy. | Earlier Opus block on consent order, final pass unconfirmed. Check approval boundaries against current workflows before any merge. |

## Pending proof on assigned resources

1. Follow [README refresh](../../../docs/prerelease.md#refresh-the-readme-before-a-release). The gallery still records 0.8.0. Build current Wasm and run `npm run readme:draw` with WebGPU. Inspect pictures and light and dark layouts at desktop and phone widths. Escalate stale assets or failures to the host. Commit generated files together before checking a clean head.
2. Recheck latest, tag, master delta and final SHA. With isolated targets and at most eight threads, run one heavy job at a time. Build the package, inspect `npm pack --json` and packed metadata, run `npm run test:dist`, `npm run test:readme` and `node scripts/release-page.mjs`. Confirm version, files, exports, counts and working consumer examples.
3. On a quiet card run `npm run release:check` once. Its drawn stage runs `python3 scripts/gate.py --full`. Record all nine outcomes including newest three.js, winter, WebGL, WebGPU, sky bake, Tint, shipped starts and explorer pictures. Report any asset drift. Keep all budgets unchanged.
4. Host records exact-head GitHub Tests, any uncovered checks above and independent Opus 5.6 QA for the full delta. Reassess on baseline or head changes. Release approval remains open. The host must check merge, publication and site and relay deployment consent separately.
