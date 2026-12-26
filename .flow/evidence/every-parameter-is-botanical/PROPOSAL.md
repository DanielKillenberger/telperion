# Proposal: keep the causes, take out the drawing

Drafts for specs, ranked. The evidence is in `AUDIT.md`; nothing here is decided. "Before 1.0" marks what removes or renames a public parameter or changes what a saved family grows into.

The order follows two questions: how much does the item falsify "every tree is grown", and how soon does it bite when somebody mixes two species? A rule written in metres, or fitted to one species, bites at once in between.

| # | Item | Falsifies | Bites | Shipped species | Cost | Before 1.0 |
|---|---|---|---|---|---|---|
| 1 | Clear trunks from shade, not from a share of height | most | at once | nearly all change | large | yes, 2 rows go |
| 2 | Delete the hidden sine, calendar and wall devices of the wood | much | soon | small, spruce wider | small | output only |
| 3 | A tip gives up by vigour, not by branch order; no crown ceiling | much | at once | oak must be refitted | medium | yes, 3 rows go |
| 4 | Leaves and twigs taken away or added after growth | much | soon | leaf mass changes | medium to large | yes, about 12 rows go |
| 5 | Boughs rise by set-point and weight, not by distance from the trunk | medium | soon | spruce, pine | medium | yes, 2 rows go |
| 6 | Rows that do nothing or live among the wrong things | little | at once in an editor | none | small | yes, names |
| 7 | One fixed template for every leaf, fruit and cedar spray | medium | at once | maple, cherry, conifers | medium | some rows |
| 8 | Bark, colour and roots: remove what follows the lamp or the list | medium | soon | looks only | medium | yes, about 20 rows |
| 9 | Wind from the wood's own stiffness, weight and leaves | medium | soon | motion only | medium | output only |

## 1. Clear trunks come from shade

**Now.** `crownClearFrac` names a share of the tree's height and makes leaves below it 4 to 15 times dearer, so branches there starve. It is an outline. On the oak it does not land on the share it names, and past about 0.6 the crown comes down again.

**Cause.** Lower branches die when neighbours or the tree itself shade them. The grower has this already: its light, its branch accounts, and neighbour crowns that only the engine session and the web forest use. With the rule off and neighbours 5 or 3.5 m away, the leaf mass starts at 3.0 and 4.8 m on birch (0.9 alone, 2.5 with the rule), and at 3.3 and 4.3 m on beech (0.2 alone, 1.4 with the rule). The spacing moves it by degree.

**Draft.** Give a tree a place to stand: neighbour distance as a setting of the site, beside age and seed, reachable from a family file, the harness and the Studio. Remove both rows, the seed's extra clearing (`engine.rs:222`) and the lift of the fork-height gate (`sinks.rs:120`).

**Shipped species.** Open-grown trees keep lower branches, as open-grown trees do: oak crown edge 2.6 to 1.4 m, pine 4.6 to 0.9, Telperion 9.5 to 2.9 and 5 m shorter. Pictures that need a clear trunk name a stand. Neighbours also narrow the crown and cut leaf area, so each preset is judged again.

**Unknown.** Whether shedding alone gives the pine its bare trunk. At 3.5 m its crown starts at 3.1 m, not 3.9.

## 2. Delete the hidden devices of the wood

| Device | Where | What removing it did |
|---|---|---|
| Sine S-curve in every trunk | `propose.rs:421` | Heights within 0.5 %, birch lean 4.5° to 3.2° |
| Tier rhythm from year 5 | `propose.rs:821` | Oak leaf area 8 % lower, birch 0.7 m narrower |
| Year switches on trunk branches | `propose.rs:886` | Not tested alone |
| Leader hesitation above 2.8 m | `sinks.rs:196` | Birch and oak about 0.2 m taller |
| Reach wall of conifers | `pass2.rs:257` | Spruce 9.7 to 12.8 m wide, still a cone |
| Second and third count of the brighter side | `sinks.rs:177`, `pass2.rs:156` | Not tested alone; with the first count off as well, little |
| Sine waves in drawn twigs | `twig_steer.rs:396` | Nothing visible |

All in `crates/telperion-core/src/pipeline/grow/`. Real causes that stay: `wanderRadPerM` for crooked stems, the light field for the brighter side, the yearly climate draw for good and bad years, `apicalControl` for the cone. The leader hesitation is the one device here with a real event behind it, a lost top bud. Its gates go now, or it waits until that event has a cause ("missing causes" 4).

