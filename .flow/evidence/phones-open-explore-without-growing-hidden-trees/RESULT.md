# Phone visit measurements

27 December 2026. Linux Chromium with hardware WebGPU, touch, 390 × 664 CSS
pixels at scale 3. Sample Linux RSS across renderer and graphics processes
every 300 ms. Before and After are the largest simultaneous sums, including
shared pages. The browser and utility processes are excluded. Other columns
are separate after peaks, all in MiB. They overlap and cannot be added.

Both production builds used random starting number 24567, three turns of
Twelve others, then the same five trees from Known species. Moved Side buds
one step on the maple, opened More like this, let the Landscape grow to
maturity and went back to Studio. The first two turns now use the remaining
24 photographed trees. Only the third needs to grow random candidates.

| Visit | Before | After | Page Wasm | Worker Wasm | JS heap | Buffers | Textures |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Opening | 907 | 386 | 2 | 0 | 8 | 0 | 0 |
| Twelve others 1 | 1186 | 390 | 2 | 0 | 10 | 0 | 0 |
| Twelve others 2 | 1178 | 394 | 2 | 0 | 9 | 0 | 0 |
| Twelve others 3 | 1161 | 1056 | 189 | 173 | 15 | 820 | 154 |
| Oregon white oak | 1252 | 879 | 189 | 32 | 14 | 538 | 138 |
| Norway spruce | 1217 | 1104 | 189 | 266 | 15 | 794 | 138 |
| Silver birch | 1233 | 1026 | 189 | 266 | 17 | 708 | 138 |
| Scots pine | 1244 | 906 | 189 | 91 | 23 | 707 | 138 |
| Japanese maple | 1243 | 907 | 189 | 91 | 24 | 705 | 138 |
| Shape | 1214 | 938 | 189 | 73 | 24 | 47 | 138 |
| More like this | 1406 | 1065 | 189 | 161 | 29 | 709 | 170 |
| Landscape | 1018 | 994 | 25 | 151 | 33 | 166 | 301 |
| Studio | 862 | 898 | 34 | 73 | 35 | 705 | 138 |
| Whole visit | 1406 | 1104 | 189 | 266 | 35 | 820 | 301 |

Sampled the page JS heap through the debugger and Wasm memory in each
context. Worker readings sum workers answering in the same sample. They
can miss a worker occupied in synchronous growth. Graphics columns estimate
live allocations from WebGPU descriptors until destroy or finalization.
These are logical sizes, not resident memory. Brief creation peaks between
samples reached 1012 MiB in buffers and 301 MiB in textures.

## A large random tree

On a separate unpinned visit the original first turn reached 2857 MiB.
Replaying the tree at `c_s8uyb6-c7ph` with the same bindings isolated the
worker responsible. The exact rows are reproducible from
`wire(toFamily(newTree(1707934002)))` on this revision. At age 75,
`glimpse` retained a mesh with 811.125 MiB of Wasm memory. Packing that
mesh grew memory to 2084.4375 MiB for a 318.917 MiB packet. The page
copies the packet into the rendering module for `submitStudio`, which
decodes and uploads it on the device that owns the canvas. That Wasm
memory stayed at 896 MiB. Moving this step to a disposable growth worker
would require changing ownership of the renderer.

500 MiB leaves room for the 434 MiB build in the neighbouring sample
but prevents the 811 MiB allocation sequence. The browser enforces it
during synchronous growth and packing only for random phone cards. The
shipped module test stops this tree at the twig layer's 175296660 byte
request. Another test verifies disposal, no retry and a full sheet.

In a live run, the first cards of the two prepared turns opened as o02
and o29. Starting the random draw with 1707934002, the worker reported
the same twig refusal at 273 MiB. The sheet filled twelve places starting
with the very next key, `c_s8uyb7-c7ph`. The combined peak was 917 MiB,
page Wasm reached 111 MiB and the original link waited with no workers. On a
cold phone link to a random tree the visitor sees a warning before Start
because the tree's cost is unknown. That path has no preview maximum.

## Recovery and limits

Tested an interrupted visit marker, a still with no workers or device,
Start, loss of the actual WebGPU device, restart and reload in both
Studio and Landscape. Fixed a stale camera callback during teardown.
The history visit restored the find and valley from the back/forward
cache. Five focused browser cases passed, including a shared random
link, recovery and a desktop visit through Shape and Undo.

**700 MiB remains unmet.** Rendering can still require large curve buffers,
a persistent page heap and a separate growth heap. No physical iPhone
was used. Linux Playwright WebKit 26.6 navigated the phone layout with
motion enabled without page errors and had no WebGPU adapter. The
[Apple guidance](https://developer.apple.com/documentation/xcode/reducing-your-app-s-memory-use)
and [WebKit report](https://bugs.webkit.org/show_bug.cgi?id=304810)
give no universal safe budget for this workload.
