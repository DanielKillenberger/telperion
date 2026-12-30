# Parameter reference

Generated from the parameter catalogue (`crates/telperion-core/src/catalogue.rs`)
by `every_row_is_in_the_reference` in `crates/telperion-core/tests/parameter_reference.rs`;
run it with `TELPERION_WRITE_REFERENCE=1` to rewrite this file. Every wire row
is declared once, beside the code that reads it; edit the declaration, never this file.

Each row lists its type, unit, bounds and the ordinary family's default; the
stages that read it on the direct build (grow, plan, expand, cull, draw) and
how the growth path read it before its removal (fn-181,
`docs/growth-path.md`); where it is refused and by what name; where it
lies dormant; its couplings and conflicting bounds; how a walk between two
families moves it; and how the parameter can be tuned. A deprecated row is read by
no production stage and is kept on the wire for compatibility.

Colour rows (unit `reflectance`) are linear reflectances per channel, not
display (sRGB) values, all on one scale under one exposure: a dark broadleaf
face is a few hundredths (the beech's leaf 0.021/0.016/0.007), a white birch
bark 0.78/0.76/0.70. A display value typed into a leaf row is ten or more
times too bright. Petal rows are albedos on the same scale: a white petal is
about 0.8 and draws near white at the whole-tree view, where fn-216's 0.1 drew
grey (fn-234).

With `/material/barkShedding` active, peeling normally fades in from 6 to 22 mm
of stem radius. For `/material/matureRadius` above zero and below 0.022 m,
the fade ends at that radius or 3 mm, whichever is larger. It starts at
6/22 of that endpoint, with a minimum of 1.5 mm. A high `plateStretch`
gives woody shrub stems long strips along the grain.

## `/ (the family)`

### `/age`

The specimen's age in years: the engine grows the family's species for this many years, so the tree is the one it is at that age (fn-198). A whole number of years.

- real, years, [0, 1000000], default 100
- read by grow; removed growth path: as the direct build
- checked: Age site, rank 0, as invalid value `age`
- note: Refused off its range in `params::parse` and `Family::validate`, and refused by name at the skeleton where it is not a whole number of years: the engine grows a year a cycle. The harness opens an engine preset at 40 (fn-198 host decision 5).
- blend: rounded to the nearest; tuning: none: The age the tree is drawn at, which the viewer sets; the tuner judges a species at its ages, never by stepping one.

## `/skeleton`

### `/skeleton/seed`

The specimen: every stage keys its random stream by it, so another seed draws another tree of the same family.

- count (u32), -, [0, 4294967295], default 42
- read by grow, plan, expand; removed growth path: as the direct build
- checked: by a named check or not at all (see note)
- note: Any u32 is a seed; nothing checks it.
- blend: the first family's; tuning: none: Identity: the seed names which tree is drawn, and the protocol fixes it. Stepping it is not a tuning move.

## `/skeleton/bias/supernatural`

### `/skeleton/bias/supernatural/enabled`

Whether the supernatural field bends the wood. Off, the bias reads the amplitude, wavelength and spiral as zero.

- switch, switch, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: by a named check or not at all (see note)
- note: Does not gate `maxWritheMagnitude`. A walk interpolates what each side applies.
- blend: with the rows it is coupled to; tuning: none: Boolean, not a numeric scalar.

### `/skeleton/bias/supernatural/writheAmplitude`

How far a branch may wander from a straight course, as a share of the tree's height. Raising it makes the wood wind and stray more. At zero the wood holds a straight course and the spiral rate does nothing, and any rise starts the wander.

- real, share of height, [0, ∞], default 0
- read by grow; removed growth path: as the direct build
- checked: Bias site, rank 0, as invalid input `growth bias`
- dormant: `enabled` off
- note: `TAU·spiralRate·amplitude` and `TAU·amplitude/wavelength` must be finite (`supernatural numeric range`).
- blend: with the rows it is coupled to; tuning: `writhe_amplitude` (how far a branch wanders from a straight course, as a share of the height; at zero the wood holds a straight course and the spiral rate does nothing, and any rise starts the wander), window [0, 0.165] (capped: ceiling capped: the generator validates only a floor here (0), so there is no validated ceiling to widen to; the ceiling stays at the preset span until the generator authors one), steps 0.025 and 0.05, presets span [0, 0.165]

### `/skeleton/bias/supernatural/writheWavelength`

How long each of those wanders runs, as a share of the height. Raising it gives fewer, lazier bends; lowering it gives tighter kinks.

- real, share of height, (0, ∞], default 0.45
- read by grow; removed growth path: as the direct build
- checked: Writhe site, rank 1, as invalid input `writheWavelength`
- dormant: `enabled` off, or `writheAmplitude` zero
- note: Checked while dormant too.
- blend: with the rows it is coupled to; tuning: `writhe_wavelength` (how long one of those wanders runs, as a share of the height), window [0.225, 0.675] (capped: capped both ways: the generator validates no closed range here (only positive and finite); the row stays at the preset span until the generator authors one), steps 0.05 and 0.1, presets span [0.225, 0.675]

### `/skeleton/bias/supernatural/spiralRate`

How many full turns the wander winds around the trunk over the tree's height. Raising it tightens the spiral. At zero the wander winds around nothing, and any rise starts the spiral.

- real, turns over the height, [0, ∞], default 0
- read by grow; removed growth path: as the direct build
- checked: Bias site, rank 1, as invalid input `growth bias`
- dormant: `enabled` off, or `writheAmplitude` zero
- blend: with the rows it is coupled to; tuning: `spiral_rate` (how many turns the wander winds around the trunk over the height; at zero the wander winds around nothing, and any rise starts the spiral), window [0, 3.9] (capped: ceiling capped: the generator validates only a floor here (0), so there is no validated ceiling to widen to; the ceiling stays at the preset span until the generator authors one), steps 0.5 and 1, presets span [0, 3.9]

### `/skeleton/bias/supernatural/maxWritheMagnitude`

The ceiling on how hard the wander may pull in any one step, so the other writhe rows cannot bend the wood arbitrarily.

- real, -, [0, 8], default 0.9
- read by grow; removed growth path: as the direct build
- checked: Writhe site, rank 0, as invalid value `maxWritheMagnitude`
- note: Applies with `enabled` off, and caps the writhe amplitude in conversion.
- blend: with the rows it is coupled to; tuning: `max_writhe_magnitude` (the ceiling on how hard the wander may pull in one step), window its bounds (validated bound), steps 1 and 2

## `/skeleton/twigs/twig`

### `/skeleton/twigs/twig/diameter`

The leaf box's reach where foliage sits on twigs, as the thickness of the wood a leaf station is seated on, in metres; the engine sizes the grown wood itself (fn-198).

- real, m, [0.000001, 1000000], default 0.005
- read by plan; removed growth path: as the direct build
- checked: Twig site, rank 0, as invalid value `twig diameter`
- dormant: `canopy.shootRadius` above zero
- note: Sizes the leaf box where `canopy.shootRadius` is zero.
- blend: linear; tuning: `twig_diameter` (the finished thickness of a twig, in metres), window its bounds (validated bound), steps 0.001 and 0.002, presets span [0.0005, 0.0065]

### `/skeleton/twigs/twig/internodeLength`

Metres between the joints of a shoot in the middle of a year's growth, where its leaves stand and leave their scars. Raising it spaces them further apart; short of 3 mm a shoot shows none.

- real, m, [0.000001, 1000000], default 0.02
- read by plan, expand; removed growth path: as the direct build
- checked: Twig site, rank 1, as invalid value `twig internodeLength`
- dormant: a crown of fronds (`rosetteFronds` above zero)
- note: The spacing of leaf stations; the canopy check bounds it again at [1e-6, 1e6] (`twig internode`).
- blend: linear; tuning: `twig_internode_length` (metres between the joints of a shoot, where its leaves stand), window its bounds (validated bound), steps 0.015 and 0.03, presets span [0.000001, 0.08875]

### `/skeleton/twigs/twig/stationsPerInternode`

How many leaf stations sit at each joint, each turned its own share of a full turn around the shoot. Raising it crowds more leaves onto the same joints.

- count (u32), stations, [1, 32], default 1
- read by plan, expand; removed growth path: as the direct build
- checked: Twig site, rank 2, as invalid value `twig stationsPerInternode`
- dormant: a crown of fronds (`rosetteFronds` above zero)
- note: Conflicting bounds: the canopy check admits 1 to 64 (`twig stations`), and this check's 1 to 32 answers first. With `/traits/form/phyllotaxisRad` it sets the phyllotaxis.
- blend: rounded to the nearest; tuning: `twig_stations_per_internode` (leaf stations at each joint, spread around the shoot), window its bounds (validated bound), steps 1 and 2, presets span [1, 4]

## `/radii`

### `/radii/trunkRadius`

The leaf box's reach where foliage sits on slender wood, as a trunk radius at the ground that is a share of the tree's height; the engine sizes the grown wood itself (fn-198).

- real, share of height, [0.000004, 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000], default 0.02
- read by plan; removed growth path: as the direct build
- checked: Radius site, rank 0, as invalid value `trunkRadius`
- dormant: `canopy.shootRadius` zero
- note: Also sizes the leaf box where `canopy.shootRadius` is above zero.
- blend: linear; tuning: `trunk_radius` (the trunk's radius at the ground as a share of the height), window [0.000004, 0.023] (capped: ceiling capped: the generator validates only a floor here (4e-6), so there is no validated ceiling to widen to; the ceiling stays at the preset span until the generator authors one), steps 0.002 and 0.004, presets span [0.011, 0.023]

## `/surface`

### `/surface/radialSegments`

How many sides each piece of wood is drawn with. Raising it makes the wood rounder and smoother, and costs triangles.

- count (u32), sides, [3, 64], default 12
- read by expand; removed growth path: as the direct build
- checked: Surface site, rank 1, as invalid input `surface parameters`
- note: Wood is drawn with at most `radialSegments` sides (grown pipelines raise the floor to 20 sides, or 36 when `/surface/cambialFluting > 0`, unless capped by export detail); a run whose widest ring stands within 0.2 mm of its circle with fewer takes the fewest that do (fn-362).
- blend: rounded to the nearest; tuning: `radial_segments` (how many sides each piece of wood is drawn with), window its bounds (validated bound), steps 2 and 4, presets span [6, 18]

### `/surface/cambialFluting`

Organic cambial fluting forms musclewood ridges like sinew along mature trunks and major boughs. Thickened ridges follow vascular strands from root sectors toward the scaffold branches they feed and fade above each fork. Zero leaves stems unfluted. Slender wood and surface roots stay smooth.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Surface site, rank 2, as invalid value `cambialFluting`
- note: Attenuates smoothly to zero on slender branches and twigs so fluting expresses only on thickened trunks and major scaffolds; varies organically across specimen seeds.
- blend: linear; tuning: `cambial_fluting` (organic cambial fluting and musclewood sinew on mature trunks and major boughs), window its bounds (validated bound), steps 0.1 and 0.25

### `/surface/spiralGrain`

Natural helical spiral grain and twisted trunk vascular flow along the wood, in normalized turns over the tree's height (negative left-handed, positive right-handed; ±1 reaches ±2 full turns). Zero leaves grain straight. Grain twists the bark and bends vascular strands between their anchors.

- real, turns / 2, [-1, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Surface site, rank 3, as invalid value `spiralGrain`
- blend: linear; tuning: `spiral_grain` (helical spiral grain and twisted trunk vascular flow), window its bounds (validated bound), steps 0.15 and 0.35

### `/surface/flareRadius`

How much wider the trunk is where it meets the ground, as a multiple of its own radius. Raising it gives a broader buttress.

- real, multiple of radius, [1, 8], default 2.1
- read by plan, expand; removed growth path: as the direct build
- checked: Surface site, rank 4, as invalid input `surface parameters`
- note: Applies by height, to branches near the ground too; seats leaves where surface contact is on.
- blend: linear; tuning: `flare_radius` (how much wider the trunk is at the ground, as a multiple of its radius), window its bounds (validated bound), steps 0.2 and 0.4, presets span [1.2, 2.4]

### `/surface/flareFalloff`

How far up the trunk that flare reaches, as a share of the height. Raising it carries the swelling further up the bole.

- real, share of height, [0.0001, 1], default 0.022
- read by expand; removed growth path: as the direct build
- checked: Surface site, rank 5, as invalid input `surface parameters`
- dormant: `flareRadius` one
- blend: linear; tuning: `flare_falloff` (how far up the bole that flare reaches, as a share of the height), window its bounds (validated bound), steps 0.15 and 0.3

### `/surface/flareDepth`

How deep the trunk's base is sunk below the ground, as a share of the height. Raising it buries more of the flare.

- real, share of height, [0, 1], default 0.004
- read by expand; removed growth path: as the direct build
- checked: Surface site, rank 6, as invalid input `surface parameters`
- note: Buries one ring per trunk run even with no flare.
- blend: linear; tuning: `flare_depth` (how deep the trunk's base is sunk below the ground, as a share of the height), window its bounds (validated bound), steps 0.15 and 0.3

### `/surface/forkSocket`

How deeply a child branch is set into its parent at a fork. Raising it sinks the junction further in, so the two read as one piece of wood rather than two tubes meeting.

- real, share, [0, 0.9], default 0.5
- read by expand; removed growth path: as the direct build
- checked: Surface site, rank 7, as invalid input `surface parameters`
- dormant: a stem that never forks
- blend: linear; tuning: `fork_socket` (how deeply a child branch is set into its parent at a fork), window its bounds (validated bound), steps 0.15 and 0.3

### `/surface/socketContainment`

Fraction of the parent's inscribed radius available for a socket.

- real, share, [0, 1], default 0.9
- read by expand; removed growth path: as the direct build
- checked: Surface site, rank 0, as invalid value `socketContainment`
- dormant: `forkSocket` zero
- blend: linear; tuning: `socket_containment` (the share of the parent's inscribed radius a socket may use), window its bounds (validated bound), steps 0.15 and 0.3

### `/surface/forkSwell`

How much wood thickens at a fork. Raising it leaves a more pronounced collar where a branch leaves its parent.

- real, multiple of radius, [1, 4], default 1.35
- read by plan, expand; removed growth path: as the direct build
- checked: Surface site, rank 8, as invalid input `surface parameters`
- dormant: a stem that never forks
- note: Seats leaves and sizes the leaf box where surface contact is on.
- blend: linear; tuning: `fork_swell` (how much wood thickens at a fork), window its bounds (validated bound), steps 0.5 and 1

## `/canopy`

### `/canopy/shootRadius`

Wood at or below this fraction of the root radius bears foliage of its own, beside whatever the twig layer marks. Zero leaves the twigs alone with it; without a twig layer it is what selects the terminal shoots.

- real, share of root radius, [0, 1], default 0
- read by plan, expand; removed growth path: measured against the root node, and capped by `twig.bearingDiameter`
- checked: Canopy site, rank 0, as invalid input `shoot radius`
- dormant: every grown tree: only leaves set along bare wood read it
- note: Above zero the leaf box uses the trunk radius.
- blend: linear; tuning: `canopy_shoot_radius` (the share of the root radius at or below which wood bears foliage of its own; at zero no wood beyond the twig layer bears foliage of its own, and any rise starts clothing it), window its bounds (validated bound), steps 0.005 and 0.01, presets span [0, 0.0375]

### `/canopy/spacing` (deprecated)

Metres between leaves along a shoot, as a share of the tree's height. Raising it spreads the leaves further apart, so the crown carries fewer of them.

- real, share of height, [0.001, 1000000], default 0.006
- read by no stage of the direct build; removed growth path: as the direct build
- checked: Canopy site, rank 1, as invalid input `foliage spacing`
- dormant: only a placement with no twig table reads it, which no production caller passes
- blend: linear; tuning: none

### `/canopy/clump` (deprecated)

How many extra leaves are gathered at the end of a shoot that has no twig layer. Raising it packs a denser tuft at the tip.

- count (u32), leaves, [0, 64], default 5
- read by no stage of the direct build; removed growth path: as the direct build
- checked: Canopy site, rank 14, as invalid input `foliage clump`
- dormant: only a placement with no twig table reads it, which no production caller passes
- blend: rounded to the nearest; tuning: none

### `/canopy/clumpSpan` (deprecated)

How far back from the tip that tuft is scattered, as a share of the shoot's length. Raising it spreads the tuft further down the shoot.

- real, share of the shoot, [0, 1], default 0.3
- read by no stage of the direct build; removed growth path: as the direct build
- checked: Canopy site, rank 3, as invalid input `clump span`
- dormant: only a placement with no twig table reads it, which no production caller passes
- blend: linear; tuning: none

### `/canopy/outward`

How far a leaf turns away from the trunk. Raising it points the leaves outward, away from the tree's axis.

- real, -, [-1, 1], default 0.6
- read by expand; removed growth path: as the direct build
- checked: Canopy site, rank 4, as invalid input `outward`
- dormant: `cauline` zero, or every shoot ends in fronds, or needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)
- note: Rosette fronds ignore it.
- blend: linear; tuning: `leaf_outward` (how far a leaf turns away from the trunk), window its bounds (validated bound), steps 0.25 and 0.5

### `/canopy/upward`

How far a leaf turns toward the sky, against a radial of length 1. Raising it tips the leaves up; at -1 a level leaf points half down, at -4 it hangs.

- real, -, [-4, 1], default 0.35
- read by expand; removed growth path: as the direct build
- checked: Canopy site, rank 5, as invalid input `upward`
- dormant: `cauline` zero, or every shoot ends in fronds, or needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)
- note: Rosette fronds ignore it.
- blend: linear; tuning: `leaf_upward` (how far a leaf turns toward the sky), window its bounds (validated bound), steps 0.25 and 0.5

### `/canopy/forwardLean`

Lean along the shoot, as a fraction of the radial off the wood.

- real, share of the radial, [-1, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Canopy site, rank 6, as invalid input `forward lean`
- dormant: `cauline` zero, or every shoot ends in fronds, or needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)
- blend: linear; tuning: `leaf_forward_lean` (how far a leaf leans along its shoot), window its bounds (validated bound), steps 0.25 and 0.5

### `/canopy/leanRise`

Further lean along the shoot on radials that face upward.

- real, share of the radial, [-2, 2], default 0
- read by expand; removed growth path: as the direct build
- checked: Canopy site, rank 7, as invalid input `lean rise`
- dormant: `cauline` zero, or every shoot ends in fronds, or needles fully splayed, neither flattened nor pressed to their shoot (`leafSplay` one), or free needles combed flat (`sprayFlatten` one, `oppositeLeaves` and `scaleAppress` zero), or broad leaves combed flat (`sprayFlatten` one and `oppositeLeaves` zero)
- blend: linear; tuning: `leaf_lean_rise` (further lean along the shoot for leaves whose radial faces up), window its bounds (validated bound), steps 0.5 and 1

### `/canopy/surfaceContact`

The station sits on the shoot axis at 0 and on the wood's own contact surface at 1; the surface is built whenever it is positive.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 8, as invalid input `surface contact`
- note: Above zero leaves sit on the wood's rings, swept once for the wood and the leaves or by the leaves alone.
- blend: linear; tuning: `leaf_surface_contact` (how far out a leaf is seated, from the shoot axis at nought to the wood's own skin at one), window its bounds (validated bound), steps 0.15 and 0.3

### `/canopy/scatter`

The degrees a leaf may be turned at random from where it was placed. Raising it leaves the crown less combed.

- real, degrees, [0, 90], default 18
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 9, as invalid input `scatter`
- dormant: round needles (`sectionRoundness` one) and no fronds
- note: Above zero a leaf draws four numbers instead of one, which moves every later leaf on the stream.
- blend: degrees along the shorter arc; tuning: `leaf_scatter` (the degrees a leaf may be turned at random from where it was placed), window [0, 90] (validated bound), steps 15 and 30, presets span [0, 90]

### `/canopy/size`

The size every leaf is drawn at, as a multiple of the element's own dimensions. Raising it enlarges every leaf.

- real, multiple of the element, [0, 1000], default 1
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 10, as invalid input `foliage size`
- dormant: `rosetteFronds` zero
- note: At zero no leaf is placed, on a shoot or a frond. Above zero it sizes fronds alone: a shoot's leaf is as long as `/element/length`.
- blend: linear; tuning: `leaf_size` (the size every leaf is drawn at, as a multiple of the element's own), window its bounds (validated bound), steps 0.15 and 0.3, presets span [0.525, 1.575]

### `/canopy/sizeVariation`

How far leaf size varies leaf to leaf, as a share of that size. Raising it mixes larger and smaller leaves more widely.

- real, share, [0, 0.9], default 0.35
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 11, as invalid input `size variation`
- blend: linear; tuning: `leaf_size_variation` (how far leaf size varies leaf to leaf), window its bounds (validated bound), steps 0.15 and 0.3

### `/canopy/limbClumping`

How far into each limb system the gap between it and its neighbours reaches, as a share of the way from their shared boundary to the system's centre: each limb system then keeps a rounded leaf mass of its own. Zero, the neutral, thins nothing.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 12, as invalid input `limb clumping`
- dormant: every tree as drawn: read by a field and by leaves set along bare wood
- note: Above zero there is no leaf plan, so a field is refused.
- blend: linear; tuning: `limb_clumping` (how far the gap between neighbouring limb systems reaches into each), window its bounds (validated bound), steps 0.15 and 0.3

### `/canopy/clumpSystemOrder`

How deep a lateral may be and still start a limb system of its own. Raising it parts the crown into more and smaller leaf masses; it does nothing until `limb_clumping` is above zero.

- count (u32), order, [0, ∞], default 2
- read by plan, expand; removed growth path: as the direct build
- checked: by a named check or not at all (see note)
- dormant: every tree as drawn: read by a field and by leaves set along bare wood
- note: No upper bound is checked. The planned field assigns limb systems by it even at `limbClumping` zero.
- blend: rounded to the nearest; tuning: `clump_system_order` (how deep a lateral may be and still start a limb system of its own), window [1, 5] (capped: capped both ways: the generator validates no closed range here (an unchecked whole number); the row stays at the preset span until the generator authors one), steps 1 and 2, presets span [1, 5]

### `/canopy/clumpNeighbours`

Nearest neighbours and cell crossings in the clumping approximation.

- count (u32), neighbours, [1, 4294967295], default 12
- read by expand; removed growth path: as the direct build
- checked: Clumping site, rank 0, as invalid value `clumpNeighbours`
- dormant: every grown tree: only leaves set along bare wood read it
- blend: rounded to the nearest; tuning: none: An approximation budget: neighbours and cell crossings the clumping search may spend (crates/telperion-core/src/foliage/placement.rs:85).

### `/canopy/branchRosette`

Propensity for vigorous living branch tips to retain a rosette, its dead fronds and leaf bases. At zero only stem apices qualify.

- real, share, [0, 1], default 0
- read by grow, plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 30, as invalid input `branch rosette`
- dormant: `rosetteFronds` and `leafBases` both zero, or every shoot ends in fronds
- note: Scales placement with shoot vigour without changing branching or leaf-area allocation.
- blend: linear; tuning: `branch_rosette` (how readily vigorous branch tips retain rosettes and leaf bases), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/rosetteFronds`

Fronds the rosette bears at each eligible apex. At zero no rosette stands. A fraction is split by a keyed draw at each apex, which bears the whole count either side of it (fn-277).

- real, fronds, [0, 128], default 0
- read by grow, plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 18, as invalid input `rosette fronds`
- note: Above zero the apical twigs are cleared and fronds are planned and placed beside whatever wood `cauline` clothes.
- blend: linear; tuning: `rosette_fronds` (fronds in the crown at each eligible apex; at zero no rosette stands), window its bounds (validated bound), steps 1 and 4

### `/canopy/cauline`

The share of leaf-bearing wood that bears its leaves along it, cauline foliage as against a crown's alone: each run of leaf-bearing wood and each short shoot keeps its leaves by a keyed draw at this share. One, every one bears; at zero none does, as a palm bears its leaves only in its crown (fn-277).

- real, share of leaf-bearing wood, [0, 1], default 1
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 15, as invalid input `cauline share`
- dormant: every shoot ends in fronds
- blend: linear; tuning: `cauline` (the share of leaf-bearing wood that bears its leaves along it; at zero only a crown bears leaves), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/rosetteDivergence`

The degrees each successive frond is turned about the apex.

- real, degrees, [-360, 360], default 137.508
- read by grow, plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 0, as invalid input `rosette divergence`
- dormant: no rosette and no leaf bases (`rosetteFronds` and `leafBases` zero)
- note: Also the leaf bases' spiral, rosette or none.
- blend: degrees along the shorter arc; tuning: `rosette_divergence` (the degrees each successive frond is turned), window [90, 180] (authored), steps 2 and 8

### `/canopy/rosettePitch`

Degrees from the axis the youngest frond stands: 0 upright, 90 level, 180 hanging.

- real, degrees, [0, 180], default 45
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 1, as invalid input `rosette pitch`
- dormant: `rosetteFronds` zero
- blend: linear; tuning: `rosette_pitch` (degrees off the axis the youngest frond stands), window its bounds (validated bound), steps 5 and 15

### `/canopy/rosettePitchSpread`

How many degrees further than the youngest the oldest frond leans, so the crown opens from a spike to a skirt.

- real, degrees, [0, 180], default 60
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 2, as invalid input `rosette pitch spread`
- dormant: `rosetteFronds` zero
- blend: linear; tuning: `rosette_pitch_spread` (degrees further than that the oldest frond leans), window its bounds (validated bound), steps 5 and 15

### `/canopy/rosetteDepth`

Metres below the apex the frond insertions are spread down the axis. At zero every frond leaves one point.

- real, m, [0, 100], default 0
- read by grow, plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 3, as invalid input `rosette depth`
- dormant: no rosette and no leaf bases (`rosetteFronds` and `leafBases` zero)
- note: Leaf bases start below it, rosette or none; the deepest frond sets the leaf box's reach.
- blend: linear; tuning: `rosette_depth` (metres the frond insertions spread down the axis), window [0, 4] (authored), steps 0.05 and 0.2

### `/canopy/leafletCount`

Leaflets one placement carries along its rachis. One is the single blade every family drew. A fraction is split by a keyed draw at each placement (fn-277). A grown shoot's leaf, one element shared by every spray, takes one of the two whole numbers at the fraction's own area, and so does a frond whose leaflets stay joined (`leaflet_join`), one element too.

- real, leaflets, [1, 256], default 1
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 20, as invalid input `leaflet count`
- dormant: `rachisLength` zero
- note: Leaflets group only above one and with `rachisLength` above zero. A grown shoot's leaf, and a frond whose segments stay joined (`leafletJoin`), take one of the two whole numbers, sized to the count's area.
- blend: linear on the logarithm; tuning: `leaflet_count` (leaflets along one frond's rachis), window its bounds (validated bound), steps 2 and 8

### `/canopy/rachisLength`

Metres of rachis the leaflets are strung along. At zero the placement is one blade whatever the count says. A placement on wood draws no rachis, so there its leaflets stand at its point as one tuft (fn-309). A grown shoot's own compound leaf draws it, straight on from its petiole's end (palmate-compound-and-fan-fronds R13).

- real, m, [0, 1000], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 4, as invalid input `rachis length`
- dormant: `leafletCount` one
- blend: linear; tuning: `rachis_length` (metres of rachis the leaflets are strung along; at zero one blade), window [0, 8] (authored), steps 0.1 and 0.4

### `/canopy/leafletPitch`

The degrees a leaflet leaves its rachis.

- real, degrees, [0, 90], default 45
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 5, as invalid input `leaflet pitch`
- dormant: no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `leaflet_pitch` (the degrees a leaflet leaves its rachis), window its bounds (validated bound), steps 3 and 10

### `/canopy/rachisArch`

How far the rachis bends out of the straight line from its station, as a share of its length. Positive arches up, negative droops.

- real, share of the rachis, [-1, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 6, as invalid input `rachis arch`
- dormant: no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `rachis_arch` (how far the rachis bends out of its straight line), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/terminalLeaflet`

Whether a single leaflet closes the rachis's end, blended 0 to 1: the last leaflet turns from standing off the rachis to lying along it.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 7, as invalid input `terminal leaflet`
- dormant: no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `terminal_leaflet` (how far a leaflet closes the rachis's end), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/petioleShare`

The share of a frond's stalk below its first leaflet. The stalk grows this stretch before it lays a leaflet, and the leaflets share what is left, each at its own angle: where a fan gathers them (`leafletFanSpread`) it turns them too. At zero they begin at the stalk's foot.

- real, share, [0, 0.9], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 45, as invalid input `petiole share`
- dormant: no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `petiole_share` (how much of a frond's stalk is bare below its first leaflet), window its bounds (validated bound), steps 0.05 and 0.15

### `/canopy/leafletFanSpread`

How far a placement's leaflets are gathered from along its rachis to its end, the hastula: at zero the pinnate leaf, each leaflet at its own station; rising, the leaflet-bearing span shortens toward the rachis's end and each leaflet turns toward its place in the fan (`leafletFanArc`), through the costapalmate leaf; at one every leaflet leaves the one point, the palmate leaf, and what was rachis is all petiole.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 27, as invalid input `leaflet fan spread`
- dormant: no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `leaflet_fan_spread` (how far the leaflets are gathered from along the rachis to its end; at zero the pinnate leaf, at one the palmate fan), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/leafletFanArc`

The degrees the gathered leaflets fan across about the rachis's end, evenly and centred on the rachis's own direction there: half a turn is a palmate hand, most of a turn a fan palm's blade.

- real, degrees, [0, 360], default 180
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 28, as invalid input `leaflet fan arc`
- dormant: `leafletFanSpread` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `leaflet_fan_arc` (the degrees the gathered leaflets fan across about the rachis's end), window its bounds (validated bound), steps 5 and 20

### `/canopy/leafletTaper`

The share of its size a compound leaf's basal pair of leaflets gives up: each pair toward the tip gives up evenly less and the last leaflet of an odd count none, so the leaf's outline narrows to its base as a horse chestnut's hand and a fan palm's outer segments do. The basal pair keeps at least a tenth of its size, so every leaflet stays a drawn blade.

- real, share, [0, 0.9], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 29, as invalid input `leaflet taper`
- dormant: no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `leaflet_taper` (how much smaller the basal leaflets are than the last; at zero every leaflet is the one size), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/leafletEstablishment`

How much of its blades an axis's young tip needs to reach full strength, from the first on. `leaflet_taper` acts over that span only: at one the leaflets lengthen all the way to the leaf's tip, at a sixth over the lowest few pairs. The longest pair follows from this rise and `leaflet_decline`'s loss. Leaflets divided again (`pinna_continuation`) bear their own small blades by both.

- real, share, [0.01, 1], default 1
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 33, as invalid input `leaflet establishment`
- dormant: `leafletTaper` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `leaflet_establishment` (how much of a compound leaf's length its tip needs to reach full strength, over which the lowest leaflets lengthen), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/leafletDecline`

How much of its strength an axis's tip has lost by its end, by the square of the way there, so the last leaflets are the smallest. A fern's frond runs to nearly nothing (0.95); a date palm's top leaflets keep about half the middle ones' length (0.54 to 0.68 over three cultivars). At zero the tip never tires.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 34, as invalid input `leaflet decline`
- dormant: no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `leaflet_decline` (how much strength a compound leaf's tip has lost by its end, so its last leaflets are smaller), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/rachisDecline`

How far an axis's own growth weakens with the blades it lays (`leafletDecline`), so that the stalk between two leaflets shortens toward the tip as the leaflets do and they stand as close there as below. A leaflet that divides again lays its small blades so too. At zero they stand evenly, however small they grow.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 40, as invalid input `rachis decline`
- dormant: `leafletDecline` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `rachis_decline` (how far a compound leaf's stalk shortens between its leaflets toward the tip as they do, so they stand as close there), window its bounds (validated bound), steps 0.2 and 0.5

### `/canopy/pinnaContinuation`

How strongly a compound leaflet continues to bear smaller blades along its midrib. At zero the leaflet remains undivided. The small blades are the element's own outline, blunt or pointed, with its teeth, and their number follows from its length over its width. A frond divides by one law again and again: past one the small blades are cut into lobes in their turn, and at two these all but reach the blade's own midrib.

- real, ratio, [0, 2], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 31, as invalid input `pinna continuation`
- dormant: a card, or `leafletCount` one, or `rachisLength` zero, or spines (`acanthophylls` above zero), or a whole frond beside `cauline` leaves, or a frond still establishing
- blend: linear; tuning: `pinna_continuation` (how strongly each leaflet continues as a secondary rachis bearing pinnules), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/leafletJoin`

How far neighbouring segments of a divided leaf stay joined, as a share of their length from the base. A palm's blade grows as one folded sheet and comes apart along its folds from the margin inward; this is the share that never does, so the published depth of the split is one less it: a blade "split about half its length" is 0.5, one divided three quarters of the way 0.25. Fan palms run from nearly free segments (Trachycarpus fortunei, 0.25) through 0.5 (Washingtonia) to about 0.67 (the centre of an adult W. robusta blade; Prigge and Gibson, UCLA). At zero every segment is its own blade. Above it a rosette's leaf is one placement of one closed surface, folded at every rib and seam as deep as the segment's own section; its light is still read segment by segment, and its whole blade keeps its shape in every view. Between 0 and 0.1 the margin's teeth and lobes fade out, and a frond made while the crown establishes is the mature blade drawn smaller, a simplification. Where the leaflets divide again (`pinna_continuation`) it joins their small blades instead, one order down, and the leaflets stay free. Its web closes however short it is, and at full division a leaflet is one sheet that keeps its shape.

- real, share, [0, 0.95], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 32, as invalid input `leaflet join`
- dormant: a card, or `leafletCount` below two, or `rachisLength` zero, or a rosette beside `cauline` leaves
- blend: linear; tuning: `leaflet_join` (how far neighbouring segments of a divided leaf stay joined from the base; at zero each is its own blade), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/rachisWidth`

Metres across a frond's rachis where it leaves the stem (fn-283): each frond whose leaflets string along a rachis hangs it as wood through its leaflet stations, at this width scaled by the frond's size and tapering to its tip. At zero no rachis is drawn.

- real, m, [0, 10], default 0
- read by grow; removed growth path: not read
- checked: Rosette site, rank 26, as invalid input `rachis width`
- dormant: `rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `rachis_width` (metres across a frond's rachis where it leaves the stem; at zero no rachis is drawn), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/leafBases`

Bases of shed fronds the stem keeps below its crown, clothing the trunk. At zero the trunk is bare and the bark is what it always was; any rise carries the crown's own spiral down it.

- real, bases, [0, 256], default 0
- read by grow; removed growth path: not read
- checked: Rosette site, rank 21, as invalid input `leaf bases`
- dormant: `leafBaseLength` zero
- note: Does not need a rosette: bases follow the rosette's spiral rows whether fronds stand or not. A fraction is split by a keyed draw at each stem (fn-277).
- blend: linear; tuning: `leaf_bases` (bases of shed fronds the stem keeps below its crown, clothing the trunk; at zero the trunk is bare), window its bounds (validated bound), steps 4 and 16

### `/canopy/leafBaseLength`

Metres a retained base stands out from the bark. At zero no base is drawn whatever the count says.

- real, m, [0, 10], default 0
- read by grow; removed growth path: not read
- checked: Rosette site, rank 8, as invalid input `leaf base length`
- dormant: `leafBases` zero
- blend: linear; tuning: `leaf_base_length` (metres a retained base stands out from the bark; at zero no base is drawn), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/leafBaseRadius`

How thick a base is where it leaves the bark, as a share of the stem's own radius there. Raising it leaves a broader boot.

- real, share of stem radius, [0, 1], default 0.35
- read by grow; removed growth path: not read
- checked: Rosette site, rank 9, as invalid input `leaf base radius`
- dormant: no leaf base
- blend: linear; tuning: `leaf_base_radius` (how thick a base is where it leaves the bark, as a share of the stem's radius there), window its bounds (validated bound), steps 0.05 and 0.15

### `/canopy/leafBasePitch`

Degrees from the stem's axis a base points: 0 flat against the trunk, 90 square out of it, 180 turned back down.

- real, degrees, [0, 180], default 60
- read by grow; removed growth path: not read
- checked: Rosette site, rank 10, as invalid input `leaf base pitch`
- dormant: no leaf base
- note: Held clear of the axis, by up to 15 degrees, as `leafBaseWidth` packs the bases.
- blend: degrees along the shorter arc; tuning: `leaf_base_pitch` (degrees from the stem's axis a base points: 0 flat against the trunk, 90 square out), window its bounds (validated bound), steps 5 and 15

### `/canopy/leafBaseWeathering`

How far the lowest and oldest base is worn back against the newest, in both its length and its girth. At zero every base stands full down the whole trunk, and any rise wears the foot away.

- real, share, [0, 1], default 0
- read by grow; removed growth path: not read
- checked: Rosette site, rank 11, as invalid input `leaf base weathering`
- dormant: no leaf base
- note: Stops where the base's flat faces would run under the round trunk.
- blend: linear; tuning: `leaf_base_weathering` (how far the lowest and oldest base is worn back against the newest; at zero none is worn), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/stemFibre`

The share of a stem below its crown that is under loose fibre. A tree fern's stem sends roots down its own outside, and a palm's dead leaf leaves the woven fibre of its sheath; either stands loose of the bark and breaks the trunk's outline. At zero the stem sheds all it makes, as a coconut palm does.

- real, share, [0, 1], default 0
- read by grow; removed growth path: not read
- checked: Rosette site, rank 42, as invalid input `stem fibre`
- dormant: `stemFibreLength` zero, or `rosetteFronds` zero
- blend: linear; tuning: `stem_fibre` (how much of the trunk below the crown is under loose fibre; at zero none is kept), window its bounds (validated bound), steps 0.1 and 0.3

### `/canopy/stemFibreLength`

Metres one fibre grows to. A long one hangs straight down by its own weight, a short one lies at the angle it was woven or grew at.

- real, m, [0, 3], default 0.3
- read by grow; removed growth path: not read
- checked: Rosette site, rank 43, as invalid input `stem fibre length`
- dormant: `stemFibre` zero, or `rosetteFronds` zero
- blend: linear; tuning: `stem_fibre_length` (metres the loose fibre on the trunk grows to: short is a woven mat, long hangs straight), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/stemFibreWear`

The share of its fibre a stem has lost by its foot, where it has stood longest. Roots live on and none is lost; a dead leaf's sheath rots and falls.

- real, share, [0, 1], default 0
- read by grow; removed growth path: not read
- checked: Rosette site, rank 44, as invalid input `stem fibre wear`
- dormant: `stemFibre` zero, or `stemFibreLength` zero, or `rosetteFronds` zero
- blend: linear; tuning: `stem_fibre_wear` (how much of the trunk's loose fibre is gone at its foot; at zero none is), window its bounds (validated bound), steps 0.1 and 0.3

### `/canopy/leafBaseWidth`

How broad a retained base is across the trunk, as a share of the cell the crown's spiral gives it on the bark: at 1 every base meets its neighbours edge to edge whatever the count and the trunk's girth, below it the bark shows between them and above it they crowd into each other. At zero the base is the round peg the radius row sizes; as the width rises it turns into its cell by degree, and is all cell once that is half as broad as the peg, at 1 at the latest.

- real, share of the lattice cell, [0, 2], default 0
- read by grow; removed growth path: not read
- checked: Rosette site, rank 12, as invalid input `leaf base width`
- dormant: no leaf base
- note: Drawn narrower where `leafBaseLength` is too short for flat faces that broad to clear the round trunk.
- blend: linear; tuning: `leaf_base_width` (how broad a retained base is across the trunk as a share of the cell the crown's spiral gives it: 1 meets its neighbours edge to edge; at zero the base is a round peg, which turns into its cell as this rises), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/leafBaseFlatness`

How flat-sided a lattice base is drawn: 0 the ellipse through its cell's corners, 1 the cell itself, a diamond with flat faces that meets each neighbour along a straight edge and is cut square at its outer end. At zero the section stays round, and at no width it reads nothing.

- real, share, [0, 1], default 0
- read by grow; removed growth path: not read
- checked: Rosette site, rank 13, as invalid input `leaf base flatness`
- dormant: no leaf base, or `leafBaseWidth` zero
- blend: linear; tuning: `leaf_base_flatness` (how flat-sided a packed base is drawn: 1 the diamond cell with flat faces, cut square at its end; at zero the section stays round), window its bounds (validated bound), steps 0.1 and 0.25

### `/canopy/acanthophylls`

Leaflets at a frond's base borne as spines rather than blades. At zero the frond carries blades all the way down; any rise hardens that many of them.

- real, leaflets, [0, 256], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 22, as invalid input `acanthophylls`
- dormant: `acanthophyllLength` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- note: A fraction is split by a keyed draw at each placement (fn-277).
- blend: linear; tuning: `acanthophylls` (leaflets at a frond's base borne as spines rather than blades; at zero the frond carries blades), window its bounds (validated bound), steps 1 and 4

### `/canopy/acanthophyllLength`

The share of a leaflet's own size a spine is drawn at. At zero no spine is drawn whatever the count says.

- real, share of a leaflet, [0, 1], default 0.35
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 14, as invalid input `acanthophyll length`
- dormant: `acanthophylls` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero)
- blend: linear; tuning: `acanthophyll_length` (the share of a leaflet's own size a spine is drawn at; at zero no spine is drawn), window its bounds (validated bound), steps 0.05 and 0.15

### `/canopy/acanthophyllPitch`

The degrees a spine leaves the rachis, in place of the leaflet's own pitch.

- real, degrees, [0, 90], default 80
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 15, as invalid input `acanthophyll pitch`
- dormant: no spine
- blend: degrees along the shorter arc; tuning: `acanthophyll_pitch` (the degrees a spine leaves the rachis, in place of the leaflet's own pitch), window its bounds (validated bound), steps 3 and 10

### `/canopy/skirtFronds`

Dead fronds a rosette keeps below its living crown, continuing the crown's own spiral down the stem. At zero no frond is kept and the crown ends at its oldest living frond; any rise hangs that many.

- real, fronds, [0, 128], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 19, as invalid input `skirt fronds`
- dormant: `skirtLength` zero, or `rosetteFronds` zero
- note: A fraction is split by a keyed draw at each apex (fn-277).
- blend: linear; tuning: `skirt_fronds` (dead fronds a rosette keeps below its living crown; at zero none is kept), window its bounds (validated bound), steps 2 and 6

### `/canopy/skirtPitch`

Degrees from the axis a dead frond hangs: 0 upright, 90 level, 180 collapsed straight down against the stem. Where its stalk gives way (`skirtWilt`) it leaves the stem at this angle and hangs lower.

- real, degrees, [0, 180], default 140
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 16, as invalid input `skirt pitch`
- dormant: no dead frond
- blend: linear; tuning: `skirt_pitch` (degrees from the axis a dead frond hangs: 90 level, 180 collapsed against the stem), window its bounds (validated bound), steps 5 and 15

### `/canopy/skirtLength`

A dead frond's length as a share of a living one's, rachis and leaflets alike. At zero no dead frond is drawn whatever the count says.

- real, share of a living frond, [0, 1], default 0.8
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 17, as invalid input `skirt length`
- dormant: `skirtFronds` zero, or `rosetteFronds` zero
- blend: linear; tuning: `skirt_length` (a dead frond's length as a share of a living one's; at zero no dead frond is drawn), window its bounds (validated bound), steps 0.05 and 0.15

### `/canopy/skirtWilt`

How fast a dead frond's stalk loses its stiffness: the times it falls to a third or so (1/e) in one life of a living frond. The stalk then bends under what it carries (`frondSag`) more and more, from its tip down to its foot, until it hangs beside the stem. So each dead frond hangs as low as the time since it died has let it. At zero a dead stalk stays as stiff as it was.

- real, per life, [0, 100], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 46, as invalid input `skirt wilt`
- dormant: no dead frond, or `frondSag` zero, or a stalk without a course: no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)
- blend: linear; tuning: `skirt_wilt` (how fast a dead frond's stalk loses its stiffness and sinks against the stem; at zero it never does), window its bounds (validated bound), steps 3 and 10

### `/canopy/frondLife`

The years a living frond lives (fn-270 R5b): a rosette makes its living crown's count over that many years, its fronds aged by their place on the spiral, this year's emerging over its stem's elongation and unfolding by its expansion, the oldest passing into the skirt and out of it as new ones emerge above. At zero the crown makes none and stands as it is all year.

- real, years, [0, 100], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 23, as invalid input `frond life`
- dormant: `rosetteFronds` zero
- blend: linear; tuning: `frond_life` (the years a living frond lives; at zero the crown stands as it is all year), window its bounds (validated bound), steps 3 and 7

### `/canopy/frondEstablishment`

The years a rosette's crown takes to make a mature frond (fn-275 R2, R2a): a frond is made at a share of its size set by the crown's age when it was made, along the logistic course from `frondEarlyShare` to whole over these years, and keeps it for its life; the stem the rosette crowns widens by the same course and waits at the ground until the crown is established. At zero every frond is made whole and the stem rises from its first year.

- real, years, [0, 100], default 0
- read by grow, plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 24, as invalid input `frond establishment`
- dormant: `rosetteFronds` zero
- blend: linear; tuning: `frond_establishment` (the years a crown takes to make a mature frond and its stem to widen before it rises; at zero every frond is made whole and the stem rises from its first year), window its bounds (validated bound), steps 1 and 3

### `/canopy/frondEarlyShare`

The share of a mature frond's size a crown's first frond is made at while it establishes, and of its stem's girth where the stem was first laid (fn-275 R2, R2a).

- real, share of a mature frond, [0, 1], default 0
- read by grow, plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 25, as invalid input `frond early share`
- dormant: `frondEstablishment` zero
- blend: linear; tuning: `frond_early_share` (the share of a mature frond's size a crown's first frond is made at, and of its stem's girth where first laid), window its bounds (validated bound), steps 0.05 and 0.15

### `/canopy/frondVariation`

How far the fronds of a crown differ in vigour, each by one draw from its own key: a strong one is that share longer in all its parts and stands that share steeper, a weak one is shorter and leans further out. At zero every frond is the crown's mean.

- real, share, [0, 0.9], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 35, as invalid input `frond variation`
- dormant: `rosetteFronds` zero
- blend: linear; tuning: `frond_variation` (how far a crown's fronds differ in vigour, and so in length and in lean), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/stemBurial`

How far into the soil a rosette's stem has been drawn, as the roots of a ground fern draw its rhizome: the stem stands that much lower than it grew. A frond of a crown below the soil starts upright and has turned to its lean by the time it is out, so each leaves the ground a little apart from the rest. At zero the stem stands where it grew.

- real, m, [0, 2], default 0
- read by grow, plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 36, as invalid input `stem burial`
- dormant: `rosetteFronds` zero
- blend: linear; tuning: `stem_burial` (how far into the soil a rosette's stem has been drawn), window its bounds (validated bound), steps 0.01 and 0.05

### `/canopy/frondSag`

How far the weight of a frond's blade bends its stalk: the weight times the length squared, over the stalk's stiffness at its foot. The stalk is stiffest there and thins to its tip, so it rises, arches over and hangs at the end, and a frond that leans far bends more than one that stands. It is the same for a large and a small frond of one build. A frond joined into one blade (`leafletJoin`) stays stiff. At zero the stalk holds its arch.

- real, ratio, [0, 50], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 37, as invalid input `frond sag`
- dormant: `rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)
- blend: linear; tuning: `frond_sag` (how far a frond's own weight bends its stalk: it arches over and its tip hangs), window its bounds (validated bound), steps 0.5 and 2

### `/canopy/frondWander`

How unevenly a frond's stalk grows: the most any stretch of it turns to one side, up or down and about itself, in radians over a whole length. Each frond draws its own from its own key, so its stalk winds and its blade shows its top, its edge and its underside. A frond joined into one blade (`leafletJoin`) grows straight. At zero every stalk does.

- real, rad, [0, 10], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 38, as invalid input `frond wander`
- dormant: `rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)
- blend: linear; tuning: `frond_wander` (how unevenly a frond's stalk grows, so that it winds and its blade turns), window its bounds (validated bound), steps 0.3 and 1

### `/canopy/frondTwist`

How far askew the cells of a frond's stalk grow: the most any stretch of it twists about its own length, in radians over a whole length. Cells that run aslant round the stalk twist it as they lengthen. Each frond draws from its own key which way and how far, a stretch at a time, so few twist by the whole of it. The twist bends no stalk by itself; it turns the blade, and with it the side an arch or uneven growth (`frondWander`) bends toward. A frond joined into one blade (`leafletJoin`) grows untwisted. At zero the row adds no twist of its own; uneven growth still turns a stalk.

- real, rad, [0, 10], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 47, as invalid input `frond twist`
- dormant: `rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)
- blend: linear; tuning: `frond_twist` (how far a frond's stalk twists about its own length, so that its blade turns from foot to tip), window its bounds (validated bound), steps 0.3 and 1

### `/canopy/frondUnrolling`

The share of its life a frond spends unrolling. A fern makes its frond rolled up, the tip inmost, and opens it from the foot: what is still rolled is short and its leaflets small, and both grow to their size as they open. So a crown has as many curled young fronds in its middle as it makes in that time. A frond joined into one blade (`leafletJoin`) is made open, and at zero every frond is.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Rosette site, rank 41, as invalid input `frond unrolling`
- dormant: `rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)
- blend: linear; tuning: `frond_unrolling` (how much of its life a young frond is still curled up in the crown's middle), window its bounds (validated bound), steps 0.05 and 0.15

### `/canopy/leafletLoss`

The share of its lowest leaflets a frond has lost by the end of its life. They die singly, the first grown first: a young frond has them all, an old one is brown and gapped toward its foot. Of those that died half still hang withered and half have fallen. A frond joined into one blade (`leafletJoin`) loses none. A dead frond goes on losing them, all alike and faster, until a bare stalk hangs (`skirtFronds`). At zero every leaflet lives as long as its frond and stays on it.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Rosette site, rank 39, as invalid input `leaflet loss`
- dormant: `rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor `cauline` leaves beside the fronds)
- blend: linear; tuning: `leaflet_loss` (the share of its lowest leaflets an old frond has lost, half of them withered and half fallen), window its bounds (validated bound), steps 0.05 and 0.2

### `/canopy/sprayFlatten`

Flattens shoot foliage orientation and placement from 3D radial scatter (0, dormant) into planar, overlapping, forward-imbricated conifer branchlet sprays hugging the lateral shoot plane (1). A shoot of scales or awls forks all round at 0 and flat at 1.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 16, as invalid input `spray flatten`
- dormant: `cauline` zero, or every shoot ends in fronds
- blend: linear; tuning: `canopy_spray_flatten` (flattens shoot foliage from 3D radial scatter into planar, overlapping, forward-imbricated conifer branchlet sprays), window its bounds (validated bound), steps 0.15 and 0.3

### `/canopy/sideBudBreak`

How readily the side buds of a forked shoot open, as the share of them that do. Those near the tip open first, and those on the shoot itself before those on its branches, so with fewer open a shoot is a few long cords with air between them. A bud that opens grows its branch out by degree. Every bud opens at one, and at zero the shoot is a single cord.

- real, share, [0, 1], default 1
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 22, as invalid input `side bud break`
- dormant: `cauline` zero, or every shoot ends in fronds, or broad leaves, or no leaf pressed to its shoot (`scaleAppress` zero), or a card
- note: Leaves too long for a branch of the shoot keep its buds closed at any value.
- blend: linear; tuning: `canopy_side_bud_break` (how readily the side buds of a shoot of scales or awls open, from a single cord at zero to every branch at one), window its bounds (validated bound), steps 0.15 and 0.3

### `/canopy/oppositeLeaves`

Opposite-decussate leaf pairing share along leaf-bearing shoots (0 alternate/spiral, 1 opposite 180-degree pairs rotating 90 degrees at each successive station while conserving modeled optical leaf area); dormant at zero.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 17, as invalid input `opposite leaves`
- dormant: `cauline` zero, or every shoot ends in fronds
- blend: linear; tuning: `opposite_leaves` (how far leaves pair opposite at each station with a quarter-turn decussate twist between stations; dormant at zero), window its bounds (validated bound), steps 0.15 and 0.3

### `/canopy/axillaryFlush`

Expansion of short leafy shoots in the axils of primary leaves.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 18, as invalid input `axillary flush`
- dormant: `cauline` zero, or a crown of fronds
- blend: linear; tuning: `axillary_flush` (how strongly secondary blades expand in each leaf axil), window its bounds (validated bound), steps 0.15 and 0.3

### `/canopy/apicalTuft`

Share of active shoot growth at free leafy tips. Rising values taper fine terminal wood and tuck smaller emerging leaves along the axis.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 19, as invalid input `apical tuft`
- dormant: `cauline` zero, or every shoot ends in fronds
- blend: linear; tuning: `apical_tuft` (how strongly free leafy shoots taper into emerging foliage), window its bounds (validated bound), steps 0.15 and 0.3

### `/canopy/basalShedding`

Fraction of grown height over which shoots shed basal foliage. The lowest fifth is bare. Retention and leaf size rise toward the top of the zone. Zero preserves every station.

- real, share of height, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Canopy site, rank 20, as invalid input `basal shedding`
- dormant: `cauline` zero, or every shoot ends in fronds
- blend: linear; tuning: `basal_shedding` (how far above the soil shoots shed their lower leaves), window its bounds (validated bound), steps 0.05 and 0.15

### `/canopy/caulineStemShare`

Share of foliage retained directly on young stems as lateral twigs recede.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Canopy site, rank 21, as invalid input `cauline stem share`
- dormant: every shoot ends in fronds
- blend: linear; tuning: `cauline_stem_share` (how much foliage grows directly on young stems), window its bounds (validated bound), steps 0.3 and 0.7

### `/canopy/leafSplay`

Outward opening of mature needles while new needles cup the shoot tip.

- real, share, [0, 1], default 0
- read by plan; removed growth path: as the direct build
- checked: Canopy site, rank 2, as invalid input `leaf splay`
- dormant: broad leaves, or `cauline` zero, or every shoot ends in fronds
- blend: linear; tuning: `leaf_splay` (how far mature needles spread from the shoot), window its bounds (validated bound), steps 0.3 and 0.7

### `/canopy/maxInstances`

Hard total budget. Exceeding it returns an error, never partial foliage.

- count (usize), leaves, [1, 18446744073709552000], default 18446744073709552000
- read by plan, expand; removed growth path: `usize::MAX` turns on the sparse validation interval
- checked: Canopy site, rank 13, as invalid input `foliage instance budget`
- note: Exceeding it is an error, never fewer leaves.
- blend: rounded to the nearest; tuning: none: A hard resource cap; exceeding it is an error, never a different tree (crates/telperion-core/src/foliage/placement.rs:88).

## `/element`

### `/element/connectorLength`

Metres of petiole or woody peg below the blade, excluded from unit dimensions. Every element carries one.

- real, m, [0.000001, 1000], default 0.01
- read by plan; removed growth path: as the direct build
- checked: by a named check or not at all (see note)
- dormant: `card`
- note: At most `length` and at least 1e-6, refused by name (`foliage connector length`) in `build_element`; a card carries none.
- blend: linear; tuning: `connector_length` (the metres of stalk below the blade), window [0.000001, 0.0325] (capped: ceiling capped: the generator validates only a floor here (1e-6; its ceiling is the leaf's own length, another row), so there is no validated ceiling to widen to; the ceiling stays at the preset span until the generator authors one), steps 0.005 and 0.01, presets span [0.000001, 0.0325]

### `/element/length`

Blade/needle longitudinal extent, excluding connector, in metres.

- real, m, [0.0001, 1000], default 0.12
- read by plan; removed growth path: as the direct build
- checked: Leaf site, rank 0, as invalid input `leaf length`
- blend: linear; tuning: `leaf_length` (the blade's length in metres, excluding its stalk), window its bounds (validated bound), steps 0.025 and 0.05, presets span [0.0001, 0.171]

### `/element/width`

The greatest width of the blade's outline in metres, across the midrib. A coarse mesh is drawn a little wider, so that it covers what the outline does. Raising it makes every leaf broader.

- real, m, [0.0001, 1000], default 0.06
- read by plan; removed growth path: as the direct build
- checked: Leaf site, rank 1, as invalid input `leaf width`
- blend: linear; tuning: `leaf_width` (the blade's greatest width in metres), window its bounds (validated bound), steps 0.015 and 0.03, presets span [0.0001, 0.11175]

### `/element/widestAt`

Where the blade is widest, as a share of the way from its base to its tip. Raising it carries the widest point toward the tip.

- real, share of the blade, [0.05, 0.95], default 0.42
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 2, as invalid input `leaf widest point`
- dormant: `card`
- blend: linear; tuning: `leaf_widest_at` (where the blade is widest, from its base at nought to its tip at one), window its bounds (validated bound), steps 0.15 and 0.3

### `/element/baseFullness`

How fast the blade fills out above its stalk. Raising it draws the base in, so the leaf reads wedge-shaped rather than rounded.

- real, -, [0.2, 8], default 0.85
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 3, as invalid input `leaf base fullness`
- dormant: `card`
- blend: linear; tuning: `leaf_base_fullness` (how fast the blade fills out above its stalk; higher reads wedge-shaped), window its bounds (validated bound), steps 0.15 and 0.3, presets span [0.2, 1.175]

### `/element/tipSharpness`

How fast the blade narrows toward its point. Raising it draws the tip out into a sharper point.

- real, -, [0.02, 8], default 1.6
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 4, as invalid input `leaf tip sharpness`
- dormant: `card`
- blend: linear; tuning: `leaf_tip_sharpness` (how fast the blade narrows to its point), window its bounds (validated bound), steps 1 and 2

### `/element/cup`

How far the blade's margins lift out of its own plane, as a share of the half-width there. Raising it dishes the leaf more deeply along the midrib.

- real, share of the half-width, [-2, 2], default 0.18
- read by plan; removed growth path: as the direct build
- checked: Leaf site, rank 5, as invalid input `leaf cup`
- dormant: `card`
- blend: linear; tuning: `leaf_cup` (how far the blade's margins lift out of its own plane), window its bounds (validated bound), steps 0.5 and 1

### `/element/marginRoll`

Outer margin curvature. Negative rolls under, positive turns inward above.

- real, share, [-1, 1], default 0
- read by plan; removed growth path: as the direct build
- checked: Leaf site, rank 13, as invalid input `leaf margin roll`
- dormant: `card` or shaft
- blend: linear; tuning: `leaf_margin_roll` (how tightly the outer blade rolls below or above the midrib), window its bounds (validated bound), steps 0.15 and 0.3

### `/element/curl`

How far the blade bends along its length, as a share of its length at the tip. Raising it curls the tip further out of the plane its base stands in.

- real, share of the length, [-2, 2], default 0.12
- read by plan; removed growth path: as the direct build
- checked: Leaf site, rank 6, as invalid input `leaf curl`
- dormant: `card`
- blend: linear; tuning: `leaf_curl` (how far the blade bends along its length), window its bounds (validated bound), steps 0.5 and 1

### `/element/lobeCount`

Lobes along each margin; 0 is an entire margin. The most is what the mask still draws: 16 texels a lobe.

- count (u32), lobes, [0, 64], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: LeafCounts site, rank 0, as invalid input `leaf lobe count`
- dormant: `lobeDepth` zero
- note: Refused above zero on a card.
- blend: rounded down; tuning: `leaf_lobe_count` (lobes along each margin; zero is an entire margin), window its bounds (validated bound), steps 1 and 2

### `/element/lobeDepth`

How far each sinus cuts toward the midrib, 0 to 1, and how deep the gaps between the main veins are where `palmate` spreads them. At zero the blade is whole, whatever the lobe count says; at one the main veins stand as separate rays.

- real, share, [0, 1], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 7, as invalid input `leaf lobe depth`
- dormant: `lobeCount` and `palmate` zero
- blend: linear; tuning: `leaf_lobe_depth` (how far each sinus cuts toward the midrib, and how deep the gaps between the main veins of a palmate leaf are; at zero the blade is whole, at one a palmate leaf is separate rays), window its bounds (validated bound), steps 0.15 and 0.3

### `/element/lobeBluntness`

How blunt the lobes end, the rays of a palmate leaf and the lobes along a midrib alike: 0 pointed, as a red oak's, 1 round, as a white oak's or a fig's.

- real, share, [0, 1], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 15, as invalid input `leaf lobe bluntness`
- dormant: `lobeCount` or `lobeDepth` zero, and `palmate` zero
- blend: linear; tuning: `leaf_lobe_bluntness` (how blunt lobes and rays end, pointed at zero and round at one), window its bounds (validated bound), steps 0.15 and 0.3

### `/element/cordation`

How much of the blade's length lies behind the end of its stalk, in two lobes with a notch between them, as a lime's or a redbud's: its margin went on growing back past the stalk. At zero the blade begins where the stalk ends.

- real, share, [0, 0.3], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 16, as invalid input `leaf cordation`
- dormant: `card` or needle
- blend: linear; tuning: `leaf_cordation` (how far the blade grows back past the end of its stalk, in two lobes with a notch between them; zero is no notch), window its bounds (validated bound), steps 0.03 and 0.06

### `/element/acumination`

How much of the blade's length its tip runs out in a narrow point, as a sacred fig's or a lime's: the tip went on growing after the blade beside it had stopped. It has no teeth. At zero the blade closes as `tipSharpness` says.

- real, share, [0, 0.35], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 17, as invalid input `leaf acumination`
- dormant: `card`, needle or `palmate` one
- blend: linear; tuning: `leaf_acumination` (how much of the blade's length its tip runs out in a narrow point; zero is no such point), window its bounds (validated bound), steps 0.04 and 0.08

### `/element/palmate`

How far the blade is laid out about main veins that leave the stalk together, instead of along one midrib. `mainVeins` counts them and `lobeDepth` cuts between them.

- real, share, [0, 1], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 9, as invalid input `leaf palmate`
- dormant: `card` or needle
- blend: linear; tuning: `leaf_palmate` (from a blade along one midrib to one about main veins that leave the stalk together), window its bounds (validated bound), steps 0.1 and 0.25

### `/element/mainVeins`

The main veins that leave the stalk together, the middle one with them. Between two odd counts the last pair is part grown. They stand closer the more there are.

- real, veins, [1, 11], default 7
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 14, as invalid input `leaf main veins`
- dormant: `palmate` zero
- blend: linear; tuning: `leaf_main_veins` (main veins that leave the stalk of a palmate leaf together), window its bounds (validated bound), steps 1 and 2

### `/element/serrationDepth`

Tooth depth as a fraction of the local margin allowance.

- real, share, [0, 1], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 10, as invalid input `leaf serration depth`
- dormant: `card`, needle or zero `serrationCount`
- blend: linear; tuning: `leaf_serration_depth` (tooth depth as a fraction of the local margin allowance), window its bounds (validated bound), steps 0.1 and 0.25

### `/element/serrationCount`

Teeth along one margin, dormant at zero.

- real, teeth, [0, 96], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 11, as invalid input `leaf serration count`
- dormant: `card`, needle or zero `serrationDepth`
- blend: linear; tuning: `leaf_serration_count` (teeth along one margin, dormant at zero), window its bounds (validated bound), steps 4 and 12

### `/element/sectionRoundness`

Flat blade at 0, four-sided shaft at 1, or its open lower half on a blade of two columns.

- real, share, [0, 1], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 8, as invalid input `leaf section roundness`
- note: Refused above zero on a card; 0.5 or more marks the unit a needle; the renderer shades by it.
- blend: linear; tuning: `leaf_section_roundness` (the blade's section, flat at nought and a needle at one), window its bounds (validated bound), steps 0.15 and 0.3

### `/element/scaleAppress`

Morphs a free blade or needle into a broad-based, keeled, forward-appressed imbricate conifer scale or awl (0 dormant, 0.5 keeled awl, 1 tightly appressed overlapping scale with zero bare petiole gap). A shoot whose leaves close on it forks, fully from 0.25, where they are short enough to clothe a branch of it and its side buds open (`sideBudBreak`).

- real, share, [0, 1], default 0
- read by plan, draw; removed growth path: as the direct build
- checked: Leaf site, rank 12, as invalid input `leaf scale appression`
- dormant: `card`
- blend: linear; tuning: `leaf_scale_appress` (morphs a free blade or needle into a broad-based, keeled, forward-appressed conifer scale or awl, whose shoot forks), window its bounds (validated bound), steps 0.15 and 0.3

### `/element/axialSegments`

Sections along the blade. More sections smooth the carrier's curvature and increase the number of triangles per leaf.

- count (u32), sections, [2, 64], default 5
- read by plan; removed growth path: as the direct build
- checked: LeafCounts site, rank 1, as invalid input `leaf segments`
- dormant: `card`
- note: The leaf's mask cuts the lobes. The mesh follows them too, a tenth deep at most, with more than twice `lobeCount` sections. They fade as `sectionRoundness` rises to a half.
- blend: rounded up; tuning: `leaf_axial_segments` (sections the blade is built from along its length), window its bounds (validated bound), steps 8 and 16, presets span [2, 58]

### `/element/crossSegments`

How many columns the blade is built from across its width. Raising it draws the section and the margins more smoothly, at more triangles per leaf. On a round needle two columns draw an open half shaft, its two sides and the keel below them; four or more close it all the way round.

- count (u32), columns, [2, 64], default 2
- read by plan; removed growth path: as the direct build
- checked: LeafCounts site, rank 2, as invalid input `leaf segments`
- dormant: `card`
- note: Rounded up to an even count. Rolled margins subdivide these intervals equally to reach at least 16 columns.
- blend: rounded to the nearest; tuning: `leaf_cross_segments` (columns the blade is built from across its width), window its bounds (validated bound), steps 1 and 2, presets span [2, 5]

### `/element/card`

A flat two-triangle card in place of the modelled blade: no outline, no cup or curl, no sections and no connector.

- switch, switch, [0, 1], default 0
- read by plan; removed growth path: as the direct build
- checked: by a named check or not at all (see note)
- note: Lobes and roundness are refused on a card. A walk from a card to a leaf is a leaf.
- blend: with the rows it is coupled to; tuning: none: Boolean, not a numeric scalar.

## `/material`

### `/material/fruitRed`

Linear red reflectance of ripe skin.

- real, reflectance, [0, 1], default 0.55
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 115, as invalid input `fruit red`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/fruitGreen`

Linear green reflectance of ripe skin.

- real, reflectance, [0, 1], default 0.06
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 116, as invalid input `fruit green`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/fruitBlue`

Linear blue reflectance of ripe skin.

- real, reflectance, [0, 1], default 0.02
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 117, as invalid input `fruit blue`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/fruitRoughness`

Ripe cuticle roughness from glossy to matte.

- real, share, [0, 1], default 0.45
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 118, as invalid input `fruit roughness`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/barkRed`

The bark's own colour, a linear reflectance per channel, not a display (sRGB) value; every colour row is on this one scale (see the reference's header). Shipped barks run 0.017 (the beech's blue) to 0.78 (the birch's white). Raising a channel pushes mature bark toward that colour.

- real, reflectance, [0, 1], default 0.147
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 73, as invalid input `bark red`
- blend: linear; tuning: `material_bark_red` (the red in the bark's own colour), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/barkGreen`

The green channel of `bark_red`.

- real, reflectance, [0, 1], default 0.105
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 74, as invalid input `bark green`
- blend: linear; tuning: `material_bark_green` (the green in the bark's own colour), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/barkBlue`

The blue channel of `bark_red`.

- real, reflectance, [0, 1], default 0.068
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 75, as invalid input `bark blue`
- blend: linear; tuning: `material_bark_blue` (the blue in the bark's own colour), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/barkRoughness`

How diffuse the bark is: 0 is a mirror, 1 is chalk.

- real, -, [0, 1], default 0.8
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 76, as invalid input `bark roughness`
- blend: linear; tuning: `material_bark_roughness` (how diffuse the bark is; nought is a mirror and one is chalk), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/shootRed`

The young wood's own colour, a linear reflectance per channel on the bark's scale, before its bark has formed. Wood thinner than `shoot_radius` takes it, and gives it up to the bark colour on a smoothstep of its radius by twice that; zero means no wood is young.

- real, reflectance, [0, 1], default 0.147
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 77, as invalid input `young shoot red`
- dormant: `shootRadius` zero
- blend: linear; tuning: `material_shoot_red` (the red in young wood's colour, before its bark has formed), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/shootGreen`

The green channel of `shoot_red`.

- real, reflectance, [0, 1], default 0.105
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 78, as invalid input `young shoot green`
- dormant: `shootRadius` zero
- blend: linear; tuning: `material_shoot_green` (the green in young wood's colour, before its bark has formed), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/shootBlue`

The blue channel of `shoot_red`.

- real, reflectance, [0, 1], default 0.068
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 79, as invalid input `young shoot blue`
- dormant: `shootRadius` zero
- blend: linear; tuning: `material_shoot_blue` (the blue in young wood's colour, before its bark has formed), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/shootRadius`

Metres. The radius below which wood is young.

- real, m, [0, 2], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 80, as invalid input `young shoot radius`
- blend: linear; tuning: `material_shoot_radius` (the metres of radius below which wood counts as young), window its bounds (validated bound), steps 0.015 and 0.03

### `/material/matureRed`

The old bark's own colour, the one thick or lower-bole wood takes. Wood takes it over the bark colour on a smoothstep of its radius from `mature_radius` to that plus `mature_span`, and yields it back to the upper bark colour over height from `upper_bark_height` to that plus `upper_bark_span`.

- real, reflectance, [0, 1], default 0.147
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 95, as invalid input `bark mature red`
- dormant: `matureRadius` and `upperBarkHeight` both zero
- blend: linear; tuning: `material_mature_red` (the red in the old bark's colour, the one thick wood grows into), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/matureGreen`

The green channel of `mature_red`.

- real, reflectance, [0, 1], default 0.105
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 96, as invalid input `bark mature green`
- dormant: `matureRadius` and `upperBarkHeight` both zero
- blend: linear; tuning: `material_mature_green` (the green in the old bark's colour, the one thick wood grows into), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/matureBlue`

The blue channel of `mature_red`.

- real, reflectance, [0, 1], default 0.068
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 97, as invalid input `bark mature blue`
- dormant: `matureRadius` and `upperBarkHeight` both zero
- blend: linear; tuning: `material_mature_blue` (the blue in the old bark's colour, the one thick wood grows into), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/matureFurrowStrength`

The furrow strength old bark takes in place of `furrow_strength`, over the same radius and height range as its colour: how deep it fissures.

- real, -, [0, 1], default 1
- read by plan, expand, draw; removed growth path: as the direct build
- checked: Material site, rank 98, as invalid input `bark mature furrow strength`
- dormant: `matureRadius` and `upperBarkHeight` both zero, or `ridgeScale` zero
- blend: linear; tuning: `material_mature_furrow_strength` (the width and depth of old bark's furrows, which thick wood grows into), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/matureRadius`

Metres. The radius at which bark starts to turn old; zero leaves radius-based maturation off.

- real, m, [0, 2], default 0
- read by plan, expand, draw; removed growth path: as the direct build
- checked: Material site, rank 99, as invalid input `bark mature radius`
- blend: linear; tuning: `material_mature_radius` (the metres of radius at which bark starts to turn old; zero disables radius-based maturation), window its bounds (validated bound), steps 0.015 and 0.03

### `/material/matureSpan`

Metres. How much further the radius grows before the bark is wholly old; zero turns it at once.

- real, m, [0, 2], default 0
- read by plan, expand, draw; removed growth path: as the direct build
- checked: Material site, rank 100, as invalid input `bark mature span`
- dormant: `matureRadius` zero
- blend: linear; tuning: `material_mature_span` (the metres more of radius over which bark turns wholly old), window its bounds (validated bound), steps 0.015 and 0.03

### `/material/upperBarkHeight`

Metres. The height above the tree's foot where lower-bole mature bark starts giving way to upper bark (`bark` colour and `furrowStrength`); zero disables height-graded bark maturation.

- real, m, [0, 100], default 0
- read by plan, expand, draw; removed growth path: as the direct build
- checked: Material site, rank 111, as invalid input `upper bark height`
- blend: linear; tuning: `material_upper_bark_height` (the metres above the foot where lower-bole mature bark starts giving way to upper bark; zero leaves bark maturation radius-only), window its bounds (validated bound), steps 0.5 and 1

### `/material/upperBarkSpan`

Metres. How much higher along the trunk mature bark fades out over before wood takes the upper bark wholly; zero turns it at once.

- real, m, [0, 100], default 0
- read by plan, expand, draw; removed growth path: as the direct build
- checked: Material site, rank 112, as invalid input `upper bark span`
- dormant: `upperBarkHeight` zero
- blend: linear; tuning: `material_upper_bark_span` (the metres above upperBarkHeight over which lower-bole mature bark fades out into upper bark), window its bounds (validated bound), steps 0.5 and 1

### `/material/leafFrontRed`

The colour of a leaf's upper face, a linear reflectance per channel, not a display (sRGB) value. A dark broadleaf face is a few hundredths (the beech 0.021/0.016/0.007, the oak 0.021/0.048/0.021); shipped faces run 0.007 to 0.19. Raising a channel pushes the sunlit face toward it.

- real, reflectance, [0, 1], default 0.068
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 81, as invalid input `leaf front red`
- blend: linear; tuning: `material_leaf_front_red` (the red in the colour of a leaf's upper face), window its bounds (validated bound), steps 0.02 and 0.04, presets span [0, 0.141]

### `/material/leafFrontGreen`

The green channel of `leaf_front_red`.

- real, reflectance, [0, 1], default 0.195
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 82, as invalid input `leaf front green`
- blend: linear; tuning: `material_leaf_front_green` (the green in the colour of a leaf's upper face), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/leafFrontBlue`

The blue channel of `leaf_front_red`.

- real, reflectance, [0, 1], default 0.036
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 83, as invalid input `leaf front blue`
- blend: linear; tuning: `material_leaf_front_blue` (the blue in the colour of a leaf's upper face), window its bounds (validated bound), steps 0.015 and 0.03, presets span [0, 0.082]

### `/material/leafBackRed`

The colour of a leaf's underside, a linear reflectance per channel on the upper face's scale (shipped: 0.011 to 0.28), shown wherever the eye sees the back of a blade. Raising a channel pushes that face toward it.

- real, reflectance, [0, 1], default 0.105
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 84, as invalid input `leaf back red`
- blend: linear; tuning: `material_leaf_back_red` (the red in the colour of a leaf's underside), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/leafBackGreen`

The green channel of `leaf_back_red`.

- real, reflectance, [0, 1], default 0.24
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 85, as invalid input `leaf back green`
- blend: linear; tuning: `material_leaf_back_green` (the green in the colour of a leaf's underside), window its bounds (validated bound), steps 0.025 and 0.05, presets span [0.1525, 0.3225]

### `/material/leafBackBlue`

The blue channel of `leaf_back_red`.

- real, reflectance, [0, 1], default 0.07
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 86, as invalid input `leaf back blue`
- blend: linear; tuning: `material_leaf_back_blue` (the blue in the colour of a leaf's underside), window its bounds (validated bound), steps 0.025 and 0.05, presets span [0.03, 0.19]

### `/material/leafDeadRed`

The colour a leaf turns as it dies, a linear reflectance per channel on the leaf faces' scale, both faces alike: the dead fronds a rosette keeps below its living crown, and a leaf colouring in autumn before it falls (fn-270 R5c), which a tree drawn within its year moves toward. Raising a channel pushes either toward it.

- real, reflectance, [0, 1], default 0.3
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 87, as invalid input `leaf dead red`
- dormant: no dead frond (`canopy.skirtFronds` zero) and no leaf that falls
- blend: linear; tuning: `material_leaf_dead_red` (the red in the colour a leaf turns as it dies), window its bounds (validated bound), steps 0.05 and 0.1

### `/material/leafDeadGreen`

The green channel of `leaf_dead_red`.

- real, reflectance, [0, 1], default 0.25
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 88, as invalid input `leaf dead green`
- dormant: no dead frond (`canopy.skirtFronds` zero) and no leaf that falls
- blend: linear; tuning: `material_leaf_dead_green` (the green in the colour a leaf turns as it dies), window its bounds (validated bound), steps 0.05 and 0.1

### `/material/leafDeadBlue`

The blue channel of `leaf_dead_red`.

- real, reflectance, [0, 1], default 0.18
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 89, as invalid input `leaf dead blue`
- dormant: no dead frond (`canopy.skirtFronds` zero) and no leaf that falls
- blend: linear; tuning: `material_leaf_dead_blue` (the blue in the colour a leaf turns as it dies), window its bounds (validated bound), steps 0.05 and 0.1

### `/material/bloomFrontRed`

The colour of a petal's upper face, a linear albedo per channel, the same quantity as the leaf faces' and not a display (sRGB) value (fn-216, fn-234): the flowers' own, drawn by the leaf shader, and the colour the petal passes when lit from behind. A white petal is about 0.8 a channel and a gold one about 0.85/0.65/0.1.

- real, reflectance, [0, 1], default 0.82
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 101, as invalid input `bloom front red`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomFrontGreen`

The green channel of `bloom_front_red`.

- real, reflectance, [0, 1], default 0.8
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 102, as invalid input `bloom front green`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomFrontBlue`

The blue channel of `bloom_front_red`.

- real, reflectance, [0, 1], default 0.74
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 103, as invalid input `bloom front blue`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomBackRed`

The colour of a petal's underside, a linear albedo per channel as `bloom_front_red` is (fn-216): the flowers' own, drawn by the leaf shader.

- real, reflectance, [0, 1], default 0.72
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 104, as invalid input `bloom back red`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomBackGreen`

The green channel of `bloom_back_red`.

- real, reflectance, [0, 1], default 0.72
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 105, as invalid input `bloom back green`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomBackBlue`

The blue channel of `bloom_back_red`.

- real, reflectance, [0, 1], default 0.64
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 106, as invalid input `bloom back blue`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomEyeRed`

A floret's eye: the colour its petals turn toward at their base, a linear reflectance on the petals' scale, and the stamens' colour.

- real, reflectance, [0, 1], default 0.12
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 107, as invalid input `bloom eye red`
- dormant: no flowering, or `bloomEyeShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomEyeGreen`

The green channel of `bloom_eye_red`.

- real, reflectance, [0, 1], default 0.1
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 108, as invalid input `bloom eye green`
- dormant: no flowering, or `bloomEyeShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomEyeBlue`

The blue channel of `bloom_eye_red`.

- real, reflectance, [0, 1], default 0.02
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 109, as invalid input `bloom eye blue`
- dormant: no flowering, or `bloomEyeShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/bloomEyeShare`

How far up each petal from its base the eye reaches, as a share of the petal's length. Zero is no eye: the petal and its stamens are the petal's colour.

- real, share of the petal, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 110, as invalid input `bloom eye share`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/stalkRed`

The colour of a flower's stalk, and of the stalk several flowers share, a linear reflectance per channel on the petals' scale. A fruit hangs from the same stalk, so it keeps the colour.

- real, reflectance, [0, 1], default 0.24
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 131, as invalid input `stalk red`
- dormant: no flowering, or `stalkShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/stalkGreen`

The green channel of `stalk_red`.

- real, reflectance, [0, 1], default 0.27
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 132, as invalid input `stalk green`
- dormant: no flowering, or `stalkShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/stalkBlue`

The blue channel of `stalk_red`.

- real, reflectance, [0, 1], default 0.09
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 133, as invalid input `stalk blue`
- dormant: no flowering, or `stalkShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/cupRed`

The colour of the cup a stalk widens to under its flower, the calyx, a linear reflectance per channel as `stalk_red` is.

- real, reflectance, [0, 1], default 0.26
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 134, as invalid input `cup red`
- dormant: no flowering, or `stalkShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/cupGreen`

The green channel of `cup_red`.

- real, reflectance, [0, 1], default 0.07
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 135, as invalid input `cup green`
- dormant: no flowering, or `stalkShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/cupBlue`

The blue channel of `cup_red`.

- real, reflectance, [0, 1], default 0.05
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 136, as invalid input `cup blue`
- dormant: no flowering, or `stalkShare` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/stalkShare`

How far a flower's stalk and its cup have turned from young wood's colour (`shoot_red`) to their own. At zero both are the shoot's.

- real, share, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 137, as invalid input `stalk share`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/material/leafFormVariation`

Individual differences in blade expansion and folding during growth.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 113, as invalid input `leaf form variation`
- blend: linear; tuning: `material_leaf_form_variation` (how unevenly neighbouring blades expand, curve and fold as they grow), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/leafChromaVariation`

Pigment variation with leaf maturation and exposure to open sky.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 114, as invalid input `leaf chroma variation`
- blend: linear; tuning: `material_leaf_chroma_variation` (how strongly leaf age and exposure alter chlorophyll density and warmth), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/hueRangeLow`

The hue offsets one leaf may take, as a fraction of the colour circle.

- real, -, [-0.5, 0.5], default -0.03
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 90, as invalid input `leaf hue range low`
- note: Refused above `hueRangeHigh` (`leaf hue range`).
- blend: linear; tuning: `material_hue_range_low` (the lowest hue offset one leaf may take, as a share of the colour circle), window [-0.5, 0] (validated bound), steps 0.0025 and 0.005, presets span [-0.035, -0.015]

### `/material/hueRangeHigh`

The upper end of the hue offsets `hue_range_low` opens.

- real, -, [-0.5, 0.5], default 0.03
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 91, as invalid input `leaf hue range high`
- note: Refused below `hueRangeLow` (`leaf hue range`).
- blend: linear; tuning: `material_hue_range_high` (the highest hue offset one leaf may take, as a share of the colour circle), window [0, 0.5] (validated bound), steps 0.0025 and 0.005, presets span [0.015, 0.035]

### `/material/brightnessRangeLow`

The brightness offsets one leaf may take, about no change at all.

- real, -, [-1, 1], default -0.12
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 92, as invalid input `leaf brightness range low`
- note: Refused above `brightnessRangeHigh` (`leaf brightness range`).
- blend: linear; tuning: `material_brightness_range_low` (the lowest brightness offset one leaf may take), window [-1, 0] (validated bound), steps 0.015 and 0.03, presets span [-0.175, -0.075]

### `/material/brightnessRangeHigh`

The upper end of the brightness offsets `brightness_range_low` opens.

- real, -, [-1, 1], default 0.12
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 93, as invalid input `leaf brightness range high`
- note: Refused below `brightnessRangeLow` (`leaf brightness range`).
- blend: linear; tuning: `material_brightness_range_high` (the highest brightness offset one leaf may take), window [0, 1] (validated bound), steps 0.015 and 0.03, presets span [0.075, 0.175]

### `/material/interiorDarkening`

How far a leaf deep inside the crown is darkened towards a shaded mass.

- real, -, [0, 1], default 0.5
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 94, as invalid input `leaf interior darkening`
- blend: linear; tuning: `material_interior_darkening` (how far a leaf deep inside the crown is darkened toward a shaded mass), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/ridgeScale`

Circumferential ridge spacing in metres; zero disables relief.

- real, m, [0, 1], default 0
- read by plan, expand, draw; removed growth path: as the direct build
- checked: Material site, rank 62, as invalid input `bark ridge scale`
- blend: linear; tuning: `material_ridge_scale` (the metres between the bark's circumferential ridges; zero leaves no relief), window its bounds (validated bound), steps 0.02 and 0.04, presets span [0, 0.12]

### `/material/plateScale`

Axial scale control in metres; spacing is bounded to 1.5–2 ridge widths. Larger ratios lengthen and deepen furrows; zero omits breaks.

- real, m, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 63, as invalid input `bark plate scale`
- dormant: `ridgeScale` zero
- blend: linear; tuning: `material_plate_scale` (the axial scale of the bark's plates, in metres; larger lengthens and deepens the furrows), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/furrowStrength`

Furrow width and depth together; zero leaves tightly packed scales.

- real, -, [0, 1], default 1
- read by plan, expand, draw; removed growth path: as the direct build
- checked: Material site, rank 64, as invalid input `bark furrow strength`
- dormant: `ridgeScale` zero
- blend: linear; tuning: `material_furrow_strength` (the width and depth of the bark's furrows together; at zero no furrow is cut at all, and any rise starts them), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/roughnessDetail`

Roughness variation about the base value, clamped to 0..1.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 65, as invalid input `bark roughness detail`
- blend: linear; tuning: `material_roughness_detail` (how far roughness varies about the bark's base value), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/veinScale`

Secondary vein pairs per blade, continuously interpolated.

- real, -, [0, 32], default 8
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 66, as invalid input `leaf vein scale`
- blend: linear; tuning: `material_vein_scale` (secondary vein pairs per blade), window its bounds (validated bound), steps 0.5 and 1, presets span [5, 9]

### `/material/veinContrast`

How far the veins are lightened and the blade between them darkened. Raising it makes the venation read more sharply.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 67, as invalid input `leaf vein contrast`
- blend: linear; tuning: `material_vein_contrast` (how far the veins are lightened against the blade between them), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/transmissionStrength`

How brightly a backlit leaf glows with the light that came through it. Raising it lifts that glow.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 68, as invalid input `leaf transmission strength`
- blend: linear; tuning: `material_transmission_strength` (how brightly a backlit leaf glows with the light that came through it), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/transmissionRed`

Linear transmission tint, in 0..1 per channel.

- real, reflectance, [0, 1], default 0.3
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 69, as invalid input `leaf transmission red`
- dormant: `transmissionStrength` zero
- blend: linear; tuning: `material_transmission_red` (the red in the tint of the light that comes through a leaf), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/transmissionGreen`

The green channel of `transmission_red`.

- real, reflectance, [0, 1], default 0.6
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 70, as invalid input `leaf transmission green`
- dormant: `transmissionStrength` zero
- blend: linear; tuning: `material_transmission_green` (the green in the tint of the light that comes through a leaf), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/transmissionBlue`

The blue channel of `transmission_red`.

- real, reflectance, [0, 1], default 0.1
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 71, as invalid input `leaf transmission blue`
- dormant: `transmissionStrength` zero
- blend: linear; tuning: `material_transmission_blue` (the blue in the tint of the light that comes through a leaf), window its bounds (validated bound), steps 0.01 and 0.02, presets span [0.055, 0.115]

### `/material/thickness`

Optical thickness: attenuation is exp(-thickness).

- real, -, [0, 8], default 1
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 72, as invalid input `leaf thickness`
- dormant: `transmissionStrength` zero
- blend: linear; tuning: `material_thickness` (the blade's optical thickness; what comes through falls off with it), window its bounds (validated bound), steps 1 and 2

### `/material/fissureRed`

The tint carried by the floors of the bark's furrows, as an offset per channel, and how far it is laid over the bark colour there.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 0, as invalid input `bark fissure red`
- dormant: `fissureStrength` zero
- blend: linear; tuning: `material_fissure_red` (the red in the tint carried by the floors of the bark's furrows), window its bounds (validated bound), steps 0.25 and 0.5

### `/material/fissureGreen`

The green channel of `fissure_red`.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 1, as invalid input `bark fissure green`
- dormant: `fissureStrength` zero
- blend: linear; tuning: `material_fissure_green` (the green in the tint carried by the floors of the bark's furrows), window its bounds (validated bound), steps 0.25 and 0.5

### `/material/fissureBlue`

The blue channel of `fissure_red`.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 2, as invalid input `bark fissure blue`
- dormant: `fissureStrength` zero
- blend: linear; tuning: `material_fissure_blue` (the blue in the tint carried by the floors of the bark's furrows), window its bounds (validated bound), steps 0.25 and 0.5

### `/material/fissureStrength`

How far `fissure_red`'s tint is laid over the bark colour in the furrows.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 3, as invalid input `bark fissure strength`
- blend: linear; tuning: `material_fissure_strength` (how far the furrow tint is laid over the bark colour; at zero the furrow tint is not laid on at all, and any rise starts it), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/crestRed`

The tint carried by the crests of the bark's ridges, as an offset per channel, and how far it is laid over the bark colour there.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 4, as invalid input `bark crest red`
- dormant: `crestStrength` zero
- blend: linear; tuning: `material_crest_red` (the red in the tint carried by the crests of the bark's ridges), window its bounds (validated bound), steps 0.025 and 0.05, presets span [-0.05, 0.15]

### `/material/crestGreen`

The green channel of `crest_red`.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 5, as invalid input `bark crest green`
- dormant: `crestStrength` zero
- blend: linear; tuning: `material_crest_green` (the green in the tint carried by the crests of the bark's ridges), window its bounds (validated bound), steps 0.025 and 0.05, presets span [-0.05, 0.15]

### `/material/crestBlue`

The blue channel of `crest_red`.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 6, as invalid input `bark crest blue`
- dormant: `crestStrength` zero
- blend: linear; tuning: `material_crest_blue` (the blue in the tint carried by the crests of the bark's ridges), window its bounds (validated bound), steps 0.025 and 0.05, presets span [-0.05, 0.15]

### `/material/crestStrength`

How far `crest_red`'s tint is laid over the bark colour on the crests.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 7, as invalid input `bark crest strength`
- blend: linear; tuning: `material_crest_strength` (how far the crest tint is laid over the bark colour; at zero the crest tint is not laid on at all, and any rise starts it), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/barkMottleScale`

The size of the blotches in the bark's mottling, and how far they lighten and darken its colour. A scale of zero leaves none.

- real, -, [0, 8], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 8, as invalid input `bark mottle scale`
- dormant: `barkMottleStrength` zero
- blend: linear; tuning: `material_bark_mottle_scale` (the size of the blotches in the bark's mottling; zero leaves none), window its bounds (validated bound), steps 1 and 2

### `/material/barkMottleStrength`

How far the blotches `bark_mottle_scale` sizes lighten and darken the bark.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 9, as invalid input `bark mottle strength`
- dormant: `barkMottleScale` zero
- blend: linear; tuning: `material_bark_mottle_strength` (how far that mottling lightens and darkens the bark), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/cavityStrength`

How far the hollows of the bark - furrow floors and the sockets where a limb joins - are darkened. Raising it sinks them deeper.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 10, as invalid input `bark cavity strength`
- blend: linear; tuning: `material_cavity_strength` (how far the bark's hollows and the sockets at a fork are darkened), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/bladeMottleScale`

The size of the blotches in a leaf's mottling, and how far they vary its colour. A scale of zero leaves none.

- real, -, [0, 32], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 11, as invalid input `leaf blade mottle scale`
- dormant: `bladeMottleStrength` zero
- blend: linear; tuning: `material_blade_mottle_scale` (the size of the blotches in a leaf's mottling; zero leaves none), window its bounds (validated bound), steps 2 and 4, presets span [0, 12]

### `/material/bladeMottleStrength`

How far the blotches `blade_mottle_scale` sizes vary a leaf's colour.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 12, as invalid input `leaf blade mottle strength`
- dormant: `bladeMottleScale` zero
- blend: linear; tuning: `material_blade_mottle_strength` (how far that mottling varies the blade's colour), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/marginWidth`

How wide a band along the leaf's edge takes the margin colour, as a share of the leaf set in leaf space, and what that colour is as an offset per channel. Raising the width broadens the rim around every leaf; a leaf under a pixel takes the band's area share.

- real, -, [0, 0.5], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 13, as invalid input `leaf margin width`
- blend: linear; tuning: `material_margin_width` (how wide a band along the leaf's edge takes the margin tint), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/marginRed`

The margin colour's red channel, as an offset; `margin_width` sets its band.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 14, as invalid input `leaf margin red`
- dormant: `marginWidth` zero
- blend: linear; tuning: `material_margin_red` (the red in the tint along a leaf's edge), window its bounds (validated bound), steps 0.01 and 0.02, presets span [-0.015, 0.045]

### `/material/marginGreen`

The margin colour's green channel, as an offset; `margin_width` sets its band.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 15, as invalid input `leaf margin green`
- dormant: `marginWidth` zero
- blend: linear; tuning: `material_margin_green` (the green in the tint along a leaf's edge), window its bounds (validated bound), steps 0.015 and 0.03, presets span [-0.025, 0.075]

### `/material/marginBlue`

The margin colour's blue channel, as an offset; `margin_width` sets its band.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 16, as invalid input `leaf margin blue`
- dormant: `marginWidth` zero
- blend: linear; tuning: `material_margin_blue` (the blue in the tint along a leaf's edge), window its bounds (validated bound), steps 0.0025 and 0.005, presets span [-0.005, 0.015]

### `/material/cuticleGloss`

How tight the highlight on a leaf's upper face is. Raising it draws the glint into a smaller, glossier spot.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 17, as invalid input `leaf cuticle gloss`
- blend: linear; tuning: `material_cuticle_gloss` (how tight the highlight on a leaf's upper face is), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/leafBackPubescence`

Density of the felted hairs on a leaf's lower epidermis.

- real, share, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 126, as invalid input `leaf back pubescence`
- blend: linear; tuning: `material_leaf_back_pubescence` (how strongly fine hairs silver the underside), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/skyOcclusionStrength`

How much of the sky is withheld from bark and leaves the deeper they sit in the crown. Raising it darkens the crown's interior.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 18, as invalid input `sky occlusion strength`
- blend: linear; tuning: `material_sky_occlusion_strength` (how much of the sky is withheld from bark and leaves deep in the crown), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/plateCellScale`

Circumferential size of one bark plate in metres, before girth scales it. Zero leaves the field the ridges it has always been.

- real, m, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 19, as invalid input `bark plate cell scale`
- dormant: `ridgeScale` zero
- blend: linear; tuning: `material_plate_cell_scale` (the metres across one bark plate, before girth scales it; at zero the bark has no plates at all, and any rise switches plates on), window its bounds (validated bound), steps 0.02 and 0.04, presets span [0, 0.126]

### `/material/plateStretch`

How much longer a plate runs than it is wide: nought is as long as it is wide, one is twice as long. The furrows between the plates are spaced by it along the wood, on bark that peels and bark that does not. On bark without ridges it still spaces the fine texture.

- real, -, [0, 16], default 3.44
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 20, as invalid input `bark plate stretch`
- blend: linear; tuning: `material_plate_stretch` (how much longer a plate runs than it is wide), window its bounds (validated bound), steps 2.5 and 5

### `/material/plateDome`

How far a plate's face rises from its own edge towards its middle. At zero a plate's face lies flat, and any rise starts the doming.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 21, as invalid input `bark plate dome`
- dormant: `plateCellScale` or `ridgeScale` zero
- blend: linear; tuning: `material_plate_dome` (how far a plate's face rises from its edge toward its middle; at zero a plate's face lies flat, and any rise starts the doming), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/plateEdgeLift`

How far a plate's rim stands off the furrow it borders: the scale that lifts rather than the plate that sits flat. At zero a plate's rim lies flush with its furrow, and any rise starts the lift.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 22, as invalid input `bark plate edge lift`
- dormant: `plateCellScale` or `ridgeScale` zero
- blend: linear; tuning: `material_plate_edge_lift` (how far a plate's rim stands off the furrow it borders; at zero a plate's rim lies flush with its furrow, and any rise starts the lift), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/plateFurrowWidth`

How wide the flat floor of a furrow is cut, as a fraction of a plate's own width, so a bigger plate carries a wider furrow off one row. Zero leaves the hairline the network has always cut between two faces.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 23, as invalid input `bark plate furrow width`
- dormant: `plateCellScale` or `ridgeScale` zero
- blend: linear; tuning: `material_plate_furrow_width` (how wide the flat floor of a furrow is cut, as a share of a plate's width), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/plateEdgeShape`

Blend from rounded plate edges to narrow chipped scales; independent of lichen/lenticel/peel.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 24, as invalid input `bark plate edge shape`
- blend: linear; tuning: `material_plate_edge_shape` (the blend from rounded plate edges to narrow chipped scales; at zero every plate edge is rounded, and any rise starts the chipping), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/plateIdentity`

How much of its own a plate keeps: how proud it stands, how it leans, and the value and cast it holds against its neighbours. At zero every plate stands and reads exactly like its neighbours, and any rise starts the difference.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 25, as invalid input `bark plate identity`
- dormant: `plateCellScale` or `ridgeScale` zero
- blend: linear; tuning: `material_plate_identity` (how much of its own a plate keeps against its neighbours; at zero every plate stands and reads exactly like its neighbours, and any rise starts the difference), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/weatheringStrength`

How far a weathered face is greyed and tinted against a fresh furrow. At zero no face is weathered at all, and any rise starts the greying.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 26, as invalid input `bark weathering strength`
- blend: linear; tuning: `material_weathering_strength` (how far a weathered face is greyed against a fresh furrow; at zero no face is weathered at all, and any rise starts the greying), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/weatheringRed`

The tint a weathered face takes, as an offset per channel; how far it is laid on is `weathering_strength` above.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 27, as invalid input `bark weathering red`
- dormant: `weatheringStrength` zero
- blend: linear; tuning: `material_weathering_red` (the red in the tint a weathered face takes), window its bounds (validated bound), steps 0.005 and 0.01, presets span [-0.01125, 0.03375]

### `/material/weatheringGreen`

The green channel of `weathering_red`.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 28, as invalid input `bark weathering green`
- dormant: `weatheringStrength` zero
- blend: linear; tuning: `material_weathering_green` (the green in the tint a weathered face takes), window its bounds (validated bound), steps 0.01 and 0.02, presets span [-0.0175, 0.0525]

### `/material/weatheringBlue`

The blue channel of `weathering_red`.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 29, as invalid input `bark weathering blue`
- dormant: `weatheringStrength` zero
- blend: linear; tuning: `material_weathering_blue` (the blue in the tint a weathered face takes), window its bounds (validated bound), steps 0.01 and 0.02, presets span [-0.014875, 0.044625]

### `/material/orientationStrength`

How far the side away from the sun and the foot of the trunk take a colour of their own - what damp growth would look like, not what it is. At zero the shaded side and the foot take no colour of their own, and any rise starts it.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 30, as invalid input `bark orientation strength`
- blend: linear; tuning: `material_orientation_strength` (how far the shaded side and the foot of the trunk take a colour of their own; at zero the shaded side and the foot take no colour of their own, and any rise starts it), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/orientationRed`

The tint that damp side takes, as an offset per channel; how far it is laid on is `orientation_strength` above.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 31, as invalid input `bark orientation red`
- dormant: `orientationStrength` zero
- blend: linear; tuning: `material_orientation_red` (the red in the tint the shaded side and the foot of the trunk take), window its bounds (validated bound), steps 0.02 and 0.04, presets span [-0.093, 0.031]

### `/material/orientationGreen`

The green channel of `orientation_red`.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 32, as invalid input `bark orientation green`
- dormant: `orientationStrength` zero
- blend: linear; tuning: `material_orientation_green` (the green in the tint the shaded side and the foot of the trunk take), window its bounds (validated bound), steps 0.01 and 0.02, presets span [-0.013, 0.039]

### `/material/orientationBlue`

The blue channel of `orientation_red`.

- real, offset, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 33, as invalid input `bark orientation blue`
- dormant: `orientationStrength` zero
- blend: linear; tuning: `material_orientation_blue` (the blue in the tint the shaded side and the foot of the trunk take), window its bounds (validated bound), steps 0.05 and 0.1, presets span [-0.23025, 0.07675]

### `/material/directionalOcclusion`

How far a furrow floor is darkened by its own crest standing between it and the sun. Zero leaves the sun on both sides of every furrow alike.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 34, as invalid input `bark directional occlusion`
- blend: linear; tuning: `material_directional_occlusion` (how far a furrow floor is darkened by its own crest; at zero the sun falls on both sides of every furrow alike, and any rise starts the shading), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/depthStrength`

How far the relief is given depth beyond the shaded normal. At zero the relief is given no depth beyond that normal, and any rise starts it.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 35, as invalid input `bark depth strength`
- blend: linear; tuning: `material_depth_strength` (how far the bark's relief is given depth beyond the shaded normal; at zero the relief is given no depth beyond the shaded normal, and any rise starts it), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/canopyNormal`

How far a leaf is lit as part of its crown rather than as a lone card: its lighting normal bends from the blade's toward the crown's outward direction at its placement, so the sunward shell of the mass is lit whichever way its blades turn. Zero lights the blade alone.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 36, as invalid input `leaf canopy normal`
- blend: linear; tuning: `material_canopy_normal` (how far a leaf is lit as part of its crown rather than as a lone card), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/lightWrap`

How far the leaf's sunlight wraps past the terminator, as a fraction of a right angle's cosine; a face square to the sun takes what it always took. Zero is the plain cosine.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 37, as invalid input `leaf light wrap`
- blend: linear; tuning: `material_light_wrap` (how far a leaf's sunlight wraps past the terminator), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/diffuseTransmission`

The share of the blade's transmission that leaves it diffusely, as a thin leaf's does, rather than on the forward lobe toward the sun; the diffuse share also carries the sky through the blade. Zero is the lobe.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 38, as invalid input `leaf diffuse transmission`
- blend: linear; tuning: `material_diffuse_transmission` (the share of what comes through a blade that leaves it diffusely), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/leafSheen`

The cuticle's reflectance of the sky at normal incidence, rising to the whole sky at grazing by Schlick's Fresnel; zero reflects no sky.

- real, -, [0, 0.5], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 39, as invalid input `leaf sheen`
- blend: linear; tuning: `material_leaf_sheen` (what the leaf's cuticle reflects of the sky head-on), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/crownShade`

How strongly volumetric canopy sky occlusion darkens sheltered leaves - the sky over them, behind them and in their sheen - falling back to crown-radius attenuation on synthetic crowns without volumetric `sky_visibility`. Zero sees the sky through the mass.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 40, as invalid input `leaf crown shade`
- blend: linear; tuning: `material_crown_shade` (how strongly canopy sky occlusion darkens sheltered leaves), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/lichenScale`

Smooth bark's lichen: the size in metres of the cells its patches are scattered over. Zero leaves no patch anywhere.

- real, m, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 41, as invalid input `bark lichen scale`
- dormant: `lichenStrength` zero
- blend: linear; tuning: `material_lichen_scale` (the metres across the cells lichen patches are scattered over), window its bounds (validated bound), steps 0.01 and 0.02, presets span [0, 0.06]

### `/material/lichenCoverage`

The share of those cells that hold a patch.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 42, as invalid input `bark lichen coverage`
- dormant: `lichenStrength` or `lichenScale` zero
- blend: linear; tuning: `material_lichen_coverage` (the share of those cells that hold a patch), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/lichenRed`

A patch's own colour, a linear reflectance like the bark's.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 43, as invalid input `bark lichen red`
- dormant: `lichenStrength` or `lichenScale` zero
- blend: linear; tuning: `material_lichen_red` (the red in a lichen patch's own colour), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/lichenGreen`

The green channel of `lichen_red`.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 44, as invalid input `bark lichen green`
- dormant: `lichenStrength` or `lichenScale` zero
- blend: linear; tuning: `material_lichen_green` (the green in a lichen patch's own colour), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/lichenBlue`

The blue channel of `lichen_red`.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 45, as invalid input `bark lichen blue`
- dormant: `lichenStrength` or `lichenScale` zero
- blend: linear; tuning: `material_lichen_blue` (the blue in a lichen patch's own colour), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/lichenStrength`

How far a patch covers the bark with that colour.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 46, as invalid input `bark lichen strength`
- dormant: `lichenScale` zero
- note: Above zero, with `lichenScale`, it compiles the smooth-bark wood pipeline (`telperion-render` `wood.rs`).
- blend: linear; tuning: `material_lichen_strength` (how far a patch covers the bark with its colour), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/barkMoss`

How readily moss grows on this bark where the plant lives: 0 is none (a dry, sunny site, or bark that sheds), 0.5 a light green foot, 1 a thick cover (a damp, shaded site). A family that does not state it has 0.5. Moss keeps to the lower trunk and thickens on its shaded side, on upward faces and in the valleys between roots.

- real, -, [0, 1], default 0.5
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 138, as invalid input `bark moss`
- dormant: `barkRoughness` zero
- blend: linear; tuning: `material_bark_moss` (how readily moss grows on this bark where the plant lives), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/lenticelDensity`

Rows of lenticel dashes per metre along the wood.

- real, -, [0, 400], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 47, as invalid input `bark lenticel density`
- dormant: `lenticelStrength` or `lenticelLength` zero
- blend: linear; tuning: `material_lenticel_density` (rows of lenticel dashes per metre along the wood), window its bounds (validated bound), steps 5 and 10, presets span [0, 27]

### `/material/lenticelLength`

The longest dash across the wood, in metres; the shortest is under half.

- real, m, [0, 0.5], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 48, as invalid input `bark lenticel length`
- dormant: `lenticelStrength` zero
- blend: linear; tuning: `material_lenticel_length` (the longest lenticel dash across the wood, in metres), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/lenticelStrength`

How far a dash shows: its tint, and the shallow groove it cuts.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 49, as invalid input `bark lenticel strength`
- dormant: `lenticelLength` zero
- note: Above zero, with `lenticelLength`, it compiles the smooth-bark wood pipeline (`telperion-render` `wood.rs`).
- blend: linear; tuning: `material_lenticel_strength` (how far a lenticel dash shows), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/lenticelTint`

A dash's value against the bark it marks: -1 is black, 0 no change.

- real, -, [-1, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 50, as invalid input `bark lenticel tint`
- dormant: `lenticelStrength` or `lenticelLength` zero
- blend: linear; tuning: `material_lenticel_tint` (a lenticel dash's value against the bark it marks), window its bounds (validated bound), steps 0.25 and 0.5

### `/material/peelCurl`

How far the plate network's strips curl away: they stretch across the wood into bands, lift at their lower edge, and this share of them has peeled off to show the inner bark. What `bark_shedding` sheds takes the strips' place, as paper that lifts by this much; at zero the skin is not papery and it comes off in flakes.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 51, as invalid input `bark peel curl`
- dormant: `ridgeScale` zero
- note: Above zero it compiles the smooth-bark wood pipeline (`telperion-render` `wood.rs`).
- blend: linear; tuning: `material_peel_curl` (the share of the bark's strips that have peeled away; at zero no strip has peeled at all, and any rise switches the peel on), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/peelRed`

The inner bark a peeled strip leaves showing, a linear reflectance like the bark's.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 52, as invalid input `bark peel red`
- dormant: `peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero
- blend: linear; tuning: `material_peel_red` (the red in the inner bark a peeled strip shows), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/peelGreen`

The green channel of `peel_red`.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 53, as invalid input `bark peel green`
- dormant: `peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero
- blend: linear; tuning: `material_peel_green` (the green in the inner bark a peeled strip shows), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/peelBlue`

The blue channel of `peel_red`.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 54, as invalid input `bark peel blue`
- dormant: `peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero
- blend: linear; tuning: `material_peel_blue` (the blue in the inner bark a peeled strip shows), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/innerBarkRed`

Linear red reflectance of exposed inner periderm/cork tissue along deep unweathered fissure walls and fresh cross-cracks.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 127, as invalid input `inner bark red`
- dormant: `innerBarkExposure` zero
- blend: linear; tuning: `material_inner_bark_red` (the red in the inner periderm exposed along deep fissure walls), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/innerBarkGreen`

Linear green reflectance of exposed inner periderm/cork tissue.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 128, as invalid input `inner bark green`
- dormant: `innerBarkExposure` zero
- blend: linear; tuning: `material_inner_bark_green` (the green in the inner periderm exposed along deep fissure walls), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/innerBarkBlue`

Linear blue reflectance of exposed inner periderm/cork tissue.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 129, as invalid input `inner bark blue`
- dormant: `innerBarkExposure` zero
- blend: linear; tuning: `material_inner_bark_blue` (the blue in the inner periderm exposed along deep fissure walls), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/innerBarkExposure`

How strongly deep unweathered fissure walls and fresh cross-cracks expose inner periderm/cork tissue; zero leaves inner stratification dormant.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 130, as invalid input `inner bark exposure`
- blend: linear; tuning: `material_inner_bark_exposure` (how strongly deep fissure walls reveal inner periderm tissue), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/barkFibre`

The share of the outer bark that is sheets of long phloem fibre. Such bark tears along the grain as the stem swells and comes off in long flat strips that lift at an edge, where bark without it breaks into plates. It tears less the more the bark is a thin papery skin, with lenticels or peeling curls: that has no fibrous layer under it.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 139, as invalid input `bark fibre`
- dormant: `ridgeScale` zero, or bark that is all lenticels (`lenticelStrength`) or papery peel (`peelCurl`)
- blend: linear; tuning: `material_bark_fibre` (the share of long fibres in the outer bark, which tears it into strips), window its bounds (validated bound), steps 0.2 and 0.4

### `/material/barkShedding`

How readily the outer bark lets go where the stem has stretched it and it has aged. It comes off in whole flakes, each in a year of its own, and the older a bare patch is, the darker it is. A skin that curls (`peel_curl`) is shed as paper. Where furrows cut bark that sheds and does not curl, their walls show the thin layers the flakes come from.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 119, as invalid input `bark shedding`
- dormant: `ridgeScale` or `plateCellScale` zero, or wood too thin for plates
- blend: linear; tuning: `material_bark_shedding` (how readily the outer bark lets go, in flakes of different years), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/peelEarlyRed`

Red reflectance of exposed bark during early oxidation.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 120, as invalid input `bark peel early red`
- dormant: `barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates
- blend: linear; tuning: `material_peel_early_red` (red reflectance of exposed bark during early oxidation), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/peelEarlyGreen`

Green reflectance of exposed bark during early oxidation.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 121, as invalid input `bark peel early green`
- dormant: `barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates
- blend: linear; tuning: `material_peel_early_green` (green reflectance of exposed bark during early oxidation), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/peelEarlyBlue`

Blue reflectance of exposed bark during early oxidation.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 122, as invalid input `bark peel early blue`
- dormant: `barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates
- blend: linear; tuning: `material_peel_early_blue` (blue reflectance of exposed bark during early oxidation), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/peelLateRed`

Red reflectance of exposed bark during late oxidation.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 123, as invalid input `bark peel late red`
- dormant: `barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates
- blend: linear; tuning: `material_peel_late_red` (red reflectance of exposed bark during late oxidation), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/peelLateGreen`

Green reflectance of exposed bark during late oxidation.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 124, as invalid input `bark peel late green`
- dormant: `barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates
- blend: linear; tuning: `material_peel_late_green` (green reflectance of exposed bark during late oxidation), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/peelLateBlue`

Blue reflectance of exposed bark during late oxidation.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 125, as invalid input `bark peel late blue`
- dormant: `barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates
- blend: linear; tuning: `material_peel_late_blue` (blue reflectance of exposed bark during late oxidation), window its bounds (validated bound), steps 0.1 and 0.2

### `/material/lobeShade`

How much of the sky and of what passes through the blade a leaf loses to the leaves of its own lobe standing over it, read from the crown's own placements rather than from one smooth ellipsoid: a lobe's face is lit and what hangs under it falls into its shade. Zero sees none of it.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 55, as invalid input `leaf lobe shade`
- blend: linear; tuning: `material_lobe_shade` (how much a leaf loses to the leaves of its own lobe standing over it), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/barkReflectance`

What the bark mirrors of the sun at normal incidence, the foot of its one highlight by Schlick's Fresnel: 0.04 is a dielectric. What the highlight mirrors is taken from the diffuse; zero mirrors none.

- real, -, [0, 1], default 0.04
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 56, as invalid input `bark reflectance`
- blend: linear; tuning: `material_bark_reflectance` (what the bark mirrors of the sun head-on), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/leafReflectance`

The same for the cuticle on the blade's front face; the highlight's width follows `cuticle_gloss`.

- real, -, [0, 1], default 0.04
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 57, as invalid input `leaf reflectance`
- blend: linear; tuning: `material_leaf_reflectance` (what a leaf's cuticle mirrors of the sun head-on), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/barkGrainScale`

A grain below the relief: the size in metres of its cells. Zero leaves the bark smooth between the relief's features.

- real, m, [0, 0.05], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 58, as invalid input `bark grain scale`
- dormant: `barkGrainStrength` zero
- blend: linear; tuning: `material_bark_grain_scale` (the metres across the cells of the grain below the bark's relief), window its bounds (validated bound), steps 0.0005 and 0.001, presets span [0, 0.003]

### `/material/barkGrainStrength`

How far the grain varies the bark's colour and tilts its normal.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 59, as invalid input `bark grain strength`
- dormant: `barkGrainScale` zero
- blend: linear; tuning: `material_bark_grain_strength` (how far that grain varies the bark's colour and tilts its normal), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/bladeGrainScale`

The blade's cell grain, in cells per blade length; zero is none.

- real, -, [0, 256], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 60, as invalid input `leaf blade grain scale`
- dormant: `bladeGrainStrength` zero
- blend: linear; tuning: `material_blade_grain_scale` (the blade's cell grain, in cells per blade length), window its bounds (validated bound), steps 20 and 40, presets span [0, 135]

### `/material/bladeGrainStrength`

How far that grain varies the blade's colour and tilts its normal.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 61, as invalid input `leaf blade grain strength`
- dormant: `bladeGrainScale` zero
- blend: linear; tuning: `material_blade_grain_strength` (how far that grain varies the blade's colour and tilts its normal), window its bounds (validated bound), steps 0.15 and 0.3

### `/material/sapwoodRed`

The living outer wood where a saw went through it, freshly cut.

- real, reflectance, [0, 1], default 0.64
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 140, as invalid input `sapwood red`
- dormant: no cut
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/sapwoodGreen`

The green channel of `sapwood_red`.

- real, reflectance, [0, 1], default 0.43
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 141, as invalid input `sapwood green`
- dormant: no cut
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/sapwoodBlue`

The blue channel of `sapwood_red`.

- real, reflectance, [0, 1], default 0.265
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 142, as invalid input `sapwood blue`
- dormant: no cut
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/heartwoodRed`

The dead inner wood, inside the sapwood the tree kept alive when it was cut. A species that forms no coloured heart has the sapwood's colour here.

- real, reflectance, [0, 1], default 0.64
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 143, as invalid input `heartwood red`
- dormant: no cut, or all of it sapwood
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/heartwoodGreen`

The green channel of `heartwood_red`.

- real, reflectance, [0, 1], default 0.43
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 144, as invalid input `heartwood green`
- dormant: no cut, or all of it sapwood
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/heartwoodBlue`

The blue channel of `heartwood_red`.

- real, reflectance, [0, 1], default 0.265
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 145, as invalid input `heartwood blue`
- dormant: no cut, or all of it sapwood
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/latewoodDarkness`

How much darker the wood a year ends with is than the rest of its ring. At zero the rings do not show.

- real, -, [0, 1], default 0.3
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 146, as invalid input `latewood darkness`
- dormant: no cut
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/latewoodShare`

The share of each ring that is latewood.

- real, share, [0, 1], default 0.2
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 147, as invalid input `latewood share`
- dormant: no cut, or `latewoodDarkness` zero
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/ringPores`

How far the wide vessels stand together where each ring begins: 0 in diffuse-porous wood and conifers, 1 in ring-porous wood.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 148, as invalid input `ring pores`
- dormant: no cut
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/woodRays`

How plainly the rays show as pale lines from pith to bark.

- real, -, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 149, as invalid input `wood rays`
- dormant: no cut
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/pithRadius`

The pith's radius.

- real, m, [0, 0.05], default 0.002
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 150, as invalid input `pith radius`
- dormant: no cut
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/bastRed`

The living inner bark, which rings the wood on a fresh cut.

- real, reflectance, [0, 1], default 0.15
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 151, as invalid input `bast red`
- dormant: no cut, or `cutBarkShare` zero
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/bastGreen`

The green channel of `bast_red`.

- real, reflectance, [0, 1], default 0.065
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 152, as invalid input `bast green`
- dormant: no cut, or `cutBarkShare` zero
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/bastBlue`

The blue channel of `bast_red`.

- real, reflectance, [0, 1], default 0.03
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 153, as invalid input `bast blue`
- dormant: no cut, or `cutBarkShare` zero
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

### `/material/cutBarkShare`

The bark's share of the radius on a cut.

- real, share, [0, 0.5], default 0.05
- read by draw; removed growth path: as the direct build
- checked: Material site, rank 154, as invalid input `cut bark share`
- dormant: no cut
- blend: linear; tuning: none: Shows only where a limb was cut; fitted beside photographs of real cuts, not by a tuning still.

## `/bloom`

### `/bloom/flowering`

Propensity for a leafy shoot to flower. Enabled age overrides take precedence.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Bloom site, rank 29, as invalid input `bloom flowering`
- dormant: enabled flowering ages, or neither shoots nor fronds
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/axillaryShare`

How strongly flower buds develop in distal leaf axils instead of at shoot tips. A crown of fronds has no other place for them.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 30, as invalid input `bloom axillary share`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/oldWoodFlowering`

Surviving buds on aging wood that can initiate flowers.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Bloom site, rank 21, as invalid input `old wood flowering`
- dormant: no surviving buds
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/lateralFlowering`

Propensity for an unspent side bud on young wood to open as a flower cluster, as a cherry flowers along last summer's shoots.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Bloom site, rank 36, as invalid input `lateral flowering`
- dormant: no surviving buds
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/fruitSet`

Propensity for a floret to retain its ovary after flowering.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 22, as invalid input `fruit set`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/ovaryExpansion`

Radial ovary expansion in petal lengths.

- real, petal lengths, [0, 12], default 1
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 23, as invalid input `ovary expansion`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/axialExpansion`

Axial growth relative to radial ovary expansion.

- real, ratio, [0.25, 4], default 1
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 24, as invalid input `axial expansion`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/ovaryElongation`

How much longer a fruit grows between its two ends once it is as wide as it gets, in its own half widths: a pod's length. The ends keep their shape and the sides between them run on.

- real, half widths, [0, 80], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 52, as invalid input `ovary elongation`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/ovaryFlattening`

How much less a fruit grows through its thickness than across, as a share: at zero it is round, at 0.9 a flat pod or an elm's seed.

- real, share, [0, 0.98], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 45, as invalid input `ovary flattening`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/wing`

How far the margin of a fruit's wall grows out into a thin wing, in the fruit's own half widths. Zero grows none.

- real, half widths, [0, 20], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 46, as invalid input `wing`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/wingAt`

Where round the fruit its wing grows most: 0 at the tip as an ash's, 90 at both sides, 180 at the stalk.

- real, degrees, [0, 180], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 47, as invalid input `wing at`
- dormant: no fruit set, or `wing` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/wingSpread`

How far round the fruit its wing reaches from there: a small share is a blade, one goes all the way round as an elm's.

- real, share, [0.1, 1], default 0.4
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 48, as invalid input `wing spread`
- dormant: no fruit set, or `wing` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/wingAsymmetry`

How much less the wing grows on one side of the fruit than on the other: at one, on one side alone.

- real, share, [0, 1], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 49, as invalid input `wing asymmetry`
- dormant: no fruit set, or `wing` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/carpels`

Parts an ovary grows in: at two each makes a fruit of its own, joined at the stalk as a maple's keys. The fraction is the second one's size.

- real, parts, [1, 2], default 1
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 50, as invalid input `carpels`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/carpelSpread`

The degrees between an ovary's two parts: at zero they stand side by side, at 180 they point away from each other.

- real, degrees, [0, 180], default 90
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 51, as invalid input `carpel spread`
- dormant: no fruit set, or `carpels` one
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/fruitRipening`

How long a fruit takes to ripen once its flower fades, as a share of the time to the next year's flower: a cherry's 0.15, an apple's 0.4.

- real, share of the year, [0.05, 0.95], default 0.5
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 41, as invalid input `fruit ripening`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/fruitHang`

How long a ripe fruit hangs, as a share of the same time. It begins to go halfway, and is gone when the next year's flower opens.

- real, share of the year, [0.04, 0.95], default 0.3
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 42, as invalid input `fruit hang`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/displayPhase`

Annual phase at whole ages, from midwinter through summer at 0.5.

- real, share, [0, 1], default 0.5
- read by grow; removed growth path: as the direct build
- checked: Bloom site, rank 31, as invalid input `displayPhase`
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/budburst`

Annual phase when expanding leaves emerge from their buds.

- real, share, [0.12, 0.38], default 0.26
- read by grow; removed growth path: as the direct build
- checked: Bloom site, rank 32, as invalid input `budburst`
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/senescence`

Annual onset of chlorophyll breakdown.

- real, share, [0.5, 0.8], default 0.63
- read by grow; removed growth path: as the direct build
- checked: Bloom site, rank 33, as invalid input `senescence`
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/senescenceDuration`

Years from first autumn colour to complete leaf fall.

- real, share, [0.04, 0.2], default 0.2
- read by grow; removed growth path: as the direct build
- checked: Bloom site, rank 34, as invalid input `senescenceDuration`
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/anthocyanin`

Propensity for exposed leaves to accumulate red autumn pigment.

- real, share, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Bloom site, rank 35, as invalid input `anthocyanin`
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/seasonAdvance`

Advance from the display phase around the annual cycle.

- real, years, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Bloom site, rank 25, as invalid input `season advance`
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/florets`

Florets on one inflorescence. The fractional part is the last floret's size, so a walk across counts grows one in by degree.

- real, florets, [1, ∞], default 1
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 0, as invalid input `bloom florets`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/rachis`

Metres of the inflorescence's axis the florets stand along: zero is a cluster at the node, a few centimetres a raceme or catkin. A Mexican fan palm's grows to 3.6 m and a California fan palm's to 5 m.

- real, m, [0, 5], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 1, as invalid input `bloom rachis`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/peduncle`

How much of the axis is bare before its first stalk, as a share: a date palm's fruit hangs clear of the crown at the end of it.

- real, share of the axis, [0, 0.95], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 43, as invalid input `bloom peduncle`
- dormant: no flowering, or `rachis` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/axilDelay`

How old a frond is when the cluster in its axil may flower, as a share of a frond's life; it opens in the next flowering window. The share may pass 1: below it the clusters stand among the living fronds, above it below them, as a royal palm's do.

- real, share of a frond's life, [0, 3], default 0.4
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 44, as invalid input `bloom axil delay`
- dormant: no flowering, or `axillaryShare` or `rosetteFronds` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/droop`

How the axis turns from the bud's side as it grows: 1 hangs straight down, -1 stands up as a candle, 0 holds the side.

- real, share, [-1, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 2, as invalid input `bloom droop`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/pedicel`

Metres of stalk between the axis and each floret: a Mexican fan palm's longest side stalk is 1.8 m.

- real, m, [0, 2], default 0.01
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 3, as invalid input `bloom pedicel`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/pedicelWidth`

A stalk's thickness in metres. Under the flower it widens to three times this, the cup its petals stand on.

- real, m, [0.00001, 0.02], default 0.0004
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 37, as invalid input `bloom pedicel width`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/pedicelVariation`

How much shorter than `pedicel` the shortest stalk of a cluster may grow, as a share: each takes its own length between the two.

- real, share, [0, 0.9], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 38, as invalid input `bloom pedicel variation`
- dormant: no flowering, or `pedicel` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/spread`

The degrees a floret's stalk leaves the axis: small packs a spike, ninety spreads a raceme, more fans a cluster back.

- real, degrees, [0, 180], default 60
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 4, as invalid input `bloom spread`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/spreadVariation`

How far each stalk of a cluster takes an angle of its own. At zero all leave at `spread`, as the spokes of a wheel. At one they fill the cone inside it, the first to open outermost, and lean apart until their petals stand clear of one another.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 39, as invalid input `bloom spread variation`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/stalkBranching`

How readily a side stalk of a flower cluster forks into smaller stalks before it flowers: a bud of little vigour grows from its stronger neighbour's stalk instead of from the axis, as in rowan, elder and mango. The cluster keeps its number of flowers; those on one stalk draw together.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 40, as invalid input `bloom stalk branching`
- dormant: no flowering, or `pedicel` or `spread` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/taper`

How much smaller the floret at the axis's tip is than the one at its base, as a share.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 5, as invalid input `bloom taper`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/petals`

Petals on a floret, turned evenly about it by the count. The fractional part is the last petal's size (host decision 4), so a walk across counts changes a flower by degree.

- real, petals, [1, 12], default 5
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 6, as invalid input `bloom petals`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/open`

The degrees a petal opens from the floret's axis: a bud near zero, an open blossom near ninety.

- real, degrees, [0, 180], default 70
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 7, as invalid input `bloom open`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/petalLength`

A petal's length in metres.

- real, m, [0.0001, 1], default 0.012
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 8, as invalid input `bloom petal length`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/petalWidth`

A petal's greatest width in metres.

- real, m, [0.0001, 1], default 0.009
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 9, as invalid input `bloom petal width`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/petalWidest`

Where a petal is widest, as a share from its base to its tip.

- real, share of the petal, [0.05, 0.95], default 0.6
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 10, as invalid input `bloom petal widest point`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/petalCup`

How far a petal's margins lift out of its plane, as a share of its half-width: a cupped blossom.

- real, share of the half-width, [-2, 2], default 0.2
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 11, as invalid input `bloom petal cup`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/petalCurl`

How far a petal bends along its length, as a share of its length at the tip: positive turns the tip out, away from the floret's axis, so a narrow-opened floret flares into a horn's mouth.

- real, share of the length, [-2, 2], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 16, as invalid input `bloom petal curl`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/petalNotch`

Depth of the central cleft between two rounded petal shoulders. At zero the petal ends in its original point.

- real, share of the petal length, [0, 0.5], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 20, as invalid input `bloom petal notch`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/corollaFusion`

Share of petal length whose margins grow together into a tube.

- real, share, [0, 1], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 26, as invalid input `bloom corolla fusion`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/bilateralSymmetry`

How strongly upper lobes stand upright and lower lobes spread.

- real, share, [0, 1], default 0
- read by plan, expand; removed growth path: as the direct build
- checked: Bloom site, rank 27, as invalid input `bloom bilateral symmetry`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/lowerLipScale`

Relative growth of the lower lip, weighted by bilateral symmetry.

- real, share, [-0.5, 1.5], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 28, as invalid input `bloom lower lip scale`
- dormant: no flowering, or bilateral symmetry zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/stamens`

Stamens in a floret, a ring of filaments standing up inside its petals. The fractional part is the last stamen's size, so a walk across counts grows one in by degree; zero is none.

- real, stamens, [0, 64], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 17, as invalid input `bloom stamens`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/stamenLength`

A stamen's length in metres, from the floret's centre.

- real, m, [0.0001, 0.1], default 0.008
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 18, as invalid input `bloom stamen length`
- dormant: no flowering, or `stamens` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/stamenWidth`

A stamen's width in metres.

- real, m, [0.00001, 0.05], default 0.0004
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 19, as invalid input `bloom stamen width`
- dormant: no flowering, or `stamens` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/petalody`

The share of a flower's stamens that have grown into petals, as in the double flowers of gardens. They leave the stamens' ring and stand in rings of their own inside the first petals, each smaller and more upright than the one round it.

- real, share of the stamens, [0, 1], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 53, as invalid input `bloom petalody`
- dormant: no flowering, or `stamens` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/axisGrowth`

Share of its fruit's length a flower's inner petals stand along, in one spiral up its axis. At nought they all stand in one place. A cone's fruit is its thin core. Its radius is `petalLength` times `ovaryExpansion`: more than about half of `stamenLength`, and the core hides the scales.

- real, share of the fruit's length, [0, 1], default 0
- read by plan; removed growth path: as the direct build
- checked: Bloom site, rank 54, as invalid input `bloom axis growth`
- dormant: no fruit set, or `stamens` or `petalody` zero
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/persistence`

How long a flower's inner petals stay: up to one, for that share of the fruit's time, growing with it as a cone's scales do. They are then as large as `stamenLength` and `stamenWidth` say. Past one, the fruit itself stays that many years: it stands on the limbs' ends, for twigs are shed, on all of them from two years on.

- real, years, [0, 30], default 0
- read by plan, grow, expand; removed growth path: as the direct build
- checked: Bloom site, rank 55, as invalid input `bloom persistence`
- dormant: no fruit set
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/scatter`

How far a floret's size varies from one to the next, as a share.

- real, share, [0, 1], default 0.1
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 12, as invalid input `bloom scatter`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/opens`

Where in the year the flowering window opens, as a share of the year from its start.

- real, share of the year, [0, 1], default 0.45
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 13, as invalid input `bloom opens`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/lasts`

How long the window lasts, as a share of the year. A floret grows in and shrinks out inside it; zero flowers never.

- real, share of the year, [0, 1], default 0.1
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 14, as invalid input `bloom lasts`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

### `/bloom/stagger`

The share of the window the florets' openings are spread over: zero opens every floret at once.

- real, share of the window, [0, 1], default 0.5
- read by expand; removed growth path: as the direct build
- checked: Bloom site, rank 15, as invalid input `bloom stagger`
- dormant: no flowering
- blend: linear; tuning: none: Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its flowers (fn-216).

## `/supernatural`

### `/supernatural/enabled`

Whether the legendary traits act. Off, the group reads as none: the scale is one, the reflectances zero and every override leaves its natural row as it is.

- switch, switch, [0, 1], default 0
- read by grow, plan, expand, draw; removed growth path: as the direct build
- checked: by a named check or not at all (see note)
- dormant: every other `/supernatural` row unset or at its natural value
- note: A walk interpolates what each side applies, so a family that switches the group on ramps up from its natural rows.
- blend: with the rows it is coupled to; tuning: none: Boolean, not a numeric scalar.

### `/supernatural/scale`

How many times its natural size the tree is drawn: every position and length of the grown wood, after the engine grew it at its natural size, so its topology is the natural tree's. Leaves and flowers keep their own size; the leaves keep their spacing along the wood. One is the natural tree.

- real, times the natural size, [0.1, 100], default 1
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 0, as invalid value `scale`
- dormant: `enabled` off
- note: Checked while dormant too. Applied once, to the converted tree, before the whole-tree folds; the device scales the wood it draws by the same value.
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/backReflectance`

What a leaf's underside mirrors at normal incidence, as a metal does: the sun's glint and the sky's sheen off the back of the blade, tinted by the back tint, taken from the face's diffuse. Zero mirrors nothing and leaves the back as the natural leaf's.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 1, as invalid input `back reflectance`
- dormant: `enabled` off
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/backRed`

The colour the underside mirrors in, a linear reflectance per channel: a metal's reflection is its colour. Silver is near white.

- real, reflectance, [0, 1], default 1
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 2, as invalid input `back tint red`
- dormant: `enabled` off, or `backReflectance` zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/backGreen`

The green channel of `back_red`.

- real, reflectance, [0, 1], default 1
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 3, as invalid input `back tint green`
- dormant: `enabled` off, or `backReflectance` zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/backBlue`

The blue channel of `back_red`.

- real, reflectance, [0, 1], default 1
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 4, as invalid input `back tint blue`
- dormant: `enabled` off, or `backReflectance` zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/marginReflectance`

What a leaf's margin band mirrors at normal incidence, on either face, tinted by the margin's colour: a metallic rim, taken from the band's diffuse. Zero mirrors nothing.

- real, reflectance, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 5, as invalid input `margin reflectance`
- dormant: `enabled` off, or `/material/marginWidth` zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/roughness`

How rough the back and the margin are as mirrors: low is a sharp glint, high a broad sheen.

- real, -, [0, 1], default 0.3
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 6, as invalid input `reflection roughness`
- dormant: `enabled` off, or both reflectances zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

## `/supernatural/light`

### `/supernatural/light/red`

Red emission.

- real, linear, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 0, as invalid input `red`
- dormant: group off, no flowers or emission zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/green`

Green emission.

- real, linear, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 1, as invalid input `green`
- dormant: group off, no flowers or emission zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/blue`

Blue emission.

- real, linear, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 2, as invalid input `blue`
- dormant: group off, no flowers or emission zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/strength`

Peak floret radiance.

- real, radiance, [0, 32], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 3, as invalid input `strength`
- dormant: group off, no flowers or emission zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/reach`

Irradiance at the centre of the bloom.

- real, gain, [0, 8], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 4, as invalid input `reach`
- dormant: group off, no flowers or emission zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/haze`

Airlight along a full diameter.

- real, gain, [0, 2], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 5, as invalid input `haze`
- dormant: group off, no flowers or emission zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/period`

Seconds per cycle, zero for steady light.

- real, seconds, [0, 86400], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 6, as invalid input `period`
- dormant: group off, no flowers or emission zero, period or depth zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/phase`

Cycle offset.

- real, turns, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 7, as invalid input `phase`
- dormant: group off, no flowers or emission zero, period or depth zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/depth`

Fraction lost at minimum.

- real, share, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 8, as invalid input `depth`
- dormant: group off, no flowers or emission zero, period or depth zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/shape`

Sharpness of the raised cosine.

- real, exponent increment, [0, 4], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 9, as invalid input `shape`
- dormant: group off, no flowers or emission zero, period or depth zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/drops`

Falling drops per floret.

- real, share, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 10, as invalid input `drops`
- dormant: group off, no flowers or emission zero, drops, speed or size zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/fallSpeed`

Speed toward the ground.

- real, m/s, [0, 20], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 11, as invalid input `fallSpeed`
- dormant: group off, no flowers or emission zero, drops, speed or size zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/dropSize`

Radius of a drop.

- real, metres, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 12, as invalid input `dropSize`
- dormant: group off, no flowers or emission zero, drops, speed or size zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/lustre`

Fraction of flower light caught by mirror backs and margins.

- real, share, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 13, as invalid input `lustre`
- dormant: group off, no emission or no reflective leaf surfaces
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

### `/supernatural/light/throat`

Concentrate flower emission in the throat, shading the petal tips.

- real, share, [0, 1], default 0
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 14, as invalid input `throat`
- dormant: group off, no flowers or emission zero
- blend: with the rows it is coupled to; tuning: none: A legendary row, dormant on every natural species; the Two Trees' specs open it to tuning (fn-218, fn-219).

## `/supernatural/material`

### `/supernatural/material/leafFrontRed`

`/material/leafFrontRed` while the group is on; unset, the natural row.

- optional real, reflectance, [0, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 0, as invalid input `supernatural material leafFrontRed`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/material/leafFrontGreen`

`/material/leafFrontGreen` while the group is on; unset, the natural row.

- optional real, reflectance, [0, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 1, as invalid input `supernatural material leafFrontGreen`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/material/leafFrontBlue`

`/material/leafFrontBlue` while the group is on; unset, the natural row.

- optional real, reflectance, [0, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 2, as invalid input `supernatural material leafFrontBlue`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/material/leafBackRed`

`/material/leafBackRed` while the group is on; unset, the natural row.

- optional real, reflectance, [0, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 3, as invalid input `supernatural material leafBackRed`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/material/leafBackGreen`

`/material/leafBackGreen` while the group is on; unset, the natural row.

- optional real, reflectance, [0, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 4, as invalid input `supernatural material leafBackGreen`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/material/leafBackBlue`

`/material/leafBackBlue` while the group is on; unset, the natural row.

- optional real, reflectance, [0, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 5, as invalid input `supernatural material leafBackBlue`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/material/marginRed`

`/material/marginRed` while the group is on; unset, the natural row.

- optional real, offset, [-1, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 6, as invalid input `supernatural material marginRed`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/material/marginGreen`

`/material/marginGreen` while the group is on; unset, the natural row.

- optional real, offset, [-1, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 7, as invalid input `supernatural material marginGreen`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/material/marginBlue`

`/material/marginBlue` while the group is on; unset, the natural row.

- optional real, offset, [-1, 1], default unset
- read by draw; removed growth path: as the direct build
- checked: Supernatural site, rank 8, as invalid input `supernatural material marginBlue`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

## `/supernatural/bloom`

### `/supernatural/bloom/florets`

`/bloom/florets` while the group is on; unset, the natural row.

- optional real, florets, [1, ∞], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 0, as invalid input `supernatural bloom florets`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/rachis`

`/bloom/rachis` while the group is on; unset, the natural row.

- optional real, m, [0, 5], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 1, as invalid input `supernatural bloom rachis`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/droop`

`/bloom/droop` while the group is on; unset, the natural row.

- optional real, share, [-1, 1], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 2, as invalid input `supernatural bloom droop`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/pedicel`

`/bloom/pedicel` while the group is on; unset, the natural row.

- optional real, m, [0, 2], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 3, as invalid input `supernatural bloom pedicel`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/spread`

`/bloom/spread` while the group is on; unset, the natural row.

- optional real, degrees, [0, 180], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 4, as invalid input `supernatural bloom spread`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/taper`

`/bloom/taper` while the group is on; unset, the natural row.

- optional real, share, [0, 1], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 5, as invalid input `supernatural bloom taper`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/petals`

`/bloom/petals` while the group is on; unset, the natural row.

- optional real, petals, [1, 12], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 6, as invalid input `supernatural bloom petals`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/open`

`/bloom/open` while the group is on; unset, the natural row.

- optional real, degrees, [0, 180], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 7, as invalid input `supernatural bloom open`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/petalLength`

`/bloom/petalLength` while the group is on; unset, the natural row.

- optional real, m, [0.0001, 1], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 8, as invalid input `supernatural bloom petalLength`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/petalWidth`

`/bloom/petalWidth` while the group is on; unset, the natural row.

- optional real, m, [0.0001, 1], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 9, as invalid input `supernatural bloom petalWidth`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/petalWidest`

`/bloom/petalWidest` while the group is on; unset, the natural row.

- optional real, share of the petal, [0.05, 0.95], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 10, as invalid input `supernatural bloom petalWidest`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/petalCup`

`/bloom/petalCup` while the group is on; unset, the natural row.

- optional real, share of the half-width, [-2, 2], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 11, as invalid input `supernatural bloom petalCup`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/petalCurl`

`/bloom/petalCurl` while the group is on; unset, the natural row.

- optional real, share of the length, [-2, 2], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 16, as invalid input `supernatural bloom petalCurl`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/stamens`

`/bloom/stamens` while the group is on; unset, the natural row.

- optional real, stamens, [0, 64], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 17, as invalid input `supernatural bloom stamens`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/stamenLength`

`/bloom/stamenLength` while the group is on; unset, the natural row.

- optional real, m, [0.0001, 0.1], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 18, as invalid input `supernatural bloom stamenLength`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/stamenWidth`

`/bloom/stamenWidth` while the group is on; unset, the natural row.

- optional real, m, [0.00001, 0.05], default unset
- read by plan; removed growth path: as the direct build
- checked: Supernatural site, rank 19, as invalid input `supernatural bloom stamenWidth`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/scatter`

`/bloom/scatter` while the group is on; unset, the natural row.

- optional real, share, [0, 1], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 12, as invalid input `supernatural bloom scatter`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/opens`

`/bloom/opens` while the group is on; unset, the natural row.

- optional real, share of the year, [0, 1], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 13, as invalid input `supernatural bloom opens`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/lasts`

`/bloom/lasts` while the group is on; unset, the natural row.

- optional real, share of the year, [0, 1], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 14, as invalid input `supernatural bloom lasts`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/bloom/stagger`

`/bloom/stagger` while the group is on; unset, the natural row.

- optional real, share of the window, [0, 1], default unset
- read by expand; removed growth path: as the direct build
- checked: Supernatural site, rank 15, as invalid input `supernatural bloom stagger`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

## `/supernatural/canopy`

### `/supernatural/canopy/size`

`/canopy/size` while the group is on; unset, the natural row.

- optional real, multiple of the element, [0, 1000], default unset
- read by plan, expand; removed growth path: as the direct build
- checked: Supernatural site, rank 0, as invalid input `supernatural canopy size`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

## `/supernatural/flowering`

### `/supernatural/flowering/age0`

`/space/ages/0/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 0, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age1`

`/space/ages/1/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 1, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age2`

`/space/ages/2/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 2, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age3`

`/space/ages/3/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 3, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age4`

`/space/ages/4/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 4, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age5`

`/space/ages/5/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 5, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age6`

`/space/ages/6/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 6, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age7`

`/space/ages/7/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 7, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age8`

`/space/ages/8/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 8, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age9`

`/space/ages/9/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 9, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age10`

`/space/ages/10/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 10, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age11`

`/space/ages/11/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 11, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age12`

`/space/ages/12/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 12, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age13`

`/space/ages/13/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 13, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/flowering/age14`

`/space/ages/14/flowering` while the group is on; unset, the natural share.

- optional real, share of the age's nodes, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 14, as invalid input `supernatural flowering`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

## `/supernatural/internode`

### `/supernatural/internode/age0`

`/space/ages/0/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 0, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age1`

`/space/ages/1/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 1, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age2`

`/space/ages/2/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 2, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age3`

`/space/ages/3/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 3, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age4`

`/space/ages/4/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 4, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age5`

`/space/ages/5/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 5, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age6`

`/space/ages/6/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 6, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age7`

`/space/ages/7/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 7, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age8`

`/space/ages/8/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 8, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age9`

`/space/ages/9/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 9, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age10`

`/space/ages/10/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 10, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age11`

`/space/ages/11/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 11, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age12`

`/space/ages/12/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 12, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age13`

`/space/ages/13/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 13, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/internode/age14`

`/space/ages/14/internode` while the group is on; unset, the natural internode length.

- optional real, m, [0.000001, 100], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 14, as invalid input `supernatural internode`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

## `/supernatural/primary`

### `/supernatural/primary/age0`

`/space/ages/0/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 0, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age1`

`/space/ages/1/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 1, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age2`

`/space/ages/2/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 2, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age3`

`/space/ages/3/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 3, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age4`

`/space/ages/4/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 4, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age5`

`/space/ages/5/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 5, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age6`

`/space/ages/6/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 6, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age7`

`/space/ages/7/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 7, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age8`

`/space/ages/8/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 8, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age9`

`/space/ages/9/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 9, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age10`

`/space/ages/10/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 10, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age11`

`/space/ages/11/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 11, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age12`

`/space/ages/12/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 12, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age13`

`/space/ages/13/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 13, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

### `/supernatural/primary/age14`

`/space/ages/14/form/primary` while the group is on; unset, the natural primary radius a shoot extends at.

- optional real, m, [0, 1], default unset
- read by grow; removed growth path: as the direct build
- checked: Supernatural site, rank 14, as invalid input `supernatural primary`
- dormant: `/supernatural/enabled` off
- blend: with the rows it is coupled to; tuning: none

## `/traits/wood`

### `/traits/wood/rhoDry`

Oven-dry wood density.

- real, kg/m3, [50, 1500], default 510.35
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 0, as invalid value `rhoDry`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/rhoGreen`

Green living wood density used for gravity sag.

- real, kg/m3, [100, 2000], default 980
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 1, as invalid value `rhoGreen`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/moeGpa`

Green wood modulus of elasticity.

- real, GPa, [0.5, 40], default 8.625
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 2, as invalid value `moeGpa`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/workingStressMpa`

Working bending stress limit driving mechanical girth reinforcement.

- real, MPa, [1, 100], default 12.175
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 3, as invalid value `workingStressMpa`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/carbonFraction`

Dry-mass carbon fraction of wood.

- real, -, [0.2, 0.7], default 0.477
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 4, as invalid value `carbonFraction`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/growthResp`

Construction respiration overhead fraction per unit tissue carbon.

- real, -, [0, 1], default 0.25
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 5, as invalid value `growthResp`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/sapwoodResp`

Annual sapwood maintenance respiration rate.

- real, 1/yr, [0, 0.2], default 0.022
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 6, as invalid value `sapwoodResp`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/nscCapFrac`

Non-structural carbon reserve capacity as a share of sapwood carbon.

- real, -, [0.01, 0.5], default 0.08
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 7, as invalid value `nscCapFrac`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/leafPerSapwoodLo`

Leaf-to-sapwood ratio at the lower height anchor.

- real, m2/cm2, [0.05, 2], default 0.2845
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 8, as invalid value `leafPerSapwoodLo`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/leafPerSapwoodHi`

Leaf-to-sapwood ratio at the upper height anchor.

- real, m2/cm2, [0.05, 2], default 0.3195
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 9, as invalid value `leafPerSapwoodHi`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/rLsHLo`

Lower height anchor for leaf-to-sapwood interpolation.

- real, m, [0, 100], default 10
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 10, as invalid value `rLsHLo`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/rLsHHi`

Upper height anchor for leaf-to-sapwood interpolation.

- real, m, [1, 200], default 25
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 11, as invalid value `rLsHHi`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/sapwoodRingsLo`

Conducting sapwood ring lifespan at the young age anchor.

- real, yr, [1, 500], default 34
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 12, as invalid value `sapwoodRingsLo`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/sapwoodRingsHi`

Conducting sapwood ring lifespan at the old age anchor.

- real, yr, [1, 500], default 36.5
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 13, as invalid value `sapwoodRingsHi`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/nSapYLo`

Young age anchor for sapwood ring lifespan interpolation.

- real, yr, [0, 500], default 40
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 14, as invalid value `nSapYLo`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/nSapYHi`

Old age anchor for sapwood ring lifespan interpolation.

- real, yr, [1, 1000], default 250
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 15, as invalid value `nSapYHi`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/lmaC`

Leaf carbon mass per unit leaf area.

- real, kgC/m2, [0.005, 0.5], default 0.04615
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 16, as invalid value `lmaC`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/leafWetKgM2`

Wet leaf mass per unit leaf area used in gravity sag.

- real, kg/m2, [0.01, 2], default 0.2225
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 17, as invalid value `leafWetKgM2`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/leafDarkRespRate`

Annual leaf dark respiration rate per unit leaf carbon.

- real, 1/yr, [0, 5], default 0.8125
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 18, as invalid value `leafDarkRespRate`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/frootMaintRate`

Annual fine-root maintenance respiration rate.

- real, 1/yr, [0, 5], default 0.885
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 19, as invalid value `frootMaintRate`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/leafYears`

Mean leaf/needle/frond lifespan in years (1 for deciduous, >1 evergreen).

- real, yr, [0.5, 30], default 1
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 20, as invalid value `leafYears`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/pMax`

Maximum sunlit gross carbon assimilation per unit leaf area per year.

- real, kgC/m2/yr, [0.05, 5], default 0.47825
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 21, as invalid value `pMax`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/lightHalf`

Michaelis-Menten half-saturation light level (shade tolerance).

- real, -, [0.01, 1], default 0.11125
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 22, as invalid value `lightHalf`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/extinctionK`

Beer-Lambert canopy light extinction coefficient.

- real, -, [0.05, 2], default 0.505
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 23, as invalid value `extinctionK`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/fineRootRatio`

Fine-root carbon mass per unit leaf carbon mass.

- real, -, [0, 5], default 1
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 24, as invalid value `fineRootRatio`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/coarseRootRatio`

Coarse-root carbon overhead per unit stem wood carbon. It bounds the volume of the drawn roots; at zero the tree has no wood for any root and stands without them.

- real, -, [0, 2], default 0.3
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 25, as invalid value `coarseRootRatio`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/storageParenchyma`

Water-storing parenchyma the cambium deposits each year, as cross-section per unit of the structural wood it lays down that year; dormant at zero.

- real, m2/m2, [0, 12], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 26, as invalid value `storageParenchyma`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/storageFocus`

How far along the water column the parenchyma deposit reaches: 0 holds it at the collar, 1 carries it up the stem and out along the scaffolds; dormant while storageParenchyma is zero.

- real, share, [0, 1], default 0.5
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 27, as invalid value `storageFocus`
- blend: with the rows it is coupled to; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/limbMoeShare`

Stiffness of a limb's green wood along the grain, as a share of its stem's (`moeGpa`): compression wood and young rings make a conifer's limbs a third as stiff.

- real, share, [0.05, 1.5], default 0.86
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 28, as invalid value `limbMoeShare`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/creepRatio`

How much further green wood gives over the years under a load than it does at once: 1 doubles the bend.

- real, -, [0, 10], default 0.95
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 29, as invalid value `creepRatio`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

### `/traits/wood/reactionStrain`

Difference in strain between the two sides of a new ring as its reaction wood matures, which turns wood that still widens back to the pitch it was laid at, and a stem upright; dormant at zero.

- real, microstrain, [0, 5000], default 1840
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 30, as invalid value `reactionStrain`
- blend: linear; tuning: none: Physiological species trait calibrated from botanical sources.

## `/traits/form`

### `/traits/form/heightScale`

Hydraulic potential height scale.

- real, m, [0.25, 200], default 35.5
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 0, as invalid value `heightScale`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/shootMaxM`

Maximum annual structural shoot elongation length.

- real, m, [0.05, 5], default 0.68
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 1, as invalid value `shootMaxM`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/apicalControl`

Apical control suppressing lateral vigor relative to leaders. Over 0.55 a wall also holds side branches short; it is a rule, not a cause, and goes once the Norway spruce holds its width without it.

- real, -, [0.05, 0.99], default 0.56
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 2, as invalid value `apicalControl`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/branchReadiness`

Expected lateral structural buds released per sunlit leader flush.

- real, -, [0, 20], default 2.3
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 3, as invalid value `branchReadiness`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/paStepBranch`

Physiological age increment on branching to a daughter order.

- real, -, [0.01, 1], default 0.24
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 4, as invalid value `paStepBranch`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/paAgingRate`

Annual physiological aging rate along committed flushes.

- real, 1/yr, [0, 0.2], default 0.0048
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 5, as invalid value `paAgingRate`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/insertionRad`

Base lateral insertion angle off parent axis.

- real, rad, [0.05, 2.5], default 0.66
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 6, as invalid value `insertionRad`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/insertionPaSlope`

Change in insertion angle across physiological age.

- real, rad, [-1.5, 1.5], default 0.2
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 7, as invalid value `insertionPaSlope`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/lateralAngleTarget`

Target elevation angle of young lateral shoots.

- real, rad, [-1.5, 1.5], default 0.68
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 8, as invalid value `lateralAngleTarget`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/lateralPitchHi`

Target elevation angle of high-PA distal shoots.

- real, rad, [-1.5, 1.5], default 0.14
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 9, as invalid value `lateralPitchHi`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/tropism`

Gravitropic steering strength on low-PA shoots.

- real, -, [-2, 5], default 0.56
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 10, as invalid value `tropism`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/tropismHi`

Gravitropic steering strength on high-PA distal shoots.

- real, -, [-2, 5], default 0.18
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 11, as invalid value `tropismHi`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/phototropism`

Phototropic steering toward the light gradient and the open side of the sky.

- real, -, [0, 2], default 0.24
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 12, as invalid value `phototropism`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/wanderRadPerM`

Stochastic angular wander rate on low-PA shoots.

- real, rad/m, [0, 4], default 0.24
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 13, as invalid value `wanderRadPerM`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/wanderHi`

Stochastic angular wander rate on high-PA shoots.

- real, rad/m, [0, 4], default 0.62
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 14, as invalid value `wanderHi`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/sympodialAbort`

Annual probability of terminal bud sympodial abortion.

- real, -, [0, 1], default 0.11
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 15, as invalid value `sympodialAbort`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/phyllotaxisRad`

Phyllotactic divergence angle between successive nodes.

- real, rad, [0.1, 6.2832], default 2.39996323
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 16, as invalid value `phyllotaxisRad`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/acrotonyStart`

Fractional position along parent flush where acrotonic laterals begin.

- real, -, [0, 1], default 0.48
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 17, as invalid value `acrotonyStart`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/whorlStrength`

Radial whorl clustering on leaders (0 spiral, 1 conifer whorl).

- real, -, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 18, as invalid value `whorlStrength`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/lateralPlanarity`

Horizontal flank planarity on side boughs (0 3D, 1 bilateral fan).

- real, -, [0, 1], default 0.28
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 19, as invalid value `lateralPlanarity`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/boughUpturn`

Radial bough-tip upturn angle; dormant at zero.

- real, rad, [-1.5, 1.5], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 20, as invalid value `boughUpturn`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/upturnHalfM`

Half-saturation radius for bough-tip upturn.

- real, m, [0.1, 20], default 1
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 21, as invalid value `upturnHalfM`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/twigRadialScale`

Radial scaling of draw-time twig reach with distance from trunk.

- real, -, [0, 2], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 22, as invalid value `twigRadialScale`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/neighbourCloseness`

How closely the tree grew up among neighbours: 0 in the open, 1 in a dense wood. The closer, the more of the light from the side is gone, so low limbs die and the trunk below the crown is bare.

- real, share, [0, 1], default 0.1
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 23, as invalid value `neighbourCloseness`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/neighbourHeight`

How tall the neighbours stand that `neighbourCloseness` sets round the tree, as a share of its own height, every year of its life. It describes the place and not the species: at 1 they reach the tree's own top, and a tree alone has none. The taller they are, the higher the light begins, so the higher the crown and the shorter the limbs under it.

- real, share, [0, 1], default 0.5
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 56, as invalid value `neighbourHeight`
- dormant: `neighbourCloseness` zero
- blend: linear; tuning: none: The place a tree grew up in, set by eye and not a species' trait.

### `/traits/form/primaryRadiusM`

Primary shoot radius (and columnar monocot stem radius when secondaryGrowth is 0).

- real, m, [0.001, 1], default 0.006
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 24, as invalid value `primaryRadiusM`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/secondaryGrowth`

Cambial secondary thickening share (1 woody, 0 columnar monocot).

- real, -, [0, 1], default 1
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 25, as invalid value `secondaryGrowth`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/caulineFrac`

Cauline fine-shoot share along wood (1 woody, 0 apical rosette only).

- real, -, [0, 1], default 1
- read by grow, expand; removed growth path: as the direct build
- checked: Traits site, rank 26, as invalid value `caulineFrac`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/rosetteLeafCap`

Apical rosette leaf-area capacity at a living stem apex; dormant at zero.

- real, m2, [0, 500], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 27, as invalid value `rosetteLeafCap`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/budStockPerM`

Dormant epicormic bud stock per metre of structural stem.

- real, 1/m, [0, 200], default 40
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 28, as invalid value `budStockPerM`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/budDecayRate`

Annual exponential decay rate of dormant epicormic buds.

- real, 1/yr, [0, 1], default 0.032
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 29, as invalid value `budDecayRate`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/fineShootLenM`

Representative fine-shoot twig length.

- real, m, [0.01, 1], default 0.08
- read by grow, expand; removed growth path: as the direct build
- checked: Traits site, rank 30, as invalid value `fineShootLenM`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/fineShootLeafM2`

What the leaves of one fine shoot cover: their area, one side, without what lies behind other leaves of the shoot. The crown is counted, shaded, fed and paid by it, and as many leaves are drawn as cover it. Of a palm it is one frond's whole leaf.

- real, m2, [0.001, 10], default 0.04
- read by grow, expand; removed growth path: as the direct build
- checked: Traits site, rank 31, as invalid value `fineShootLeafM2`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/twigDroopLo`

How far the shoots of vigorous axes hang under their own weight: raising it bends them down, 0.5 a droop, 3 a willow's long streamers, below zero they rise. `shootOrthotropy` works against it. Halved at 40% of primary diameter; read at low physiological age.

- real, -, [-2, 5], default 0.12
- read by grow, expand; removed growth path: as the direct build
- checked: Traits site, rank 32, as invalid value `twigDroopLo`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/twigDroopHi`

How far the shoots of old, slow axes hang under their own weight: raising it bends them down, 0.5 a droop, 3 a willow's long streamers, below zero they rise. `shootOrthotropy` works against it. Halved at 40% of primary diameter; read at high physiological age.

- real, -, [-2, 5], default 0.32
- read by grow, expand; removed growth path: as the direct build
- checked: Traits site, rank 33, as invalid value `twigDroopHi`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/twigReachM`

Legacy terminal reach multiplier relative to 0.85 m, applied to shoot vigour and leaf persistence.

- real, m, [0.05, 5], default 0.85
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 34, as invalid value `twigReachM`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/twigPlagiotropy`

Legacy bias around lateral planarity, neutral at 0.42.

- real, -, [0, 1], default 0.42
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 35, as invalid value `twigPlagiotropy`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/twigLightSeek`

Legacy multiplier on terminal phototropism, neutral at 0.55.

- real, -, [0, 1], default 0.55
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 36, as invalid value `twigLightSeek`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/twigForkProb`

Legacy multiplier on terminal bud release, neutral at 0.82 and zero to suppress forks.

- real, -, [0, 1], default 0.82
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 37, as invalid value `twigForkProb`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/apicalRelax`

Share of apical control a tree gives up toward lateral parity as its height nears apicalRelaxHeightM (or heightScale when zero); dormant at zero.

- real, -, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 38, as invalid value `apicalRelax`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/apicalRelaxHeightM`

Tree height at which apical relaxation completes; at zero, eases over heightScale.

- real, m, [0, 200], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 39, as invalid value `apicalRelaxHeightM`
- blend: with the rows it is coupled to; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/sympodialOrderDecay`

Per-order attenuation of sympodial relay splitting above the trunk; dormant at zero.

- real, -, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 40, as invalid value `sympodialOrderDecay`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/oppositeBranching`

Opposite-decussate lateral branch pairing share (0 alternate/spiral, 1 paired 180-degree laterals with 90-degree decussate twist); dormant at zero.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 41, as invalid value `oppositeBranching`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/basitony`

Proximal collar bud release and reiterative basal multi-stem propensity (0 single-stem acrotonic trunk, 1 strong basal/coppice reiteration); dormant at zero.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 42, as invalid value `basitony`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/crownArrest`

Determinate flat-topped, umbrella, tabular, and candelabra crown arrest at release height (`apicalRelaxHeightM`, or `heightScale` when zero): arrests vertical central-leader elongation, releases stout radiating summit boughs, and flattens upper shoots into a horizontal umbrella canopy; dormant at zero.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 43, as invalid value `crownArrest`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/basalStoolSpread`

Share of basal renewal supported by the root crown. Raise with basitony to spread independently rooted canes across the soil.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 44, as invalid value `basalStoolSpread`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/basalBudRelease`

Early lateral bud release on the seedling and basal canes. Shortens the first flush as more buds share its vigour. Dormant at zero.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 45, as invalid value `basalBudRelease`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/basalDecumbency`

Outward growth at emergence of the seedling and basal canes before gravitropic recovery. Dormant at zero.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 46, as invalid value `basalDecumbency`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/shootOrthotropy`

Tendency for upper lateral buds and extending shoots to turn toward the sky.

- real, share, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 47, as invalid value `shootOrthotropy`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/twigSlenderness`

How little wood a hanging shoot lays down for its length: the length over the diameter of one that hangs with all its weight. A shoot that holds itself up keeps 36, and one between takes its share. None is under 2 mm thick at its base, the girth of a living tip.

- real, length/diameter, [36, ∞], default 146
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 48, as invalid value `twigSlenderness`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/shootHardening`

How readily a young shoot's tip dies back into a thorn: its bud gives up, the shoot stops short, and its last `thornLength` turns to bare wood that ends in a point. A short shoot, which had little growth left, hardens first and a long one last; at 1 every shoot ends so, and a limb runs out in a thorn too until its bud grows on. A twig's thorn stays for as long as the twig does. Dormant at zero.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 49, as invalid value `shootHardening`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/thornLength`

The length of a grown thorn, from its foot to its point. Read where `shootHardening` is above zero.

- real, m, [0.0001, ∞], default 0.02
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 50, as invalid value `thornLength`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/prickleDensity`

How many prickles young bark bears, each a cone of cork that stands on the bark alone, as on a kapok's trunk. A trunk's bark widens as it thickens, and only the bark a year adds brings prickles of its own, so those that stand there move apart: a slow old trunk ends up nearly bare. Dormant at zero.

- real, /m², [0, ∞], default 0
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 51, as invalid value `prickleDensity`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/prickleLength`

How far a prickle that grows fast stands out of the bark at the age of `prickleLife`. Each adds cork every year at a pace of its own, so the young stand small among the old. On wood thinner than its foot it is as narrow as the wood; one more than three limb radii long stays shorter. Read where `prickleDensity` is above zero.

- real, m, [0.0001, ∞], default 0.04
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 52, as invalid value `prickleLength`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/prickleHook`

How far a prickle's point bends back toward the foot of its limb: at 0 it stands straight out, at 1 it is a rose's hook. Read where `prickleDensity` is above zero.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 53, as invalid value `prickleHook`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/prickleLife`

How long a prickle lasts in the mean before the bark sheds it, wearing down over its last years. Each has its own span, from half of this to one and a half times it. Read where `prickleDensity` is above zero.

- real, yr, [0, ∞], default 25
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 54, as invalid value `prickleLife`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/prickleEarly`

How much of a prickle is a young shoot's own skin, which comes with the shoot and is full grown in its first season, as on a rose's cane; the rest is cork that each year adds, as on a kapok's trunk. At 1 the leafy shoots bear as many as `prickleDensity` says and later rings bring none, so those of a cane stay as they came; at 0 only limbs bear them. Read where `prickleDensity` is above zero.

- real, share, [0, 1], default 0
- read by expand; removed growth path: as the direct build
- checked: Traits site, rank 57, as invalid value `prickleEarly`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

### `/traits/form/deadWoodYearsPerCm`

How long a dead limb stands before it falls, by its thickness: a piece 3 cm thick stands three times this many years, and falls with what bore it. A limb wears back from its thin ends, and a stub is the last to go. At zero a limb is gone the year it dies. That the time goes with the thickness is our reasoning and not taken from a source.

- real, yr/cm, [0, ∞], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 55, as invalid value `deadWoodYearsPerCm`
- blend: linear; tuning: none: Architectural species trait calibrated from botanical sources.

## `/traits/roots`

### `/traits/roots/plate`

Share of stem bending capacity the species strives to carry on surface lateral roots; dormant at zero. A tree whose `coarseRootRatio` cannot pay for it gets the share its wood affords, and its measures say how much is missing.

- real, -, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 0, as invalid value `plate`
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/count`

Real-valued count of major surface lateral roots leaving the collar.

- real, -, [0, 16], default 6.5
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 1, as invalid value `count`
- dormant: `plate` above zero
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/buttress`

Section height-over-width ratio at the trunk collar minus one (0 round, >0 fluted buttress).

- real, -, [0, 30], default 1
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 2, as invalid value `buttress`
- dormant: `plate` above zero
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/exposure`

Surface root exposure along the lateral outside the collar (0 buried past collar, 1 high riding); collar buttress stays anchored 0.6a below ground per the emitter rule.

- real, -, [0, 1], default 0.5
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 3, as invalid value `exposure`
- dormant: `plate` above zero
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/reach`

Nominal lateral length from the collar in radii of the collar's structural wood, which is the whole collar where it holds no storage parenchyma. Each root enters the soil before its tip.

- real, collar radii, [0, 40], default 7
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 4, as invalid value `reach`
- dormant: `plate` above zero
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/sinuosity`

Horizontal heading wander amplitude and gentle vertical undulation along surface roots.

- real, rad, [0, 1.5], default 0.35
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 5, as invalid value `sinuosity`
- dormant: `plate` above zero
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/forking`

Expected area-conserving fork sites per 1.2 metres of surface root run.

- real, 1/1.2m, [0, 3], default 0.6
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 6, as invalid value `forking`
- dormant: `plate` above zero
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/adventitiousRooting`

Propensity of mature stem and limb tissue to initiate roots above ground, dormant at zero.

- real, -, [0, 1], default 0
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 7, as invalid value `adventitiousRooting`
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/aerialPersistence`

Tolerance of drying that sustains root initiation farther from soil and on higher orders.

- real, -, [0, 1], default 0.5
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 8, as invalid value `aerialPersistence`
- dormant: `adventitiousRooting` above zero
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.

### `/traits/roots/rootGravitropism`

Strength of downward turning as an emerging root grows away from its bearer.

- real, -, [0, 1], default 0.5
- read by grow; removed growth path: as the direct build
- checked: Traits site, rank 9, as invalid value `rootGravitropism`
- dormant: `adventitiousRooting` above zero
- blend: linear; tuning: none: Root architecture species trait calibrated from botanical sources.
