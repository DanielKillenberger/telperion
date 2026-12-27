# A cut face shows the rings: first version, 27 Dec 2026

R1 answered; R2 to R4 and R7 built in our own renderer. R5 is a flat first step, R6 is not built, R8 waits for the owner. No review and no gate yet.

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

## Review, round 1 on 8d61f5494 (27 Dec 2026): NEEDS_WORK, not answered

Three reviewers (openai/gpt-5.6-sol; correctness, contracts, integration). Nothing below has been checked or fixed.

- **Same marks twice.** A second cut on the same wood in one year gets the same seed, and the renderer keeps 12 bits of it.
- **A tool's numbers are not checked.** `NaN`, a negative size or a stroke without spacing pass `cut_with` and break the shader.
- **Only Rust can choose the tool.** The Studio and the web page always cut with the chainsaw.
- **The forest drops cut faces** and draws the old bark cap, so the changelog's "our own renderer" is too wide.
- **A shoot that takes over a sawn end hides the face** (known, R5).
- **Wind turns the limb but not the light on its face.**
- **Limits the packing sets:** ring counts of 16 bits, a saw's row beside a flag at bit 19, and new buffers outside the check that refuses a tree too large by name.
- **The yearly record allocates without a named refusal** when memory runs out.
- **R11 is not met** for the ten species without a measured colour.

## Broken wood, second version (27 Dec 2026)

A break parts along the rays and along up to 20 years in which growth changed most, read from the grown rings; strong rays let a tongue run through several of them. Tongues turn with the grain and lean out. Looked at on oak (two seeds), birch and pine at full size. A timing run is void: the machine stood at a load of 30.
