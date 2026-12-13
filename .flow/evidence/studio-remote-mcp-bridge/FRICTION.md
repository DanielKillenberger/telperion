# Friction: studio-remote-mcp-bridge

## 13 Dec 2026, live WebGPU proof (builder, Opus 5.5)

- **Doing:** proving the MCP patch → regrow → canvas capture path in a live Studio tab.
- **Hindered:** the MergeFoundry session browser offers no WebGPU adapter
  ("WebGPU couldn't access your graphics processor"), and headless Chromium on
  this desk gets no usable hardware adapter either: with the Vulkan flags from
  `tests/browser/landscape.mjs` the page logs "A valid external Instance
  reference no longer exists" and shows the same card; with `--use-vulkan` it
  shows "WebGPU needs a hardware graphics adapter". `DISPLAY=:0` and
  `WAYLAND_DISPLAY=wayland-1` were both set. `studio-color-pickers` and
  `studio-ui-reorganization` recorded the same failure.
- **Cost:** about 10 minutes and four probe launches.
- **Would remove it:** a working hardware WebGPU route for agents on this desk
  (a local setup problem on the owner's machine, so reported, not specced).
  Until then the render-dependent half of any Studio proof is inconclusive.

## 13 Dec 2026, held-renderer QA after the workflow tools (builder, Opus 5.5)

- **Doing:** re-running `qa-live.mjs` with `HOLD_RENDERER=1` after the Publish
  dialog's textarea style.
- **Hindered:** two runs stalled 30 s on the first click ("waiting for element
  to be visible, enabled and stable") although the button had a box and no
  dialog was open; a probe without the Vulkan flags clicked at once. With the
  renderer held, the GPU flags only stall the compositor's frames on this desk.
- **Cost:** about 5 minutes, two failed runs and a probe.
- **Removed:** a held run now launches Chromium without the GPU flags
  (`qa-live.mjs`); the full WebGPU run keeps them.

## 13 Dec 2026, gate raced the round-6 edits (builder, Opus 5.5)

- **Doing:** running `gate.py` in the background on af7378c07 while fixing
  review round 6 in the same checkout.
- **Hindered:** the gate keys its receipts on the commit but its typecheck and
  node suite read the working tree, so it failed on a half-applied edit
  (`publishing` not yet imported). The run proved nothing about either tree.
- **Cost:** one 2-minute gate run, and a second run on f34da4483 stopped
  in its rust-render rerun when round 7's fix began in the same tree.
- **Would remove it:** running the gate only on a tree nobody is editing (my
  error, not a repository gap); `gate.py` already refuses a tree dirty at
  start, but cannot see edits made after it starts.
