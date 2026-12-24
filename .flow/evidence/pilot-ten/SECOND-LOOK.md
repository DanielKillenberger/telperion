# After the owner's look of 24 December 2026

Ghost gum and teak: [FORKS.md](FORKS.md). The seven others are here. Values are in `changes.json`; pictures in `<index>.jpg` (photograph,
library, last round, new), large stills in the pair lists, one pair per species in `owner-pairs-24-dec.tsv`. Every picture was looked at.
Drawn on PR #356's branch. "Today" and "last round" are the stills sent earlier; the witch hazel's "today" is drawn with the older renderer.

| Species | Better now | Still misses |
|---|---|---|
| 66 Acacia (third try, after the limb work) | at 150 years several thick stems from a low division, limbs that fork again and again, bare inside, a closed spreading crown; 6 of 8 seeds divide below half their height at 150 years and 7 of 8 at 60 | more and more crooked limbs than in the photograph, which has about five long smooth stems; crown 25 m wide, photograph about 20; the crown is fuller and darker; the 60-year tree is still low, 6.3 to 8 m |
| 22 Hawthorn | first limbs at about 1 m instead of 1.5 to 2 m; fuller, rounder crown | trunk 46 to 50 cm, photograph 34; one leader still runs through the old tree; two or three bare, curling low limbs; no wind |
| 111 Lime | leaves hang, twigs hang from the limbs, limbs rise first and then arch | single side twigs stick out of the outline, the real crown is closed; trunk still too thick (66 cm at 13 m, photograph 47 cm at 12.5 m) |
| 86 Crape myrtle (second try) | leaves up to the top, no bare tips; about half the flower clusters, each wider at its foot and standing up; in March at 40 years the smooth, bent stems show and most of the haze of twigs is gone | some clusters still sit low and inside the crown; the lower middle is a little more open than last time, the real one is closed there; clusters are narrower than the real ones; in March the twigs still stand in brooms |
| 196 Rubber | leaves hang along every branch, outer twigs sink | real crown is closed, ours shows sky between the limbs; trunk smooth, not flaky |
| 90 Frangipani (second try) | many thin stems from a low fork (12 to 22 at 4.4 m height, were 11 to 16; thickest 13 to 15 cm, were 16 to 18); crown is a dome that comes down at the sides to about 1.7 m; the dark foot, the leaf tufts and the lie of the leaves are kept | the real crown comes down to about 1.2 m and is denser; a small tuft, sometimes with a flower, sits at the foot of some trees; some flowers sit low on bare stems; pale lichen patches weaker. It grows faster now: 4.4 m at 31 years, was 38; at 38 years about 5 m |
| 9 Witch hazel (second try) | drawn on the photograph's day, 23 April: fresh small leaves up to the tips, stems grey-brown, 23 to 28 stems (library 40), limbs rise like a fan | at 18 years 34 m² of leaf, the library had 19 and the last round 23, so against "too many leaves" only the order is better, not the amount; a middle stem is still visible as the tallest; the foot is a narrow basket of stems; in December too many fine twigs |
| 174 Chinese windmill palm (first time on the page) | closed fans, crown about as wide as in the photograph, old leaves arch down over a skirt of dead ones, dark trunk with leaf stubs | the real trunk is wrapped in a mat of brown fibre, ours shows stubs only; the leaves are paler and greyer than the glossy real ones, and lie in tiers; no half-yellow old leaves; leaf stalks nearly black; seeds look almost alike |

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
unknown. Branches: Central Park in December, Downtowngal, CC BY-SA 3.0, size unknown. The pair is drawn on the photograph's day; the tree is sold in October colour.

**Leaf size, checked.** 5 to 15 cm long and 3 to 11 wide (Go Botany, Native Plant Trust); 3.5 to 17 by 3 to 13 (New York Metropolitan
Flora, nymf.bbg.org/species/385); average 9 cm in the north of its range (flora mirror, biokic4.rc.asu.edu). Ours was 9.6 by 7.3 cm and is
now 8.8 by 6.6. Both are inside the published range. The leaf in the photograph looks smaller because in April it is not fully grown.

**Bare tips at 49 years.** They were autumn leaf fall: the tips lose their leaves first, and the tree was drawn late in autumn. On
23 April and in summer the old tree has leaves up to the tips. The old library leaf also had autumn yellow built in; it is now green, with
yellow as its autumn colour, so one set of values works on every day of the year.

**A finding on spring (read in the code, `grow/convert.rs`, `SeasonPose::annual`).** A leaf grows from bud break to midsummer, whatever the
species. In nature it is full size a few weeks after bud break. So a tree drawn in April has leaves that are too small. For the witch hazel
`budburst` is set to 0.16 (mid February) to get leaves of about the right size on 23 April; the date of the bud itself is then too early.