**Cost.** Mostly deletion. No public name changes, but every seeded tree does. The spruce needs its width refitted, best together with item 5. **This is the cheapest gain in the list.**

## 3. A tip gives up by vigour

**Now.** `sympodialOrderDecay` cuts the chance that a tip dies by its branch order squared. Order is a label a tree does not know. It still carries the oak: without it, 10.4 m become a 6.3 m mop, because nothing then holds back abortion on the side branches; age and height still act. `crownArrest` lowers a drawn ceiling at a height in metres and does the reverse of its name on birch and oak. `apicalRelaxHeightM` is a third line in metres.

**Cause.** A weak, shaded or short shoot loses its tip more or less often than a strong one; the grower knows each shoot's vigour. The top flattens when height slows water, which `heightScale` already does.

**Draft.** Make abortion depend on the shoot's own vigour and remove `sympodialOrderDecay`. Remove `crownArrest`: 0.1 m or less on maple, beech and cherry; the palmlike and swollen presets were not measured alone. Remove `apicalRelaxHeightM` too: at zero the code already uses `heightScale` in its place.

**Unknown.** The direction and strength of the link to vigour has no source yet. It needs one before the spec is ready.

## 4. The tree one sees is the tree that grew

**Now.** The grower counts leaf area and fine wood in bulk, with their shade, weight and cost. The twigs and leaves one sees are laid on at draw time, and what drawing adds or takes away is not reported back. So rows acting there change the picture and not the tree: `basalShedding` takes 77 % of a birch's leaves and its trunk stays as thick; `twigReachM` makes six times the twigs on the same trunk.

**Draft, in two steps.**
1. Delete what hides or invents: `basalShedding` (height above ground), `apicalTuft`, `axillaryFlush` (three hand-placed blades in each axil, uncounted leaf area), `twigRadialScale`, `twigPlagiotropy`, `twigLightSeek`, `limbClumping` with `clumpSystemOrder` and `clumpNeighbours`, `leafSplay`, the overlap discount (`foliage_pack.rs:528`, up to about 3.4 times the shoots).
2. Fix the multipliers `twigReachM` and `twigForkProb` at neutral and drop the rows. The formulas under them already use shoot length, buds, vigour and light, and stay. The same holds for `twigPlagiotropy` and `twigLightSeek` in step 1. Take leaf spacing from `internodeLength`, a row grown trees never read today.

**Shipped species.** Presets that lean on these look thinner or fuller. The open spec `every-leaf-a-conifer-grows-is-drawn` covers part of this for conifers and should come first.

## 5. Boughs rise by set-point and weight

**Now.** `boughUpturn` bends a branch up by its distance from the trunk axis, with a half-way point in metres. On drawn twigs the same row works along the twig's own length, so removing it also changes how twigs curve; that needs a look of its own.

**Cause.** A branch has a set-point angle, sags under its weight, and rights itself with reaction wood. All three exist: `lateralAngleTarget`, sag with `moeGpa` and `rhoGreen`, `limbLift`.

**Draft.** Remove `boughUpturn` and `upturnHalfM`, together with the reach wall. Without the row the spruce is 7.0 m wide against 9.7; without the wall it is 12.8. The two errors oppose each other; both off at once was not measured. Let `twigDroopLo` and `twigDroopHi` read the wood's stiffness.

## 6. Dead rows, and rows that are not the tree's

- **29 dead supernatural rows:** `primary/age0` to `age14`, and every `internode` age but 2, have no reader. `internode/age2` scales the whole tree and stops at 4 times. `flowering/age0` to `age14` collapse to their largest. Keep one scale and one flowering row. The parked spec `continuous-botanical-flowering-and-legacy-canopy-cleanup` already plans part.
- **3 deprecated rows** (`canopy/spacing`, `clump`, `clumpSpan`): delete.
- **`canopy/size`** does not size grown leaves, it only hides them at zero; the open spec `the-size-row-acts-on-every-grown-tree-or-goes-away` owns it.
- **26 rows are the engine's** (mesh sides, instance limits, light model with `interiorDarkening`, `canopyNormal` and `lightWrap`, date shown, seed). Move them to a drawing section, out of the tree's properties. `radii/trunkRadius` and `twig/diameter` promise wood and only size a box.
- **Names:** `plateScale` and `lichenScale` say metres and are blend weights; `outward` means one thing on leaves and another on needles.

## 7. One template for all

