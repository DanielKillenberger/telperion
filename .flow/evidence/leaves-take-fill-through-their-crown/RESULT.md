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
