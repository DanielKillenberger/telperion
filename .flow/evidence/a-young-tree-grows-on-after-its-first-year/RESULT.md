# A young tree grows on after its first year: the result

Ten seeds a figure unless said. "Before" is this branch's base. CAUSE.md has the study this rests on.

## What was built

1. **A real seedling, for every tree.** The first stem is as long as the seed's three shoots dress by the measure every later shoot is born with (`first_shoot_m`), and the 50 g of free reserve is gone.
2. **Limbs turn as they age** (`limbSettleYears`, wire 466, 0 = as before). A limb counts from the year it left the trunk. Only photographs support it: no study with measured angles by age was found. Seven years for the spruce, by eye.
3. **The spruce's leader holds more while young:** `apicalControl` 0.76, eased to 0.70 at 16 m. By eye.
4. **More side shoots on the spruce's limbs:** `branchReadiness` 13 to 18.
5. **Five broadleaves have a stronger young leader** (`apicalControl`): maple .36 to .5, oak .4 to .6, birch .64 to .68, willow .47 to .57, cherry .13 to .35. Their values had been fitted on the bare half-metre stem; begun small, their first limb grew into a second stem. By eye. Two papers looked up for it (Wilson 2000, Brown and others 1967) do not say in their abstracts that control fades with age, so neither is cited.

## Why the young spruce looked thin

Not for want of needles. 240 planted spruces of 4 to 15 years, dried and weighed (Dutcă and others 2018, doi 10.1016/j.dib.2018.07.033), carry about 15 m² of needles at 4.9 m, 8 to 33 (at 0.183 kg/m², our `lmaC`). Ours has 29 m² at 4.4 m; today's 43 m² was the mat.

Two causes. A strong leader (0.8 in the trial) thins every order of side shoots, so it is 0.76 now. And ours bore too few side shoots on its limbs: shoots of the second order were two thirds as many as of the first, where 15 felled spruces have twice as many (Fabrika and others 2019, doi 10.15376/biores.14.1.908-921: 27, 53, 17 and 4 % by order). At `branchReadiness` 18 ours are 49, 45 and 6 %. Our counted fine shoots are carried apart, so the shares compare only roughly. Needle life, needle length, bud stock and twig reach were tried one at a time: none closed the crown without widening it.

## R4, the young spruce

| Age | Height m | Width/height | Leaf m² | Flat round the foot | Sky | Trunk hidden | Trunk rows mostly hidden |
|---|---|---|---|---|---|---|---|
| 12 before | 4.6 | .84 | 43 | 11.7 % | .25 | .73 | .75 |
| 12 after | 4.4 | .75 | 29 | 0.5 % | .30 | .77 | .81 |
| 20 before | 8.3 | .73 | 155 | 7.2 % | .23 | .86 | .92 |
| 20 after | 7.9 | .76 | 131 | 4.0 % | .26 | .83 | .89 |
| 40 before | 16.5 | .64 | 568 | 3.0 % | .21 | .80 | .84 |
| 40 after | 15.8 | .66 | 667 | 2.8 % | .20 | .87 | .90 |

"Flat round the foot" is the share of drawn wood points farther out than a fifth of the height and lower than 8 % of it. **The mat is gone at 12 years. The .92 to 1.00 for the hidden trunk is not met.** My reading of the trunk is stricter than the one the photographs were read with: it gives .73 to .76 for today's tree where that one gave .86. Even with that gap added the new tree would fall short or just touch .92. The least of twenty views at 12 is .52, before .20.

## R5, every species at its preset's age

| Species | Height | Width | Leaf | Triangles, all steps to 20 cm | Time to grow |
|---|---|---|---|---|---|
| Norway spruce 40 | -4.5 % | +0.7 % | +17.3 % | +17 % | 266 to 366 ms |
| Silver birch 40 | +11.2 % | +12.1 % | +19.5 % | +19 % | 65 to 75 ms |
| Weeping willow 51 | +11.2 % | +9.5 % | +14.5 % | +13 % | 101 to 118 ms |
| Ordinary 40 | +3.2 % | +13.2 % | +15.5 % | +15 % | 29 to 32 ms |
| Yoshino cherry 40 | +4.9 % | +5.1 % | +0.8 % | -9 % | 49 to 50 ms |
| Oregon white oak 40 | +6.9 % | +3.7 % | -2.5 % | -2 % | 32 to 29 ms |
| Japanese maple 48 | +3.2 % | +5.2 % | +7.8 % | +6 % | 165 to 168 ms |
| European beech 40 | +2.1 % | +3.2 % | +6.9 % | +6 % | 60 to 67 ms |
| Telperion 82 | +0.7 % | +2.2 % | +3.1 % | +3 % | 451 to 506 ms |
| Laurelin 80 | +2.4 % | +1.5 % | +0.6 % | +2 % | 343 to 347 ms |
| Scots pine 76 | -0.4 % | -2.3 % | -2.4 % | -3 % | 303 to 313 ms |
| Date palm 40 | 0 | 0 | 0 | not taken | not taken |

