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

`ATelperionTreeActor` ships with cookable, **100% mathematical procedural PBR** GPU World Position Offset (WPO) default material assets under `Content/Materials/` sharing one canonical core source (`crates/telperion-materials`) with WebGPU Studio (zero static bitmap textures on disk and zero species branches — all surface variation flows continuously from `telperion_mesh_material_params_v2`, `telperion_mesh_exfoliation` and `telperion_mesh_leaf_back_pubescence`, runtime-synthesized 1024² linear RGBA8 mip-chain atlases via `telperion_bake_bark_maps` / `telperion_bake_leaf_maps` cached by 64-bit parameter hash, and canonical WGSL-transpiled `Shaders/Private/TelperionMaterialMath.ush`):

- **`M_TelperionDefaultBark`** (`MSM_DefaultLit`, `BLEND_Opaque`): includes `/Plugin/Telperion/Private/TelperionMaterialMath.ush` (auto-generated via `naga` from `material_math.wgsl` and `exfoliation.wgsl` in `crates/telperion-materials/src/shaders/`) and samples runtime-synthesized 1024² 4-pass fracture bark atlases (`BarkAtlasA`, `BarkAtlasB`) over dual-chart seam-free cylindrical coordinates with branch-collar swirl (`bark_coords_collar` + `bark_blend`), canonical radius/height bark maturation (`bark_age_eval` via `BarkMaturityParams`), POM height parallax + directional light-ray horizon self-shadowing (`bark_pom_fade`, `bark_pom_refine`, `bark_horizon_step`, `bark_horizon_shade` driven by `directional_occlusion` and `AtmosphericLightVector`), `fwidth`-clamped 3-octave `bark_micro_fibre` + `cork` grain, chalky lichen rosettes (`bark_rosette_patina`), clean pure-pigment `BaseColor` with cavity × volumetric `sky_visibility` × directional POM horizon routed solely to UE5 `AmbientOcclusion` (zero triple-darkening on `BaseColor`), matte biological roughness (`bark_roughness_eval`, clamped to `[0.78, 0.98]` before fresh exfoliated tissue lowers it by up to 0.19, reaching 0.59), modest dielectric `Specular` (`<= 0.38`), and girth-gated 3D trunk silhouette ridge displacement (`bark_displacement_offset`) combined with `LimbPoseTex` WPO.
- **`M_TelperionDefaultFoliage`** (`MSM_TwoSidedFoliage`, `BLEND_Masked`, `OpacityMaskClipValue = 0.5`, `TwoSided = true`, `MATUSAGE_InstancedStaticMeshes = true`): includes `/Plugin/Telperion/Private/TelperionMaterialMath.ush` and samples runtime-synthesized 1024² SDF leaf atlases (`LeafAtlasA`, `LeafAtlasB`) at `float2(UV0.x, 0.5 + 0.5 * UV0.y)` for crisp palmate/lobed/serrated leaf cutouts (`leaf_alpha_eval` in a dedicated lightweight `OpacityMask` subgraph), bullation + multi-order venation tangent-space normals, front/back face albedo with bounded red and green pigment lifts for ACES (`LeafFrontColor`, `LeafBackColor`, `LeafDeadColor`, `leaf_pigment`, `hue_shift`, `leaf_margin_eval`), physical dielectric cuticle reflectance (`cuticleF0` + bounded non-Fresnel `leaf_sheen` modulation clamped to `0.435–0.56` on upper faces before filtering, zero double-Fresnel sheen injection) & natural leaf roughness (resolved upper cuticle `0.22–0.46` including veins, underside `0.58–0.99`), canonical Beer-Lambert transmittance with peak-normalized linear tint (`leaf_optical_transmittance` from `LeafTransColor`, encoded depth, blade coordinate, organ and vitality) fed to UE5 `SubsurfaceColor` with an ACES highlight shoulder for strongly red transmission, and per-instance volumetric `sky_visibility` (`PerInstanceCustomData[4]` controls ambient occlusion and pigment response) + withered flag (`PerInstanceCustomData[5]`). Both default materials carry a scalar graph version sentinel (`TelperionPathBGraphVersion`) so cached legacy Path B assets under `/Game/TelperionDefaults/` automatically regenerate on load.
- **`T_TelperionIdentityLimbPose`** (`1x5` `PF_A32B32G32R32F` float32 identity limb-pose kinematics LUT, also reused as the linear compile-time texture placeholder for cooked default materials — **zero static bitmap textures on disk**; runtime trees always bind weak-cached 1024² synthesized atlases).