## Lime, acacia and hawthorn wait

The straight limb with leaves along it is not only the ghost gum's fault: it is plain to see on the lime (one straight leader, straight
limbs in tiers, reads as a conifer) and on the acacia at 150 years. Both wait for the same cause, the two findings above on the ghost gum's
leaves and limbs. The hawthorn waits too: its leader runs through the old tree and a low limb curls. None of them is tuned further before
that work is done, and none is shown to the owner yet.

## Crape myrtle: why some flowers stay low

A shoot flowers here when it gets 30 % of the light of the best lit shoots (`grow/bloom_light.rs`, constants `NONE` 0.1 and `FULL` 0.3, taken
from apple). A crape myrtle flowers on the strong shoots of this summer, nearly all at the outside and top. No row says that, so a
low shoot in a gap flowers as often as one at the top. `florets` stops at 64; a real cluster has more.

## Fan palm: why this one, and its sizes

Of the five fan palms the Chinese windmill palm (174) was chosen because it has a free-standing photograph with a size that can be worked out.
Photograph: "16th and 101 palm", A'eron Blackman, Wikimedia Commons, CC BY 3.0, Oregon, 30 January 2015. Height about 4.5 m and trunk
about 27 cm come from the lens (31 mm equivalent) and the horizon at an assumed eye height, so they are rough. Age unknown. Ours is 17 years old in the pair, because it is
4.3 to 4.4 m tall then.
The host's values for the joined blades are kept (`leafletJoin` 0.25, `element/width` 0.0405, `scatter` 14, `tipSharpness` 1.3). Added: the
library's leaf was too large, a segment 92 cm long; published are 30 to 80 cm by 2.5 to 4 cm (VicFlora). Now 66 by 4 cm. 40 living
leaves are asked for, the upper end of the published 25 to 40 for the other fan palms; for this species no count was found.
Trunk 25 cm; published 10 to 30.
Not reachable by values: a mat of fibre around the trunk, and old leaves that turn yellow one after another before they die.

## After the limb work of 24 December: acacia

The two suspected causes above (the bark constant, the bend for the trunk only) were tested on `a-forked-trunk-keeps-two-equal-stems` (`LIMBS.md`) and
are wrong: values do it. The findings stay above only as a record. Four tries for the acacia, all with s-48's limb measure (`limbs.rs`), medians of three to eight seeds:

| tree at 150 years | forks a limb | wander | bare inner part | leaves in the outer third |
|---|---|---|---|---|
| before (3 seeds) | 4 | 1.19 | 0.55 | 0.64 |
| now (8 seeds) | 16 | 1.14 | 0.67 | 0.90 |

`paAgingRate` 0.007 to 0.003, `shootOrthotropy` 0.1 to 0, `wanderHi` 0.44 to 2.5, `sympodialAbort` 0.6 to 0.4, `sympodialOrderDecay` 0 to 0.3. These alone lose the
low division on two of five seeds; `basitony` 0.9 and `basalBudRelease` 1 bring it back. `crownClearFrac` 0.36.

## Third round, afternoon of 24 December

By values only, twelve seeds of each species looked at, none broken. Stills and photographs of this round: `raw/large/` beside this file (not in git).
The seed of a pair and the side it is seen from were chosen; lens, distance and aim are the photographer's.

