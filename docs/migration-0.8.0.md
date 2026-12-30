# From 0.7.0 to 0.8.0

**A draft.** 0.8.0 is not released, and more may join it. Checked on 30 Dec 2026 against the published 0.7.0.

Most games change nothing. Look here if you keep trees as JSON, cut trees in three.js, read or store a tree's steps yourself, or read trees or draw flowers in Unreal. Everything new is in the [changelog](../CHANGELOG.md).

## Trees you saved

```ts
// before, if you did so: const family = JSON.parse(text);
const family = engine.open(JSON.parse(text));
const tree = buildThreeTree(engine.build(family, outputs), family); // the opened family in both places
```

**Without `open`, `build` takes a tree saved with 0.7.0 and says nothing, but draws another leaf where the leaf has lobes.** Lobes can now end pointed or round, and a file that does not say which gets pointed ones. An oak then has pointed lobes and 16 % more leaves. `open` knows that the old lobes were round. If you already open your trees, as 0.7.0 asked for older ones, there is nothing to do.

A tree saved with 0.8.0 does not open in 0.7.0, which refuses parameters it does not know. Update every place that reads your trees, a server too, before you save new ones.

If you write a lobed leaf by hand, with `lobeCount` above 0 and `palmate` at 0, set `element.lobeBluntness` to 1 to keep it round.

The TypeScript type `Family` asks for 27 new numbers, in `canopy`, `element`, `bloom` and `traits.form`. An object you wrote out in full no longer compiles: start from `presetById(...)` or `engine.open(...)` and change what you like. When the code runs, `build` takes the defaults for those you leave out. `Diagnostics` has a required `prickleReference`, which you notice only where you write such an object yourself, as in a test.

## If you read the leaf's arrays yourself

If you read the leaf's `outline` (`FoliageAnatomy`) for a shader of your own: it has twelve numbers, where it had eight. The new four stand at the end: `mainVeins`, `lobeBluntness`, `cordation`, `acumination`. Code that types it with eight no longer compiles.

`output.maps.leaf` holds 24 numbers, where it held 20. `bakeMaps` and `engine.bake` still take 20 you kept. The leaves of the eleven trees come out as 0.7.0 drew them. A leaf that stands between side lobes and rays, as a London plane's, has a slightly different edge, as it has when you open such a tree.

## If you cut trees in three.js

`tree.cut` returns a list of pieces, heaviest first, where it returned one piece or `null`.

```ts
// before
const piece = await tree.cut(region, "chainsaw");
if (piece) scene.attach(piece);

// after
const pieces = await tree.cut(region, "chainsaw");
for (const piece of pieces) scene.attach(piece);
```

