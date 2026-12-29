# What hardening a shoot does and costs

29 Dec 2026, base 9cb5ea5da, `ci` profile.

**Nothing changes at nought.** All 12 shipped presets, at age 20 and their own seed, were built on the base and on 9590fcff7. Curve, motion, leaves and flowers gave the same digest for each.

**The blackthorn over the row.** The Studio's common hawthorn with form, leaf and bark rows changed towards a blackthorn: 15 years, 2.8 m, `thornLength` 0.025. Sizes on the card are computed from the counts as in `MEMORY.md`; the tree is its nodes.

| `shootHardening` | Runs of wood | Wood on the card | Tree in memory | Wood triangles | Twig | Leaves |
|---|---|---|---|---|---|---|
| 0 | 4,052 | 0.85 MB | 1.28 MB | 155,654 | 264 m | 84,370 |
| 0.3 | 4,052 | 0.87 MB | 1.37 MB | 163,560 | 266 m | 82,570 |
| 0.5 | 4,029 | 0.88 MB | 1.46 MB | 171,784 | 257 m | 80,005 |
| 0.6 | 3,962 | 0.89 MB | 1.51 MB | 177,806 | 235 m | 83,160 |
| 0.7 | 3,672 | 0.81 MB | 1.34 MB | 156,642 | 172 m | 91,470 |
| 0.8 | 3,563 | 0.78 MB | 1.27 MB | 147,866 | 136 m | 99,055 |
| 0.9 | 3,452 | 0.74 MB | 1.19 MB | 139,606 | 112 m | 96,310 |
| 1 | 3,268 | 0.64 MB | 0.85 MB | 108,874 | 93 m | 84,465 |

At most the wood on the card grows 5 %, the tree in memory 18 % and the wood's triangles 14 %, all at 0.6. The leaves are up to 17 % more, at 0.8: the limb's leaf area is kept and stands on shorter twigs, drawn as more leaves.

**`dist/telperion.wasm`** grew by 4,112 bytes, from 1,988,754 to 1,992,866. Joined with master, which made the module smaller, it has 1,897,720 bytes and 102,280 left.

**Looked at**: the blackthorn bare at 0.3, 0.8, 3, 7, 20 and 50 m, and in leaf at 0.6 and 7 m, beside six photographs of blackthorn; the same plant at nought from 3 to 50 m, where neither shows anything floating or missing. Argan and sea buckthorn were made at a hardening of 0.93, with thorns of 1.5 and 4 cm. Every free end in them thicker than 0.3 mm carries on into the next limb or a fork, or is a bud 2 mm long. Sea buckthorn was held beside three photographs. For argan only the habit was: no close photograph of its thorns under a free licence was found.

**Bark rings.** A stem changes tone in a hard ring where its bark turns from young to old. A plant at nought shows the same, and the row `matureSpan` at 0, which the hawthorn has, is the likely cause. It is left as it is.

**Weak points.** A living limb tip that grows on next year is drawn as a thorn this year. A long healthy shoot of a half-hardened plant still ends blunt, as every shoot does at nought.
