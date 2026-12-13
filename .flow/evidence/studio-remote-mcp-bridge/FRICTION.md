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
