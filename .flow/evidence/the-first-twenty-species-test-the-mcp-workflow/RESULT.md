# Twenty species through the local maker

## Current status · 31 Dec 2026

**0/5 first passes, 2/5 provisional after repair.** This supersedes
earlier counts below and in draft #624. Independent Opus QA passed
European hornbeam (fruit uncertain) and paper birch with minor faults.
No fatal faults. Hold at five. Recheck on release code. Pilot generator
`b223e200f`, matched card repairs for 2–5 on painter `c4b559063`.

| Still in repair | Observed majors and remaining diagnoses |
|---|---|
| Copper beech | Closer evidence overturned the provisional pass. Nefi still looks knotted beyond seed 5's junction. Overlap in projection is supported, a physical knot is unproven. Smooth orange fruit lacks the woody bristly cup. Current scales are inactive and the ovary split allows only two parts at most. Other organ combinations remain untested. |
| Quaking aspen | Keep lelo unchanged. Thick trunks, separated crown and exposed twigs remain. Annual leaf demand and retired wood explain the measured sections. No hard diameter floor established. Cap alone was insufficient. Reject both taller-neighbour trials. They changed the site, narrowed every crown below the edge target and still exceeded 25 cm. |
| Kwanzan cherry | Keep sora bloom, luma wood lead and rova colour separate. Seed 5's heel persists at a grown elbow without a residual radius spike. April leaves stay lime. No independent young pigment in the traced controls. The tested shared palette dulled summer green. |

**Measurement and judgment.** The aspen source gives 25 cm as typical
at maturity, without specifying breast height or age 45. Keep the
judge's 25 cm bar. The open reporting defect is in
`scripts/tree-check/bundle.py::size`, which prints equal endpoints as
“up to”. In `draw.py::measure`, the family supplies the specimen and
Oregon white oak supplies the comparison profile. The packet uses
completed metrics for framing and measurements, ignoring the process
status and oak checks. Those failed comparisons do not grade aspen.
The MCP maker reads core metrics directly and checks growth, foliage,
variation and species aims (`telperion-maker/src/{measure,record}.rs`).
Blind visual QA is separate. No general generator limitation follows
from a failed fit.

## What changed since the [plan](../the-tree-maker-is-ready-for-a-series/PLAN.md)

The host selected `b223e200fb47a37bfd54ec76b59d65a61e7bf9cd` for the
initial hornbeam. At that baseline engine files matched 0.8.0 (`81c67123f`).

Verified in this revision's history and files, in [series order](../the-tree-maker-is-ready-for-a-series/SERIES.md).

| Prerequisite | In master |
|---|---|
| Series maker | e90fc1b26, later crown measurements and timber choice 6322978c9, start refresh d182d7556 |
| Clear trunk | 8d61604e3 |
| Leaf outline area and drawing the whole conifer leaf budget | 057419081 covers both |
| Oak bark folding at a bend | 39765fc80 and the later correction 7000c2a55 |
| Shoot cover | dd7f66232 includes #591 even though the spec remains open |

A change to shoot placement, growth or a start invalidates comparisons until
rechecked. The twig joint work and the young shoots' spines at those joints
remain open. The old plan's parallel workers, Mac transfer and Studio shipment
do not apply. Use one local server with at most four threads. Keep four looks and two
makings at most. Stop before 21. Five common failures in twenty go to the host.

## Starts

The host selected Studio's `apps/studio/maker/starts` at the revision above.
Copied its eleven tree documents byte for byte into a separate `_starts` folder
as `*.family.json`. The other nine are built into the engine.

- Saved trees — american-witch-hazel, chinese-windmill-palm, common-hawthorn,
  crape-myrtle, ghost-gum, london-plane, para-rubber-tree, red-frangipani,
  small-leaved-lime, teak, umbrella-thorn-acacia.
- Presets — date-palm, european-beech, japanese-maple, norway-spruce,
  oregon-white-oak, scots-pine, silver-birch, weeping-willow, yoshino-cherry.

Of the eight additions in PLAN only London plane ships here. Its plate scale,
ridge scale, shedding and curl match the four approved numbers (0.09, 0.03,
0.75, 0). Use its bark on another tree or on the plane itself. The maker
forbids starting a species from its own build.

The local cache has eight differing documents among those eleven, including
different plane leaves. It also has nine library starts. Five match planned
names (Italian cypress, western red cedar, Madagascar baobab, quiver tree,
English yew), plus coast redwood, giant sequoia, hinoki and sugi. Joshua tree
and Indian banyan are in `_december` only. None of these local variants,
old sweeps or prior makings entered the pilot.

## Source snapshot

The isolated pilot cache holds each original `target.json` and its named
photographs from the species cache.
Checked all 200 sequence numbers and unique slugs. For 1–20, each sheet
names its slug, has diagnoses and targets, and each of 227 objects under `numbers` (including leaf arrangement)
has a source field. The sheets list 116 December references counting repeats.
All 91 photographs decoded with ImageMagick and carry page, author and licence
fields. This checks provenance fields only. Source claims and licences have
not been independently audited. Each sheet has two whole views and leaves.
Kwanzan cherry and crabapple lack a separate trunk photograph. PLAN flags
aspen, weeping cherry and fig for missing open-grown trunk data.

SHA is the first 16 hex digits of SHA-256 over the original target bytes
followed by the named photographs in filename order.

| # | Slug | Years | Fields with sources | December references | Photos | SHA |
|---|---|---|---|---|---|---|
| 1 | european-hornbeam | 60 | 12 | 6 | 5 | `7c142400928bb785` |
| 2 | copper-beech | 70 | 14 | 6 | 5 | `b62711b12ecad4eb` |
| 3 | quaking-aspen | 45 | 9 | 6 | 5 | `48e039ce394babe6` |
| 4 | kwanzan-cherry | 35 | 11 | 6 | 3 | `cfd872c3579d5a99` |
| 5 | paper-birch | 50 | 12 | 6 | 5 | `495601d55d81109d` |
| 6 | london-plane | 80 | 13 | 6 | 5 | `f2cc8e098349e420` |
| 7 | european-rowan | 40 | 12 | 6 | 5 | `5f8b50e75d43df33` |
| 8 | weeping-higan-cherry | 40 | 9 | 5 | 4 | `0ab7ab5b6f4f5646` |
| 9 | river-birch | 35 | 14 | 9 | 5 | `7e800f24f0123c38` |
| 10 | sycamore-maple | 70 | 12 | 6 | 5 | `f8c52f151aa7c4c8` |
| 11 | red-maple | 60 | 12 | 6 | 4 | `ddecff7d38ab25b1` |
| 12 | orchard-apple | 35 | 12 | 5 | 4 | `7e340db054b5e373` |
| 13 | japanese-flowering-crabapple | 30 | 10 | 5 | 3 | `b6467541efe89765` |
| 14 | golden-chain-tree | 30 | 9 | 6 | 5 | `c111b1f980e7e609` |
| 15 | katsura-tree | 60 | 11 | 6 | 5 | `eeff1bbc41abdfe9` |
| 16 | saucer-magnolia | 35 | 10 | 5 | 4 | `77420323e8d20c41` |
| 17 | english-holly | 35 | 9 | 5 | 5 | `44e37919dacd77ca` |
| 18 | horse-chestnut | 70 | 12 | 6 | 5 | `e08817edcb9e8bf2` |
| 19 | southern-magnolia | 60 | 12 | 6 | 5 | `f5f6e85656d98c83` |
| 20 | common-fig | 35 | 12 | 4 | 4 | `71dd6b65fe727db2` |

## The 26 deferred trees

These are engine capabilities inferred from landed code and specs. None of
the following qualifies as an accepted species from this pilot.

| SERIES entries | What can be tested now | What still needs checking |
|---|---|---|
| 156–157 silk floss, kapok | Bark prickles (44c6746b8) | Size and loss with age |
| 158–160 coral tree, dog rose, blackberry | Young shoots with prickleEarly and hook (5715d7ad7) | Leaf stalk placement and cane habit |
| 161–163 blackthorn, sea buckthorn, argan | Shoot hardening (fe8d61183) | Shoot tips that later grow on, split bole in argan |
| 164–166 bougainvillea, fever tree, barberry | Keep deferred | Joint placement, including paired spines, remains open in wood-and-shoots-can-harden-into-thorns-and-prickles |
| 167–175 all nine palms | Frond axil clusters (48e15b90b), staggered fronds (7000c2a55) | Verify fruit actually borne through MCP. Royal palm crownshaft and traveller's flat fan need separate inspection |
| 176–177 olive and bristlecone | Keep deferred | Hollow or strip-dead bole. Retaining dead branches alone does not supply this |
| 178–179 broom and gorse | Keep deferred | Green shoots replacing leaf function and gorse's leaf spines |
| 180 silver banksia | Persistent woody cones (2ef171d14) | Spike to woody fruit transition and species fidelity remain unproven |
| 181 wisteria | Keep deferred | Support and twining. A trained free-standing tree changes the target |

The historical blanket palm exclusion in docs/tree-maker.md predates #530.
The maker's observed fruit result still matters. The 18 entries above with
a relevant new capability need a trial before the host changes the queue.

## Conflicting measures to watch

Five sheets flag disagreements between measurements in metres and the
photographed proportions. Hornbeam, rowan and sycamore maple give crown
width ratios of 0.38 vs 1.04, 0.34 vs 0.65 and 0.25 vs 1.40 respectively.
Plane and southern magnolia give clear trunk shares of 0.17 vs 0.09 and
0.25 vs 0.06. Keep both sources in the sheet and check the maker's actual
aims. Its `numbers::of_sheet` excludes estimates of width in metres when
a share exists and prefers a clear trunk share over metres.

## First making

On this workstation `cargo build --profile ci -j4 -p telperion-tune` took
97.4 s. With `TELPERION_SPECIES` set to the snapshot above, four maker
threads and `TELPERION_TUNE=target/ci/tune`, `bash scripts/tree-maker.sh --learn`
took 1,281 s elapsed, including 493 s stopped for other measurements
(01:37:57–01:41:00 and 01:42:50–01:48:00 CET). About 788 s active,
3,149 CPU seconds. All 20 sweep files matched the shipped readings as
parsed JSON, generator `31309a6fe00f3f33`. No old reading was reused.
The last start was still learning at 01:54 when the GPU reservation ended.
These are costs during parallel work, unsuitable for speed comparisons.

