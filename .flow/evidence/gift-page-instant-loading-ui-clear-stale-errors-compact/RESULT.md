# Gift page visual QA · 19 Dec 2026

Inspected each of the 23 final Chromium stills and the three contact sheets. Read left to right, top to bottom.

- [375 × 667](phone-375.jpg) and [390 × 844](phone-390.jpg) show warm-up, ready, retry, grown, minimized, carving, save without planting and unlisted certificate.
- [1280 × 800](desktop-1280.jpg) shows the same sequence except minimize, which is phone-only.

At 375 × 667 on base 09858a84c, the page had no visible text after 500 ms, the card measured 374 px with four chip rows and the designer error remained during reconnect. Both final phones show the typed prompt during preparation, a 157 px initial card, a 164 px expanded card and a 62 px minimized bar. The fourth chip continues off the right edge of the scrolling strip. The first expanded layout hid the roots and the first carving sheet cut through a slider. Grouping actions on one line and putting zoom beside the previews left the tree base and all face controls visible. The desktop carving footer also fits one row.

## Method

Ran Vite with the site configuration. The built-in browser exposed no adapter, so Playwright used the headless Vulkan flags from tests/browser/gift.mjs. Chromium returned NVIDIA on all three runs (RTX 3080 host). These are simulated viewports, with touch enabled for phones. The renderer, growth, MediaPipe and carving ran locally. Playwright passed browser requests to the real Pages handler via tests/fixtures/library-env.ts with in-memory SQLite and object storage. Each viewport minted a new gift, used seed 42 and a local_dev designer, forced a first session 503 and held the retry. The retry had a running animation and no error before the session resolved. The only HTTP error was the deliberate 503. TFLite reported its normal XNNPACK startup notice. No live designer, production gift or permanent planting was needed.

Use the pink willow starter and the same [public-domain portrait fixture](../interactive-schrottwichtel-gift-tree-designer-with-trunk/RESULT.md) to repeat the views. The original photo and raw captures stay outside Git.

## Focused checks

- With the site dev server running, node tests/browser/gift-ui.mjs timed out waiting for the stage to open on base and passed on head. This test holds a stub stage to exercise pending, refused and disposed states, draft and certificate warm-up, reduced motion, reconnect, typing and collapse.
- npx vitest run tests/gifts.test.ts apps/gift passed 50 tests. The turn assertion received 15 on base. With the new limit, only one concurrent save at 99 succeeds and the following edit and session requests return 429.
- npx tsc --noEmit and both pre-gate guards passed.
- Each browser switched from a confirmed public choice to link only, checked that consent reset, confirmed again and saved through the API. The preview decoded, the Studio link matched the gift ID, the Studio endpoint returned 200 and the valley feed stayed empty. No clue or finder appeared. The unit test also verifies both assets and an unchanged private result after reload alongside another public tree.
- The review reproduced a tall certificate hiding the status on the SE. The regression test now holds the GPU pending and checks clearance. The existing gift harness waits for the heading and for preparation to finish.
