# From 0.7.0 to the next version

Everything new is in the [changelog](../CHANGELOG.md), under "Unreleased".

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
- **Call `piece.fall(seconds)` on every piece in every frame.** Stems lighter than 1 kg come together in one last piece, whose `twigs` says how many they are, and fall by this call; give that piece no body. The heaviest stem is a piece of its own even below 1 kg. Without it they stay in the air where they stood. It does nothing on the other pieces.
- To give lighter stems a body too, lower the bound: `tree.cut(region, "chainsaw", { smallest: 0.2 })`.
- `piece.ready` and `piece.dispose()` are as before.

[Cutting a tree](../packages/three/README.md#cutting-a-tree) has the rest.

## If you read the steps of a tree yourself

In `TreeOutput.steps.levels[k].foliage`, `placements` is now `keys`. `buildThreeSteps` reads it for you.

- **For a leaf's vertex it holds the leaf's key**, `leafKey(leafWords(leaves, i))` of the leaf it stands for, where it held `i`. Draw the leaf's colour by it, on the steps and on the whole tree, and a leaf keeps its shade as the tree grows.
- **A key does not find a leaf again**: it is one of 1,024, and many leaves share it.
- **For a flower's vertex it holds the flower's number**, as before.

## If your Unreal game reads its trees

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

## If you draw a tree's autumn or winter through C

A year's shoots now grow when its buds open, not on 1 January or after midsummer. `telperion_session_build_mesh` shows a tree as it stands at an age, so **it refuses an autumn or winter day whose next spring the session has already grown**, which `telperion_session_step_year` does.

- For the seasons of the year a session has just grown, call `telperion_session_build_seasonal_mesh`. It takes any time of that year, as before. The Unreal plugin already does.
- An age of `0` still means the tree as it stands now.
