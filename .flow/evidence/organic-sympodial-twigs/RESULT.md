# Result: organic-sympodial-twigs

15 Dec 2026. Branch `feat/organic-sympodial-twigs-3` on `master` at `b722185ae`. This is the fourth result of the spec. The first (checkpoint `e853d255b`) was rejected by the host for elbows and hairline forks. The second (`580dad913`) was rejected by the independent visual gate on 14 Dec 2026 as wire: long thin nearly straight rods. The third (`a3cdb536d`) passed the gate's second round on five species and on the oak's crown, with one defect left: pixel-straight terminal runs and short forks on the maple's and the oak's sky sprays. "Round 3" below is the fix for that defect; every section after it is the record of `a3cdb536d`, and its tables read "this build" for that head.

## Round 3: the gate's one defect

**What changed.** Where wood crooks (the maple, oak, beech, cherry and `ordinary` all the way, the birch 0.41 and the willow 0.23 of the way, needles not at all):

- an internode gives half of itself to its bends, where a bend took an eighth of the shorter internode beside it; the other half stays exactly straight under its spray;
- a joint turns 7° at least, the way it wants to go;
- a shoot of one internode turns at its end, over the last half of its length.

The spruce and the Scots pine are the same to the byte (`generation_digest`), and the spruce's four stills have no pixel different.

**Measured on the tree**, age 40, seed 42, `a3cdb536d` → this build (`organic_twigs`, `report_six`):

| | Japanese maple | Oregon white oak | Silver birch | European beech | Weeping willow | Norway spruce |
|---|---:|---:|---:|---:|---:|---:|
| Shoots of 4 cm or more within a 150th of their length of a straight line | 48.6% → 0 | 46.5% → 0 | 6.8% → 1.4% | 42.1% → 0 | 0.4% → 0.1% | 59.6% same |
| Twig wood drawn in runs of 6 cm or more within 0.4 mm of straight | 84% → 35% | 79% → 29% | 88% → 78% | 82% → 36% | 86% → 79% | 96% same |
| Longest near-straight run of a shoot, cm, median | 8.5 → 6.6 | 8.0 → 6.5 | 16.0 → 13.8 | 8.2 → 6.5 | 21.0 → 19.4 | 19.9 same |
| Most turn within 8 cm of the drawn curve | 32.2° → 27.0° | 33.3° → 28.9° | 22.5° → 22.1° | 29.6° → 27.5° | 24.5° same | 22.5° same |
| Turn of heading per 6 cm window, median and ninth decile | 5.9°, 16.2° → 6.8°, 11.1° | 7.5°, 17.4° → 7.3°, 12.3° | 0°, 9.4° → 3.1°, 8.8° | 7.2°, 17.0° → 7.2°, 11.6° | 0°, 10.4° → 4.2°, 9.8° | 0°, 5.9° same |
| Curve points, full detail | 48,232 → 52,678 | 50,014 → 54,344 | 89,980 → 90,763 | 137,573 → 148,050 | 54,321 → 54,331 | 125,073 same |
| Curve points, coarse floor | 9,219 same | 5,994 same | 10,147 same | 15,786 same | 9,439 same | 30,978 same |
| Whole-tree wood triangles | 206,740 → 257,816 (+25%) | 179,012 → 186,224 (+4%) | 299,040 → 297,632 (−0.5%) | 464,604 → 493,068 (+6%) | 243,228 → 249,688 (+3%) | 357,772 same |
| Close-view wood triangles | 915,884 → 1,319,096 (+44%) | 427,376 → 559,388 (+31%) | 465,328 → 522,496 (+12%) | 1,273,000 → 1,847,872 (+45%) | 948,428 → 1,030,312 (+9%) | 605,428 same |
| Leaf area (leaf counts unchanged) | 20,423 → 19,681 (−3.6%) | 30,675 → 30,690 | 37,190 → 37,177 | 55,122 → 53,931 (−2.2%) | 22,910 → 22,893 | 62,250 same |

The ninth decile of the turn per 6 cm window fell on the three stiff broadleaves: the same turn is drawn over a longer arc. The criterion asks for 10° or more and the maple reads 11.1°.

At their own preset ages, `a3cdb536d` → this build: leaf counts unchanged on all twelve presets; leaf area `ordinary` −1.5%, Japanese maple (age 48) −3.5%, Yoshino cherry −3.7%, Laurelin −0.5%, Telperion +0.1%; curve points `ordinary` +7.6%, maple +9.0%, cherry +7.1%, Telperion +8.9%, Laurelin +3.4%; Scots pine, Norway spruce and date palm the same to the point.

