# What the present valley costs

28 Dec 2026, master `92cfa5f7b`. Exploratory measurements for the open landscape spec. No product, preset, shader, growth or rendering code changed. No review requested for evidence alone. No claim about 1,000 trees or a finished product.

## The visit

Production Vite landscape entry on loopback with release WebAssembly, empty gifts, headless Chromium Vulkan on the RTX 3080. Seven growth workers (eight logical cores exposed), default 256 trees, warm sun and live wind, 1920 × 1080 canvas below the 68 px header. No benchmark switch. The instrumentation observed the page’s own marks and successful draws, worker completions, large WebGPU allocations, buffer writes and queue completion. Timings start at navigation. Browser memory is Linux PSS summed by process across the dedicated headless browser including its graphics process. Device memory uses NVML for those processes. Both sampled about twice a second. MB and GB are decimal. The page's GPU estimate counts its own allocations, not all device memory.

**Still growing at 106.6 s**, when the last sample before the 110 s limit had 147 mature trees and year 46 of 68. The page had simulated 9,039 of 10,120 years, presented 8,872, applied 3,324 packs and taken 174 near meshes. The limit ended the run, so this is a lower bound. CPU load 11.66 → 21.53 on the exclusive card turn, GPU utilisation 3% → 33%. Timings provisional as the load exceeded 12.

- Local delivery and initialisation. Renderer Wasm 5.16 MB, request 49–74 ms, module ready at 89 ms. Growth started at 236 ms, the GPU was ready at 1.21 s, first tree at 1.37 s, ground plants at 1.44 s. Loopback is no network forecast.
- Growth and uploads overlap. Years 10, 20, 30 and 40 first appeared at 6.65, 20.30, 41.09 and 78.42 s. The main thread spent 3.72 s placing packs. All queue buffer writes including drawing totalled 5.22 GB and 4.28 s of CPU call time to that point. These times overlap and neither measures isolated PCIe transfer.
- Peaks before the stop were 1,814 MB browser and 2,223 MB card. At 106.6 s the renderer counted 1,868 MB. Live labelled WebGPU buffers then included 465 MB wood arena vertices and indices, 438 MB tessellated curve output, 238 MB curve points and segments, 50 MB curve work, 229 MB foliage placements and groups, 112 MB detail placements and groups, 85 MB leaf records and selected foliage. The material atlas alone was another 117 MB at its base level. These are allocations, including spare room, not the payload or a reconciliation of every driver allocation.
- A separate final-only trial presenting the arriving trees reached 241 mature at 101.6 s and 1,846 MiB (1.94 GB) on the renderer’s counter, then ran out of its turn. That specific run had no per-buffer instrumentation. The breakdown above is the normal visit at a similar size.

## The same trees grown off the card

A disposable probe ran the page’s own ForestGrowth in jump mode with its normal 25 m neighbourhoods and worker pool, with graphics disabled. It still simulated every year. On load 15.44 → 17.74, the last worker step arrived at 87.65 s. Growth, packing and writing 256 final packs to a local receiver took 90.67 s, including 9.48 s in the placement callback. Saving through the probe is extra work. This is not a pure simulation time. The probe retained the family and placement, original indices, tree age and every year's neighbour input for normal live near-detail requests.

| Closest trees | Radius m | Packed MB | gzip MB | Subset metadata gzip MB |
|---:|---:|---:|---:|---:|
| 8 | 17.7 | 6.22 | 4.81 | 0.10 |
| 16 | 42.4 | 17.41 | 13.58 | 0.21 |
| 32 | 66.0 | 36.77 | 28.76 | 0.39 |
| 64 | 110.4 | 106.83 | 84.05 | 0.81 |
| 128 | 161.6 | 201.81 | 157.18 | 1.51 |
| 256 | 391.5 | 479.71 | 372.59 | 2.59 |

Each pack compressed independently with gzip level 6, sorted by horizontal distance from (45, 69). The last metadata value is the actual test manifest, which included all trees even in the progressive test. Earlier rows price a subset of the same data. Reading the array lengths in all 256 packs and checking the end offsets accounted for 167 MB leaves, 129 MB groups, 116 MB curve points and segments, 41 MB wood mesh, 25 MB leaf elements and 2 MB wind and headers. Of 372.59 MB compressed, 130 spruces cost 241.86 MB, 37 birches 74.51, 68 beeches 45.62 and 21 oaks 10.60. A complete upfront transfer is too large.

## Camera protocol

The densest 20 m disc on a 1 m grid across the stand contained 11 trunks. Require 2 m clearance and break ties by greatest distance to the nearest trunk (8.22 m). Eye (45, 4.317056, 69), 1.6 m above terrain, heading 167°, aim (47.699413, 5.417056, 57.307559). Heading maximises the sum of inverse horizontal distances to trunks within 35 m in a 62° cone, searched by degree. It is a sparse stand even here.

The temporary loader restored the packs and worker histories, then let the normal page refine, upload and animate the near trees. The only resolution change to the page was raising its 1920 × 1080 pixel ceiling to allow true 2560 × 1440. The captured intervals are the page's non-skipped draw-to-draw animation timestamps as used in the landscape benchmark. They include missed frames and are neither pure GPU times nor display scan-out measurements.

### Frame intervals and memory

**Provisional, one lap per resolution.** Exclusive device turn, no other drawing job seen, but CPU load 46.00 → 44.31, well above the limit of 12. Device utilisation before launch and after closure was 3% → 45%. No page errors, console errors or failed requests. The camera ran 1440p first, then the same process resized to 1080p, so cache history differs. No resolution comparison or real-time claim follows from this run.

| Canvas and view | Drawn / skipped | Mean ms | Median ms | p95 ms | Max ms | Peak browser MB | Peak device MB | Engine peak MB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1920 × 1080 tour | 1232 / 321 | 21.10 | 16.7 | 33.4 | 66.7 | 1411 | 1960 | 1643 |
| 1920 × 1080 eye | 296 / 35 | 18.64 | 16.7 | 33.4 | 33.5 | 1094 | 1980 | 1655 |
| 2560 × 1440 tour | 1305 / 254 | 19.92 | 16.7 | 33.4 | 50.1 | 1431 | 2065 | 1705 |
| 2560 × 1440 eye | 216 / 115 | 25.54 | 33.2 | 33.4 | 50.0 | 1359 | 2070 | 1711 |

The 26 s tour starts at zero and ends on wrap. Each 5.5 s standing sample follows 4.5 s to bring in near trees. Both standing samples ended with 16 near trees, 20 mid and 41 far. Median recorded triangles were 26.51 M and 36.72 M at 1080p and 1440p. Across the entire process including the resize, peak device memory was 2,332 MB. At 1440p after the tour the large buffers included 521 MB of curve output, 205 MB curve inputs, 296 MB of placements and groups, 108 MB of detail placements and groups, 130 MB for records and selection and 41 MB of wood mesh. Saving packs avoids carrying interim growth allocations, but still misses 1.5 GB on the card.

### Restoring the stand

The uninterrupted local reload of all 256 at 1440p started the module at 0.22 s, had the GPU at 2.14 s and finished installing and compacting the packs at 11.56 s. Sequential loopback fetch, decompression and placement took 7.67 s of that, including 0.98 s inside addPackedTree. The 481 MB of buffer writes through the completion mark took 0.35 s inside the API, included in other work. A queue fence waited a further 63 ms. Seven near jobs were still outstanding at the next sample. This is an installation time, not time to full near detail or a remote network result.

The progressive probe paused for inspection after the nearest 8, 16, 32, 64, 128 and 256. Cumulative fetch, decompression and placement took 0.37, 0.64, 1.16, 2.59, 4.42 and 9.77 seconds respectively, excluding those pauses, terrain, manifest and initialisation. The last three views still had live refinement pending. At 16 the near trunks read, but new trees appear at 32 and 64. Even 128 misses the spruce skyline of 256. A distance cut here cannot hide all arrivals for a small first transfer. No exact minimum between 128 and 256 was tested. Load 23.31 → 45.60, device use 8% → 14%, no errors. All timings provisional.

### What a distant tree costs

Measured byte slices, **not decodable files**. Each of the 256 TPK1 v15 packs had three group levels and four twig levels. Read the array lengths in `forest/wire/packed.rs` order, check every end offset, retain only the final group level and compress each tree independently with gzip level 6. The crown arrays alone fall to 10.02 MB raw or 7.46 MB gzip. With all other arrays, headers and counts retained the payload is still 135.42 MB gzip. Retaining only the last twig level as well brings that to 115.10 MB gzip. Including each identical leaf element only once (four distinct elements) gives 102.81 MB before histories and any new framing. Non-twig curve points alone take 71.24 MB compressed. Dropping bytes would require valid indices, bounds and group ancestry and visual testing at the distance of use.

The grower can work from counts and keys. The renderer's worker format sends the result. After the ordinary points come a box and **16 bytes per twig**, two endpoints, motion attachment, width, radius and sky (`forest/curve_arena/twigs.rs`). All levels take 22.95 MB raw, 20.61 MB gzip. The coarsest takes 0.35 MB raw. The renderer still needs real wood at distance.

## What the views show

At 0 s bright haze merges the slope and separate crowns. At 8 s the evenly scattered rocks stand out across open grass. At 12.5 s the narrow strips of reeds and solitary oak flank an otherwise convincing reflection. At 17.5 s both banks run uninterrupted to the horizon. At 23 s the path and water read like parallel lines across a lawn. At 26 s the mountains take over, facing back the opposite way from the opening. The four directions at eye height expose unbroken hills, large folded ground leaves, dustings of yellow on green, sparse triangular grass and smooth rocks. The photographed references show an overhead roof of interlocking crowns, dark near bark against small gaps, roots crossing stone, patchy moss and litter. See Hainich canopy (`Alte.Buche.Weltnaturerbe.Hainich.B.jpg`), Hainich roots (`Freigespuelte.BuchenwurzelnWeltnaturerbe.Hainich.jpg`) and Ehrenbach backlight (`Beech_forest,_Ehrenbach,_foliage_against_sun.jpg`).

The most promising light test used eye height at x 32.2, z 70.3, heading 151°, looking 2.2 m up over 12 m. Sun azimuth 136°, elevation 13°, linear RGB (5.3, 3.8, 2.24), fog 0.35, height 62, anisotropy 0.69, haze 260, glow 0.24, zenith (0.055, 0.12, 0.22), horizon (0.34, 0.42, 0.5). The second put the eye at x 33.7, z 59.1, heading 335°, up 2 m, sun 316°, fog 0.31. The visible disc and broad wedge compete with the place. Wind and near streaming continued during these probes, so individual leaves and refinement differ. No shader change. The existing [scattering measurement](../shadowed-volumetric-sunbeams-and-multi-mip-kawase-bloom/RESULT.md) was 0.388 ms at 1080p with four samples. A pixel-count estimate of 0.69 ms at 1440p is not a measurement of this scene.

## A smaller stand on the bend

A disposable browser study grew 51 beeches, 11 birches and two oaks aged 14–89 on two banks. The first 15 trees border the route. A seeded draw placed another 37 across three bands following the creek and 12 younger trees in gaps, excluding the route. Seeds 83000–83063, up to eight neighbours within 25 m per tree, 3,317 annual steps. Five workers grew and saved the stand in about 21 s under contention. The trial kept the original floor and approximated the foot of each trunk from eight terrain samples. It does not establish root contact.

From (35.559, 65) the first 12 trees are within 10 m, the next 13 within 20 m and the last 39 within 54 m. The full packs total 68.93 MB raw, 53.79 MB gzip. With all headers, elements, wind, non-twig curves, coarsest twig and crown levels and far wood the estimate is 14.87 MB gzip. Replace the nearest 12 such payloads (2.63 MB) with full ones (7.56 MB), add 1.55 MB metadata and 2.75 MB for the page. That suggests **24.1 MB** before any extra framing or detail. At 16 full it becomes 26.9 MB. Distance by itself cannot decide what needs full detail.

A second estimate kept just the existing static far wood mesh, coarsest crown, bounds, wind, element and associated headers, omitting all curve arrays and twig levels. For 64 trees that is 5.44 MB gzip, 5.25 MB sharing identical elements. For the original 256 it is 41.25 MB or 28.94 MB sharing elements. The mesh already includes the far twig shading where applicable (`forest/tree/packed.rs`). Check whether that representation actually draws at the required scale before using it. **None of these slices is a validated pack.** The proposal is to keep the shared worker format and its checks, measure the current engine’s levels in the main view, sun maps and water first, then test promotion on real asynchronous arrivals. No alternative format or loader has shipped.

The 64-tree camera probe used 2560 × 1440 and the existing renderer on the same master. CPU load 14.93 → 11.74. First module 140 ms, GPU 1.66 s, placement complete at 4.33 s including 1.47 s sequential loopback reads of uncompressed packs and placement (0.32 s in addPackedTree). A further 23 ms for the queue. Five jobs were still in flight when loading ended. The camera pass peaked at 974 MB PSS and 1,310 MB device. It presented 16 near meshes but reported pending refinement at every stop. This is provisional evidence on a small stand.

The eye is 1.6 m above the ground. The three sunward views are at (35.56, 65), (33.53, 59) and (30.66, 57), looking at 186°, 201° and 210°, sun azimuth 202°, fog 0.32. The second three at (29.76, 51.6), (36.06, 57) and (34.73, 63) look up the bank into shade at 174°, 140° and 175°, sun 185°, fog 0.24. Sun height 13°, fog height 50, other colours and haze from the first light study. The crowns meet, the sun lights the water and the uphill line still enters low branches. The opposite bank looks planted in a row. The floor plants are still angular and repeated. No conclusion about stability follows from these stills.

## What moves under the beeches

28 Dec 2026. The open spec’s R9 added a second study. The first test isolates the near shadow angle. It does not settle R9.

The camera moved from (30.6561, 3.23891, 57) towards negative x at 0.145 m/s and positive z at 0.083716 m/s, translating its aim by the same amount. Heading 210°, rise 0.4 m over 12 m. 48 poses at 24 Hz, the 64 engine-grown trees above, at 1280 × 720 and 2560 × 1440. Wind strength zero with a stopped clock, then strength 0.44 with the spatial field on. Before each pass, 24 draws at the first pose. Wind advanced at 24 Hz starting one second before the windy pass. Each request to the page's real near-wind worker settled before drawing. Stopped the page clock after the asynchronous detail arrivals put 16 trees in the near tier with no in-flight worker jobs or new requests. For each pose, took the next successful draw straight from the WebGPU canvas via copyTextureToBuffer, before video coding. The last nine high-resolution windy frames followed a replay of the previous poses after the first device turn ended. The other checks are uninterrupted.

R, G and B are display codes from the RGBA8 canvas. Luma Y = 0.2126 R + 0.7152 G + 0.0722 B. The reference averages each matching 2 × 2 block of the original higher-resolution run. Δ is the signed change in Y at the same pixel between two draws. The first two figures in a cell below are mean |Δ| on the page and reference, the third is mean |Δ − Δref|, over all pixels and 47 intervals. The last column in each condition uses that same reference against the fixed-angle study. The boxes are visual regions, not individual object masks. Left, top inclusive, right, bottom exclusive.

| Area | x, y, right, bottom | Wind off | Fixed error | Wind on | Fixed error |
|---|---|---|---:|---|---:|
| Near canopy | 435, 30, 850, 236 | 14.21 / 11.03 / 12.02 | 12.03 | 17.59 / 14.59 / 14.62 | 14.58 |
| Far-bank birch | 100, 50, 360, 295 | 8.85 / 7.18 / 11.33 | 11.32 | 9.50 / 7.83 / 11.99 | 11.98 |
| Creek reflection | 55, 580, 375, 665 | 6.46 / 6.23 / 10.50 | 10.50 | 6.35 / 6.15 / 9.76 | 9.74 |
| Reeds | 30, 472, 284, 535 | 8.97 / 6.95 / 6.68 | 6.67 | 9.15 / 7.23 / 6.70 | 6.70 |
| Near grass | 610, 615, 880, 708 | 11.32 / 10.81 / 3.89 | 3.74 | 11.11 / 10.54 / 3.96 | 3.88 |
| Opposite slope | 12, 385, 178, 442 | 3.63 / 2.57 / 3.60 | 3.60 | 3.61 / 2.59 / 3.57 | 3.57 |
| Haze | 580, 324, 724, 387 | 0.71 / 0.59 / 0.95 | 0.95 | 0.87 / 0.77 / 1.19 | 1.20 |
| Shade | 1110, 560, 1250, 690 | 2.41 / 2.38 / 0.62 | 0.63 | 2.43 / 2.39 / 0.75 | 0.75 |
| Whole | 0, 0, 1280, 720 | 7.22 / 5.93 / 6.56 | 6.56 | 7.91 / 6.63 / 7.13 | 7.12 |

The near foliage, the birches and the moving reflections diverge most. The projected group split depends on pixel scale (`forest_foliage_select.wgsl`). The first draw has 16.80 M triangles at 720p and 22.86 M at 1440p. Different visible geometry and the half-resolution mirror can shift the same motion across adjacent pixels. The values include those shifts. This camera sees 16 near trees and 19 mid trees at the start. The distant bank is a visual layer, with no tree in the renderer's Far tier and no needle-bearing tree here. Do not extrapolate the figures to them.

### The dotted penumbra

A second camera passes through the shade at (35.559, 3.43, 65) with heading 186° and rise 1.8 m, same displacement and timing, still air. In the three near shadow kernels alone, the browser experiment replaced the screen-dependent angle with the main map's existing 0.37 radians, keeping the six blocker taps and eight comparisons. Verified interception of wood, foliage, terrain and undergrowth. The scattering jitter stayed intact.

For each picture at 720p, compare each pixel with the mean of its four immediate neighbours, omitting a one-pixel rim. Mean absolute difference across 47 pictures at (30, 645)–(190, 720) fell from 7.26 to 4.00. At (300, 140)–(460, 215) it fell from 7.94 to 6.70. Whole-view mean frame change was almost identical at 6.013 and 6.010. The former pattern was visible on the leaves and ground at 1440p and disappeared in the same crops with the fixed angle. This addresses the dots. Other movement errors remain.

At 1440p in the shade, 47 draws each with a queue fence, no pixel transfer in the timed intervals, took median 35.2 ms before and 31.6 ms with a fixed angle (p95 39.2 and 33.7). Both were single passes in order on a shared host. These provisional times include CPU and queue latency. They cannot establish a sustained speed gain, a frame budget or an isolated shadow cost.

The shared forest shadow function now uses the existing eight comparisons at 0.37 radians for soil, undergrowth and trees. Both the broad and the near cascade retain their original receiver offsets, including the smaller offsets on ground facing the light. The main Studio map was already at 0.37. Tree shading still accepts the screen argument at its call boundary so the independent foliage work can proceed without changing its callers.

The uneven dark patches in the fixed-angle trial were on the broad ground-plant leaves. No equivalent staircase stood out on the soil or trunks. The angle alone kept the soft edge without adding taps. A straight-edge calculation with known blocker distance, sampling 180 directions in eighth-texel steps, gave median 10–90% widths of 1.75, 4.25 and 8.69 texels at radii 1, 3 and 6. It did not exercise the blocker search. Per the host decision, retain the eight taps and judge the floor again with the intended undergrowth.

The generation limit guard passed (two checks), as did compile size and shader parsing and validation (three checks). The release renderer WebAssembly build succeeded.

### How much is leaf selection?

On the same move at `cd3d93298`, the 96 uncompressed 720p pictures matched the fixed-angle experiment byte for byte. Intercepting WebGPU pipeline creation confirmed four samples on the main foliage depth and colour passes and one on the reflection. Held the 720p starting pose and viewport for detail selection with `setLodFrozen` and moved the draw camera as before. Repeated from the same 720p selection with the canvas resized to 1440p. Read the GPU cursor and sorted the compacted 24-byte draw records by tree and node ID. All 293,492 records matched, including morph factors, at the first and last poses of both resolutions with wind on and off. At the start the entire scene still differed by 38,604 triangles out of 16.80 million. These are image regions, so the remainder includes other geometry, shading and postprocessing as well as leaf sampling.