Graph 4.8 varies upper cuticle roughness with gloss, sheen and vein relief. Distant blades return to the filtered atlas response. The foliage graph compresses peak linear diffuse reflectance and uses the canonical `petal_surface` for filtered veins, thickness and tint. Flower normals follow a cupped surface with a warmer, thicker throat. Bark normals and cavity shading emphasize mature fissures at close range. The damp collar and `BarkMossStrength` fade over the bottom 45 cm of local height.

Graph 4.7 passes `BarkMaturityParams.x` as the fourth argument of `peel_response`. A positive `matureRadius` below 0.022 m lets narrow woody stems shed bark. For example, at 0.004 m the transition runs from 1.5 to 4 mm of radius. Upgrade both packaged default materials with the shader include.

Graph 4.6 adds `LeafBackPubescence` from `telperion_mesh_leaf_back_pubescence`. Density from 0 to 1 brightens and roughens the underside with procedural felt while preserving upper cuticle gloss. The default of zero keeps the existing shading. Rebuild the FFI library and recook the default materials when upgrading.

Graph 4.5 reads four vectors from `telperion_mesh_exfoliation`. `PeelFresh` carries linear RGB and curl, `PeelEarly` carries linear RGB and exfoliation, and `PeelLate` supplies the final exposed colour before the vertex bark pigment takes over. Its alpha is the specimen phase derived from the skeleton seed. `PeelZones` carries cell size in metres, elongation, edge lift and ridge scale in metres. By default, exfoliation fades in between 6 and 22 mm of branch radius, with smaller sheets on tapering branches. New tissue replaces coarse fissures and lenticels with fine grain. The curl normal fades at grazing angles. Frayed rims dry as they lift, and the adjacent younger tissue receives their contact shadow. A dormant material returns four zero vectors. The C struct for material v2 and the baked atlas keys are unchanged. Query the current parameter count before allocating flat family buffers.

Graph 4.2 takes `leafFormVariation` and `leafChromaVariation` from `telperion_mesh_blade_variation`. These two material values control differential blade expansion, folding and pigment response. The six per-instance floats stay unchanged. On the shared template only, UV1 and UV2 contain the local midrib axis and transverse offset from `telperion_mesh_leaf_frames`. A closed needle uses the axis to vary its growth and pigment independently on a spray. Its fourth component stores two radial coordinates as an integer in 1024–2047. A rigid shoot sheath has a zero axis and a marker of one. The graph uses the existing random stream and sky visibility. Its instance seed differs from Studio's packed leaf ID, so the same response curves can produce different individual patterns. Pass form variation after thickness to `leaf_surface_curl` and `leaf_surface_curl_slopes`.

The graph reserves up to 32% headroom for strongly red backlighting, scaling all channels together. It uses effective depth from the mean transmission of each mip footprint. Rebuild the FFI library when updating the graph. Custom nodes using the private shader include should use `leaf_optical_transmittance` in place of `leaf_transmittance_albedo`, `leaf_scatter` or `transmitted` for the unlit coefficient. In graph 4.6 custom nodes call `leaf_cuticle(front, f0, rough, sheen_amount, density, grain)`. Pass zero for both new arguments to retain earlier results. Graph 3.7 also passes a leading face flag to `leaf_pigment`.

On UE 5.9, those shipped assets load and cook directly without writing anything; on earlier supported engines (UE 5.4–5.8) where UE 5.9 `.uasset`s cannot load, `FTelperionRuntimeModule::StartupModule` and its `FGameDelegates::Get().GetModifyCookDelegate()` hook preserve installed plugin content and automatically generate only missing/incompatible defaults under `/Game/TelperionDefaults/`, scan them into the Asset Registry, and register their packages for cooking so placed actors, pure runtime-spawned native actors, and fractured detached branches all receive cooked GPU-WPO defaults with zero `DefaultGame.ini` edits. Runtime-built 3D leaf and flower static meshes register named material slot 0 (`TelperionOrganSlot0`) and per-vertex UV tangents before `BuildFromMeshDescriptions` so Virtual Shadow Maps and dynamic shadows bind slot 0 cleanly (`Section.MaterialIndex == 0`) with WPO shadow tracking enabled. Both Unreal Editor and packaged `UnrealGame` Development/Shipping builds visibly sway, shudder under axe blows, bend against terrain, and cast crisp dynamic leaf shadows right out of the box with **zero per-frame CPU vertex/instance re-uploads** (`O(N_limbs)`).

