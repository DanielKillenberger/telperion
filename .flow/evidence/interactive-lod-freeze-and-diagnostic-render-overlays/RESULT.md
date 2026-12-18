# Interactive LOD inspection

The [headless sheet](inspection.jpg) shows the same three streamed Oregon white oaks in Off and LodTier across the first row and FoliageLevel and WindActivity below. The camera sees a Hero (left), Far (centre) and Mid (right). The left crown changes from green leaf elements to cyan on the Mid and magenta clusters on the Far. Blue at the base of each tree shows little displacement. Yellow to red marks increasing movement toward 0.51 m. The first 0.13 m scale saturated most of the crown and was widened.

## Reproduce

Set TELPERION_INSPECT_DIR to an existing absolute directory and run `cargo test --profile ci -p telperion-render --test inspect -- --nocapture --test-threads=1` inside the heavy queue. The output directory enables 1280 × 800 instead of the smaller regression viewport. Each test needs a hardware WebGPU adapter. The test saves four PNGs and compares the restored frame against the default frame in memory before compression.

With seed 77 at age 18 and wind strength 0.7 the forest reported 8,094 foliage instances, 258,924 triangles, one Hero, one Mid, one Far. Turning away while frozen preserved those counts and changed the image. Releasing the freeze culled all three trees. The fixture requests and accepts a streaming promotion while frozen. In Studio's renderer the test moves ten times farther away, checks both curve demand and the whole leaf level histogram, then releases the camera and checks both change. Both tests passed, including exact RGBA round trips to Off.

The snapshot fixes the input pose and viewport. Growth, streaming arrivals, wind, lights and live projection continue. A freeze before the first draw takes its snapshot on that draw. The diagnostic shaders compile on first use. Off with live selection uses the original pipelines, without a diagnostic varying or per-level inspection writes.

## Checks

The CPU classification test and Naga validation passed, as did both pre-gate guards, the Wasm renderer build, TypeScript and 36 Rust stage adapter tests.

The Piniburger review of 613a64506 called out flower rendering, pair transitions, readiness and status handling. The next review returned SHIP on afa80fef0. The promoted Yoshino flower regression passed. Two different petal materials give different normal pixels and identical tier pixels, with the freeze applied on either side of promotion. The creek uses a separate reflected camera and resident geometry. Its reflections retain their material shading so that only main-pass geometry carries the main view's selection colors.

## Live checks

MergeFoundry's browser could not obtain a hardware adapter on either page. The full Chromium channel also skipped the Studio harness once, and its screenshots could omit the canvas. Playwright’s bundled Chromium headless shell captured the trees and controls together. The Studio harness passed with RENDER_HEADLESS=1 and CHROMIUM_EXECUTABLE pointing to that shell. All 11 presets, age changes, Whole, Bare and Leaf, two timing sessions, two 601-frame orbits and the no-GPU message were checked. Both orbits had a wall p95 of 16.7 ms. No optional soak.

An additional headless WebGPU run opened Scene → Lighting and Landscape at density 64, pressed L, selected all three modes and Off in turn, released via the button and selected LOD tier at both phone sizes. The 1280 × 900, 390 × 844 and 375 × 812 stills show readable controls and legends. Both pages had zero console or page errors and no failed requests apart from canceled loads. In the moving valley the HUD held at 16 Hero, 1 Mid, 6 Far and 41 culled. When the camera flew beyond the frozen frustum, the view was mostly terrain, as expected. Once released the counts followed the tour again.

The default 256-tree harness initially measured 12.3 s to first tree and 116.8 ms growth p95 during concurrent GPU testing, above the 5 s and 55 ms limits. It did see 10 uploads while moving, 9 visible Heroes, 33.3 ms moving p95, a paused tour and no console or page errors.

Repeating the unchanged npm run test:landscape under the shared GPU capture lock passed. First tree appeared at 2.97 s. The runner observed all 10,120 annual steps, 256 mature trees, growth p95 of 50 ms, 41 uploads while growing and nine more while moving. Moving p95 was 33.3 ms. The camera stopped, nine more uploads completed, and Hero count rose by six. The two creek views 1.5 s apart show the same banks and trees with small detail and lighting changes. No page or console errors. Both the earlier timing failure and this pass describe this machine under concurrent testing.

G1 was exercised on both pages. For G2 the three-tree test uses add_tree_streaming and the promoted flower check covers both promotion orders. Changing inspection switches cached render programs and does not rebuild resident geometry. Existing slot promotion and eviction uploads remain incremental. For G3 the same screen-space policy receives the selection pose, with no change to transition distances or arrival blends. The moving and stopped views above test that path.

## Off comparison

