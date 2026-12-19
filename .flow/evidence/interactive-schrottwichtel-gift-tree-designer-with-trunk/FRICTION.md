# Friction

## 2026-12-18 23:33 — MergeFoundry browser has no WebGPU adapter

Doing: the live `/gift/<token>` proof in the MergeFoundry session browser, as AGENTS.md asks first.
Hindered: the page loaded but `navigator.gpu` gave no adapter, so the gift page showed its WebGPU card and nothing could grow. Fell back to a headless Playwright script with the repo's Vulkan flags (`tests/browser/gift.mjs`, `npm run test:gift`).
Cost: about 5 minutes and one wasted open.
Would remove it: a WebGPU-capable session browser (the same flags `tests/browser/landscape.mjs` uses), or a line in AGENTS.md saying Telperion's WebGPU pages go straight to the headless runner while it has none.

## 2026-12-18 23:32 — Pages 308s a rewrite to an `.html` target

Doing: opening the first minted link against `wrangler pages dev`.
Hindered: `/gift/* /gift.html 200` is answered with `308 Location: /gift` (pretty URLs), dropping the token, and the 308 is cached by the browser, so the fixed rewrite (`/gift/* /gift 200`) needed a cache-busting query to verify. Vite's dev and preview servers do not show this; only a Pages server does.
Cost: about 5 minutes.
Would remove it: a line in the site's `_redirects` header comment, or a unit check that no `_redirects` rewrite targets a `.html` path.

## 2026-12-19 — Build queue contention
The isolated worktree needs a cold native build. Existing heavy jobs left only 1 GB free for admission and delayed npm and Rust setup by over a minute. Queue early and work on shader code during the wait. Local scheduling only.
## 2026-12-19 00:53 — Gift card package check

The fresh worktree had no built field entry. An 8 GB queue request for another package build waited 26 seconds. Reusing the parent worktree's built dist at the same revision avoided a redundant build and kept target directories separate.

## 2026-12-19 00:55 — Preview queue

The gift preview waited over 30 seconds for a 2 GB queue slot beside the other builds. I used the wait for CLI and test work. Staggering the preview after sibling builds would avoid contention.
- 19 Dec 2026. Installing the gift workspace dependencies waited 30 seconds for the 8 GB queue, then ran in 3 seconds. A smaller measured allowance for dependency-only installs could reduce the wait.
- 19 Dec 2026. Gift-only typecheck and tests waited over 30 seconds on the same reservation. Using a smaller scope for these narrow checks.

## 19 Dec 2026 — Portrait proof and site build
The 2 GB headless portrait export queued behind other Rust builds for about 90 seconds. The integrated site build waited over 30 seconds on the same queue. Both waits overlapped other work. Reserve a small local proof slot alongside cold builds.

## 19 Dec 2026 — Studio unit test setup
Vitest started compiling the native node_buffer release example for the four Studio and renderer test files. Stopped after about 20 seconds. Run these browser-independent tests with the workspace aliases and no native global setup. Limiting that setup to suites which use node_buffer would avoid this cold build.

## 19 Dec 2026 — Gate process terminated
The full gate command received SIGTERM after about three minutes. The scope ended after 224 passes with a measured 2.5 GB peak and no test failure. Restart in a dedicated user service with telperion-heavy, logging the exit independently of the calling shell.

## 19 Dec 2026 — Review changed gate inputs
The three review lenses overlapped the gate. The required fix to scripts/ci-key.mjs changes every suite key. Stopped the superseded run after roughly 3 minutes and 983 passing tests to reserve the full run for the reviewed commit. Finish review of shared gate inputs before verification.

## 19 Dec 2026 — Native test lock
The post-review gallery waited over 30 seconds on the same worktree's Cargo build lock while nextest linked its binaries. Start the gallery after the gate has entered test execution. No extra target directory needed.

## 19 Dec 2026 — GPU baseline
The full gate reported existing RTX fixture discrepancies, costing over a minute so far to investigate. Compare the exact failing filters in master with its own target. Preserve dormant rendering and all thresholds. A separate owner decision about the baseline would avoid repeated comparisons in future work.