**Pixels.** The gate measured four features on the two sky sprays. The same features on the same cameras, traced along the twig's centre line in the still from end to end:

| Feature | `a3cdb536d` (gate) | This build |
|---|---|---|
| Maple, central Y fork, left arm | 205 px within 0.28 px | 215 px, 6.5 px off straight |
| Maple, central Y fork, right arm | 147 px within 0.39 px | 263 px, 8.9 px |
| Oak, right-hand diagonal | 366 px within 1.36 px | 399 px, 6.5 px |
| Maple, upper-left diagonal | 269 px within 0.46 px | its last 349 px, 2.7 px; the whole 476 px, 8.5 px |

**The maple's upper-left diagonal is the one that still reads straight.** Its two joints turn 14° and 16°, but both turn mostly in the line of sight of that camera, so its last 270 px still lie within one pixel of a line. No rule of the wood can promise a turn across every camera.

Every run of drawn wood in each frame, the wood projected through the still's own camera (matched to the still: 99.6% to 100% of the projected samples fall on twig pixels):

| Runs of 150 px or more | `a3cdb536d` | This build |
|---|---|---|
| Oak sky spray, within 1 px of straight; longest | 29; 326 px | 22; 256 px |
| the same, within 0.5 px | 29; 306 px | 16; 248 px |
| Maple sky spray, within 1 px; longest | 26; 314 px | 9; 270 px |
| the same, within 0.5 px | 24; 298 px | 7; 187 px |

**Runs of 150 px within a pixel remain, and will while a spray needs straight wood.** That camera stands 1.05 to 1.6 m from the twigs it frames, a quarter of a millimetre a pixel at the nearest. The straight half of a 9 to 13.5 cm internode is 4.5 to 6.9 cm, 150 to 250 px there by itself. What is left on the oak is those seats in the foreground, each between two visible bends.

**Seen.** All 30 stills rendered again on this build: `/tmp/telperion-gallery/organic-sympodial-twigs/after/`, also `/tmp/twigs3/after-r4/` and `/tmp/twigs3/after-final/` (checksums `/tmp/twigs3/after-final.md5`). The stills the gate's second round saw are kept in `/tmp/telperion-gallery/organic-sympodial-twigs/round2-a3cdb536d/`. Sheets: [`sky-spray-round3.jpg`](./sky-spray-round3.jpg) and [`macro-bare-round3.jpg`](./macro-bare-round3.jpg), `a3cdb536d` left of this build. I viewed all 30: both sky sprays at full size, both bare macros, the bare close-ups of the beech, birch and willow and the close-ups in leaf of the maple, oak and beech, each beside its still of `a3cdb536d`; and, after review round 10 asked (S16), the other 16 on two sheets beside their stills of `a3cdb536d`: the five broadleaves whole and bare, the maple's and the oak's bare close-ups, the birch's and the willow's close-ups in leaf and both macros in leaf. Those 16 show the same crowns, and nothing floats.

- **Oak sky spray.** The central spray flows: its leader and both side shoots are long S curves where they were three straight pieces each, and the spur at the upper middle turns at its end. The right-hand diagonal bows. The short spur at the left of centre and the thick foreground shoots still read as straight pieces between their bends.
- **Maple sky spray.** Both Y forks curve, arm by arm, and their tips turn. The long upper-left diagonal and the thick shoot crossing the lower middle still read as nearly straight lines.
- **Macros, bare.** The oak's twigs wave where they were jointed; the maple's fan is the same fan with softer lines. No elbow in either.
- **Beech, birch, willow, bare close-ups.** The same crowns. The birch's and the willow's arches are unchanged to the eye; no corner.
- **In leaf.** The maple, oak and beech keep their form and density; I could not see the maple's 3.6% or the beech's 2.2% of leaf area.
- **Spruce.** No pixel different in its four stills.
- **Still short of the reference:** flat-cut tips, no buds, smooth even tubes, and the maple's long thin runs. The gate left the tips and the maple's reach to later specs.

**The cost is not modest at a close view.** The host asked that wood triangles grow modestly. Whole-tree they grow 3% to 6% on four species and fall on the birch, but 25% on the maple, where nearly half the shoots are one internode and each gained a node. At a close view they grow 44% on the maple, 45% on the beech and 31% on the oak. The tessellator cuts an arc by its length times its turn, and half of every internode is now an arc. Scaling the rule by how far wood crooks kept that off the willow, the birch and the conifers; on the stiff broadleaves it is what the curve costs.

**After review round 10** (`NEEDS_WORK` on `be70ed628`: one blocker, three to fix). None of what follows moves a shipped tree: `generation_digest` of the seven presets below is the same to the character as on `be70ed628`, and the twelve presets' leaf counts, leaf areas, curve points and runs are the same to the unit, so the 30 stills stand.

