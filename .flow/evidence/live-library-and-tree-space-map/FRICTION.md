# Friction

## 2026-12-15 typecheck cannot pass on a case-insensitive disk

Running `npm run typecheck` in this macOS worktree. `apps/studio/Environment.tsx` and `apps/studio/environment.ts` differ only in case, so `./Environment` resolves to `environment.ts` and tsc reports four errors at `GrowerDev.tsx(50)` on the untouched base (929bdacd). Cost: about five minutes to tell the base's errors from the change's. Checked instead by reading tsc's output for any error outside that line; CI on Linux is the real check. Renaming one of the two files would remove it. This is a repository matter on macOS checkouts, outside this spec's scope.

## 2026-12-15 the Studio bundle cannot build on this Mac

Running `tests/public-library.test.ts`. Its bundle test, and so `npm run site:build` and any local Studio, fail on the same case collision: Rollup resolves `./Environment` to `environment.ts` ("EnvironmentBar is not exported"). Cost: about fifteen minutes to find the cause and stand up a case-sensitive sparse image (`/tmp/telperion-cs.sparseimage`, mounted at `/Volumes/telperion-cs`) holding a mirror of the worktree, where every test, build and browser check of this spec ran. A local setup matter for macOS delegations; renaming one of the two files would remove it for good.

## 2026-12-15 the seed script's first run refused 150 species for a missing browser

Running `scripts/mcp-seed-library.mjs --synthetic 150` to film a live Library. Playwright's Chromium build was not installed on this Mac, so every portrait failed to encode and the run reported 150 refusals one by one. Cost: about eight minutes and one wasted run. Fixed in this spec: the script now starts the painter before the first species and stops at once with `npx playwright install chromium`. A local setup matter otherwise.

## 2026-12-15 a direct /blend link redirects to / under `wrangler pages dev`

Writing the browser QA. `apps/site-assets/_redirects` rewrites `/blend` to `/index.html` with 200, but `wrangler pages dev` answers `308 Location: /`, so a script that opens `/blend` lands on the Trees tab. Cost: about ten minutes and two failed QA runs. The QA opens `/` and clicks the Blend tab instead. Untouched by this spec and unchecked on production Pages; rewriting to `/` instead of `/index.html` is the usual remedy and would be its own small spec.

## 2026-12-16 one `npm test` failure on the base under this Mac's Node

Running the closing `npm test` (606 of 607 pass). `src/field/compile.test.ts` "resolves two concurrent default calls" fails alone too, on a file this branch does not touch: the test spies on `WebAssembly.compile`, and this Node's built-in fetch (undici's lazy llhttp) compiles a module of its own, so the spy counts 2. Cost: about ten minutes to tell it from the change. CI's Node is the check. Counting only calls made with the field's own bytes would make the test independent of the Node version; a one-line test fix outside this spec's scope.
