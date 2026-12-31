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
those two runs was 18,388 and 18,492 KiB respectively. See the second trial for repeated measurements.

## Static approximation, 31 Dec 2026

Recommendation to the host: keep the shipped material. The two changes below
preserve fine grain and cost little per frame, but the large rounded plates
persist. Neither tests a fracture history that evolves over successive years.

The host approved a disposable native renderer copy. It modified only the
composed bake source at runtime for these tests. Each sheet shows the original,
softer maturity settings, orientation alone on those settings, unloading alone
on them and both changes together. Columns are 0.3, 0.9 and 2.5 m.

| Seed | 25° | 65° |
|---|---|---|
| 7 | [sun](trial-7-25.jpg) | [shade](trial-7-65.jpg) |
| 2 | [sun](trial-2-25.jpg) | [shade](trial-2-65.jpg) |

For orientation, retain the primary ridge's across component before taking
its cell in bark_bake.wgsl. Multiply pri_open by
`mix(0.24, 1.28, smoothstep(0.35, 0.95, first.across))`. This opens seams
facing circumferential tension and pinches transverse ones. Seed 7 shows a
sharper, almost straight crosscut at centre right. Seed 2 retains large
unbroken faces. Reducing ridge scale from 32 to 22 mm only narrows the tile
from 384 to 360 mm because bake_tile_size floors it at 360 mm.

For unloading, replace the distance primary.x in the first smoothstep of
sec_gate with `primary.x / pri_open`. Wider primary openings suppress secondary
ones over more of the surface. Alone the change was hard to see. With both
changes, orientation still dominates. The original grain and weathering paths
stay active. Local radius modulates furrow strength as before. These tests
use different mature specimens, with no longitudinal growth comparison.

I read back the first 1024² RGBA8 bark map. Across each column and row boundary
I averaged absolute neighbour differences in the height channel. The combined
trial's wrap boundaries averaged 5.04 and 1.53 codes, at the 78th and 36th
percentiles among all boundaries. Neither looked like a seam. Mean horizontal
normal-channel differences across columns rose from 27.58 for softer maturity
to 28.67 combined. This includes edges as well as grain.

At 0.3 m the original, softer maturity and combined mean motion changes were
0.135, 0.087 and 0.093 on seed 7 in sun, 0.081, 0.062 and 0.069 in shade.
On seed 2 they were 0.071, 0.248 and 0.270 in sun, 0.031, 0.117 and 0.123 in
shade. The seed 2 increase merits attention even though the largest single
step averaged only 0.276 codes. At 0.9 and 2.5 m the combined means stayed
within 0.008 codes of the original. Motion was measured numerically only.

## Cost

RTX 3080, 2560 × 1440, seed 7, 25°, 01:56 CET host GPU slot. TIME=1 on the
same instrumented native example with tile readback off. Each value averages
two medians in reverse order, each median from five 40-draw batches after
20 warmups. These are fenced frame times including CPU submission. The GPU
sample during the run showed 97% for the probe and no other active compute.

| Condition | 0.3 m | 0.9 m | 2.5 m |
|---|---:|---:|---:|
| Original | 7.159 ms | 5.970 ms | 6.264 ms |
| Softer maturity | 7.208 ms | 6.005 ms | 6.323 ms |
| Both | 7.275 ms | 6.027 ms | 6.354 ms |

Largest combined increase over original was 1.62%. The same two 1024²
RGBA8 maps with mips take 11,184,808 bytes per bark layer in every trial
by Pair::layer_bytes. This is allocation arithmetic. Total device residency
and cold bake time were not isolated.

CPU load average was 26–28. The original and softer maturity medians across
12 launches each were 136.8 and 158.4 ms, above the 5% escalation threshold.
I reported this to the host. A separate generation-only run alternating
original, maturity, maturity, original ten times gave 119.1 and 115.6 ms
with ranges 100–163 and 103–156 ms, median peak RSS 18,434 and 18,484 KiB.
The CPU difference remains inconclusive. The bake runs after generation.

Both repository guards passed on shipped sources (three tests each, one
existing ignored case each). The native trial rendered all 60 stills and
720 motion steps. Plane and redwood remain unchanged by construction. The
experimental shader would affect shared materials if promoted, and neither
species was qualified against that disposable version. No browser, CPU bake
parity or cross-engine claim follows from these native probes.

## Primary spacing and shoulder profile

The host rejected the orientation and unloading changes. The next disposable
test starts again from the original preset and the original 384 mm tile.
Changing the primary field from 10 × 3 to 16 × 3 changes nominal circumferential
spacing from 38.4 to 24 mm. The site jitter, warping, secondary field and
grain stay intact. This is a diagnostic change to the periodic bake only.

The independent shoulder test retains the original spacing. In the primary
plateau only, offset edge distance by 0.025 times chips plus 0.012 times
splinters. Use smoothsteps over 0.018–0.084 and 0.065–0.19 with weights 0.82
and 0.18, keeping the −0.52 offset. Narrow the primary slit smoothstep
from 0.012–0.125 to 0.009–0.075. The fourth condition combines both tests.
Naga parsed and validated all four composed shaders offline.

**Result.** Neither change resolves the broad closed cells across both seeds.
I recommend keeping both out of production. At 0.9 m on seed 7 closer spacing
makes the long channels finer. On seed 2 they line up in conspicuous parallel
bands, particularly on the lit left side. The shoulder change alone sharpens
the outlines of the same large polygons. Together they leave long, enclosed
loops. Fine grain is still visible and I saw no straight wrap seam. These
results give no clear candidate for the conditional younger-girth test.

