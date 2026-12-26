# Matsynth: use it directly, or borrow from it?

Studied 26 Dec 2026, Matsynth at commit 5a34614 (<https://github.com/xirtus/Matsynth>, MPL-2.0), against Telperion at a7ecc083f. Everything here is a recommendation; the owner has approved none of it. The pictures are on the owner's page at `/matsynth/`, not in this repository, and no Matsynth code or picture is.

## Verdict

| Part | Verdict | Reason |
|---|---|---|
| Bark | Do not use. Borrow one idea, after a small test | The splits come from a real cause, girth growth, but as built they draw boxes and ledges. Most of the visible pattern is stamped flakes |
| Leaf shapes | Neither | Four formula outlines; ours are each species' own |
| Forest floor | Borrow the way of laying | Leaves fall in order, rest on what is below, sag and rot. It worked with our oak's own leaves in a scratch test |
| Rock | Neither for now | Joints that stop at older joints are a cause; the surface between them is noise |
| Judge | Neither as a judge | Noise with a scan's spectrum scores almost perfectly on brightness |

## 1. How the materials are made

**Bark** (`src/bark.rs`). One part is a simulation. A yearly loop grows the girth, and the widest plate splits at a weak point once it is wider than its toughness allows. The split runs along the grain until it meets an older one, and it opens and deepens with the girth added since. Flakes, shards, fibres, bulge, grit and moss are then laid on top by noise and stamping. Knots are placed at random, not where a branch was.

- The engine knows only a tile. It has no trunk radius, height, branch or species age.
- The automatic fit often switches the cause off. In 19 of the 22 bark presets the width at which a plate splits is 456 to 600 of 1,024 texels, so few splits happen.
- With only the splits left on, the hand-tuned bark shows rectangular boxes. A plate's height depends on its width in that row, so it jumps where a split ends. The oak preset looks bandaged on a trunk.
- Its `years` setting barely ages the bark: relief is 2.5 cm at 4 years, 2.7 at 12 and 2.8 at 40.
- The result depends on resolution. The willow preset's relief is 6.4 cm at 1,024 texels and 17.7 cm at 2,048; the scan's is 1.5 cm.

**Forest floor, mud, leaves** (`src/ground.rs`). The soil is noise. Pieces then fall in list order. Each rests on the highest support under it, tilts and sags with the ground, and is coloured by age from fresh to humus. That resting is a real cause. The counts, places and clumps are set by hand or by noise: no tree, wind or season is involved.

**Rock** (`src/rock.rs`). Families of joints stop at older joints, which is a cause. Block steps, facets, roughness, stains and chips are noise and stamping.

**The fit to photo scans.** It has two parts. A search over about 28 shape numbers and a palette is stored in each preset. A tone curve for brightness and roughness is applied at the end (`src/calib.rs`; 72 numbers, where the README says 37). With the tone curve off, every shape stays the same and the colours are flatter. On the rock it turns the chips white. I could turn off the tone curve and the finish, not the search, because its results are the preset.

## 2. Bark on the same trunk

Three of our grown trees were drawn in a scratch copy of our renderer with the same light and camera. Only the bark maps were changed. The third picture used a Poly Haven scan on the same trunk.

| Species | 0.3 m | 2 m | 10 m |
|---|---|---|---|
| Weeping willow | Matsynth has stepped edges and blank plates; neither has the scan's fibres | Matsynth is closer to the scan's tone, with a pine-like pattern | Ours reads as black stripes |
| Scots pine | Neither looks like pine | Ours is too smooth low down; Matsynth has no orange plates | Ours turns orange with height; Matsynth cannot |
| Oregon white oak | Ours better | Ours clearly better | Ours better; Matsynth's ledges still show |

The willow scan flatters Matsynth. Two photographs of real weeping willows show deep, blocky ridges, so our structure is nearer the species than that scan suggests. Our furrows are still too black and too regular.

- **Branch joins:** ours blends the two barks. Matsynth has nothing for joins; in the pictures it borrowed our blending.
- **Tapering limb:** ours gets shallower and smoother. Matsynth's stays as deep as on the trunk.
- **Repeats:** Matsynth's pine shows a line round the trunk every 2 m. In three turned views of the willow no upright seam was obvious.
- **Ages:** Matsynth gives the same picture at every age. Ours has a fault too: a 12-year willow with a 4.4 cm radius already carries old, deep bark.
- **Neighbours:** two willows of different seeds carry the same marks at the same height, in ours as in Matsynth. A new Matsynth seed gives a new pattern at the price of another map set per tree.

Limits of this comparison: the outside maps lost our moss, lichen and weathering, and thin twigs are not a fair part of it. The oak scan is a jolcham oak, not Oregon white oak; I found no free photo of the right bark.

## 3. Cost

One bark at 1,024 × 1,024, all taken beside other work on the desk. Ours includes the mips.

| | Ours | Matsynth |
|---|---|---|
| Graphics card | 5.9 to 6.6 ms | no card version of bark, ground or rock |
| CPU, 1 thread | 4.5 to 4.9 s | 3.9 to 6.9 s |
| CPU, 32 threads | 0.35 to 0.42 s | 0.4 to 3.1 s |
| 2,048 texels, 1 thread | 17.6 to 19.3 s | 17.7 to 80.5 s |
| Peak process memory | not measured | 84 to 88 MB; 340 MB at 2,048 |
| Finished maps with mips | 11.2 MB | 11.2 MB if packed as ours |

- **Browser:** it compiles to Wasm but stops at its first call, because it starts threads. With one function changed to a single thread, run in Node, a bark took 6.1 s and leaf litter 4.4 s.
- **Package size:** bark and ground without presets add 65 KB (27 KB compressed). Our main module's recorded size is 1,273,894 bytes, against the 2,000,000 ceiling, so size is not the obstacle.
- **Twenty species in a browser** (worked out, not measured): about 0.1 s on the card for ours, about 2 minutes on one thread for Matsynth, and about 224 MB of maps either way. We share a layer between equal materials.

## 4. Forest floor

We already paint small leaf flecks round a trunk (`floor_litter` in `scene.wgsl`, and litter colours in `forest_terrain.wgsl`). They hardly show, and nothing lies on the ground.

Laying works with our own shed leaves. A scratch test took all 25,244 leaves of our 40-year oak with their places, sizes and outline, and the clock at which each falls (`leaf_senescence`; games can already read it through `telperion_mesh_leaf_fall_clocks`). Each leaf fell from where it grew, drifted, rested, sagged and rotted over three years.

- The bed thins out at the crown's edge by itself.
- Last year's leaves are darker and holed.
- No count of ground leaves was set. The drift, the curl and the rate of rot were, by eye.
- It still needs stronger curl and better colour, and it was drawn from above only, not in our renderer. It was slow Python and says nothing about cost.

Matsynth's mud is its best material from above. Its grass reads as crumbs, and its lobed leaves look like flowers.

## 5. The judge

It compares energy per scale for brightness and slope, mean colour, tilt and grain strength (`src/ab.rs`). Lower is better. All rows are against the same willow scan:

| Candidate | Brightness, dB | Slope, dB |
|---|---|---|
| Noise with the scan's spectrum | 0.09 | 6.19 |
| The scan turned on its side | 0.00 | 0.00 |
| A pine scan | 2.49 | 2.99 |
| Matsynth's fitted willow | 3.56 | 4.24 |
| A second willow scan | 9.86 | 2.24 |

It cannot see arrangement, direction or species: a pine beats its own willow, and another real willow fails on brightness. After the tone fit, the brightness distribution is made to match the scan, so that agreement proves nothing.

Our own `bark_score` is fooled as well. On the pine it puts the noise at 0.25 and a second pine scan at 0.94, where lower is closer. Neither should give a species verdict. The energy per scale could serve as an alarm for bark that is far too coarse or too dark. The eye stays the judge.

## 6. Licence

Read from the licence text and [Mozilla's FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/); this is not legal advice.

- **Depending on it:** our own files stay MIT. Whoever receives our build, Wasm and minified script included, must be told where to get the source of the MPL files (section 3.2, FAQ 8, 11 and 16).
- **Copying files or parts of them:** a file that contains their code is under MPL, with our changes to it, and its notices stay (sections 1.10, 3.1 and 3.4).
- **Rewriting an idea:** a new file with none of their code is not a modification under the licence. `STRATEGY.md` already forbids copying another generator's code or data, so this is the only route open to us.
- **Where a lawyer is needed:** before shipping their code in a product or a game store build, before translating their code closely into Rust or WGSL, and for the patent terms.
- **The numbers:** they were fitted to Poly Haven scans, which are [CC0](https://polyhaven.com/license) and may be used for anything. The preset files themselves are part of the MPL repository, so we should not copy them.

## 7. Our principles

| Principle | Matsynth |
|---|---|
| Causes, not sculpted results | Partly: splits, resting leaves and joints. The rest is sculpted |
| Parameters, not templates | Parameters, but fitted per photo to a preset |
| Nothing baked per tree | Holds only if trees share a tile, and then neighbours match |
| No species branch | Holds |

Our bark pattern is also cells and noise, not a simulation. What we do better is tie it to the tree: girth, height, joins, moss and shoot skin. It is also made on the card in milliseconds, in the browser too, and our leaves have their species' outline, veins and time of falling.

## Ideas worth borrowing

**1. Fallen leaves from our own trees. Recommended first.**

- On screen: a bed of the right leaves under each tree, thick near the trunk, thin at the crown's edge, building up in autumn and fading by the next.
- Driven by: each leaf's place, size, outline and fall clock, plus wind. New parameters would be the rate of rot and the curl on drying, both causes.
- Rough cost, an estimate: near the camera, up to one more draw of the leaves the tree already holds; far away, a ground colour from the same fall. No map per tree.
- Smallest prototype: one oak in the Studio, its own leaves drawn a second time at their landing places on flat ground, without stacking. Then add resting on a coarse height grid and compare.

**2. Bark that splits as the girth grows. One test, later.**

- On screen: smooth young bark, first long splits, then deep ridges, so the age fault above would go away by cause.
- Driven by: the girth each stem has added year by year, which the grower knows.
- Rough cost: unknown on the card. The maps must be shared by a species at a few stages of girth, never made per tree, which means several times 11.2 MB per species unless they are smaller.
- Smallest prototype: our own split network, written from the idea, at three girths for the oak, on the existing trunk pictures. It fails if boxes or ledges show at 2 m.

## Faults of our own that this found

- Willow furrows are too black and too regular at 2 m and 10 m.
- A young willow carries old bark.
- The Scots pine has no thick plates low on the trunk.
- Two trees of one species carry the same marks at the same height.

## Not checked

- Matsynth's own tests, its optional card feature and its soil, snow and masonry parts beyond reading.
- Wasm in a real browser; it was run in Node.
- Peak memory of our bark maker, and any time on a quiet machine.
- Fallen leaves inside our renderer, in motion or from eye height.
