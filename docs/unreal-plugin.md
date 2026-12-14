# Telperion for Unreal Engine 5.4 – 5.9 (Arch / Omarchy Linux)

Telperion ships a native zero-panic C99 library (`libtelperion_ffi.so`, `telperion_ffi.dll`, `libtelperion_ffi.dylib`) and an idiomatic UE5 C++ plugin (`plugins/unreal/Telperion/`) that brings incremental botanical growth, continuous 460-parameter species blending, and **always-physical cantilever limb dynamics** (wind, actor pushes, multi-hit axe chopping, branch severing, trunk felling above the buttress stump, and sloped-terrain branch bending) into Unreal Engine 5.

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
3. Verify the staged plugin compiles and packages cleanly against Unreal Engine 5.9 with `RunUAT.sh BuildPlugin` (no `TELPERION_REPO_ROOT` or `LD_LIBRARY_PATH` required):
   ```bash
   ~/UnrealEngine/UE_5.9/Engine/Build/BatchFiles/RunUAT.sh BuildPlugin \
     -Plugin="<YourUE5Project>/Plugins/Telperion/Telperion.uplugin" \
     -Package="/tmp/telperion-ue59-pkg" \
     -TargetPlatforms=Linux -Rocket
   ```
   Or regenerate project files and build your UE5 editor target:
   ```bash
   ~/UnrealEngine/UE_5.9/Engine/Build/BatchFiles/Linux/Build.sh \
     YourProjectEditor Linux Development \
     -Project="$(pwd)/YourProject.uproject" -WaitMutex
   ```
4. Open the project and verify **Edit -> Plugins -> Procedural -> Telperion Botanical Trees** is enabled.
5. Drag **`ATelperionTreeActor`** into a level (or attach **`UTelperionTreeComponent`** to any Actor). Call `ApplyAxeStrike`, `PruneAtPoint`, `StepYears`, `SetPreset`, `BlendPresets`, or `SetSeason` from Blueprint or C++.
6. **Automated Offscreen Vulkan Visual QA:** Before shipping any plugin or shader change, run the permanent headless UE 5.9 Visual QA harness (`scripts/ue-visual-qa.sh`) documented in **[docs/unreal-qa.md](unreal-qa.md)** to verify leaf/blossom shadow casting, procedural bark relief, outward shading, material slots, and Age-40 Vulkan FPS.

## 4. Path B Mathematical Procedural PBR Bark & Foliage Materials (O(N_limbs) GPU Deformation)

`ATelperionTreeActor` ships with cookable, **100% mathematical procedural PBR** GPU World Position Offset (WPO) default material assets under `Content/Materials/` (zero static bitmap textures and zero species branches — all surface variation flows continuously from `telperion_mesh_procedural_pbr` / `TelperionProceduralPbrInfo` derived from `MaterialParams`):

- **`M_TelperionDefaultBark`** (`MSM_DefaultLit`): single-pass HLSL procedural bark shader over cylindrical `UV0` (`along_m`, seamless periodic `angle_turn`), `UV1.x` (`bark_maturation`), `VertexColor.RGB`, and `VertexNormalWS`, generating anastomosing vertical fissures, transverse blocky plate cracks, fine fibrous cork micro-grain, horizontal lenticels, analytical tangent-space `Normal`, crevice-darkened & crest-weathered `BaseColor`, subtle lower-bole/upward moss & lichen weathering, micro-`Roughness`, and fissure `AmbientOcclusion`. Driven automatically by continuous `BarkFissureDepth`, `BarkFurrowFreq`, `BarkPlateAspect`, `BarkLenticelStrength`, `BarkLenticelDensity`, `BarkLenticelTint`, `BarkRoughnessMin`, `BarkRoughnessMax`, `BarkCreviceDarken`, `BarkCrestLighten`, `BarkMossStrength`, and `BarkGrainStrength` MID scalar parameters.
- **`M_TelperionDefaultFoliage`** (`MSM_TwoSidedFoliage`, `TwoSided = true`, `MATUSAGE_InstancedStaticMeshes = true`): single-pass HLSL procedural leaf/blossom shader over `UV0`, `FoliageBaseColor`, and `PerInstanceRandom`, generating tapering midrib + pinnate lateral vein analytical tangent-space `Normal`s, per-instance organic hue/value variation, cuticle micro-`Roughness`, and vein-thickness-modulated backlit `SubsurfaceColor`. Driven automatically by `LeafVeinScale`, `LeafVeinContrast`, `LeafTransmissionStrength`, `LeafTransmissionColor`, `LeafBaseRoughness`, `LeafHueVariation`, and `LeafValueVariation` MID parameters.
- **`T_TelperionIdentityLimbPose`**: `1x5` `PF_A32B32G32R32F` identity pose texture, hard-referenced alongside the two default materials on `UTelperionTreeComponent`'s CDO.

On UE 5.9, those shipped assets load and cook directly without writing anything; on earlier supported engines (UE 5.4–5.8) where UE 5.9 `.uasset`s cannot load, `FTelperionRuntimeModule::StartupModule` and its `FGameDelegates::Get().GetModifyCookDelegate()` hook preserve installed plugin content and automatically generate only missing/incompatible defaults under `/Game/TelperionDefaults/`, scan them into the Asset Registry, and register their packages for cooking so placed actors, pure runtime-spawned native actors, and fractured detached branches all receive cooked GPU-WPO defaults with zero `DefaultGame.ini` edits. Runtime-built 3D leaf and flower static meshes register named material slot 0 (`TelperionOrganSlot0`) and per-vertex UV tangents before `BuildFromMeshDescriptions` so Virtual Shadow Maps and dynamic shadows bind slot 0 cleanly (`Section.MaterialIndex == 0`) with WPO shadow tracking enabled. Both Unreal Editor and packaged `UnrealGame` Development/Shipping builds visibly sway, shudder under axe blows, bend against terrain, and cast crisp dynamic leaf shadows right out of the box with **zero per-frame CPU vertex/instance re-uploads** (`O(N_limbs)`).

