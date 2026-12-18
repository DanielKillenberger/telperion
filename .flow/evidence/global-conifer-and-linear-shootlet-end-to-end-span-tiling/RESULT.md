# Shootlet spacing on individual woody spans

The seed-123 synthetic bearer has two spans of 96 and 24 mm. Base 2a732be9d allocated three and two shootlets. The changed packer allocates four and one. The last peg on each reaches its tip. The packed subset retains the full set's transforms.

The first attempt suppressed light-dependent needle size. Exposed spruce needles averaged 0.9501 against 0.9449 in shade, failing the existing test. Applying the normalized light response after fitting and accounting for fitted slots in normalization restored both checks. Exposed mean scale is below 96% of shaded mean scale and modeled area differs by less than 2% from the same tree without the light response. These checks compare shade modulation within one build. They do not assert equal projected foliage before and after the placement change. The host retained the existing optical count budget and thresholds.

The first fit shrank eight fan sprays on wood 4.8 axes long to scale 0.6001. Using the allocator’s stride fixed the fans but still shrank ordinary spruce sprays. The first draft failed the unchanged Forest raster test at 15 m on Norway spruce, age 20, seed 1. Green share fell from 62.0% on base to 51.9%. Its 30% resident sample drew at 1.83× instead of 2.12×.

The final fit reserves one whole axis and enough room to advance each subsequent anchor by at least 15% of a fitted axis for round sprays. Linear pairs retain the full axis step. In the fan fixture eight seats now keep about 1.14 scale on wood 4.8 or 4.16 axes long. With 2.05 axes and eight slots the scale ceiling is 1.0. The original Forest test now draws at 2.15× and reports 75.5%, 63.1%, 85.3%, 83.0%, 74.0% and 72.1% green at 5, 15, 30, 50, 100 and 200 m. No threshold changed.

The final normalization blend also fixes an onset jump when a second, short span contributes to shade normalization but has no seat. With a roundness step from 0 to 10⁻⁹, the intermediate build measured 0.97704893 vs 0.9999981 on the first seat. The regression now requires less than 0.001 drift.

## Seed 1 on an RTX 3080

Each sheet shows base on the left and candidate on the right. From the top the rows show whole Hero, whole Forest, close Hero, close Forest and Studio. I inspected the 48 native PNGs at 1024 × 1024 and the 12 browser PNGs at 1280 × 900 before assembling the smaller sheets. Each Forest capture used add_tree_streaming and submit_hero_mesh, then five settling draws and a sixth readback, with one promoted tree and no frame error. The close camera looks toward the forwardmost shoot from 0.82 m (0.19 m for rosemary). The session browser returned no adapter. Headless Chromium with Vulkan reported NVIDIA Ampere for every Studio view, with no reported page, console or request errors.

| Subject | Age | Base instances | Candidate | Observation |
|---|---:|---:|---:|---|
| [Norway spruce](norway-spruce.jpg) | 40 | 35,698 | 38,249 | Even rows on foreground twigs. Sparse upper tiers remain. |
| [Scots pine](scots-pine.jpg) | 76 | 38,135 | 41,013 | More continuous brushes along the foreground shoots. Some bare wood remains below them. |
| [Synthetic fir-like spray](fir.jpg) | 40 | 53,779 | 58,084 | The fine foreground needles overlap in regular rows. Some upper twigs are bare. |
| [Synthetic redwood-like comb](redwood.jpg) | 40 | 91,915 | 93,698 | Broad combs again overlap on the foreground shoot. The lower tiers retain green cover. |
| [Synthetic cedar-like fan](cedar.jpg) | 40 | 90,855 | 92,600 | Dense layered fans cover the foreground wood. The lower canopy appears greener than the first fit. |
| [Rosemary study](rosemary.jpg) | 7 | 5,477 | 5,477 | All five PNGs match the originals byte for byte. |

Only the first two conifers ship. The three studies use Norway spruce with (scaleAppress, sprayFlatten) of (0, 0.35), (0, 0.95), and (0.85, 0.95) in table order. Rosemary uses the existing [recipe](../../../crates/telperion-core/tests/rosemary.json) over European beech. No preset tuning. Hero and Forest agree on silhouette and branch placement. Forest is darker at whole-tree distance for spruce and its variants on both revisions. I saw no detached shootlets on short stubs. Needles from adjacent sprays can overlap, particularly when shade increases scale. These views do not establish collision freedom. Independent visual QA remains open.

