# What hardening a shoot does and costs

29 Dec 2026, base 9cb5ea5da, `ci` profile.

**Nothing changes at nought.** All 12 shipped presets, at age 20 and their own seed, were built on the base and on the change. Curve, motion, leaves and flowers gave the same digest for each.

**The blackthorn over the row.** The Studio's common hawthorn with form, leaf and bark rows changed towards a blackthorn: 15 years, 2.8 m, `thornLength` 0.025. Sizes on the card are computed from the counts as in `MEMORY.md`; the tree is its nodes.

| `shootHardening` | Runs of wood | Wood on the card | Tree in memory | Wood triangles | Twig | Leaves |
|---|---|---|---|---|---|---|
| 0 | 4,052 | 0.85 MB | 1.28 MB | 155,654 | 264 m | 84,370 |
| 0.3 | 4,052 | 0.85 MB | 1.30 MB | 157,162 | 264 m | 84,030 |
| 0.5 | 4,029 | 0.86 MB | 1.33 MB | 160,986 | 257 m | 82,575 |
| 0.6 | 3,962 | 0.86 MB | 1.39 MB | 167,376 | 235 m | 89,500 |
| 0.7 | 3,672 | 0.79 MB | 1.24 MB | 149,690 | 172 m | 103,135 |
| 0.8 | 3,563 | 0.75 MB | 1.17 MB | 140,064 | 136 m | 104,885 |
| 0.9 | 3,452 | 0.72 MB | 1.07 MB | 129,180 | 112 m | 95,465 |
| 1 | 3,268 | 0.64 MB | 0.85 MB | 108,870 | 93 m | 81,760 |

At most the wood on the card grows 1 %, the tree in memory 8 % and the wood's triangles 8 %, all at 0.6. The leaves are up to 24 % more, at 0.8: the limb's leaf area is kept and stands on shorter twigs, drawn as more leaves.

**Short needle shoots.** The shipped Norway spruce at 20 years, hardened by hand: its twigs of one straight piece need one more node each, and the tree grows from 26,540 to 30,717 nodes at most, 16 %. Its runs never rise.

**Where the leaves run away.** Hardened all the way, the same spruce draws 160,254 clusters of needles in place of 41,388 with thorns of 2.5 cm, 675,197 with 1 cm and 2,353,515 with 5 mm. The thorns do not cause it: a limb keeps its leaf area however short its twigs are, and a cluster longer than its twig is drawn smaller, so more of them are needed. The spruce does the same without this row when its twigs are 5 cm long (`twigReachM` 0.05): 296,941. Blackthorn, sea buckthorn and argan stay under a quarter.

**Through a year.** A leading shoot starts a year at a quarter of its length, and its thorn with it, so the point went blunt, 2.4 mm thick, and sharpened again by autumn. It now takes last year's point along (`a_living_point_moves_on_with_its_shoot`).

**`dist/telperion.wasm`** has 1,948,070 bytes joined with master 287bbc66d, 51,930 under its ceiling.

**In the Studio**, played from year 3 to 9 without leaves at a hardening of 0.62, the blackthorn's leading shoots lengthen steadily, and no point was seen to jump or blink. Its long leaders are mostly blunt at that value; the fully hardened plant rests on the tests.

**Looked at**: the blackthorn bare at 0.3, 0.8, 3, 7, 20 and 50 m, and in leaf at 0.6 and 7 m, beside six photographs of blackthorn; the same plant at nought from 3 to 50 m, where neither shows anything floating or missing. Argan and sea buckthorn were made at a hardening of 0.93, with thorns of 1.5 and 4 cm. Every free end in them thicker than 0.3 mm carries on into the next limb or a fork, or is a bud 2 mm long. Sea buckthorn was held beside three photographs. For argan only the habit was: no close photograph of its thorns under a free licence was found.

**Bark rings.** A stem changes tone in a hard ring where its bark turns from young to old. A plant at nought shows the same, and the row `matureSpan` at 0, which the hawthorn has, is the likely cause. It is left as it is.

**Weak points.** A living limb tip that grows on next year is drawn as a thorn this year. A long healthy shoot of a half-hardened plant still ends blunt, as every shoot does at nought.
