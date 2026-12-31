# Twenty species through the local maker

31 Dec 2026. The host selected `b223e200fb47a37bfd54ec76b59d65a61e7bf9cd`
for one European hornbeam, then independent Opus QA before scaling. No engine
files changed since 0.8.0 (`81c67123f`). Recheck on release code.

## What changed since the [plan](../the-tree-maker-is-ready-for-a-series/PLAN.md)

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
do not apply. Use one local server with four threads. Keep four looks and two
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

Local `~/.cache/telperion-pilot-b223e200f/<slug>/` contains the unmodified
`target.json` and its named photographs from `~/.cache/telperion-species`.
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