Eight of the twelve pass 5 % somewhere, so their pictures need the owner's word. The seedling alone, without the rows, took birch, willow, oak, maple and cherry to +20 to +34 % leaf. The spruce at 12, 20, 30 and 60 years has -13, +1, +14 and +13 % triangles; a birch of ten has +62 %. Times are one thread on a Mac other workers were using: read them as ratios.

Small shrubs: rosemary and sagebrush are half a year behind for some five years and level by the eighth.

## Checks

Run and green: all of `telperion-core` (925 unit tests, 21 integration files), export, ffi, materials, tune and wasm, the generation-limit guard, `check-pins`, and the render crate's size and shader guards. Tests that drew their figures from one seed of the old seedling were moved to what the new trees measure; each says so beside the figure. **Not run: `gate.py`, and with it the tests that draw.** A growth-law change needs `python3 scripts/gate.py --device` before its review.

The node suites of `apps`, `packages`, `library`, `src/field`, `src/sight`, `tests/public-library` and `scripts/studio-bridge` ran too. They found one fault of this change, now mended: a tree saved by an earlier release no longer opened, because it lacks `/traits/form/limbSettleYears`; `library/hydrate.ts` reads it as 0. Three tests stay red, and the same three are red on the base here: `src/field/compile.test.ts` (two compiles where it expects one), `scripts/studio-bridge` and `tests/public-library` (`GrowerDev.tsx` imports `./Report`, and this Mac's file system reads that as `report.ts`).

`tree-space-walk` asks that a tree moved a millionth of the way to another species stays itself. It judged one tree a species. Over 13 seeds and eight species, height or leaf moved by over 1 % in 259 of 2,078 cases on the base and in 264 of 2,068 now, so it was chance which tree passed. A tree that misses is now judged by the middle one of nine. The Norway spruce's 4.1 % less leaf there is a real step and was red on the base: five sections along a needle become six at once. It now stands in the test's list of such steps. Laurelin's own small step (median .9 % on the base, 1.0 to 1.1 % now) is listed for two more species.

Found on the way, there before this change: an exported flower stalk can stand off where Studio draws it, or its foot off what bears it. On the base that is so on 7 of 12 young cherries, now on 11. Mostly under a millimetre, by centimetres for very long axes on the ground. `stalks.rs` holds one tree that keeps it and says so. It needs its own spec.

## Weak

- Limb age is counted in whole years, so a limb's twigs step a little each year. Not seen in the pictures; no motion was checked.
- A swollen baobab-like trunk folds a ring past its neighbour, by about a millimetre, on 15 of 30 seeds, before on 7.
- Simplified steps of an 8-year birch miss the bar for outline or top by up to 6 cm on 7 of 12 seeds, before on 3.
- The far step of a 40-year willow has 388 triangles, before 268.
- Grown Japanese maples lean more: 12 % of their height on average, before 7 %.
- Wire 466 is also taken on `trees-shaped-by-causes-only`: whichever merges second renumbers.
- Moved a hair towards another species, single trees can lose more height than before where the leader's top shoot dies: at worst 11 % on a willow (1.4 % on the base) and 8 % on Telperion (1.2 %). The middle tree does not move.
- `tree-space-walk` takes 115 s, since it grows more trees.
- Five broadleaves stand higher on Studio's map, nearer "single leader", because the map reads `apicalControl`.

Also there before this change: a Scots pine moved a millionth towards a broadleaf drops some 55 triangles that span no area, close to the flat limit of 80 (two rings), and past it the build is refused: 6 of 130 such pines now, 1 of 130 on the base, mean about the same. No shipped tree was refused, 40 seeds of each of 11 species. It needs its own spec.
