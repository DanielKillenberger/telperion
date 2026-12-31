# Oregon white oak material trial

## What to look for

The [Oregon State gallery](https://landscapeplants.oregonstate.edu/plants/quercus-garryana) shows
two different scales of breakage. In quga505 the long vertical lines wander and
divide, with shorter seams interrupting them. In quga27 the old tree has short
pale blocks separated by darker, irregular channels, with rough patches that
cross several blocks. The right side of the requested bark detail shows runs of
deep shadow along sinuous ridges and fine breaks in the lit edges. I used the
three views for inspection only.

## Controls

Base b223e200f. Run the native Studio renderer with Oregon white oak seed 7 at
its preset age of 40. Use the same trunk point 1.3 m up, 40° off the sun, level,
38° field of view. Read each row from 0.3 to 0.9 to 2.5 m. The camera stands
the stated distance from the nominal radius, before local displacement.

The shipped oak has 32 mm ridge scale, 55 mm plate scale, stretch 3.44,
furrow strength 0.94 and depth 1. Radius already opens the relief over one to
2.5 ridge widths in `bark.wgsl`. A separate maturity ramp is off. The shared
bake in `bark_bake.wgsl` can mix its ordinary relief with a field that opens
upright cracks more than transverse ones. The mix follows `barkShedding`
through `bark_layer_share` in `inputs.rs`. At 0.05 the oak gets half the mix,
at 0.10 the full mix. These are static fracture sites with local changes in
relief and flaking. They do not redistribute stress after a crack opens.

## Reproduction

Build `cargo build --profile ci -p telperion-render --example bark_close`.
For each trial write the stated overrides as a partial JSON family, for example
`{"material":{"plateScale":0.115}}`. Omit FAMILY for the preset.

```sh
SUN=25 FAMILY=trial.json target/ci/examples/bark_close oregon-white-oak 7 out \
  near=1.3,40,0,0.3,600 mid=1.3,40,0,0.9,600 far=1.3,40,0,2.5,600
```

For motion, a disposable copy of that example rendered the same settled view
then raised the eye 0.5 mm per draw for 12 draws, target fixed. Compare the
central 96 × 96 green samples to the preceding draw in 8-bit code values.
This includes real parallax and changing visibility. It measures temporal
change and cannot by itself establish perceptual smoothness. The same probe
timed `mesh::drawn` and read Linux process VmHWM just after it, before device
creation. That peak includes the host process and excludes device memory.

## First screen

I rendered 11 row sets at sun elevations 25° and 65°. The higher sun puts
this part of the trunk in canopy shade. Every comparison used the same seed,
radius 193 mm at the target, foliage and pose.

- Plate scale 115 mm alone barely changed the outline of the seams. Stretch
  1.6 alone and paired with that scale broke the plates into a conspicuous
  tile pattern. On that pair, increasing weathering strength from 0.425 to
  0.75 and then ramping furrow strength from 0.38 to 1 over radii 50–230 mm
  left the grid visible. Mature colour matched the preset base RGB throughout.
- At shedding 0.05 and 0.10 on the original, long dark channels came through
  at the expense of the ragged plate faces. At 0.10 the trunk appeared
  unnaturally smooth even up close. All peel colours matched the base
  (0.155, 0.145, 0.13) to avoid black default exposed patches.
- At ridge scale 22 mm and stretch 2.7, seams still strongly outline each
  plate. Lowering depth to 0.65, cavity to 0.58 and furrow strength to 0.68
  softened the shadows. Keeping that depth and cavity and ramping furrows
  from 0.35 to 0.83 over radii 50–230 mm made little further difference.
  The same broad, rounded faces persist at arm’s length.

Mean successive green change over 12 steps in order of increasing distance

| Trial | 25° | 65° |
|---|---|---|
| Preset | 0.13 / 0.05 / 0.14 | 0.08 / 0.03 / 0.10 |
| Softer | 0.08 / 0.04 / 0.14 | 0.06 / 0.02 / 0.09 |
| Softer with maturity | 0.09 / 0.04 / 0.14 | 0.06 / 0.02 / 0.09 |

Single growth readings ranged from 93 to 293 ms under concurrent work.
The 25° softer maturity trial took 156 ms against 108 ms for the preset,
a provisional increase over 5% reported to the host. Peak process memory in
those two runs was 18,388 and 18,492 KiB respectively. Quiet measurements
and the 1440p comparison remain outstanding.