An independent git archive of 0d0467fb3 with a separate Cargo target ran the same three-tree fixture with the new setter calls omitted. Its 1280 × 800 Off PNG and the inspection fixture's Off PNG both hash to SHA-256 04c42c620d38f9f1a870c829bc8338e1ff78fb9a607d212fcd4da44dbe035f96. This checks exact image identity for this scene. It does not measure a literal zero CPU cost. The renderer records a camera snapshot for freeze even during live selection.

## Workspace gate

On afa80fef0, both generation and compile-size guards passed. The full gate used telperion-heavy 8 --threads 4 and scripts/gate.py --full --base 0d0467fb36f9fbea8c887b261e85c9076ae4937c. All 670 Vitest cases in 60 files, TypeScript, 181 no-default-feature tests and package ceilings passed. dist/telperion.wasm measured 1,334,506 B (+0 B) against 1,338,000 B. The separate packages/render/telperion-render.wasm was 3,794,613 B at this point.

The Rust phase took 1,062 s of its 1,560 s allowance. It passed 1,328 cases with 58 skips. The gate returned failure for rust-render due to seven assertions already recorded in [the baseline](../trunk-contact-bands-and-collar-polish/RESULT.md#local-gate) and [prior junction work](../seamless-branch-junction-fillets/RESULT.md). No new failures. The coordinator authorized documenting the existing failures and opening a draft. No thresholds, tests or budgets were relaxed. The interrupted initial gate was superseded by the completed run.

| Local GPU assertion | Observed |
|---|---|
| Grazing bark | Oak mean 2.96522, p95 12.75 |
| Fallen log | 0 left, 350 right |
| Close foliage | 62,438 placements |
| Mid draw budget | 15 vs 14 |
| Lower lobe | 0.82 |
| Oak prefix | 0.06326 / 0.04412 |
| Thinning | 0.0511 vs 0.0395 |

## Integration

While the gate ran, #280 landed on master. The feature branch integrated f6c7290aa and resolved conflicts in the forest's batched pipelines. Off keeps the lazy shedding finish. The material affects fragment shading only, so in diagnostic modes shedding trees use the same tier, level and motion colors. Piniburger reviewed this integration and returned SHIP. The subsequent test-only change adds both peeling variants to Naga validation.

After the sync the shader suite validated both additional inspection variants. The new streamed exfoliation and single-tree assertions passed along with the original inspection cases, flower regression, both guards, renderer build, package build, TypeScript and artifact checks. dist/telperion.wasm is now 1,335,646 B (+0 B against [the updated base](../bark-exfoliation-fruit-integration/RESULT.md), 2,354 B below the ceiling). The full 1,140 B difference from the earlier build came from #280. packages/render/telperion-render.wasm is now 3,858,526 B. The coordinator requested no repeat of the full gate for the existing failures. These focused checks cover the integration.

A final full-size capture on b8b076e62 reproduced all four PNGs byte for byte, including the 0d0467fb3 Off hash. Both inspection tests passed with 8,094 forest foliage instances and 258,924 triangles again.

On the synchronized code, the Studio harness again passed all 11 presets, views, timing and orbit sessions. The controls passed again at all three sizes on both pages with no reported errors. This time the 64-tree tour held 11 Hero, 0 Mid, 4 Far and 49 culled until release. In the 256-tree tour following Studio, nine uploads occurred while moving, p95 was 16.8 ms, and six arrived after stopping. The creek stayed framed while detail arrived. No console or page errors. This run missed the two startup limits again (first tree 7.58 s, growth p95 83.4 ms).

A separate launch of the unchanged 256-tree harness on b8b076e62 passed. It measured first tree at 2.57 s, growth p95 at 33.4 ms and moving p95 at 16.8 ms. Growth applied 10,120 steps and uploaded 36 Heroes. There were 10 moving uploads and 11 post-stop uploads. The same creek and banks remained in view 1.5 s after stopping, with additional detail in the foreground. All 256 trees matured, and there were no page or console errors. Startup timing varies substantially between launches on this shared host.

## Studio export CI follow-up

On 9afba2a89, `npm run studio:export:verify` reproduced the 60 s wait for the enabled export button. Chromium had no WebGPU adapter. The production worker smoke check completed, then the development UI mounted the mock Stage. The inspection effect threw `TypeError: target.current?.setLodFrozen is not a function`. The mock also lacked `setDiagnosticMode`. Commit 759225877 exposes startup exceptions before waiting for controls and reproduced this error directly.

Adding both missing methods to the mock restored the desktop and phone checks on the same no-adapter path. The unmodified production worker returned a 276,740 B GLB. All 15 browser GLBs passed validation with zero errors and warnings, including the Three.js import and joint motion checks. The desktop download passed, as did the export dialog and collider controls on both viewports. `npx vitest run apps/studio packages/render/rust-stage.test.ts` passed 303 tests across 18 files. No production code, timeouts or existing assertions changed.
