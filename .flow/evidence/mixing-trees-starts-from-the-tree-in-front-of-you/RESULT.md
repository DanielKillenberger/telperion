# Mixing trees

The published site on 28 Dec 2026 opened Blend with the same two trees. On the starting branch at `b35f7987f`, the Playwright check in `2d5724d05` found shares over View on all three desktop sizes. That check reads the actual button and label rectangles, including labels with pointer events disabled.

## Phone pictures

Chromium on Linux at 390 × 844 CSS pixels, touch enabled, device scale 3, hardware WebGPU. These are browser measurements under phone emulation. They cannot predict what a physical phone's browser will keep. Each row used a fresh browser. A CDP session read renderer and GPU process IDs every 150 ms and summed their Linux resident sets. Shared pages can be counted twice. The peak includes loading and all three moves.

For each pair, open the shared mix at half, wait for the three pictures and move to a quarter, three quarters, then half. To repeat without pictures, intercept the portrait worker script and reply to each request with an error. The same main tree still grows. The step times run from changing the slider to the main canvas reporting its new build. They are observations of this visit, not benchmark claims.

| Pair | Seed | No pictures, peak MiB | Pictures, peak MiB | Three pictures ready after first build, ms | Main tree at 25, 75, 50%, ms |
| --- | ---: | ---: | ---: | ---: | --- |
| Japanese maple and Silver birch | 12 | 716 | 698 | 1,281 | 371, 370, 431 |
| Oregon white oak and Norway spruce | 1 | 743 | 749 | 1,281 | 427, 815, 690 |

The early comparison against master at `b35f7987f` for maple and birch was 663 MiB without pictures and 705 MiB with the serial worker. Each portrait took 524, 364 and 327 ms in order. The later comparison above isolates the pictures in the integrated design. Sampling fluctuates. The oak visit has only 1 MiB of headroom in this run.

The table describes the first integrated version. The same visits after matching the portrait angle and leaf size measured 680 MiB and 691 MiB for maple and birch, then 765 MiB and 758 MiB for oak and spruce. In the latter case even a visit without previews passed 750 MiB on the final move. The midpoint had 374,890 foliage instances, against 79,479 for maple and birch. This is why the heavier phone visit uses the named steps and reads the settled canvas.

For the visual comparison, both portrait paths grew the 35-year-old Japanese maple at seed 17, the Silver birch and the three points between, with the same seed throughout. Explore photographs the stage with a 115° azimuth and 13.415° elevation. The saved-look preview drew from straight ahead with a minimum 1.45 px radius for narrow leaves and an exposure chosen for a black field. It closed the gaps in the crown and turned the middle trees yellow and lime. The mix previews use the clearing’s angle, finer marks for leaves and wood, and approximate dusk light. They remain small orthographic pictures without the stage’s perspective or cast shadows. Saved Looks keep their own presentation.

## Browser and editor

With the local Vite site as `BROWSER_URL`, run `node tests/browser/mix-bar.mjs` and `node tests/browser/mix-trees.mjs`. The latter accepts a `SHOTS` directory. The session browser had no WebGPU adapter, so Chromium ran headless with Vulkan. The live Studio and Explore pages used their real grower. The Library fixture answers reads locally and rejects writes.

- R1 passed all ten combinations of width and tree count. The shares cleared Light, Wind and View.
- R2–R4 passed on the open 35-year-old maple at seed 17, a find, two Explore cards and a Library fixture. The edited Library tree came back unchanged. The shared edit reopened in a fresh page and an unavailable tree could be replaced. Searching by the Latin name found Silver birch.
- R5–R7 passed with picture taps, a slider drag before release, keyboard Home, three shares including a 100% endpoint, Compare in detail, Keep this tree, Leave mix and browser Back and Forward.
- R8 checked named targets and their 44 px boxes and inspected the pictures at 1280 × 900, 390 × 844 and 375 × 812. The retained sheets show the proposal the owner saw. The host gets the full-size live pictures separately for the landing decision.
- TypeScript and the focused editor, history, Library, map and gallery suites passed. The drawing gate reads no changed input. No forest streaming path or growth rule changed.
