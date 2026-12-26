# CI's browser jobs run only when their inputs changed: result

## What the jobs read (R1)

Every file the commands of both jobs open was traced on a GitHub runner on 26 Dec 2026 ([run 52001119673](https://github.com/DanielKillenberger/telperion/actions/runs/52001119673)): `strace -f -e trace=open,openat,openat2` around each command, kept to the files Git tracks and held against `node scripts/ci-key.mjs --paths <job>`.

| Commands | Tracked files opened | Outside the key |
|---|---|---|
| `test:bindings` | 276 | `crates/telperion-ffi/Cargo.toml`, `crates/telperion-tune/Cargo.toml` |
| `site:build`, `studio:export:verify` | 672 | the same two |
| `test:three` | 305 | the same two |
| `test:three -- --newest` | 305 | those two and the `Cargo.toml` of `telperion-export`, `telperion-render` and `telperion-studio-export` |

Cargo reads the manifest of every crate of the workspace, and `npm ci`, which ran before the trace, that of every app, so the keys have all of them now. Following the imports had found one input that no name suggests: the Studio imports `workers/mcp/src`.

Vite goes on without `vite.config.ts` when that file is missing. That is the one kind of read that taking the other files away cannot catch, and the trace shows it.

## The jobs in four parts (R4)

Each job runs as four parts side by side: one for each of the three trees that take a runner longest, and one for everything else. Every test, species and seed still runs. The nodes' spruce, which used to take over the WebGL spruce's other seeds, now draws them itself.

Minutes of each part in two full runs on 26 Dec 2026, the two attempts of [run 52008144629](https://github.com/DanielKillenberger/telperion/actions/runs/52008144629):

| Part | `bindings`, first | second | `three-newest`, first | second |
|---|---|---|---|---|
| 1, all the rest | 12.1 | 9.2 | 8.5 | 12.9 |
| 2, Norway spruce | 13.1 | 17.5 | 13.9 | 18.6 |
| 3, Yoshino cherry | 17.8 | 11.7 | 11.0 | 18.5 |
| 4, Norway spruce by the nodes | 22.8 | 17.8 | 10.8 | 23.5 |

A third full run, the push of bcf53685a ([run 52018576824](https://github.com/DanielKillenberger/telperion/actions/runs/52018576824)), had its slowest part at 23.3 minutes.

In one piece, `bindings` took 58.2 minutes and `three-newest` 37.1 in the last run before ([run 52010165465](https://github.com/DanielKillenberger/telperion/actions/runs/52010165465/attempts/1)). The bar of 25 minutes holds, with 1.5 to spare on the slowest runner seen: the same part took from 10.8 to 23.5 minutes. Drawing several trees at once on one runner gained nothing, since the software renderer already uses every core. Leaving the shadows out of pictures that are read for their shape alone saved about 3 %, so they stay in.

## Minutes from push to green (R6)

A run's own time, from its start to its last job, on 26 Dec 2026. The runs before are pushes of such a change. The notes below say what each run after was.

| Change | Before | After |
|---|---|---|
| Scripts and docs only | 32.5, 32.7, 31.9, 25.3 (#399, #401 twice, #403) | 4.0 |
| `packages/three`, with three seeds for each young tree | 65.3, 59.6 (#393 twice) | 24.5 |

- The 24.5 is the push of bcf53685a. It started all that a change to `packages/three` starts, both browser jobs in full and the node suite, and the render suite besides. The two runs of R4, with the node suite skipped by its receipt, took 23.9 and 24.4.
- The 4.0 is the second attempt of run 52010165465: no push, but the same inputs again, so that every suite with a receipt was skipped, as for a change that touches none of them. What was left is the package and the native harness. The push of the commit that wrote this line is such a change; its minutes are in pull request #411, since writing them here would start another run.
- A pull request reads its own receipts and master's. After a merge that changes the inputs, others run both jobs until master's own run is green.
