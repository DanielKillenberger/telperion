# Public tree library verification · 13 Dec 2026

## Local Pages and runtime

Wrangler 4.173.1 applied 0001_init.sql and the eight-entry seed in local D1. The idempotence test applied the seed twice. The checker fetched all eight across three pages and validated them with the built Wasm. An exported Ordinary with age −1 produced status stale, refusal `Tree core: age = -1` and exit code 1. No stored family was rewritten.

| Local request | Observed |
|---|---|
| Studio POST | 201 and /?tree=… for a 45,672-byte 512 × 512 Chromium WebP with an ICC profile |
| GET cards, detail and thumbnail | 200, matching family and image/webp with immutable one-year caching, nosniff and sandbox CSP |
| Retired /growth, invalid magic | 400 naming the field or image contract |
| JSON over 32 KiB, WebP over 60 KiB | 413 each |
| Four parallel publishes after two successes | Three 201s and one 429 with Retry-After 3245 |
| MAX_COMMUNITY_TREES=0 | 503 before R2 |
| Unauthenticated admin DELETE | 401 |

The 16 focused Vitest cases use SQLite with the actual migration and D1-shaped calls plus in-memory R2. Coverage includes both sliding windows, capacity races, byte and row limits, cleanup, fail-closed Turnstile, deletion, attribution, refusal and browser bundle isolation. Production services, secrets and Access policies were not exercised. No production deployment.

## Browser

MergeFoundry showed WebGPU adapter unavailable. The standalone headless Vulkan test also found no adapter. Live GPU drawing is inconclusive. With only renderer startup held pending, Playwright exercised the built Studio, actual generator and portrait workers, local Pages, D1 and R2. The browser regression published, copied, reopened by URL, displayed credit and notes, selected from Community without navigation, and showed the stale notice. Static HTML in place of the API returned all eight local presets and opened Silver birch.

Inspected desktop 1280 × 900 and phone 390 × 844 and 375 × 812 screenshots. Search and filters sit above four desktop or two phone columns. Opening the drawer across a viewport change now keeps a dialog visible. An initial WebP check refused Chromium's colour profile. The corrected validator checks the extended canvas dimensions against the frame and still requires a single opaque VP8 image. Raw captures and logs stay ignored.

## Checks

Both guards passed two tests with one measurement ignored each. The catalogue regeneration test, npm run build, artifact ceilings, npm run site:build and TypeScript passed. PR-relative growth is CI-only.

The full gate started at ffa276007. The second review commit f87312ff1 changed Studio, handlers, docs and tests while the native checks ran. Native inputs were unchanged. The Node stage reads the updated files. The full nextest run took 274 s with 1,271 passed, 53 skipped and 67 failures confined to rust-render. 65 reported out-of-memory and two reported GPU device loss, including concurrent_request. The unrelated ML job occupied 8,342 MiB on the RTX 3080 and was left running.

The full gate exited 1 with rust-render as its only failed suite. Core without geometry passed 148 with four ignored. npm test passed 294 tests in 36 files, including the updated library suite. TypeScript passed. The host accepted the single-thumbnail trust boundary and the independent reviewers returned SHIP in round two with no open findings. The read-only review sandbox could not acquire the queue lock, so reviewers read the supplied diffs without starting tests. This final spec and evidence update changes no code and skips another review under AGENTS.md.