- **The list is empty** where the old call gave `null`: no wood was there.
- **Give each piece whose `twigs` is 0 a body of its own.** `piece.weight` (kilograms) and `piece.centre` (in the tree's own space) are what a physics engine asks for.
- **Call `piece.fall(seconds)` on every piece in every frame**, with the seconds since the last one. Stems lighter than 1 kg come together in one last piece, whose `twigs` says how many they are, and fall by this call; give that piece no body. The heaviest stem is a piece of its own even below 1 kg. Without it they stay in the air where they stood. It does nothing on the other pieces.
- To give lighter stems a body too, lower the bound: `tree.cut(region, "chainsaw", { smallest: 0.2 })`.
- `piece.ready` and `piece.dispose()` are as before.

[Cutting a tree](../packages/three/README.md#cutting-a-tree) has the rest.

## If you read or store the steps of a tree yourself

In the `foliage` of each of `TreeOutput.steps.levels`, and of `steps.twigs`, `placements` is now `keys`. `buildThreeSteps` reads it for you.

**If you store outputs with their steps, build them again** from the family, opened with `engine.open`. `buildThreeSteps` and `ThreeForest` stop with an error at steps stored by 0.7.0. Do not rename the old array: it holds other numbers.

- **For a leaf's vertex it holds the leaf's key**, `leafKey(leafWords(leaves, i))` of the leaf it stands for, where it held `i`. Draw the leaf's colour by it, on the steps and on the whole tree, and a leaf keeps its shade as the tree grows.
- **A key does not find a leaf again**: it is one of 1,024, and many leaves share it.
- **For a flower's vertex it holds the flower's number**, as before.

## If your Unreal game reads its trees

Take the whole plugin folder of the new zip, not single files: its library, shaders and materials belong together.

Trees that a level only shows need no change. They appear while the game runs, no longer all before its first frame.

**Code that uses a tree right after `BeginPlay` now finds none.** Wait for it:

```cpp
// before, in the game's own BeginPlay
Tree->CutTree(Point, Normal);

// after
if (Tree->IsTreeReady()) { Tree->CutTree(Point, Normal); }
else { Tree->OnTreeReady.AddDynamic(this, &AMyGame::OnTree); }   // void OnTree(UTelperionTreeComponent* Tree, bool bStands)
```

- In Blueprint these are **Is Tree Ready** and the event **On Tree Ready**. `bStands` is `false` when the tree cannot be made; the log says why. [What each call does until then](unreal-plugin.md#trees-appear-as-they-are-ready).
- A film, a photo or a test that needs every tree in its first frame calls `CommitGrowthBuild(true)` on each. The game then stands still, as with 0.7.0.
- `SetPreset`, `LoadFamilyJson`, `ChangeParameters` and `StepYears` work on the game thread, as before.
- Calling `StepGrowthYearAsync` to get a level going while its trees grow, as the notes to 0.7.0 advised, is no longer needed. It still works.
- The very first start on a computer can still hang for some seconds (15.6 s on our test computer, in a level without a tree) while the graphics driver compiles the shaders. That happens once per computer and driver, with 0.7.0 too.
- Four C++ functions of `FTelperionDefaultMaterials` give or take the new `FTelperionAtlasMaps` in place of `FTelperionBakedMaps`: `BakeBarkMapsOnce`, `BakeLeafMapsOnce`, `BarkAtlasesFrom` and `LeafAtlasesFrom`. Pass on what the first two return, as before.

## If your Unreal game is short of frame time

**A broad leaf now keeps its outline from afar, and that costs time.** `FoliageLodPixelError` is 1 where it was 6.4. With one beech or oak 5 m away a frame takes 9 to 13 % longer. Set it back to 6.4 on a component to have the time back, with leaves that look angular from 1.6 m on. A tree you saved with a value of its own keeps it. [The times](unreal-plugin.md#install-the-zip-linux-from-070-on).

## If your Unreal game draws flowers with a material of its own

`SeasonFlowerParams` is gone. Read `FruitClock` instead, a vector parameter: `x` is how many years ago the tree began to flower, `z` how far apart its first and its last flower open, and `w` how long all of it lasts, in years.

```hlsl
// before: SeasonFlowerParams = (season_now, opens, lasts, stagger)
float life = SeasonFlowerParams.z * (1.0 - 0.5 * SeasonFlowerParams.w);
float age = frac(SeasonFlowerParams.x - SeasonFlowerParams.y - Draw * (SeasonFlowerParams.z - life) + 4.0) / life;

// after
float age = frac(FruitClock.x - Draw * FruitClock.z + 4.0) / (FruitClock.w - FruitClock.z);
```

`Draw` is custom float 5, and the flower stands open while `age` is under 1. Fruit is drawn by the plugin's own material only.

Custom float 6 changed on trees that bear fruit. It was the share of the stalk's full length and is now the flower's number in the core's order. If your material draws stalks, read the share like this. On a tree without fruit nothing changed.

```hlsl
#include "/Plugin/Telperion/Private/TelperionFruit.ush"
// FruitTex is a texture parameter, FruitPlaces a vector parameter; both are filled in by name.
float share = FruitPlaces.w > 0.0 ? TelperionPlaceOf(FruitTex, FruitPlaces, int(Float6 + 0.5)).Share : Float6;
```

A material that reads neither the season nor float 6 needs no change.

## If you draw through C

A year's shoots now grow when its buds open, not on 1 January or after midsummer. `telperion_session_build_mesh` shows a tree as it stands at an age, so **it refuses an autumn or winter day whose next spring the session has already grown**, which `telperion_session_step_year` does.

- For the seasons of the year a session has just grown, call `telperion_session_build_seasonal_mesh`. It takes any time of that year, as before. The Unreal plugin already does.
- An age of `0` still means the tree as it stands now.

`telperion_mesh_organ_opening_draws` can give up to 2 on a palm that flowers all year, where every flower was under 1. Do not clamp or refuse those. A shared stalk is still -1.

## What looks different

The same seed grows a slightly different tree, a saved one too. These are the eleven trees of the package at their own age and seed, in 0.7.0 and now:

| Tree | Leaves | Height in metres | What you see |
|---|---|---|---|
| Oregon white oak | 25,396 → 25,580 | 8.9 → 9.1 | twigs of differing strength |
| European beech | 79,760 → 80,544 | 9.6 → 9.6 | as the oak, and no small blades at the foot of a leaf |
| Silver birch | 222,520 → 225,240 | 12.4 → 12.4 | as the oak |
| Japanese maple | 93,744 → 98,373 | 6.7 → 6.8 | as the oak, with more and smaller leaves |
| Weeping willow | 353,060 → 389,655 | 10.4 → 10.4 | as the maple |
| Yoshino cherry | 4,882 → 5,026 | 6.6 → 6.7 | as the oak |
| Norway spruce | 208,982 → 213,142 | 17.9 → 17.9 | as the oak |
| Scots pine | 59,166 → 64,702 | 14.9 → 15.0 | as the oak, and a little fuller |
| Date palm | 14,370 → 14,370 | 21.2 → 21.1 | its crown stands turned about its trunk |
| Telperion | 119,152 → 119,777 | 33.3 → 33.3 | as the oak |
| Laurelin | 180,354 → 181,256 | 27.3 → 27.5 | as the oak |

A beech you saved keeps its small blades until you set `canopy.axillaryFlush` to 0. Of trees that are not in the package, those whose leaves lie over one another on the shoot look fullest beside 0.7.0: a hinoki or a red cedar bears three times the leaf, a giant sequoia twice.