### Lumen Distance Fields (UE 5.9)

Enable mesh distance fields in your project's `Config/DefaultEngine.ini` under `[/Script/Engine.RendererSettings]` (or **Project Settings -> Engine -> Rendering -> Software Ray Tracing -> Generate Mesh Distance Fields**) so Lumen GI and reflections run cleanly with no distance-field warning:

```ini
[/Script/Engine.RendererSettings]
r.GenerateMeshDistanceFields=True
```

### GPU Limb-Pose Texture Parameters (`LimbPoseTex`)

Every tick, `UTelperionTreeComponent` packs only the compact `N_limbs` cantilever poses into a dynamic `UTexture2D` (`PF_A32B32G32R32F`, `NextPow2(PoseCount) x 5`, nearest-filtered, no mipmaps) via `UpdateTextureRegions` (measured on an age-40 oak with 252k wood verts & 31.5k leaves using the Path B procedural PBR bark & foliage materials and VSM shadows over 120 GPU-synced live-ticking frames: `0.069 ms/frame` standalone FFI step + 5-row pose pack, `1.50 ms/frame` full UE 5.9 `World->Tick`, and `11.04 ms/frame` / `90.5 FPS` end-to-end `1280x720` Vulkan offscreen rendering on RTX 3080) and automatically binds these parameters on per-component `UMaterialInstanceDynamic` instances created from `BarkMaterial`, `LeafMaterial`, and `FlowerMaterial`:

- **`LimbPoseTex`** (`TextureObjectParameter`, `LinearColor`, `MipLevel = 0`, `FromTextureAsset` nearest clamp), reproducing `telperion_core::wind::LimbPose::deform` identically on the GPU:
  - **Row 0 (`v = 0.5 / 5.0`):** `RestPivotUE.xyz` (cm), `w` = `1 / length_cm`.
  - **Row 1 (`v = 1.5 / 5.0`):** `DeformedPivotUE.xyz` (cm), `w` = local gust strength.
  - **Row 2 (`v = 2.5 / 5.0`):** `BaseQuatUE.xyzw` (inherited ancestor rotation quaternion).
  - **Row 3 (`v = 3.5 / 5.0`):** `DirUE.xyz` (unit rest axis), `w` = signed flexibility weight (`< 0` marks a ground-anchored trunk so `LocalPos.z <= 0` stays fixed).
  - **Row 4 (`v = 4.5 / 5.0`):** `BendUE.xyz` (local cantilever bend rotation vector in radians).
- **`LimbPoseTexWidth`** (`ScalarParameter`): power-of-two texture width (`u = (floor(LimbId + 0.5) + 0.5) / max(LimbPoseTexWidth, 1.0)`).
- **`FoliageBaseColor`** (`VectorParameter`, bound on default `LeafMaterial` & `FlowerMaterial` MIDs): linear leaf/autumn or petal reflectance from `telperion_mesh_material`.
- Blueprint/C++ getters: `GetLimbPoseTexture()` and `GetLimbPoseTextureWidth()`.
- If you plug in a custom material that does not sample `LimbPoseTex` and want legacy CPU vertex/instance updates instead, opt in via `bUseCpuPoseFallback = true` (defaults to `false`; while enabled, component MIDs bind the `1x5` identity pose texture so WPO materials never double-deform).

### Vertex & Instance Attributes for Custom Substrate / Lumen Materials

`UTelperionTreeComponent` uploads static wood and 3D foliage once per build/growth step with rich botanical attributes so Substrate materials need no per-species switches:

- **Wood (`UProceduralMeshComponent`):**
  - `VertexColor.RGB`: linear bark reflectance from the tree's `MaterialParams`.
  - `VertexColor.A` and `UV1.x`: normalized bark maturation (`1.0` mature lower bole -> `0.0` young outer shoots).
  - `UV1.y`: integer `LimbId` for `LimbPoseTex` lookup.
  - `UV0.x`: distance along branch in metres; `UV0.y`: unwrapped circumference angle turn (`[0, 1]` base, extending up to `~1.5` across seam-split triangles so bark interpolates seamlessly — sample periodically via `frac(UV0.y)` or wrap addressing in custom materials).
  - **Substrate Bark Material (`M_TelperionBark`):** enable Substrate in Project Settings; blend two `Substrate Slab BSDF` slabs (fissured mature bark vs smooth young shoot bark) driven by `VertexColor.A`, evaluate procedural bark normal + cavity height along `UV0`, keep Roughness in `0.78–0.92`, and wire `LimbPoseTex` / `LimbPoseTexWidth` + `LocalPosition (Primitive)` into **World Position Offset**.
- **3D Leaves & Flowers (`UInstancedStaticMeshComponent`):**
  - `PerInstanceCustomData[0..3]`: `(LimbId, RestPivotUE.X, RestPivotUE.Y, RestPivotUE.Z)` uploaded once per build (`NumCustomDataFloats = 4`) so foliage WPO evaluates the exact cantilever at the petiole pivot and rigidly rotates the blade by `BaseQuat * q_tan`.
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
