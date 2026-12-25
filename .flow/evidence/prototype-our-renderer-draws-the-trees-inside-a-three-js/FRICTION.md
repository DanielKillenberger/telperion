# Friction

- 2026-12-25 01:58. Tried the page in MergeFoundry's browser: `navigator.gpu` is there but `requestAdapter()` answers null, so the owner cannot watch a WebGPU page there. Cost 2 minutes. Removed by: starting that browser with the runner's Vulkan flags (`tests/browser/landscape.mjs`, `HARDWARE_FLAGS`).

## 2026-12-25 02:15: memory queue

A `cargo check` waited 9 minutes for 6 GB of memory while other checkouts ran their gates. I wrote page code meanwhile. What would have removed it: nothing in this spec; the desk is shared tonight.

## 2026-12-25 02:43: the landscape page at 1,024 trees dies under 9 GB

The baseline run on `landscape.html?density=1024` lost its browser in the 9 GB scope, without a word why (1 minute). `three-native.html` with 1,000 trees fits the same scope. What would have removed it: a line in `docs/gpu-tests.md` with the memory each density needs.
