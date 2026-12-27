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
| Opening | 907 | 417 | 2 | 0 | 8 | 0 | 0 |
| Twelve others 1 | 1186 | 430 | 2 | 0 | 8 | 0 | 0 |
| Twelve others 2 | 1178 | 436 | 2 | 0 | 9 | 0 | 0 |
| Twelve others 3 | 1161 | 1170 | 189 | 155 | 15 | 820 | 162 |
| Oregon white oak | 1252 | 969 | 189 | 32 | 16 | 538 | 138 |
| Norway spruce | 1217 | 1163 | 189 | 266 | 16 | 794 | 138 |
| Silver birch | 1233 | 944 | 189 | 75 | 16 | 708 | 138 |
| Scots pine | 1244 | 961 | 189 | 91 | 24 | 707 | 138 |
| Japanese maple | 1243 | 954 | 189 | 73 | 23 | 705 | 138 |
| Shape | 1214 | 995 | 189 | 73 | 24 | 47 | 138 |
| More like this | 1406 | 1018 | 189 | 123 | 29 | 65 | 170 |
| Landscape | 1018 | 1004 | 25 | 161 | 20 | 163 | 301 |
| Studio | 862 | 888 | 34 | 73 | 32 | 46 | 122 |
| Whole visit | 1406 | 1170 | 189 | 266 | 32 | 820 | 301 |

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
cache. Focused browser cases passed, including an interrupted encoded
link, loss of the device with a pair selected, and a desktop visit
through Shape and Undo. The lead tree keeps its breeze where VP9,
motion and data preferences allow. With only a still, the opening
measured 386 MiB. The table includes the breeze.

The first CI run expected the adapter error before a phone had asked for
graphics. Testing at the first request exposed twelve empty slots after
the third turn and an 11 px scroll shift after a notice appeared.
The test now covers both a missing API and a missing adapter. It passed
on 1280 × 900, 390 × 844 and 375 × 812 after the fixes. Current,
percent-encoded and legacy numeric find warnings passed on phones.
For a filtered gallery, the fallback must use the pictures the filter
already selected. The under-eight-metres check failed on all three
sizes when the whole opening set replaced those pictures. It passed on all
three with the matching set retained and no empty positions. A turn
while waiting for an adapter also lost all six matching cards. The view
now retains its original photographs independently of the live sheet.
The delayed refusal test on a phone recovered the same six cards.

**700 MiB remains unmet.** Rendering can still require large curve buffers,
a persistent page heap and a separate growth heap. No physical iPhone
was used. Linux Playwright WebKit 26.6 navigated the phone layout with
motion enabled without page errors and had no WebGPU adapter. The
[Apple guidance](https://developer.apple.com/documentation/xcode/reducing-your-app-s-memory-use)
and [WebKit report](https://bugs.webkit.org/show_bug.cgi?id=304810)
give no universal safe budget for this workload.