A local stdio MCP client initialized the same server without `--learn`,
listed its five tools and called begin, start, causes, improve twice and
finish. The maker drew seeds 1 and 2. Look 1 used small-leaved lime alone
after trying a 60/40 blend with European beech, with beech timber, bark
and leaves. The 60-year target uses the photographic width share. The
narrower Tallo estimate was for predominantly forest trees. The nut size
and cluster count are estimates based on the sheet and leaf photo.

### 1 · European hornbeam, age 60 · First pass failed

Selected look 2 of 3. Look 1 hid the stem in a low, uneven skirt and the
autumn spray looked pink. Look 2 exposed the main forks and turned the
spray yellow. Look 3 narrowed the blades but the green crown became pale.
The maker called for a second look. The blades are round with weak teeth
and the brown nuts lack the conspicuous hanging bracts. Increasing wing
length did not recover those clusters. This is an unresolved fit, with no
new engine gap established by one trial. The cone spec already notes a
two-lobe limit for this species' three-lobed bract.

- 199 s elapsed including 99.3 s solving, 35.2 s drawing and 2.64 s
  checking. Each look tried 38 candidate trees over two rounds.
- Four seeds at finish, no severe numerical faults. Mean height 12.3 m,
  crown width to height 1.01. Trunk diameter 0.575 m exceeded the maker's
  0.49 m upper target. Upper limb angle 55.2° exceeded 55°, and the
  width share low in the crown was 0.757 against a maximum of 0.70.
- In the snapshot at `european-hornbeam/made/1/`, keep `family.json`
  (recipe), `record.json` (inputs, steps, measures, faults and gaps),
  `begin.jpg` and `look-1.jpg` through `look-3.jpg` beside the source folder.
  These local files contain or accompany reference photography and stay
  off the forge. SHA-256 for the recipe, record and selected image follows.

```
614a504fb9e177de1ca091292f16ba11d46c7d78e7cba3ba1d2cc79bddf3b155  family.json
799a71ca1f1f5647805abe5bfb70598abdf485b829dae7b42dc21cae30ba805e  record.json
ef12267c181d28547b1e5c6c32b5eedf86a54bedf7d3dc5e9af1388044fda580  look-2.jpg
```

At the first checkpoint, first-pass acceptance was 0 of 1 judged. No recurring fault
was established and no blocked species identified. Entries 2–20 awaited the
host's QA decision. Release verification remains open.

### Blind QA, first making

Opus 5.6 found three major faults on the selected sheet. Foliage reached
the ground, hiding the trunk despite the mean clear share of 12% (H).
Blades read round, flat and smooth instead of pointed, oblong, pleated
and toothed (L). Dark green limbs met a grey trunk abruptly (C). Pale
blotches instead of longitudinal lines and tan-pink autumn foliage were
minor. Fruit and bracts could not be confirmed.

The first recipe carries a separate green shoot pigment (linear RGB
0.095, 0.13, 0.06) on wood up to 5 cm in radius. The bark_youth shader
fades this to the older pigment between 5 and 10 cm. Moss is at 0.5.
The original recipe, record and sheets remain in making 1.

### Where the green limb comes from

[Four bare views](wood.jpg) of the first recipe at seed 2 with identical
lighting and camera. Top left is unchanged. Removing moss alone (top right)
leaves the green limbs. Reducing the shoot pigment radius to 3 mm with moss
unchanged (bottom left) restores grey limbs. Removing moss too (bottom right)
keeps them grey. The change follows the radius of new wood, with a smooth
transition to mature colour at 6 mm. Dark shadows remain.

The maker's clear height is the second percentile of foliage positions
(`species_metrics/form.rs`). A branch can hide the trunk below that.
The second making therefore re-read the width of the crown near the ground
with the open gap beneath branches taken into account. It used 0.35 of
height in the lowest fifth as a visual estimate, kept the sheet's 4–14%
clearance, and adjusted upturn, shoot reach and apical control. Nothing
was cut away. The beech timber choice stayed fixed.

### Repair · Making 2, look 3 of 3

On the same engine, `begin` with `anew` opened a separate folder.
`start` used lime with beech bark, leaves and wood. After `causes`, two
`improve` calls changed existing rows. `finish` kept look 3. The wood
physiology object compares equal to making 1. Active time about 189 s
(724 s elapsed, including 535 s waiting for the card). No severe numeric
flags on seeds 1–4. Their mean trunk diameter rose from 57.5 to 62.4 cm,
clear height rose from 12.0 to 19.2%, and mean width in the lowest fifth
fell from 75.7 to 43.3% of height. Width to height of the crown as a
whole stayed close to one (1.01 to 1.02). The foot is visible now, but
the repair overshot both the 4–14% clearance and 25–49 cm diameter aims.

Held-out measurements from `scripts/tree-check/draw.py` at age 60 and
display phase 0.75. The low width is the mean of the two lowest crown
profile bands. Each percentage is relative to the same tree's height.

| Seed | Height | Diameter | Clearance | Low width |
|---|---|---|---|---|
| 5 | 12.20 m | 62.2 cm | 20.4% | 5.38 m (44.1%) |
| 6 | 13.38 m | 66.5 cm | 25.3% | 4.53 m (33.9%) |
| 7 | 12.55 m | 55.7 cm | 19.2% | 6.05 m (48.2%) |

The local snapshot keeps `european-hornbeam/made/2/` beside making 1.
SHA-256 of the repair files follows.

```
cda61b2180ca8996d430029c1cbb486b9e7f5ab642f111fd89f5ea435587c193  family.json
db04973665354ae8f0ab35e3698a82c080360aaaa025c50d99610061cc262b5a  record.json
beb9073e3dbc084cac14e7f8e4d67353475ed0739bd7928de2c8ff46c43934c1  look-3.jpg
```

### Recheck bundle and gaps

`scripts/tree-check/draw.py` drew the September family, two views of seed 5
plus 6 and 7, the foot, shoot and foliage unit. `card.mjs` made the portrait.
The same camera helpers drew seed 5 at phase 0.49 in June for a whole tree,
spray, flat unit and foot, plus a bare fork for the paired photograph.
`check.py judge` built the local blind rubric pack in `raw/check/first/0/tasa/`
with the existing checked source pack. The sheet adds the seed labels and
measurements above. The fifth picture is `summer.jpg`. The main pictures
and card use 21 September, near the requested fruiting date. No maker notes
go to the judge. One recheck by Opus was requested from the host.

- **Fruit structure.** The three-lobed persistent bract is a documented
  [engine gap](../../specs/a-cone-s-scales-stand-along-its-axis-and-stay-for-years.md).
  Making 1 tried a wing. Making 2 tried a persistent inner petal about
  35 mm long with a notch. That gives at most two lobes. I could not
  verify a recognisable fruit cluster on the September spray.
- **Leaf diagnostic.** The [June and September units](flat.jpg) both show
  only one side of the midrib. Reproduce with the second family at seed 5,
  `headless --preset ordinary --seed 5 --family FILE --view leaf --no-figure --size 760x760 --camera '{}' --out leaf.png`.
  The renderer issues one instance at the finest level in
  `foliage.rs::draw_with_fade`. The reason for the missing side and whether
  this affects whole trees remain unknown. The visible edge has teeth and
  a sharper point. Cupping and increasing vein contrast did not establish
  a pleated surface. No independent pleat control was identified.
- **Clearance.** Seed 7 still obscures its foot from this angle. The
  second-percentile measure alone cannot establish a visible gap. No
  engine limit is inferred for clearance or diameter from two makings.

The repair awaited the independent verdict at this point. No further
species had been started.

### Hornbeam recheck · Tree passed, card still open

Opus 5.6 independently judged the blind item tasa. The trees passed at
all three seeds. The H, L and C majors were resolved. Minor concerns
remained about early yellow colour, weak ribbing, large trunks and spread,
detached-looking green threads, separate crown masses and blurred bark.
F was unsure because the September fruit was hard to see. P was major.
The card looked copper-orange and beaded beside the yellow, leafy crown.
The card held up acceptance. The recipe stayed unchanged.

**P defect report, 31 Dec 2026.** [Card and whole tree](card-check.jpg),
seed 5, age 60. Top row is the submitted phase 0.75 (21 September).
Bottom row shows the same seed at 0.49 (June) for diagnosis only. Each
row pairs the Studio card at left with the matching whole view at right.
The whole views are from the original recheck. Ran
`node scripts/tree-check/card.mjs RUN` with fresh output folders, the
repaired family and seeds 5, 6, 7. The tool selects the first seed.
The September JPEG repeated byte for byte (SHA-256
`cc18e017dec118954c2d0b3a1001cd07ec0aa188544207e4fe0264654cb28a11`).
An old cached picture, wrong seed or different date cannot explain the
difference. Green June foliage still shows the coarser texture.

The tool uses the same 512 px portrait function as Studio's library
worker, with the default lighting and a dark background. This is an
orthographic side view. In `apps/studio/portrait-raster.ts`, height
stands in for sky exposure during senescence. Narrow blades paint as
a series of discs 2.9 px across and fruit marks are at least 1.3 px
across. These are plausible contributors. Their individual effects were
not isolated. No change to the shared painter or manual colour correction
was made. Regenerating the same dated card did not mend it.

**Fruit state.** Opened the same recipe through the built package, seed 5,
age 60, phase 0.75, season advance 0. Counted the development bytes as
specified in `src/browser/core.ts`, excluding stalks by the high bit of
word three. Of 813,192 organ placements, 711,543 were non-stalk, all
with skin growth, full ripeness and persistent scales, none with active
petals. There were 409,012 leaves. Seven florets per bunch and fruit set
1 warrant checking against real abundance. A nominal 6 mm nut across
16 m of crown occupies about 0.19 px at 512 px. These counts prove
presence in the build, while the shape, abundance and visibility of
individual clusters remain uncertain.