- **S13, a turned end could undo the ground's clearance.** The end of a shoot of one internode took its turn after the shoot had been levelled off, so an 8 cm shoot 20 cm over the ground could point its tip back under 22 cm. The end's heading is now levelled off as a joint's is, from the corner it turns about (`twigs::bud_heading`). `a_turned_end_stays_over_the_ground` sweeps three lengths, three degrees of crook, heights from under the clearance up, slopes and three wanted headings.
- **S14, a turned one-internode fork counted as jointed.** The test's fork measure counted any fork whose points turn; a fork of one internode turns once, at its end. `jointed` now asks for a second turn or none. The birch reads 8,206 of 8,278 forks jointed (99.1%), where the looser count read all of them; the other five are unchanged.
- **S15, the end is drawn half-way to its turn.** A curve is drawn into its last point along its last chord (`surface/frames.rs`), so a tip asked to turn 0.3 rad ends 0.15 rad off its internode. That is now what the code, the spec and the test say: the test reads the emitted chord. Drawing the whole turn needs a third node on every spur, which is the triangles this round already could not afford, or a tangent rule in `surface/`, which this build may not touch.
- **S16**, the stills not yet viewed: above, in "Seen".
- **Found by the workspace run, mine: needles on wood that crooks lost their seats.** No shipped preset is there (a larch would be). A needled shootlet is rigid, `foliage_pack` gives it only a span 0.95 times its length or more, and it was sized to a whole internode, of which crooking wood now keeps half straight. An oak of age 10 asked for needles all the way (`sectionRoundness` 1) bore 1 shootlet where `a3cdb536d` bore 618. The shootlet is now sized to the straight half by degree of crookedness (`twig_steer::seat_share`, 1 on needled evergreens, so the spruce and the pine are untouched), and that oak bears 704. `needles_on_wood_that_crooks_keep_their_seats` was red at 1 against 198 and is green.

**Verification, on this build.**

