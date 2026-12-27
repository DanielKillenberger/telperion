# A cut face shows the rings: first version, 27 Dec 2026

R1 answered; R2 to R4 and R7 built in our own renderer. R5 is a flat first step, R6 is not built. The owner accepted the look on 27 Dec 2026 (R8). The sections below follow the work in order; the last one holds the figures that count.

## R1: what a cut looked like, and where the radii come from

- Our renderer (base 7bec85e9a) closed the end with a fan of triangles carrying the bark's coordinates, so the bark was smeared to the middle. The end also narrowed to 0.72 of its radius. Pictures of birch, oak and spruce were taken.
- three.js and Unreal get the core's CPU mesh. Read from the code (`tessellate.rs`, `cap`): the same fan with the same bark coordinates. No pictures were taken there.
- The grower kept only a limb's present radius. A year's width was gone once the next year ran, so it has to be kept.

Kept: one byte per limb and year, the radius in steps of 1/16 octave (at most 3.1 % off). At each preset's own age:

| Tree | Bytes |
|---|---|
| Date palm (least) | 1.5 KB |
| Oregon white oak | 17.5 KB |
| Silver birch | 45.9 KB |
| Norway spruce | 192 KB |
| Telperion (most, 51,738 segments) | 1.3 MB |

That is 8 to 19 % of the segment table, 27 % for the palm. It is kept for every tree, since a cut can come at any year and place.

## Checks

| Criterion | Check | Result |
|---|---|---|
| R2 | `rings_tests`: rings against years followed separately, 12 presets, 1 to 18 faces each, age 24 | pass |
| R2 | `cut_rings`: years counted in the picture of a cut stem | pass, 23 of 24 lines exact |
| R4 | `cut_rings`: half-pixel shift at 5, 10, 20 m | at most 15, 9, 5 of 255 levels |
| R7 | `artifact_digest`, 12 presets, seeds 1 and 42, against the base | 24 of 24 identical |
| R7 | pictures of 6 uncut trees against the base | identical bytes, triangles and draw calls |
| | `check-pins.mjs` | 9 of 9; only catalogue digests moved |

The R7 comparisons ran before the last colour changes, which touch cut-only rows and the cut-only shader.

Not run: the gate, the node suites (no `node_modules` here; edited Studio and hydrate tests are unproved), the live browser check, frame time (the GPU timer gave no usable reading). Three render tests (`cambial_maturity_survives…`, `exfoliation_reaches_medium…`, `thin_stem_peeling…`) fail here by about 1e-8 or less, and fail the same way on the base.

## Weaknesses

- Where merged limbs meet, each spot goes to the limb whose wood was there first, with its years taken as even from pith to bark. The rings do not flow into each other there, the heartwood edge steps, and no included bark is drawn.
- A limb flatter to the saw than a cosine of 0.2 ends askew. A camera with a near plane of 1 cm speckles a fork's face from 20 m; the viewer's own 10 cm does not.
- A small dark gap shows in one notch of the maple. On the oak limb the trunk's own bark covers the rim at the lower left.
- R5: the new wood is a flat rim. When a shoot takes over the sawn end, that end is drawn as a run that goes on and the face is gone, by the third year on the birch and oak limbs tried.
- The pith sits at the limb's centre and rings wander by noise, not by uneven growth.
- Bark is a constant share of the radius. Its cut edge is too red on birch and oak. Oak pores look blocky at 0.2 m.
- Colours, latewood and pith are mostly fitted by eye. Maple, willow and cherry borrow a relative's description.
- Twigs drawn from their key have no face when cut.
- The forest view, the clay view and the fallen piece are unchanged.

## Second round, 27 Dec 2026: a cut through a fork

Base is now master c42e435df. A cut remembers the saw's plane; limbs that touch there end on it (`surface/curve/saw.rs`), and the bark keeps its place on the limb up to the edge.

| Check | Result |
|---|---|
| `saw::tests`: maple 48, oak 60 and cherry 40 sawn at a fork: one plane, each limb its own ring count | pass |
| `cut_rings`: 1,080 points on the sawn maple fork are wood | pass; 59 are not with the plane switched off |
| `artifact_digest`, 12 presets, seeds 1 and 42, against c42e435df | 24 of 24 identical |
| Pictures of 6 uncut trees against c42e435df | 5 identical; Telperion alternates between two pictures (9 values of 5.76 million, one level), the same two on the base |
| `check-pins.mjs`, `generation_limit_guard`, shader checks | pass |
| `cargo check` of the renderer for wasm32 | pass; not run in a browser |
| `dist/telperion.wasm`, whole branch against c42e435df | 1,716,127 to 1,758,236 bytes (+42,109, 2.5 %); Brotli 535,424 to 544,136 (+8,712) |