The host assigned P to [Library portraits keep the tree’s seasonal colour
and foliage texture](https://github.com/DanielKillenberger/telperion/blob/4e58f49fcc73685abc9fe02ffe3393ccc1cf666a/.flow/specs/open/library-portraits-keep-the-tree-s-seasonal-colour-and.md).
Keep the second hornbeam recipe in the isolated pilot cache
with the SHA above. The separate `raw/cards/trees.json` records both
display phases and seeds with no changes to the saved recipe.

### Hornbeam card recheck · Passed with minor colour differences

The host reported independent Opus QA on [#627](https://github.com/DanielKillenberger/telperion/pull/627),
`de8eb4d5e580482f57114c4219e08f03b3b7b3d9`. P dropped to minor. The
September card is gold with scattered copper flecks, the whole tree
paler, the June view darker. Trees passed 3/3 after repair. F remains
unsure and the earlier minor faults still apply. This combines checks
on two commits. Release verification is outstanding.

The current local portrait for making 2, seed 5, phase 0.75 is
`raw/cards/september-after.webp`. Copied from the same file under
the portrait spec's raw evidence and verified both SHA-256 values
`2ac1d0d119e8550023c37f6d226c73586f6737f53e40f2b49931c4a389d87985`.
Keep the matching `raw/cards/drawn/september/whole.png`, original
card and [before comparison](card-check.jpg) intact.

## Species 2–5 · First makings, 31 Dec 2026

One local MCP server at two threads, same b223e200f engine and cached
starts. No learning repeated. Each took four looks in SERIES order.
After CPU preparation, drawing ran serially within 03:12–03:24 CET.
The times below cover begin through finish, including time between
calls, excluding card wait and separate QA preparation. Copper beech
took 1,950 s elapsed including about 1,780 s waiting. These are
workstation costs, unsuitable for performance decisions.

| Species | Age | Look | Active s | Phase | Blind item | Severe maker flag |
|---|---:|---:|---:|---:|---|---|
| Copper beech | 70 | 3 | ~170 | 0.72 | duka | Width at 30% height 0.772 against 0.95–1.11 |
| Quaking aspen | 45 | 4 | 118 | 0.415 | gubo | None |
| Kwanzan cherry | 35 | 2 | 128 | 0.328 | tozi | None |
| Paper birch | 50 | 4 | 118 | 0.68 | dizi | None |

The same tree-check route produced the four blind packets under
`raw/batch/<slug>/first/` with rubric `0.md` and `0/<item>/`. Verified
seeds 5, 6 and 7 and all three family inputs against each saved recipe.
Inspected all four sets of pictures. Each adds June to the main phase,
plus September for aspen and paper birch and July for cherry. The
cherry trunk reference is a labelled crop with no bark detail scale.
The host received each packet separately for Opus. Keep the following
measurements and maker notes separate from the judge's brief.

Values run in seed order. Width is the mean across the lowest fifth
as measured for hornbeam above. Diameter is at breast height.

| Species | Height m | Diameter cm | Clear % | Low width m |
|---|---|---|---|---|
| Copper beech | 17.31 / 19.73 / 17.17 | 86.3 / 90.2 / 84.4 | 9.0 / 10.0 / 10.9 | 6.93 / 9.34 / 7.59 |
| Quaking aspen | 10.98 / 11.86 / 10.50 | 44.9 / 49.4 / 40.7 | 24.4 / 31.5 / 29.6 | 1.10 / 0.88 / 1.09 |
| Kwanzan cherry | 6.72 / 6.68 / 7.13 | 35.2 / 26.8 / 38.9 | 39.4 / 36.9 / 40.8 | 0 / 0.68 / 0 |
| Paper birch | 13.62 / 13.83 / 13.02 | 45.8 / 46.5 / 43.7 | 23.3 / 24.3 / 31.4 | 0.91 / 0.79 / 0.29 |

- Beech started green. Tinting both leaf faces and transmission gave
  purple summer leaves. The crown stayed too open after changes to
  competition, lateral pitch and fine shoot area. Heavy trunk. Spiny
  husks uncertain.
- Aspen lost much of the birch droop. The stem remains heavy and the crown
  starts high. Reduced peel and shorter, sparser lenticels left dashes
  where dark eye scars were expected. Catkin detail uncertain.
- Kwanzan used full petalody with 13 stamens and zero fruit set.
  The cultivar note says sterile, conflicting with the species sheet's
  black drupes. Sent to host for decision. Trunks thin, clearance above
  15–30%. Lower competition in look 3 obscured one foot.
- Paper birch showed orange patches with more peel curl and plate
  edge lift. Reducing curl restored white with dark marks. Hanging
  sheets and cone-like catkins remain unverified.

All four flat views again showed half blades. All four used the original
card painter. Beech and birch overstate autumn colour and cherry appears
green between flowers compared with the pink whole. Recheck on #627.
These are observations from the maker. Independent first-pass verdicts
for 2–5 remain pending. Stop at 5 for host assessment.

SHA-256 of each private `<slug>/made/1/family.json` in the snapshot.
The same directories preserve records, references and looks.

```
3621afb5b9b3e494f5cdd749ebd178182856aef6230b3a58c07ff65ad3804b81  copper-beech/made/1/family.json
581dc240c2dc019aef4d5e93418dbbb95e013cbed5e791c74473819c8b47a74d  quaking-aspen/made/1/family.json
45c2793f4519558695a86d71a8bce63cfe15c59f3031aa4859f5a8fe803a6dea  kwanzan-cherry/made/1/family.json
32eca470037536dc4ea641408ce60eb2247dd30c569a57fe184245dc5f536c39  paper-birch/made/1/family.json
```

### First-pass verdicts for 2–5

Independent Opus inspected 23 pictures and four sheets. All four failed,
none fatally. With hornbeam that puts first-pass acceptance at **0/5**.
The judge saw variation across seeds in every set. The following faults
refer to the original cards and recipes, before replay on #627.

| Item | Major findings | Minor findings and uncertainties |
|---|---|---|
| duka | H separate tiers and long arms, N exposed trunk, C mauve June foliage, P orange upper card | All seeds affected, especially 6. Yellow September tips, sprays near the foot of 5 and 7, lengthwise bark marks. Ground contact unclear. No fruit expected at this scale. |
| gubo | N twig dominance, S thick trunks, H heavy low limbs | All seeds, widest on 6. Star-like clusters, cross dashes, spiky roots, oval leaves, leafy card with pale specks. Apparent detached sprig on 5 unconfirmed. |
| tozi | P green card against pink bloom, K swollen low limb on 5, C lime young leaves, F scattered flowers | Slightly short, bare top branches, angular leaf edge, glossy foot and orange markings. Broad crown convincing. April length uncertain without June measure. Autumn view missing. |
| dizi | P yellow upper card, H separate shelves and long arms | All seeds, especially 6 and 7. Crown severity borderline. Thick trunks, evenly chipped bark, pale base, early yellow tips, no visible cones, narrow-looking leaf. Papery curls deferred. |

All four flat units appear folded, so they cannot establish blade width.
Trunk detail is limited to seed 5 and the cherry bark reference lacks
detail. The host retained the sterile Kanzan treatment despite conflicting
species text. No tuning to the apparent half width in the diagnostic.

**Provenance checked separately from the judge.** The original metrics
record 4bf2e4b606d6770ff46246ac4410d25542ae3491, before the evidence
commit ad8efe3f0. Both match b223e200f outside .flow. The four saved
hashes above, generator ID, seed order in each metrics log, three family
inputs per species, display phases, sheet labels and alternate seasonal
inputs checked out. The extra inputs differ only by date. The original
painter blob was 6641d67dd3940a0d5bfdb486d5840b04a67342a9.

## Matched cards and repairs for 2–5 · 31 Dec 2026

Before any repair, replayed the original four inputs through the Studio
painter from [#627](https://github.com/DanielKillenberger/telperion/pull/627)
at c4b559063536c6e103b3b3f71083dbd8ce10610c. Extracted its unchanged
card.mjs, mcp-seed-library.mjs and portrait-raster.ts separately. Verified
the painter blob 415917096239fd2b86049a44e99d56f2db97d31e. Same b223e200f
core throughout. Each parsed replay item equalled its original, including
all family values, phase and seeds. The standard painter opens seed 5.
Local `raw/replay/check.jpg` shows original, replay and matched native
whole from left to right in SERIES order. On unchanged inputs the beech
became predominantly purple, the cherry pink and the birch mostly green.
The aspen still looked greener and denser than the native whole.

The local MCP ran serially with two threads, no learning, from 04:31
to GPU release at 04:43 CET including the separate tree-check work.
Each `begin` with `anew` kept making 1 intact. The native checks
record 54dc8d7b7e0bfa13bf7dc01d7dc623253ba9b271, unchanged from
b223e200f outside .flow. All four second makings have unchanged
wood physiology against their respective originals.

| Species | Item | Look | Maker s | Diameter cm, seeds 5 / 6 / 7 | Clear % | Mean width across lowest fifth, m |
|---|---|---|---:|---|---|---|
| Copper beech | bimi | 2 of 2 | 130 | 78.2 / 79.7 / 82.5 | 17.7 / 16.4 / 18.2 | 6.83 / 8.75 / 9.86 |
| Quaking aspen | lelo | 4 of 4 | 120 | 52.9 / 52.6 / 51.7 | 24.9 / 20.3 / 21.7 | 0.53 / 2.98 / 2.17 |
| Kwanzan cherry | tibu | 4 of 4 | 76 | 41.0 / 46.2 / 46.6 | 33.1 / 15.2 / 22.6 | 0 / 3.25 / 2.68 |
| Paper birch | fuga | 4 of 4 | 77 | 41.4 / 43.9 / 41.7 | 24.9 / 24.8 / 27.6 | 0.70 / 0.70 / 0.43 |

### Maker findings kept outside the blind packets

- Beech used lime habit with beech leaves, bark and timber. Darker
  faces, reduced transmission and later senescence gave a much darker
  canopy. No severe maker flags. Thick trunk, yellow tips and some
  low gaps remain.
- Aspen remains unresolved. Trunk share across looks ran 3.42%, 3.65%,
  3.58%, 3.61% against a slender 1.6% estimate. Reducing primary
  radius and secondary thickening did little. Restored woody thickening,
  increased competition and apical control and shortened shoot extension.
  Trunks on 5–7 are thicker in absolute terms than before. The narrower
  crown still shows twigs and isolated arms. Scar and catkin detail
  unconfirmed. No severe maker flag despite the size problem.
- Kwanzan retained zero fruit set and full petalody. Five florets on
  a 58.5 mm axis, 85.5% bare, maximum droop. The seed 5 bulge was
  absent from the new foot view. That seed has a higher fork and
  narrower crown. Seeds 6 and 7 have very low branches. The only severe
  maker flags in this batch were widths at 10% and 30% height on cherry
  (0.727 and 1.09 against −0.02–0.14 and 0.70–0.86). Stalked clusters
  need independent confirmation. The June blade median is 10.03 cm on
  seed 5 against April's 4.03 cm. The leaf photo has no scale.
- Warming cherry faces and transmission also turned summer foliage
  olive. In `crates/telperion-materials/src/shaders/material_math.wgsl`,
  `leaf_season` applies fixed young-leaf multipliers to base pigment,
  up to 1.85 red, 1.08 green and 0.82 blue. Anthocyanin affects
  autumn. No separate bronze flush control found. Autumn looks gold.
- Birch used shorter shoots and more ascending laterals. Firmer apical
  control opened large gaps in look 3 so look 4 branched from look 2.
  Some separate arms, pale foot, stout stem and uncertain cones remain.
  No convincing hanging bark sheets. No severe maker flags.

### Recheck provenance

All four packets went separately to the host. Local
`raw/repairs/<slug>/first/0.md` accompanies each `0/<item>/`.
The same phases and seeds as the originals were used with the #627
painter. Added a cherry autumn view at phase 0.76. Inspected all
24 pictures. Verified all eight local `proof.sha256` manifests,
three main family inputs per packet, seed log order, generator ID,
dates and seasonal copies against saved recipes. The flat views remain
ambiguous. No width correction based on them.

The harness `draw.py` calls species_measure with Oregon white oak
as the comparison profile and supplies the actual tree via --family.
All 12 repair rows completed with numeric_status fail against that
profile. The additional cherry June invocation exited 1 with completed
metrics and failed oak height, diameter and blade width checks. Only
measurements were used from these rows. The severe flags above come
from the maker's own species targets.

Private making 2 SHA-256 values follow. Independent recheck pending.
No expansion beyond 5 or release verification.

```
3dc4aa4ae2b6dd65de2ce2b9d4dea950fdd5d2026781b0085346a459cf86cd62  copper-beech/made/2/family.json
2c8033fa5a90f7de199094473b61c3457dc68d5372747c2fa126c296f90c978c  quaking-aspen/made/2/family.json
20c06968b3a551feacf904430368cf76e661f93d0f0a54c8e28d0bfd1e8beeec  kwanzan-cherry/made/2/family.json
9ca2690c336a63845097e561e7501bd90340e2a37bff1504c42dd220077c638b  paper-birch/made/2/family.json
```

## Independent repair recheck · 31 Dec 2026

Opus 5.6 judged the blind packets recorded in draft #624 at
`1670f6a91723f715a4b6134538e0c8a6399182ac`. Provisional acceptance is
**3/5 after repair**, including hornbeam, against 0/5 first pass.
Beech has a potentially major unresolved observation. Nothing fatal.
The three major card faults cleared on beech, cherry and birch. The
aspen card still looks brighter green than the May tree, a minor fault.
Both sets of packets and recipes remain intact.

Opus checked the prior file reads and confirmed **24 repair images and
four sheets** across beech (5), aspen (6), cherry (7) and birch (6).
The original batch had 23 images and four sheets. The additional cherry
image, `autumn.png`, showed acceptable gold with orange-bronze tints.
Seed 5 still showed a tall central pole and narrow crown. The verdicts
stand. The host checked the four manifests, painter blob and unchanged crates separately. The
builder rechecked all four repair manifests and the crates diff against
b223e200f offline. The evidence commit identifies the record, while
the native and painter revisions above identify the render inputs.

| Blind item | Verdict | Evidence and remaining concerns |
|---|---|---|
| bimi · C8 R6 M9 U3 | Provisional pass | Density and June pigment passed. K unsure on seed 5. Minor gaps and arms on 6, low foliage on 7, yellow September tips, short stature, seam and lengthwise streaks. |
| lelo · U4 M7 Y3 T3 | Repair | S, H and N remain major. Taller and leafier, still thick, discontinuous and bristly. Minor detached-looking specks, May stars, spiky roots, weak scars and bright card. |
| tibu · H8 L3 N4 A9 | Repair | K, V and C newly major. Original seed 5 swelling no longer seen. No close proof on 6 or 7. Flower stalks passed and June blade scale accepted. Minor narrow spread, blunt leader on 6, mixed April colour, narrow smooth-looking blade, glossy orange-marked foot and spiky roots. |
| fuga · J6 U4 K3 C9 | Pass | Shelves reduced to minor gaps and arms on 5 and 6. Stout stems, pale foot and weak bands, absent visible August cones and narrow-looking folded blade. Papery curls deferred. |

### Beech · limits of the existing views

In `raw/repairs/copper-beech/drawn/copper-beech/raw/fork.png` the lower
right limb rises into a round contour at about (730, 350) in the
760 px square. A thinner length crosses ahead of it and exits at the
right border. The shaded section behind it is cut off. The foot views
s7 and t7 end below that junction. A swollen joint cannot be distinguished
from overlapping wood. Keep K unsure until another angle shows its taper.

In t5 the small orange-brown groups are consistent with fruit. Larger
yellow shapes include visibly veined leaves. The s5 June spray also has
fine hanging parts. Making 2 opens at 0.27 and lasts 0.10. With stagger
0.5 the individual life is 0.075. Applying `BloomParams::ripens` in
`pipeline/foliage/bloom/fruit.rs` to the saved values places the ripe
display at 0.72, exactly the September shot. Seven florets at fruit set
2/7 give two expected fruits per cluster on a hanging 5 cm axis. The
recipe supports fruit at this date and gives no evidence of active
September flowers. Pixels alone do not identify individual nuts, buds
or husks. No new view was drawn.

### Remaining majors · values from the two selected families

Each arrow compares making 1 with making 2. Several rows move together
in a solver fit. A change between selected recipes does not establish
cause. “Untried” means absent from the explicit MCP moves across both
makings. The solver may have changed it. The controls below are options
for host assessment only. No third making was run.

**Aspen S, thickness.** The maker tried primary radius, secondary
growth, greater neighbour competition, leader control and shorter
shoots. Saved primary radius fell from 21.73 to 1.05 mm, secondary
growth 1 to 0.969 after an intermediate 0.493, neighbour closeness
0.216 to 0.358. Yet DBH on seeds 5/6/7 rose from 44.9/49.4/40.7 to
52.9/52.6/51.7 cm against the judge's 25 cm upper reference. Each
repair has one measured stem. `examples/species_metrics/mod.rs` takes
the widest interpolated structural crossing at 1.3 m per stem.

- `pipeline/grow/traits.rs::primary_section_floor` gives a first-stem
  equivalent diameter of only 0.37 mm in making 2. The 1.5 mm radius
  minimum in `grow/convert.rs::drawn_radius` is also much too small.
  `/radii/trunkRadius` sizes the leaf box. It cannot thin grown wood.
- `grow/mechanics.rs` lines 492–578 retain existing structural section,
  add the deficit between supported leaf area divided by 2,170 and
  retained sapwood, then solve bending loads including wind and weight.
  Secondary growth scales positive increments on established wood.
  The silver birch timber has both leaf/sapwood ratios 0.217, 40 sapwood
  rings, working stress 14 MPa and zero storage parenchyma. The saved
  rendered leaf areas are not the per-segment historical growth inputs.
  No record identifies a binding annual constraint at breast height.
  A 52 cm engine minimum is unproven.
- Untried `paStepBranch` rose 0.145 → 0.177. In the **cached silver
  birch start** sweep a −0.15 range step changed DBH 39.7 → 35.9 cm
  and height 12.38 → 10.94 m. This suggests a size tradeoff, with
  little evidence for reaching 25 cm. No sourced aspen timber change.

**Aspen H, separated masses.** Branch readiness, lateral angles,
orthotropy, competition and apical control were tried. Actual readiness
9.31 → 8.47, high pitch 0.732 → 0.123, apical relaxation 0.662 → 0.380.
The untried `apicalRelax` and `apicalRelaxHeightM` govern release of side
growth. On the silver birch start, raising relaxation by 0.15 reduced
sky share 0.163 → 0.154 and isolated shoots 0.093 → 0.080, with little
diameter change. A start sweep cannot predict this aspen's silhouette.

**Aspen N, twig dominance.** Tried reach and droop, fine shoot length
and area, twig pigment radius and stations. Stations doubled from one
to two per joint, yet reach multiplier rose 0.736 → 1.298, fine shoot
area fell 0.0314 → 0.0281 m² and `caulineFrac` fell 0.878 → 0.403.
Untried controls include the share of leafy shoots along wood
(`caulineFrac`) and station spacing (`/skeleton/twigs/twig/internodeLength`,
unchanged at 60 mm). Neither implies a thinner trunk. The neighbouring
3 mm twig diameter row sizes the leaf box.

**Kwanzan K, seed 5 pole.** Both makings used Yoshino, the same
flower date and identical seen widths. The repair added an estimate
of −8° twig hang. It tried lateral elevation, droop, branch readiness,
shoot extension and neighbour height. The earlier fit also tried
neighbour closeness. Seed 5 changed from 7.80 m spread at 6.72 m tall
to 5.09 m at 6.76 m. Its foot now shows a straight trunk. The original
bulge was seen only on seed 5 in making 1. It did **not** recur in the
supplied seed 5 detail. Neither the first appearance nor the disappearance
can be assigned to one row. No close proof for 6 or 7.

- The original broad form had `shootMaxM` 0.573 → 0.293 m,
  `apicalControl` 0.068 → 0.183, `apicalRelaxHeightM` 4.09 → 6.62 m,
  `sympodialAbort` 0.436 → 0.293 and `whorlStrength` 0 → 0.900.
  All but shoot extension were untried as direct moves. The first
  recipe released apical control earlier. A low fork can also be
  described by `seen.fork_at` if the reference supports an equal fork.
  No such estimate was supplied. Neither a change to pigment nor an
  isolated flower edit has been tested on that original structure.

**Kwanzan V, seed 6 skirt.** Clear height fell 36.9% → 15.2% and
lowest-fifth width rose 0.68 → 3.25 m. The measured percentile omits
the lowest foliage and does not measure a hanging flower's clearance.
Across the selected recipes neighbour closeness rose 0.238 → 1 while
neighbour height fell 0.50 → 0.114. Low light competition thus changed
along with the lower branches. Besides the tried rows above, untried
`boughUpturn` became more negative (−1.03 → −1.405 rad) and
`insertionRad` rose 0.958 → 1.281. Both affect how branches spread.
On the cached Yoshino start a −0.15 insertion step raised clear height
2.82 → 2.96 m. No proof it would clear this skirt or preserve seed 7.

**Kwanzan C, bronze summer.** The fitter changed front and back colour
and transmission together. The green original and warmer repair have
these linear RGB values, rounded.

| Material | Making 1 | Making 2 |
|---|---|---|
| leafFront | 0.117, 0.195, 0.017 | 0.158, 0.198, 0.005 |
| leafBack | 0.201, 0.286, 0.036 | 0.236, 0.152, 0.006 |
| transmission | 0.220, 0.390, 0.070 | 0.402, 0.262, 0.056 |

The back and transmitted red now exceed green. Untried
`leafChromaVariation` (0.49) changes pigment with age and exposure,
and `transmissionStrength` (0.18) weights transmitted colour. Neither
offers an independent spring palette. The anthocyanin change 0.92 →
0.52 acts in autumn. The earlier green surfaces are a useful control
for the next comparison if authorised.

**Flower changes to keep distinct from the above.** Both recipes have
five florets, full petalody, zero fruit set and phase 0.328. The passed
clusters changed rachis 0 → 58.5 mm, peduncle fraction 0 → 0.855,
droop 0.5 → 1, spread 65 → 63°, lateral flowering 0.105 → 0.1335,
petal length and width 15.5 × 13.5 → 19.58 × 17.10 mm, cup 0.24 →
0.2876 and stamen length 8 → 9.04 mm. Both bloom face colours were
also adjusted. These are measured differences. No combined recipe
was generated and the old fork geometry is not cleared for reuse.

### Kwanzan flower-only comparison plan · offline, unrun

The private `raw/cherry-comparison-plan.json` records the original and
donor SHA-256 values and the 14 differing flower fields at full precision.
No candidate was assembled. If authorised, compare making 1 with a copy
of making 1 differing only in the following values from making 2.

- Under `bloom` use droop, lateralFlowering, peduncle, petalCup,
  petalLength, petalWidth, rachis, spread and stamenLength.
- Under `material` use bloomFrontRed, bloomFrontGreen, bloomFrontBlue,
  bloomBackGreen and bloomBackBlue. The back red channel already matches.

Verify the exact difference list before growth. Keep making 1 structure,
leaf faces, transmission, anthocyanin (0.92), wood and zero fruit set.
Use identical seeds 5–7, cameras, light, b223e200f generator and c4b559063
painter in both arms. Check hanging clusters and leaf tone at 0.328,
summer green at 0.49 and 0.55, and autumn at 0.76. Check the original
seed 5 swelling separately from the repair's central pole, seed 6
clearance and seed 7 form. Restoring the first structure may also
restore its swollen joint. This comparison cannot establish a fix for it.

### Source and input readiness only · 6–10

Rechecked five target files and 24 named photographs byte for byte
against the local source collection. All five hashes match the table
above. Each checked pack matches both names and each suggested start
has a cached sweep for generator 31309a6fe00f3f33. Prepared local
`raw/ready/<slug>/packs/<slug>/` and `source-inputs.json` with
the preserved source facts, photos, age, sweep identity and conflicts.
No new learning, maker calls or draws. Start choices below are the
source suggestions. No visual estimates or final recipes approved.

| SERIES | Start | Inputs and unresolved source limits |
|---|---|---|
| 6 London plane | oregon-white-oak | Open-grown clearance 3–15%. Ignore pruning as evidence of natural clearance. Preserve broad dome, mosaic bark, paired winter balls 25–38 mm. Same-name build excluded. |
| 7 European rowan | silver-birch | Clearance 15–28%. Distinguish 9–15 leaflets of 25–50 mm from the 127–229 mm compound leaf. White late May clusters and orange-red pomes. Use text for mature bark. Width conflict above. |
| 8 Weeping Higan cherry | weeping-willow | Clearance 10–25%. Graft height 4–5 ft differs from skirt clearance. Pink umbels before leaves, single and double forms both cited, sparse dark drupes. No measured open-grown clear height in metres. |
| 9 River birch | silver-birch | Clearance 10–25%. Several stems common. Check pale salmon curling strips against old dark scales and cone-like spring fruit. Prior paper birch peel result cautions against assuming visible curls. |
| 10 Sycamore maple | european-beech | Clearance 14–26%. Opposite five-lobed leaves, hanging yellow-green panicles after leaf-out, paired samaras. Resolve spread from open-grown photos and retain the conflicting width sources. |

Hold production at five for the host. The outstanding evidence needs
are the beech fork and organ views, the aspen's per-year section drivers
and whether a broad cherry can keep the repaired flowers without the
old limb fault. These are questions for the host, not scheduled runs.

## Kwanzan paired comparison and beech detail · 31 Dec 2026

Local evidence only, pending independent QA. At 06:40 CET the GPU had
7,478 MiB free, 3% use and no competing benchmark visible. Serial runs
with two Rayon threads lasted from 06:40:08 to 06:41:28. Released early.
No fitting, engine changes or expansion beyond five.

The comparison used the 14 fields listed above. Veko is making 1 and
sora is its copy with only those values from making 2. Both source
hashes matched the plan. Checked generator source against b223e200f
and all three painter files against c4b559063. Rebuilt the four original
QA image sheets from their PNGs and matched their hashes, including
the blind marks. Reused 11 verified PNGs and the corrected April card.
The original and repair manifests still verify.

The 24 pairs matched by seed, phase and camera. All six April PNG
pairs differ. The other 18 pairs match byte for byte, including June,
July and autumn whole trees on seeds 5–7 and both bare angles on each.
The April clusters look fuller. The broad crown and green summer leaves
remain, as does the rounded projection at the first low union on seed 5.
The flower changes alone did not remove it. The views do not establish
which structural control caused it.

Beech making 2, seed 5 at 0.72, shows several rounded swellings behind
a crossing branch on the right. A narrower lens resolves smooth orange
pear-shaped bodies on thin stalks. The image alone cannot establish
nut identity or a husk. No change to the prior verdict.

Local files under raw/kw14 include blind/ and beech-blind/ for the
judge, jobs.jsonl for the inputs and proof.sha256 for verification.
Code review skipped per owner direction for this evidence-only change.

## Blind Opus 5.6 recheck of 5f2bb25db · 31 Dec 2026

**Two of five provisional passes** (hornbeam and paper birch). Aspen,
Kwanzan and now copper beech require repair. No scaling. Opus opened
13 images and two sheets, without picture marks or provenance checks.
The host verified the manifest and 9 bloom plus 5 material differences.
Local recheck of all 81 SHA-256 entries passed. Preserve **sora** as
the working cherry baseline in `raw/kw14/sora/f0.json` (April, seed
overridden at draw, SHA-256
`3559472c002517415212ce06eaf587dc55644acc98f252c459ff21f1733b114e`).
Keep both makings. Future manifests will include each raw tile hash,
as `raw/kw14/proof.sha256` already does.

| Item | Major faults | Other findings |
|---|---|---|
| sora | K seed 5 swollen low union, C lime April leaves | Dense double clumps pass. F stalks hard to see. |
| veko | Same K and C, plus F thin scattered flowers | Card fuller than tree. |
| Copper beech 5 | K coils farther out on lower right limb, F smooth orange pears on thin stalks | Trunk junction clean. Prior crown, density, dark foliage and card still acceptable. |

Neither cherry was fatal. Both restored the low forks, broad rounded
crown, seed 6 clearance and green June and July. October orange-bronze
and absence of fruit passed. Seed 5 swelling shows at 115° and the
foot, more elbow-like at 195°. Seed 6's tight fork looks natural.
Shared minors include hooked seed 7 limb, apparent short stature,
exposed upper twigs, narrow weakly toothed leaves, glossy orange-patched
bark, spiky roots and bead texture with yellow-green card flecks.
Opus estimated clearance near 10% on 5 and 10–15% on 6–7 against
15–30% from photographs. First limb height by eye differs from the
earlier foliage percentile. Exact dimensions and flower scale were
unproven in this packet. Seed 7 stub severity and beech 6–7 recurrence
remain unknown.

### Offline trace at b223e200f

Paths below start under `crates/telperion-core/src` unless specified.
These are checks for the host to consider. None was run as a new fit,
build or capture.

**Cherry colour.** `pipeline/grow/convert.rs` (`SeasonPose::annual`)
and `family.rs` (`leaf_phase`) supply the headless renderer through
`telperion-render/src/lib.rs` (`set_family`). With age 35, seasonAdvance
0, leafYears 1 and budburst 0.235, young tissue is 0.82 times one minus
the smoothstep from budburst to 0.5. The four phases give 0.58791,
0.00341, 0 and 0. Autumn clock at 0.76 is 0.65 from senescence 0.63
and duration 0.20. Changing budburst also changes emergence, scale and
load. Moving the calendar would change the comparison.

In `telperion-render/src/shaders/foliage.wgsl`, placement_tint and the
sign of unit.tint separate spring from autumn. In
`telperion-materials/src/shaders/material_math.wgsl`, leaf_season
multiplies both face pigment and transmission by
(1 + 0.85y, 1 + 0.08y, 1 − 0.18y). Thus April red/green gets a 1.432
factor, June 1.003. Sora's nominal front ratio goes from 0.598 to
0.857 in April before lighting and pigment variation. Anthocyanin
0.92 feeds the autumn gold-to-crimson mix. leafChromaVariation weights
seed and exposure variation in leaf_flush. Transmission strength
weights transmitted light. No independent young RGB input here.
Whether a shared palette can meet all seasons remains open.

Smallest check: evaluate the existing shader math at fixed exposure
and blade seed for front, back and transmission at all four phases.
A nominal red/green ratio between about 0.70 and 0.997 can cross
unity between April and June. Crossing alone does not prove bronze.
If authorised, compare one matched shoot across those dates, holding
the bloom, autumn controls and lighting fixed.

**Beech fruit.** The retained target's flower_or_fruit section already
cites [NC State](https://plants.ces.ncsu.edu/plants/fagus-sylvatica-atropurpurea-group-purpurea/common-name/purple-beech/).
Cached page c55204b9915c5f3f gives triangular nuts, spiny covering,
brown/copper and fall. Woodland Trust d14bfe8bce9d45ac describes
paired female flowers in a cup that becomes woody around one or two
nuts. Its long stalks refer to male catkins. IFAS ST244 6809bf287b475480
supports dry hard brown fruit at species level. No fruit photograph
in this packet. Four valves and exact stalk proportions remain judge
expectations without confirmation in those texts.

In `pipeline/foliage/bloom/fruit.rs`, sets and Course govern set,
ripening and retention (fruitSet 0.286, fruitRipening 0.381, fruitHang
0.137). The ovary mesh uses petalLength × ovaryExpansion for a 6 mm
radial unit. AxialExpansion 1.417 stretches the neck while expansion
0.857 leaves the shoulder term zero. Flattening and elongation are
zero. `wing.rs::part` can add a second carpel. `scales.rs` uses retained
inner petals with axisGrowth and persistence, both zero here. Neither
the smooth ovary nor the paired carpel supplies a separate spiny cup.
A convincing approximation with retained scales remains untested.

`bloom.rs` spaces seven florets along 50 mm of rachis with peduncle
fraction 0 and droop 1. `bloom/line.rs` and `stalk.rs` use 18 mm
pedicels, width 0.4 mm, shared with flowers. Fruit load bends the
support. In render `scene/frame.rs` the organ block packs fruit RGB
(0.188, 0.070, 0.021) and roughness 0.45. The foliage shader calls
fruit_skin, which mixes green, ripe pigment and gold with blush and
noise. Orange appearance alone cannot identify a bad RGB input.

Smallest check: inspect one set floret at 0.72 with its stalk and
scale vertices. Compare the same attachment with one shorter pedicel
and separately one wider pedicel. Check the existing persistent-scale
element for a surrounding wall, separate nut and projecting bristles
before inferring a geometry gap. Sample fruit_skin at fixed ripeness,
seed and light against the input colour. Keep set and visibility intact.

**Wood.** The repeated cherry angles and matched bare PNGs exclude
the 14 flower changes as a remedy for the visible swelling. They
cannot distinguish growth from surfacing. The beech detail localises
the coil away from the trunk. Existing logs count curve points and
the sheets report whole-tree dimensions. Neither gives coordinates
and radii for the affected runs.

Both recipes use forkSwell 1.35, forkSocket 0.5 and socketContainment
0.9. In `pipeline/surface/samples.rs` the ordinary branch start sinks
by a bounded fraction of parent radius and the swollen starting radius
is capped by containment before flare. The basal path differs. `joints.rs` moves
attachments with the smoothed bearer. `curve.rs` stores ring centres,
radii and frames before vertices. Beech has 20 radial segments and
fluting 0.6, cherry 12 and 0. Shared defaults do not prove a shared
cause. forkSwell also enters foliage seating and bounds.

Smallest check: for each seed 5, match the visible run to its parent
and children, then compare grown node positions and start/end radii
with pre-vertex curve sections and final ring intersections. Include
the beech side branches beyond the clean junction. A reversal or
overlap already in nodes points upstream. A new radius spike or bend
in the curve implicates sampling or seating. Clean sections with
crossing faces implicate tessellation. Only if the spike first appears
at the collar, compare forkSwell 1.35 versus 1 on identical grown
nodes and verify their equality. No cause assigned from images alone.

## Seed 5 wood investigation and cherry pigment arithmetic · 31 Dec 2026

### Fixed sample, no recipe change

`raw/wood5/palette.py` evaluates the pigment equations above with both
seed pairs (0.5, 0.5), sky 0.75, axis x 0, UV (0.5, 0), a living blade,
neutral relief and modulation, chroma variation 0.49. It uses Python
arithmetic, before lighting and tone mapping. The question is whether
red can exceed green at 0.328 and remain below green at 0.49 and 0.55
without changing sora's calendar. Hold green, blue and all other inputs
fixed. Each open interval below is for linear input red only, rounded.

| Channel | Interval | One shared candidate | Sora R/G April, June, July | Candidate R/G April, June, July |
|---|---|---|---|---|
| Front | 0.13904–0.20300 | 0.17102 | 0.851, 0.596, 0.594 | 1.215, 0.850, 0.848 |
| Back | 0.20376–0.29750 | 0.25063 | 0.989, 0.692, 0.690 | 1.215, 0.850, 0.848 |
| Transmission | 0.27228–0.38898 | 0.33063 | 0.808, 0.566, 0.564 | 1.214, 0.850, 0.848 |

At 0.76 this sample reaches the dead colour (0.24, 0.095, 0.025)
in every case. Less exposed blades can still contain base pigment.
This bounds one mathematical candidate only. Neither hue in the
rendered crown nor preservation of October across exposures follows.

### Wood at the saved cameras

**Shared amplification during surfacing.** Both affected trees have
real bends in the grown skeleton. Radius spikes first appear at the
sampled collars. A separate contact also occurs farther along a beech
side branch. These results isolate a contributor, without deciding
the visual acceptability of a different setting.

Private CPU probe on da5dc4aac, 07:32–07:37 CET, nice +10 restricted
to CPUs 4 and 6. Paused about 2¼ minutes for CinemaGrove and pressure.
No GPU, new fit or tracked source edits. `raw/wood5/build.sh` extracts
a private source copy and records the ordered node IDs of each run
from surface/curve.rs. `probe.rs` uses mesh::drawn_with_tree and
Curve::rings. Reproduce from the worktree root with the existing ci
dependencies by running build.sh with bash, then run.sh for cherry
and beech individually, then check.sh for each in that order on fresh
output. Run gap.py on beech and beech-one. Verify proof.sha256 from
wood5. The manifest includes the three source tiles, camera log, input
families, scripts and measurements. Original kw14 manifest still passes.

| Seed 5 | Input | Grown nodes | Curve points, matching log | Runs |
|---|---|---:|---:|---:|
| Cherry | sora/f1.json, 0.49 bare | 82,807 | 97,454 | 14,403 |
| Beech | beech/f0.json, 0.72 bare | 587,427 | 733,151 | 145,475 |

Reprojected CPU triangle strips using the saved eye, aim and 38°
vertical field. Pixel coordinates start at top left. Ray depths below
are axial metres. IDs and strips are zero-based at forkSwell 1.35.
After finding collar spikes in both baselines, checked the in-memory
1.0 comparison against every grown node's ID, parent, position and
start/end radius before comparing surfaces. All matched byte for byte
within species. Complete node paths also matched after sorting by path.
Run numbers can change as the widest sections change.

**Cherry.** At 115° (470,637) and 195° (277,610), the first hits are
run 2 strip 2 at 3.184 and 3.544 m. At (382,660) trunk 0 is in front
of run 2, so the whole silhouette cannot be assigned to the child.
The path leaves trunk node 5 through 7, 12 and 13. Their grown end
radii are 97.8, 97.7 and 97.4 mm. Section 1 reaches 149.2 mm and
the final ring spans 135–149 mm radially. At 1.0 it measures 97.9 mm
with ring radii 89–98 mm. The 57.7° grown bend at 12 becomes 69.1°
at section 2 and returns to 57.7° at 1.0. Parent contact at the socket
and run 7's takeoff is expected. No separate crossing in those strips.

**Beech beyond the trunk.** At (963,571) the front surface is run 3
strip 18. At (971,500) child 42 strip 3 at 4.923 m overlaps run 3
at 5.339 m in projection. At (994,460) child 61 is nearest. At
(1034,474) the parent hides child 112. These are several surfaces.
Run 3 maps to run 4 in the control, 42 to 50 and 61 to 68.

| Place | Grown radius mm | Section at 1.35 / 1.0 mm | Final ring max at 1.35 / 1.0 mm |
|---|---:|---:|---:|
| 42, first section after socket, node 113 | 45.1 | 66.3 / 45.4 | 66 / 45 |
| 61, first section after socket, node 231 | 39.4 | 59.0 / 39.5 | 59 / 40 |
| 3, section 18, node 148 | 111.7 | 125.0 / 112.2 | 125 / 112 |
| 3, section 23, node 263 | 103.4 | 122.7 / 103.8 | 122 / 104 |

The 8.5° grown turn at 263 becomes 34.4° then 8.5°. Child 61 crosses
the parent at its normal exit (parent strip 22, child 0–1), separates,
then intersects again near (1024,455) on parent 24 against child 3–4.
Approximate centreline distance less summed radii at child sections
2–5 gives +8, +13, −6, +29 mm. The second intersection disappears
at 1.0, leaving exit contact only. Trunk intersections with grandchildren
95 and 160 near the buried base persist separately from this distal
fault. No evidence that the branch literally spirals around itself.

In surface/samples.rs, swelling decays with distance from the base.
The same forkSwell drives relief's lower lip, bend displacement and
added scar radius. At 1 the relief weight vanishes. This comparison
cannot apportion individual terms. The distal effect matters even
where the basal collar has faded.

**Limits.** Tested nonadjacent strip pairs on cherry 0, 2, 7 and beech
0, 3 and its eight retained children in the low region (strip starts
below 3.3 m and within 3.65 m horizontally). No same-run nonadjacent
piercing found. Corresponding ring edges advanced along the local
centreline at the disputed bends. Open segment/triangle tests omit
caps, coplanar and grazing contact. Projection considers nearby
non-root runs over 9 mm maximum radius. Fine twigs, view-dependent
GPU tessellation, shadows and bark shading can change exact pixel
ownership. This is CPU geometry evidence only. No visual pass, new
baseline or cross-seed conclusion.

### Matched visual experiment · 31 Dec 2026

Local only, pending independent QA. Generator b223e200f. No production
or baseline changes. At 07:38 CET the GPU had 7,375 MiB free and the
host had 39 GiB available. No competing renderer or benchmark visible.
Serial captures at nice +10 on CPUs 4 and 6 ran about 77 seconds.
Released early. No missing comparisons.

| Blind folder under raw/vis5/blind | Left | Right | Views |
|---|---|---|---|
| wood-cherry | luma, forkSwell 1 | piko, sora 1.35 | June 0.49, seeds 5–7 bare at 115° and 195°, plus whole |
| wood-beech | daro, making 2 at 1.35 | nefi, forkSwell 1 | September 0.72, seeds 5–7 bare at 115° including right limb, plus whole |
| colour-cherry | rova, sora | seni, shared red values above | Seed 5, whole and shoot at 0.328, 0.49, 0.55, 0.76 |

The wood pairs differ only in surface/forkSwell. Colour pairs retain
1.35 and differ only in the three red inputs. The dates, seeds, light
and camera arguments match within pairs. Logged poses matched in all
20 pairs with both logs. Three preserved beech whole views have no
prior solved pose log. Reconstructed the same camera inputs from the
original measures and matched the stamped QA sheet byte for byte.
The old manifests verified before reuse. Of 46 tiles, 20 are verified
originals and 26 newly drawn. All 116 entries in raw/vis5/proof.sha256
verified, including raw tiles and their recipes. Only the three blind
folders go to QA. The views leave some April foliage behind blossoms
and show beech limbs from one angle. No acceptance decision here.

## Independent blind QA of 162af69a93ce7d7d3b6398b4c910e555db7bc431

31 Dec 2026 · **2/5 provisional** (hornbeam, paper birch). No pair
passes. Opus inspected 16 images including references, without picture
marks or provenance checks. Host verified the manifest and agreed.
All 116 entries rechecked locally. Keep luma and nefi as repair leads
and rova colour. Luma June 5 already equals rova June 5 except for
forkSwell. Originals and leads remain separate in raw/vis5.

| Comparison | Blind preference and faults |
|---|---|
| Cherry wood | Luma smoother across seeds. K major heel at 115° on 5, plausible at 195°. Clean 6. Minor hook and elbow on 7, abrupt pipe-like joins and bare upper twigs. Piko has major swollen bases on all three. |
| Beech wood | Nefi clears daro's major kinks on 6 and folds on 7. K major knot persists on 5 beyond the junction. Minor steep elbow and hidden trunk on 7, yellow-orange September patches. Earlier F major fruit remains open. |
| Cherry colour | Rova keeps green June and July. Seni turns olive. C major April lime or yellow-green in both, minor narrow blades and faint teeth. Both retain dense bloom and good October colour. |

No crown regression observed. Bare views carry the wood judgment.
Beech has only 115° and no upper junction detail. Cherry colour covers
seed 5 only. Blossom obscures some young leaves.

### Residual faults at forkSwell 1

Re-read raw/wood5/{cherry-one,beech-one}/{all,hits,allcross}.
The relief weight in surface/samples.rs is zero at 1.

- **Heel.** Cherry run 2 sections 1–3 have radii 97.9, 97.7,
  97.4 mm, final ring maxima 98 mm throughout. The grown 57.7°
  turn at node 12 remains. Projecting nodes 7, 12, 13 at 115° gives
  (405,674) → (452,639) → (430,599), reversing horizontal direction.
  At 195° they continue left, (351,649) → (304,616) → (279,571).
  Both views hit strip 2. Only socket and child takeoff contact was
  found locally. The residual heel fits the grown elbow seen end-on
  without a remaining radius spike or demonstrated foldback.
- **Knot.** Beech run 4 tapers from 115.7 to 102.3 mm over sections
  16–24. Child 50 lies 28 mm in front of the parent at (909,551).
  At (983,546) the parent hides child 68 by 304 mm. The 20° bend
  on 68 is already grown. The children intersect their parent at
  exit only in the tested strips. The extra crossing at 1.35 is gone.
  Nearby branches overlap in projection. No evidence here establishes
  a physical knot. Other contacts at the trunk are outside this patch.

Exact GPU surface contribution, hidden intersections and attribution
of every visible edge remain unknown under the CPU test limits above.

### Seasonal and fruit limits

Budburst changes spring expansion, load and the fixed young tint,
with a residual effect at June 0.49 and none on expansion from 0.5.
It also changes emergence. Leaf longevity buffers the cohort. Neither
provides a separate young pigment. Season advance shifts all phases.
Anthocyanin acts during senescence. Shared faces and transmission
failed this trial despite the sample ratio crossing unity. Other
shared palettes remain unproven. No calendar changes made.

Beech has 14 stamens but zero petalody. In bloom/scales.rs, scaled()
requires active fruit, positive petalody × stamens and positive
persistence or axisGrowth. Both latter values are zero. Axis growth
alone cannot activate scales here. The 6 mm ovary radius also exceeds
half the 7 mm stamen length, where bloom_params.rs warns the core can
hide scales. Carpels range from one to two ovary parts. Neither that
split nor the smooth skin supplies four bristly valves. Whether retained
inner petals could approximate a woody cup while preserving flowering
is unknown. The cached sources support spines and a woody cup, without
settling valve count or stalk dimensions.

## Aspen breast-height trace · 31 Dec 2026

**All six saved diameters reproduced exactly.** At the measured edges
the thicker repair combines higher sapwood demand with more wood
retained after losing its conducting role. Across 370 committed
segment-years, bending never raised the pipe result and the primary
floor never raised it either. No later diameter enlargement was needed
to reproduce these values.

The existing species_metrics::stems_at_breast found one stem per case.
Node numbers are local to each final tree. A slash separates the
proximal and distal segment values where the edge spans two owners.
The fraction is the distance along the edge to 1.3 m above its ground,
as a share of the edge. Areas are m². Leaf means the final annual
solve's supported area, before display culling. Retired means total
section less conducting sapwood, checked against summed retirement.

| Making, seed | Edge | Fraction | DBH cm | Leaf | Sapwood | Retired |
|---|---|---:|---:|---:|---:|---:|
| 1, 5 | 11→12 | .498 | 44.93 | 248.21 | .11438 | .04416 |
| 1, 6 | 11→12 | .527 | 49.38 | 304.09 | .14013 | .05139 |
| 1, 7 | 12→18 | .494 | 40.67 | 212.74 / 196.07 | .09804 / .09036 | .03790 / .03360 |
| 2, 5 | 8→9 | .247 | 52.94 | 326.65 / 326.65 | .15028 / .15028 | .07024 / .06851 |
| 2, 6 | 10→11 | .859 | 52.57 | 328.31 | .15101 | .06601 |
| 2, 7 | 8→11 | .030 | 51.72 | 314.35 / 306.59 | .14462 / .14105 | .06571 / .06213 |

### Annual accounting

- Traced both endpoints through conversion by node index and birth
  identity to nine distinct segment lineages. Followed each from
  birth (years 4–6) through year 45. A solve ID follows the selected
  section buffers through proposal selection. Birth rows use the
  selected trial index and committed key. All commits used the growth
  path with no subsequent deficit scaling. Every year's retained
  section matched the previous commit after birth.
- The solve kept 97.5% of previous sapwood and all prior structural
  area. It requested supported leaf area divided by 2,170. A positive
  deficit increased section. No storage deposition. Making 1 applied
  the full increment. Making 2 applied 0.969199 on established wood
  and the full first increment. Its final conducting areas fell only
  .000238–.000279 m² short of demand. At seed 6 the increase in retired
  area (.01462 m²) even exceeded that in conducting area (.01088 m²).
- At the pipe section the maximum combined squared moment divided by
  squared capacity was .75063. Separate maxima were .75055 for wind
  and .000366 for weight including self-load. These terms combine in
  the stress check. They are not independent diameter effects.
- Scale was 1. Interpolating endpoint radii from the final annual
  sections via sqrt(area / π) reproduced DBH within 1e−14 m, as did
  the emitted radii. The later tree metric matched the saved values
  exactly. No claim about bark width or the minimum possible DBH.
  Different recipes changed multiple traits and which segments crossed
  1.3 m. These data do not isolate an individual trait or an indirect
  effect of mechanical loads elsewhere in the tree.

### Local verification

Used git archive of b223e200fb47a37bfd54ec76b59d65a61e7bf9cd and
regenerated the preset table, identical to the pilot table. Built the
plain library before adding scratch instrumentation. SHA-256 of the
plain rlib was 1f0ced5e92d46fc4948461a9287e60d5b0e7a901f8258e996dcf5273aad980a6.
For each family and seed, the full final Tree debug stream matched
by SHA-256 across the plain, mapping and annual passes. This tests
the grown tree in this build, without claiming equivalence of private
intermediate memory or rendered output. The trace build warned about
a discarded initial diagnostic tag, overwritten by each commit path.

Local files in raw/aspen5 include build.sh, probe.rs, patch.py, run.py,
audit.py, audit.txt, per-case result.json and proof.sha256 (66 entries
verified). Both original input manifests passed. Guarded commands used
nice +10, CPUs 4 and 6, serially from 07:53 to 07:55:41 CET. Minimum
available memory 34.6 GiB, zero swap-out and zero peak full PSI avg10
at the sampled times. No GPU or production changes. Code review skipped
per owner direction. Aspen remains in repair.

## 31 Dec 2026 · Aspen reference and pipe budget, cached evidence only

Keep the blind judge's 25 cm bar. In the cached Populus tremuloides
page (5bfb8c9c85b277f1.txt line 114), 25 cm is a usual mature trunk
diameter alongside 15–18 m height. The same passage gives a 137 cm
record. Neither breast height, site nor age 45 is specified for 25 cm.
The target stores equal endpoints. scripts/tree-check/bundle.py::size
prints that single value as “up to” on lelo's sheet. The maker's
record.json instead includes a photographic trunk share of 0.004–0.028.

- telperion-species/quaking-aspen/base.json supplies age 45 for entry
  119. The pilot target.json and numbers.json photo bounds describe
  whole1, a single stem at a forest edge lit on all sides, width/height
  0.55–0.70 and clear fraction 0.12–0.24. Its actual age and scale are
  unknown. Oregon State gives 12–15 m cultivated.
- Target low/middle/high from BAAD (28 forest or plantation stems,
  ages 35–53) are 5.3/11.7/17.4 m height and 3/9/22 cm diameter.
  Tallo's mostly forest trees 12–16.5 m tall, ages unknown, give
  10/15/26 cm diameter (263) and 2.9/4.1/6.1 m width (180). Neither
  cohort directly measures that edge tree.
- In seed order 5/6/7 the gubo sheet gives heights 11/11.9/10.5 m
  and widths 6.21/7.63/6.01 m. Lelo gives 14.4/17/15.2 m and
  6.75/7.85/7.94 m. Repair widths exceed the forest reference yet
  reach only 0.47/0.46/0.52 of height against the edge photograph.

At 25 cm the circular section is 0.04909 m². At 2,170 m² leaf per m²
sapwood, full conduction would support 106.52 m². Ranges below cover
the nine distinct final crossing endpoints in raw/aspen5/audit.txt.

| Making | Supported leaf m² | Multiple of 106.52 | Retired section m² | Share of entire 25 cm section |
| --- | ---: | ---: | ---: | ---: |
| 1 | 196.07–304.09 | 1.84–2.85 | 0.03360–0.05139 | 68–105% |
| 2 | 306.59–328.31 | 2.88–3.08 | 0.06213–0.07024 | 127–143% |

Every repair endpoint already exceeds the budget in retired wood alone.
Even with zero retirement, meeting full pipe demand there implies about
65–68% less supported area. This is an optimistic comparison. Secondary
growth slightly underfilled demand and changing the growth history would
also change retirement. These ratios establish no engine minimum.

### What enters the annual solve at b223e200f

- In pipeline/grow, solver.rs:80–100 adds bearer counts times
  fineShootLeafM2 to base foliage. propose.rs supplies new axes by
  the same rule. mechanics.rs:394–438 and 489–589 propagate supported
  area by parent share. The area per shoot fell 0.03139 → 0.02813 m²
  while supported area rose. The effective shoot load increased.
- traits.rs::bearer_n_cap uses caulineFrac (0.878 → 0.403), length
  divided by fineShootLenM (0.0741 → 0.0614 m), diameter attenuation
  and an apex allowance, rosetteLeafCap (0 → 27.89 m²) divided by
  shoot area. This is capacity only. pass2.rs also redistributes light
  deposits. Shoot extension, readiness, apical control, physiological
  age and bud release influence which axes bear shoots (shoot.rs,
  sinks.rs, propose.rs). Neighbour height and closeness affect light
  through engine.rs::Wood::around. Primary radius and secondary growth
  act on sections and can feed back through costs. Expansion controls
  such as twigReachM, twigLightSeek and twigForkProb, station count
  and pigments do not multiply annual pipe demand.
- In the cached silver-birch-31309a6fe00f3f33-6bafb162b2aef005 sweep,
  **neighbourHeight** had the largest DBH reduction among available
  form steps absent from both aspen records' explicit said.moves.
  It drifted 0.622 → 0.559 in the fits. A +0.15 step on the birch
  start took DBH 39.7 → 32.1 cm, height 12.38 → 12.58 m, width
  8.01 → 7.26 m and measured leaf area 266 → 181 m². The opposite
  step gave 44.3 cm and 355 m². Sky share rose 0.163 → 0.180 on
  the thinner result, a risk given sparse foliage and the lit edge.
  Raising apicalControl reached 26.2 cm but was already tried in aspen.
  For a direct capacity question, rosetteLeafCap +0.15 from zero
  gave 47.9 cm and 350 m². Its reverse on lelo is untested. Lowering
  caulineFrac gave 41.9 cm and 292 m². These are range steps on a
  different start, with visible leaf metrics, no annual support trace
  and no isolated aspen effect. No recommendation to change the site.

Both families retain birch timber. Cached Wood Database page
88dbff8b0730026d.txt gives aspen average dried density 415 kg/m³ and
elastic modulus 8.14 GPa. Units match rhoDry and moeGpa (510 and 9.9),
but traits_wood.rs specifies oven-dry density and green modulus, states
unconfirmed here. Basic/12% specific gravity 0.35/0.42 and Perala's
drainage-dependent ~0.35–0.40 (62722ffcea74f6f2.txt) do not establish
green density. Rupture and crushing strengths are not working stress.
No matching aspen support for 0.217 m²/cm² or 40 conducting rings
found in these sources. No new fits, runs, physiology or verdict changes.

### 31 Dec 2026 · Zero-cap preflight stopped before growth

The saved aspen families give rosetteLeafCap 0.0 and 27.885939120408775
m² respectively. Zero removes the extra apex slots while preserving
cauline capacity (grow/traits.rs:558–568), but also changes **terminal
survival**. In b223e200f grow/pass2.rs:476–498, any positive cap lets a
living main apex renew below the minimum flush if it passes the carbon
test. At zero, extension capacity below 0.01 m (traits.rs:198) kills
that terminal even if carbon suffices. This switch is independent of
the number of extra slots actually filled. Zero also disables rosette
light distribution (pass2.rs:49–100) and cohort transfer on extension
(solver.rs:311–348).

A zero comparison would measure the combined response. Whether any
lelo apex actually encounters the survival difference is unknown.
Stopped at the host's semantics check. No variant written, seeds run,
new digests or measurements. Originals and binaries unchanged.

### 31 Dec 2026 · Aspen combined cap response, local only

Host amended the question after the zero preflight. Reused verified lelo
controls at age 45. Each scratch input differs only at traits.form.rosetteLeafCap
in m². Stock 27.885939120408775, one 0.028127639411795795 (exact
fineShootLeafM2), zero 0.0. Site, timber and all other rows unchanged.
One is an allowance, with no guarantee a shoot fills it.

Final DBH in cm, height and spread in m. Open is crown_open_share from
two foliage projections, not a visual verdict. Leaf support and retired
section are m² at the distinct endpoints spanning breast height.

| Seed | Cap | DBH | Height | Spread | Open % | Leaf | Retired |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | stock | 52.94 | 14.40 | 6.75 | 10.41 | 326.65 | .06851–.07024 |
| 5 | one | 42.28 | 13.12 | 5.69 | 10.42 | 216.70 | .04074 |
| 5 | zero | 42.47 | 13.10 | 5.64 | 12.85 | 218.78 | .04104 |
| 6 | stock | 52.57 | 16.99 | 7.85 | 8.92 | 328.31 | .06601 |
| 6 | one | 52.32 | 15.64 | 8.63 | 7.96 | 341.24 | .05760–.05806 |
| 6 | zero | 52.29 | 15.61 | 8.78 | 8.42 | 340.96 | .05753–.05797 |
| 7 | stock | 51.72 | 15.22 | 7.94 | 9.31 | 306.59–314.35 | .06213–.06571 |
| 7 | one | 41.73 | 13.10 | 5.62 | 12.57 | 205.42–214.84 | .03746–.04031 |
| 7 | zero | 41.65 | 13.15 | 5.81 | 8.26 | 205.95–212.76 | .03773–.03993 |

One versus stock reduced early support on every seed (age 15 range
24–34 vs 51–65 m²), leaving less retired wood at 45. Seeds 5 and 7
lost about 10 cm DBH and narrowed. Seed 6 widened and overtook stock
in final support despite lower support at 30. Its DBH fell only 0.25 cm.
All variants remain over 25 cm. Zero versus one changed DBH by +0.19,
−0.02 and −0.08 cm respectively, yet seed 7 openness fell 4.31 points.
This includes all zero semantics above. No survival-only attribution.
The crossing identities changed from stock and matched between the two
scratch arms within each seed. Earlier years follow final segments,
not a fresh intersection at each age.

Verified stock manifest before and after. Existing b223e200f plain,
mapping and annual Tree digests matched within each variant. All six
species_measure DBHs matched the probe and reconstructed radii within
1e−14 m. The borrowed Oregon white oak numeric profile returned failure
as on stock (diameter, blade length and width, sometimes height). Only
measured fields used. Verified 426 segment-years across ten distinct
case/segment pairs. Neither bending nor primary floor won. Local records
in raw/aspen5/cap include annual histories, summary.txt, binary hashes
and a verified 65-entry manifest, SHA-256
95f98109a59af528a3296d95e618e49eb380b4e4997b0d63c6d2ee6cfaee2a49.
Serial CPU 4,6 nice +10, 08:02:28–08:02:58 CET. Sampled minimum
36.82 GiB available, no swap-out or full PSI avg10. No builds, GPU,
rendering or production edits. Review skipped per owner.

### 31 Dec 2026 · Aspen site diagnostic, 2 × 2

Close the cap-only trial as insufficient. Reuse the verified stock
(repairs) and one-shoot (one) arms above. High and highone respectively
change only neighbourHeight from 0.5590881844693193 to 0.7090881844693193
(+0.15 checked in decimal). All age 45. This deliberately changes the
site. Neither raised arm is adopted for the lit edge.

Width and clear percentages divide by height. Clear ignores the lowest
2% of foliage positions. Open uses two projections. Ranges span unique
final DBH segment endpoints, with each segment followed from birth.

| Arm and seed | DBH cm | Height m | Width m | Width % | Clear % | Open % | Supported m² | Retired m² |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| repairs5 | 52.94 | 14.40 | 6.75 | 46.8 | 24.9 | 10.41 | 326.6 | 0.06851–0.07024 |
| high5 | 45.85 | 14.86 | 6.42 | 43.2 | 25.7 | 10.02 | 244.0 | 0.05261–0.05293 |
| one5 | 42.28 | 13.12 | 5.69 | 43.3 | 20.3 | 10.42 | 216.7 | 0.04074 |
| highone5 | 34.89 | 12.91 | 5.02 | 38.8 | 21.2 | 12.05 | 146.2–147.3 | 0.02742–0.02787 |
| repairs6 | 52.57 | 16.99 | 7.85 | 46.2 | 20.3 | 8.92 | 328.3 | 0.06601 |
| high6 | 44.73 | 17.38 | 6.50 | 37.4 | 21.3 | 9.48 | 236.0 | 0.04857 |
| one6 | 52.32 | 15.64 | 8.63 | 55.2 | 24.0 | 7.96 | 341.2 | 0.05760–0.05806 |
| highone6 | 42.09 | 15.75 | 7.25 | 46.0 | 23.9 | 9.64 | 218.3 | 0.03862–0.03870 |
| repairs7 | 51.72 | 15.22 | 7.94 | 52.2 | 21.7 | 9.31 | 306.6–314.4 | 0.06213–0.06571 |
| high7 | 43.37 | 15.41 | 6.48 | 42.1 | 25.4 | 15.14 | 216.6 | 0.04767–0.04803 |
| one7 | 41.73 | 13.10 | 5.62 | 42.9 | 21.4 | 12.57 | 205.4–214.8 | 0.03746–0.04031 |
| highone7 | 34.57 | 13.34 | 4.99 | 37.4 | 25.4 | 10.86 | 142.2–145.8 | 0.02653–0.02793 |

The birch sweep's 7.6 cm reduction transfers in direction and roughly
in magnitude. Taller neighbours reduced DBH by 7.08/7.84/8.36 cm with
stock cap and 7.40/10.23/7.16 cm with one shoot. Final support and
retirement fell in every pair. Even the thinnest (34.57 cm) misses
25 cm. The lowest support (142.2 m²) exceeds 106.52 m² even before
retirement. The effect varies by seed and cap.

Every raised crown narrowed, reaching 37.4–46.0% of height, 9.0–17.6
percentage points below the 55% lower edge bound (target 55–70%).
Three raised cases exceed 24% clear, the other three fall within
12–24%. Openness moved both ways. These numeric proxies cannot judge
twig visibility or crown continuity. No images or acceptance changes.

All six new inputs passed single-field checks against paired inputs.
Stock and cap manifests and existing binaries verified before and after.
Each plain Tree digest matched mapping and annual probes. Independent
species_measure DBH and both radius reconstructions agreed within
1e−14 m. The borrowed oak profile again failed DBH and blade dimensions,
sometimes height. Only measurements used. Checked 458 segment-years
across 11 case/segment pairs, no binding primary or bending constraint.
Raw histories and summaries in raw/aspen5/site, 66-entry manifest
verified, SHA-256
6cc6f2ac45873e9d38e04e120d3d16de4153a87e2b5b4ce017da86a09503609f.
08:04:19–08:04:42 CET, serial CPU 4,6 nice +10. Sampled minimum
39.03 GiB available, zero swap-out and full PSI avg10. Evidence only,
no builds, GPU or production edits. Review skipped per owner.
