# Friction

## 27 Dec 2026, step 1

- **Two rules disagreed about the gate.** The brief forbade `scripts/gate.test.mjs` on this machine and also asked for a green `scripts/gate.py`, which starts it through `npm test`. Cost: one question to the host and a stretch of planning around it. The host withdrew the ban for master's version. Would have been removed by naming the branch whose version is dangerous.
- **Builds waited on a full machine.** At load 40 the first `npm run build`, `render:build` and `studio-export:build` took about 10 minutes, and two site tests that need 23 ms waited 208 s, because vitest's global setup (`tests/release-binaries.setup.ts`) builds the release binaries before any test, also for tests that use none. Would be removed by building them only where a test asks for one.
- **An example was wrong until something compiled it.** The first example in `docs/imports.md` read `foliage.count`, which does not exist. The new check in `scripts/test-tarball.mjs` found it on its first run. No action.