## Locked default view

Both ABBA sequences use Norway spruce at age 40, seed 1. Each cell reports the upper middle of sorted frame times in ms. Native 1024² rendering includes readback. Each sequence held the GPU lock inside the queue. No samples were excluded. The first sequence measured 40 frames after five warmups.

| Renderer | Base | Candidate | Candidate | Base |
|---|---:|---:|---:|---:|
| Hero | 3.9578 | 3.1560 | 3.1633 | 3.5617 |
| Forest | 4.8539 | 5.1023 | 5.1455 | 4.9207 |

Averaging the two samples per build, Hero took 16.0% less time, while Forest took 4.8% more. Both Forest candidate times exceeded both base times. Initial clocks were 765, 1980, 1980 and 1980 MHz.

The second sequence measured 120 frames after 40 warmups. Clocks sampled after warmup were 1800 MHz for Hero on all legs and 1965, 1980, 1965 and 1980 MHz for Forest. The lock serializes GPU work and does not pin clocks.

| Renderer | Base | Candidate | Candidate | Base |
|---|---:|---:|---:|---:|
| Hero | 3.3673 | 3.0040 | 3.1233 | 3.6298 |
| Forest | 4.9055 | 4.9828 | 5.4266 | 4.7668 |

Hero averaged 12.4% faster. Forest averaged 7.6% slower, up 0.37 ms from 4.84 to 5.20 ms. Both runs show a Forest regression. The candidate draws 7.1% more actual spruce shootlets (35,698 to 38,249) because short spans retain their seats. This is consistent with more work in Forest and less clump overdraw in Hero, though the timings do not isolate either cause. No shaders changed. The ten unaffected recipes produce identical arrays. We did not time those recipes. Under the generator evolution policy the host explicitly accepted both Forest deltas as an exception to R4 to keep fitted short spans and preserve the 15 m coverage requirement.

For completeness, two earlier, rejected fits also had valid ABBA runs. The fit without overlap measured 3.6915, 2.5825, 2.6878, 3.4051 ms for Hero and 4.8396, 3.5986, 3.4061, 4.7318 ms for Forest. With the allocator’s stride, Hero measured 4.2484, 2.9719, 2.9839, 3.6428 ms and Forest measured 4.9704, 3.9821, 3.9314, 4.9591 ms. Neither sequence measures the final geometry.

## Verification

The 71 targeted core library tests passed, as did the exhaustive zero-fluting mesh test and the unmodified Forest distance test. Only spruce and pine required new foliage and bounds digests, including the age-20 digest that combines curve and foliage. Curve, wood and organ digests stayed fixed. At age 20, seed 42, spruce grew from 4,058 to 4,435 placements with mean scale 1.161 to 1.172. Pine grew from 3,531 to 3,746 with mean scale 1.113 to 1.119.

Both guards passed. The package build and artifact budget check measured 1,319,266 bytes for telperion.wasm and 15,973 for three.js. Two browser preset tests passed. After building, run `node .flow/evidence/global-conifer-and-linear-shootlet-end-to-end-span-tiling/identity.mjs` to compare seed-42 Wasm typed arrays with 2a732be9d. All ten unaffected catalogue entries matched, including ordinary and date palm. Only spruce and pine changed.

The host deferred the full local gate to final landing and requested hosted CI on the draft. The host coordinates independent visual review after hosted checks.

## Leaf retention investigation

The preliminary age-eight spruce probe assumed nonzero foliage relative to which a 5% step could be defined. That assumption fails at the annual end, where the count is zero. Whole-tree integer counts also change with infinitesimal retention differences on base. Building Norway spruce at age 12, seed 42, with Wasm, at 1.75 years twice and then 1.750000001 years, returned 104, 104, 91 on 2a732be9d and 122, 122, 107 here. At 2.5 years the triples were 205, 205, 217 and 235, 235, 239. The fixed-bearer test exercises real shootlet spacing at 121 retention settings from one through four years. The whole-tree check bounds 13 small steps by 5% of the age-12 evergreen population. The current growth session test for onset passes. A whole-tree claim of continuous integer counts would be false.