Read all records on each of 48 live-selection draws in still air. Mean 291,498 visible entries including 171,117 individual leaves. On average 31.1 entries arrived and 112.1 disappeared per step, of which 16.6 and 83.0 were individual leaves. Total turnover 0.049%, maximum 0.061%. No incoming node replaced a departing direct parent or vice versa. Motion was almost exactly across the line of sight and depth hardly changed. These counts include frustum crossings. A walk towards the trees can cross other detail thresholds.

Against the same held 1440p reference, holding the groups at 720p reduced the error by just 0.07 in the canopy and 0.05 in the birches in still air. At the largest turnover, step 15, mean |Δlive − Δheld| was 0.27 and 1.66 against means of 0.34 and 2.39. The largest such differences came at steps 37 and 47. No region-wide pop at maximum turnover. A local 8 × 8 block reached 40.76 in the canopy and 15.43 in the birches, so the means do not exclude local flashes. The two captures agree at pose zero. The birches diverge gradually to a mean absolute image difference of 2.43 by the end.

The mask probe replaced only the forest foliage module’s `leaf_samples` with a threshold at alpha 0.5, taking either zero or all four samples. This changes coverage in depth and colour. The one-sample path in the same module also shares this function, so this probe does not isolate the mirror. The same endpoint check on its held groups also passed. Columns are mean |Δ − Δref|. The first uses the old double-size reference with its own finer selection. The middle three all use the same double-size reference with held groups and normal masks. The last uses the threshold at both sizes.

| Region | Original reference | Live | Held | Held cutout | Cutout reference |
|---|---:|---:|---:|---:|---:|
| Canopy, still air | 12.03 | 8.87 | 8.80 | 8.57 | 8.37 |
| Birch, still air | 11.32 | 8.65 | 8.60 | 8.37 | 8.33 |
| Canopy, wind | 14.58 | 8.87 | 8.73 | 8.55 | 8.32 |
| Birch, wind | 11.98 | 8.83 | 8.79 | 8.56 | 8.51 |

About three quarters of the still-air error remains with the same leaves. The differences between columns are changes to a mean absolute error, not additive shares. A binary cut improves that measure by about 2.5% against the common reference. It changes coverage and does not address most of the error. Leave the masks alone.

The compiled shade test also matched all 48 fixed-angle 720p pictures and the 1440p still byte for byte. The repeat 47 fenced draws took 35.2 ms median and 41.4 ms p95 on a loaded host. A gain in speed is unproven.

### An optimistic test for smoothing

With the same held selection, drew four 720p pictures at each pose and wind time. Shifted the main projection by each pair of ±0.25 pixel offsets and adjusted the forward ray. Left the shadow cameras and selection alone. Averaged either the first and last diagonal offsets or all four in RGBA8 display values, rounding to nearest. Used the same unshifted held 1440p reference. Every cell below uses mean |Δ − Δref| except the first still, which uses mean |Y − Yref|.

| Region | One draw | Two | Four | First still, one → four |
|---|---:|---:|---:|---:|
| Canopy, still air | 8.80 | 7.76 | 5.82 | 6.77 → 5.11 |
| Birch, still air | 8.60 | 6.88 | 5.33 | 7.11 → 5.21 |
| Canopy, wind | 8.73 | 7.75 | 6.03 | 6.55 → 5.02 |
| Birch, wind | 8.79 | 7.15 | 5.52 | 7.18 → 5.29 |

Four draws lowered the still-air movement error by 34% and 38%. Pixel changes missing the reference by over 32 levels fell from 6.48% to 2.15% and from 3.99% to 0.38%. The first still lost some contrast. Standard deviations of Y were 51.3 against 53.0 in the canopy and 31.4 against 32.8 in the birches. This test uses current samples only, with no reprojection, occlusion changes between samples or history rejection. It measures neither live temporal quality nor its cost.

These observations are for a small, settled stand. The landscape currently limits its canvas to 1920 × 1080 pixels by area. At full screen this implies a 1.33× enlargement at 2560 × 1440 and about 1.55× at 3440 × 1440. This test did not measure those presentation sizes or changes in the most recent tree generation work. The one-sample mirror, other species, motion towards the trees, streaming, sustained performance and a final native-resolution comparison remain open.

## Where the bend spends a draw

28 Dec 2026, 14:29:01–14:29:35 UTC. Release browser renderer with fixed near-shadow angle, same 64-tree test bend, 16 detailed trees, no requests waiting in any measured draw. This is the earlier growth law. One exclusive card turn, CPU load 102.16 → 102.58. Wind on at 0.44. At each size in table order, 24 warm-up draws with the camera still, then 48 draws along the same 33 cm movement, wind clock 1.00 to 2.96 seconds. WebGPU timestamp pairs on every compute and render pass. The span runs from first begin to last end. It includes gaps between passes. The seven glow passes are summed. The wide shadow was already cached. Curve tessellation ran on 47 poses, with its zero included in the mean.

| Mean ms unless marked | 2226 × 932 | 3440 × 1440 | 2560 × 1440 | 1920 × 1080 |
|---|---:|---:|---:|---:|
| Wind grid | 0.008 | 0.008 | 0.008 | 0.007 |
| Mid wind | 0.124 | 0.124 | 0.120 | 0.120 |
| Selection and packing | 0.939 | 1.003 | 0.925 | 0.880 |
| Wood curve tessellation | 1.546 | 1.712 | 1.486 | 1.407 |
| Near shadow | 1.158 | 1.089 | 1.137 | 1.132 |
| Reflection | 0.600 | 0.508 | 0.624 | 0.576 |
| Opaque depth | 0.391 | 0.609 | 0.439 | 0.324 |
| Screen-space occlusion | 0.138 | 0.333 | 0.218 | 0.149 |
| Leaf depth | 4.629 | 6.482 | 5.021 | 3.856 |
| Main lighting | 6.936 | 10.480 | 8.190 | 6.142 |
| Sunbeam march | 0.142 | 0.302 | 0.232 | 0.123 |
| Bilateral sunlight | 0.254 | 0.575 | 0.429 | 0.267 |
| Glow chain | 0.060 | 0.091 | 0.083 | 0.057 |
| Composite | 0.263 | 0.632 | 0.466 | 0.251 |
| Gaps | 0.808 | 0.940 | 0.828 | 0.792 |
| GPU span | 17.997 | 24.888 | 20.204 | 16.081 |
| GPU span p95 | 18.454 | 25.441 | 20.791 | 16.700 |
| CPU draw call, loaded | 5.271 | 4.427 | 4.117 | 3.644 |
| Through fence, loaded | 36.648 | 42.235 | 36.044 | 30.131 |
| Mean triangles, millions | 23.764 | 29.389 | 22.632 | 19.635 |
| Peak renderer allocation, MB | 608 | 834 | 757 | 656 |

The last four rows give context only. The CPU call overlaps device work. Neither the span nor the fence measures delivered frame intervals. The renderer allocation omits driver overhead. Changing canvas size also changes detail selection.

The two largest passes together occupy 64–68% of the wide spans. Main lighting includes sky, leaves, wood, terrain and ground plants. The leaf depth prepass tests actual four-sample silhouettes before expensive lighting. Cutting it would move work into the lit pass. The existing selector already culls against the frustum with wind padding. A tighter proven bound and deferring the shape atlas fetch for empty samples are candidates for measurement. No speedup has been demonstrated. Keep the creek reflection, the light march and its bilateral reconstruction for now.

## Camera motion from depth, first experiment

Same 48 still-air poses. For the controls, fix the group choice at 1280 × 720 and also draw those groups at 2560 × 1440. Average each square of four reference pixels in display values. For the test, offset the main projection and ray directions in an eight-frame cycle of eighth-pixel offsets. Resolve the linear scene before bloom to a new RGBA16F image. Store nearest depth in R32F. Use this to reproject through the preceding view, reject depth disagreements above 2% or 4 cm (whichever is greater), clamp luminance and chroma to a 3 × 3 neighbourhood and weight history at 84% on ordinary pixels and 55% across mixed depths. Grade that image through the usual display curve. This differs from the original, which grades individual samples before resolving. An extra copy of the original composite was left in the disposable probe. No timing conclusion.

All 48 control and candidate poses agreed in triangles and foliage instance count, with 16 detailed trees and 293,492 foliage instances each. Under freeze the control reported one wanted detail request, the test none. Equal counts alone do not prove equal selection. The still is after 24 warmups at the opening pose, not a cut. The contrast is the mean absolute difference from the four adjacent pixels over all poses. For bark track the darkest 27-wide strip across the trunk in the reference and take its inner 21 pixels in each image, y = 299 to 466.

| Region | Mean movement error | Error >32, % | Still error | Contrast | Reference contrast |
|---|---:|---:|---:|---:|---:|
| Near canopy | 8.65 → 9.59 | 6.26 → 7.33 | 6.63 → 9.21 | 13.58 → 7.01 | 12.12 |
| Birch | 8.58 → 6.87 | 3.96 → 1.63 | 7.09 → 8.17 | 13.37 → 7.29 | 11.51 |
| Trunk | 0.47 → 0.69 | 0 → 0 | 0.56 → 0.70 | 0.63 → 0.36 | 0.97 |
| Grass | 2.58 → 5.04 | 0.17 → 1.04 | 1.62 → 2.58 | 5.08 → 3.41 | 4.74 |

In 41,258 near canopy pixels that reached Y > 158 after rising by over 45, mean positive dark deficit against the reference went from 3.70 to 4.34. On the 34,592 still bright a frame later it went from 1.79 to 3.64. This is a proxy for trails. Reject this filter. The first still shows softer edges, motion gets worse in the near canopy and grass, and the birch improvement costs fine detail.

## Clearing the view

A separate off-card study shifted the 16 far-bank trees into staggered groups. Sample the 12 straight links between viewing stations every 10 cm or less, 380 positions with eyes 1.6 m over the terrain. For the 12 stems within 5.5 m of this line, check where substantial side runs start. Count a run reaching 0.5 m horizontally from the base at radius at least 20 mm. Exclude trunks and surface roots. This is a placement study, with no change to the growth law.

Two young trees had substantial branches still below the eye 0.5 m out, and another two had low attachments. At places 62 and 63, changing seeds 83062 and 83063 at ages 16 and 20 to seeds 85062 and 85063 at 36 and 41 put one branch within 40 cm of the camera. Seeds 86062 and 86063 at 61 and 53 raised the first attachments to 3.66 and 3.62 m. The nearby tree at place 5 also changed as the neighbours grew. Place 58 remained low at 1.36 m. A third change to seed 86058 at 48 made it worse at 1.19 m. Keep the second pair as candidates, then repeat the test when growth changes land. These are chord distances to packed, windless wood, excluding fine twigs. They do not establish clearance for a curved route or judge final looks.

A fourth placement test kept the second pair, grew position 58 with seed 87058 at 64 and position 5 with seed 87005 at 75. The latter cleared 2.66 m, but position 58 still had a substantial side run starting 0.94 m up. Neither an older age nor this set of seeds assures a higher attachment. Defer the final choice until the growth update.

## Can fewer samples pay for camera history?

28 Dec 2026. Browser experiment at the same fixed-angle revision as the control (`cd3d93298`). The test asked the stock renderer for one sample through `ForestRenderer::with_samples` in a disposable build. The WebGPU texture creation rules for sampleCount allow only one or four. The one-sample branch uses the renderer's own per-leaf threshold and the same history filter as above, now with a single depth value. The two Rust guards passed in the isolated checkout. These are experiments only.

Wait for no outstanding detail requests and 16 detailed trees before freezing the opening 720p foliage choice. The four-sample control then reproduced every byte of the earlier 48 frames, confirming that the outstanding request did not influence these control pictures. Every trial drew 293,492 foliage instances and used the same camera in still air, 24 warmup draws, then history cleared on frame zero. Compare all four against the same 1440p reference reduced to 720p. The larger inputs change wood tessellation slightly. Browser PSS and card memory are peaks sampled during the visits including readback. The one-sample probe retained an extra RGBA8 display target for the readback, 3.69 MB at 720p. Each run used its own browser.

| Samples and input | Near canopy mean / >32 | Birch mean / >32 | First still canopy / birch | Trunk contrast | Grass mean / >32 | Browser / card MB |
|---|---:|---:|---:|---:|---:|---:|
| 4, 1280 × 720, no history | 8.65 / 6.26% | 8.58 / 3.96% | 6.63 / 7.09 | 0.63 | 2.58 / 0.17% | 883 / 674 |
| 1, 1280 × 720 | 12.37 / 11.20% | 12.59 / 11.24% | 11.31 / 12.48 | 0.36 | 5.97 / 2.43% | 868 / 637 |
| 1, 1568 × 882 | 11.12 / 9.71% | 11.18 / 9.15% | 10.27 / 11.45 | 0.43 | 5.36 / 1.92% | 977 / 678 |
| 1, 1810 × 1018 | 10.52 / 9.03% | 10.47 / 8.04% | 9.55 / 10.91 | 0.46 | 5.02 / 1.67% | 859 / 687 |

All three lose detail on moving bark. Large errors in the reeds rise from 1.10% to 8.10%, 5.96% and 4.56%. The dark deficit one step after a canopy gap opens goes from 1.79 to 5.31, 4.33 and 3.60. Fine branches and the grass step visibly in the first stills. The water changes more quietly at the expense of detail. Reject all three combinations for this stand.

The actual WebGPU textures confirmed 88 bytes per input pixel across HDR picture and samples, both depth targets and canvas multisample colour, versus 16 bytes at one sample. The 72-byte difference at 2226 × 932 would finance the 24 bytes per display pixel of camera history at 3440 × 1440, with 30.5 MB left for other uses. At 1920 × 1080 to 2560 × 1440 that difference would be 60.8 MB. These are attachment sizes, not measured savings in a running browser. No visual or timing conclusion at those display sizes follows from the 720p test.

## Which pixels jump?

The host decided to retain four samples and abandon camera history on this evidence. Removed the disposable history code. No following experiment reuses an earlier frame. The planned continuous timing repeat of the rejected filter was cancelled before drawing.

Each of three isolated browser shader changes had its **own** 48-pose pair of still-air images at 720p and 1440p, with the 720p group choice held. Every step had 16 detailed trees, 293,492 foliage instances and no unfilled requests. Compare the error in the change in brightness to the reduced reference as above. Cleared is the fraction of the original errors over 32 that are no longer over 32. New is the share of **all** pixels that newly exceed 32. This separates removing an error from creating a different one.

| Trial | Canopy mean / >32 | Cleared / new | Birch mean / >32 | Cleared / new |
|---|---:|---:|---:|---:|
| Control | 8.65 / 6.26% | — | 8.58 / 3.96% | — |
| No leaf reflections | 8.68 / 6.31% | 0.9% / 0.10% | 8.64 / 4.03% | 1.4% / 0.12% |
| No direct shadow on leaves | 9.58 / 8.74% | 27.0% / 4.17% | 10.60 / 7.25% | 24.6% / 4.26% |
| Flat sky | 8.19 / 5.54% | 22.7% / 0.70% | 8.05 / 3.23% | 26.0% / 0.29% |

- Removing cuticle glints, sheen and the reflected environment, returning that energy to diffuse light and transmission, barely changes the first picture. It has negligible effect on the jumps.
- Giving leaves the full direct sun colour bypasses the shadow map, contact shadow and within-tree light term. Ambient shading, the shadowed ground and the air march remain. The foliage washes out and jumps more. This test also raises mean leaf brightness, so it cannot isolate moving shadow edges from changes in silhouette contrast.
- Replacing the rendered sky and its distant ridge by a constant linear grey of 0.125 leaves the lighting environment intact. Sky gaps darken. The error over 32 falls by 12% and 19% relative to control. The sky change alters luminance by over eight levels at either pose in either size for 49% of large canopy errors and 39% in the birches. Such pixels touch a sky contribution, which alone does not establish the cause of a jump.

62% of the original large canopy errors and 58% in the birches stay above 32 through **all three** tests. No lighting change tested here fixes most of the jumps. The variants change overlapping contributions, so their shares cannot be added.

## More pixels with the four samples kept

Same 48 poses in still air. No history. Use the same 720p group choice at every size and the same 1440p reference. For each output pixel integrate the overlapping input pixels in proportion to overlap area in both axes, using display brightness. The 1432 × 806 aspect ratio differs from 16:9 by 0.06%. The other sizes match 16:9. The still column is the opening view. The last row averages four 720p draws at the same four offsets as the earlier test, now using the repeated control. The earlier ideal comparison was 2.15% and 0.38% over 32 respectively.

| Input | Near canopy mean / >32 | Birch mean / >32 | First still canopy / birch | Grass mean / >32 | Reeds mean / >32 |
|---|---:|---:|---:|---:|---:|
| 1280 × 720 | 8.65 / 6.26% | 8.58 / 3.96% | 6.63 / 7.09 | 2.58 / 0.17% | 6.16 / 1.10% |
| 1432 × 806 | 8.09 / 4.88% | 7.12 / 1.57% | 6.88 / 7.96 | 3.60 / 0.33% | 7.04 / 0.79% |
| 1568 × 882 | 7.19 / 3.80% | 6.44 / 1.08% | 5.97 / 6.22 | 3.01 / 0.16% | 5.52 / 0.27% |
| Four offsets | 5.74 / 2.09% | 5.32 / 0.38% | 4.96 / 5.18 | 2.26 / 0.03% | 5.48 / 0.25% |

The three-second comparison used 72 poses at 24 per second. The first 48 unshifted frames repeated the original control byte for byte. H.264 CRF 7 inspection copies were verified to load and play together, 1280 × 720 each. Numbers above use uncompressed readings. The four-offset result costs four renders per output picture and has no live timing claim.

In a separate continuous run in the same device turn, read back only timestamp pairs until all sizes were done. 24 warmup draws at each size, 48 measured with no pixel readback or file transfer between draws. The control ran first and last. Each draw reported 16 detailed trees and no requests waiting. The near shadow was drawn on 47 of 48 poses. The 21 GPU clock samples during these passes were all 1965 MHz. Device utilisation 17% before and 26% after the timing and image pair. CPU load 20.45 → 21.22. Provisional, 28 Dec 2026 at 15:31 UTC.

| Input | GPU mean ms | Median | p95 | Max | Leaf depth mean | Main lighting mean |
|---|---:|---:|---:|---:|---:|---:|
| 1280 × 720 | 10.36 | 10.12 | 11.85 | 12.25 | 2.61 | 4.32 |
| 1432 × 806 | 10.85 | 10.46 | 12.54 | 13.26 | 2.66 | 4.49 |
| 1568 × 882 | 11.22 | 10.76 | 12.86 | 13.47 | 2.67 | 4.73 |
| 1280 × 720 again | 10.30 | 10.11 | 11.82 | 12.30 | 2.59 | 4.29 |

The 1.5× pixel option reduced large canopy errors by 39% and birch errors by 73%, for about 0.9 ms extra **at this size**. It still increases mean grass error. This pass excludes the cost of the downscale. Real browser presentation may use a different filter. Neither this small settled scene nor the device spans establish a live frame budget with moving leaves and dynamic detail at the intended size.

## Light through the far bank

28 Dec 2026, 15:32:39–15:33:18 UTC. Still on the earlier growth law. Move 16 of the 64 trees to irregular groups aged 27–74 across the water and up the opposite slope. Regrow the stand from seed with updated neighbours, 3,366 annual steps. Twelve of the moved centres fall in the 62° view across the creek, about 29–63 m away. At the fork and creek, eyes 1.6 m up, wind off and time zero, 1920 × 1080 with four samples. All 16 pictures had 16 detailed trees and no waiting requests.

| Azimuth | Elevation | Fog | Anisotropy | Haze distance m |
|---:|---:|---:|---:|---:|
| 202° | 13° | 0.32 | 0.69 | 260 |
| 202° | 17° | 0.49 | 0.69 | 180 |
| 220° | 21° | 0.65 | 0.60 | 190 |
| 190° | 24° | 0.52 | 0.66 | 164 |

The first row uses the original bend colours. The other three use sun (7.4, 5.65, 3.8), horizon (0.53, 0.62, 0.73), zenith (0.13, 0.235, 0.36) and glow 0.11. Fog height 50 throughout. Each pair first draws the existing veil, then omits the final squared visibility factor on the direct scattering term in the browser. Both retain the same 24 shadow samples along the ray. Earlier 2560 × 1440 timings on the original bank gave 0.232 ms for the march and 0.429 ms for its bilateral filter. No timing of the change itself.