| Species | Better now | Still misses |
|---|---|---|
| 196 Rubber | the three leaflets hang from the end of their stalk and overlap like tiles; the outer half of each limb sinks, so the leaves lie in hanging layers down to about 2.5 m; the crown is nearly closed, darker and no longer yellow-green; bark in small red-brown plates | seen whole at 45 years there is still one leader, a pointed top and some straight limbs; at 45 years 15 to 17 m, the last round 16 to 19; the photograph has shoots with leaves on the trunk itself and pale new leaves at the tips |
| 86 Crape myrtle | one foot, a fan of stems from it, 6 to 14 instead of 13 to 28 standing apart; leaves from the ground to the top, dark and darkest in the middle; single long shoots stand out of the outline; flower clusters twice as wide and round; in March fewer and shorter brooms | at 40 years the stems grow together for the first 30 to 60 cm, the photograph's stay apart from the ground; some clusters sit inside the crown, the real ones nearly all at the ends; petals are not crinkled |
| 90 Frangipani | leaves hang from every tuft; a fuller, closed crown; fewer flowers and mostly at the edge; 4.1 m (photograph about 4.4 m), 12 stems; a thinner foot | leaves at the foot in most seeds (cause in the engine, below); a few flowers on bare low wood; ours carries fewer leaves in the lower half; in the photograph the stems part at the ground, ours at 10 cm or higher |
| 9 Witch hazel | leaves lie flat in layers with hanging tips, no longer upright; at 18 years 24 m² of leaf (was 34) and 24 stems (was 38); one narrow foot instead of a basket, a fan of long stems, in December fewer cross twigs; 4.8 m at 49 years (photograph over 5 m) | at 49 years the photograph has more and finer leaves on the near side; our stems are thicker there (14 to 15 cm) and part above a short stump; twigs stand in rows like a comb when seen close |
| 174 Chinese windmill palm | each leaf is a fan of its own, joined at its base, deep glossy green with a few yellowish ones; seeds differ from each other; no tall trunk of round knobs any more but dark brown with rough scales; 4.4 m, trunk 25 cm (photograph about 4.5 m and 27 cm) | the soft brown fibre with pale grey stubs in it: no row makes fibre, and stubs and bark share one colour; leaf stalks are dark brown, because they too take the bark's colour, real ones are green; the dead leaves hang as an even skirt, in the photograph on some sides only; no leaf that is half yellow |
| 22 Hawthorn | two new photographs without wind (below); a short trunk with limbs from about 0.8 m, a wide closed dome of flowers down to head height, no bare curling low limbs, dark inside; 6.6 m at 58 years (photograph about 6.7 m) | the top is a little pointed, the real one is round; the real limbs hang in cascades at the outside, ours end nearly level; from below the lower limbs show bare; at 120 years single limbs lie in tiers again |

What moved the rubber tree: `/canopy/rachisArch` -0.5 (the leaf stalk droops; `upward` alone only turns the blade), `upward` -1.5 with `outward` 1, `/element/curl` -0.25;
`lateralPitchHi` -1.2 with `tropismHi` 1.5 and `boughUpturn` -0.8 (the outer wood sinks); `fineShootLenM` 0.08 and `shootOrthotropy` 0.12 (denser);
`transmissionStrength` 0.3 (no yellow light through the leaves).

What moved the crape myrtle: `basalStoolSpread` 1 to 0.6 with `basitony` 0.95 (one foot), `apicalControl` 0.35, `twigReachM` 2 and `caulineStemShare` 0.9 (leaves along
the stems), `twigForkProb` 0.35 with `fineShootLeafM2` 0.09 (fewer, leafier twigs), `pedicel` 0.085 and `petalLength` 0.024 (wide clusters), darker leaf colours.

**Frangipani, leaves at the foot: a cause values cannot remove.** `90-foot.jpg`, two seeds. With `branchRosette` 0 every branch tip loses its leaves and the crown is bare, but the tufts at the foot stay (b10 at 10 years, b31 at 31 years, at the same place). So they belong to the other leaf rule, the one for the ends of stems. Read in the code, not tested by itself: `Tree::stem_apices` (`crates/telperion-core/src/tree.rs`) returns the end of every stem, and `rosette.rs` `crowns()` drops only those cut off; a branch tip gets leaves only while its bud lives (`convert.rs`, the `terminal_alive` check), a stem end is never asked. A stem that stopped at 20 cm decades ago therefore still carries a full tuft. Nine rows were tried (`basalStoolSpread`, `basitony`, `basalBudRelease`, `budStockPerM`, `paAgingRate`, `caulineStemShare`, `axillaryFlush`, `apicalTuft`, crown clearing) and none removes it. `apicalControl` 0.6 does, because the main stem then never stops, but it gives a leader and an almost bare crown (leaf area 48 to 5 m²). What is missing: a stem end should bear leaves only while its bud lives.

**Hawthorn, new photographs.** Wikimedia Commons. Pair: `Crataegus monogyna, Stensbæk Enge 2022 tjørn 1.jpg`, Denmark, 31 May 2022, Hjart, CC BY-SA 4.0, 4624 by 2604. The height of about 6.7 m is rough: a Galloway beside the trunk was taken as 1.25 m at the shoulder. A second, smaller tree stands on its left. Trunk and crown form: `20130527Crataegus monogyna.jpg`, Saarbrücken, 27 May 2013, AnRo0002, CC0, 1500 by 2000, size unknown. The ages are unknown.

## Fourth round, evening of 24 December: the four "not yet"

By values only, at most 8 tries a species, on branch `species/pilot-ten-four`. Large stills: `target/m7/large5/<index>/` of the main checkout (not in git).

