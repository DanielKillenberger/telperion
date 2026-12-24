---
id: a-stopped-gate-keeps-what-passed
title: A stopped gate keeps what passed, and four checks stop costing hours
after: [the-gate-takes-the-card-in-parts]
---

## Goal

On the night of 23 December 2026 three builders each lost about two hours of finished drawing parts when their gate was stopped, and others lost time to a test with a race, a page check that cannot pass, and two pins no quick check covers. After this, a stopped gate goes on with the rest and those four causes are gone.

## Acceptance Criteria

- **R1 Parts are kept.** `scripts/gate.py --device` writes a part's receipt as soon as the part passed and the card still answers. A stopped run, also one started with `--full`, goes on with the parts that are left. A part after which the card no longer answers is not kept, and no further part runs. The 1,320 s for all parts together still hold, summed over however many runs it took.
- **R2 Detached.** `docs/heavy-queue.md` names one command that starts the drawing half outside the caller's session and how to read its result. The command has been run.
- **R3 No race.** "files one issue when two report the same gap at once" in `workers/mcp/check.test.ts` holds the first report at the stand-in GitHub until the second has its answer. It passes 1,000 times under load where the old form fails.
- **R4 The valley.** The local site server answers `/api/landscape/gifts` with an empty list, so `npm run test:landscape` no longer fails on that 404.
- **R5 Shaders first.** The quick guards before the gate include `every_shader_parses_and_validates`, with its time.
- **R6 Pins.** `npm run check:pins` also covers `src/browser/presets.generated.ts` and `catalogue::tests`, besides the generation limit guard it already ran.

## Boundaries

- No limit is loosened and no failing test is excused.
- `tests/gifts.test.ts` is #350's. `telperion-heavy` is not touched.

## Decision Context

- Set by the parent chat, 24 December 2026.
- **What happened before, read in the code on `1e9df9fdc`:** each part had a receipt of its own, but `run_device` wrote all of them together after the last part and a final question to the card. A run that ended by itself kept its green parts even when another part failed. A run that was stopped kept none. So both reports were right.
- The question whether the card answers runs inside the part's own turn. As a job of its own it would wait in the queue thirteen more times.
- Before, a run over the 1,320 s kept no part. Now each part keeps its receipt with its seconds, and the gate is not green, in either half, while their sum is over the limit. Only `--device --full`, which measures again, clears it.
- The preset table is rendered through the Wasm module, so its check is the Wasm build itself, which already refuses a stale file. A second renderer in Rust would be a copy.

## Open Questions

None.
