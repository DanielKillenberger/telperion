# Needle and leaf attachment

Seed 101, native optimized builds, baseline efa323d19. The [before](needle-before.png) and [after](needle-after.png) show the same 34 cm window through an eight-year Norway spruce. Diagnostic orthographic depth rasterization of the indexed foliage and sampled Hermite tubes uses flat colours and a ±8 cm depth slice. The cut at the bottom clips a neighbouring branch. This isolates geometry and does not exercise lighting, wind or renderer LOD.

## Contact

`cargo test --profile ci -p telperion-core --lib attachment_tests -- --nocapture` under `telperion-heavy 8 --threads 4`. At age eight the test unpacks each matrix, transforms each indexed peg centre (or the blade base where simplification dropped the peg), and measures positive clearance outside the nearest swept radius. Straight runs are exact, curved ones use 32 chords per Hermite interval. Embedded bases have zero exposed gap. This measures the nominal wood volume, excluding bark lobes and raster tessellation.

| Preset | Max gap before, mm | Max gap after, mm |
| --- | ---: | ---: |
| Norway spruce | 46.392 | 0 |
| Norway spruce, 14 mm detail floor | 618.560 | 0 |
| Silver birch | 178.773 | 0 |
| Oregon white oak | 53.837 | 0 |
| European beech | 104.727 | 0 |
| Telperion | 272.422 | 0 |
| Laurelin | 272.422 | 0 |
| Ordinary | 73.160 | 0 |

At full detail 42,197 of 44,208 spruce bases were outside on the baseline. All 44,640 on the fix were embedded. At 25 years the second test matches each bearing edge to an actual straight two-ring run at 0, 1.5 and 14 mm detail floors. Spruce has 14,232 full spans and 6,183 fork starts. The intermediate floor exposed 5.71 mm of socket shift before pinning bearing joints. All seven carried presets now have maximum axis error below 2e-15 m. Date palm uses the separate existing rosette attachment path and has no carried spray.

## Cost

Median microseconds for 11 native `mesh::drawn` builds, seed 101, optimized with JSON enabled. Triangle totals sum `mesh::build` CPU wood and finest indexed foliage times instance count. These are geometry costs, not GPU timings. Queue and compilation time excluded.

| Preset and age | Build µs before → after | Triangles before → after |
| --- | ---: | ---: |
| Spruce 8 | 1,314 → 1,287 | 737,346 → 742,992 |
| Spruce 25 | 30,085 → 30,391 | 26,696,034 → 26,634,610 |
| Birch 25 | 15,069 → 14,305 | 9,125,976 → 9,119,166 |
| Oak 25 | 13,062 → 12,200 | 2,439,376 → 2,424,974 |
| Palm 25 | 6,665 → 5,963 | 721,936 → 721,936 |

Straight joints increase the 25-year spruce's run count from 9,600 to 17,903 and its curve points from 35,182 to 37,302. For the shipped spruce the 14 mm floor keeps one straight run per primary shoot and the supporting structure. The age-eight coarse spruce has 150 runs and 261 sprays versus one run and 383 mostly unsupported sprays. The existing age-50 coarse crown extent, run share and prefix checks pass. No 1,024-tree capture.

## Detail transitions

Re-indexing the blade base into the peg broke the renderer's exact level endpoints. Each reduced shaft now starts on the shoot axis. Each broadleaf keeps one side of its real petiole, including both caps, as a separate connected component through all levels. This adds four triangles per reduced leaf, no triangles at full resolution. Rolling leaf clusters about the stem retains the light response without moving their bases. The unchanged renderer's preset morph endpoint and smooth bark resolution tests passed, including birch mean 3.9224/255 and p95 14.50/255. The renderer and Wasm binding changed only in documentation.

## Mature cross-check

A standalone repeat at 25 years checked only two-ring wood, which contains every support. All 1,610,640 full-detail spruce bases and 1,324,368 coarse spruce bases were inside. The worst centre clearance across the seven presets was 0.04151 mm on one silver birch terminal petiole after packing. Its indexed cap still intersected the twig by at least 0.147 mm, measured along the four radial edges from its centre. Every other sampled base centre was inside.

## Short shoots

At the supported 5 cm twig reach with zero fork probability, seed 101, age eight, the old allocator rejected every shoot at both detail floors on 22acd6c9f. The shared shootlet now shortens with reach and carries fewer needles at the same density. Merging short internodes at coarse detail initially admitted 154 sprays versus 54 at full detail. Retaining joints when the authored reach is below one primary step produced 54 sprays of 12 needles at both floors, with zero outside bases. The density and prefix checks cover the same boundary at 8, 25 and 50 years. The shipped spruce retains 144 needles per spray.


## Crown refinement

A single coarse support per bearer lost over 70% of the eight-year spruce sprays, so the reduced tree now retains each primary axis. Unthinned coarse counts are 261, 9,197 and 56,579 sprays at ages eight, 25 and 50, respectively, compared with 310, 11,185 and 70,584 at full detail. The thinned count divided by `source_prefix` must reproduce the exact eligible count for the same wood floor within 0.01 spray. Using exact size jitter before thinning fixes an off-by-one count at eight years. This tests the renderer's estimate against actual leaf counts without growing a second tree in production.

## Live streaming

MergeFoundry's browser could not obtain a WebGPU adapter. The Vulkan hardware runner (`npm run test:landscape` inside the 8 GB, four-thread queue) passed the 256-tree growth and motion check on 9c28aa6e6. All 10,120 annual steps ran. The check recorded 327 Hero uploads during growth, eight while moving, no page errors, 16.8 ms moving p95 and 467.7 MB peak reported GPU buffers. This checks streaming, separate from the matched geometry close-ups.

## Flowering boundary

On flowering Laurelin, seed 101 at age eight, a 20 mm floor admitted 48 bloom seats at 359 mm twig reach and none at 360 mm on 7a698446b. Both reaches retained 128 seats at full detail. Test the authored radius floor independently of joint retention, keeping only supporting wood below the floor.
