# Library portraits

## Isolation

The pilot's September family matched the repaired hornbeam field for field. June differed only in bloom.displayPhase (0.49 versus 0.75). The card tool replaces the stored seed 1 with the first run seed 5 in both cases. The comparison uses age 60. Library cards use a different camera and background from the whole views.

At the portrait entry after engine.open and engine.build with structure, foliage and no mask, September had 409,012 leaves and 409,012 sky bytes, range 7–254. June had 418,767 of each, range 8–254. The grower quantizes visibility before deciding which leaves stay and pushes each survivor with that byte (foliage_pack/leaf.rs). Wasm buffer 40 exposes these bytes in instance order. With no sky array entries the grower uses full sky.

On the same generated tree, before image encoding, these are the means for opaque pixels in rows 0–189 of the 512-pixel portrait. R/G divides channel means. The region includes visible wood and fruit. It measures the copper cast, not botanical accuracy.

| Variant | September R/G | June green (0–255) |
|---|---:|---:|
| Original | 1.465 | 90.2 |
| Constant neutral shade 1.5 | 1.471 | 94.9 |
| Measured sky alone | 1.372 | 90.2 |
| Projected narrow leaves alone | 1.294 | 121.2 |
| Sky and projected leaves | 1.250 | 121.2 |
| Both plus projected fruit | 1.221 | 95.0 |

The library uses one neutral light multiplier across RGB channels. Only dusk has warm lighting. Using height as sky exposure advanced high shaded leaves to brown too soon. Fixed 1.45 px leaf radii made the clumps. Reusing the existing projected leaf coverage uncovered a second source of overdraw.

With projected leaves, removing organs changed all 6,193 June pixels with green above 155 in this region. Neither date had any open petals. The scaled fruit batches had 711,543 active marks in September and 711,480 in June. Median projected radii were 0.311 and 0.047 px (June maximum 0.071), both forced to at least 0.65 px. The candidate uses their projected radius. That trial kept wood, petals, display curve and dusk rendering unchanged.

## Small previews

The first candidate inherited the dusk preview's 0.28 pixel of area per leaf in addition to projected width. On the existing European beech autumn check at 180 px it exposed too much wood. The row's R/G was 1.683 before, 1.506 with sky alone and 1.198 with both changes, below the unchanged 1.3 contract. At 512 px the latter two were both 1.465. At 180 px the Norway spruce lost much of its green too. A hard 0.57 px radius minimum like the twigs passed the colour check at 1.331 but gave identical coverage to different narrow widths. One square pixel of starting area instead gives a radius near 0.564 px and still lets width contribute. The beech measured 1.354.

## What covered the needles

The pilot headless executable from 4bf2e4b60 has the same crates as the portrait branch. One locked 760×760 whole view on the RTX 3080 used the shipped Norway spruce at age 40, seed 42 and phase 0.5. Native and Wasm both drew 213,142 foliage instances. The tree is green and open between branches.

Comparing the RGB values of opaque pixels with a bare draw of the same geometry attributed 13% of the original 180 px picture to wood, 86% after projecting leaves and 57% with one pixel of starting area. The corresponding 512 px figures were 9%, 69% and 41%. The visible needles themselves stayed green. The thin wood was winning depth tests across its widened footprint.

Shrinking twig marks from 0.57 to 0.16 px helped spruce but disconnected the bare beech (age 40, seed 42, phase 0.04, no leaves). Eight-connected components rose from 1 to 185 at 180 px, and 7 to 2,808 at 512 px. Instead the added width fills blank pixels without setting depth. Actual foreground wood still hides leaves. No second pass or buffer is needed. Both sizes kept the original winter coverage (9,276 and 61,754 pixels) and component counts. Where margins overlap, first colour wins, which made the winter tree a little brighter.

With this change the existing projected area rule shared with dusk passes the beech test at 1.529. There is no need for the one-pixel term. The final hornbeam upper crown measures 1.357 in September and mean green 82.5 in June. The copper band is gone, though the cards still have stronger saturation and flatter shading than the whole views. Bloom, roots and the dusk treatment retain their own coverage rules.

## Verification at fb89d3b85fb1b62bd9f28182622b5ab3a3cb6cd7

- [Hornbeam](hornbeam.jpg) compares the pilot card, measured sky alone, final WebP and matching pilot whole render. The sky-only column uses raw RGBA over the card background. The pilot encoded its card as WebP and then JPEG. The shared MCP painter produced 46,404 and 53,300 byte WebPs for September and June, both under 60 KiB.
- [Spruce](spruce.jpg) compares both raster versions to the locked native still. The new crown has thinner edges and is green at both scales.
- [Controls](controls.jpg) shows 180 and 512 px raster output at 180 px presentation width. After the two hornbeams, the rows use seed 42. In order they show Norway spruce, European beech, Japanese maple at 0.73 and its summer purple preset, Yoshino cherry, the two 12-year pine fixtures from portrait.test.ts (coned with defaults and with persistence 0 at phase 0.15), then winter beech. All others use stock parameters. The flowering cherry is brighter. Removing organs from the final 512 px draw changed 68,693 cherry pixels, 7,586 cone pixels and 12,572 fruit pixels. Minute fruit can fall between samples. Dusk at 360 px matched the original bytes on all ten cases.
- The MergeFoundry browser opened Studio's LibraryDialog with its real styles on npm run dev using local fixture responses and local thumbnails. Screenshots inspected at 1280×900, 390×844 and 375×812. The four images decoded at 512 px and displayed at 164 px desktop and about 128 px phone. Neither the former copper band nor the rounded beads stood out at card size. June is darker and flatter with fewer bright flecks. No console errors or failed requests on the final page. No public upload or WebGPU Studio session was exercised.
- The original painter failed the new sky, narrow blade and fruit width checks. The intermediate version failed the new twig overlap test. No existing assertions were changed.

## Cost

One fresh package build, two CPU cores available on a shared machine. Six timed Node calls to portrait at 512 px per version per date, alternating which version went first on the same already-grown tree after warmup. Every repeated image matched its own version byte for byte. Wall medians in milliseconds before and after were 1,488 and 1,569 in September, 1,727 and 1,488 in June. Process CPU medians were 1,501 and 1,634, then 1,736 and 1,544. Wall samples ranged from 1,173 to 1,957 ms. The timings include neither growth nor encoding. The spread and shared load preclude a speed claim. The change adds no buffers or passes.

The checkout built with npm run dev and npm run build. On the final implementation, tsc --noEmit and vitest run --maxWorkers=1 apps/studio/portrait.test.ts tests/library-names-and-pictures.test.ts scripts/mcp-seed-library.test.mjs passed (28 tests, three files). There were no Rust, shader, growth, parameter or streaming edits. Opus 5.6 passed the outcome at `de8eb4d5e580482f57114c4219e08f03b3b7b3d9` after inspecting the 180 and 512 px sheets. The remaining portrait issue is minor.
