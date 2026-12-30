# Leaf fill

The first comparison used the same two views, sun, mist and wind phase on
the experimental forest branch. The camera looks across a stream. In the
opening 1300 × 900 crop, a diagnostic draw identified 555,374 visible
broadleaf pixels belonging to trees at least 20 m away. Sort their display
luma (0.2126 R + 0.7152 G + 0.0722 B) and average each extreme tenth.

| Opening | Dark tenth | Bright tenth |
| --- | ---: | ---: |
| Before | 55.4 | 147.2 |
| First, too dark | 31.5 | 142.7 |
| Second, accepted light | 43.4 | 146.9 |

The second study gave 42.2 and 142.5 on the walk. At the opening no
measured pixel in that set fell below 8 without haze. These are the
prototype observations that motivated the shared change. They do not
measure the performance of the master branch.

## Shared implementation

Base 534ab3fb2. Both shaders use the recorded crown depth, the material's
existing strength and the visible fraction of the sun before directional
self-shadowing. The single-tree path retains its local cluster term.
No new storage or draw pass. At maximum shelter the sky beside a leaf
retains 40%, diffuse return from neighbours 61% and the indirect light
behind it 58%. The sun term itself is unchanged. The per-tree tint in
shade comes from the material's hue span. The original brightness range
still supplies the lightness.

The generation guard, shader validation and compile-size guards passed on
30 Dec 2026. The focused GPU case in `canopy_terms` exercises intermediate
depth, fully lit and open controls, zero crown shade, and independent
brightness and hue ranges. Run it with `lobe_shade` and `petal_white`.
The comparative pictures on the experimental branch include scene-only
material adjustments and finer leaves on two beeches. Verify renderer
performance separately in a quiet run.

## Partial shade and independent tint

At 29% visibility a deep leaf with full chroma had multiplied even direct
sun by (0.82, 0.91, 0.925). Send the original sun colour to the direct
and rim terms and the sheltered colour to the ambient and fill terms.
At zero brightness span the former stored warmth erased tree identity.
Keep the signed tree phase in the same packed half word and apply the
brightness and hue spans separately. Quantizing before scaling can move
the original sun multiplier by about 0.00003 in one channel. The test
separates direct and ambient reflection at 29% visibility and checks a
nonzero hue span at constant brightness. Both CPU guards passed again.

## Thin crowns

The owner on 30 Dec 2026 wrote “the leave color has improved on the
beeches in front but not the birches in the background before the spruces.”
The opening of the accepted second study shows two birch patches at
y 450–760. Restrict to birches over 20 m away. Group visible samples
by tree and draw index, then give each blade or grouped proxy equal weight.
All measured blades use mesh level zero, four triangles. All four grouping
levels have a spread of crown depths. The mean of their unit lighting
normals has length 0.42 and 0.38 respectively, far from alignment.

| Measure | x 480–700 | x 950–1300 |
| --- | ---: | ---: |
| Visible blades or groups | 5,153 | 11,170 |
| Depth median (p10–p90) | 0.59 (0.16–0.87) | 0.60 (0.17–0.87) |
| Direct / indirect, clear (%) | 0.73 / 99.27 | 2.38 / 97.62 |
| Direct / indirect / air (%) | 0.62 / 81.48 / 17.90 | 1.71 / 63.28 / 35.01 |
| Hue, clear (degrees) | 91 (85–96) | 90 (84–95) |
| Hue, haze (degrees) | 87 (81–92) | 74 (62–82) |
| Inner / outer luma, clear | 71 / 93 | 74 / 97 |
| Inner / outer luma, haze | 77 / 96 | 93 / 113 |

The light shares use linear HDR before display mapping. Draw black,
direct light alone and all light through the same atmosphere. Subtract
black to isolate the contribution of the surface. Inner means depth
above 0.75, outer below 0.25. On the two main birches the deepest band
(depth 0.8–1) received about 54% overhead compared with 12% on the two
beeches. Diffuse fill alone supplied about half the clear picture.

The new rule screens only overhead in excess of the leaf's recorded sky,
respecting the renderer's existing minimum. It leaves more of that return
on the sun-facing side of the crown. It acts before local cluster shade
and uses the existing crown direction. No species, grouping or distance
switch. The experiment also adjusts colour rows in the scene and draws
two beeches one mesh level finer. Those choices are outside this patch.

## Fourth column

The same browser study with the corrected direct and indirect paths, the
thin-crown correction and the separate scene changes gave these results.
Matched visible samples still showing the same birch in each study include
5,100 and 11,147 blades or groups from the second study respectively.

| Inner / outer brightness with haze | Left | Right |
| --- | ---: | ---: |
| Second | 76.8 / 96.0 | 93.2 / 112.6 |
| Fourth column | 64.5 / 95.0 | 84.5 / 111.9 |

Median display hue shifted 87° to 79° and 74° to 66° toward yellow.
On the full bank the darkest tenth averaged 42.2 at the opening and 41.0
on the walk. None of the sampled broadleaf pixels at the opening fell
below 8 with haze off. Lit plane hue moved 71.5° to 71.4° and fern hue
79.6° to 80.0°. The right birch remains softer and slightly stippled in
the shaft. The new meshes are a study of two poses, not a transition test.

On the shared branch the generation guard and shader validation and
compile-size guards passed. The focused GPU tests ran, with no skips,
on 30 Dec 2026. Both new canopy cases, both existing lobe shade cases and
the white petal case passed. Run the integration binary built with
`cargo test --profile ci -p telperion-render --test all --no-run` with
`canopy_terms::crown_fill_keeps canopy_terms::a_thin_crown lobe_shade:: petal_white:: --nocapture --test-threads=1`.
No quiet timing, memory or motion verdict yet.
