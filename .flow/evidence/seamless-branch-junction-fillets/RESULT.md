# Structural branch junctions, 17 Dec 2026

Base 87cd93c21, periodic Hermite implementation and dual-chart follow-up to 517db0dfd. No growth, seed, preset, parameter or wind changes. Tests kept their existing thresholds.

## Pictures

Each pair shows base then branch. [Clay](clay.jpg) and [bare](bare.jpg) compare opposite sides of the largest primary bough. [Whole](whole.jpg) pairs a foliated view and a distant bare view. The rows follow the table. Raw 1024² PNGs are local under raw/{before,after} with absolute paths in raw/PNG-PATHS.txt. The junctions test in umbellate_crown_release_gallery captures each set with JUNCTION_DIR and the ci profile. The base capture uses the camera fixture before adding branch-only support counters.

| Specimen | Collars / runs | Base → branch mesh build ms |
|---|---:|---:|
| European beech 13 | 112 / 56,497 | 433.8 → 511.0 |
| Same with musclewood | 112 / 56,497 | 450.7 → 534.2 |
| Oregon white oak | 32 / 8,266 | 47.8 → 60.2 |
| Mediterranean olive 13 | 69 / 27,100 | 1,366.7 → 1,449.7 |
| Madagascar baobab 07 | 69 / 15,689 | 1,879.6 → 1,942.4 |
| African baobab 01 | 63 / 10,357 | 447.6 → 504.9 |
| Telperion | 1,430 / 70,230 | 923.1 → 1,758.1 |
| Laurelin | 686 / 82,399 | 1,047.1 → 1,542.9 |

Three interleaved mesh::drawn builds per specimen and revision under shared load, median milliseconds. The gallery families use identical parameters for both binaries. The selected boughs have positive support on 32/32 meridians except for musclewood (30) and Laurelin (28). Each collar takes 2,080 bytes plus directory overhead and 48 bytes of Hero padding. Olive and both baobabs use the existing test families.

The hard dark crescent below the bough disappears in the clay beech, oak and baobab pairs. The fluted beech and legends carry broad relief through the junction. Olive has foreground occlusion. The circular cuts near the top of beech are foreground near-plane intersections in both captures. The approved follow-up blends the two independent charts over the skirt. Horizontal bands crossing the legends away from the bough persist. The distant Madagascar pair does not establish removal of those bands. The child weld cannot change screen-space normal derivatives on remote parent triangles. Only welded faces attenuate socket_contact, by up to 90% at full support.

## Device measurements

RTX 3080 Vulkan 620.85.02, organic_cambial_fluting_gallery vascular_timing at 1024², seed 13 musclewood. Five warmed samples per revision, ABBA ABBA AB, 120 measured frames each, milliseconds. Forest timing uses eight trees. Streaming proof uses 256.

| GPU p50 | Base | Branch | Median change |
|---|---|---|---|
| Hero total | 8.2857, 8.2724, 8.2708, 8.2721, 8.2714 | 7.7691, 7.7686, 7.8249, 7.8259, 7.8259 | 8.2721 → 7.8249 (−5.41%) |
| Forest vegetation | 15.0241, 15.1009, 15.1009, 15.2003, 15.2105 | 15.1593, 15.1685, 15.2320, 15.2453, 15.2873 | 15.1009 → 15.2320 (+0.87%) |

## Checks

The structural exit repro failed at normal dot 0 on base. The 25°, 45°, 90° and 120° fixtures check the wall and normal on supported meridians and midpoints and orientation along the return. A separate oversized cap tests containment. The periodic handoff test checks shared angular derivatives at every meridian including wraparound, verifies monotonicity between anchors and rejects a malformed tangent. The tests bound analytic wood on these fixtures. They cannot guarantee every independent tessellation or post-displacement pixel coincides.

71 focused core tests, 21 renderer tests including streaming and both wires, nine Hero comparisons, eight submission tests, bark parallax, generation_limit_guard, compile_size and 12/12 dormant fluting passed. Build and artifact budgets passed at 1,301,026 / 1,338,000 Wasm bytes. Typecheck and 651 tests in 58 files passed.

Seven RTX assertions failed on both the independent unmodified base checkout and branch. The log landed at 351 then 350 right pixels. Oak grazing bark p95 changed from 12.5 to 12.75, mean 2.9454 to 2.9593. The remaining failures were unchanged at 62,438 close placements, 15 Mid draws, 0.82 lower transmission, 1.435 prefix coverage and 0.0512 vs 0.0395 thinning coverage.

## Live proof

On 2cd837ed8 the cockpit browser did not expose a hardware adapter. The headless Vulkan harness identified NVIDIA Ampere and passed Studio with 12 presets, age changes, three views and two 601-frame orbits. The optional clockless orbit skipped on the software-only fallback. With npm tests running concurrently the first sapling arrived after 5.21 s, failing the five-second startup check. All 256 matured in 21.73 s. Isolated from that load the same unmodified harness passed on Ampere, first sapling at 2.89 s and 256 mature trees in 27.81 s, with 38 growing uploads, 11 motion uploads, 789.44 MB settled, a nonblank image and zero errors. Motion p50/p95/max was 16.7/16.8/166.5 ms. The test reported 99 skipped frames out of 1,626. The live test and update_tree_streaming regression cover changing resident pages as well as stills.

## Review