The 13° creek with the second treatment gives a thin beam across the near trunk and a small glint on water. At the fork 17° opens up the shade. At 21° the existing beam is already strong and the change washes out the water. Faint speckling shows near the bright water. At 24° the crown catches light but the floor is still dark. Varying colours and haze together means these views compare complete settings. No single elevation explains the difference. The opposite bank now has depth, though the bare slope beyond the bend still shows. Low forks, angular glossy ground plants and large even patches of green still break the illusion.

The host retained four samples and ended the camera history experiment. The experimental renderer was removed. These light and sampling studies change no shipped code. Review skipped for evidence alone. The final stand, near tree choices, planted floor, moving light and quiet-machine measurements remain open.

## The resolution policy and the display samples

28 Dec 2026, based on `de1b73742`. The desktop landscape starts at the earlier pixel count. While the camera is still, after growth and detail uploads, measure a successful frame through an asynchronous WebGPU queue completion every 250 ms. At the 90th percentile of 20 such samples, step down once if over 16.67 ms. Step up once only if scaling that time by the next ratio of pixel counts would still fit. Each step keeps four samples. The window starts again after camera movement or canvas resizing. Phones, benchmark runs and browsers with no readable queue keep their earlier size. A frame through queue completion includes time waiting behind earlier work and excludes presentation. Studio and Landscape share canvas sizing. Studio keeps its earlier device pixel ratio limit.

The browser offset control translates the projection and adjusts the ray through the image plane. Frame and light selection stay at the same pose. The shader and growth-limit guards passed. A Rust test compares the whole uniform buffer byte for byte at zero including signed zeros and checks the offsets of the projection and rays. Browser-side tests covered resizing, interruption, stepping, delayed queue completion, channel order, row padding, restoration on a missed draw and averaging. A white sample among three black samples gives display code 137. The focused TypeScript tests passed (17) and the type check passed after building both Studio bindings.

The browser canvas exposes the graded, resolved sRGB picture. `hdr_post.wgsl` grades each sample before the ordinary hardware resolve. `tests/browser/forest-capture.mjs` similarly decodes each picture to linear display light, averages the four and encodes once. It cannot recover ungraded HDR radiance. An offset of NaN was refused. The zero-offset first picture repeated byte for byte after four shifted draws.

### Across the water

15:54 UTC. Repeated the 48 positions, wind off, on the 64-tree staggered bank with the new scattering formula and the same group selection across the two sizes. The 720p control and four-draw average used the same 1440p reference reduced by the mean of each two-by-two square of display values. Same canopy and birch boxes as above, now with different trees on the far bank. For the dark reflection use (48, 592) to (378, 663), for the glint (670, 485) to (783, 544), right and bottom excluded. Test each pose after the first against its predecessor. Light changes here are movement errors against the reference, not a measure of absolute brightness.

| Area | One draw mean / >32 | Four draws, mirror fixed mean / >32 |
|---|---:|---:|
| Near canopy | 7.80 / 5.025% | 5.55 / 1.984% |
| Birch region | 2.87 / 0.254% | 1.82 / 0.004% |
| Dark water | 4.58 / 1.005% | 4.54 / 0.994% |
| Bright glint | 0.40 / 0.0003% | 0.38 / 0% |

For the 1,205,304 canopy samples with reference brightness above 158, reference mean Y was 183.73, control 184.30 and average 183.46. This includes sunlit leaves. It is a brightness check, not a segmentation of sky. Mean Y over the glint box was 192.78 in the reference and 210.52 in the average. The glint holds in motion but differs in absolute brightness by resolution. The unshifted mirror retained almost all the large movement errors in dark reflected branches.

Three native drawing tests passed in the same exclusive device turn, covering asynchronous forest submission with fog, the repeatability of a lone view with and without fog and thin edges within fog. No speed measurement from this turn.

16:04 UTC. Shift the half-size reflection as well, by the same fraction of its own texel and with the vertical sign reversed to match the water lookup. The 48 control measurements repeated, as did the unshifted opening PNG byte for byte. Dark-water errors fell to **3.59 / 0.329%**, glint to 0.35 / 0%, canopy and birch unchanged. Keep the mirror offset. It applies only to shifted draws. Both Rust guards and the zero-displacement test passed after this change. The light, water and sky tests precede the new growth law and do not establish stability on a final walk.

### A single beech in the same air

On the same browser build, compare the original shadow multiplier restored at shader creation with the corrected formula. European beech, seed 83003 at 42, 1920 × 1080, sun at azimuth 183° and elevation 13°, anisotropy 0.69, wind and presentation clock held at zero. Camera (0, 2.751, 20.961) towards (0, 6.550, 0). The clear views were identical PNG files. At fog 0.32 the new picture was brighter by 11.28 display codes per colour channel on average and 54 at the 99th percentile. The crown admits visibly more light and has less contrast against sky. This change is substantial at this backlit angle. The first isolated browser served the page through a synthetic navigation and reported development reload socket errors after the drawings.

### Live page, second check

28 Dec 2026, 16:07–16:09 UTC, six logical processors. Repeated the single-tree comparison with HTML served at the development server's own origin. All four pictures matched byte for byte. No console errors. Then visited the ordinary 64-tree landscape (1280 × 900 including the header), selected the creek, paused for 13 s, walked and resumed. The page reported 2,509 annual steps, 58 mature trees at 77.9 s and 64 at 87.91 s, 140 near-detail uploads during growth and 155 by the end. All 16 near slots were occupied in motion. No page or console errors. This visit covers live growth, not the default-size acceptance run.

At the cached 64-tree bend with the camera and wind stopped, all 16 near slots were filled, with no worker requests, yet hasPendingHeroes stayed true for the 14 s observation. This is valid on the starting branch. The staging list holds nearby candidates so long as they stay in view even if no active slot may be taken. The flag reports waiting meshes, not work in progress.

Sampling only outside motion, growth, worker activity and uploads let the view change from 896 × 512 at 9.24 s to 1002 × 572 at 14.12 s with no skipped draw. No step in 5.5 s of movement. No step at 640 × 368 in the second visit. The screen picture visibly softened at the change. Mean absolute luma difference 5.81 codes, 2.40% over 32, triangle count 13,502,604 to 20,174,784. The browser's resize and backing-size selection are rejected. Keep the display size until a single filtered resolve with the same selected detail proves itself.

### A single resolve at display size

28 Dec, 16:18:45–16:19:37 UTC. Isolated browser experiment, 64 trees, stored packs, RTX 3080 with an exclusive device lock. The application stays at 1×. Repeated the 48 poses above in still air, one warm-up of 18 draws per setting. Screen sizes 896 × 512 and 1920 × 1080, backing sizes respectively 1001 × 572 and 2144 × 1206 for approximately 1.25× the pixels, 1099 × 628 and 2352 × 1323 for 1.5×. Both axes keep the display aspect. Feed display dimensions to the forest selector at every pose and the mirror for classification and texture size. Sample the mirror using reciprocal **backing** dimensions for fragment coordinates. Using display dimensions there in the first run shifted the reflections. Corrected in the second run and checked on all 588 draws at each size. No browser or validation errors.

The experiment redirected the graded canvas to an 8-bit texture and performed one fullscreen pass to a display-sized image. The source and destination used sRGB views so arithmetic happened in linear display light. Box weights use the exact rectangular overlap with each source texel. The narrow cubic is Mitchell–Netravali with B = C = 1/3. Compare the 48 results to **four shifted draws** at native display size for this filter choice. The reference here differs from the double-resolution R9 protocol. At each pixel subtract the reference change in luma from the candidate change between consecutive poses. Report mean absolute difference and percent above 32. At 1080p, canopy (783, 59)–(1224, 350), blades (1100, 917)–(1354, 1036), water (95, 880)–(562, 989). Right and bottom excluded.

| 1080p | Canopy | Grass | Reflected branches | GPU span (ms) | Resolve alone (ms) |
|---|---:|---:|---:|---:|---:|
| Native | 7.41 / 4.978% | 1.80 / 0.035% | 4.40 / 1.015% | 16.23 | — |
| Box 1.25× | 5.29 / 1.765% | 1.62 / 0.004% | 4.22 / 0.802% | 16.66 | 0.041 |
| Mitchell 1.25× | 5.38 / 1.840% | 1.56 / 0.005% | 4.28 / 0.856% | 16.70 | 0.069 |
| Box 1.5× | 4.76 / 1.251% | 1.44 / 0.002% | 4.23 / 0.808% | 17.15 | 0.042 |
| Mitchell 1.5× | 5.08 / 1.590% | 1.46 / 0.003% | 4.29 / 0.876% | 17.25 | 0.069 |

Mean span between GPU timestamps on the first and last passes. Use the final native run with one draw per pose as the cost control. The opening native run also paused after each pose for four readbacks and CPU averaging and averaged 21.04 ms. The one-draw control in the first experiment took 16.30 ms. Native opening and closing PNGs matched exactly at both sizes. The extra cost is provisional and excludes presentation, memory pressure and tree loading. CPU load 10.32–10.53 at the boundaries. Repeat on a quiet machine for any frame budget.

All 48 poses kept their native triangle and tier counts for both sizes and all filters. First pose 13,502,604 and 21,022,322 triangles, respectively. Inspected grass and canopy crops at both sizes. Box suppresses more flicker but softens twigs. Mitchell at 1.5× best preserves individual blades and canopy texture while reducing large changes. At 1080p the mean absolute difference from a pixel to its four neighbours' mean in the first picture is 2.24 for grass and 7.98 for canopy, compared with 2.21 and 7.70 in the averaged picture, 2.03 and 6.81 for box, and 2.64 and 10.58 at native. At 896 × 512 Mitchell gives 3.96 and 10.97 against 3.84 and 10.47. The water retains sparkle compared with the shifted average. Switching to Mitchell 1.5× changes 0.476% of the 1080p picture by more than 32, 0.948% at the smaller size. The change is visible. If used, choose once before revealing the view and hold. There is no evidence yet that the finished wood can afford it.

### One choice before the still lifts

28 Dec 2026, 16:32 UTC. The host chose the more expensive view of the path for the entry measurement. Use 4 warm-up draws at 1× then 12 successful draws at the same pose, timing from just before submission through queue completion. The 11th smallest duration times the pixel count factor must fit in 15 ms. Prefer 1.5×, then 1.25×, otherwise stay at 1×. The phone and a device with no readable queue stay at 1×. Return the camera to the opening pose and wait for its first successful draw. The renderer refuses a second choice, retains the factor through resizing and holds it in motion. A visit showing growth does not measure the saplings.

The new entry function took a fully placed stand in an instrumented build of the landscape page. This is the 64-tree test placement with sixteen resident near trees, wind stopped and the normal animation loop suspended during the measurement. Used the costliest of the 48 poses measured at 1080p in the earlier pass survey, index 4, then returned to index 0. In the 896 × 512 view the still remained up through all 17 successful draws. The observer measured p90 about 11.7 ms, the choice was 1.25× and the call took 320 ms. This is a functional check only. Load average 41.70 on entry and 27.87 on exit. The production placement loader and the costliest pose on the final path are still outstanding. The current public page grows, so it never calls this function. No change to benchmark settings.

| Visit | Display | Backing | Display after resize | Backing after resize |
|---|---|---|---|---|
| Automatic desktop | 896 × 512 | 1002 × 572 | 1280 × 832 | 1431 × 930 |
| Explicit 1.25× | 896 × 512 | 1002 × 572 | 1280 × 832 | 1431 × 930 |
| Explicit 1.5× | 896 × 512 | 1097 × 627 | 1280 × 832 | 1568 × 1019 |
| Phone emulation | 390 × 784 | native | 375 × 752 | native |

All three desktop visits retained 13,502,604 triangles at the first pose. The automatic opening and the explicit 1.25× control gave byte-identical PNGs. One filtered resolve per successful desktop draw over the next 24 moving poses after resizing, none on the phone. No page or console errors. Inspected the desktop and phone pictures at both sizes. The 64-tree bank still has plain ground and too many gaps. This check concerns pixel selection alone.

The native drawing test passed with an edge exactly halfway across the output pixel. Black and white on either side gave sRGB code 188 within one code at the centre. It also checked both image boundaries. A separate fog repeatability test passed. Both Rust guards, the projection offset test, 21 focused TypeScript tests, the type check and release WebAssembly build passed.

16:33 UTC. Visited the ordinary development page at phone density 8 in headless Chromium with a hardware adapter. The picture was visible while growth was still under way. All eight trees reached maturity through 391 annual steps. After resizing from 390 × 844 to 375 × 812, paused, walked and resumed. The page reported eight near-detail uploads in total and seven near trees in the last view. No filtered backing texture was made. No page or console errors. This is phone emulation on the desktop device, not a measurement of a handset.

## Eye-height study of the wooded bend

28 Dec 2026. Merged master `39765fc801` at `204f963c7`. A release browser study through the landscape worker pool, streaming uploads and normal asynchronous close detail. No change to the ordinary valley visit. The [planting and light inputs](creek.json) specify metres and radians. For each row, seat the root at the lowest terrain mesh support under the stand's root radius minus 45 mm and use that site's safe root reach. Compute the nearest eight neighbours within 25 m. Grow the stand preset, using Scots pine for the indicated seeds. The renderer uses the same positions for the terrain shade and for placing stones, tufts and reeds.

The first 97-tree planting hid most of the bare slope but left a patch of boulders above the water through the last opening. Extended both banks behind the turn. The second planting contains 77 European beeches, 16 Norway spruces, 14 Scots pines, 13 silver birches and two Oregon white oaks, ages 14–89, all 122 seeds distinct. The page simulated all 7,044 years in five workers with graphics disabled, packing only the mature result of each tree. These packs were local inputs to the drawing check. This does not measure visitor startup.

Replaced the angular rosettes with 34 individually grown plants from the [measured sword fern](../ferns-are-tree-ferns-without-a-trunk/sword-fern.json). The saved family has zero exfoliation and peel curl, hence zero bark shedding. Removed the retired crown clearance fraction, strength and limb lift. Set consecutive seeds from 85209, placed each 20 mm below the terrain mesh with yaw 2.4 radians times its zero-based index. The first plant returned 4,224 leaves. Kept the existing shore reeds and stones, used the unthinned tuft distribution within 85 m of (24, 43) at 47% scale. No new fern preset.

Each still is a 2560 × 1440 readback at 1.60 m above the triangle underfoot. Sun at 13° elevation and 202° azimuth. Still air, two shadow maps, four quarter-pixel projections including the reflection and four hardware samples per draw, combined in linear display light. The poses are (x, z, bearing in degrees, rise over 12 m) in world coordinates.

| View | x | z | Bearing | Rise |
|---|---:|---:|---:|---:|
| First | 30.6561 | 57.00 | 210.0 | 0.31 |
| Middle | 29.12 | 55.29 | 208.8 | 0.05 |
| Last | 28.32 | 53.35 | 204.8 | 0.09 |

17:26:09–17:26:40 UTC. In each view all four normal draws agreed on triangles (29,910,941 / 31,417,991 / 30,966,847 respectively), foliage instances (1,099,761 / 1,121,367 / 1,177,465) and close trees (6 / 13 / 14). All used a settled shadow cache. Renderer counters were 1.253 / 1.284 / 1.308 GB. These exclude browser and driver costs and are not a quiet-machine performance test. Checked the three PNGs at 2560 × 1440, gallery links and layouts at 1280, 390 and 375 CSS pixels. Generation limits, compile size and shader validation passed with the study bindings and again after their removal.

The bright water is legible between shaded trees and the far slope no longer breaks the bend. At full size the near pine is very dark, the reed beds too even, the orange strokes in the duff too regular and the shafts still show grain. This study predates #498 and #499. It does not establish stability in motion, a complete forest floor or the full-stand budgets. Only the study inputs and findings are retained here. No production route or camera changed at this checkpoint. Review of the combined change remains deferred at the host's request.

## Bank materials and the woven pattern

28 Dec 2026, against the same three views in `67b156887`. The host kept the creek, light direction, camera and stand and asked to remove the repeating screen pattern, restore the shaded bank, break the reed wall and investigate the black silhouettes. The trial changes the shared shaders and scatter, with no image-space retouching or change to the reconstruction kernel. Only the layout and light inputs live in the [bend study](creek.json). The default valley still has its own planting.

**Cause.** Each quarter-resolution fog ray advanced by a fixed 1/24 of its length. Its phase came from an interleaved gradient at integer texel coordinates. Even under a shifted projection all four draws repeated this pattern. The main carrier of that gradient folds to (−0.11107, +0.07732) cycles per display pixel at native resolution. In the last view, over the reeds and shafts at (810, 600), the nearest Fourier bin was 7.21 times the mean magnitude of that frequency band. With just volumetric fog off the ratio fell to 1.34. Both draws had 28,839,212 triangles and the same settled end pose. This isolates the fault from the normal shadow filtering.

The new march spreads neighbours over four parts of the same step and rotates each two-by-two group independently. The phase is fixed in still air. The projected shifts each sample a different quarter step without adding a shadow tap, changing either shadow map or adding a filter. The CPU test checks the four phases and exact identity at zero shift.

**Silhouettes.** At the middle pose a temporary fragment diagnostic marked the wood and distinguished leaf shadow, contact shadow, low within-crown light, low transmission and grazing incidence. In the crop (1320, 66), 520 × 320 pixels, 1,003 of 1,065 pixels with display luma below 35/255 were clearly wood. The hard cluster just below the sun (1500, 254, 118 × 126) gave 256 of 267. With the threshold raised to 60, 2,402 of the 8,808 dark pixels in the larger crop were clearly leaves with less than 12% sun visibility on the shadow maps, only one a lit grazing blade. Mixed pixels were left unclassified. The diagnostic uses the same 28,958,431 triangles at each setting. No evidence for broken leaf transmission. Kept the real shadows and fine wood. Changed the sky fill and concentrated the haze toward the sun with anisotropy 0.77, fog 0.235 and haze distance 315 m. The sun, including its colour, is unchanged.

**Bank.** Moved just the right-edge pine (83121) by 1.77 m, then regrew all 7,044 years with the updated competition. The forest now shares the tree floor's fallen fragments and twig scatter. Shade favours patches of moss, crumbs of soil and duff over grass. Relief comes from the material normals and the existing terrain, with no extra displacement or raised twig geometry. Wet stones were already opaque. The glow was a white froth band explicitly painted around every water contact, plus a strong sky rim. Removed the band, darkened wet rock and kept a smaller reflection on the upper facets. Shorter, leaning reeds fringe the taller parts of each bed. Stony shores can no longer override the clump gaps. A regression checks exposed stretches and tall, short and leaning stems on the generated banks.

The [frequency check](weave.py) compares a Hann-windowed luma crop with frequencies of the same length within 0.004 cycles per pixel. A ratio near one means that the old carrier is no stronger than its neighbours. The first crop is the far bank (316, 448, 768 × 512), the second the shaft over the reeds (810, 600, 512 × 384).

| View | Bank before | Bank revised | Reeds before | Reeds revised |
|---|---:|---:|---:|---:|
| Opening | 2.89 | 0.83 | 2.81 | 0.71 |
| Middle | 4.30 | 0.83 | 3.33 | 0.28 |
| End | 4.38 | 1.26 | 5.50 | 1.31 |

17:39:59–17:40:36 UTC. Four quarter-pixel draws agreed at each pose on tree detail, foliage and triangles (29,170,575 / 30,939,674 / 30,567,699). A normal unshifted native end draw gave 1.11 and 0.93. The regular weave is gone. Single-draw mist still has more irregular mottling than the four-draw view. This check is silent on moving foliage and frame time. Some dense reed clumps and hard twig silhouettes remain. The ground treatment does not change the mesh silhouette. The two generation guard tests and eight selected renderer tests passed, including all shader parsing, compile size, the projection phases and four forest floor tests. Gallery checked at 1280 × 900, 390 × 844 and 375 × 812, all six PNGs decoded at 2560 × 1440. No review yet, awaiting the host's second visual decision.

## Close litter and the moving bank

28 Dec 2026. The host kept the camera, light, stone waterline, reeds and twig shadows. The [revised planting](creek.json) keeps all 122 positions and seeds from ee15d3a9a, with 31 additional trees aged 17–72 on the banks behind them. The browser workers rebuilt the neighbourhoods and grew 8,608 years for 153 trees. The 34 sword ferns remain. The bed centre, stone placement and blade preset are study inputs. As in the previous comparison, an instrumented build of the landscape page streamed the packed trees, their normal close detail and the new floor. The default visitor route still uses its own planting.

