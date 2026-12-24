# After the owner's look of 24 December 2026

Ghost gum and teak: [FORKS.md](FORKS.md). The seven others are here. Values are in `changes.json`; pictures in `<index>.jpg` (photograph,
library, last round, new), large stills in the pair lists, one pair per species in `owner-pairs-24-dec.tsv`. Every picture was looked at.
Drawn on PR #356's branch. "Today" and "last round" are the stills sent earlier; the witch hazel's "today" is drawn with the older renderer.

| Species | Better now | Still misses |
|---|---|---|
| 66 Acacia | at 60 years 11 of 11 seeds divide below half their height, most near the ground, two to four stems, umbrella crown | at 150 years only 5 of 11 still show two equal stems below half height; crown far thinner than the photograph; 60-year tree 6 m, was 9 m |
| 22 Hawthorn | first limbs at about 1 m instead of 1.5 to 2 m; fuller, rounder crown | trunk 46 to 50 cm, photograph 34; one leader still runs through the old tree; two or three bare, curling low limbs; no wind |
| 111 Lime | leaves hang, twigs hang from the limbs, limbs rise first and then arch | single side twigs stick out of the outline, the real crown is closed; trunk still too thick (66 cm at 13 m, photograph 47 cm at 12.5 m) |
| 86 Crape myrtle | closed crown, dark leaves inside, the photograph's fan shape | the top is thin and shows twigs; too many flower clusters, too low; bare in winter at 40 years it has far too many twigs |
| 196 Rubber | leaves hang along every branch, outer twigs sink | real crown is closed, ours shows sky between the limbs; trunk smooth, not flaky |
| 90 Frangipani | leaves spread level to hanging; bark dark at the foot, pale from about 2 m up | the real crown reaches lower and has more, thinner stems; the pale patches of lichen are weaker |
| 9 Witch hazel | about half the stems (17 to 22 against 40 at 49 years), open crown, leaves level to hanging | bare tips at 49 years; stems look almost black, the photographs show grey-brown; the photograph's flat sprays of twigs are missing |

Acacia: 12 settings tried. The last one (more forking, `sympodialAbort` 0.9) was no better at 150 years: 5 of 11 again. Forks that are
equal at 60 years become unequal later, which fits the finding on the fork sister in FORKS.md.

## Two questions: values or something missing?

**Shaded leaves inside the crown (crape myrtle): values are enough.** `crownShade`, `skyOcclusionStrength` and `lobeShade` stood at 0. With
1, 1 and 0.7, and `interiorDarkening` at 1, the same tree goes from one flat green to a dark inside and a light outside. It needs a
dense crown to show; the old crown was too open to shade anything.

**Bark that darkens towards the ground (frangipani): values are enough.** `upperBarkHeight` 0.4 and `upperBarkSpan` 1.6 with the dark
`mature` colour. `matureRadius` must be 0, or the thickness decides instead of the height.

## Two questions on the ghost gum, at 180 years

**Leaves along the whole limb: a finding, no row reaches it (6 tries).** `/canopy/cauline` 0.15 thins the tips as much as the rest;
`/canopy/limbClumping` 0.8 changes nothing to be seen; `twigReachM` 0.3 only makes the tufts smaller; `caulineFrac` 0.2 also straightens
the leader and the forks are gone; `sympodialOrderDecay` 0.3 and `acrotonyStart` 0.9 with less branching leave the leaves along the limb.
What the code says: how many leafy shoots a piece of wood may carry falls only with its thickness,
`exp(-diameter / d_bark_m)` (`grow/traits.rs:446`), and `d_bark_m` is a constant, 0.060 m (`traits.rs:190`), not a row. Wood 6 cm
thick keeps 37 % of its places, 12 cm still 14 %, at any age, and lost shoots are replaced in the same place while the light pays
(`grow/pass2.rs`, `want`). A ghost gum's crown is open, so the light nearly always pays. Read in the code, not proved by a changed run.

**Straight limbs: a finding, rows reach only a small part (6 tries).** `wanderRadPerM` and `wanderHi` from 2 to 4 give a short wriggle, like a
corkscrew at 4, not the long bends of the real limbs, and they move the forks up. Less pull to the set angle (`tropism` 0.1,
`tropismHi` 0.05) gives slightly crooked limbs and takes the low forks away (seed 1: no fork). What the code says: the long,
connected bend over several metres exists for the trunk only (`grow/propose.rs:402`, `if s.order == 0`); every other axis gets a new
random push each year (`:429`), and the pull to the set angle takes it back. Read in the code, not proved by a changed run.

## Photographs of the witch hazel

Wikimedia Commons. Whole shrub: Morris Arboretum, 23 April 2023, Shuvaev, CC BY 4.0. Its number 74-337 is read as 1974, so 49 years if it was
planted then. Height "over 5 m" is worked out from lens and horizon and is rough. Leaves: Gilles Ayotte, CC BY-SA 4.0, size
unknown. Branches: Central Park in December, Downtowngal, CC BY-SA 3.0, size unknown. Season differs: ours is sold in October colour.