| Species | Better now | Still misses |
|---|---|---|
| 22 Hawthorn | each short shoot now ends in a dense, domed, upright cluster of about 30 flowers, about 7 cm wide, and side buds along the wood do the same, so clusters touch along a branch; the outer limbs arch over and sink as in the photograph; a closed, darker green crown; 7.0 to 8.2 m tall at 58 years (photograph about 6.7 m) | at a distance the crown is still evenly white: the rolls merge, because outer branches stand closer together than a roll is wide; flowers also under the branch and in the low crown; some white tufts hang near the foot (seeds 4, 5, 12); trunk 42 to 55 cm, 86 on seeds 5 and 6 |
| 71 Ghost gum | leaves stand in separate billows at the ends of the limbs with bare white limb and sky between; much more leaf inside each billow (1,280 to 2,110 m² on the three trees drawn at 150 years, last round 860 on seed 1); grey olive leaf, no longer fresh green; pale young twigs | the branching changed with it: more and lower limbs, a wider crown (33 to 44 m; last round 29 to 40); 19 to 28 m tall at 150 years for 27; billows less round and less sharply parted than the real ones, on seeds 4 and 5 thin; straight twig ends stand out at 60 years |
| 9 Witch hazel | fewer and crooked stems: 14 to 15 at 49 years on the three seeds drawn (5 to 19 on twelve seeds; last round 24), the long parallel whips are gone, each stem forks sparingly; leaf in layers, 28 to 39 m² on those three seeds (last round 19); 5.2 to 5.7 m tall | the stems join in a short thick foot, in the photograph they stand apart from the ground up; the inside is still easier to see than in the photograph; seed 7 is nearly a small tree on one stem; seed 6 has 22 stems at 18 years |
| 185 Teak | a slim trunk, near even in width, fluted, small foot: 66 to 108 cm on twelve seeds at 140 years, 9 of 12 between 89 and 108 (photograph about 106, last round 154 to 185); it parts into steep leaders, on seeds 1 and 2 almost vertically; low limbs mostly gone; olive-brown leaf with yellow in it; at 60 years 29 to 39 cm (photograph about 42) | often more than three leaders, and the crown opens like a vase, 15 to 28 m wide, where the photograph has a closed round one; leaf sits in sleeves along the limbs; one thin low limb stays on some seeds at 60 years; the young tree is olive-brown too, its photograph is green |

Hawthorn, what the engine lacks. `22-rolls.jpg` is the test: with the same flower rows, a tree with a third of the outer branches (`branchReadiness` 0.9, `twigReachM` 0.3) shows the rolls clearly, and its crown is far too open; one between the two
shows them half. So the flower rows can make the roll, and the leaf and branch rows cannot give a closed crown whose branches stand apart: twigs fill the space evenly between limbs. Two causes have no row:
a side bud flowers all round the wood, by its place in the leaf spiral and one share for the whole shoot (`wood_buds.rs`), where the real one has its flowers on the lit upper side; and the light at which flowering stops is fixed at 10 to 30 % of the best-lit shoots
(`bloom_light.rs`, `NONE` and `FULL`), so a low but fairly lit bough flowers as fully as the top. The second is read in the code and seen in the picture; no test with other limits was made, since that is an engine change.

Ghost gum, what did it: leaf fades out on wood by its thickness, at a rate fixed in the engine (`d_bark_m`, 6 cm), so on long shoots it is strewn along the limb. Shorter fine shoots (`fineShootLenM` 0.05), twigs that reach further out from the trunk (`twigRadialScale` 1, `twigReachM` 1.6), no leaf on the stems
themselves (`caulineStemShare` 0) and more side buds with a weaker next order (`branchReadiness` 2.2, `paStepBranch` 0.3) gather it at the ends. `limbClumping`, whose text promises a rounded leaf mass for each limb, changes nothing in a drawn tree (tried at 0.6; the parameter list says so too).
Drawn at 150 instead of 180 years, because the trunk then has the photograph's 1.41 m (113 to 172 cm on twelve seeds).

Witch hazel, changed after this table was written: bud break is back at the species' own date (`budburst` 0.26, was 0.19), by the host's decision in `a-spring-leaf-is-full-size-within-weeks`. The April pictures carry about half the leaf given above; form and stems are the same but for one stem on some seeds. An eighth try is in `DIFFERENCES.md`.

Witch hazel: 7 tries. Seen at 18 and 49 years on twelve seeds (`9-12.jpg`), none broken. A lower `basalBudRelease` (0.05 to 0.08) did not mend seed 7 and was not taken.

Teak: 8 tries, twelve seeds at 140 and 60 years (`185-12.jpg`), none broken. What is left on all four species, and what each row did: `DIFFERENCES.md`.
