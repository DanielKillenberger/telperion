# Friction

- 2026-12-25 01:58. Tried the page in MergeFoundry's browser: `navigator.gpu` is there but `requestAdapter()` answers null, so the owner cannot watch a WebGPU page there. Cost 2 minutes. Removed by: starting that browser with the runner's Vulkan flags (`tests/browser/landscape.mjs`, `HARDWARE_FLAGS`).

## 2026-12-25 02:15: memory queue

A `cargo check` waited 9 minutes for 6 GB of memory while other checkouts ran their gates. I wrote page code meanwhile. What would have removed it: nothing in this spec; the desk is shared tonight.

## 2026-12-25 02:43: the landscape page at 1,024 trees dies under 9 GB

The baseline run on `landscape.html?density=1024` lost its browser in the 9 GB scope, without a word why (1 minute). `three-native.html` with 1,000 trees fits the same scope. What would have removed it: a line in `docs/gpu-tests.md` with the memory each density needs.

## 2026-12-25 03:20: our forest had become 3.4 times slower and nothing said so

The page missed its bar by far, and it took a flight at more than 15 old commits to learn that the renderer itself had gone from 13.6 to 46 ms since 11 Dec. It cost over an hour, most of it waiting for the card. What would have removed it: a checked number for the flight's card time in the drawing half of the gate.

## 2026-12-25 03:35: no counter says what a forest picture draws

`ForestStats` gives one triangle total, without shadows and with leaves counted once although they are drawn twice. Splitting it by part took a throwaway build (`counts/`). What would have removed it: the counts by part, with times, as an option of `forest_flythrough`.

## 2026-12-25 03:52: a changed limit had no effect while the camera stood still

The leaf selection keeps its last answer until the camera or the policy changes, so the first trial of other limits measured the same picture eight times (about 10 minutes). What would have removed it: limits as part of the policy.