The three render tests named above fail with the same values on c42e435df. Birch keeps its shipped colour; the warmer one on the page is sapwood 0.64/0.25/0.095, heartwood 0.58/0.20/0.075.

## Third round, 27 Dec 2026: one wood, and tools (R9 to R13)

`timber.wgsl` colours a point of the limb; `cut_tool.wgsl` gives the surface from a tool's numbers.

| Criterion | Check | Result |
|---|---|---|
| R9, R12 | `tests/cut/wood.rs`: a flat sheet across and one along the grain, on a real grown stem | pass: across, the colour changes alike both ways; along, at least four times as much from side to side; 20 to 23 of 24 years crossed on either, the first few passed by |
| R12 | notch, slanted cut and split of birch, oak and pine, traced by the same test scene | looked at |
| R10 | `saw::tests::every_cut_is_its_own_and_stays_it` | pass |
| R4 | `cut_rings`, chainsaw face, half-pixel shift at 5, 10, 20 m | 18, 10, 5 of 255 levels; limit 20 |
| R13 | 12 uncut presets against 2cf43d147 | 12 of 12 pictures identical |
| R13 | oak, 60 years, 42 faces, 1920 x 1080 from 5 m, 60 frames each, with readback, M-series Mac | below |

| Tool | Median frame | Over the same faces with no tool |
|---|---|---|
| none | 10.5 ms | |
| chainsaw | 12.0 ms | 1.6 ms |
| axe | 13.3 ms | 2.8 ms |
| break | 14.6 ms | 4.2 ms |

The frame rate of the uncut tree is no fair base: it has three times the triangles. Making the 42 cuts and the mesh took 0.41 s, 0.07 s for the mesh alone. The machine was shared; the last small changes to the tools' numbers came after this run.

### Colour (R11)

- **Birch against its own white bark in one photograph:** red to green to blue 1 : 0.74 : 0.45 near the edge and 1 : 0.55 : 0.32 in the middle. Our picture, against our birch bark: 1 : 0.62 : 0.37 and 1 : 0.52 : 0.28 in the heart.
- **A varnished disc on a white wall:** 0.52, 0.18, 0.08, redder still.
- **Measured boards:** Luostarinen and Mottonen 2009, Silva Fennica 43(4):699-709, silver birch: L*a*b* about 87/1.4/17 fresh, 80/4.3/19 dried. That is far paler than either photograph and than ours (65/19/35).
- **Beech:** measured 82/8/19 and 79/8/19 (Forests 14:1103); ours is 73/10/22 and 70/10/22, darker by 9 in lightness.
- **The other ten:** no measured value was found and no photograph with a known white. They are unchanged and unchecked.

### Weaknesses

- A break is steep, so its mesh of up to 192 by 24 shows as steps up close on a thick trunk.
- The axe always works from two sides to a ridge. A cut from one side needs its own number.
- Tools reach the core's `cut_with` only. The browser, three.js and Unreal still cut as with a chainsaw, and three.js and Unreal do not draw the face yet (R6).
- The piece that falls has no face.
- Knots, sawdust and stains are not drawn.
- The step line of a saw cut is straight across the whole face.

## Review, round 1 on 8d61f5494 (27 Dec 2026): NEEDS_WORK, answered

Three reviewers (openai/gpt-5.6-sol; correctness, contracts, integration).

| Id | Finding | Answer |
|---|---|---|
| S1 | A second cut in one year got the same marks; 12 bits of the seed were kept | fixed: the plane goes into the seed and all 32 bits are carried; test |
| S2 | A tool's senseless numbers broke the shader | fixed: `CutTool::validate` refuses them before the cut; test |
| S3 | Wind turned the limb and not the light on its face | fixed: the face's normal turns with the limb |
| S4 | Ring counts of 16 bits, a saw's row beside a flag, buffers outside the size check | fixed: whole words, rows in pairs under a flag of their own, both tables counted before drawing |
| S5 | The yearly record allocated without a named refusal | fixed: refused as "yearly rings" |
| S6 | Changelog said "our own renderer", the forest draws the old end | fixed: the changelog names the single tree and the forest |
| S7 | Only Rust can choose the tool | declined: no criterion asks for it; in the spec's Boundaries |
| S8 | A shoot that takes over a sawn end hides the face | declined for now: needs R5's raised lip; in the Boundaries |
| S9 | R11 unmet for ten species without a measured colour | declined: no measured value exists that could be found; the owner accepted the look |

