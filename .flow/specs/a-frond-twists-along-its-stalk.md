---
id: a-frond-twists-along-its-stalk
title: A frond twists along its stalk
---

## Goal

A fern's frond turns about its own stalk, so that one frond shows its upper side, its edge and its underside. In the scanned sword fern we measure against ([Fern 02, Poly Haven, CC0](https://polyhaven.com/a/fern_02)) the median frond turns by 62 degrees. Ours turned by 41 to 46, because the one row that twists a stalk, `frondWander`, bends it by as much: more twist closed fronds to rings. This spec gives the twist a cause of its own.

## Acceptance Criteria

- **R1** [host] One new growth row, `/canopy/frondTwist`, turns a frond's stalk about its own length and does not bend it. It is a propensity: each frond draws from its own key which way and how far. No species branch.
- **R2** [host] It is 0 by default and then adds no twist of its own. Every shipped preset, and every fern file tracked before this spec, is the same to the byte.
- **R3** [host] The five ground ferns are fitted anew with it. Over 30 plants each: a median twist near the scan's 62 degrees, no frond closed to a ring, a median bend of at least 150 degrees.
- **R4** [inferred] Each of the five keeps at most 2,000 leaflets, so the forest view draws it whole.
- **R5** [host] The five files are committed where the ferns are kept. Male and lady are names of growth variants; nothing here calls them botanically true.

## Boundaries

- No row for a target angle, a hand or a place of the twist: those are outcomes.
- No fern becomes a catalogue preset.
- Leaflets that thin out far away stay with `far-leaflets-of-a-ground-fern-merge`.

## Decision Context

**The cause is helical growth.** Where cells grow at a slant to an organ's length, the organ twists about that length as they lengthen. Its hand is fixed in some species and varies in others ([Smyth 2016, *Development* 143:3272](https://doi.org/10.1242/dev.134064), read as a search summary, not in full). No source on a fern's rachis was found, so that it is this cause in a fern, and its strength, are inferred from the scan: of its 53 fronds 19 end turned to the left and 34 to the right.

**The three botanical checks.**

- *A cause, not an outcome.* The row says how strongly a stretch of stalk twists as it grows. How far a blade has turned, where, and which side shows follow from the draws, the bend and the weight.
- *Could something existing do it?* No.
  - `frondWander` turns a stalk about its side, its face and itself by one amount. Raised alone on the male fern (30 plants, 826 fronds), 2.4, 3.4, 5 and 7 give 35, 47, 70 and 104 degrees of twist, and 0, 0, 10 and 60 rings. Its restriction is that one amount; loosening it is this row.
  - `frondSag` and `rachisArch` only bend. `leafletFanSpread` turns leaflets on a stalk that stays as it is. `/surface/spiralGrain` is one hand for the whole tree and belongs to the bark: used here it would twist the trunk's grain too, and every frond alike.
- *Do seeds differ?* Yes: every frond of every seed has its own draws.

**The twist is drawn a stretch at a time, as the wander is.** Both forms were built and measured on the sword fern, 30 plants:

| | Twist, 10 / 50 / 90 % | From foot to tip, over the whole range |
|---|---|---|
| Scan | 30 / 62 / 103 | 0.59 |
| One draw for the whole stalk, 2.45 | 26 / 64 / 153 | 0.91 |
| A draw each quarter, 2.5 | 26 / 52 / 108 | 0.68 |
| A draw each quarter, 4 | 31 / 68 / 140 | 0.70 |

The scan's fronds turn back on themselves, which one draw cannot give. The cause can change along a stalk as uneven growth does, so it shares that law and its four stretches, with a draw of its own.

**On the ground a twist moves no stalk either.** A stalk whose arch alone meets the ground is drawn from the arch's own pieces, each turned as the solve turned it; that turn is now the least one between the two headings, where the whole change of frame used to swing a twisted stalk aside (14 cm at the tip in the test's case). This also moves fronds that only wander and whose arch alone meets the ground, lifted ones included: 34 of the 3,166 fronds of the five ferns, 30 plants each, by at most 3.33 cm. The presets and the nine older fern files are unchanged to the byte. Only a stalk that meets the ground exactly straight down falls to another side when twisted: there the side its blade faces says where it falls, and the twist has turned the blade.

**Leaflets follow the turned blade** as they do for `frondWander`: from a twist of 0 to 1 their faces go from the sky to the frond's own surface.

**Result, 30 unseen plants each** (seeds 31 to 60; before: the same ferns fitted without this row):

| | Twist before | Twist | Bend | Rings | Mean gap to the scan | Leaflets |
|---|---|---|---|---|---|---|
| Sword | 46 | 61 | 153 | 0 of 630 | 0.40 | 1,890 |
| Male | 42 | 63 | 156 | 0 of 660 | 0.39 | 1,892 |
| Lady | 41 | 61 | 152 | 0 of 600 | 0.41 | 1,974 |
| Old | 42 | 64 | 156 | 0 of 690 | 0.39 | 1,968 |
| Small | 43 | 61 | 149 | 0 of 436 | 0.46 | 1,170 to 1,248 |

A ring is a stretch of at least 30 % of a frond whose ends stand closer than 0.30 of the way along it; half a circle is 0.64. The least found is 0.47, the scan's 0.68.

**What stays off.** One frond in ten twists by 122 degrees or more, the scan's by 103. The small fern bends by 149 degrees, one short of R3; a stronger wander reached 154 and brought a frond to 0.45, nearer to a ring, so it was not taken. Fronds turned over show their underside over 9 % of their length, the scan's over 2 %.
