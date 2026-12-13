# Friction: interactive-limb-contact-response

## 2026-12-12: heredoc edits blocked by the command guard

- **Doing:** applying multi-line source edits through `python3 - <<'EOF'` heredocs.
- **Slowed by:** the `dcg` pre-tool hook refused two heredocs: one whose Rust doc comments held backticks (read as command substitution), one whose Rust slice `&[contact][..]` inside `if (...)` it read as process substitution.
- **Cost:** about 3 minutes and two retries, redone with the editor tool.
- **Would remove it:** nothing in the repository; it is local tooling. Use the editor tool for edits that carry backticks or brackets.

## 2026-12-13: no WebGPU in the session browser, and the single-tree harness opens a window

- **Doing:** the live browser proof AGENTS.md asks for on `packages/render` and `web/` changes.
- **Slowed by:** the MergeFoundry session browser reported "webgpu found no adapters", and `npm run test:render` (`tests/browser/render.mjs`) launches a visible Chromium unless `RENDER_HEADLESS=1`, which the owner's global rules forbid on this desktop. A bespoke headless script (`contact-live.mjs`) had to be written, plus one detour when the binding module imported under a different Vite URL than `module.ts` had initialised.
- **Cost:** about 15 minutes.
- **Would remove it:** a headless default for `tests/browser/render.mjs` (the landscape test already launches `--headless=new` with Vulkan flags), and a page hook that hands a script the initialised bindings.

## 2026-12-13: the first gate run died silently

- **Doing:** `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` on `e1bc0f02f`, resumed after a MergeFoundry daemon restart.
- **Slowed by:** the run printed the queue's "go" and then ended with exit 144 and no gate output.
- **Cost:** about 10 minutes before the rerun.
- **Would remove it:** unknown; the next run on the same tree ran normally.

## 2026-12-13: no node_modules in the delegated worktree

- **Doing:** running `packages/render` vitest after a review fix.
- **Slowed by:** the worktree had no `node_modules`, so vitest could not resolve its imports until `npm ci`; the gate's package check needs it too.
- **Cost:** about 2 minutes.
- **Would remove it:** MergeFoundry worktree provisioning running `npm ci` (local setup, not the repository).
