# Phone visit measurements

27 December 2026. Linux Chromium with hardware WebGPU, 390 × 664 CSS
pixels, scale 3 and touch. Sum RSS per process type in the browser process
tree every 300 ms. The combined column is the largest simultaneous sum of
renderer and graphics process samples, including shared memory. The browser
and utility processes are excluded. A worker's Wasm linear memory can be
far larger than the resident portion. The readings below are MiB.

An ordinary visit with the smaller valley reached 1,645 opening Explore
and 2,857 during the first turn. A growth worker had 2,084 MiB of linear
memory. The page module grew to 896 and stayed there through Shape and
More like this. Neither the worker count nor the number of cards puts a
bound on the cost of a single tree.

With the random starting number fixed at 24567 in the measurement harness,
compared the smaller valley build with the initial change to avoid offscreen
work. Concurrent jobs finish in different orders, so the five cards at
the same positions need not be identical between visits.

| Visit | Before | Trial |
| --- | ---: | ---: |
| Opening | 931 | 385 |
| Twelve others 1 | 1,281 | 1,090 |
| Twelve others 2 | 1,231 | 1,075 |
| Twelve others 3 | 1,191 | 1,055 |
| More like this | 1,572 | 1,108 |
| Return to Studio | 903 | 862 |
| Whole visit | 1,572 | 1,120 |

The opening used 8 MiB of JS heap, 2 MiB of page Wasm, zero growth
workers and no WebGPU buffers or textures. The app still exceeds 700 MiB
when growing and drawing real trees. No physical iPhone was used. The
[Apple guidance](https://developer.apple.com/documentation/xcode/reducing-your-app-s-memory-use)
and [WebKit report](https://bugs.webkit.org/show_bug.cgi?id=304810) give
no universal safe budget for the tested workload.

The production recovery check seeded an interrupted visit in session
storage, confirmed a still with no workers or device, pressed Start,
destroyed the actual WebGPU device, restarted and reloaded both the first
find and the valley. An earlier run found a stale camera callback during
teardown. With the fix both paths completed without page errors. The
history visit restored the find and the valley from the back/forward
cache. The earlier phone build with the opening video disabled passed
the default-motion Playwright WebKit 26.6 navigation check on Linux
without page errors. WebKit had no hardware WebGPU adapter.