The paused shed-leaves work at 1c7c18f1b spans 59 files through growth, seasonal drops, storage, packing and distant detail. A merge would require reconciling the changing growth and foliage paths and the package format. This test takes its drying arcs, twist, sweep and three-point support rule for eight shapes of the same beech element as the crown. They represent an older season. They are not traced to individual branches. The curled sheets have two faces and a closed edge about 0.9 mm thick before scaling. Paired needles and bent sticks share the same world-space bed. Density tapers to zero over 3.5–9 m from its fixed centre, without a moving cutoff. The extra layer casts into the near map. Small height changes come from the pieces on the bank, without changing terrain heights or simulating piles. Upper stone faces carry patchy moss. The two close views also use smaller, half-buried stones.

### Frame time

Before the final reduction in size and height of the close stone, with the same material and drawing calls. One exclusive RTX 3080 turn, 17:57:11–17:58:26 UTC. GPU busy at both boundaries 0%. Host load at those boundaries 13.03 / 18.70 / 17.60 and 11.79 / 17.20 / 17.17 on 32 logical CPUs. During measurement the one-minute load ranged from 11.67 to 15.02. Headless WebGPU, 2560 × 1440, four-sample MSAA. The one-time entry measurement chose native size. Still air, 1.6 m over the mesh. The path interpolates the previous three views with a quadratic through t = 0, 0.5, 1. No image readback or encoding ran in this turn.

Each run first advances the actual page camera on the animation clock for six seconds. Presented intervals are between successful draws, excluding the first and counting skipped refreshes in the gap. Then the same page advances through all 180 equally spaced poses, waiting for queue completion after each tick. Queue time includes that wait. GPU times are WebGPU timestamps from the first to last pass, resolved after the frame. All pairs below are median / p95 in ms.

| Run | Presented | Through queue | CPU submission | GPU span | GPU passes summed |
| --- | --- | --- | --- | --- | --- |
| 1 | 33.3 / 83.3 | 43.4 / 114.9 | 2.5 / 74.5 | 32.73 / 34.52 | 31.95 / 33.73 |
| 2 | 33.3 / 66.7 | 39.3 / 90.9 | 1.4 / 52.6 | 32.84 / 34.71 | 32.01 / 33.96 |
| 3 | 33.3 / 66.7 | 39.4 / 92.2 | 1.4 / 54.8 | 32.88 / 34.73 | 32.07 / 33.99 |

The browser presented 27.33, 27.00 and 27.17 frames/s. GPU p95 varied by 0.61%, queue p95 by 26.4% and presented p95 by 24.9% (largest divided by smallest, less one). A quieter host is needed to judge CPU tails. Even the best GPU median misses 16.7 ms. The renderer reported 1.422 GB at the end, excluding driver and browser memory. This small stand does not prove the full forest budget.

### Motion check

Both browser readbacks are 180 uncompressed RGB frames of the same six seconds, at 2560 × 1440 and 30 poses/s, in still air. The first uses the one native draw selected at entry. The second uses the existing four-draw recorder with quarter-pixel shifts. Both use 4× MSAA. Both include the last placement change. The first stone threshold had left the foreground stone unchanged. Checked the smaller half-buried stone in the opening and middle and the extra cover behind the bank at the end. A fixed-rate comparison leaves out the irregular presentation intervals above. Both encodes have one H.264 video stream of 6.000 seconds, 180 frames and no audio. Checked both native sizes and the switching controls on the comparison page at 1280, 390 and 375 CSS pixels.

For each of the 179 steps, estimate backwards optical flow in the recorder's quarter-size luma with Farnebäck, scale the vectors back up and warp each previous picture into its successor using the same field. The table gives mean absolute luma change in 8-bit values and the percentage of pixels changing by more than 32. The fixed crops include their surroundings. The first row excludes a 16-pixel margin.

| Area (x, y, width, height) | Live mean | Live >32 | Recorder mean | Recorder >32 |
| --- | ---: | ---: | ---: | ---: |
| Frame | 3.51 | 0.581% | 2.26 | 0.142% |
| Crown (435, 64, 800, 442) | 4.01 | 0.305% | 2.35 | 0.029% |
| Mist (1200, 470, 330, 350) | 3.60 | 0.141% | 2.02 | 0.016% |
| Reeds (40, 871, 698, 159) | 2.91 | 0.004% | 2.14 | 0.0001% |
| Near bank (1820, 1110, 650, 310) | 1.49 | 0.090% | 1.07 | 0.015% |

The recorder has smaller residuals, particularly in the crowns and mist. Flow favours the recorder as its source and cannot account for newly visible edges or every small leaf. This is not the doubled reference or wind test of R9. Across the four draws, 43 poses differed by more than 10% in the reported foliage count. The count can be an earlier readback or an estimate (foliage_select/pass.rs, reported_counts). One changed the reported close tree count. This does not by itself establish a visible jump. The host accepted the recorder's grain, light, water, reeds and ferns. The birch wood failed inspection.

### Broken birch twigs

28 Dec 2026. The earlier material test identified wood correctly, but did not test its continuity or width. At step 90 of 180, crop (1400, 330) to (1820, 630), the host spotted separated straight pieces. The problem reproduces with one tree. No fix to the engine or camera workaround in this study.

- Silver birch, seed 83035, age 43, planting index 35, slot 26. Preserve the neighbourhoods of all 43 years of the [creek planting](creek.json). Replay via the landscape worker's growYearAgain then packTree(35, false, false, false). The one-tree replay matched all 1,556,690 bytes in the stand. refineHero gave 5,236,772 bytes for the full-detail control.
- Place at (26.638374, 0.920366, 41.983879), yaw 0.936539758 radians. Eye (29.113486, 3.214013, 55.279801), target (23.335116, 3.263403, 44.762651), vertical field of view 38°, 2560 × 1440 at 1×, 4× MSAA with four offsets (±0.25 px on both axes). Base distance 13.717 m, 13.524 m horizontally. Sun 13°/202°, strength of wind zero.
- Replay the original walk through step 90. The four triangle counts matched the original step (41,303,421 / 33,640,232 / 33,639,322 / 33,638,350). Read the bound curve jobs, tree table and vertices for this tree. It had zero detail blend, 1,669 base segments and 2,446 level-zero twig groups with 0.411406 m boxes. The 111.586 px/m normalized view scale is high enough to request detail, but the camera also has many closer candidates for 16 places. To reproduce the actual wood alone, force Mid. It gave the same counts and identical positions for the 24 vertices of the six consecutive sticks in question. The full Hero comparison with the worker detail supplied had 26,173 segments and blend 1. The lighting and camera stayed fixed. Hide the foliage and ground draws for the wood comparisons.
- At (1448.40, 503.62), full segments 25699 and 25700 share point 31283. The grouped start is within 0.060 mm of it, but the incoming portion from (1439.90, 480.37) has gone. The next closest grouped centreline is 5.65 px away. At (1452.35, 463.89) a child meets its bearer within the wood in full detail. Their projected points differ by 0.06 px. Its grouped start lies 11.13 px from the nearest other grouped twig centreline. Distances are between centrelines, not the extent of clear sky. The two full sections turning at (1454.43, 492.67) become one straight 41.3 px piece. The grouped endpoints are already separate in the packed input, before the GPU draws. In the one-tree run the projected packed coordinates and emitted centres of the 1,946 drawn groups agreed within 0.006 px.
- The coarse pack groups runs with largest radius below 14 mm (forest/curve_arena/pack.rs). In the core, pipeline/steps/twigs.rs gathers them by box. In steps/wood.rs, stick chooses a chord, may extend its end to reach the furthest tip and assigns area to that chord. Adjacent boxes can keep different runs. The resulting strokes do not preserve the junctions. The minimum width is a second effect. Group 236, 14.85 m from the eye, has mean radius 0.740 mm and stored half-width 3.059 mm. In a diagnostic draw with only the near width increase in twig_share bypassed, its projected width was 0.873 px. The normal own_twig rule uses the minimum stroke from ribbon.wgsl on the mean radius and applies the ratio to the wider group, limited here by TWIG_MOST of 1.5 px in radius at the viewing distance. Actual width averaged across its two ends was 3.041 px, compared to 1.07 px on the detailed shoots. Removing the increase moved no group centre by 0.001 px. The gaps remained.
- Bypassing forest_wind in the wood colour and depth shaders produced byte-identical 2560 × 1440 RGB readbacks at both tiers, once with foliage and once bare. The initial experiment also changed sky bounce and held a stale detail buffer after switching tiers. Discarded that control and repeated with unchanged scene parameters, capturing only the active buffers. The width probe, wind bypass and buffer reads were confined to the diagnostic browser. No change to the wood, its placement or its selection.

### GPU pass measurements

28 Dec 2026. Same RTX 3080, native 2560 × 1440 at 1× with 4× MSAA, one draw per pose in still air. Separate locked turns of 59, 43, 29 and 44 seconds. WebGPU beginning and end timestamps per pass. No picture readback. Mean ms over the first and last 15 moving steps (1–15 and 165–179) after the stationary frame, in **opening / end** order. Each row omits one thing. The complete scene averages the two passes bracketing the trials. The second series of component tests repeated the baseline at 32.27 / 31.46. Treat differences under about 0.2 ms as unresolved. The end samples cover different ground than the medians of all 180 steps above.

Pick is selection and packing. Curves is wood tessellation. Shadow is the near cascade, with the wide cascade cached. Mirror is the reflected scene. Depth includes wood and terrain. AO is ambient occlusion. Leaf Z is the leaf depth prepass. Lit is a single pass for sky, wood, leaves, floor and terrain including water. Mist combines the march and bilateral passes. Finish includes resolve, glow and composite. Gaps are the span less the sum of pass times. Saved is the change in total span. Only the columns are measured passes. The marginal savings of hiding parts of a shared pass overlap and change what other draws cover. They cannot be added.

| Omitted | Pick | Curves | Shadow | Mirror | Depth | AO | Leaf Z | Lit | Mist | Finish | Gaps | Total | Saved |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Complete scene | 1.63 / 1.82 | 1.53 / 1.34 | 3.56 / 3.40 | 1.79 / 1.79 | 0.94 / 0.91 | 0.20 / 0.20 | 7.89 / 7.87 | 12.75 / 12.24 | 0.62 / 0.62 | 0.51 / 0.51 | 0.68 / 0.75 | 32.09 / 31.44 | 0.00 / 0.00 |
| Foliage ≥15 m | 0.96 / 1.19 | 1.43 / 1.31 | 3.58 / 3.41 | 0.60 / 0.57 | 0.94 / 0.91 | 0.19 / 0.22 | 0.90 / 1.21 | 6.16 / 6.28 | 0.61 / 0.62 | 0.50 / 0.51 | 0.66 / 0.74 | 16.55 / 16.96 | 15.54 / 14.48 |
| Foliage <15 m | 1.61 / 1.72 | 1.43 / 1.30 | 3.57 / 3.42 | 1.78 / 1.81 | 0.94 / 0.91 | 0.22 / 0.22 | 6.98 / 6.70 | 11.65 / 11.20 | 0.62 / 0.62 | 0.51 / 0.51 | 0.70 / 0.75 | 30.00 / 29.15 | 2.09 / 2.29 |
| Leaves, depth + lit | 1.62 / 1.81 | 1.44 / 1.32 | 3.54 / 3.41 | 1.81 / 1.80 | 0.94 / 0.91 | 0.19 / 0.21 | 0.00 / 0.00 | 5.34 / 5.31 | 0.62 / 0.61 | 0.50 / 0.51 | 0.53 / 0.49 | 16.54 / 16.38 | 15.56 / 15.06 |
| Leaves, lit only | 1.63 / 1.80 | 1.45 / 1.35 | 3.57 / 3.41 | 1.79 / 1.81 | 0.94 / 0.91 | 0.19 / 0.19 | 7.87 / 7.87 | 3.26 / 3.38 | 0.59 / 0.60 | 0.50 / 0.50 | 0.57 / 0.61 | 22.36 / 22.43 | 9.73 / 9.01 |
| Wood, depth + lit | 1.64 / 1.81 | 1.44 / 1.30 | 3.58 / 3.43 | 1.80 / 1.80 | 0.12 / 0.12 | 0.15 / 0.16 | 7.94 / 7.94 | 11.14 / 10.53 | 0.62 / 0.62 | 0.51 / 0.51 | 0.38 / 0.49 | 29.33 / 28.71 | 2.76 / 2.73 |
| Wood, lit only | 1.63 / 1.82 | 1.47 / 1.33 | 3.57 / 3.41 | 1.81 / 1.81 | 0.95 / 0.91 | 0.20 / 0.21 | 7.87 / 7.90 | 10.68 / 10.07 | 0.61 / 0.61 | 0.51 / 0.51 | 0.52 / 0.59 | 29.81 / 29.17 | 2.28 / 2.27 |
| All shadow draws | 1.66 / 1.79 | 1.43 / 1.34 | 0.02 / 0.01 | 1.73 / 1.75 | 0.95 / 0.91 | 0.21 / 0.23 | 7.90 / 7.90 | 12.62 / 12.13 | 0.60 / 0.60 | 0.51 / 0.51 | 0.60 / 0.67 | 28.22 / 27.83 | 3.87 / 3.61 |
| Leaf shadow draws | 1.66 / 1.81 | 1.43 / 1.34 | 0.26 / 0.26 | 1.81 / 1.79 | 0.95 / 0.91 | 0.21 / 0.22 | 8.00 / 7.92 | 12.85 / 12.22 | 0.62 / 0.62 | 0.51 / 0.51 | 0.66 / 0.76 | 28.96 / 28.37 | 3.13 / 3.07 |
| Wood shadow draws | 1.64 / 1.80 | 1.42 / 1.34 | 3.53 / 3.39 | 1.81 / 1.80 | 0.95 / 0.91 | 0.19 / 0.20 | 7.91 / 7.89 | 12.78 / 12.22 | 0.62 / 0.62 | 0.51 / 0.51 | 0.58 / 0.66 | 31.94 / 31.34 | 0.15 / 0.10 |
| Reflection draws | 1.63 / 1.79 | 1.46 / 1.35 | 3.58 / 3.42 | 0.01 / 0.01 | 0.95 / 0.91 | 0.21 / 0.19 | 7.88 / 7.89 | 12.75 / 12.24 | 0.61 / 0.62 | 0.51 / 0.51 | 0.60 / 0.69 | 30.18 / 29.61 | 1.91 / 1.82 |
| Water shading | 1.62 / 1.79 | 1.46 / 1.40 | 3.57 / 3.40 | 1.81 / 1.78 | 0.95 / 0.91 | 0.19 / 0.22 | 7.86 / 7.85 | 12.67 / 12.14 | 0.62 / 0.62 | 0.51 / 0.51 | 0.67 / 0.76 | 31.93 / 31.37 | 0.16 / 0.07 |
| Terrain colour incl. water | 1.62 / 1.78 | 1.43 / 1.32 | 3.57 / 3.42 | 1.80 / 1.79 | 0.95 / 0.91 | 0.21 / 0.22 | 7.90 / 7.87 | 12.36 / 11.81 | 0.61 / 0.61 | 0.51 / 0.51 | 0.68 / 0.76 | 31.63 / 31.00 | 0.46 / 0.44 |
| Woodland soil detail | 1.63 / 1.78 | 1.44 / 1.39 | 3.56 / 3.40 | 1.77 / 1.80 | 0.95 / 0.91 | 0.23 / 0.19 | 7.86 / 7.88 | 12.71 / 12.19 | 0.62 / 0.62 | 0.51 / 0.51 | 0.68 / 0.74 | 31.95 / 31.41 | 0.14 / 0.03 |
| Shafts and mist | 1.63 / 1.78 | 1.47 / 1.40 | 3.56 / 3.40 | 1.81 / 1.81 | 0.95 / 0.91 | 0.20 / 0.21 | 7.88 / 7.85 | 12.75 / 12.23 | 0.00 / 0.00 | 0.62 / 0.62 | 0.68 / 0.75 | 31.54 / 30.95 | 0.56 / 0.49 |
| All floor pieces¹ | 1.66 / 1.81 | 1.48 / 1.32 | 3.45 / 3.28 | 1.67 / 1.67 | 0.95 / 0.91 | 0.19 / 0.22 | 7.88 / 7.89 | 12.17 / 11.63 | 0.62 / 0.62 | 0.51 / 0.51 | 0.67 / 0.75 | 31.24 / 30.60 | 0.85 / 0.84 |
| Grass | 1.65 / 1.78 | 1.50 / 1.34 | 3.58 / 3.42 | 1.81 / 1.79 | 0.95 / 0.91 | 0.19 / 0.19 | 7.88 / 7.90 | 12.31 / 11.79 | 0.62 / 0.62 | 0.51 / 0.51 | 0.67 / 0.74 | 31.66 / 30.99 | 0.44 / 0.45 |
| Reeds | 1.67 / 1.79 | 1.43 / 1.33 | 3.60 / 3.40 | 1.70 / 1.73 | 0.95 / 0.91 | 0.19 / 0.22 | 7.90 / 7.88 | 12.64 / 12.11 | 0.62 / 0.62 | 0.51 / 0.51 | 0.66 / 0.74 | 31.87 / 31.22 | 0.22 / 0.22 |
| Stones | 1.68 / 1.78 | 1.43 / 1.36 | 3.53 / 3.35 | 1.74 / 1.80 | 0.94 / 0.91 | 0.19 / 0.21 | 7.85 / 7.84 | 12.74 / 12.22 | 0.62 / 0.62 | 0.51 / 0.51 | 0.68 / 0.76 | 31.93 / 31.36 | 0.17 / 0.08 |
| New stone finish | 1.63 / 1.78 | 1.47 / 1.35 | 3.56 / 3.42 | 1.82 / 1.82 | 0.95 / 0.91 | 0.21 / 0.21 | 7.88 / 7.86 | 12.76 / 12.21 | 0.62 / 0.62 | 0.51 / 0.51 | 0.67 / 0.74 | 32.07 / 31.42 | 0.02 / 0.02 |
| Litter | 1.64 / 1.80 | 1.43 / 1.34 | 3.51 / 3.33 | 1.77 / 1.79 | 0.95 / 0.91 | 0.23 / 0.21 | 7.85 / 7.89 | 12.71 / 12.19 | 0.62 / 0.62 | 0.51 / 0.51 | 0.67 / 0.74 | 31.88 / 31.33 | 0.21 / 0.11 |
| 31 new trees | 1.48 / 1.66 | 1.49 / 1.30 | 2.95 / 2.82 | 1.58 / 1.63 | 0.81 / 0.79 | 0.21 / 0.20 | 6.87 / 7.28 | 11.18 / 11.40 | 0.62 / 0.62 | 0.51 / 0.51 | 0.65 / 0.75 | 28.34 / 28.95 | 3.75 / 2.49 |
| Fern foliage | 1.62 / 1.74 | 1.46 / 1.37 | 3.59 / 3.40 | 1.79 / 1.82 | 0.95 / 0.91 | 0.22 / 0.21 | 7.77 / 7.81 | 12.61 / 12.16 | 0.62 / 0.62 | 0.51 / 0.52 | 0.65 / 0.73 | 31.77 / 31.29 | 0.32 / 0.15 |
| 34 ferns² | 1.94 / 1.74 | 1.57 / 1.52 | 3.64 / 3.44 | 1.80 / 1.80 | 0.95 / 0.88 | 0.21 / 0.19 | 9.21 / 8.01 | 14.14 / 12.35 | 0.62 / 0.62 | 0.51 / 0.51 | 0.85 / 0.81 | 35.45 / 31.89 | -3.36 / -0.46 |

¹ Grass, reeds, stones and litter. Drops apply also to their shadows and reflections where drawn. The 15 m split uses the rest attachment at selection time, including mirror selection and leaving shadows. The leaf and wood colour-only tests retain their depth. Removing shadow or mirror draws leaves the target and pass in place. Water shading becomes flat with reflection work still enabled. Disabling mist brings back a separate resolve. New stone finish off restores the preceding shader on the same placement. For the bank test only the 31 added trees are removed from the draw, retaining the other trees' growth and terrain.

