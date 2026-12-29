# What hardening a shoot does and costs

29 Dec 2026, base 9cb5ea5da, `ci` profile.

**Nothing changes at nought.** All 12 shipped presets, at age 20 and their own seed, were built on the base and on 395b6994e. Curve, motion, leaves and flowers gave the same digest for each.

**The blackthorn over the row.** The Studio's common hawthorn with form, leaf and bark rows changed towards a blackthorn: 15 years, 2.8 m, `thornLength` 0.02. Sizes on the card are computed from the counts as in `MEMORY.md`; the tree is its nodes.

| `shootHardening` | Runs of wood | Wood on the card | Tree in memory | Wood triangles | Twig | Leaves |
|---|---|---|---|---|---|---|
| 0 | 4,052 | 0.85 MB | 1.28 MB | 155,654 | 264 m | 84,370 |
| 0.3 | 4,052 | 0.85 MB | 1.29 MB | 156,204 | 265 m | 84,355 |
| 0.5 | 4,036 | 0.87 MB | 1.41 MB | 166,332 | 259 m | 81,525 |
| 0.6 | 3,995 | 0.88 MB | 1.44 MB | 169,818 | 245 m | 81,560 |
| 0.7 | 3,717 | 0.81 MB | 1.32 MB | 154,108 | 181 m | 90,270 |
| 0.8 | 3,534 | 0.76 MB | 1.21 MB | 139,538 | 128 m | 102,315 |
| 0.9 | 3,342 | 0.70 MB | 1.06 MB | 125,218 | 99 m | 94,255 |
| 1 | 3,249 | 0.62 MB | 0.78 MB | 100,090 | 82 m | 83,785 |

At most the wood on the card grows 3.5 %, the tree in memory 12.5 % and the wood's triangles 9 %. The leaves are up to 21 % more, at 0.8: the limb's leaf area is kept and stands on shorter twigs, drawn as more leaves.

**`dist/telperion.wasm`** went from 1,988,754 to 1,990,901 bytes; 9,099 are left.

**Looked at**: the blackthorn bare at 0.3, 0.8, 3, 7, 20 and 50 m, and in leaf at 0.6 and 7 m, beside six photographs of blackthorn; the same plant at nought from 3 to 50 m, where neither shows anything floating or missing. Argan (1.1 cm) and sea buckthorn (4 cm) were made too, and not held beside photographs.