## Review, round 2 on 0b19e41c5: NEEDS_WORK, answered

One reviewer (openai/gpt-5.6-sol). It closed S1 to S4 and S6 and accepted the three declines.

| Id | Finding | Answer |
|---|---|---|
| S5 | The room for a year's record was asked for after the year had changed the tree | fixed: asked for before, as the light field's is, so a refused year can be tried again |
| S10 | The cut's number also drew the wood, so another plane showed another pith and other rays | fixed: `CutFace::wood`, the limb's own number; test |
| S11 | Years grown after a break chose its splits anew | fixed: only the years it had when it broke count, and a split stays on its ring; test |
| S12 | 20 weak years here, 21 in the code | fixed |

With other numbers for the wood, `faces::wood` counted one year too many: a fibre dipping by 16 levels where late wood dips by 60. The count now asks for 24, and eight stems all fall within the test's bounds.

## Broken wood, second version (27 Dec 2026)

A break parts along the rays and along up to 21 years in which growth changed most, read from the grown rings; strong rays let a tongue run through several of them. Tongues turn with the grain and lean out. Looked at on oak (two seeds), birch and pine at full size.

## State for landing (27 Dec 2026), against c8cefa956

| Check | Result |
|---|---|
| R7: `artifact_digest`, 12 presets, seeds 1 and 42 | 24 of 24 identical, each output checked not to be empty |
| R7, R13: pictures of 12 uncut presets | the same pictures from both builds; beech, the ordinary tree, birch and Telperion alternate between a few pictures on either build |
| R4: `cut_rings`, half-pixel shift at 5, 10, 20 m | 18, 6, 4 of 255 levels, limit 20 |
| R4: the same at 5 m over 8 other stems | 12 to 20; one stem 21, one 22 |

Growing an uncut tree, median of 7, two runs each, 4 threads:

| Tree | Before | After |
|---|---|---|
| Oregon white oak, 60 years | 45.0, 45.2 ms | 45.2, 45.3 ms |
| Norway spruce, 60 years | 621, 612 ms | 610, 597 ms |
| Silver birch, 40 years | 34.6, 35.3 ms | 36.2, 34.4 ms |

It keeps the yearly record named under R1 in memory: 1.5 KB to 1.3 MB.

R13, an oak of 60 years with 38 faces, 1920 x 1080 from 5 m, with readback, two runs on a quiet M-series Mac:

| Tool | Median frame | Over the same faces with no tool |
|---|---|---|
| none | 10.8 ms | |
| chainsaw | 13.2, 12.9 ms | about 2.2 ms |
| axe | 15.4, 15.1 ms | about 4.4 ms |
| break | 18.7, 18.5 ms | about 7.7 ms |

These replace the figures of the third round, taken before the new splinters and with 42 faces.

### In Chrome

Chrome 27 Dec 2026, Metal, the built renderer module on a page of its own: birch and oak of 30 years, seed 1, drawn uncut, sawn at 0.8 m, drawn again, then 30 frames of wind. No error, both faces looked at. The first try failed: Chrome refuses `a | b << c` without brackets, which `tool_whole` had since the answers to round 1 and the native compiler lets pass. Fixed.

The Studio page does not load on this Mac, on the base either: `Sheet.tsx` and `sheet.ts`, `Report.tsx` and `report.ts` are one name to a disk that ignores case.

### Weaknesses that stay

- Two stems in nine flicker a little more than the limit at 5 m (21 and 22 levels). The test holds one named stem.
- A tree with forty breaks costs 7.7 ms a frame on this Mac. Nobody has asked for forty breaks at once.
- An uncut tree pays the yearly record in memory, since any limb may be cut in any year.
- The wood's number belongs to a year's length of the limb, so two cuts further apart than that show a pith in another place.
- The test for a fork uses a cut without a tool, since one of its points lay in the shade of a torn tuft.
- The weaknesses listed under the earlier rounds stand, but for the pith, which now sits off the middle.
- Not run here: the gate, the Studio page itself, three.js and Unreal.
