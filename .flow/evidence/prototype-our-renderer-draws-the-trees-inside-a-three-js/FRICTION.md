# Friction

- 2026-12-25 01:58. Tried the page in MergeFoundry's browser: `navigator.gpu` is there but `requestAdapter()` answers null, so the owner cannot watch a WebGPU page there. Cost 2 minutes. Removed by: starting that browser with the runner's Vulkan flags (`tests/browser/landscape.mjs`, `HARDWARE_FLAGS`).