### Runtime wood and ray tracing in UE 5.9

By default, `bUseStaticMeshWood` builds a transient `UStaticMesh` and attaches it to a movable `UStaticMeshComponent`. Use `GetWoodStaticMeshComponent()` for mesh access or `GetActiveWoodComponent()` for bounds, visibility and materials. To read procedural sections, set `bUseStaticMeshWood = false` before generation and call `GetWoodMeshComponent()`. The inactive typed getter returns null. Changing either renderer setting at runtime rebuilds the visual components on the next simulation tick. CPU pose fallback always uses procedural sections.

Wood, leaf and flower meshes generated by the plugin enable `bSupportRayTracing`. On a supported RHI the fast build initializes a ray-tracing representation from the rendering LOD before `InitResources()`. This supplies geometry for hardware Lumen and the Path Tracer when enabled in the project. Mesh overrides retain their own asset settings. For hardware Lumen and moving foliage, configure the project and restart the editor after changing shader settings.

```ini
[/Script/Engine.RendererSettings]
r.SkinCache.CompileShaders=True
r.RayTracing=True
r.DynamicGlobalIlluminationMethod=1
r.Lumen.HardwareRayTracing=1

[SystemSettings]
r.RayTracing.Geometry.StaticMeshes.WPO=1
r.RayTracing.Geometry.InstancedStaticMeshes.EvaluateWPO=1
```

UE 5.9 defaults the instanced WPO setting to zero, which overrides the component's ray-tracing WPO flag. Enabling it affects all instanced meshes and can increase GPU cost.

`BuildFromMeshDescriptions` requires `bFastBuild` outside the editor. The plugin skips storing a source description (`bCommitMeshDescription = false`) and uses full precision UVs to keep integer pose IDs distinct above 2048. The runtime build produces no mesh distance fields, Lumen surface cache cards or Nanite data. These require a full editor asset build and cook with the corresponding options enabled. Project-wide `r.GenerateMeshDistanceFields=True` alone cannot provide them for transient trees.

### GPU Limb-Pose Texture Parameters (`LimbPoseTex`)

Every tick, `UTelperionTreeComponent` packs only the compact `N_limbs` cantilever poses into a dynamic `UTexture2D` (`PF_A32B32G32R32F`, `NextPow2(PoseCount) x 5`, nearest-filtered, no mipmaps) via `UpdateTextureRegions` (measured on an age-40 oak with 252k wood verts & 31.5k leaves using the Path B procedural PBR bark & foliage materials and VSM shadows over 120 GPU-synced live-ticking frames: `0.069 ms/frame` standalone FFI step + 5-row pose pack, `1.50 ms/frame` full UE 5.9 `World->Tick`, and `11.04 ms/frame` / `90.5 FPS` end-to-end `1280x720` Vulkan offscreen rendering on RTX 3080) and automatically binds these parameters on per-component `UMaterialInstanceDynamic` instances created from `BarkMaterial`, `LeafMaterial`, and `FlowerMaterial`:

- **`LimbPoseTex`** (`TextureObjectParameter`, `LinearColor`, `MipLevel = 0`, `FromTextureAsset` nearest clamp), reproducing the standard cantilever pose. The Unreal material currently ignores the optional ground pin on adventitious roots. Their feet follow the bearer in wind, unlike the pinned result from `telperion_wind_deform_point`.
  - **Row 0 (`v = 0.5 / 5.0`):** `RestPivotUE.xyz` (cm), `w` = `1 / length_cm`.
  - **Row 1 (`v = 1.5 / 5.0`):** `DeformedPivotUE.xyz` (cm), `w` = local gust strength.
  - **Row 2 (`v = 2.5 / 5.0`):** `BaseQuatUE.xyzw` (inherited ancestor rotation quaternion).
  - **Row 3 (`v = 3.5 / 5.0`):** `DirUE.xyz` (unit rest axis), `w` = signed flexibility weight (`< 0` marks a ground-anchored trunk so `LocalPos.z <= 0` stays fixed).
  - **Row 4 (`v = 4.5 / 5.0`):** `BendUE.xyz` (local cantilever bend rotation vector in radians).
