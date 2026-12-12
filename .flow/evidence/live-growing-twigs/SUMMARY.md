# Live growing twigs

Base `e2045acf3`, RTX 3080, 12 Dec 2026. The live Creekside view at step 1,479 (Year 6, 14%) showed zero Hero uploads and zero Heroes. On the base the 15 mm trunk plus 3 mm branch packed one segment instead of two. The Wasm test returned `invalid input: age = 60` on an immature session and the placement test found no eligible sprout.

## Live proof

The MergeFoundry browser reported no WebGPU adapter. Headless Chromium with Vulkan ran the real 256-tree page. For the two close-ups, the probe held the tour camera 3.76 m horizontally from seed 9002, facing its lower crown at Clear Noon. It recorded the renderer's Hero state on both sides of annual updates. It changed no growth, mesh, selection or shader code.

| HUD growth | Hero trees | Observation |
| --- | ---: | --- |
| Year 8, 18% | 4 | No tree had matured. Fine branches extend from the central stem into leaf sprays and fan out on the right. |
| Year 19, 45% | 15 | The same birch has a white lower trunk. Leaf-bearing twigs descend from branches on both sides. |

The foreground birch matures at 38. All 19 observed updates through its twentieth year retained Hero state, with separate full meshes from Year 13. Zero errors. Local files in ignored `raw/` are `growth-18.png`, `growth-46.png` and `close.log`. The post-screenshot counters had advanced to steps 1,887 and 4,711.

## Scope

The worker reads the committed summer, and queued uploads must match the displayed age. The annual update holds the old year until matching detail is ready. The base curve keeps the full sapling runs. The 16-slot cap, mature coarse cutoff and static benchmark path remain in place. No 1,024-tree capture was run. The previous R3 allocation of 1,098.06 MiB is historical, not a new measurement.

## Checks during development

The Rust packing regression, retained-year comparison, and replacement through Years 8–14 passed. The two focused Vitest files passed all nine tests. Generation and shader size guards passed. The renderer built without warnings and typecheck found no errors.

The initial full tour reached 16 Heroes and zero errors, with 16.8 ms moving p95. Growth p95 failed at 66.7 ms. The initial version rebuilt even invisible cached slots. Limit annual replacement to current Heroes and visible prewarm candidates, retiring all other old detail.

The visible-only run still missed growth pacing at 66.6 ms. An isolated 2 ms packing-window probe passed at 50.1 ms with 16.8 ms moving p95. The first three reviewers identified five distinct issues covering age-12 maturity, equal prewarm coverage, the radius glide, replacement failure and simultaneous uploads. Their shared-readonly shells could not open the queue lock. They read the diff and sources without running tests.

At 4a5b60029, the unmodified 256-tree tour passed with 10,120 annual steps, 50.0 ms growth p95 and 16.8 ms moving p95. At 112 normalized pixels, an unforced native draw still dropped the twig weight to zero at the first year after full packing. The new check failed on that revision. The fix carries the effective weight only upon leaving full packing, then glides it even when the visible resident is still below the Hero threshold. The same check passed, including weight 0.94 on the first transition frame and zero stored detail on the preceding full-to-full step.

At b3e51e68e a closer pending Hero could still evict the prewarmed page on the second frame of that glide. The constrained single-slot test failed at the resident check. Protecting nonzero detail until its current glide reaches zero kept the first page and let the waiting tree occupy it after the fade. The unforced test passed with both checks. The cap stays unchanged.