The 02:12 CET run produced 48 stills and 576 motion steps. All twelve stock
PNGs matched the originals byte for byte. Rows show stock, narrower spacing,
flatter shoulder, then both. Columns show 0.3, 0.9 and 2.5 m.

| Seed | 25° | 65° |
|---|---|---|
| 7 | [sun](profile-7-25.jpg) | [shade](profile-7-65.jpg) |
| 2 | [sun](profile-2-25.jpg) | [shade](profile-2-65.jpg) |

| Bake | Height wrap percentile X / Y | 0.3 m motion, seed 7 sun / shade | Seed 2 sun / shade |
|---|---|---|---|
| Stock | 77 / 81 | 0.135 / 0.081 | 0.071 / 0.031 |
| Spacing | 81 / 73 | 0.164 / 0.103 | 0.203 / 0.085 |
| Shoulder | 94 / 67 | 0.161 / 0.091 | 0.116 / 0.065 |
| Both | 71 / 82 | 0.126 / 0.084 | 0.246 / 0.113 |

The shoulder alone raises the horizontal wrap difference to 8.12 codes
against a 4.50 mean. Other interior boundaries still exceed it. Seed 2's
higher motion signal with both changes was reported to the host. At 0.9 m
and 2.5 m all means remained within 0.014 codes of stock. This was a visual
diagnostic only. The preceding frame timings do not cover these shaders.

## Intermittent secondary splits, offline preparation

The host rejected fixed spacing and the shoulder change. This disposable
probe keeps the stock primary sites and profile. Within a warped primary cell,
one curved line follows the stem. The cell seed shifts its centre, tilt,
bend and endpoints. The opening tapers towards both ends. It increases with
the squared component of the line normal along circumferential tension in
cell coordinates. This is a directional approximation, with no stress solver.

The opening fades in over primary edge distances 0.18–0.34 and only where
the strongest secondary, cross or tension slit leaves enough intact surface.
Local variation breaks it into shorter runs. The opening controls both width
and depth in the existing height field. There is no separate map. Girth acts
through the existing relief and shading response on the whole field. The
bake has no access to an individual tree's history or current radius.

For an offline check I evaluated the added mask with the CPU field at
1024². Of 1,048,576 texels, 19,522 had nonzero weight and 6,521 exceeded
0.3. No positive weight occurred at a primary edge distance of 0.18 or
less or an intact fraction of 0.34 or less. Two runs produced identical
8-bit masks. The maximum absolute weight difference on the first row and
column after translating by (1, 1) tiles was 0.000027 rounded up. This
checks a diagonal repeat only. The mask showed isolated tapered runs.
Naga validated both WGSL modules and both repository guards passed.

| Seed | Radius at 1.3 m, age 12 / 40 | Existing relief factor, age 12 / 40 |
|---|---|---|
| 7 | 49.09 / 192.68 mm | 0.194 / 0.705 |
| 2 | 50.18 / 193.97 mm | 0.216 / 0.705 |

The table uses generated radii and bark_relief_cpu with the preset's 32 mm
ridge scale.

## Local split comparison

**Keep the shipped bake.** The additional short incisions preserve grain and
leave the enclosing outline of each broad plate intact. On seed 7 at age 40,
0.3 m and 25° sun, look beside the existing dark split on the pale plate just
right of centre. On seed 2 a narrow dark line appears on the centre-right
ridge. The effect is difficult to pick out on young stems and at 2.5 m.
I saw no added closed rings, regular striping or straight texture seams in
these views. This is a visual judgement across two seeds.

| Seed | 25° | 65° |
|---|---|---|
| 7 | [low sun](girth-7-25-label.jpg) | [high sun](girth-7-65-label.jpg) |
| 2 | [low sun](girth-2-25-label.jpg) | [high sun](girth-2-65-label.jpg) |

The native run from 02:53:21 to 02:53:41 CET used the cameras above.
All 24 stock/local pairs had matching logged eye and target coordinates.
Between ages the camera follows the nominal surface at 1.3 m. All twelve
age-40 stock PNGs repeated byte for byte. The table gives mean absolute RGB
differences between stock and local over the whole 600² frame in 8-bit codes.
At age 12 less of the frame is bark. The numbers include background and
shadow, so differences between ages alone cannot identify a growth effect.

| Seed | Sun | Age 12 at 0.3 / 0.9 / 2.5 m | Age 40 at 0.3 / 0.9 / 2.5 m |
|---|---|---|---|
| 7 | 25° | 0.033 / 0.022 / 0.010 | 0.755 / 0.530 / 0.210 |
| 7 | 65° | 0.034 / 0.020 / 0.005 | 0.340 / 0.215 / 0.088 |
| 2 | 25° | 0.155 / 0.038 / 0.007 | 0.587 / 0.559 / 0.144 |
| 2 | 65° | 0.106 / 0.023 / 0.005 | 0.199 / 0.174 / 0.046 |

Across 576 motion steps the largest change in a 12-step mean was about
0.0032 codes, from 0.0453 to 0.0421 for seed 2 at age 12, 65°, 0.9 m.
The centre patch can include background at distance. This comparison
does not establish perceptual smoothness.

Translating the CPU mask's first column by one tile horizontally gave zero
maximum absolute weight difference. Translating the first row vertically
gave 0.00000769. On the GPU the baked height map's horizontal wrap averaged
4.293 codes in both versions (77th percentile stock, 76th local). Vertical
wrap averaged 1.616 and 1.629 respectively (81st percentile each). These
summaries repeated over both ages, lights and seeds.

The renderer scales a shared relief field with radius. The same split paths
exist in the map at both ages. This experiment demonstrates no initiation,
propagation or healing of new cracks with age. It carries no new timing claim.