- `generation_limit_guard` 2 passed; `telperion-render --lib compile_size` 2 passed; `--lib twig attachment mesh_detail spray foliage_pack` 53 passed; `organic_twigs` 6 passed with its report; `cargo test --profile ci -p telperion-core --no-default-features --lib` 175 passed.
- Contact: every twig rooted and every spray seated within 0.5 mm at full detail and at the coarse floor, at unchanged bounds (`twigs_and_leaves_maintain_exact_spatial_contact`).
- The whole workspace under the gate's nextest profile, run directly inside the queue as below: on `bd15187a6`, 1,234 run, 1,230 passed, 4 failed, 60 skipped, 242 s, the four being the three GPU tests and the core test in the next two points; on `a98a62edd`, with that core test's check changed, 1,231 passed and 3 failed, 218 s, the three GPU tests. `679e0294e` changes one line of that one check, which I ran by name: it passes.
- **Three GPU tests in `crates/telperion-render/tests/` fail locally, two of them moved by this build.** All three are skipped in CI, and that folder is not this build's to touch (host, 14 Dec 2026). `forest::batched_forest_…` reads 15 draws against 14, as on `master`. `prefix_lod::crown_coverage_is_preserved_across_prefixes` reads 1.310 at the oak's 25% prefix against 1.30 (1.307 on `a3cdb536d`). **New with round 3:** `thinning::a_crown_of_small_leaves_draws_fewer_and_covers_the_same`, `ordinary` thinned at 80 px, covers 0.0565 of the frame against 0.0464 at full count, 21.8% over against a bound of 20%; on `a3cdb536d` it read 0.0560 against 0.0470, 19.1%. The full crown covers 1.3% less with the same leaf count, as its leaf area fell 1.5%.
- **One core test failed in that run, and it runs in CI; its check is changed with the host's word (15 Dec 2026, commit `06bd8c62d`), and it passes.** `grow::tests::incremental_growth_session_and_within_year_unfolding` failed at its check that the foliage count has no step at `sectionRoundness` one half. It asked that the count move under 5% between 0.49 and 0.51, and read 5.14% (1,360 to 1,291 about 1,342). There is no step: on a grid of hundredths from 0.40 to 0.60 no neighbouring pair differs by more than 52, and the 0.02 across one half moves 17 more than the mean of the 0.02 either side, 1.3% of the count. The count falls from 3,004 to about 700 across the walk, about 60 per 0.02 near one half, so the 5% bounds that fall and its rounding to whole shootlets: `a3cdb536d` reads 3.96% at the tested place and 5.2% between 0.42 and 0.44. The test is outside this build's list, so I asked the host, who approved a check that reads the step against the fall either side of it: 1.3% here, 0.7% on `a3cdb536d`, under the same 5%.
- Review, `gpt-6.3-astra` on Main Codex: round 10 `NEEDS_WORK` on `be70ed628` (S13 to S16, above). The host allowed two rounds on this fix. Round 11 `NEEDS_WORK` on `a98a62edd`: S13, S14 and S16 resolved, S15 accepted as documented, and one new finding, S17: the changed continuity check took each fall of the count as an absolute value, so a count rising against the fall at one half read as no step. Each fall now keeps its sign (`679e0294e`, by itself, with the host's word); the reviewer's walk reads 10.8% and fails, this build 1.3%. The host allowed a twelfth round for that line, and round 12 is `SHIP` on `679e0294e`, with no new finding. The commit after it changes `.flow/` only, so it was not reviewed again.
- **The visual gate's third round passed** (`s-949`, `VISUAL_QA: PASS`, as the host reported it on 15 Dec 2026), on the stills of `be70ed628` in `/tmp/telperion-gallery/organic-sympodial-twigs/after/`. No shipped tree has changed since that commit (digests and counts above), so those stills are this head's.

## Outcome

A broadleaf's carried twigs are now jointed every 9 cm, fork into compact shoots that fork again into spurs, are two to three times as stout for their length, and leave thick wood through a collar. On the maple, oak and beech the median run of near-straight wood fell from 14 to 15 cm to 8 cm, the median shoot from 77 to 110 diameters long to 32 to 39, and 38% to 44% of all shoots are spurs of 10 cm or less where there were none. The willow and the birch keep their arches with shorter straight runs. The spruce and the Scots pine keep their look: their stills show no difference from `master` that I can see, the spruce drawing 2.5% more sprays and 8% more whole-tree wood triangles, the pine 0.7% fewer sprays.

It is nearer the reference and not there. The oak reads as crooked woody twigs with spurs. The maple still reads as a dense fan of fine jointed lines. Every twig is straight between its nodes, because a rigid spray needs straight wood under it, and at a frame 40 cm across that shows ("Seen").

The cost is wood. Against the rejected build, whole-tree wood triangles rise 30% to 38% on the oak, birch, beech and willow and fall 6% on the maple. **Against `master` they rise 46% (willow) to 162% (beech).** The willow's leaf area is 4.7% under the rejected build's and 6.3% under `master`'s.

## Measured, age 40, seed 42

`cargo test --profile ci -p telperion-core --test organic_twigs report_six -- --ignored --nocapture`. Every shoot is measured from its own collar to its tip. Form rows are the rejected build → this build; `master` was not measured with them. Cost rows are `master` (`d834c2460`, the same at `b722185ae`) → rejected → this build.

| | Japanese maple | Oregon white oak | Silver birch | European beech | Weeping willow | Norway spruce |
|---|---:|---:|---:|---:|---:|---:|
| Longest near-straight run of a shoot, cm, median | 14.3 → 8.5 | 14.6 → 8.0 | 26.0 → 16.0 | 15.4 → 8.2 | 52.1 → 21.0 | 19.7 → 19.9 |
| the same, ninth decile | 20.1 → 11.0 | 20.7 → 11.6 | 35.4 → 21.7 | 22.3 → 11.0 | 61.2 → 32.9 | 31.5 → 31.7 |
| the same, longest in the tree | 42.2 → 36.6 | 49.0 → 34.0 | 72.2 → 50.3 | 66.1 → 31.0 | 163.9 → 90.5 | 81.0 → 81.0 |
| Turn of heading per 6 cm window, median | 2.5° → 5.9° | 0° → 7.5° | 0° → 0° | 0° → 7.2° | 0° → 0° | 0° → 0° |
| the same, ninth decile | 10.5° → 16.2° | 9.1° → 17.4° | 12.8° → 9.4° | 8.5° → 17.0° | 14.4° → 10.4° | 6.3° → 5.9° |
| the same, most | 20.7° → 22.3° | 19.6° → 23.3° | 30.4° → 22.1° | 17.9° → 22.9° | 35.7° → 24.5° | 17.1° → 17.2° |
| Length over base diameter, median | 110 → 39 | 77 → 32 | 168 → 116 | 97 → 38 | 231 → 208 | 93 → 94 |
| the same, ninth decile | 244 → 99 | 190 → 69 | 410 → 266 | 242 → 90 | 579 → 537 | 167 → 168 |
| Tip diameter, median, mm | 1.53 → 2.44 | 2.17 → 2.84 | 1.29 → 1.61 | 1.77 → 2.74 | 1.20 → 1.66 | 2.16 → 2.16 |
| Twig node diameter, median and thinnest, mm | 2.50, 2.27 | 3.51, 2.70 | 2.31, 1.39 | 2.98, 2.64 | 2.11, 1.49 | 2.16, 2.16 |
| Shoots off a limb, off a shoot, off a fork | 2,477 5,229 0 → 2,477 4,874 1,834 | 1,795 4,279 0 → 1,795 5,679 1,864 | 3,207 6,103 0 → 3,207 7,887 1,103 | 4,705 11,817 0 → 4,705 15,620 4,594 | 2,494 309 0 → 2,494 667 11 | 11,499 21,494 0 → 11,499 21,527 0 |
| Their median lengths, cm | 50 22 → 31 12 6 | 51 23 → 48 11 4 | 96 44 → 98 35 14 | 55 25 → 52 12 5 | 141 68 → 141 57 31 | 48 21 → 48 21 |
| Share of shoots 10 cm or less (spurs) | 0.1% → 38.5% | 0 → 44.2% | 0 → 2.1% | 0 → 38.0% | 0.2% → 0.2% | 1.9% → 1.9% |
| Most turn within 8 cm of a shoot | 27.6° → 30.5° | 28.9° → 31.7° | 36.0° → 22.5° | 25.0° → 30.2° | 46.5° → 24.5° | 23.1° → 22.5° |
| Shoots of 15 cm or more bowing under 1% | 1.3% → 0.8% | 1.7% → 0.3% | 0 → 1.7% | 2.9% → 0.3% | 0 → 0.1% | 59.6% → 59.8% |
| Median bow of a primary, of length | 0.081 → 0.058 | 0.068 → 0.062 | 0.157 → 0.153 | 0.063 → 0.050 | 0.180 → 0.216 | 0.051 → 0.048 |
| Curve points, full detail | 29,122 → 45,970 → 48,232 | 21,010 → 35,160 → 50,014 | 46,904 → 59,531 → 89,980 | 57,213 → 98,285 → 137,573 | 30,515 → 30,115 → 54,321 | 129,893 → 125,065 → 125,073 |
| Curve points, coarse floor | 9,219 all three | 5,994 all three | 10,147 all three | 15,786 all three | 9,439 all three | 30,978 all three |
| Whole-tree wood triangles | 135,640 → 219,488 → 206,740 | 82,076 → 135,908 → 179,012 | 160,384 → 218,696 → 299,040 | 177,228 → 337,020 → 464,604 | 166,020 → 187,252 → 243,228 | 332,496 → 357,092 → 357,772 |
| the same, against `master` | +52% | +118% | +86% | +162% | +46% | +8% |
| Foliage instances | 20,665 all three | 30,711 all three | 37,288 all three | 55,889 all three | 24,880 all three | 44,521 → 44,863 → 45,625 |
| Leaf area (sum of squared scale) | 20,685 → 20,672 → 20,423 | 30,615 → 30,646 → 30,675 | 37,062 → 36,245 → 37,190 | 55,920 → 55,139 → 55,122 | 24,461 → 24,033 → 22,910 | 60,725 → 61,248 → 62,250 |
| Build, s | 0.065 → 0.084 → 0.084 | 0.046 → 0.055 → 0.064 | 0.071 → 0.082 → 0.121 | 0.115 → 0.144 → 0.212 | 0.077 → 0.073 → 0.099 | 0.181 → 0.174 → 0.187 |

The first two build times of each cell are medians of five from the earlier results; the last is one run on a machine busy with other builds.

Rows that move the wrong way and are kept:

- **The wood.** Nodes at 9 cm for 17, two more orders of shoot and a collar. The maple alone fell, its leaders ending in their pairs. What it would take to spend less is under "Open".
- **The willow's leaf area, 6.3% under `master`.** Its whips are laid node by node where they arch, and a long willow spray is shrunk to the short straight wood there.
- **A stiff primary bows less from its chord** (0.081 → 0.058 on the maple). It no longer sweeps one way; it crooks about its line, which the turn-per-window rows show instead.
- **The stiff broadleaves turn 2° to 5° more within 8 cm.** The bound is 32° and the oak is at 31.7°.
- **The spruce draws 1.7% more sprays** than the rejected build; its wood is the same to eight points.

At their own preset ages (`master` → this build, seed 42): Scots pine 33,364 → 33,137 sprays, leaf area 42,022 → 41,425 (-1.4%); `ordinary` the same count, area -1.4%; Yoshino cherry the same count, area -1.9%; weeping willow (age 51) the same count, area 36,625 → 34,151 (-6.8%); Japanese maple (age 48) area -1.1%; Telperion +0.2% and Laurelin -0.3%; the date palm, which has no carried twigs, unchanged to the point. Curve points about double on every broadleaf preset (`ordinary` 20,506 → 50,422, cherry 15,647 → 37,079, Telperion 135,328 → 262,700, Laurelin 191,044 → 400,376).

**The Scots pine was nearly shipped 16% thinner.** It is the one preset between one and five leaf years (three). With leaf persistence running to five years it was laid half as stiff leafy wood and drew 27,874 sprays. Persistence is whole at three years now (`747a93fe2`); it drew 33,144 then, and 33,137 since its forks leave by the phyllotaxis. Found by the all-preset line above, not by any test (`FRICTION.md`).

Measured and not taken: nodes at 8 cm (straight run 7.3 to 7.7 cm at the median, 7.1% to 8.5% more whole-tree triangles than at 9 cm, no difference at a 1 m frame), and a crook gain of 1.6 (median bow 0.054 → 0.055).

## Seen

RTX 3080, 1024×1024, seed 42, each preset at its own age, `--no-figure`. Stills: `/tmp/telperion-gallery/organic-sympodial-twigs/after/`, 30, also in `/tmp/twigs3/after-r3/` with checksums in `/tmp/twigs3/after-r3.md5` (the shared directory was overwritten by another session once; it matched its checksums when this was written). All 30 were rendered again after review round 5, and the willow's, the spruce's and the birch's after rounds 6 and 7 on the final head. Against the stills of `747a93fe2`, before those rounds: 18 of the 30 are the same to the byte, the birch's differ in up to 4 pixels, the willow's in up to 35, and the four spruce stills in 0.8% to 1.6% of their pixels, scattered over the whole tree. The spruce's last change moved its sprays by one and its pixels by 0.7% to 1.3%; I take that for the camera's framing following the tree's bounds, which I did not measure. `before/` holds `master`'s 28 and `/tmp/twigs3/after-r2/` the rejected build's.

- 28 as before: `<preset>-{whole,bare,closeup-bare,closeup-whole}.png` at the default camera and `{"fill":2.2,"targetHeight":0.72}`, and `{oregon-white-oak,japanese-maple}-macro-{bare,whole}.png` (`fov` 20, `distance` 3.0, `elevation` 4; oak `azimuth` 115 `targetHeight` 0.86, maple 250 and 0.8).
- 2 new: `oregon-white-oak-spray-sky-bare.png` (`{"azimuth":90,"elevation":-20,"targetHeight":0.97,"fov":14,"distance":1.6}`) and `japanese-maple-spray-sky-bare.png` (`azimuth` 0, `targetHeight` 0.95, the rest the same). The frame is about 40 cm across at the tree's axis. The camera looks at a point on the axis from 20° below, so the spray in frame is the one that happened to stand clear there, chosen from about twenty candidates.

Sheets beside this file: [`macro-before-after.jpg`](./macro-before-after.jpg) (`master`, rejected, this build; oak and maple, bare then in leaf), [`sky-spray.jpg`](./sky-spray.jpg) (the reference photograph, the oak, the maple), [`closeup-bare-before-after.jpg`](./closeup-bare-before-after.jpg) and [`closeup-whole-before-after.jpg`](./closeup-whole-before-after.jpg) (`master` left of this build), [`whole-tree-before-sheet.jpg`](./whole-tree-before-sheet.jpg), [`whole-tree-after-sheet.jpg`](./whole-tree-after-sheet.jpg), [`scots-pine-closeup-before-after.jpg`](./scots-pine-closeup-before-after.jpg).

I viewed every one of the 30 stills of this build, at full size or on these sheets, the rejected build's macros beside them, and the two sky sprays beside `S4-robur-frosted-twig-spray.jpg`. What they show, the shortfalls first:

- **Against the reference, both sky sprays fall short.** The photograph's twig is stout and knobby: a thick axis, spurs 2 to 4 cm long that curve up and end in swollen buds, bark relief throughout. The oak spray here has the pattern (a leader that changes direction at its forks, spurs to one side, tips turned up) drawn in smooth even tubes a third as thick for their length, with straight spurs, flat ends and no buds. Its longest stretch crosses a third of the frame in four internodes that read as nearly one line.
- **The maple sky spray is a fork diagram.** Y forks at opposite pairs and a visible turn at each node are right for a maple, and are what changed. But the internodes are straight, thin and even, and the lower half of the frame is a mesh of such lines. Closer to the top shoots (`/tmp/twigs3/sky5/japanese-maple-0.97-270.png`) single internodes fill the frame as straight rods.
- **Maple macro, bare: improved, still fine lines.** Against the rejected build there are Y forks, fewer long leaders, stouter wood and less of a quill fan. The crown top still reads as a dense tangle of thin lines radiating from the limbs. I would not be surprised if the gate says "needles" of it again.
- **Oak macro, bare: the clearest gain.** The rejected build's long hairlines are jointed twigs that change direction, carry short spurs and stand visibly thicker. Three or four long shoots at the frame's right still run nearly straight for 30 cm.
- **Beech close-up, bare.** The outer crown reads as flat zig-zag sprays with short side shoots, where it read as antennae.
- **Willow close-up, bare.** Smooth arches over the top, no polygonal corner. One short upright shoot stands above the crown at the right of the whole-tree stills.
- **Birch.** Hanging arcs as before, more of them forked.
- **In leaf.** All six crowns keep their form and density on the whole-tree and close-up sheets; I found no floating leaf in the two macros in leaf. The willow's curtain is no thinner to the eye for its 6% of area.
- **Spruce and Scots pine.** No difference I can see from `master`. Their forks leave by the phyllotaxis since review round 5, where they left by a keyed side: I viewed the spruce's four stills and the pine's two close-ups beside those of `747a93fe2`, and the spruce's again after the level-off arc widened to 1.13 m in round 7, and could not tell them apart in form or density.

## Found, not changed

- **Structural limb tips end in a hook**, in wood of radius 4.3 mm or more, the same on `master` (the first result measured 159 windows over 60° within 6 cm on the oak). It needs its own spec.
- **A needled tree with almost no twig reach loses sprays.** Measured on the first build and not again on this one: the spruce of `attachment_tests` with `twigReachM` walked to 0.05, seed 101, age 50, drew 2.8% fewer sprays with its forks and half with them turned off. No shipped preset is near it.
- **A twig's first edge runs inside its bearer**, 1.7 cm at the median, the same on `master`. Every measurement above starts at the twig's own first node.

## `generation_digest`, seed 42, on the round 3 build

The spruce's and the Scots pine's lines are those of `a3cdb536d`, to the character.

`DIGEST_SEEDS=42 cargo run --profile ci -p telperion-render --example generation_digest japanese-maple oregon-white-oak silver-birch european-beech weeping-willow norway-spruce scots-pine`:

```json
{"fieldOnly":{"field":"e9ac4ec902ef5791","leaves":"669b18c6d2d9c95b","plan":"ae8efaf884c969dc"},"mesh":"3abd69aa25f8e96d","pipeline":{"element":"d42e289733e5675b","field":"e9ac4ec902ef5791","leaves":"342da60e2ea146eb","plan":"ae8efaf884c969dc","structure":"35715ba836456c5b","tree":"89828240c0351fe8","wood":"b32180ab5909c361"},"preset":"japanese-maple","seed":42}
{"fieldOnly":{"field":"007fb4a3589a3911","leaves":"669b18c6d2d9c95b","plan":"4463c2b21da9fb91"},"mesh":"83da449b3561cb10","pipeline":{"element":"945ecfc269e49590","field":"007fb4a3589a3911","leaves":"758c807c2f2604a1","plan":"4463c2b21da9fb91","structure":"207c87f40d39637d","tree":"5e34664342d8bc6f","wood":"94777705a8b2d357"},"preset":"oregon-white-oak","seed":42}
{"fieldOnly":{"field":"d897e004b0d85e7f","leaves":"669b18c6d2d9c95b","plan":"7105214053df49e4"},"mesh":"c928b6ba2facdbe4","pipeline":{"element":"4b17408867ca784a","field":"d897e004b0d85e7f","leaves":"ca88aaadb227d3b4","plan":"7105214053df49e4","structure":"8e8aa58ab65f97e6","tree":"ef9e6b62db33431f","wood":"8c423ad0911260d4"},"preset":"silver-birch","seed":42}
{"fieldOnly":{"field":"4c66c1c8e6501c31","leaves":"669b18c6d2d9c95b","plan":"80612d30caa8f20f"},"mesh":"aceb5b64c521c9cb","pipeline":{"element":"cc426214d961f9aa","field":"4c66c1c8e6501c31","leaves":"1b0bf0dd73940b18","plan":"80612d30caa8f20f","structure":"16dd3fa8c37f9df3","tree":"ca114430efe90040","wood":"a7954ede7fa308d0"},"preset":"european-beech","seed":42}
{"fieldOnly":{"field":"41a82a99857d37da","leaves":"669b18c6d2d9c95b","plan":"51ce8fbdae97a14b"},"mesh":"4be3557315d8ecb7","pipeline":{"element":"74b7719af8455361","field":"41a82a99857d37da","leaves":"994b8e0f2bfff4d6","plan":"51ce8fbdae97a14b","structure":"8ae61f424e3d4733","tree":"665445b32f562833","wood":"480a88a58ea5c37e"},"preset":"weeping-willow","seed":42}
{"fieldOnly":{"field":"bae0b7f0fdd0a9dc","leaves":"669b18c6d2d9c95b","plan":"72e4eb6aa71a8743"},"mesh":"38434d639f25a3a4","pipeline":{"element":"a135b818ba6cb724","field":"bae0b7f0fdd0a9dc","leaves":"203bd7d4eeebc8dd","plan":"72e4eb6aa71a8743","structure":"e388a0e409637eb8","tree":"c0350c1316114daa","wood":"763fddbd54bed226"},"preset":"norway-spruce","seed":42}
{"fieldOnly":{"field":"ac3a48060a3b02f6","leaves":"669b18c6d2d9c95b","plan":"968571e19d1a8a75"},"mesh":"e1130f46a0e78f0c","pipeline":{"element":"825b394f6f3ad976","field":"ac3a48060a3b02f6","leaves":"e5ac328fe267c014","plan":"968571e19d1a8a75","structure":"f39317ff32f3a48e","tree":"2cb415340592a518","wood":"a425e2b9e082073e"},"preset":"scots-pine","seed":42}
```

## Verification

On the final head: thirteen commits on the rejected `580dad913`, seventeen on `master` at `b722185ae`.

- `cargo fmt --all -- --check` clean; `generation_limit_guard` 2 passed; `telperion-render --lib compile_size` 2 passed; `organic_twigs` 4 passed and its report; `--lib twig attachment mesh_detail spray foliage_pack` 50 passed.
- The whole workspace under the gate's nextest profile, run directly inside the queue (`telperion-heavy 8 --threads 4 -- cargo nextest run --no-fail-fast --cargo-profile ci --workspace --profile gate`) on `b1d5e86ae`, the last commit that changes code: 1,230 run, 1,228 passed, 2 failed, 60 skipped, 282 s. The run before it, on round 5's code, had a third failure of mine: `generation_limit_guard` named two clamps I had not classified (`FRICTION.md`).
- One test changed after that run, in `575cefa94`: the bound test took its traits from a module built only with the `geometry` feature, so the core's lib tests did not compile without default features (review round 8, S12; reproduced, then fixed). `cargo test --profile ci -p telperion-core --no-default-features --lib`: 175 passed.
- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`, on `575cefa94`, the last commit that touches `crates/`: the package check ran its 30 s and the node suite its 557 tests without failing, and the core without geometry passed (175 tests). Its test run reran the last failed set first, the two tests below, and ran no suite after them; the direct run above stands in for it.

**The local gate is not green.** Both failures are in `crates/telperion-render/tests/`, which this build may not touch (host, 14 Dec 2026: documented here, fixed separately). Both need a GPU and are skipped in CI.

- `forest::batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low`: 15 draw calls against a bound of 14, the same on `master`.
- `prefix_lod::crown_coverage_is_preserved_across_prefixes` **now fails at a different bound, and by this build's doing.** At a 25% foliage prefix the oak covers 1.307 times its full crown against a bound of 1.30; the test stops there. On `d834c2460` it reads 1.271 at 25% and 1.499 at 6% (bound 1.50), for the beech 1.193 and 1.499. The rejected build failed at the beech's 6% (1.517). The oak's full-crown coverage in that view fell from 0.0508 of the frame to 0.0471 (-7%) with its leaf area unchanged. The cause was not measured; the likely one is that more of its leaves sit on short spurs and overlap. So the bound is not only tight on its base; this build moves the reading by 0.036.

Review, `gpt-6.3-astra` on Main Codex: rounds 1 and 2 `NEEDS_WORK`, round 3 `SHIP` on `cad2e5552` (the rejected build), round 4 `NEEDS_WORK` on `fd96b6312` (S7 to S10), round 5 `NEEDS_WORK` on `a0a4c7895` (S9 and S10 resolved; S7 and S8 open), round 6 `NEEDS_WORK` on `181aaa709` (S7: an internode longer than the one before it; S8: a fork's side under pure needles), round 7 `NEEDS_WORK` on `fa0f92a35` (the decline of S8 accepted; S7: rounding lays an internode longer than meant), round 8 `NEEDS_WORK` on `631271d5d` (S7 resolved on a proved bound; S12: the new test did not build without geometry, fixed in `575cefa94`). Round 8 was the cap; the host allowed a ninth for S12 (15 Dec 2026), and round 9 is `SHIP` on `cdddffc5a`, with no new finding. The commit after it changes this sentence only, so it was not reviewed again. The QA stage is skipped: a generator spec with nothing UI-observable to drive.