Three Main Claude Fable 5.2 lenses returned SHIP on d3440f376. Round two returned SHIP on 5958369eb. The updated CPU comparison addresses S6. The follow-up counts all collar rows in the named device-limit check, uses zero as the no-sites header word, and documents the mask and handoff. The Forest pair uses ordinary add_tree with both packs available. Both keep collar marks to prevent a distance-dependent change of shape. Full parent scans during preparation can be costly on very long runs. In particular the nearest centreline assumption has no dedicated test for a parent doubling back against the socket.

## Independent visual QA, first round

The first review vetoed five attachments on 517db0dfd. Before changing product code I rendered the same cameras with one shader term disabled per run. Mean grayscale values on opaque RGB, 0–255, show the screen-space socket term accounts for most of the excess darkness. Shadow removal also changes the olive's actual shadow. Turning off vertex displacement leaves the musclewood and Telperion left bare images unchanged pixel for pixel. The independent bark charts expose the overlap even when geometry displacement is zero.

| Camera, pixel rectangle | Master | Veto | No socket | No displacement | No bump | No shadow |
|---|---:|---:|---:|---:|---:|---:|
| Oak left 125×310 at 280,430 | 46.1 | 22.6 | 44.2 | 23.3 | 23.3 | 23.9 |
| Oak left 185×70 at 385,780 | 16.5 | 8.9 | 18.9 | 5.6 | 8.4 | 11.4 |
| Olive right 145×305 at 500,340 | 78.4 | 60.4 | 80.1 | 60.4 | 61.6 | 83.4 |

Laurelin had adjacent contact positions 0.86 child radii apart and a crossing distance jump of 0.69 radii. Musclewood reached 1.21 and 0.96 respectively. A clay bridge in the Laurelin crotch ruled out a material-only correction.

Three local geometry trials followed. A .035r acute skirt and additional outward lift failed the orientation test at 25°. A wider .23r acute reach and an inward dive removed the clay shelf, but treating every long contact chord as a fold lost too much coverage at 25°. Scoring excess chord length relative to axial travel restored coverage and passed all four geometry tests without changing assertions. The third trial also limits contact darkening on the distorted neck. Its raw/try3 views still show a boundary between the two bark projections. Blurring the child chart at the weld, tested separately in raw/brush, left a smeared fan and was rejected. These working results are not an independent visual pass.

## Follow-up to V1–V5

The first dual-chart capture still showed two exposed islands on musclewood. A false-colour share pass confirmed the islands belonged to the child. Steepening the buried dive left them in place. A chord across a concave groove can stand above the parent even when both ends touch. The shared CPU and WGSL correction uses the negative part of the dot product of the position and normal differences. It vanishes at contact anchors and extends continuously between neighboring spans during the return. Rejecting every concave span instead lost the underside sweep on Telperion.

I inspected both sides and the whole views on the refreshed contact sheets and checked the veto regions at larger scale against 517db0dfd. The Laurelin shelf and the pointed musclewood patches are gone. I can still pick out a faint hairline on musclewood at macro scale. Oak and olive retain recess shadows but lose the black teeth and much of the radial stretching. Mean grayscale in the three rectangles above is now 30.2, 14.2 and 72.2. Telperion’s ridges meet the trunk with less scalloping. A darker patch beneath the front bough and a foreground overlap on the right remain visible. Both baobabs retain the broad sweep. These are builder observations for independent QA, not a verdict.

The Forest readback decodes the tagged chart and checks the child radius including polygon compensation, parent coordinates, full share and welded normal. The table round trip tests both sides of the angular seam. An initial source-coverage check observed WGSL formatting changes made during compilation. The rebuilt suite checks all sources. The generation guard inventories the contact weights and concave inset as geometry operations.

### Precision correction after round four

At 20 m, distances encoded with 11 mantissa bits were spaced 7.8 mm apart. Storing distance plus one metre with a four-bit exponent and 15 mantissa bits improves spacing there to 0.49 mm. The Forest GPU test now shifts the same weld to 20.5033 m and checks the recovered distance within 0.25 mm. Parent chart fields now use inverse-matched scales. I regenerated the 48 branch pictures and checked the affected bark views again. All 16 clay comparisons against the preceding revision are byte-identical. The earlier timing pair on 2cd837ed8 gave Hero +1.77% and Forest +0.32%. Both timing sets pass the 5% ceiling. Baseline variation makes a Hero speedup uncertain.

The corrected build passed live NVIDIA Ampere Studio on all 12 presets and both 601-frame orbits. The optional clockless software fallback still skipped. The isolated Forest run passed with first sapling at 3.51 s, 256 mature trees in 25.85 s, 30 uploads during growth, 11 in motion, 779.75 MB settled and zero errors. Motion p50/p95/max was 16.7/16.8/116.7 ms, with 117 skipped frames out of 1,498.

The first remote render check on 791f0843d exposed two standalone WGSL probes that loaded bark.wgsl without its new chart.wgsl dependency. Both test modules now include the same decoder as the production assembly. All five active bark_plates and smooth_means tests passed locally with the original assertions. This fixture-only correction leaves the measured runtime and captures unchanged.

A further test covers the extreme quantization codes through Fillet::decode. The valid endpoint neighbours round trip as normal floats, while the singular offsets, zero or singular radii, subnormal, infinity and NaN fail validation. All six focused fillet tests passed. This also gives each CI suite fresh inputs for the requested 14-job verification. The test leaves production and the pictures unchanged.
