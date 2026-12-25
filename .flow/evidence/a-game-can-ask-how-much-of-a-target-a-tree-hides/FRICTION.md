# Friction

- **23 Dec 2026, a TypeScript-only change needs the Wasm.** `npm run build` queued behind other builds for 8 GB to compile a module this branch does not change. I stopped it after a minute and took `dist/` from master's last green `package` artifact (`gh run download <run> -n package`), which was there in seconds. A script that fetches the module when `crates/` equals master's would remove the hand step.
- **23 Dec 2026, `vitest run <one file>` compiles the core.** The global setup builds the `node_buffer` example for every run, 48 s from an empty target directory, though only `tests/parity.test.ts` reads it.
- **25 Dec 2026, the same Wasm again.** `dist/` and `src/browser/` each need `telperion.wasm`, and a narrow `vitest` run fails without the second only after its setup has spent 48 s on the native example. Fetching it from CI's `package` artifact took seconds; finding both places took 2 minutes. The script named above would remove both.
