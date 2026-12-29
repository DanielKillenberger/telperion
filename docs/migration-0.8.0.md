# From 0.7.0 to the next release

Not released yet. Only the Unreal plugin asks for changes. Everything new is in the [changelog](../CHANGELOG.md).

## Unreal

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
- The very first start on a computer can still hang for some seconds while the graphics driver compiles the shaders. That happens once per computer and driver, with 0.7.0 too.
- Four C++ functions of `FTelperionDefaultMaterials` give or take the new `FTelperionAtlasMaps` in place of `FTelperionBakedMaps`: `BakeBarkMapsOnce`, `BakeLeafMapsOnce`, `BarkAtlasesFrom` and `LeafAtlasesFrom`. Pass on what the first two return, as before.
