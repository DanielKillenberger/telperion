# Light from the Two Trees

[Counterphase strip](cycle.jpg) runs left to right in two rows, 0, 7,
14 and 21 seconds. [Crossover](crossover.jpg) shows the common ground.
At the silver peak the facing side of the other crown picks up cool light.
At the golden peak the silver tree falls almost into silhouette, with amber
on the nearest branches. Both colours mix at ground level. Dew changes
between the equal-light crossings. The first trial had too few visible
droplets and a broad wash. The final profiles put more light near each crown.

The clock is independent of season. Each cycle uses the raised cosine to
the power 1 + shape, mixed with steady light by depth. A sphere with the
root mean square of the organ box radii approximates its diffuse source.
The shader integrates a radial density proportional to (1 + r²)^(-5/2)
up to the visible surface or through the sky. Both opaque draws precede
both additive draws. Sun maps stay local, and flower light is unshadowed.

## Reproduction

Native ci profile, RTX 3080, NVIDIA 620.85.02 Vulkan, 4 samples, seed 1,
preset ages and default level selection. Use the README paired command at
each time with `--no-figure` and the following `--scene` JSON.

```json
{"sunRed":0.11,"sunGreen":0.13,"sunBlue":0.24,
 "skyZenithRed":0.004,"skyZenithGreen":0.008,"skyZenithBlue":0.034,
 "skyHorizonRed":0.06,"skyHorizonGreen":0.046,"skyHorizonBlue":0.115,
 "skyGlow":0.0,"sunElevation":14,"groundBlue":0.16,"groundDryBlue":0.2}
```

[Single-tree stills](terms.jpg) use the same scene, Telperion at 0 s,
960×720, default hero pose. Read across rows. Each `headless --timing`
run used 8 conditioning frames, 8 warmups and 120 measured frames.
Start with `--family` overlay
`{"supernatural":{"light":{"strength":0,"reach":0,"haze":0,"depth":0,"drops":0}}}`.
Remove one zero in that order per row. All sessions reported valid.

| Added term | Vegetation p50 ms | Tree total p50 ms | Room + vegetation p50 ms |
|---|---:|---:|---:|
| None | 2.2487 | 3.6700 | 2.5754 |
| Floret emission | 2.2508 | 3.6764 | 2.3665 |
| Diffuse light | 2.2569 | 3.6795 | 2.3706 |
| Airlight | 2.2600 | 3.6854 | 2.3747 |
| Cycle | 2.2589 | 3.6864 | 2.3736 |
| Dew | 2.2589 | 3.6861 | 2.3757 |

The third timing column comes from a separate temporary probe moving
the vegetation query's beginning to the room pass, including sky and floor.
All six pictures matched the corresponding standard run byte for byte.
The first combined reading also had slower wood surfacing (1.50 vs 1.41 ms).
These differences include noise. The cycle sets a CPU uniform at the
same peak and adds no GPU pass. Dew issued 2,601 instances. The tree
exceeds the strategy's 2 ms target even with light off.

## Neutral and live checks

Compared `headless --seed 1 --size 384x320` with a separate clean build
of efa323d19. Ordinary, oak, spruce, beech, birch and palm PNGs all matched
byte for byte. An earlier shader moved one blue channel on the ordinary
tree's ground. Keeping the unlit ground expression intact restored it.
The 13 new draw rows change the four catalogue digest inputs, including
walks, serialized overrides and validation refusals. The preset writer
omits the silver phase at its default zero.

The GPU test in `tests/bloom_light.rs` exercises the individual terms,
reverse seek and a paired draw followed by a solo draw. The studio at
1280×900 on headless Chromium 153 (NVIDIA Ampere, hardware adapter)
held seed 1, age 82, wind 0, 193,375 foliage placements and the same
1,410 ms build while submitted instances moved from 209,840 to 209,682
in 2.3 s. Both screenshots inspected. No page, console or request errors.

The MergeFoundry browser launch timed out. Chromium's initial adapter
request also failed. With the locally installed Chromium 153 headless
shell as CHROMIUM_EXECUTABLE and RENDER_HEADLESS=1, npm run test:render
passed eight presets, the age dial, whole/bare/leaf views, both timing
sessions, both orbits and software adapter refusal. The first orbit
while nextest used the GPU missed the 33 ms worst-frame bound at 100 ms.
After those GPU tests completed both orbits peaked at 16.8 ms. No threshold
or assertion changed. The optional soak was off.

## Gate and review checks

The first full gate exposed four stale catalogue digests, the redundant
zero phase in a preset and a preset reference inside a renderer library
test. After updating the digests, omitting the default and moving the
preset check to integration, the full gate passed 1,322 nextest cases,
137 core tests without geometry and 260 Node checks. The package stayed
under its artifact ceilings. Both generation_limit_guard and compile_size
passed. A subsequent paired readback regression reproduced the acceptance
of two BGRA targets and passed after requiring RGBA8 sRGB on both.
Older saved supernatural groups failed to load without a light field.
An RGBA32 float target also failed GPU validation even with the lights
off. Both failures reproduced in focused tests. They now pass with a
neutral default and a check for additive blending before drawing dew.