² Removing the ferns altogether reassigned detail to more trees (7 to 16 at the opening, 12 to 16 at the end). The fern foliage test keeps the plants resident and suppresses the fronds in selection. A new tree layout need not have the same costs.

**Proposals for discussion, untested.** First test coarser groups of the grown leaves where individual distant leaves are subpixel, with matched depth and colour. Check for thickened silhouettes, holes and shimmer. Second, test grouping of sub-texel leaf casters while keeping the near shadows. Dapples and shafts could soften. Third, test a coarser projection of distant foliage in the reflection, checking for a disagreement at the bank. Suppressing all foliage at least 15 m away still leaves 16.55 / 16.96 ms. No single saving above is a viable route to the 16.7 ms target on its own. No speed change made.

**Checks after removing the study bindings.** Two generation guard tests and eight renderer checks passed including the new thickness and distribution test, undergrowth tests, shader validation and compilation size. The inventory and measurement helpers remain ignored as before. The renderer WebAssembly build and Rust formatting checks passed. Browser comparison pages were checked at widths 1280, 390 and 375, including switching between views, 24 timing rows and the six crops. These checks do not cover final packaging, a full drawing gate or the later live entry.

### Matched creek views

28 Dec 2026. Compared the stand at `ceaef74df` with `ea0de0b23`, which joins master `f462cafa2` including #498, #499, #503 and #506. No change to the [planting](creek.json), stream, floor, camera or lighting for the comparison. The previous gallery stills predated the close litter and the closed bank, so both sides were grown afresh. Each revision's workers applied 8,608 annual steps to 153 trees. Reused those packs and their growth histories for the two aspect ratios in that revision. The 34 ferns kept their sites, rotations and seeds starting at 85209. The new preset matches the [approved sword fern](../ferns-are-tree-ferns-without-a-trunk/sword-fern.json) by JSON value.

Replayed the walk with the browser study bindings in headless Chromium WebGPU on the RTX 3080. The eye stayed 1.6 m above the mesh with a 38° vertical field of view, sun at 13°/202° and wind off. Saved only steps 0, 90 and 179 of 180, each at native resolution with four quarter-pixel offsets, 4× MSAA and linear-light averaging. The desktop canvas was 2560 × 1440. The 1170 × 2532 portrait canvas used the proportions of a 390 × 844 phone and its own projection and detail selection on the same computer. No device performance or motion conclusion follows from these stills.

