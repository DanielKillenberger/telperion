# CI's browser jobs run only when their inputs changed: result

## What the jobs read (R1)

Every file the commands of both jobs open was traced on a GitHub runner on 26 Dec 2026 ([run 52001119673](https://github.com/DanielKillenberger/telperion/actions/runs/52001119673)): `strace -f -e trace=open,openat,openat2` around each command, kept to the files Git tracks and held against `node scripts/ci-key.mjs --paths <job>`.

| Commands | Tracked files opened | Outside the key |
|---|---|---|
| `test:bindings` | 276 | `crates/telperion-ffi/Cargo.toml`, `crates/telperion-tune/Cargo.toml` |
| `site:build`, `studio:export:verify` | 672 | the same two |

Cargo reads the manifest of every crate of the workspace, and `npm ci`, which ran before the trace, that of every app, so the keys have all of them now. Following the imports had found one input that no name suggests: the Studio imports `workers/mcp/src`.

Vite goes on without `vite.config.ts` when that file is missing. That is the one kind of read that taking the other files away cannot catch, and the trace shows it.

## Minutes from push to green, before (R6)

A run's own time, from its creation to its last job, on 26 Dec 2026.

| Change | Pull requests | Minutes |
|---|---|---|
| Scripts and docs only | #399, #401 twice, #403 | 32.5, 32.7, 31.9, 25.3 |
| `packages/three`, with three seeds for each young tree | #393 twice | 65.3, 59.6 |
