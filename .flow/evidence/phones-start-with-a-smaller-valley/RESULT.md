# A smaller valley on a phone

27 December 2026. Chromium, Linux, hardware WebGPU, touch, 390 × 664 CSS
pixels at scale 3. One tab per run. Sample Linux resident memory every
300 ms across all renderer processes and the graphics process in the
browser's process tree. Combined peak is the highest sum in any one
sample. RSS includes shared pages. The browser and utility processes
are excluded. The live site and the locally built site both read two
planted gifts.

| Start | Growth workers | Renderer peak MiB | Graphics peak MiB | Combined peak MiB | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| Live, 256 + gifts | 12 | 2,621 | 499 | 3,048 | Still growing when stopped |
| Trial, 64 + gifts | 2 | 865 | 422 | 1,279 | All 66 mature |
| Creek, 8 + gifts | 2 | 457 | 410 | 862 | All 10 mature, 490 growth steps |

A separate worker handles wind. The final run saw 25 MiB of page Wasm,
152 MiB across workers at their combined peak and 11 MiB of used page
JS heap in the samples. The renderer reported 344 MiB of graphics data
at the end. These readings overlap the process measurements.

The camera stays by the creek during growth so that the phone shows real
trees on the banks. Inspected the opening and picker at 390 px and checked
the density choices also fit 320 and 375 px. The desktop setting remains
256 with its existing pool. The density and worker checks passed, as did
TypeScript, the site build and the focused Studio history case.

In full Chromium with the back/forward cache enabled, a find and Landscape
both returned with persisted pageshow. Previously neither had terminated
any workers at that point. Now Studio terminated both and Landscape all
three. Back drew the find and Forward grew the forest again, each on a
new device. The apps dispose the renderer on pagehide. No device loss
event was observed before restore, so this does not prove when the driver
reclaimed memory.

Playwright WebKit 26.6 on Linux navigated Explore, a find, Landscape,
Studio and Explore with no page errors under reduced motion. No WebGPU
adapter was available there. With video playback the host lacked the
audio sink and the WebKit process exited. No physical iPhone was used.

The peak still exceeds the 700 MiB target. These measurements do not
diagnose the reported crash or establish a safe allowance for iOS.
[Apple's memory guidance](https://developer.apple.com/documentation/xcode/reducing-your-app-s-memory-use)
and a [WebKit report](https://bugs.webkit.org/show_bug.cgi?id=304810)
describe memory pressure and termination in specific circumstances.