A palmate leaf always has the same seven rays (`leaf_bake.wgsl:35`), whatever `lobeCount` says. A cedar spray is one table of eleven segments (`spray.rs:203`). All fruit is one apple outline that turns into a pear by its proportions (`fruit.rs:97`). Autumn gold and crimson are the same for every species. Draft: ray count from `lobeCount`, fruit shape apart from fruit size, autumn colours as rows, scale leaves from the same phyllotaxis as other leaves.

## 8. Bark, colour and roots

These may be summaries. They still fail where a term follows something no tree knows:

- **The lamp as north:** stains, bleaching, moss and fruit blush follow the sun of the moment (`skin.wgsl:238`, `bark.wgsl:310`). Use a side of the site that stays put. Moss wants damp and shade, bleaching and blush want sun, so one compass direction does not serve all.
- **The list as a cause:** a forest tree's colour comes from its index (`forest_leaf.wgsl:304`); leaf bronze and colour patches come from world position (`foliage.wgsl:552`).
- **Five even flutes** on every furrowed trunk (`fluting.rs:342`): delete; real flutes run under limbs, and `cambialFluting` has them.
- **Lichen when `lichenStrength` is 0** (`bark.wgsl:496`): delete.
- **Roots as sines** of fixed wavelength (`roots.rs:242`), and a foot flare set by hand. The strain at the collar could drive both flare and `roots/plate`.
- **Bark age from girth and metres:** use the years the wood has. The open spec `bark-looks-its-age-and-no-two-trunks-carry-the-same-marks` owns this.
- **Noise and painter's rows** (mottles, grain strengths, plate tints, `hueRange`): name what each stands for, and delete those with no answer. The reviewer reads the mottles as fair summaries of uneven surfaces. The Forest ignores several of them already, so the Studio and the Forest disagree.

## 9. Wind from the wood

Gusts are sums of fixed sines. Sway uses made-up exponents and tight limits, so long boughs of all species lean alike; no leaf area is read, and a bare oak sways like a leafy one. A chop assumes 720 kg/m³ and ignores `rhoGreen`. Draft: frequency from diameter over height squared (measured on 602 conifers [S22]; weaker for broadleaves [S23]), lean from stiffness and girth, load from leaf area with drag that grows slower than speed squared [S24]. Gust shape may stay a summary if it is random and not periodic.

## Real causes with no parameter

1. **Neighbours and their shade.** Built, but out of reach (item 1).
2. **Wind at the site.** Bent trees grow thicker and shorter [S14]; the grower assumes the same 30 Pa everywhere.
3. **Breakage by storm, snow and ice, and regrowth after it** [S15]. Nothing ever breaks on its own.
4. **Loss of the leader bud to frost and insects** [S13]. Today a hidden chance.
5. **Dead branches that stay.** Parked: `old-trees-keep-some-dead-branches`.
6. **Water and soil.** No dry or poor site; only the species' own maximum.
7. **Leaves that differ in sun and shade** in thickness [S11]; one `lmaC` for the whole crown.
8. **Years of the bark and strain from girth** [S18]. Girth stands in for both.
9. **Warmth and day length** for budburst, leaf fall and flowers. Fixed dates today.
10. **Flowers and fruit that cost sugar.** They are free, so a heavy crop changes nothing.

## The supernatural field

It stays, and it is well apart. Its 103 rows sit in two groups, each with its own switch: 98 under `/supernatural` and 5 under `/skeleton/bias/supernatural`. Turning one off does not turn off the other. Every reader goes through `applied()`, `scale()` or `reflection()` in `supernatural.rs`, or tests its switch, and no leak into a natural tree was found. Two small faults: its values are still range-checked while it is off, and the note on `maxWritheMagnitude` does not match the code. The 256-base limit on palm stems (`leaf_bases.rs:38`) is another matter: the date palm already sits on it, against the rule of no artificial limits.

## Decisions for the owner

1. **May open-grown trees lose their clear trunk, with a stand giving it back?** Recommended: yes. It is the largest false claim and the replacement already runs.
2. **Delete the hidden devices of item 2 now, before any row changes?** Recommended: yes. Every seed changes, no name does.
3. **Remove or rename public rows once, together, before 1.0?** Recommended: yes, in one change with one migration note, after items 1 and 3 to 5 have settled which rows go.
4. **Should drawn twigs and leaves come only from what grew?** Recommended: yes for step 1 of item 4; decide step 2 after its cost is measured.
5. **Move the engine's 26 rows out of the tree's properties?** Recommended: yes.
