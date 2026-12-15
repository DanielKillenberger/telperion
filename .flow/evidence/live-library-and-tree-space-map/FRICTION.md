# Friction

## 2026-12-15 typecheck cannot pass on a case-insensitive disk

Running `npm run typecheck` in this macOS worktree. `apps/studio/Environment.tsx` and `apps/studio/environment.ts` differ only in case, so `./Environment` resolves to `environment.ts` and tsc reports four errors at `GrowerDev.tsx(50)` on the untouched base (929bdacd). Cost: about five minutes to tell the base's errors from the change's. Checked instead by reading tsc's output for any error outside that line; CI on Linux is the real check. Renaming one of the two files would remove it. This is a repository matter on macOS checkouts, outside this spec's scope.

## 2026-12-15 the Studio bundle cannot build on this Mac

Running `tests/public-library.test.ts`. Its bundle test, and so `npm run site:build` and any local Studio, fail on the same case collision: Rollup resolves `./Environment` to `environment.ts` ("EnvironmentBar is not exported"). Cost: about fifteen minutes to find the cause and stand up a case-sensitive sparse image (`/tmp/telperion-cs.sparseimage`, mounted at `/Volumes/telperion-cs`) holding a mirror of the worktree, where every test, build and browser check of this spec ran. A local setup matter for macOS delegations; renaming one of the two files would remove it for good.
