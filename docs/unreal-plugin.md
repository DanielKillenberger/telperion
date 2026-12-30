# Telperion for Unreal Engine 5.9 (Linux, beta)

The plugin grows Telperion trees inside Unreal Engine: year by year, with wind, pushes, axe cuts, pruning, felling and seasons. It draws them with the same procedural bark and leaf formulas as Tree Studio. From 0.7.0 on there is a zip for Linux to download, below. It is early: it was tried on one Linux PC with an RTX 3080, in the editor and in a packaged game. Windows and macOS are not built or tried. The npm package has no plugin in it. To change the plugin, build it from this repository with sections 1 to 3.

## Install the zip (Linux, from 0.7.0 on)

You need Unreal Engine 5.9 on Linux with Vulkan. You need no Rust toolchain and no copy of this repository. `<version>` below is the release you download, such as `0.7.0`.

1. Download `Telperion-<version>-UE5.9-Linux.zip` and its `.sha256` from [Releases](https://github.com/DanielKillenberger/telperion/releases). To check the download, run `sha256sum -c "Telperion-<version>-UE5.9-Linux.zip.sha256"` beside it.
2. Unzip it into your project, so that `Plugins/Telperion/Telperion.uplugin` sits beside your `.uproject`:
   ```bash
   mkdir -p <YourProject>/Plugins
   unzip "Telperion-<version>-UE5.9-Linux.zip" -d <YourProject>/Plugins
   ```
3. Open the project and **switch the plugin on under Edit > Plugins**: search for "Telperion", tick **Telperion Botanical Trees** and restart the editor when it asks. The plugin is off until you do this. A Blueprint project works, and you compile nothing to use the editor.
4. Drag **Telperion Tree Actor** into a level and press Play. The tree grows when play begins. Choose its species, age and seed under **Telperion > Species**.

**To package a game,** package for Linux as usual. A Blueprint project needs no C++ class. The plugin's library and materials go into the game by themselves. If a command-line build stops with "no targets have been found", the plugin is not switched on in that project.

**Far trees keep their twigs:** each coarser level of the wood draws the branches and twigs with fewer sides and fewer rings, so a leaf always hangs on drawn wood. Only what is too small to see at that distance is left out. A 30-year-old oak has about 452,000 wood triangles up close, 99,000 from 15 m away and 38,000 from 40 m. **Enable Multi Lod Wood** under **Telperion > Rendering** switches these levels; without them every tree is drawn at its finest.

**Pines and spruces** keep the shape of their needles until a needle is about a pixel wide. A conifer a few metres away therefore costs more than a broadleaf: a 40-year-old Scots pine 5 m away took 11 ms a frame at 1080p on an RTX 3080, an oak 6 ms.

**A broad leaf keeps its outline to a pixel.** **Foliage Lod Pixel Error** under **Telperion > Rendering** is how many pixels at 1080p a coarser leaf may be off, and 1 unless you set it. If you need the time, raise it: at 3 a beech's leaves show corners from 5 m away, at 6.4, the setting until 0.7.0, they are diamonds from 1.6 m. A frame with one 40-year-old beech 5 m away took 15.3 ms at 6.4, 15.1 at 3 and 17.3 at 1; one with 16 smaller beeches took 19.4 ms at 6.4, 19.5 at 2 and 21.2 at 1. 2 is cheaper, but leaves pop as you walk.

**In a dense forest, try occlusion culling for instances:** put `r.InstanceCulling.OcclusionCull=1` under `[ConsoleVariables]` in your project's `Config/DefaultEngine.ini`. Unreal then skips single leaves and shoots that stand behind something. It is off by default in Unreal 5.9. A film scene of a dense forest went from 41 to 33 ms a frame. The price: a leaf that comes out from behind something appears one frame late, so a strip of sky can flash beside a near trunk when the camera moves fast.

## 1. Install Unreal Engine 5.9 on Arch / Omarchy Linux

Epic Games distributes an official precompiled native Linux build of Unreal Engine 5.9 (no Wine or building from source required; the plugin is portable across UE 5.4–5.9):

1. Install Vulkan and build prerequisites (UE 5.9 bundles its own .NET SDK and Clang toolchain):
   ```bash
   sudo pacman -S --needed vulkan-icd-loader vulkan-tools clang lld cmake
   ```
2. Sign in to [unrealengine.com/en-US/linux](https://www.unrealengine.com/en-US/linux) (free Epic account) and download `Linux_Unreal_Engine_5.9.0.zip`.
3. Unpack it to a fast NVMe location:
   ```bash
   mkdir -p ~/UnrealEngine/UE_5.9
   unzip Linux_Unreal_Engine_5.9.*.zip -d ~/UnrealEngine/UE_5.9
   ```
4. Launch the editor on Vulkan:
   ```bash
   ~/UnrealEngine/UE_5.9/Engine/Binaries/Linux/UnrealEditor -vulkan
   ```

## 2. Build `libtelperion_ffi.so`

From the root of the Telperion repository:

```bash
cargo build --release -p telperion-ffi
```

This produces:
- Shared library: `target/release/libtelperion_ffi.so`
- Static archive: `target/release/libtelperion_ffi.a`
- C99 header: `crates/telperion-ffi/include/telperion.h`

Verify the native library standalone with the C++17 smoke harness:

```bash
g++ -std=c++17 -O2 -Icrates/telperion-ffi/include \
  crates/telperion-ffi/tests/ffi_smoke.cpp \
  -Ltarget/release -ltelperion_ffi -Wl,-rpath,'$ORIGIN' \
  -o target/release/ffi_smoke
./target/release/ffi_smoke
```

## 3. Install the `Telperion` Plugin into a UE5 Project

1. Copy `plugins/unreal/Telperion/` into `<YourUE5Project>/Plugins/Telperion/`.
2. Stage the C99 header and compiled shared library inside the staged plugin folder:
   ```bash
   mkdir -p <YourUE5Project>/Plugins/Telperion/ThirdParty/Telperion/include
   mkdir -p <YourUE5Project>/Plugins/Telperion/Binaries/Linux
   cp crates/telperion-ffi/include/telperion.h \
      <YourUE5Project>/Plugins/Telperion/ThirdParty/Telperion/include/
   cp target/release/libtelperion_ffi.so \
      <YourUE5Project>/Plugins/Telperion/Binaries/Linux/
   ```
   (`TelperionRuntime.Build.cs` prefers an authoritative `ThirdParty/Telperion/lib/{Linux,Win64,Mac}` source or in-repo `target/release/` build when present so rebuilds always refresh deployed binaries, and resolves self-contained staged packages directly from `Binaries/{Linux,Win64,Mac}` matching UE's built-in `${ORIGIN}` RPATH on Linux.)
3. Switch the plugin on in `YourProject.uproject`. It is off by default, and Unreal compiles only plugins that are on:
   ```json
   "Plugins": [{ "Name": "Telperion", "Enabled": true }]
   ```
4. Compile the plugin before you open the project (no `TELPERION_REPO_ROOT` or `LD_LIBRARY_PATH` required). **In a C++ project**, build its editor target:
   ```bash
   ~/UnrealEngine/UE_5.9/Engine/Build/BatchFiles/Linux/Build.sh \
     YourProjectEditor Linux Development \
     -Project="$(pwd)/YourProject.uproject" -WaitMutex
   ```
   **In a Blueprint project**, which has no target to build, compile the plugin by itself:
   ```bash
   ~/UnrealEngine/UE_5.9/Engine/Build/BatchFiles/RunUAT.sh BuildPlugin \
     -Plugin="<YourUE5Project>/Plugins/Telperion/Telperion.uplugin" \
     -Package="$HOME/telperion-plugin/Telperion" \
     -TargetPlatforms=Linux -Rocket
   ```
   Then replace `<YourUE5Project>/Plugins/Telperion` with `$HOME/telperion-plugin/Telperion`. Add the line `"EnabledByDefault": false,` above `"Installed": true,` in its `Telperion.uplugin`: `BuildPlugin` drops it, and without it a Blueprint project cannot be packaged as a game.
5. Open the project. **Edit > Plugins > Procedural > Telperion Botanical Trees** shows the plugin switched on.
6. Drag **`ATelperionTreeActor`** into a level (or attach **`UTelperionTreeComponent`** to any Actor). Call `CutTree`, `ApplyAxeStrike`, `PruneAtPoint`, `StepYears`, `SetPreset`, `BlendPresets`, or `SetSeason` from Blueprint or C++. To plant your own species instead of a preset, see [Plant a custom species from JSON](#plant-a-custom-species-from-json).
7. **Automated Offscreen Vulkan Visual QA:** Before shipping any plugin or shader change, run the permanent headless UE 5.9 Visual QA harness (`scripts/ue-visual-qa.sh`) documented in **[docs/unreal-qa.md](unreal-qa.md)** to verify leaf/blossom shadow casting, procedural bark relief, outward shading, material slots, and Age-40 Vulkan FPS.

### Plant a custom species from JSON

`UTelperionTreeComponent` grows any Family JSON: Studio's **Download JSON**, the `family.json` that `tune` writes, an MCP session's publish payload, or a Species Library entry (`GET /api/trees/<id>`). A tree saved by an older Telperion opens too, from 0.6.0 on and from the Library also earlier. The document holds the whole tree. To change only some parameters, start from a preset and call `ChangeParameters`.

To plant a file without code, set **Telperion > Species > Family Json Path** on the component, for example `Content/Species/my-cherry.family.json`. The path is absolute or relative to the project directory. `BeginPlay` then grows that file at its own seed and age instead of `PresetId`. A file it cannot read or parse logs an error and grows no tree. A packaged game includes the file only if its folder is listed under **Project Settings > Packaging > Additional Non-Asset Directories to Package**.

At runtime, from Blueprint or C++:

| Call | What it does |
|---|---|
| `LoadFamilyJson(FamilyJson, bUseJsonSeedAndAge = true)` | Rebuilds the tree from a JSON string. With `false`, it keeps the component's `Seed` and `InitialAgeYears`. |
| `LoadFamilyJsonFile(FilePath, bUseJsonSeedAndAge = true)` | Does the same with a UTF-8 file. Pass an absolute path, or build one with `FPaths::ProjectContentDir()`. |
| `ChangeParameters(Rows)` | Changes parameters of the current tree by name and rebuilds it once, at `Seed` and `InitialAgeYears`. `Rows` is a map of paths and numbers, such as `"/canopy/scatter"` and 40. [parameters.md](parameters.md) lists the paths. A switch is 0 or 1. `"/skeleton/seed"` and `"/age"` set the two properties. |
| `GetFamilyJson()` | Returns the tree on screen as Family JSON: every parameter, its seed and its age. `LoadFamilyJson` grows it again and Studio opens it. Cuts and neighbours are not in it. |

`UTelperionSubsystem` hands out a preset's family with `GetPresetFamily(PresetId)` and blends two families with `BlendFamilies(FamilyJsonA, FamilyJsonB, Alpha)`. The blend has the first family's seed and their ages blended, to the nearest year.

The calls that rebuild return `false`, log the reason and keep the current tree when they cannot use what they are given: malformed JSON, an unknown parameter, a value out of range, or an age that is not a whole year.

To grow custom trees together, each in the others' shade, start them at age 0 from C++. `InitializeEmptySessionFromJson(FamilyJson, InSeedOverride, InMaxAgeYears)` uses the document's own seed when `InSeedOverride` is negative.

Then continue as after `InitializeEmptySession`: advance each tree with `StepGrowthYearOnly`, pass it its neighbours with `SetGrowthObstacles`, and call `FinalizeGrowthMesh` when you want the mesh, or let `StepGrowthYearAsync` do both [on a worker](#build-the-next-year-on-a-worker). `GetCrownSummary` reports a crown in the same axes and metres as an obstacle: its centre plus the offset between the two trees is the obstacle's centre.

## 4. Path B Mathematical Procedural PBR Bark & Foliage Materials (O(N_limbs) GPU Deformation)

`ATelperionTreeActor` ships with cookable, **100% mathematical procedural PBR** GPU World Position Offset (WPO) default material assets under `Content/Materials/` sharing one canonical core source (`crates/telperion-materials`) with WebGPU Studio (zero static bitmap textures on disk and zero species branches — all surface variation flows continuously from `telperion_mesh_material_params`, `telperion_mesh_bark_rows`, `telperion_mesh_exfoliation` and `telperion_mesh_leaf_back_pubescence`, runtime-synthesized 1024² linear RGBA8 mip-chain atlases via `telperion_bake_bark_maps` / `telperion_bake_leaf_maps` cached by 64-bit parameter hash, and canonical WGSL-transpiled `Shaders/Private/TelperionMaterialMath.ush`):

- **`M_TelperionDefaultBark`** (`MSM_DefaultLit`, `BLEND_Opaque`, Graph `7.0`, `bAlwaysEvaluateWorldPositionOffset = false`): one custom node calls `tree_bark` from `/Plugin/Telperion/Private/TelperionBark.ush`. That file is generated by `naga` from the shader the Studio and Three.js draw bark with (`three_bark.wgsl` in `crates/telperion-materials/src/shaders/`), so flakes, layers, fissures, fibre, lenticels, moss and lichen are the Studio's, from the same twenty lines of rows. It reads the two 1024² maps `BarkAtlasA` and `BarkAtlasB` that the plugin bakes at run time. A welded foot is drawn as the limb or as its bearer, a pixel each. What the bark takes of its own light (the relief's and the crown's shade) goes to `AmbientOcclusion`, the shade a fissure throws from the sun into the base colour, by as much of the light as a clear day's sun is. The trunk's and the main roots' relief stands in the LOD0 vertices of `telperion_mesh_wood`, half a ridge apart; the coarser levels use the plain rings of `telperion_mesh_wood_level`. `telperion_mesh_wood_relief_shares` (the fraction of `UV1.y`) says how much of the relief the mesh carries, and the pixel traces only the rest. `LimbPoseTex` moves the wood, and Lumen's bounce rays take a light `RayTracingQualitySwitch` branch.
- **`M_TelperionDefaultFoliage`** (`MSM_TwoSidedFoliage`, `BLEND_Masked`, `OpacityMaskClipValue = 0.5`, `TwoSided = true`, `bTangentSpaceNormal = false`, `bAlwaysEvaluateWorldPositionOffset = false`, `MATUSAGE_InstancedStaticMeshes = true`, Graph `7.0`): includes `/Plugin/Telperion/Private/TelperionMaterialMath.ush` and samples runtime-synthesized 1024² SDF leaf atlases (`LeafAtlasA`, `LeafAtlasB`) via Vulkan Hardware Ray Tracing-safe `Texture2DSample(...)` at per-blade warped coordinates (`leaf_sdf_warp_coord` + strictly subtractive `leaf_edge_cut` -> `float2(wcoord.x, 0.5 + 0.5 * wcoord.y)`) for crisp palmate/lobed/serrated leaf cutouts (`leaf_alpha_eval` in a dedicated lightweight `OpacityMask` subgraph, paired with a lightweight explicit-LOD `RayTracingQualitySwitch` AnyHit mask and zero-texture-fetch RT albedo for Lumen GI), single-pass vertex-stage blade pose + WPO (`TelperionLimbPoseWPO` additional outputs feeding `VertexInterpolator`s so `leaf_blade_pose` runs once per BasePass vertex), bullation + multi-order venation + analytical 3D curl world-space normals (`leaf_surface_normal` over the posed world-space geometric normal), per-blade petiole pose (`leaf_blade_pose`) and 50/50 spray chirality (`leaf_chirality`) driven by UV3/UV4 blade pivots (`telperion_mesh_leaf_pivots`) and `LeafPoseParams` (`telperion_mesh_leaf_pose_params`), zero-rebuild GPU seasonal leaf, blossom and fruit scaling (`SeasonLeafParams`, `FruitTex`, `FruitClock`), multi-scale cohort + base-to-tip + per-blade albedo with bounded red and green pigment lifts for ACES (`LeafFrontColor`, `LeafBackColor`, `LeafDeadColor`, `leaf_pigment`, `leaf_cohort_shift`, `leaf_blade_color`, `leaf_margin_eval`), physical dielectric cuticle reflectance (`cuticleF0` + bounded non-Fresnel `leaf_sheen` modulation capped `<= 0.50`, zero double-Fresnel sheen injection) & sky-exposure + per-blade modulated roughness (`leaf_roughness` -> `leaf_surface_variation`, clamped `[0.48, lerp(0.94, 0.99, density)]`), canonical Beer-Lambert transmittance modulated by `leaf_surface_variation.y` (`leaf_optical_transmittance` from `LeafTransColor`, encoded depth, blade coordinate, organ and vitality) fed to UE5 `SubsurfaceColor` with an ACES highlight shoulder for strongly red transmission, and per-instance volumetric `sky_visibility` (`PerInstanceCustomData[4]`) + normalized orientation seed or dead-frond sentinel (`PerInstanceCustomData[5]`). `LeafInstances` and `FlowerInstances` use `UInstancedStaticMeshComponent` (keeping static cached HWRT TLAS instances without HISM's per-instance `bDynamicRayTracingInstances` CPU loop) with direct multi-LOD `FStaticMeshRenderData` built from `telperion_mesh_{leaf,organ}_element_lods` (calibrated to the element's `ElementRadiusM` bounding sphere for UE 5.9 GPUScene per-instance LOD selection, plus automatic species-independent per-blade quad far LOD for SDF-masked leaves and coarse HWRT `RayTracingProxy`), distance-gated WPO (`WindWpoDisableDistanceCm`), `bEvaluateWpoInRayTracing = false` by default (keeping full static HWRT BLAS shadows & Lumen GI without per-frame dynamic-RT rebuilds on dense forests while primary raster & velocity keep live WPO), and `bUseMergedFoliageRayTracingProxy = true` by default (when Hardware Ray Tracing is enabled on crowns with > 64 leaf instances, merges the coarsest foliage LOD into static opaque-RT BLASes scaled by `sqrt(LeafAlphaCoverage * stride)`, one for an evergreen and at most eight for a tree that sheds, so 48 trees contribute a few hundred opaque TLAS instances instead of 474k+ individual masked leaf TLAS instances, conserving canopy shadow/GI density while running 100% in RT-core hardware with zero AnyHit invocations). Default bark and foliage materials (both `7.0`) carry scalar graph version sentinels (`TelperionPathBGraphVersion`) so cached legacy Path B assets under `/Game/TelperionDefaults/` automatically regenerate on load.
- **`M_TelperionDefaultFoliageRt`** (`MSM_TwoSidedFoliage`, `BLEND_Opaque`, `TwoSided = true`): lightweight zero-texture opaque HWRT canopy proxy material bound to the crown's ray-traced shadow pieces (`GetLeafShadowPieces()`), updating `LeafRtColor` and `LeafRtSubsurfaceColor` seasonally so Lumen GI indirect bounces track Spring/Summer/Autumn color shifts while avoiding masked AnyHit overhead in HWRT shadows and GI.
- **`M_TelperionDefaultCutWood`** (opaque): the wood a cut lays bare, only on a tree that was cut, as the second material of its wood mesh. It includes `/Plugin/Telperion/Private/TelperionCutWood.ush`, which is generated from the shader Tree Studio and Three.js draw cut wood with, and reads the rings, heartwood and pith of each face from the texture `CutRows`.
- **`T_TelperionIdentityLimbPose`** (`1x10` `PF_A32B32G32R32F` float32 identity limb-pose kinematics LUT, also reused as the linear compile-time texture placeholder for cooked default materials — **zero static bitmap textures on disk**; runtime trees always bind weak-cached 1024² synthesized atlases).

Graph 7.0 (bark) is the Studio's bark shader itself, generated as HLSL, where graphs up to 6.0 put the bark together by hand from the shared formulas. It draws the pine's layers and the plane's flakes as the Studio does. The vectors `BarkReliefParams`, `BarkMicroParams`, `BarkFinishParams`, `BarkSkinParams` and `BarkLichenColor` and the number `BarkMossStrength` are gone; twenty vectors from `telperion_mesh_bark_rows` take their place (below). A tree still fills in only the material that ships with the plugin: one of your own, set as `BarkMaterial`, gets no vectors and no maps, as before, and takes them from the C interface. Rebuild the FFI library and recook the default materials when upgrading.

Graph 6.0 (bark) reads the map laid like bricks (`bark_lay`), sheds bark that does not curl in flakes, and mixes the exposed colour in by `PeelResponse.replaced` where it read `amount`. The baked map and the shader belong together: recook `M_TelperionDefaultBark` when upgrading.

Graph 5.9 (bark) spaces the furrows along the wood by `PeelZones.y`, the plate stretch, which `telperion_mesh_exfoliation` now returns for every bark, and opens them by degree as wood thickens from one ridge to 2.5. The stretch is part of the baked atlas key. Rebuild the FFI library and recook the default materials when upgrading.

Graph 5.8 (bark) adds `BarkMossStrength` from `bark_moss_strength`: how much moss the bark carries, 0 to 1, with 0.5 the look of graph 5.7.

Graph 5.6 (bark and foliage) added, and graph 5.7 keeps:

- **Motion vectors.** `LimbPoseTexPrev` holds the pose the last frame was drawn with, and `PreviousFrameSwitch` reads it, so wind-moved wood, leaves and flowers write true motion vectors. TSR and motion blur no longer smear a crown in wind. A year swap starts the new tree from rest and writes no streak.
- **Autumn shedding.** A leaf disappears when `leaf_tint(LeafPhase, sky, 2 * AxisSeed - 1)` reaches 1, the same rule the core counts by, in the vertex offset and in the opacity mask. Persistent leaves stay on.
- **Season scale above 1.** A leaf scale over 1 in `SeasonLeafParams.x` now enlarges the leaf instead of being clamped.
- **Backlit autumn colour.** Light through a leaf takes the leaf's seasonal pigment: `LeafTransColor.rgb` runs through `leaf_season` with the inputs the reflected colour uses. Flowers and stalks keep their own colour.
- **Flower stalks.** Pedicels, shared stalks (rachises) and ribbons are expanded on the GPU from `FlowerStalkParams` by `TelperionStalk.ush`, a port of the Studio's `stalk.wgsl`. Stalk and cup take the colours `telperion_mesh_stalk_params` returns: young shoot wood's, turned by the family's `/material/stalkShare` to `/material/stalk*` and `/material/cup*`. `crates/telperion-ffi/tests/stalk_parity.cpp` compares the port with the core's own stalks. Stalks draw with the default material only: the CPU pose fallback and a custom flower material show the petals alone.
- **Flowers, fruit and cones.** Every flower is an instance that stays all year at its full size. How large its petals and its fruit are on a day, how ripe that is and how far a cone's scales stand open is looked up in one floating-point texture a tree, `FruitTex`, which the core fills (`telperion_mesh_fruit`); no season rule is written in the shader.
  - A tree without fruit carries the season's table alone, 16 KB. One that bears fruit also carries 80 bytes a flower: its own year, and where it hangs on three days.
  - **Fruit bends its stalk, so it moves with the season.** The shader hangs it between two days, three apart. While the season runs, a worker lays the next day by the core's own rule and a tenth of it goes to the card a frame, of one tree at a time. If the season runs too fast for that, the days lie farther apart. The fruit never jumps: what is not ready is waited for. After `SetSeason` to a day far away it takes about half a second to hang as it should.
  - **It hangs on the wood of the tree you built.** The tree is the one of `Age`, and a palm's clusters keep the fronds they had on the family's display day. Fruit that stays through the winter hangs on the tree it grew on, where the core draws it, until the buds open. A mesh of the next year's tree has the new twigs alone, so from then until the flowers open it shows last year's fruit on them. On a test cherry the core draws 480 fruits in those weeks and that mesh carries 730, some of them more than a metre from any of the 480.
  - A tree near the ground may hang a cluster a little differently from the Studio, which lays each one against the ground every day.
  - **Far off, a flower is as few corners as it can be.** The card moves every corner of every flower, and a cherry has 120,000 of them. Where each petal of the core's coarsest level is two triangles, the plugin draws it as one, and stalk and calyx as a flat strip: 17 corners in place of 36, or 25 in place of 45 with fruit. From a fortnight after its petals fall to a fortnight before the next open, a tree in fruit draws a second mesh without petals, 14 corners far off. Changing it makes that frame about 20 ms longer for a tree of 120,000 flowers, so one tree changes a frame.
  - Fruit draws with the default material only. The CPU pose fallback shows petals alone, and rays meet flowers while they bloom, but never fruit.

Rebuild `libtelperion_ffi` when you update the packaged materials.

Graph 5.3 (bark and foliage) adds: (1) Vulkan Hardware Ray Tracing-safe `Texture2DSample` atlas reads on `LeafAtlasA`/`LeafAtlasB` and `RayTracingQualitySwitch` lightweight Lumen RT branches, (2) 10-row `LimbPoseTex` GPU twig whip & 8-slot contact brush-flex matching `wind.wgsl::flex_twig` (with row-6 fetch gated behind active twig motion), live collider clearance on deformed wood and rigid blade attachments, and ground-pin support (`Bend.w`), (3) zero-rebuild GPU seasonal phenology (`SeasonLeafParams`, and for flowers `FruitTex` and `FruitClock`, which replaced `SeasonFlowerParams` with graph 7) driven in `< 1 ms` by `UTelperionTreeComponent::SetSeason` via `telperion_session_season_state`, canonical unscaled floret opening draws (`telperion_mesh_organ_opening_draws`), and distance-independent seasonal masking in `OpacityMask`, (4) `bAlwaysEvaluateWorldPositionOffset = false` so UE5 honors `WorldPositionOffsetDisableDistance`, and (5) single-pass merged vertex blade pose + WPO (`OutExpandedMeshLocalPos` / `OutPosedNormalWS` on `TelperionLimbPoseWPO`) with tree-distance-coherent sub-pixel curl/edge gating beyond 12.5 m. Runtime meshes use direct `FStaticMeshRenderData` construction (`bUseStaticMeshWood = true` default with automatic multi-LOD wood and ISM multi-LOD foliage from `telperion_mesh_{leaf,organ}_element_lods` + automatic area-preserving per-blade quad far LODs for SDF-masked leaves). Rebuild `libtelperion_ffi` and recook `M_TelperionDefaultBark`, `M_TelperionDefaultFoliage`, `M_TelperionDefaultFoliageRt`, and `T_TelperionIdentityLimbPose` together.

Graph 4.9 (foliage; bark stays compatible at 4.8) adds UV3/UV4 per-blade pivots (`telperion_mesh_leaf_pivots`) and `LeafPoseParams` (`telperion_mesh_leaf_pose_params`) with zero extra per-instance floats. In WPO, `Expanded`, `PosedNormal`, `OpacityMask`, and `FoliagePbr`, blades evaluate `blade_seed`, `leaf_flush_seed`, `leaf_blade_pose`, `leaf_chirality`, `leaf_cohort_shift`, `leaf_blade_color`, `leaf_surface_variation`, `leaf_sdf_warp_coord`, and `leaf_edge_cut`, and output world-space normals (`bTangentSpaceNormal = false`). Rebuild the FFI library and recook `M_TelperionDefaultFoliage` together with `TelperionMaterialMath.ush`.

Graph 4.8 reads `LeafPhase` from `telperion_mesh_leaf_phase`. The four components carry the autumn clock, spring flush, red pigment propensity and persistent leaf fraction. Slot 5 holds `-1` on withered fronds and `0.5 + 0.5 * axis_x` in [0, 1] on living foliage. Test its sign for withered tissue. Rebuild the FFI library and update the packaged materials together.

Graph 4.7 passes `BarkMaturityParams.x` as the fourth argument of `peel_response`. A positive `matureRadius` below 0.022 m lets narrow woody stems shed bark. For example, at 0.004 m the transition runs from 1.5 to 4 mm of radius. Upgrade both packaged default materials with the shader include.

Graph 4.6 adds `LeafBackPubescence` from `telperion_mesh_leaf_back_pubescence`. Density from 0 to 1 brightens and roughens the underside with procedural felt while preserving upper cuticle gloss. The default of zero keeps the existing shading. Rebuild the FFI library and recook the default materials when upgrading.

Graph 4.5 reads four vectors from `telperion_mesh_exfoliation`. `PeelFresh` carries linear RGB and curl, `PeelEarly` carries linear RGB and bark shedding, and `PeelLate` supplies the final exposed colour before the vertex bark pigment takes over. Its alpha is the specimen phase derived from the skeleton seed. `PeelZones` carries cell size in metres, plate stretch, edge lift and ridge scale in metres. By default, shedding fades in between 6 and 22 mm of branch radius, with smaller sheets on tapering branches. New tissue replaces coarse fissures and lenticels with fine grain. The curl normal fades at grazing angles. Frayed rims dry as they lift, and the adjacent younger tissue receives their contact shadow. A dormant material returns zeros but for the plate stretch (since graph 5.9); test `PeelEarly.w`, the shedding, for bark that sheds. The material struct is unchanged. The baked atlas key takes the shedding in where furrows cut layered bark.

Graph 4.2 takes `leafFormVariation` and `leafChromaVariation` from `telperion_mesh_blade_variation`. These two material values control differential blade expansion, folding and pigment response. The six per-instance floats stay unchanged. On the shared template only, UV1 and UV2 contain the local midrib axis and transverse offset from `telperion_mesh_leaf_frames`. A closed needle uses the axis to vary its growth and pigment independently on a spray. Its fourth component stores two radial coordinates as an integer in 1024–2047. A flat blade that a coarser level draws for several parts has 1040 there where it shows its upper face alone, −1048 where it shows its underside alone and −1040 where it shows both (`leaf_front`), and is shaded round (`leaf_round_normal`). A rigid shoot sheath has a zero axis and a marker of one. The graph uses the existing random stream and sky visibility. Its instance seed differs from Studio's packed leaf ID, so the same response curves can produce different individual patterns. Pass form variation, blade span in metres and developmental fold after thickness to `leaf_surface_curl` and `leaf_surface_curl_slopes`. Since graph 5.8 `leaf_surface_curl` also takes the half width from `leaf_half_width`, and `leaf_surface_curl_slopes` the derivatives of `leaf_lateral`, so a narrow blade ends in its own tip; the 5.7 asset does not compile against this include, so recook `M_TelperionDefaultFoliage` with it.

The graph reserves up to 22% headroom for strongly red backlighting, scaling all channels together. It uses effective depth from the mean transmission of each mip footprint. Rebuild the FFI library when updating the graph. Custom nodes using the private shader include should use `leaf_optical_transmittance` in place of `leaf_transmittance_albedo`, `leaf_scatter` or `transmitted` for the unlit coefficient. In graph 4.6 custom nodes call `leaf_cuticle(front, f0, rough, sheen_amount, density, grain)`. Pass zero for both new arguments to retain earlier results. Graph 3.7 also passes a leading face flag to `leaf_pigment`.

The shipped assets load and cook directly where they fit the engine and the plugin's code. Where one does not, on an engine before UE 5.9 or because the plugin's graph is newer than the shipped asset, `FTelperionRuntimeModule::StartupModule` and its `FGameDelegates::Get().GetModifyCookDelegate()` hook preserve installed plugin content and automatically generate only missing/incompatible defaults under `/Game/TelperionDefaults/`, scan them into the Asset Registry, and register their packages for cooking so placed actors, pure runtime-spawned native actors, and fractured detached branches all receive cooked GPU-WPO defaults with zero `DefaultGame.ini` edits. Runtime-built 3D leaf and flower static meshes register named material slot 0 (`TelperionOrganSlot0`) and per-vertex UV tangents directly into `FStaticMeshRenderData` before `InitResources()` so Virtual Shadow Maps, HWRT BLASes, and dynamic shadows bind slot 0 cleanly (`Section.MaterialIndex == 0`) with WPO shadow tracking enabled. Both Unreal Editor and packaged `UnrealGame` Development/Shipping builds visibly sway, shudder under axe blows, bend against terrain, and cast crisp dynamic leaf shadows right out of the box with **zero per-frame CPU vertex/instance re-uploads** (`O(N_limbs)`).

### Animate the year between mesh swaps

Enable `bEnableIntraYearGrowthTransition` on a living `UTelperionTreeComponent` with
static wood, GPU deformation and the default materials (graph 7.0). It defaults to
`false`. Build an initial tree, then call `StepGrowthYearOnly(1)` followed by
`FinalizeGrowthMesh(true)` once per year. Check both return values. A consecutive
swap starts at progress zero. Call the Blueprint function `SetGrowthProgress(float)`
each frame with the elapsed fraction of the year, ending at 1 for the complete tree.
For example, six frames per year can sample 0/6 through 5/6 before the next swap.
Finite inputs clamp to [0, 1]. Initial builds, skipped years, cut pieces and CPU pose
builds display the committed tree immediately.

The swap matches leaves by botanical key and retains the previous transforms only
for the comparison. Surviving pivots glide into place, new blades unfold along the
elongating shoot and shed blades shrink away. Hidden instances leave the component
at the next build. `SetSeason` still controls seasonal visibility independently.

The progress setter changes only `SeasonLeafParams.z` and `BarkGrowthFold` on the
dynamic material instances (MIDs). Both store 1 minus progress. There are no
Telperion allocations or mesh or BLAS rebuilds per call. Unchanged calls return
before entering UE. On a change, UE 5.9 internally allocates two 56-byte blocks
in `GameThread_UpdateMIParameter` to enqueue the render-thread updates. The
merged ray-tracing copies of the crown, one or up to eight, show the committed year
throughout.

### Cut a tree in your game

`CutTree` parts a tree along a plane, as a C++ call and as a Blueprint node. The normal is the way
out of what falls: straight down fells the tree, or takes its top off. This chops the tree a player
looks at:

```cpp
FHitResult Hit;
if (GetWorld()->LineTraceSingleByChannel(Hit, Eye, Eye + 300.0 * Look, ECC_Visibility))
{
    if (ATelperionTreeActor* Tree = Cast<ATelperionTreeActor>(Hit.GetActor()))
    {
        Tree->TreeComponent->OnPieceFell.AddUniqueDynamic(this, &AMyPlayer::Timber);
        Tree->TreeComponent->CutTree(Hit.ImpactPoint, FVector::DownVector, ETelperionCutTool::Chainsaw);
    }
}

UFUNCTION()
void Timber(ATelperionTreeActor* Piece) { Piece->PhysicsRoot->AddImpulse(...); }
```

- **The piece comes some frames later.** Both halves are made on a worker, a young tree's in tens
  of milliseconds, a large one's in up to a few seconds. The whole tree stays drawn, sways and
  can be hit until then. The worker also brings the wood to the card. The piece comes into the scene in parts, one a frame,
  100 km below its tree, so no frame carries all of it; several small pieces share a frame. Then stump and pieces
  replace the tree in one tick, bent as the wind held it, and a frame later they
  fall and `OnPieceFell` hands each over. A class of your own in `DetachedPieceClass` begins play before
  that: use the event for what belongs to the fall, and leave the actor alone until then. A component that
  does not tick calls `CommitGrowthBuild` itself until it returns `true`.
- **One cut can let go of several pieces.** A plane also goes through the limbs beside the trunk, and nothing holds
  those together any more. Each stem of at least `SmallestPieceKg` ("Smallest Piece" in the editor, 1 kg) falls on
  its own, and `OnPieceFell` is called for each, all in one frame and in no set order. The heaviest is the trunk:
  compare `PhysicsRoot->GetMass()`. The weight is that in the world: a tree scaled to twice its size weighs
  eight times as much. The heaviest stem is a piece whatever it weighs: a twig of 200 g pruned by itself comes
  by `OnPieceFell`, and `OnTwigsFell` is not called. Limbs whose wood touches at the cut stay together. The 1 kg
  is chosen by eye and cost, not from a source; at 0 every twig is a piece, and a level cut high in an old oak
  lets go of 200.
- **Lighter stems share one actor**, and `OnTwigsFell` hands it over in the same frame. Each falls by itself, tips
  over and lies still, but it is no body: it falls through boughs, trees and all that moves, and lies on what is
  static (`WorldStatic`) straight below. No wind moves it. The material moves it, by the same poses as the wind
  (`LimbPoseTex`), so with a material of your own that leaves those out the twigs stay in the air. Destroy the actor when you like.
- **Both ends show wood** with the tree's own rings and the marks of the tool: `Chainsaw`,
  `Handsaw`, `Axe` or `Break`. `CutWoodMaterial` replaces the material.
- **The piece is a body** with the weight of its green wood, 50 g at least, and its true middle, on the limb capsules.
  How it falls is your game's affair. `DetachedPieceClass` names the actor.
  Pieces of boughs that pass close by each other start clear of each other. As no capsule here is thinner than
  1.5 cm, those of thin limbs may still overlap, by about 1 cm, and so may one that ends right at the cut. Now and then two limbs have grown through each
  other. When a cut makes two pieces of them, their capsules push the pieces apart as they separate: by up to
  72 mm on a 60-year oak.
- **`ApplyAxeStrike`** takes a blow and deepens a notch in the limb's strength. The blow that goes through
  returns `bFractured` at once and cuts the tree there, with the axe's marks. The notch itself is not drawn yet.
  **`PruneAtPoint`** saws the nearest branch off in one go.
- **`GetCuts` and `ApplyCuts`** save and bring back a cut tree, together with the family:

  ```cpp
  Save->Family = Tree->GetFamilyJson();   Save->Cuts = Tree->GetCuts();
  Tree->LoadFamilyJson(Save->Family);     Tree->ApplyCuts(Save->Cuts);
  ```

  The tree grows again with each cut in its year. It is the one that was saved: but for a
  few, the same leaves stand in the same places, and the limbs are cut as wide. In its next year the limbs
  that lost weight lift. Neighbours set by `SetGrowthObstacles` are not remembered, and pieces on the ground
  are not saved.
- A tree grows on from its cuts. A fallen piece cannot be cut again, and a cut where no wood is does nothing.

### Trees appear as they are ready

A tree with `bAutoGenerateOnBeginPlay` is planted when play begins and made while the game
runs. The level opens at once, and each tree appears when it is ready. One tree is made at a
time, on a worker: the one nearest the player first, or in the order of the level while there
is no player. Trees of one species share their bark and leaves, which are baked once.

A tree takes as many threads as Unreal has background workers, two fewer than the computer has,
or one fewer without hyperthreading. On Linux they also run at Unreal's lowest priority, so the
game's own threads go first.

Code that needs the tree waits for it. Bind `OnTreeReady` in `BeginPlay` at the latest: for a tree
that `BeginPlay` plants it is never called before the tree's own `BeginPlay` has ended.

```cpp
if (Tree->IsTreeReady()) { Prepare(Tree); }
else { Tree->OnTreeReady.AddDynamic(this, &AMyGame::OnTree); }   // void OnTree(UTelperionTreeComponent* Tree, bool bStands)
```

`bStands` is `false` when the tree cannot be made, for a preset or file that does not exist,
say. The log has the reason, and the next tree is made all the same. Each tree answers once
after `BeginPlay`, so a loading screen can count the answers.

| Call before the tree stands | What happens |
|---|---|
| `CutTree`, `PruneAtPoint`, `ApplyAxeStrike` | Returns `false`, or an outcome without a hit, and logs that there is no tree yet. |
| `SetSeason`, `SetGrowthObstacles` | Kept. The tree appears in that season, and the years after it grow beside those neighbours. |
| `CommitGrowthBuild(true)`, `StepYears`, `FinalizeGrowthMesh`, `StepGrowthYearOnly` | Waits for this tree and shows it, ahead of its turn. The game stands still meanwhile, a few seconds for a species that is not baked yet. |
| `SetPreset`, `ChangeParameters`, `LoadFamilyJson`, `ApplyCuts`, `InitializeEmptySession*` | Replaces the tree, on the game thread as always. |
| `StepGrowthYearAsync` | Returns `false`. |
| `CommitGrowthBuild(false)` | Shows the tree if it is ready to be shown, else returns `false`. |
| `GetFamilyJson`, `Seed`, `InitialAgeYears` | Already those of the tree to come. |
| `GetTelperionMesh`, `GetWindSolver`, `GetCrownSummary` | Nothing yet: a null pointer or `false`. |
| Destroying the component or its actor, or ending play | The tree is given up. What the worker has in hand ends in the background and frees itself. |

A film or a test that must have every tree in its first frame calls `CommitGrowthBuild(true)`
on each.

### Build the next year on a worker

`StepYears` and `FinalizeGrowthMesh` grow and mesh the tree on the game thread. For a
large tree that is one long frame. `StepGrowthYearAsync(Years, bFastGrowthStep)` does the
same work on a worker thread. The current tree stays on screen, sways and can be cut
until the new one replaces it.

```cpp
Tree->bEnableIntraYearGrowthTransition = true;   // optional: glide into the new year
Tree->StepGrowthYearAsync(1, /*bFastGrowthStep=*/true);
// A ticking component commits the year by itself when it is ready. Without ticking:
if (Tree->CommitGrowthBuild(/*bWait=*/false)) { /* the new year is on screen */ }
```

A ticking component shows the year at the first tick after the worker is done, whatever
the beat. To swap on a fixed beat, turn its tick off (`SetComponentTickEnabled(false)`),
start a year as soon as the last one is shown and call `CommitGrowthBuild(true)` on the
beat; it waits only if the worker is not done. Without its tick the component neither
sways nor follows contacts by itself: step the solver each frame with
`telperion_wind_step(GetWindSolver(), ...)` and call `UpdateGpuPosesNow()`. The solver takes the
wind's direction in degrees, 0 toward the world's -Y and 90 toward +X, for a tree whose turn it knows.
`telperion_wind_set_body_motion` tells it, and the component calls that only while it ticks.
When a year takes longer to build than the beat lasts, set `GrowthYearsAhead` above 1. Then
`StepGrowthYearAsync` starts the next year as soon as the last one is built, not only once
it is shown, until that many builds wait, however many years each grows. Call it each
frame: it returns `false` when there is nothing to start. `CommitGrowthBuild` shows them in
order, one per call. Each waiting build holds its whole tree in memory.
`IsGrowthBuildRunning()` tells whether a year is still to come. Each component runs one
build at a time. The build owns the growth session until its year is committed, so other
calls meanwhile behave like this:

| Call during a build | What happens |
|---|---|
| `StepGrowthYearAsync` | Returns `false`, unless `GrowthYearsAhead` leaves room and the last year is built. The running build is not disturbed. |
| `StepYears`, `StepGrowthYearOnly`, `FinalizeGrowthMesh`, any other rebuild | Waits for the build, commits its year, then does its own work. With several years ahead, the newest one is shown and those before it are skipped. |
| `SetSeason` | Acts at once on the tree on screen. The new year takes the same season. |
| `SetGrowthObstacles` | Kept, and used for the years after those already started. An obstacle out of range returns `false` and leaves the kept ones as they are. |
| Changing how the tree is drawn (`MinWoodRadiusMeters`, `WoodRadialSegmentsCap`, `FoliageLodPixelError`, an override mesh, the growth transition and so on) | The year is meshed once more on the game thread when it is committed, with the new setting. Its growth is not repeated. With several years ahead, that is the newest one, and those before it are skipped. |
| `GetCrownSummary` | Describes the crown the oldest build still waiting started from: the tree on screen, unless `StepGrowthYearOnly` had grown the session past it. |
| `ApplyAxeStrike`, wind, contacts | Act on the tree on screen. Its notches carry over to the new year. |
| `CutTree`, `PruneAtPoint`, a strike that goes through | The call returns at once. The cut is made on the new tree once its year is shown, and `OnPieceFell` follows. Until the cut has begun, `StepGrowthYearAsync` returns `false`. |
| `SetPreset`, `ChangeParameters`, `LoadFamilyJson`, `InitializeEmptySession*` | The new tree replaces the old one and the build is thrown away. If the input is refused, both stay. |
| Destroying the component or its actor | The build is thrown away. Nothing waits for it. |

### The crown's shadow through autumn

With hardware ray tracing on, a crown's shadow comes from opaque merged copies of its
leaves, which no material can thin out. A tree that sheds therefore has eight of them,
each an equal share of its leaves in the order they fall, and each is hidden at the
moment the middle leaf of its share falls. The ground shadow follows the crown to within
a sixteenth of its leaves. Leaves that never fall sit in the piece that is never hidden.
An evergreen keeps one piece.

### Trees in full bloom and the card's memory

Walking towards several trees in full bloom can fill the graphics card's memory for a
moment, because Unreal's list for virtual shadow maps is made anew at each new size.
Frames stall, and the memory comes back when nothing in view changes any more. A game
that meets this can set `r.Shadow.Virtual.NonNanite.MaxCulledInstanceAllocationSize=16777216` and
`r.Shadow.Virtual.NonNanite.CulledInstanceAllocationFactor=4`. They hold for the whole
game; Unreal logs one error in a development build, and in a much larger scene shadows
could go missing. The changelog of 0.8.0 has the figures.

### Lumen Distance Fields (UE 5.9)

Enable mesh distance fields in your project's `Config/DefaultEngine.ini` under `[/Script/Engine.RendererSettings]` (or **Project Settings -> Engine -> Rendering -> Software Ray Tracing -> Generate Mesh Distance Fields**) so Lumen GI and reflections run cleanly with no distance-field warning:

```ini
[/Script/Engine.RendererSettings]
r.GenerateMeshDistanceFields=True
r.VelocityOutputPass=1
```

Setting `r.VelocityOutputPass=1` outputs WPO motion vectors directly during the BasePass instead of re-evaluating limb/foliage WPO in a separate opaque velocity pass, preserving exact TSR motion vectors while roughly halving forest vertex cost.

### GPU Limb-Pose & Twig Brush-Flex Texture Parameters (`LimbPoseTex`)

Every tick, `UTelperionTreeComponent` packs the compact `N_limbs` cantilever poses, per-limb twig whip parameters, up to 8 historical twig impulse slots and the current physical colliders into a dynamic `UTexture2D` (`PF_A32B32G32R32F`, `NextPow2(max(PoseCount, 16, 8 + LiveCount)) x 10 with capacity retained`, nearest-filtered, no mipmaps) via `UpdateTextureRegions` and automatically binds these parameters on per-component `UMaterialInstanceDynamic` instances created from `BarkMaterial`, `LeafMaterial`, and `FlowerMaterial`:

- **`LimbPoseTex`** (`TextureObjectParameter`, `LinearColor`, `MipLevel = 0`, `FromTextureAsset` nearest clamp), reproducing cantilever limb deformation, ground-pin blending, and exact GPU twig brush-flex (`wind.wgsl::flex_twig`):
  - **Row 0 (`v = 0.5 / 10.0`):** `RestPivotUE.xyz` (cm), `w` = `1 / length_cm`.
  - **Row 1 (`v = 1.5 / 10.0`):** `DeformedPivotUE.xyz` (cm), `w` = local gust strength.
  - **Row 2 (`v = 2.5 / 10.0`):** `BaseQuatUE.xyzw` (inherited ancestor rotation quaternion).
  - **Row 3 (`v = 3.5 / 10.0`):** `DirUE.xyz` (unit rest axis), `w` = signed flexibility weight (`< 0` marks a ground-anchored trunk so `LocalPos.z <= 0` stays fixed).
  - **Row 4 (`v = 4.5 / 10.0`):** `BendUE.xyz` (local cantilever bend rotation vector in radians), `w` = ground-pin blend height in cm (`0` off).
  - **Row 5 (`v = 5.5 / 10.0`):** `TwigWhipUE.xyz` (twig lag rotvec in radians, rest-limb space), `w` = limb core radius in cm.
  - **Row 6 (`v = 6.5 / 10.0`):** `TwigReachCm` (`x`), `TwigRootCm` (`y`).
  - **Row 7 (`v = 7.5 / 10.0`):** Active contact impulse slot `k` (`0..7`): `StartUE.xyz` (cm), `w` = `RadiusCm`.
  - **Row 8 (`v = 8.5 / 10.0`):** Active contact impulse slot `k`: `SpanUE.xyz` (cm), `w` = `1 / len_cm^2` (`0` for a sphere).
  - **Row 9 (`v = 9.5 / 10.0`):** Active contact impulse slot `k`: `FlexUE.xyz` (deflection vector in radians), `w` = unused.
  - **Columns 8 onward** carry live contacts independently of the spring slots. Row 7 holds the current local center and solid radius in cm. Row 8 holds the normalized push vector and the tree’s maximum scaled blade reach in cm. Row 9 holds the travel direction from consecutive live centers. Keep custom contacts in stable list order across frames.
- **`LimbPoseTexPrev`**: the same ten rows as the last frame was drawn with. Read it through `PreviousFrameSwitch` in a custom material to write correct motion vectors. When no new pose is uploaded, it catches up with `LimbPoseTex` on the next frame.
- **`LimbPoseTexWidth`** (`ScalarParameter`): power-of-two texture width (`u = (floor(LimbId + 0.5) + 0.5) / max(LimbPoseTexWidth, 1.0)`).
- **`LiveCount`** (`ScalarParameter`) counts current physical contacts. `TelperionClearance.ush` projects wood and leaf pivots using the same blade reach and a 2 cm smooth transition. The rotated blade offset is added afterward. Use `SetCustomWindContacts` with a physical radius per solid sphere each frame and pass an empty list on release. The eight impulses continue to decay independently.
- **`TwigSlotCount`** (`ScalarParameter`): number of active twig impulse slots in rows `7..9` (`0..8`; enables an O(1) GPU early-out when idle).
- **Zero-Rebuild Seasonal Parameters:** `SeasonLeafParams` `(leaf_scale, leaf_keep, GrowthFold, 0)` (`leaf_scale` may exceed 1) and `FruitClock` (how long ago the tree began to flower, how far apart its flowers open and how long they last), updated in `< 1 ms` by `SetSeason` alongside `LeafPhase` with zero CPU mesh rebuilds.
- **Unified Path B Default Material Parameters** (bound automatically on default `BarkMID`, `LeafMID`, and `FlowerMID` from `telperion_mesh_material_params`, `telperion_mesh_bark_rows`, `telperion_mesh_exfoliation` and runtime `telperion_bake_{bark,leaf}_maps`):
  - Bark: `BarkGrowthFold`, `BarkAtlasA`, `BarkAtlasB`; from `telperion_mesh_bark_rows`, in its order: `BarkBase`, `BarkRelief`, `BarkStructure`, `BarkMottle`, `BarkFissureTint`, `BarkCrestTint`, `BarkWeatheringTint`, `BarkOrientationTint`, `BarkShoot`, `BarkMature`, `BarkMaturityParams`, `BarkInnerPeriderm`, `BarkLichen`, `BarkLenticels`, `BarkPeel`, `BarkReflectance`, `BarkPlates`, `BarkPlateEdge`, `BarkGrain`, `BarkMoss`; from `telperion_mesh_exfoliation`: `PeelFresh`, `PeelEarly`, `PeelLate`, `PeelZones`. `bark_rows` in `crates/telperion-materials/src/inputs.rs` names every number.
  - Foliage / Flowers: `LeafAtlasA`, `LeafAtlasB`, `LeafFrontColor`, `LeafBackColor`, `LeafDeadColor`, `LeafTransColor`, `LeafMarginColor`, `LeafOpticsParams`, `LeafBackPubescence`, `LeafPhase`, `LeafPoseParams`, `LeafOpticalExtra` (`.x = leaf_diffuse_transmission` bound but unused since Unreal supplies the scattering lobe, `.y = leaf_sheen`, `.z = leafFormVariation`, `.w = leafChromaVariation`), `LeafVariationParams`, `IsFlowerOrgan`, `SeasonLeafParams`, and on flowers `FruitTex`, `FruitClock`, `FruitForm`, `FruitPlaces` ("Flowers, fruit and cones"), `FlowerStalkParams`, `StalkColor` and `StalkCupColor` from `telperion_mesh_stalk_params`.
- Blueprint/C++ getters: `GetLimbPoseTexture()` and `GetLimbPoseTextureWidth()`.
- If you plug in a custom material that does not sample `LimbPoseTex` and want legacy CPU vertex/instance updates instead, opt in via `bUseCpuPoseFallback = true` (defaults to `false`; while enabled, component MIDs bind the `1x10` identity pose texture so WPO materials never double-deform).

### Vertex & Instance Attributes for Custom Substrate / Lumen Materials

`UTelperionTreeComponent` uploads static wood and 3D foliage once per build/growth step with rich botanical attributes so Substrate materials need no per-species switches:

- **Wood (`UStaticMeshComponent` by default via `bUseStaticMeshWood = true` with direct `FStaticMeshRenderData` & multi-LOD, or `UProceduralMeshComponent` when `bUseStaticMeshWood = false` / `bUseCpuPoseFallback = true`):**
  - `VertexColor.RGB`: linear bark reflectance from the tree's `MaterialParams`.
  - `VertexColor.A`: continuous root-buttress valley concavity in `[0, 1]` (peaks inside recessed root-flare valleys; `0.0` elsewhere).
  - `UV1.x`: normalized bark maturation (`1.0` mature lower bole -> `0.0` young outer shoots).
  - `UV1.y`: `LimbId` for `LimbPoseTex` lookup, `floor(UV1.y + 0.5)`. From graph 5.7 a fifth of the share of the bark's relief that stands in the mesh is added to it (`1.0` low furrowed trunk and roots -> `0.0` everywhere else and on LOD1/LOD2): `saturate(5.0 * (UV1.y - floor(UV1.y + 0.5)))`. A custom material that traces its own bark parallax multiplies it by what that leaves.
  - `UV2.x`: effective wood cross-section radius in metres (`r + buttress` on flared trunks).
  - `UV2.y`: volumetric 3D Beer-Lambert `sky_visibility` in `[0, 1]`.
  - `UV3.xy`, `UV4.xy` & `UV5.x`: wrap-safe share-weighted dual-chart parent collar coordinates `(parent_along * share, parent_radius * share)`, `(cos(parent_angle_rad) * share, sin(parent_angle_rad) * share)`, and `parent_share` packed from `telperion_mesh_wood_contacts` (`parent_share == 0` outside welded collars).
  - `UV5.y` and `UV6.xy` store the XYZ offset to the previous bud in centimetres on static wood, zero on older wood.
  - `UV0.x`: distance along the wood in metres, counted from where the tree's seed starts its bark (0 to 8 m at the foot, so on a whole tree subtract the mesh's smallest value for the distance from the foot, and keep that value for a log sawn from it, which has lost the foot); `UV0.y`: unwrapped circumference angle turn, likewise turned by the seed (`[0, 1]` base, extending up to `~1.5` across seam-split triangles so bark interpolates seamlessly — sample periodically via `frac(UV0.y)` or wrap addressing in custom materials).
  - **Substrate Bark Material (`M_TelperionBark`):** enable Substrate in Project Settings; blend two `Substrate Slab BSDF` slabs (fissured mature bark vs smooth young shoot bark) driven by `VertexColor.A`, evaluate procedural bark normal + cavity height along `UV0`, keep Roughness in `0.78–0.92`, and wire `LimbPoseTex` / `LimbPoseTexWidth` + `LocalPosition (Primitive)` into **World Position Offset**.
- **3D Leaves & Flowers (`UInstancedStaticMeshComponent`):**
  - `PerInstanceCustomData[0..5]`: `(LimbId, RestPivotUE.X, RestPivotUE.Y, RestPivotUE.Z, SkyVisibility, AxisSeedOrWitheredSentinel)` uploaded once per build (10 floats for leaves, 8 for flowers) so foliage WPO evaluates the exact cantilever at the petiole pivot and rigidly rotates the blade by `BaseQuat * q_tan`, while pixel shading receives exact volumetric 3D `sky_visibility` and withered status.
  - Leaves also carry a signed cohort at `[6]` (positive emerging, zero retained, negative shedding) and the XYZ pivot offset in centimetres at `[7..9]`. All four are zero outside transitions.
  - A flower's `[1..3]` is the seat of its inflorescence on the wood, not its own base, so that a whole cluster moves as one. `[5]` is its opening draw in [0, 1), up to 2 on a palm that flowers all year, or `-1` for a shared stalk. `[6]` is its share of the stalk's full length, or on a tree that bears fruit its place in the core's order of organs, by which the shader finds that share in `FruitTex`, and `[7]` is above 0 where stalks fork, so that a stalk stands before its own flower opens. On a shared stalk `[7]` is its radius in metres. The shared stalks are a component of their own, `GetRachisInstancesComponent()`.
  - **Substrate Foliage Material (`M_TelperionLeaf`):** set **Two-Sided** and `bUsedWithInstancedStaticMeshes = true`, use a `Substrate Slab BSDF` (or `Two Sided Foliage`) with **Subsurface Mean Free Path** driven by warm transmitted green/amber (`~0.08–0.25 cm` thickness) so backlit crowns glow naturally under Lumen GI and Virtual Shadow Maps, and wire `PerInstanceCustomData[0..3]` + `LimbPoseTex` / `LimbPoseTexWidth` + `LocalPosition (Primitive)` into **World Position Offset**.

## 5. Import a Real Swiss Alpine Valley (`swissALTI3D`)

Use `scripts/fetch-swissalti3d.py` to download official 2 m LiDAR elevation tiles from swisstopo's Open Government Data STAC API (`© swisstopo`) and emit a UE5-ready 16-bit PNG Landscape heightmap plus an ecological tree-placement JSON:

```bash
# Built-in presets: lauterbrunnen, val-fex, val-verzasca
python3 scripts/fetch-swissalti3d.py --preset lauterbrunnen --size 1009 --out ./alpine_lauterbrunnen
```

Outputs in `./alpine_lauterbrunnen/`:
- `heightmap_16bit.png` — 16-bit grayscale PNG mosaicked across intersecting tiles and resized to UE5's recommended `1009x1009` vertex grid.
- `placements.json` — ecological tree coordinates (`x_m`, `y_m`, `elevation_m` a.s.l., `ue5_local_z_cm` relative to the Landscape actor's `Z = 0` midpoint, `slope_deg`, `preset`, `age`, `seed`), UE5 Landscape `scale_cm` (`X`, `Y`, `Z`), `origin_z_cm` (midpoint elevation in cm), and `© swisstopo` attribution.

In Unreal Engine 5:
1. Open **Landscape Mode -> Manage -> Import from File**, select `heightmap_16bit.png`.
2. Enter the exact `ue5_landscape.scale_cm` (`X`, `Y`, `Z`) printed by `fetch-swissalti3d.py` (where `Z = (max_m - min_m) * 100 / 512`).
3. Leave the Landscape Actor at `Location Z = 0` and spawn trees at `(x_m * 100, y_m * 100, ue5_local_z_cm)` — **or** set the Landscape Actor's `Location Z = ue5_landscape.origin_z_cm` if spawning trees at absolute sea-level `elevation_m * 100`.
4. Spawn `ATelperionTreeActor` instances from `placements.json` (via Editor Utility Blueprint or PCG JSON reader) with `bEnableTerrainContacts = true` so felled trees crash down the real Alpine hillside and bend their branches against the sloped Landscape!

## 6. Make the release zip (maintainers)

`scripts/ue-release-zip.sh <commit> <out-dir>` makes the Linux zip and its `.sha256` from a commit, never from the working tree. It builds the native library with Unreal's own toolchain, so that the plugin starts on older Linux systems, runs `BuildPlugin`, and refuses a zip that lacks a file, holds object or debug files, or names a folder of the build machine. It needs `bwrap` (the bubblewrap package): Unreal builds in a private `/mnt`, so that no folder of yours ends up in the library. The commit must carry one version in both `package.json` and `Telperion.uplugin`, or the script stops at once. Keep the output off `/tmp`:

```bash
taskset -c 0-1 scripts/ue-release-zip.sh HEAD ~/.cache/telperion-release/zip
```

Measured on 23 December 2026: 10 minutes on two threads, 3.2 GiB peak memory. `taskset` keeps Unreal's build tool to the two threads.

Before a release, unzip the result into a new project made from Unreal's **Blank** template, with `TELPERION_REPO_ROOT` and `LD_LIBRARY_PATH` unset. Grow a tree, look at it, and package the project as a game. Packaging took 8 minutes and 3.3 GiB on the same two threads.
