# Wave 3 MCP rehearsal kit: smoke test, 16 Dec 2026

All runs on the owner's desktop (RTX 3080), strictly headless, outputs in `/tmp/telperion-rehearsal/` (not committed).

## Dossiers

`node scripts/demo/dossiers.mjs --check-urls`: 15 dossiers, 0 problems; 85 reference URLs, 65 answered 200, 20 turn scripts away with 403 (15 Kew POWO pages, 4 publisher DOIs, 1 USDA Treesearch page), 0 broken. No dossier contains `/traits/`, `/bark/`, `/leaf/`, `/crown/`, `/bloom/` or `/supernatural/`.

## Rehearsal studio, from a clean database

`node scripts/demo/start-rehearsal-studio.mjs --reset-db`, stopped by `touch /tmp/telperion-rehearsal/stop`:

| Check | Result |
| --- | --- |
| Migrations on a wiped `.demo-rehearsal-db/` | `0001_init.sql` applied |
| `GET /api/trees/summary` | 200, `0 species held` |
| `GET /` (Studio) | 200 |
| WebGPU adapter | `nvidia ampere`, not a fallback |
| Live session | code `PMYF-JC5Y`, pill `Waiting for AI…`, relay `https://telperion-mcp.daniel-killenberger.workers.dev/mcp` |
| Relay call `set_tree_basics { seed: 7 }` | step 1, tree regrown; pill `Applied Step 1`; the new tree is in the recording |
| Relay call `publish_to_library { confirm: true }` | `status: published`; summary `total: 1` |
| Recording | H.264, 1056×1080, `yuv420p` tv range, 30 fps, 313 frames, 10.43 s for 10.495 s of wall clock; decodes with no error |
| Exit | 0; no Wrangler process left |

After review round 1 (67acfeb7c), a run in its own session was stopped by SIGINT to its whole process group, as a terminal's Ctrl-C sends it: `finalised`, exit 0, `state: stopped`, 779 frames for 25.941 s between `start_epoch_ms` and `stop_epoch_ms` (floor(25.941 × 30) + 1 = 779), the file reading back as 779 H.264 frames, and no ffmpeg, Chromium or Wrangler left.

An earlier 107.5 s run gave 3,225 frames (107.5 s). The published smoke-test tree was removed with the state directory afterwards.

### On master with parameter search, 17 Dec 2026

Merged with master b309cfea8 and run at 0587ea6c3 with a throwaway `--db-dir`, driven by relay calls: `dist-site` rebuilt as stale; migration applied; 0 species held; adapter `nvidia ampere`. `search_parameters { query: "multi stem basal", limit: 3 }` found 25 rows with `/traits/form/basitony` first; `get_parameters { filter: "basitony" }` returned that row; `set_tree_basics` regrew the tree; `publish_to_library { confirm: true }` answered `published` and the summary went to 1. Stopped by the stop file: 545 frames for 18.164 s, read back as 545 H.264 frames. A second start without `--reset-db` reused the build and reported `1 species held`. No Wrangler, ffmpeg or recorder process was left.

## Composite

`render-codex-composite.mjs --rollout ~/.codex/sessions/2026/12/16/rollout-2026-12-16T14-46-19-….jsonl` (1,514,244 bytes, 60 events) `--browser browser.mp4 --session session.json --align start --start 3 --duration 5`: 150 frames, 17 distinct terminal frames, 2.9 s wall; H.264 1920×1080, `yuv420p` tv range, 30 fps, 5.000 s, 759 KB; decodes with no error. Without `--align start` the same pair is refused: "share no time", with both spans named.

- `composite-real-rollout.jpg`: a frame of that composite. That rollout calls no Telperion tool and records no reasoning text.
- `composite-mcp-blocks.jpg`: the last frame of `scripts/demo/fixtures/rollout-sample.jsonl` (synthetic), showing reasoning, a dossier read, `apply_patch` rows and citation, a capture, a refused call, `add_research` and a publication, rendered with `--speed-map 0-4:1x,4-8:2x` (13.9 s of session as 11.9 s of video).

A real rollout with Telperion calls (13 Dec 2026, 40 MB, 530 events: 182 MCP calls, 261 shell commands) parses in full and renders the same way.

## Not verified

- A full-length rehearsal: the longest recording made is 107.5 s, the longest composite 12 s.
- Reasoning text from a real Astra session: none of the rollouts read records any.
- `--reset-db`'s refusal of a foreign folder was read, not run; the `--db-dir` refusals are under test.
- A publication made by Codex: the relay calls above were sent by script. Rehearsal 1's Codex session drove a live Studio for 107 calls, and its three `publish_to_library` calls were refused by Codex's own approval policy (`never`) before reaching the relay.