- **`LimbPoseTexWidth`** (`ScalarParameter`): power-of-two texture width (`u = (floor(LimbId + 0.5) + 0.5) / max(LimbPoseTexWidth, 1.0)`).
- **Unified Path B Default Material Parameters** (bound automatically on default `BarkMID`, `LeafMID`, and `FlowerMID` from `telperion_mesh_material_params_v2`, `telperion_mesh_exfoliation` and runtime `telperion_bake_{bark,leaf}_maps`):
  - Bark: `BarkAtlasA`, `BarkAtlasB`, `BarkReliefParams`, `BarkMaturityParams`, `BarkMicroParams`, `BarkFinishParams`, `BarkSkinParams`, `BarkLichenColor` (`.w = directional_occlusion`), `BarkFissureTint`, `BarkCrestTint`, `BarkWeatheringTint`, `BarkOrientationTint`, plus `PeelFresh`, `PeelEarly`, `PeelLate` and `PeelZones` from `telperion_mesh_exfoliation`.
  - Foliage / Flowers: `LeafAtlasA`, `LeafAtlasB`, `LeafFrontColor`, `LeafBackColor`, `LeafDeadColor`, `LeafTransColor`, `LeafMarginColor`, `LeafOpticsParams`, `LeafBackPubescence`, `LeafOpticalExtra` (`.x = leaf_diffuse_transmission` bound but unused since Unreal supplies the scattering lobe, `.y = leaf_sheen`, `.z = leafFormVariation`, `.w = leafChromaVariation`), `LeafVariationParams`, `IsFlowerOrgan`.
- Blueprint/C++ getters: `GetLimbPoseTexture()` and `GetLimbPoseTextureWidth()`.
- If you plug in a custom material that does not sample `LimbPoseTex` and want legacy CPU vertex/instance updates instead, opt in via `bUseCpuPoseFallback = true` (defaults to `false`; while enabled, component MIDs bind the `1x5` identity pose texture so WPO materials never double-deform).

### Vertex & Instance Attributes for Custom Substrate / Lumen Materials

`UTelperionTreeComponent` uploads static wood and 3D foliage once per build/growth step with rich botanical attributes so Substrate materials need no per-species switches:

- **Wood (`UStaticMeshComponent` or legacy `UProceduralMeshComponent`)**
  - `VertexColor.RGB`: linear bark reflectance from the tree's `MaterialParams`.
  - `VertexColor.A` and `UV1.x`: normalized bark maturation (`1.0` mature lower bole -> `0.0` young outer shoots).
  - `UV1.y`: integer `LimbId` for `LimbPoseTex` lookup.
  - `UV2.x`: wood cross-section radius in metres (drives girth-gated silhouette displacement and relief scale).
  - `UV2.y`: volumetric 3D Beer-Lambert `sky_visibility` in `[0, 1]`.
  - `UV0.x`: distance along branch in metres; `UV0.y`: unwrapped circumference angle turn (`[0, 1]` base, extending up to `~1.5` across seam-split triangles so bark interpolates seamlessly — sample periodically via `frac(UV0.y)` or wrap addressing in custom materials).
  - **Substrate Bark Material (`M_TelperionBark`):** enable Substrate in Project Settings; blend two `Substrate Slab BSDF` slabs (fissured mature bark vs smooth young shoot bark) driven by `VertexColor.A`, evaluate procedural bark normal + cavity height along `UV0`, keep Roughness in `0.78–0.92`, and wire `LimbPoseTex` / `LimbPoseTexWidth` + `LocalPosition (Primitive)` into **World Position Offset**.
- **3D Leaves & Flowers (`UInstancedStaticMeshComponent`):**
  - `PerInstanceCustomData[0..5]`: `(LimbId, RestPivotUE.X, RestPivotUE.Y, RestPivotUE.Z, SkyVisibility, WitheredFlag)` uploaded once per build (`NumCustomDataFloats = 6`) so foliage WPO evaluates the exact cantilever at the petiole pivot and rigidly rotates the blade by `BaseQuat * q_tan`, while pixel shading receives exact volumetric 3D `sky_visibility` and withered status.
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