At the [birch study](#broken-birch-twigs) coordinates the previous build again shows gaps and blunt ends. The old 420 × 300 crop differs slightly in shading from the original diagnostic (mean absolute channel difference 0.008 of full scale). The new middle view joins the two hanging forks across the light, though the longest ones still have conspicuously straight sections. Fine, individually curling fronds now show through each other where the old ferns looked like solid fans. Pine trunks are distant or outside the frame. These views cannot establish the quality of their bark up close.

The end gives the clearest route into the wood in both shapes. The portrait opening cuts off the bend on the right and puts the shafts first. No woven pattern in the mist or large hole in the far stand was visible. The sunlit slit at ground level beyond the water, even spacing of some pale stems, fine stipple in the far leaves, flat strips of near grass over soft soil and the hard white patch of reflected sun at the end still catch the eye at full size. No adjustments to hide these in a still. Changes in distant brightness during movement remain untested here.

All twelve full-size PNGs decoded at the expected sizes. Checked the paired gallery, switching shapes and sides at widths 1280, 390 and 375, and corrected navigation spacing. No browser errors. The release renderer rebuilt after removal of the temporary bindings and the generated module no longer exposes them. Only evidence and the open spec changed beyond the merge. No review of an evidence-only update.

### The foreground birch and wet bank

29 Dec 2026. The [creek study](creek.json) keeps all 153 trees, 34 ferns, desktop poses and sunlight from the matched views. The earlier six PNGs are the comparisons. This pass uses the same WebGPU path, four draws at 4× MSAA and the same steps, with no image treatment after averaging. The portrait heading turns right 4.8°, 3.65° and 2.2° at the three path controls. The eye stays on the desktop path. Both shapes were drawn on a desktop.

**Which wood was drawn.** The hanging fork at x 1290 in the end view belongs to planting 35, seed 83035, age 43. This growth run placed it in slot 27. Identify it by its seed and world position, since worker completion order can change the slot. Read the tree table bound to the curve draw and queried needsHeroRefresh. At all three views this visible birch had no resident mesh and its wood detail blend was zero. The landscape sets 16 places with two more candidates requested ahead. In forest/streaming.rs, wanted_heroes sorts eligible trees by squared distance to the centre of their bounds, keeps 18 and only then filters for trees that need worker meshes. Nearby ferns grown through addTree have recipes and count in the first cut.

After capture, emptied the pool, then stepped its capacity without drawing until the birch appeared in wantedHeroes at each camera. Adding the two prefetch places gives ranks 26, 34 and 26. At the end, only 12 of the first 26 were streamed trees. The other 14 were ferns. Only nine trees were drawing the near tier there. Proximity to an overhanging shoot cannot reserve a place. No changes to the selector or the number of places.

**One planting keeps its own wood.** Replayed the birch's 43 years with the same neighbours. Its ordinary packet matched all 1,763,174 bytes. The existing fullWood option kept the individual runs in 2,921,750 bytes. The landscape now carries that option from an individual planting into packYear. The study selects it only for this seed. In the isolated change its wood blend was one at each pose without claiming a mesh slot. The first draw at the end gained 67,210 triangles and the thin branching tips replace the heavy strokes. Some bends are still straight at native size. The renderer counted 1,517,504,964 bytes at the end of the control and 1,527,565,472 with that change. The final desktop draw sequence ended at 1,532,837,264 bytes. These are end readings, not a peak or a pass on the memory budget.

**Materials.** Altered only the scene fern's front, back and transmission values. In the opening rectangle (1180, 1310), 235 × 130, mean RGB changed from (74, 84, 20) to (52, 76, 21). The creek already mirrors the solar disc. Added a short, distance-filtered ripple band, reduced the second broad glint and compressed bright reflected radiance before adding the glints. In the desktop end rectangle (1210, 1080), 280 × 210, 7,214 pixels had all three channels at least 250 before and zero after. The 99th percentile of display luma fell from 254 to 209. The highlight is quieter in landscape than in portrait. At native size a few small angular flecks remain. The shore now shades wet sand and gravel under a broken sheen. Damp hollows darken the leaves as well as the soil, with patches of deep moss and chestnut through tan blades. The bank still looks soft at grazing angles. The shared water and terrain materials affect other views too. No grass or distant foliage edit.

**Checks.** Both generation guards, the three shader validation and size checks, the focused placement tests and all 15 landscape competition tests passed. On a live eight-tree subset with the same WebGPU renderer and the actual landscape workers, all 437 steps reached the screen, partial growth showed, detail streamed during growth, and seven uploads completed. Only the selected birch requested full wood at maturity. The release renderer rebuilt without study bindings. Checked all twelve full-size links, the old and new controls and both formats at 1280, 390 and 375 CSS pixels. The scene still uses the study entry, with cached growth histories for the six views. The default 256-tree harness exceeds this machine allocation according to the test guide and was not run. No physical phone, motion, performance or full gate verdict.

### Grain on the bank

29 Dec 2026. Compared the [same planting](creek.json) to `7035c5535` at the desktop opening and end (2560 × 1440), and portrait end (1170 × 2532). The study keeps the same camera, light, full wood for seed 83035 and four subpixel samples. The 153 trees were grown with the same neighbours, then the same packets served to both new views of the bank. The 34 ground plants grow on load. No change to distant trees or grass placement.

**Why the streaks appeared.** The shader works in world XZ. Cast adjacent camera rays into the uploaded terrain triangles, ignoring objects in front, with the end pose, a 38° vertical field and the eye 1.6 m above the ground. The slope itself adds only 1–7% to a metre on the map at these probes. The lines of sight are nearly tangent to the surface. The shader used the longer derivative for both axes. A band at 18 mm faded out at 16.2 mm per pixel, even where the short axis could resolve it.

| View and pixel | Across / down (mm per pixel) | From litter centre (m) |
| --- | ---: | ---: |
| Portrait 1150, 1740 | 9.0 / 71.9 | 26.3 |
| Portrait 1140, 1830 | 11.8 / 47.5 | 21.1 |
| Portrait 1100, 1990 | 11.8 / 34.1 | 15.0 |
| Desktop 1670, 1120 | 21.7 / 64.4 | 15.6 |
| Desktop 1890, 1150 | 11.3 / 32.1 | 10.9 |
| Desktop 2000, 1280 | 3.8 / 13.7 | 7.8 |

**Ground.** Four taps follow the longer axis of the ground footprint. The smaller axis, or a quarter of the longer one if larger, controls which frequencies survive. Wet ground now carries grain even where the cover is sparse. At portrait (1100, 1990) the interpolated shade was about 0.20, only a third of full grain strength before dapple. A tighter transition between moss and earth breaks up the green. A 14 cm band moves the wet edge, with sky sheen restricted to the waterline.

The dense litter still thins out at 9 m and excludes the first 1.32 m from the nominal shore. A separate sparse drift of the same curled blades and tapered sticks follows the bank, thinning from 16 to 27 m. Pebbles use the existing river stone mesh with a smaller scale and a sunk base. All positions stay fixed in the world.

**Ferns.** The same desktop opening rectangle as before (1180, 1310, 235 × 130) went from mean RGB (52, 76, 21) to (60, 73, 37). Mean pixel saturation in display HSV fell from 0.726 to 0.512, down 30%. Restricting both samples to pixels where green is the largest channel gives 0.738 to 0.501, down 32%. The new front, back and transmitted colours use the existing hue and cohort variation, with a narrow warm blade margin and ochre withered tissue. The rosette's existing leaflet wear increases with age but starts at the foot of the frond. The material receives a withered flag per leaflet, with no continuous age or station along the frond. The warmth reaches blade edges and older leaves. It cannot follow just the oldest frond tips with these controls. Left the growth and foliage code alone.

**Inspection.** At native size the new leaves and sticks break the long bands below the birch and the damp edge picks up individual stones. On portrait the indicated rows mostly show water and reeds, with the exposed bank clearest immediately below. Some ground between the pieces still looks soft along the line of sight. Moss has a textured boundary on the surface and no separate geometry. On the desktop end crop at (1670, 1122), 161 × 75, mean absolute differences of adjacent display luma values went from 2.34 to 3.99 horizontally and 3.76 to 7.07 vertically. This measures contrast only. No judgement of motion or frame time in this pass. The desktop opening reports 37,656,853 triangles compared with 36,941,857 before, an increase of 714,996 across all passes.

**Checks.** Both generation guards, shader parsing and validation, both active compile-size checks, the dry bed and the new drift test passed. The latter checks pebbles against the terrain and both kinds of raised pieces at the bend. Headless WebGPU replay finished with four draws and no pending growth at all three requested frames. Checked all six full-size PNGs and switched between the pairs and the individual images at 1280 × 900, 390 × 844 and 375 × 812.

## Indirect light and the moving budget

29 Dec 2026, b090c72cb, the accepted creek with its own 153 grown trees and 34 ferns. The two conspicuous boles on the right in the opening are European beech 83005 and Oregon white oak 83014, both 73 years. At the end their projected centres at chest height are about x 2211 and 2535. The silver birch is 83035, 43 years.

At 2560 × 1440, suppressing direct illumination in forest_shadow, haze, shafts and sky glow but retaining the ground return gave these 8-bit display luminances. These are patches of the rendered picture, including any gaps between leaves. They do not measure irradiance. The beech measures almost the same across its width, even at the end. The fern feet are already dark. A uniform reduction in skylight would lose them.

| Window | Opening p10 / median / p90 | End p10 / median / p90 |
| --- | ---: | ---: |
| Beech | 22 / 26 / 31 | 21 / 26 / 31 |
| Beech foot | 16 / 22 / 28 | 8 / 21 / 27 |
| Oak | 5 / 8 / 13 | 4 / 7 / 11 |
| Crown | 38 / 53 / 72 | 31 / 54 / 84 |
| Crown edge | 2 / 40 / 75 | 7 / 71 / 99 |
| Ferns | 3 / 5 / 12 | 2 / 4 / 8 |
| Ground | 2 / 7 / 14 | 2 / 6 / 21 |

The opening beech, five equal columns, gave medians 26, 27, 26, 27, 27. End birch 76, 76, 78, 80, 80. The initial targets are side light on relief, the dark contact at the end of the flare and overlap within foliage. Keep the creek, sun, exposure and haze fixed.

Use the browser's page loop for six seconds of movement with wind time held at zero for repeatability. Count intervals between actually submitted pictures, excluding the first and ignoring skipped callbacks whose elapsed value is zero. Separately sample the GPU timestamp span and pass means at 180 positions including both ends, waiting on the queue after each draw. Allow no capture accumulation, at native resolution. Browser peak is sampled process-tree PSS with a pre-grown stand, excluding growth. Card bytes are renderer allocations. Both are decimal MB. Shared machine, so these are diagnostic runs and cannot certify a performance threshold.

| Baseline | Page median / p95 ms | Above 20 ms | GPU median / p95 ms | PSS MB | Card MB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original, 171 presented intervals | 33.3 / 50.0 | 97.7% | 33.62 / 35.01 | 1304 | 1557 |

GPU pass means in ms were 2.02 selection and packing, 1.35 wood curves, 3.67 near shadow, 2.05 mirror, 1.06 solid depth, 0.21 occlusion, 7.75 leaf depth, 13.35 lit geometry, 0.63 shafts and 0.52 post. On the opening alone, dropping draws in turn from a 35.47 / 35.14 ms pair of controls gave 19.93 without foliage beyond 15 m, 33.11 without near foliage, 31.46 without wood, 34.32 without floor pieces, 34.71 without grass, 34.65 without terrain, 35.05 without water shading. These are last-eleven-draw means from the log. The end sweep stopped before the final control and left no raw timestamp file. The differences overlap.

The first shade study leaves the ordinary scene at zero bank direction. With a woodland bed, the water-facing normals see the strip of sky above the water. Low wood samples the wide shadow map for the ground return. Pockets in the crown and bark attenuate indirect light. The existing occlusion trace sees the leaves and the bed depth. No new pass. Ground direction is a local approximation on the planted bank, not a ray trace of openings. The original beech's sky-only column medians became 41, 27, 16, 19, 18 and the end birch 106, 99, 67, 63, 63. Opening crown median became 37. Fern median with full light fell slightly from 66 to 64. The remaining problems are the smooth root and the flat fern, compared with the broken light and overlapping banks in the creek photographs. The moving page gave 33.3 / 50 ms and 99.4% above 20 ms, GPU 34.19 / 35.55 ms (+0.57 median). PSS peaked at 1957 MB and card allocations at 1834 MB. Same input packets, different runtime refinements, including two outstanding at the end picture. The shader adds no new image allocation. A controlled memory comparison needs the same refinement history. Generation limit guard, shader validation, compile-size guard and both bank tests passed.

### Bark and the distant leaf cost

Use the saved London plane through the package's openTree reader at 83005, age 80. The starter's open-grown neighbour setting (0.138384) put low limbs right across the bend. That trial took 37.65 ms GPU median, 1379.8 MB peak PSS and 872 MB after 100 extra draws and 2.7 s at rest. The card still held 1718 MB. The same tree grown in close company (0.81), with a 1.36 m twig reach and a narrower flare, lets the creek through. The outer beech position now has a 76-year Scots pine. The 73-year oak at the right keeps its ridges with lighter crests, weathering, moss and lichen. Opening oak strip p10/50/90 rose from 15/23/34 to 21/31/47. The foot of the plane still needs litter over its edge. The opening admits more sky over the conifers. A single live draw from the page took the pictures at 2560 × 1440 and 1170 × 2532. Both desktop views had no outstanding refinements. The moving page gave 33.3 / 50 ms with 99.4% above 20 ms, GPU 34.30 / 35.27 ms. The unpaired difference of +0.11 ms is within run variation. PSS peaked at 1314 MB and was below 1 GB at rest. The card held 1717 MB with no work pending. That excess is persistent.

In one turn on the card, compare full and near-only draws on eleven adjacent positions at each end. Repeat the controls in reverse at the end. Suppress the main foliage pixels with a one-pixel scissor while keeping their vertices, both with and without the distant leaves. For single-pass timing, suppress leaf depth and pair the colour pipeline with writable less-than depth in place of read-only equality. This also takes leaves out of ambient occlusion, so this is only a diagnostic.

| Provisional GPU ms | Opening | End |
| --- | ---: | ---: |
| Full, mean of controls | 37.64 | 36.54 |
| Without foliage past 15 m | 20.05 | 20.73 |
| Far share of leaf depth | 8.71 | 7.46 |
| Far share of lit geometry | 6.83 | 6.13 |
| Far share of selection and mirror | 1.98 | 1.98 |
| Far share of depth and lit with scissor | 16.14 | 14.02 |
| All leaves in one pass, whole scene | 34.37 | 32.03 |

Geometry and setup saturate the two passes even with nearly all pixels removed. Pixel and vertex costs overlap. The scissor also changes early depth rejection and incurs state changes, so subtracting to report a negative pixel time would be misleading.

### Choosing the distant groups

At the opening and end, turn the existing projected leaf and group widths down by tree, preserving the full width of close crowns. The existing factor 2 took 33.58 and 36.34 ms in the control. Factor 4 took 23.66 and 26.00 ms, 8 took 19.30 and 22.39 ms and 16 took 18.34 and 21.09 ms. All are provisional GPU times from a single turn. Reject these settings. At 1:1, even 4 broadens sprigs into strokes against the sky. At 8 they break into angular steps.

In another turn, with the same stand, an opening control of 35.69 ms fell to 31.41 with the element alone at 4, and to 26.66 with only the group at 4. On a second residency setting the opening controls were 37.71 and 36.35. Removing the wind allowance beyond 25 cm at rest cost 32.51, with the original shape of the spruce against the sky. At the end the controls were 35.35 and 35.31 and the tighter cull took 31.51. The 610 px threshold on its own retained 1675 MB, no saving.

The next paired whole-path test used the same 153 mature packets and 34 ferns. In the trial, reduce the wind allowance on leaves to 25 cm and on branches to 10 cm, reduce the projected group and shape widths independently by the existing per-tree screen share, and step the near shadow focus by 256 texels with caster counts by texel width. No extra samples. Provisional 1440p page median / p95 moved from 33.3 / 49.9 to 16.7 / 33.4 ms. Frames over 20 ms were 97.2% and 47.1%. GPU median was 32.87 and 23.67 ms, leaf depth 7.21 and 3.55 ms, vegetation 13.24 and 8.74 ms. Shadow cost 3.66 and 4.01 ms. The moving view still changes the occluders, so stabilising the projection alone buys nothing. The spruce against the sky lost fine divisions at this setting. The unaltered culling control and tighter still-air cull differed on average by 0.016 and 0.011 of a byte per channel at the opening and end, respectively. The maximum individual differences were 126 and 76, so this is not a claim of identical output.

The trial retained 1652 MB against 1731 MB for the control. Wood held 682 MB, leaves 330 MB, material textures 268 MB, post and ambient occlusion 229 MB, detail pool 66 MB, terrain and mirror 44 MB, undergrowth 29 MB, tables 2 MB. The browser reached 1309 MB PSS and fell to 962 MB. That replay starts after growth.

Keep the tighter leaf cull for a still woodland. The same frustum and element sphere still include 25 cm beyond the extremities. Wind, a grid pulse or a pushed limb restores the full allowance and changes the selection cache key. The focused six-plane GPU test passed, including switching from still air to wind at the same eye. Both generation guards and the ten selected renderer checks passed.

### Stable shadows in the still stand

The next pair changed two things. The near light uses the fine map's own texels and stem and leaf positions from the resident pages, without following camera-dependent twig detail. The crop moves in steps of 256 whole texels and includes all the trees intersecting it. Direct illumination still uses both cascades. For elements with disjoint levels keep the original screen widths. The spruce now holds its finer divisions against the sky. The bright ground at the plane's foot shifted slightly. Even in the better result the far bank is more uniform than in the photographs and the ground is sparse beside the game views.

| Provisional, 1440p | First trial repeated | Stable base crowns, finer sprays |
| --- | ---: | ---: |
| GPU median / p95, ms | 23.16 / 24.04 | 20.36 / 21.15 |
| Page median / p95, ms | 16.7 / 33.4 | 16.7 / 33.4 |
| Intervals over 20 ms | 43.7% | 27.4% |
| Near shadows, ms | 3.88 | 0.00 |
| Leaf depth, ms | 3.43 | 3.82 |
| Lit vegetation, ms | 8.53 | 9.30 |
| Card after settling, MB | 1651 | 1678 |
| Browser peak PSS, MB | 1281 | 1314 |

The 704 MB of wood on the card includes 27 MB of base wood, 62 MB of resident curves and 615 MB of reusable tessellation space. That last part is transient in content only. The device keeps it. Browser PSS reached 966 MB after settling. The steady map test is in still air with no contacts. Wind, gusts or active pushes resume moving shadows. Neither pair reaches the motion bar.

Paired rerun with the eight standing groups followed by one shared wood output and more aggressive broadleaf grouping. GPU 20.57 → 20.71 ms. The single output made wood take 2.37 instead of 0.96 ms and retained 650 instead of 596 MB in tessellation space. The broadleaf change saved 0.53 ms in depth and 0.59 ms in colour but gave leaves at the left edge of the sky a blocky outline. Drop both changes. Keep the milder widths as a candidate, scaling the two widths on the CPU before creating selection jobs. The new grid and width tests, generation guard, shader size and validation tests passed.

### Floor in the moving view

The bed uses the actual leaf elements for beech, white oak, birch, pine and the plane starter. A later leaf rests on the folded surface below it, with a 0.9 mm shell. Bark flakes, twigs, cones, moss cushions and young plants collect near collars. Grass clumps and herbs thin from 6 to 12 m around the bend, more of them in light and by water. Ground placement, age and seed heads stay fixed in the world.

Same turn on the card at 1440p, stable shadow experiment against the implementation with the dressed bank, in still air. GPU median / p95 went from 20.66 / 21.63 to 20.90 / 21.60 ms. Page median / p95 16.7 / 33.4 for both. Intervals over 20 ms rose from 32.6% to 34.9%. The undergrowth allocation went from 29.31 to 27.15 MB, including fewer of the old large clumps. Total card allocation at rest increased from 1546 to 1672 MB, of which wood alone changed by +134 MB. Peak browser PSS was 1617 and 1287 MB respectively, the latter settling at 932 MB. These figures include residency variation. The 0.24 ms difference covers the whole floor and the move of the width calculation into selection job preparation. It is not an isolated cost for the grass.

At 1:1 there are new layers in front of the plane, with the feet of the grasses and the fallen fragments in shadow. Several heads still read as broken lines. The nearest leaves have pale papery faces. The cushions gather too evenly in places, and the more oblique view below the birch still has streaks across bare soil. The far shore is less regular, but lacks the shrubs of the creek photographs.

Opening first in desktop and portrait, then the end. At 2560 × 1440, 11.37% of the (1550, 1050) to (2550, 1440) bank crop had display luminance under 8, median 22.9. In the (1920, 1130) to (2313, 1347) stone window 11.56% fell below 8 and the median was 19.8. The stone and the open shade need separate illumination from the occluded contacts.

The affected landscape ran in a headless hardware WebGPU browser with the Vulkan flags and the test lock. The eight-tree harness observed partial stands, promotions while growing, seven near tree uploads and 444 of 444 yearly steps presented. All eight final packs matched their requested ages and wood settings. The browser drew a further 45 frames after moving to the end, with no errors.

Single native draws at 180 consecutive poses. Motion-compensated residuals using each preceding luma picture warped into its successor, as above. Full-frame mean 3.93 of 255, 0.971% changing by more than 32. Crown 4.50, mist 5.12, reeds 2.45 and bank 2.78. The largest spike above the mean of adjacent steps was 0.04 for the full frame, 0.14 in the crown and 0.13 on the bank. No isolated large jump. Not proof against shimmer. The crop in the shafts includes moving leaves. Luma residuals are sensitive to newly uncovered surfaces, changes in framing and errors in the flow estimator.

### Light reaching the bank

In the woodland only, the strip of sky over the water and the facing bank contribute to the open hemisphere of the bed, stones, grass and crowns. The contact term still cuts out the light below the litter. Where a near blade faces into the sun, the cascades and the screen test determine direct transmission. Its own crown average was darkening that light again. The closest canopies now differ in internal darkening, leaf normals and vein response. The fern has less blue on both sides, a weaker cuticle reflection, variation in grain and a duller underside. These are material values on the specimens.

Same card turn on the 1440p path in the browser. Provisional GPU median / p95 21.24 / 21.96 → 21.32 / 22.14 ms. Page 16.7 / 33.4 ms both times, 32.6% → 34.2% over 20 ms. Browser peak 1395 → 1285 MB PSS, 957 MB at rest. Retained card bytes 1650 → 1713 MB, including +33 MB for wood and +32 MB for detail slots. The shade itself adds no buffers or pass. The captured runs replay mature tree packets and include the page tick, promotions and uploads. Neither measures peak growth memory.

In the same opening bank window median display luma rose from 22.9 to 34.1, with 4.57% under 8. On the stone 19.8 → 31.7 and 4.87% under 8. End bank 32.4 → 38.5 and 3.13% → 1.05% under 8. The stone has come back and the ferns look olive, although the gap between pale and dark blades is still hard. With 180 native draws the motion-compensated residual averaged 3.99, 0.994% above 32. Crown 4.51, mist 5.16, reeds 2.46 and bank 3.10. Fine edges still sparkle. This misses both the motion and cost requirements.

A separate shader probe wrote red for wood, green for leaves seeing the beam and cyan for blocked leaves. In the opening rectangle (1450, 330) to (1650, 480), all 939 pixels below luma 8 were wood-dominant, as were 85% of the 3903 below 32. The light on the water side of the resolved trunk came after the early return for fine shoots.

Same-run pass omissions, controlled by the mean of the two intact draws either side. At opening and end the grasses cost 0.64 / 0.57 ms and the litter 0.14 / 0.15 ms. Wood took 4.13 / 4.07 ms and the mirror 1.84 / 1.83. Removing distant leaves saved 6.73 / 6.76 ms. With them removed, a single pass for the near leaves saved 0 / 0.43 ms. With all leaves present, drawing them all in one pass saved 0.23 / 1.05 ms. That also changes the behaviour of partly covered samples, so it was not kept. Shadows remained cached during the path.

### The opening birch and three timing limits

Give unresolved shoots the same strip of sky as the resolved wood. No change to the original colour of the shoot, the sun test or the branch geometry. In the opening crop the tenth percentile rose from 25.5 to 28.4 and the share below 8 fell to 1.89%. The beam still has dark wood across it. In the paired pipeline test the extra light cost 0.16 / 0.10 ms opening / end.

One test reduced the motion allowance of wood in still air from 2.5 m to 0.1 m. With spacing of four pixels then 6.5 pixels in the relief, GPU median was 20.37 and 20.16 ms, page p95 33.4 ms for both, and wood held 661 and 663 MB. The difference was too small to justify reducing relief.

Another test split the initial allowance for wood vertices and indices between the eight reusable groups. Their measured demand still raised the allocations as before. One pair reduced wood from 681 to 584 MB, but a second run with the tighter cull and wider spacing still reached 675 MB. Total retained hit 1534 and 1651 MB and browser PSS peaked at 1636 and 1330 MB. A small first allocation also risks cutting off limbs before demand arrives. Keep the original allowance. One of the two material arrays uses ten of sixteen layers, the other eight of eight. Each spare pair of RGBA8 layers with mipmaps takes 11.18 MB.

Two intact GPU readings at either side of a shader substitution averaged 21.56 / 22.32 ms for opening / end. Removing the individual blade offsets, curls and pose gave 20.19 / 20.91 ms. Keeping shape and replacing all blade lighting by one flat colour gave 20.17 / 21.06 ms. Removing both gave 18.80 / 19.67 ms. None is suitable for display. The geometry going through both draws still costs too much. All these times are provisional. The card was locked per turn but the host was shared.

### The bank and the shoal

The stain on the dry stone has a separate cause from the creek. The ray through (2080, 1270) reaches terrain at (29.53, 1.69, 50.03). The stone above it stands well outside the wet sheen, which ends 0.24 m above the water. Dry granite had a 0.40, 0.48, 0.56 multiplier before the cool sky lit it. Give these surfaces a warmer mineral colour, lichen on the sides and less fill at the buried foot. Keep the actual haze. The water body was blue-green and a metre of it transmitted 12% red against 40% green and 45% blue. The woodland now transmits about 26%, 29% and 8%, with the original refraction, caustics, mirror, ripple and sun response.

The knobbed shape is present before the newer plants. CPU picks against the wood of the ferns did not hit it. Projecting the actual leaf bases at 38 degrees puts 32 leaf bases of fern 85233 at (1626 ± 6, 1085–1089) and no others. Turn the view past the same frond by placing this one fern in the shelter behind the plane.

The same stand has 9762 extra woodland tufts compared to an undressed bank, up from 5000. The strip within three metres of the water between z 46 and 56 went from 880 to 2238, the opening by the plane from 373 to 816. Canopy shade is estimated at placement, not read from the shadow map. The opposite shore has 1024 more reed clumps, with individual height and lean. The additional placements take 185152 bytes. Across each narrow grass ribbon a signed offset locates the midline. In the multisampled draw the projected strip widens toward 1.1 pixels, up to four times its width. Alpha to coverage reduces its share of the four samples in the same proportion. No change to grass shape in the single-sample or ordinary meadow view.

With the same five canopy elements and planting, broad blades increased from 8561 to 43527 (5.08 times), with 6221 to 34802 inside six metres (5.59 times). The litter mesh changed from 25219408 to 34114752 bytes and 848092 to 821952 triangles. The buried layer shares midrib vertices and leaves off the stalk and underside. Fresh leaves on top keep the 0.9 mm shell. The distribution favours smaller blades by area. Sampling the outline loses the finest teeth. Each blade carries its own age and signed coordinates for the veins, which fade when they become too fine to resolve. A winding check caught inverted tips on compressed birch blades and the revised triangulation passed it.

A second check wrote a solid identification colour for the fern alone. Its leaves covered the exact black shape. It is the edge of an upright frond. Moving that specimen removed the silhouette and kept the full number of ferns. No geometry or light was changed to hide it.

At native size, comparing opening first, then portrait, then both end views against the creek photographs and game views, the smaller fallen leaves and tufts no longer read as plates on an open field. The water shows the bed in the shallows and the reflected canopy in the channel. The rushes still form a long dark band in places, some dry tips break into dots, and the ground beside the large tree in the end view has streaks. The stone is warmer but the patch of moss across it still has soft edges. Median display luma in the same opening bank window went from 34.1 to 36.3, with 1.78% below 8. On the stone 31.7 to 32.4, 2.27% below 8. The end bank went from 38.5 to 41.2, 0.46% below 8. These are single browser draws, four samples, at 2560 × 1440 and 1170 × 2532 from saved growth packets. Portrait checks framing on desktop.

The moving eight-tree landscape test logged 1266 frames, partial growth, first active promotion at step 136, seven active at step 348 and 444/444 years applied and presented. All eight final full-wood requests matched their prescribed settings. It also drew 45 more frames with the woodland bed. This is a live worker check distinct from the large stand replay. It does not establish that the very first loaded frame always has an active promotion.

| Provisional, one shared-host turn on the RTX 3080 | Lit shoots | Dressed banks |
| --- | ---: | ---: |
| GPU median / p95, ms | 21.32 / 24.23 | 21.83 / 25.72 |
| Page median / p95, ms | 16.7 / 33.4 | 16.7 / 33.4 |
| Intervals above 20 ms | 29.3% | 34.7% |
| Browser PSS peak / at rest, MB | 1913 / 930 | 1275 / 978 |
| Card after settling, MB | 1935 | 1700 |
| Of which undergrowth, MB | 27.15 | 36.23 |

The measured card totals vary with the order and sizes of the tree uploads. Wood held 919 and 729 MB respectively and leaves 380 and 330 MB. Neither drop is a benefit of the change. Load average at the start and end of the second measurement was 5.64 and 6.09 over one minute. This does not meet the frame or card target.

Same-run omissions on the dressed banks. Eleven moving poses near each end, starting with and returning to the intact draw, in reverse order at the second end. Against 22.18 and 22.97 ms total, grass cost 1.18 / 1.09 ms, litter 0.13 / 0.17 ms, reeds 0.41 / 0.48 ms. Suppressing just the blade width calculation and the reduced coverage saved 0.64 / 0.62 ms. The mirror pass itself took 1.77 / 1.80 ms. Without reflected wood, 1.38 / 1.40. Without reflected leaves, 0.87 / 0.85. The mirror already uses the coarsest blade mesh, shares the visible crown prefix with the primary camera and limits the others to 35%. Halving the projected scale for selecting leaf groups in the mirror brought it to 1.62 / 1.61 ms. At one eighth it took 1.63 / 1.59. Keep the reflected silhouette.

A distance limit test kept only the trees inside 35 m of the mirror camera, down from 220 m. Median reflection time fell from 1.82 to 0.55 ms, with 20.42 ms for the frame, but open sky took the place of the overhanging green crown across most of the creek. Rejected.

### Small movements across the bank

I turned the opening camera by a tenth of a pixel at frame centre forty times. A pulse here means that displayed luma rises then falls, or falls then rises, by more than 24 of 255 in both steps. These figures are percentages of pixel triplets. They locate the most unstable edges and include any genuine detail smaller than the motion. The measurement uses the native four samples, in still air.

| At 1440p | Unadjusted blades | Grass width and coverage | Also test twig coverage down to one sample |
| --- | ---: | ---: | ---: |
| Straw | 0.5837 | 0.2404 | 0.2402 |
| Blades | 0.1393 | 0.0891 | 0.0889 |
| Bank | 0.1586 | 0.0834 | 0.0831 |
| Birch | 0.4517 | 0.4517 | 0.2132 |
| Far shore | 0.0019 | 0.0017 | 0.0017 |

The renderer widens nearby shoots to about a pixel but treats that whole width as opaque. A depth-mask experiment used the projected diameter to choose one to four samples with the shading draw matching stored depth. It cut the bright reversals in the birch by 53%, but removed much of the silhouette of the twigs. The opening birch median changed from 88.5 to 116.1. A second trial with at least two samples gave 0.2646% on the birch.

Over the 180 poses the motion-compensated full-frame residual went from 3.99 to 4.08 of 255, with 0.994% to 0.983% over 32. Crown 4.47, mist 5.07, reeds 2.94 and bank 3.68. The last two were 2.46 and 3.10 before the denser planting. More visible edges and disocclusions also contribute here. Neither test certifies the motion criterion. A reference at twice the size and the windy comparison remain to be done.

Narrow tests passed, including folded margins, grass centres, clumps, shade, gaps, drift, the generation limit guard, shader size and shader validation. Two inventory and measurement helpers are outside these checks.

At two samples the opening birch median was still 110.1. Some hanging shoots disappeared into the sky. The paired live GPU median changed from 21.82 to 22.19 ms, with 33.2% to 37.4% of page intervals above 20 ms. Keep the grass correction. Leave both wood trials out, since the lost connections and the extra cost need addressing together.

### Where each endpoint spends the frame

Local build 086ce9352, one RTX 3080, 2560 × 1440, four samples, still air, same grown trees. Provisional hardware timestamps in a locked turn. Two groups of fifteen draws about each endpoint, separated by the omissions in forward then reverse order. Alternate a 0.0001 step of the path with the endpoint to avoid measuring a stationary selection cache. The shadow maps were already current. The moving view updates the curve output of individual groups, so the particular group rebuilt at either endpoint affects curve time.

| GPU work, ms | Opening | End |
| --- | ---: | ---: |
| Selection and packing | 1.44 | 1.33 |
| Curve tessellation | 1.74 | 1.28 |
| Cached shadows | 0 | 0 |
| Reflections | 1.75 | 1.76 |
| Solid depth | 1.21 | 1.13 |
| Leaf depth | 4.01 | 4.53 |
| Ambient occlusion | 0.21 | 0.22 |
| Lit vegetation | 10.42 | 10.92 |
| ↳ leaves | 4.95 | 5.26 |
| ↳ wood | 3.40 | 3.65 |
| ↳ terrain and ground cover | 1.84 | 1.95 |
| ↳ of that, grass | 1.03 | 1.04 |
| Shafts and reconstruction | 0.62 | 0.62 |
| Glow and final composite | 0.51 | 0.51 |
| Whole span including gaps | 22.58 | 22.89 |

Within the shared lit pass, estimate each contribution by omitting just those draws, keeping their depth. Their sum need not equal the intact pass. The multisample resolve is part of the shared pass. With only the sky left in it, that pass took 0.14 / 0.12 ms.

| Distance | Opening triangles | Depth + lit, ms | Hidden | End triangles | Depth + lit, ms | Hidden |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Below 15 m | 792978 | 0.52 | 57.9% | 2081904 | 2.15 | 41.5% |
| 15 to 40 m | 1931660 | 1.80 | 64.7% | 2137554 | 1.68 | 71.7% |
| 40 to 100 m | 5687150 | 5.79 | 89.0% | 4859224 | 5.18 | 91.7% |
| Beyond 100 m | 841464 | 0.85 | 95.9% | 755950 | 0.78 | 95.7% |

Read the indirect arguments on the actual main leaf draws. Count each instance's triangles once. Both zero-cut controls returned zero triangles. Measure cumulative distance limits on the leaf centres, subtract the earlier band and keep the mirror intact. At each limit subtract the lit pass without leaf colour from the same pass with it, and add leaf depth. A separate replay against the final depth, tagging each draw and packed leaf, read all four samples at each pixel. Hidden here means all the triangles in an instance for which no sample survived. Triangles in partly visible instances are counted on the visible side. This includes instances falling between samples or outside the view, so it overstates the potential savings from testing depth alone. The complete opening had 333470, 682300, 623268 and 34124 triangles in contributing groups. At the end these counts were 1217994, 604864, 403336 and 32644.

Start with the 40–100 m band. The renderer already draws the finest levels of each element first and prepasses all but blossoms and heavy elements. Trees excluded from the view submit no main leaf geometry, yet may affect shadow or reflection and a visitor can turn around. Reprojected depth alone would also miss what the moving eye reveals. For the first trial, smoothly reduce how large a group counts for opening into its children from 40 to 52 m. At half size this took 18.50 / 19.22 ms. At 15% it took 17.07 / 17.89 ms. A path trial at 15% reached 16.53 ms GPU median, 16.7 / 16.8 ms page median / p95 and 3.2% above 20 ms. It retained 1626 MB and broke the silhouette of sprays against the sky into straight bars. Reject this setting.

### Keeping the spruce outline

Keep the ordinary projected size for the first 26 m. Ease the apparent size used in the existing group split down to 8% by 40 m through the haze. Leave the upper sprays fine from 0.24 vertical rise per metre of range, tapering the effect down to 0.192. Use 45% for the mirror. Turning the head does not rotate that elevation test. This is an approximation to the skyline. A lower hill or a view from above may put coarse sprays against the sky. The four-sample draw, the actual grown trees and the resolution stay the same. The new costs and settings apply to the woodland floor view.

At the earlier 34–45 m transition and a lower start for protecting the sky, the median was 17.12 ms, 7.3% of intervals above 20 ms and 1504 MB allocated at rest. Saving the whole needle class had cost 20.90 ms and 29.8%. Pushing protection up to 0.207–0.255 got to 16.29 ms and 2.6% but lost the fine lower third of the sprays. Inspecting both browser sizes at both ends, the selected setting keeps their irregular outline. Some lower groups are still denser and simpler in the haze.

Cull whole offscreen grass clumps before bending them. After loading, trim the unused tail of the atlas arrays and rebind the cutout view, keeping all occupied slots where they were. The atlas went from 268 to 190 MB. Allow 1/32 spare in wood output buffers and keep standing groups for small camera steps inside their margin. A larger demand still grows the buffer. The growth guard, shader size and validation, standing group and leaf tests passed. Three drawing tests passed on the card, including pixel equality across the atlas trim and the split counts near and against the sky. The wind restoration check now holds woodland grouping constant before comparing the calm and windy views, then returns to the ordinary grouping and checks the original count too.

Provisional RTX 3080 at 2560 × 1440 on the shared host. Before, 21.83 / 25.72 ms GPU median / p95, 16.7 / 33.4 ms page, 34.7% above 20 ms. After, 16.53 / 17.12 ms GPU for 180 draws and 16.7 / 16.8 ms over 341 page intervals, 3.5% above 20 ms, worst 50 ms. Load average 3.98 to 3.76. Browser PSS peak 1289 MB, renderer allocations 1443 MB on the path and 1481 MB after settling. This leaves little room for further additions. This comparison is between separate locked turns and needs a quiet repeat.

On the same 180 positions the mean motion-compensated residual fell from 4.083 to 4.008 out of 255. The share above 32 fell from 0.983% to 0.948%, from 0.778% to 0.707% in the crown and 1.330% to 1.258% in the mist. The reeds and bank were unchanged at 0.007% and 0.762%. This includes disocclusions and tracking error. The separate live eight-tree asynchronous check applied and presented all 444 steps, with seven uploads and near trees visible while others still grew.

### Ground at the bend

At desktop end, rays through (1670, 1120), (1780, 1085), (1890, 1150) and (2080, 1140) land 15.6, 15.6, 10.9 and 10.1 m from the litter bed centre. Its radius was 9 m. The XZ projection shortens distance along the slope by only 3–7%. A pixel down the slope spans 64, 64, 32 and 26 mm respectively, so this grazing angle reduces a flat blade to a stripe. Only isolated, pressed blades and long sticks reached the bend. Continue the pockets of curled blades between roots and the same tufts and herbs along the water. The bed overlaps these pockets, thinning toward the gravel. Keep the projection.

The first trial looked grassy all the way to the creek and added 0.54 ms. A thinner one added 0.18 but left an open seam. Start the overlap sooner. The selected pair took 16.68 / 16.96 ms GPU median and 17.19 / 17.54 p95. Browser median 16.7 both, p95 33.3 / 33.4, 6.3 / 8.6% above 20. PSS 1391 / 1403 MB and card at rest 1479 / 1488. Both measurements missed the interval target in this turn. An isolated reduction in the subdivision of broad blades after 15 m still cost 16.78 ms and doing it to all leaves took 16.96. Neither is kept. Bank placement and drift checks, both guards and all 16 selected renderer checks passed. At full size individual patches of bare ground under the plane can still streak at grazing angles. The larger orange patch above the birch is broken up into islands of short herbs, grass and litter.

### Gaps across the reeds

The two sowings filled each other's gaps. On the facing bank the first bed had high vigour at z 36–38 m and the second at 39–42. Cut through both after planting. Give the thinnest end of a backlit stem more transmission where direct sunlight reaches it. In the end view, patches of gravel and stones separate short groups of reeds. The shaded tips on the left remain dark. Combined placement now passes the gap and height checks. The guards and 17 selected renderer tests passed.

Shared turn, before / after. GPU 16.57 / 16.94 median and 17.23 / 17.51 ms p95. Page 16.7 median in both, p95 16.8 / 33.3 ms and 3.5 / 8.6% above 20. Browser 1401 / 1347 MB. Card at rest 1486 / 1494 MB. Only 0.08 of this 0.37 ms difference was in the lit pass. The unrelated leaf depth pass alone moved 0.19 ms. The quiet check remains necessary.

### A darker reflection in the channel

In the woodland extend the existing four samples of the mirror across the reflected ripple as the channel opens out. At low to moderate radiance, mix up to 42% toward the luminance and reduce the reflected light by up to 29%. Keep the bright opening and direct sun glints. Over the first 2.5 m, shorten the refracted path over the shoal. The effect is slight under the strongest reflection. Bed colour shows near the foot of the stone, but individual submerged pebbles there remain hard to pick out. No added pass or texture. The guards and 17 selected renderer checks passed.

Same turn before / after. GPU 16.53 / 16.67 ms and p95 17.18 / 17.15. Page median 16.7 both, p95 16.8 / 33.3, 3.5 / 6.3% above 20. PSS 1334 / 1421 MB and card at rest 1489 / 1481. The shared lit pass went from 7.72 to 7.77 ms. In the earlier reed pair the same unchanged control now took 16.53 ms instead of 16.94.

### What made tips blink

The final row of each tuft was one point. The two edges below it shared the light over a wider strip, but at the point the shader returned to full coverage. Interpolation then made the finest part of a thin blade the brightest. Taper the point's share as it falls below a pixel. Widen the strip toward 1.7 pixels with at most six times its original width. Reduce transmitted light where a thin blade has little coverage. Only the multisampled woodland tufts supply these offsets. Let grass sink into the distant ground from 21 to 44 m, and reach the lower crown's group setting of 5.2% from 26 to 34 m. Tests also tried relaxing the split above the horizon for broad sheets. Their blocky outer shapes ruled that out. Keep full protection for high sprays.

Same tenth-pixel pan and pulse definition as before. Values are percent of triplets with a reversal over 24 in both steps.

| Region | Before | Taper alone | Combined |
| --- | ---: | ---: | ---: |
| Straw | 0.2686 | 0.0658 | 0.0395 |
| Blades | 0.0891 | 0.0247 | 0.0171 |
| Whole bank | 0.0884 | 0.0279 | 0.0209 |

The final build repeated the combined result. The birch remained at 0.4413% against 0.4414%. The spruces changed from 0.0073% to 0.0078%. Some thin dry stems still break up, and the shaded grass is slightly darker. The bright pinpoints are much less frequent. Comparing both browser sizes at both endpoints, the irregular spruce silhouettes remain visible. In the 180-position walk the full-frame mean residual went from 4.083 to 3.692, and the fraction above 32 from 0.983% to 0.816%. In the crown, mist, reeds and near bank the new fractions were 0.707%, 1.263%, 0.0057% and 0.395% respectively. The bank was 0.762%. These are still-air measurements of motion-compensated difference, not a substitute for comparison to a twice-resolution reference with and without wind.

| Provisional, full 1440p, four samples | Before tips | Combined | Repeat with closer memory sampling |
| --- | ---: | ---: | ---: |
| GPU median / p95, ms | 16.56 / 17.17 | 16.56 / 17.17 | 16.93 / 20.20 |
| Page median / p95, ms | 16.7 / 33.3 | 16.7 / 16.8 | 16.7 / 33.3 |
| Page intervals above 20 ms | 5.4% | 2.6% | 5.4% |
| Longest interval, ms | 50.1 | 50.1 | 66.7 |
| Browser PSS peak, MB | 1483 | 1517 | 1504 |
| Renderer bytes after settling, MB | 1492 | 1483 | 1489 |

The first pair used a single turn, with one-minute load 6.82 to 4.49 on the second draw. A repeat sampling PSS twice a second instead of once per two seconds saw the highest value 11 seconds from launch, while preparing the views. During the six-second path it stayed near 1000 MB. This replay loads saved growth packets, then visits the viewpoints to prepare close wood. It does not bound peak memory during independent live growth. Card values count renderer allocations, not driver allocations. The final pair meets the interval budget in one run and misses it on repeat. Neither peak browser measurement meets 1500 MB. Check the pre-walk peak and repeat in the quiet slot before making a performance claim.

The growth and shader guards, 18 selected renderer checks and all three targeted card checks passed, including near and sky leaf counts. The eight-tree worker check presented all 444 steps in a moving view with seven promotions, 1036 frames and the expected full wood assignments. The large views use the same shader build and geometry settings with the saved growth packets. The page checks covered both desktop views and portrait on desktop. These provide no evidence of phone hardware speed. Each comparison opened all eight native-size pictures. The measured scene and path are still set by the browser study. The public entry, growth handoff and recording are separate work.

## Quiet walks and staging close wood

29 Dec 2026. Start from `8cba8c6e7` and its saved growth packets. In a fresh headless WebGPU browser open the full stand, prepare the near meshes at end, middle and opening, and select entry resolution. All runs chose native 2560 × 1440 with four samples. Move through the entire bend in six seconds with the still air held fixed. Count positive page presentation intervals within the move, excluding the interval leading into it. Separately time the first to last GPU pass of 180 evenly spaced poses using timestamps. Wait another 60 draws, then stop drawing and measure rest. This isolates the standing path. It does not measure the peak of growing the whole stand from seed or a network cold start.

The three baseline walks and the extra control shared one exclusive card turn. The desktop was on. Load averages began at 6.69 / 6.25 / 5.69 and the one-minute value during the walks ranged from 5.69 to 7.06. The browser was the only new graphics process. A 66.7 ms interval in walk 1 warranted a repeat. It recurred in the control with no competing job visible. No walk has been omitted.

| Walk | GPU median / p95 ms | Page median / p95 ms | Page above 20 ms | Longest ms |
| --- | ---: | ---: | ---: | ---: |
| 1 | 16.57 / 17.20 | 16.7 / 33.3 | 21/330 · 6.36% | 66.7 |
| 2 | 16.83 / 17.41 | 16.7 / 16.8 | 14/339 · 4.13% | 50.0 |
| 3 | 16.59 / 17.17 | 16.7 / 16.8 | 12/341 · 3.52% | 50.1 |
| Control | 16.73 / 17.28 | 16.7 / 33.3 | 21/332 · 6.33% | 66.6 |
| Staged 1 | 16.45 / 17.01 | 16.7 / 16.8 | 14/339 · 4.13% | 66.7 |
| Staged 2 | 16.44 / 16.99 | 16.7 / 16.8 | 8/345 · 2.32% | 50.1 |
| Repeat 1 | 16.69 / 17.33 | 16.7 / 16.8 | 12/341 · 3.52% | 50.1 |
| Repeat 2 | 16.50 / 17.06 | 16.7 / 33.2 | 17/335 · 5.07% | 66.7 |
| Repeat 3 | 16.78 / 17.29 | 16.7 / 33.3 | 27/327 · 8.26% | 50.0 |

All nine walks had zero GPU spans over 20 ms. A second process took 1,150 MiB during the first staged rest period. Repeat the trial with that allocation resident and idle. The first two staged walks began at one-minute load 6.11, the three repeats at 6.09.

| Decimal MB, startup peak / rest | Browser process tree PSS | Renderer allocations | Driver charge to browser on card |
| --- | ---: | ---: | ---: |
| 1 | 1473 / 1029 | 1432 / 1456 | 2306 / 1897 |
| 2 | 1504 / 1013 | 1430 / 1454 | 2271 / 1899 |
| 3 | 1469 / 986 | 1428 / 1452 | 2261 / 1892 |
| Control | 1433 / 979 | 1439 / 1455 | 2195 / 1894 |
| Staged 1 | 1178 / 973 | 1421 / 1438 | 2290 / 1817 |
| Staged 2 | 1194 / 996 | 1438 / 1455 | 2374 / 1891 |
| Repeat 1 | 1189 / 997 | 1448 / 1464 | 2314 / 1905 |
| Repeat 2 | 1158 / 997 | 1441 / 1458 | 2389 / 1899 |
| Repeat 3 | 1178 / 977 | 1426 / 1442 | 1901 / 1886 |

Sample PSS and per-process graphics memory roughly four times a second. Rest uses the median from 1 to 3.3 seconds after the last draw. A sampled peak is a lower bound. Renderer allocations alone miss a substantial part of the charge on the card. The card limit remains unmet even at rest.

The browser peak came while workers grew the close trees again. Stage two requests including those waiting for upload, keeping the earlier scheduling while trees are still growing. Preparation did 13 uploads instead of 19, still reaching 5, 8 and 9 active full meshes at the three poses. The path itself has no further uploads. Staging brought browser PSS inside 1500 MB, with walk peaks of 982–998 MB. Page intervals still exceed the 5% allowance on some runs. The worker and entry resolution tests passed, 29 checks.

## Grazing soil and the facing crowns

At the end, to the right of the plane, the slope factor at (2460, 965) is 1.00 but the horizontal and vertical pixel footprints are 5.7 and 68.4 mm. At (2450, 1100) they are 3.7 and 26.3 mm. Fade the fine noise, flecks and painted fragments toward their mean as the viewing angle drops below a quarter in cosine to the ground normal. Leave broad moss, raised litter and the gravel at the shore. In the 150 × 130 patch at (2390, 980) the mean absolute difference across rows fell from 4.69 to 2.33 out of 255. The patch is darker and softer, with a few broad bands still visible between the grass. At (2420, 1140) it changed from 4.71 to 4.22. The paired GPU medians were 16.56 and 16.87 ms, but a disturbed second walk at load 15–18 had p95 20.07 and a page gap of 83.3 ms. The repeat intact control below took 16.52 ms. No saving claimed.

In the opening, colour the actual shaded leaf pixels by camera range before postprocessing. In 545 × 205 at (85, 150), among pixels with the largest channel above 80 and leading the next by over 75, 91.8% belonged to 25–40 m, 0.3% nearer and 7.9% farther. In the whole upper left 870 × 708, the middle band accounted for 81.3%.

Probe one level finer on the broad sheets by doubling their projected group width from 25 to 40 m with 4 m shoulders, leaving the existing candidate list, mirror and disjoint sprays unchanged. Compared in one turn with the intact control. At opening, 428072 → 442886 foliage instances. In the smaller window 25.1% of pixels changed by more than 16 in some channel. Individual gaps are smaller. The broad planar faces are still evident. GPU median / p95 16.52 / 17.09 → 17.10 / 17.69 ms, including +0.28 ms leaf depth and +0.26 ms lit vegetation. Page share above 20 ms 3.9% → 7.6% with longest gaps 83.4 and 50.1 ms on the busy host. Keep the original level pending recovery of frame budget. No test-only shader override ships.

## Stem coverage and the empty canvas

At 1440p, repeat the forty 0.10-pixel steps with the same growth packets. The widened grass alone (1.15 px half-width, up to 8 times the physical width, earlier taper to the tip) took the rate of luma reversals over 24 in the straw window from 0.0429% to 0.0393%. A single out of four sunlit samples can still outshine the entire unresolved stem. In the next matched trial ease direct, transmitted and specular sunlight down as the covered fraction falls from 0.86 to 0.13. Keep ambient light. This applies only to the multisampled woodland grass. The mean step in the straw window fell from 1.839 to 1.314, p99 from 26 to 18. Strong reversals fell from 0.0429% to 0.0304% in straw, 0.0173% to 0.0133% in the blades and 0.0212% to 0.0178% over the bank. The birch and spruce windows held at 0.4407% and 0.0087%. The grass is slightly darker. Fine stalks and a few bright dots remain.

An empty 2560 × 1440 canvas in the same headless shell used 35 MB of card memory before WebGPU. With the same adapter, timestamp feature and preferred canvas format, doing only a clear at each refresh for 150 frames, peak and rest both measured 78 MB. Removing the entire 78 MB from the staged walks leaves 1739–1827 MB at rest, and up to 2311 MB during preparation. This subtraction is indicative. It does not tell how much of the additional charge is persistent backing storage, upload memory or allocator retention. The empty page alone cannot explain the excess.

## Frame headroom and long main-thread draws

Keep the stand, four samples, full page size and the six-second walk. For this diagnostic only suppress draws in the mirror. In the same browser interleave three controls and three omissions (A B B A A B), warming up at the opening. Time 60 GPU poses per walk separately. With GPU p95 at 17.70 / 17.98 / 17.92 ms, 6.33 / 12.94 / 14.14% of page intervals exceeded 20 ms. Without the 1.64–1.66 ms reflection, p95 fell to 16.20 / 16.11 / 16.23 ms and the late shares to 4.17 / 2.94 / 4.50%. In the second and subsequent walks, returning to the opening could carry two uploads into a walk.

Repeat the interleaving in one turn, draining pending work at the opening. Omit the grass as well as the reflection to reach the proposed 15.3 ms p95. Count 48 GPU poses per walk. No in-walk uploads. One-minute load 16.86 to 10.98.

| Walk | GPU median / p95 ms | Page median / p95 ms | Over 20 ms | Max page ms |
| --- | ---: | ---: | ---: | ---: |
| Control 1 | 16.75 / 17.38 | 16.7 / 16.8 | 3.22% | 50.1 |
| Omission 1 | 14.11 / 14.81 | 16.7 / 16.8 | 2.94% | 50.0 |
| Omission 2 | 14.10 / 14.77 | 16.7 / 16.8 | 3.25% | 66.6 |
| Control 2 | 17.01 / 17.67 | 16.7 / 33.4 | 14.01% | 50.1 |
| Control 3 | 17.01 / 17.63 | 16.7 / 33.4 | 14.01% | 50.0 |
| Omission 3 | 14.22 / 14.92 | 16.7 / 33.3 | 5.42% | 66.7 |

Headroom helps, but even 14.8 ms does not bring the late share down to 1–2%. The gaps near 2.25, 2.67, 3.05, 3.62, 4.20, 4.55 and 4.90 seconds correspond to 36–91 ms CPU draws. In a 180-pose follow-up, tracing the calls around the draw isolated nine stalls at indices 66, 67, 79, 90, 106, 125, 131, 135 and 145. The CPU spent 36–46 ms before the first graphics command, immediately before preparing curve or foliage buffers.

Only the 34 ground ferns used synchronous recipes. On admission to a close slot, each recipe passes through the full grower again. In the first pair change only these placements to the worker stream. Worst draw on the CPU 59.5 → 10.4 ms, longest page interval 83.3 → 33.4 ms. At load 16–17, GPU median / p95 17.04 / 17.62 → 17.39 / 17.69 ms and page above 20 ms 16.6 → 17.3%. The two extra prewarm candidates compete for sixteen places. The streamed version made 14 additional uploads during the move, still had a pending mesh after 60 more draws and held 1540 MB. Reject it.

Retaining only each fern's generated mesh preserved every byte of the two endpoint pictures. The nine long CPU draws fell from 35–42 to 22–29 ms. Packing each promoted crown still happens on the draw thread. GPU median / p95 16.46 / 17.07 → 16.49 / 17.08 ms. Longest page interval 50 → 33.4 ms, share above 20 ms 2.6 → 2.9%. Both made 13 streamed uploads before the walk and none during it.

In a third pair keep just the encoded detail and the leaf element alongside the resident plant. Use the optional sixth argument of WebForestRenderer.addTree only for these 34 ferns. With load 8.23 → 10.27, the nine long draws (38–48 ms) disappeared. Worst CPU draw 47.7 → 4.9 ms across 180 poses. Page median / p95 16.7 / 33.4 → 16.7 / 16.8 ms, longest interval 83.4 → 33.4 ms, above 20 ms 24/315 → 10/350 (7.6 → 2.9%). GPU median / p95 16.62 / 17.15 → 16.55 / 17.15 ms. Both endpoint RGB readbacks match byte for byte. No pending work after the walk and 13 streamed uploads each, all before the walk.

This moves work to placement. The probe reported the stand ready after 6.97 → 8.65 seconds, a cost of about 1.68 s in this pair, including all other startup variation. Sparse browser peak samples were 1081 → 1067 MB, renderer allocation at rest 1464 → 1465 MB. The sampling does not bound retained host bytes or driver usage. This pair supports the removal of CPU stalls. It cannot settle the quiet budget.

## On the 0.7 renderer

Joined `cbdbaf723` and rebuilt all 153 trees from seed in the browser, 8615 simulated years, saving their packed growth and neighbour histories off the card. The probe reported completion after 70.46 s. Four focused drawing tests passed on the card, covering frustum rejection, skyline grouping, detail admission and eviction, and compaction. The live eight-tree landscape passed 444 streamed growth steps with async near detail and then drew the creek bed. The generation guard passed both checks. The renderer passed 19 checks including all shader validation, compile sizes and comparing every array of the retained detail on repeated promotions.

One joined walk, 29 Dec 2026, 06:11 CET. Headless WebGPU on the RTX 3080, 2560 × 1440 native, four samples, pose, light and wind as in the quiet walks. One-minute load 14.53 to 11.50. GPU median / p95 / worst 16.65 / 17.18 / 19.70 ms with zero spans over 20 ms in 180 poses. Worst CPU draw 4.0 ms. Page median / p95 / worst 16.7 / 16.8 / 33.4 ms with 7/353 over 20 ms (1.98%). Thirteen streamed uploads before the walk, none on the move, no pending work at rest. Sparse browser PSS peak 1137 MB. Renderer 1450 MB at rest. No new driver measurement. This is a functional check under load, not a comparison with a different card turn.

The opening and end still show the arch, pale birch, lit bank and dark water. Small gaps and large leaf faces remain in the facing trees. On the near bank, horizontal marks between the tufts and a few bright blades remain visible. No claim of a final motion pass. The open spec still needs a consumer of the composed planting and covered entry in the ordinary page. The study's temporary measurement hooks are not in the shipped module.

The clean module passed `npm run typecheck` and 57 tests in the seven focused landscape and browser capture files. The full local drawing gate and the pull request Tests run remain separate checks.

## First review of the 0.7 draft

Three readers of `e77201a05` returned NEEDS_WORK. Contracts S1 and integration S1 showed that a reed with nonfinite tint can disappear while thinning. Check supplied layers before changing them and keep validation at upload. Correctness S1 identified the ripple band, shoreline strength, highlight compression and glint leaking to the growing valley. Limit them to the woodland floor. Correctness S3 and integration S2 concern the group and shape thresholds in the pipeline description. Correctness S2 is declined. The host explicitly approved the fog correction on lone trees after inspecting them. Retaining the extra square of visibility would attenuate scattered light a second time.

Two generation guards and 20 renderer checks passed, including the malformed reed case and validation of all shaders.

## Both shores

29 Dec 2026. Compare the 0.7 opening and end from `e77201a05` at the same 2560 × 1440 poses. The original supplemental sowing followed only the bank nearest the bed. Seed both waterlines, varying spread and vigour in whole colonies with more growth where there is an opening or moisture near the channel. Thin the original meadow in deep shade and fade woodland blades from 19 to 28 m. Keep the same four folded ribbons and ripening culm per tuft. Broaden the blades, increase the reach of the outer rows and let their tips droop. Retain the same triangle count per tuft. The ground cover between blades favours the meadow in openings and the existing humus and litter under the canopy.

The first trial had a convincing near strip but a flat green patch across the channel. The planting's circular falloff and the shader's distance fade overlapped there. Fade the banks along the stream instead, and vary the near strip with a second field of hollows. The earlier 25–40 m group trial took another 0.58 ms and retained visible facets. The joined control's 16.65 ms does not justify that cost. Keep its group thresholds.

The bright lines at the feet of the facing reeds follow the shallow eddy mask in the water shader. Skip that froth layer in the woodland pool only. The ripple, reflection, shallow bed and wet ground calculations stay in place. Two generation checks and 22 renderer checks passed on this build.

At `9449e39b5` four targeted drawing checks passed, as did live eight-tree streaming through all 444 steps and the subsequent bank draw. On the separately regrown 153-tree study the opening and end had 428072 and 376327 selected leaf instances. Both pictures used one native-size draw. At 1:1, grass covers the slope behind the near ferns and the opening on the opposite shore. The eddy lines are gone. A few blades still have angular tips and there are streaks on the exposed ground by the plane. The opposite grass looks fine and dark. The before and after page keeps native PNGs and can show matched crops on each shore. No speed result from these stills.

## Patches, reflections and light over the facing bank

29 Dec 2026, 06:37 CET. One locked walk of the approved banks at `9449e39b5`, identical draw settings to the joined walk. One-minute load at start of the turn 9.76, during the measured section 8.78 → 7.57. The page delivered 354 intervals, median 16.7 ms, p95 16.8 ms, worst 33.4 ms, 6 over 20 ms (1.69%). The 180 GPU spans took 16.62 ms median, 17.17 ms p95, 19.36 ms worst and none exceeded 20 ms. Thirteen uploads before the walk, none during it. These separate walks do not isolate a change of a few hundredths of a millisecond.

Browser PSS peaked at 1133 MB on entry and 938 MB during motion, returning to 958 MB. Renderer allocations reached 1424 and 1441 MB, then held at 1441 MB. Excluding processes present before launch, the graphics driver charged 2277 MB at startup, 2041 MB walking and 1887 MB at rest. The whole browser's card charge still exceeds the 1500 MB target. No new graphics workload joined the test.

The facing blots vanished in the same opening with only volumetric fog off. Stones, reeds, shadow maps and ambient occlusion were all still present. The blots cross both trees and soil. A quarter-resolution ray's 24 visibility probes all used one fractional offset. Test two half-step probes per interval with a different phase at each step in woodland. Reuse density, extinction, texture extent and reconstruction. The twig shadow filter is unchanged.

Sampling the reflected picture directly in place of the four offset reads removed the lattice in the opening and exposed very sharp crown edges. For woodland only, combine adjacent texel pairs in each axis into one continuous, separable 1,4,6,4,1 footprint moving with the ray. The nine linear reads shift their positions and weights together. A numerical check of 101 subpixel phases × 101 spreads recovered the linearly interpolated weights with maximum absolute error below 5e-16 in double precision.

The grass uses the existing two-by-three-metre age field and ground shade with an extra weight for proximity to water. Vary height, maturity and lodging per colony, darken the greener blades and put a dry sheath on older stems. No extra blades, buffers or passes. The grass follows shade around the trees. The individually placed ferns do not have a separate exclusion mask.

At the opening, in 300 × 170 from (1250,780), the mean absolute difference from four neighbours four pixels away falls from 3.62 to 2.68 display levels out of 255. Mean brightness remains 100.09 → 100.15. In 50 × 15 at (1260,837) over the most conspicuous dark spots, standard deviation falls from 6.99 to 2.98. Some fine mottling remains. At the bend the grass still reads as a continuous ribbon in low sun, with breaks and shorter green patches below the birch. The difference is subtler along the water. Isolated pale seed heads still catch the eye.

Read the uncompressed opening at 42 successive 1/60 s water times, both fixed and advancing along the first 41/360 of the path. In the 300 × 200 reflection at (400,1130), compare neighbouring frames using (R + 2G + B)/4. Hold wind strength at zero in both runs. No changes to camera, scene or time between variants. Across 2,460,000 comparisons per row, moving water alone gives temporal RMS 0.308 → 0.187 levels, with motion along the path 2.990 → 2.295. The share changing by over 20 levels with the moving camera falls from 0.240% to 0.056%. Correlation of the high-frequency component (subtract the four adjacent pixels' mean) at (5,2) and (2,-5) pixels moves from +0.081/+0.055 to −0.022/−0.008. The regular crossed pattern gives way to a softer crown, at the cost of some fine detail. This checks moving water locally. It does not settle R9 over the whole view.

Both generation guards and 23 focused renderer checks passed. Five GPU checks passed including thin fog edges. The eight-tree streaming harness presented all 444 steps with promotions during growth and kept drawing after installing the bank.

06:47 CET. A separate locked check with the three changes at one-minute load 19.44 → 17.44, up from 8.78 → 7.57. Page median / p95 / worst 16.7 / 16.8 / 33.4 ms with 15/345 (4.35%) over 20 ms. GPU 16.93 / 17.50 / 19.66 ms, 0/180 over 20. The page meets both timing criteria. The separate GPU median is 0.23 ms over a display interval. The mean leaf depth pass alone changed from 1.52 to 1.69 ms. Whole vegetation 7.86 → 7.95 ms, reflection draw 1.59 → 1.63 ms and sunbeam march 0.20 → 0.20 ms. Reflection filtering runs in the vegetation pass. Neither run isolates a shader cost. Browser PSS 1132 MB peak and 922 MB resting, renderer 1458 MB peak and resting, graphics driver charge 2289 MB peak and 1888 MB resting. Only the test browser joined the card. The camera path had no uploads.

## Paying for the grass

29 Dec 2026. The accepted reference is `82f34daff`. In a temporary browser probe, alternate three walks of 48 poses with three omitting grass alone (A B B A A B). In the vegetation pass, median of paired differences 1.34 ms with the refined sward and 1.28 ms with the previous one. One-minute load 17.53 → 15.80 and 13.63 → 11.56. Across repeated walks the leaf depth and mirror passes sometimes varied by over 1 ms independently of the grass. Treat these as per-pass estimates.

Use eleven moving poses near each end in opposite orders between two intact draws. A reduced viewport of 480 × 270 in the mirror saved about 0.60 ms in that pass. Leaving out every other reflection could at most average about 0.80 ms of its draw time at the cost of tracking a moving image. Reject both. The entire sunbeam march costs 0.20 ms. A deliberately generous slice through the foreground tree projected out into the wood removed about 0.23 / 0.40 ms from leaf depth but included visible leaves. A distance cut to 12 m on blades in the shader hardly changed cost. Dropping the count from 68,286 to 15,099 before drawing instead saved 0.92 / 1.04 ms in vegetation. These are bounds and diagnostics only. The first probe stopped at an invalid timestamp on a temporary fog variant. Leave the full march in all measurements.

Use two walks of 180 matched positions in the browser at 2560 × 1440, four samples, native scale, settled detail in still air. A temporary pass wrapper alternates whole instance buffers and the selected spans of those same buffers. Reverse the order for the next walk. The GPU span is the first pass start through the last pass end. The vegetation pass includes other surfaces. Both variants do the CPU selection. Compare the saved pictures separately against the unchanged renderer so reordering is checked too.

- Tufts alone in 3 m cells, one-minute load 14.02 → 12.96. Median / p95 GPU 16.891 / 17.470 → 15.938 / 16.504 ms. Median of the 180 paired savings 0.958 ms, of which vegetation measured 0.970 ms. Median submitted tufts 68,286 → 15,776. Both endpoint RGB buffers matched exactly. Short of the requested 1 ms.
- Tufts, herbs and reeds in centred 2 m cells, load 5.48 → 5.24. GPU 17.202 / 17.769 → 16.170 / 16.743 ms. Paired savings 1.021 ms, vegetation 1.058 ms. Reject this variant. At the end, one pixel at (59,873) changed from (22,29,16) to (26,35,17). It stayed changed after removing grass or reeds in isolation. Only withholding herbs changed the colour there. Keep the original order of those overlapping leaves.
- Keep herbs out of the sort, use grass and reeds only. Load 9.55 → 9.91. GPU 17.007 / 19.629 → 15.952 / 18.805 ms. Paired savings 1.059 ms, vegetation 1.046 ms. The endpoints of two matching three-stop trips matched exactly. The middle had 1,750 differing pixels, almost all at the top of the crown. Two runs visiting the end with and without a pause halfway retained different numbers of full trees (12 and 9). In an additional A/B with the original unsorted buffers restored in place, advancing the page by one tick changed the foliage count by 49 at the end. Do not compare across ticks or different histories. One pixel at (32,972) at the middle still differed by 2 of 255 in green in this test with no change in tree counts. Try centring the grid on even metres to change which neighbouring clumps are split at a cell boundary.
- Centring on even metres saved 1.050 ms paired (vegetation 1.047 ms), load 9.03 → 7.99. GPU 16.858 / 17.457 → 15.827 / 16.407 ms. The two ends still matched exactly, but three pixels in the middle differed by up to 5/255. Discard that change.

Keep the first grass and reeds variant. Sort once at layer upload, by 2 m cells. The same instance buffer is used for every frame. The CPU only skips complete patches and merges neighbouring ranges in increasing order, so a depth tie cannot flip from re-sorting in motion. The host accepted one changed green channel at a depth tie in 3,686,400 midpoint pixels. Fronds retain planting order. The mirror draws its entire reed bed. In wind or with a shifted projection only the distance check applies. In calm, centred views a patch is also rejected beyond a side plane. Tests enclose every blade including maximum seed height and edge expansion. The guard runs passed two generation checks, 25 renderer checks including shader validation, five drawing tests and a live eight-tree streaming check.

The GPU submits a median 17,120.5 instead of 77,486 plants across the three layers of the lit pass, in 17 instead of three draws. Median paired CPU difference was zero. This comparison estimates draw cost only. The quiet walk below includes the page and submission overhead.

### Three walks with fixed grass order

29 Dec 2026, code at `2482d92a2`. Requested the card at 07:30 CET, acquired it at 07:31:28 and released at 07:32:57. One locked browser session at native 2560 × 1440, four samples, still air. For each walk follow the full six-second path on animation frames, then measure 180 evenly spaced positions using GPU timestamps. Count positive presented intervals after the first one crossing the start. Same page and detail cache throughout. No repeats or removals.

| Start CET | Load 1 / 5 / 15 min | Page median / p95 / max ms | Page above 20 ms | GPU median / p95 / max ms | GPU above 20 ms | Close uploads at first / last tick |
|---|---|---|---|---|---|---|
| 07:31:47 | 6.17 / 8.12 / 9.14 | 16.7 / 16.7 / 33.3 | 1/359 (0.28%) | 16.297 / 16.880 / 18.97 | 0/180 | 13 / 13 |
| 07:31:58 | 5.69 / 7.95 / 9.07 | 16.7 / 16.8 / 33.4 | 6/354 (1.69%) | 16.288 / 16.868 / 19.09 | 0/180 | 15 / 17 |
| 07:32:09 | 5.75 / 7.89 / 9.04 | 16.7 / 16.8 / 33.4 | 5/355 (1.41%) | 16.357 / 16.944 / 19.22 | 0/180 | 19 / 21 |

Combined page 16.7 / 16.8 ms median / p95 with 12/1,068 (1.12%) long intervals. GPU 16.326 / 16.903 ms with 0/540. At all three starts the same desktop applications, another headless browser and a runtime stayed resident. The only new graphics process was the test browser. The first utilization sample at acquisition was 84%, then seven zeros before the test, 95% median for each walk and zero at rest. No disturbance seen during the walks. The timing criteria for this path passed. This does not establish the stricter recording criterion.

Browser PSS peak 1,121 MB at start, 988 / 991 / 1,004 MB by walk and 933 MB at rest. Renderer counters reached 1,423 MB before walking and 1,440 MB during and after. The driver's full charge for this browser peaked at 2,265 MB at start and rested at 1,871 MB. The card memory criterion is still open. After the walks there were no pending promotions, wanted meshes or in-flight requests.

With the remaining card time, check each pose again on the same stopped page tick. Compare sorted copies of both input buffers as records of 32 bytes each. Every plant matched. Restore the original order and count on the card for the control, including reflected reeds. Then submit the production draws. Compare the RGB bytes before scaling. The opening and end matched exactly. At the midpoint the sole difference was (32,972) from (73,73,47) to (73,75,47). The two draws had identical tree and foliage counts. No claim of equality at every other possible pose.

### Growing valley shoreline

The second review found that the ordinary valley still received a 14 cm noise band in the waterline distance before the water shader ran. Apply it only on the woodland floor, before multiplying by the shoreline mask as before.

29 Dec 2026. Compare the actual WGSL waterline expressions on the same GPU, with the terrain noise functions and a scalar replacing the woodland uniform. On a 256 × 256 grid use (0.043x − 4, 0.063y + 37) in metres. For row-major index i, water cover is ((47i) mod 257) / 256 and footprint in metres is 0.001 × (1 + (11i mod 160)). Before the fix the current valley differed from the base `cbdbaf723` at 50,975 of 65,536 samples, up to 0.15333 m. After the fix, zero differences against the base in ordinary mode and zero against `ac198b0e8` in woodland mode. This checks the scalar distance, not the entire reflection. The release WebGPU module passed the eight-tree live run including asynchronous promotions during growth. Two generation guards and 25 focused renderer checks passed including shader size and validation. The timing measurements above precede the uniform guard.

## Cold creek entry

30 Dec 2026. The draft uses the [planting](../../../crates/telperion-render/src/forest/landscape/creek.json)
and [scene](../../../apps/landscape/creek.json) on the landscape page.
The original creek.json above remains the historical input to those comparisons.
The new stand uses the current family rows, 25 m neighbourhoods of up to
eight competitors, and the close plane and birch. No other tree borrows
their growth. The valley remains the default.

Two CPU-only browser runs on three shared cores took about 152 and 116 s
through 8,615 years and 153 final packs. The repeated packets matched byte
for byte. The second run accumulated 94.74 worker-seconds awaiting growth
and 168.16 awaiting packs. These count dispatch to reply including scheduling,
overlap each other, and exclude drawing. They are not eight-core results.
The 153 base packets took 258,260,058 bytes, 201,437,739 with gzip and
183,133,510 with Brotli quality 5 per tree. The latter needs 29.30 s at
50 Mbit/s before 1,112,870 bytes of replay data, page or close detail.

An earlier separate trial kept eleven individuals and reused sixteen others
at the remaining positions. It loaded 28.50 MB in total. The first eight-core
run timed out in a throttled process group. The host then measured 6.78, 6.71
and 7.31 s on eight cores without that throttle. That trial used prepared
packets, concurrent delivery and nine near meshes, and a different renderer
revision. It does not meet the requirement for individual trees.

Near first has a dependency. Tracing the nine previously requested close
meshes backwards through each year's recorded neighbours reaches all 153
seeds and 6,884 of their 8,615 years. Only their display packs can simply
wait. A replay of the second run's observed job durations, with the same
year barriers and the pool's alternating worker assignments, put all trees
at 114.27 s on three workers (observed last packet 114.87 s), 77.09 on
seven and 74.39 on eight. Postponing all but the nine packs gave
41.64 / 23.76 / 21.55 s to those nine and 98.24 / 55.01 / 45.47 to all.
These are scheduling estimates under load. They leave out re-growing trees
released before packing, or the memory needed to hold them. They do not
predict a quiet machine or prove that an incomplete bank can be shown.

Local checks on the draft. The creek planting check, shader and compile-size
guards, generation-limit guard, TypeScript check and both creek tests passed.

### Loaded WebGPU rehearsal, 30 Dec

Real landscape entry in a fresh headless browser, 2,560 × 1,440 canvas,
eight CPU cores and seven growth workers. One shared 50 Mbit/s link,
gzip page assets, no cache. System load 16.73–18.06. These numbers check
the measurement and do not substitute for the host's quiet run.

| Event | Seconds from navigation |
| --- | ---: |
| Module ready | 0.55 |
| Device ready and last on-demand worker fetched | 6.20 |
| Terrain and floor ready | 8.11 |
| First mature tree placed | 8.21 |
| Ferns complete | 11.35 |
| Last growth reply | 65.00 |
| Last near mesh reply | 66.29 |
| Last pack reply | 69.65 |
| Last of 153 trees placed | 69.67 |
| Full view offered for walking | 70.32 |
| Submitted GPU work drained by | 70.39 |

3,001,014 bytes in all. Growth, packing and refinement ran concurrently,
starting at 0.62, 1.08 and 8.22 s respectively. The render thread spent
0.561 s applying packets across frames, which includes issuing uploads,
not the device's transfer time. There were 30 near requests as the set of
closest trees changed. Of 187 plants, 24 were culled, 33 far, 116 middle,
14 near. The first walk changed the triangle count from 18,076,735 to
17,100,199. Driver peak 2,359 MB. Neither the time nor memory bar was met.

A long task of 1.91 s covered setup of the ground and materials, followed
by 34 long tasks during the ferns. Moving that work off the main thread
could keep controls responsive but would leave the worker pack path.

The rehearsal preceded two review fixes. The last tree now gets at least
13 successful draws (0.08 spawn per draw) even when the device presents
fewer than 13 pictures during the 0.6 s near-detail glide. Turning a phone
during entry reapplies the opening for the new orientation and restarts
the settle time. After handover the visitor owns the camera. Four focused
entry tests and the TypeScript check pass, including a 10 fps opening
and an orientation change with new detail pending.

Review also noted that promotion cannot start while the spawn is incomplete.
The 10 fps test reproduced release on the 13th draw. Start the 0.6 s clock
only after spawn completion. The same test now holds through 1.7 s and
enters at 1.8 s when the first draw is at zero. TypeScript, the browser
build and all four entry checks passed after the change.

### Delivery comparison only

The separate current packet trial kept eleven close individuals and used
sixteen others for the remaining positions. It is absent from the product.
On three shared cores at load 17.21–18.37, 28,994,593 bytes were delivered
by 4.87 s, the first nine close positions filled by 7.94, all 153 by
12.73 and walking began at 13.96. Placement took 0.739 s across frames,
while ten close requests ran from 7.12 to 11.26 s. Driver peak 2,226 MB.
The camera moved in both trials. In the two opening stills the repeated
stand had a brighter veil across the bank and a conspicuous red branch at
the upper right. The core counts, delivery and machine load differ. Neither
the speed difference nor the brightness change can be assigned to reuse
alone. Do not switch the planting on this evidence.
