# Unreal Engine 5.9 Offscreen Visual QA Procedure

Every change touching `plugins/unreal/Telperion/**`, `crates/telperion-ffi/**`, or UE5 material/mesh/shadow behavior **MUST** pass this automated offscreen Vulkan Visual QA procedure AND have every captured PNG visually inspected via `read_file` before review or delivery.

Native FFI tests (`ffi_smoke.cpp`) and `RunUAT.sh BuildPlugin` prove ABI math and compilation, not that UE5 renders shadows, procedural bark relief, outward winding, or acceptable frame rates. This harness runs real Unreal Engine 5.9 offscreen Vulkan rendering on the GPU with zero desktop windows.

## 1. Prerequisites & GPU Safety Rules

- Unreal Engine 5.9 installed at `/home/daniel/UnrealEngine/UE_5.9` (override with `UE_ROOT=...`).
- **Headless / Offscreen Only:** Every Unreal Engine run uses `-AllowCommandletRendering -RenderOffScreen -vulkan -unattended -nop4 -nosplash -nosound` so no desktop window ever opens or steals focus.
- **Nothing Else on the Card:** The harness measures frame times. A second run stops at once while a first uses the staged project. Each start of the editor ends after 10 minutes and sets `VK_LOADER_LAYERS_DISABLE=~implicit~`.
- **Zero Sandbox Mutation:** The harness builds inside ephemeral `/var/tmp/telperion-ue-qa-project/` and writes captures to `/tmp/telperion-gallery/ue-visual-qa/` — it never touches user projects (e.g. `~/Projects/TelperionUE5Demo`) or repo-tracked files during QA runs.
- **Rebuild Copied Projects Before Running:** A copied Unreal project must be rebuilt before it runs; its compiled module embeds the first project's absolute library path (`libtelperion_ffi.so` / plugin path) and otherwise loads the plugin twice.

## 2. Commands

### Run Full Offscreen Visual QA (Capture + Pixel Verification)

```bash
scripts/ue-visual-qa.sh
```

What this does:
1. Builds release `libtelperion_ffi.so` (`cargo build --release -p telperion-ffi`; pass `--skip-cargo` if already current).
2. Stages `plugins/unreal/Telperion/` and the `TelperionVisualQA` commandlet (`scripts/ue_visual_qa/TelperionVisualQACommandlet.cpp`) into `/var/tmp/telperion-ue-qa-project/`.
3. Compiles `TelperionVisualQAEditor Linux Development` against UE 5.9. Then it compiles the plugin alone for a packaged game, Development and Shipping, without unity builds and shared headers: the editor's headers hide a missing include that stops a game from being packaged. `--tree-checks` does the same; `--only` and the runs that take single views leave it out. It takes about two minutes.
4. Launches `UnrealEditor-Cmd -run=TelperionVisualQA` offscreen on Vulkan, spawning an unconfigured Age-40 `oregon-white-oak` (`Seed = 42`, `SeasonFraction = 1.0`, full summer leaf) on a matte neutral sunlit ground plane with a calibrated 30°-elevation `DirectionalLight` (VSM/dynamic shadows), `SkyLight`, `SkyAtmosphere`, and locked exposure (plus a secondary blooming `yoshino-cherry` blossom slot check and an Age-20 `japanese-maple` pass verifying crisp 1024² SDF `BLEND_Masked` 7-ray palmate leaves, smooth maple bark, and shadows).
5. Captures 14 deterministic `1280x720` PNGs and `metrics.json` into `/tmp/telperion-gallery/ue-visual-qa/`.
6. Runs the pure-stdlib Python verifier `scripts/check-ue-visual-qa.py`, exiting non-zero if any gate fails.

### Re-cook Packaged Path B Default Material Assets

Whenever `TelperionDefaultMaterials.cpp`, `Shaders/Private/TelperionMaterialMath.ush`, `Shaders/Private/TelperionBark.ush`, `Shaders/Private/TelperionGrowth.ush`, `Shaders/Private/TelperionStalk.ush`, `Shaders/Private/TelperionCutWood.ush` or `Shaders/Private/TelperionClearance.ush` changes, re-cook the packaged `.uasset` files in `plugins/unreal/Telperion/Content/Materials/` before running QA or `RunUAT.sh BuildPlugin`:

```bash
scripts/ue-visual-qa.sh --recook-defaults
```

This compiles `M_TelperionDefaultBark`, `M_TelperionDefaultFoliage`, `M_TelperionDefaultFoliageRt`, `M_TelperionDefaultCutWood` and `T_TelperionIdentityLimbPose` on UE 5.9 (zero static bitmap textures), fails loudly on any HLSL compile error, and writes the fresh `.uasset` files directly to `plugins/unreal/Telperion/Content/Materials/`.

Forgetting it leaves Unreal's leaves in the engine's plain material. `cargo test -p telperion-ffi --test cooked_materials`, which CI runs, fails when a cooked material calls a function of the `.ush` files that is gone or takes another number of arguments. It does not see a changed argument type or formula.

### Count what the plugin draws

```bash
scripts/ue-visual-qa.sh --tree-checks                       # the shipped presets
scripts/ue-visual-qa.sh --tree-checks --family=cherry.json  # and the blossoms of your own species
scripts/ue-visual-qa.sh --tree-checks --only=Years          # one of the checks below
```

Some faults are easier to count than to see. This run (`ue_visual_qa/TelperionTreeChecksCommandlet.cpp`)
prints one `CHECK pass` or `CHECK FAIL` line per question and exits non-zero on a failure. Each
check has ten minutes at most, and one that is cut off has failed. What the
machine cannot check, such as the ray-traced shadow without ray tracing, is a `CHECK SKIP` and is
counted apart:

| Check | Question |
|---|---|
| `Start` | Is a tree that `BeginPlay` plants, and a worker makes, the same as one made at once, in every buffer and texture the card holds? Do they come nearest first, does one that cannot be made still answer, and does one removed on the way leave nothing? |
| `Blossoms` | Does every flower reach the drawn wood through its stalk, within 2 mm, at every flower level? The petals alone must fail the same audit. |
| `FarFlowers` | Does a far flower have few corners, one triangle a petal, where its petals allow it, and the core's own level where they do not? Does a tree in fruit draw its mesh without petals for most of the year and never while one can show, with the same box and levels, and do several trees change it one a frame, forwards and back? |
| `Fruit` | Does a cherry's fruit follow the season forwards, fast and backwards without a hop, does it stand still when the season does, and do both halves of a cut tree keep theirs? A cherry without fruit must carry no more than the season's table. |
| `Autumn` | Does the shedding rule, run on the GPU with what the component gave the material, leave as many leaves standing at each autumn phase as the core counts, and does the crown's ray-traced shadow follow? The rule runs in a compute shader of its own (`TelperionShedTest.usf`), not in the material. |
| `Picture` | Does the default foliage material itself draw that? Every leaf of the tree is laid in a cell of its own on a sheet and photographed at each autumn phase: a leaf must be seen until its clock and never after. |
| `Levels` | Does the leaf mesh carry every level the core gives it, does an old tree keep one level of its wood for ray tracing, and do the flowers' bounds hold every stalk without the smallest bud changing the detail of the others? |
| `Families` | Does a parameter changed by its path rebuild the tree once, and does the family a tree hands out grow the same tree again? A wrong name must leave the tree as it is. |
| `Wind` | Do trees turned apart bend to the same side of the world, 0 degrees toward -Y and 90 toward +X, also after the actor they hang on is turned? |
| `Pose` | Does a motion vector start at last frame's pose, also over a still frame, two uploads in one frame, a crowd of colliders that widens the textures, and a year swap? |
| `Years` | Is a year built on a worker the same tree as one built at once, whatever happens to the component meanwhile? |
| `Cuts` | Does the whole tree stand until a cut's two halves are ready, do both show their cut wood at the plane, does the piece weigh what its wood does and fall, and do the saved cuts bring the same tree back? It logs a `CUT` line with the longest frame for a young birch and an old oak. |

Run all twelve after a change to the plugin's start, meshes, poses, growth, cuts or foliage material.

### Re-run Pixel Verifier Standalone

```bash
python3 scripts/check-ue-visual-qa.py /tmp/telperion-gallery/ue-visual-qa
```

## 3. Deterministic Camera Poses

All 12 shots are rendered at `1280x720` into a 16-bit float render target (`RTF_RGBA16f`, `SCS_FinalToneCurveHDR`, exact sRGB conversion on readback — zero 8-bit linear shadow quantization) with calibrated 30°-elevation `DirectionalLight` (explicitly resetting `SetActorRotation` + `SetWorldRotation` after `FinishSpawning` to avoid UE 5.9's `-46°` `ADirectionalLight` root-pitch composition bug, verified via `sun_pitch_deg` / `sun_yaw_deg` in `metrics.json`), locked manual exposure (`AEM_Manual`, `AutoExposureApplyPhysicalCameraExposure = false`, `AutoExposureBias = 0.65`, `FilmToe = 0.46`, `VignetteIntensity = 0.0`, flat `LocalExposure` scales `= 1.0`), neutral matte daylight ground (`~0.18` linear matching WebGPU Studio), and post-shader-compilation synchronous `SkyLight` capture after warm-up renders so A/B shadow comparisons and Oak vs. Maple frames have identical daylight balance:

| File | Framing & Purpose |
|---|---|
| `01_full_tree_and_shadow.png` | 3/4 establishing view of Oregon White Oak showing full tree silhouette, trunk, crown, and cast ground shadow. |
| `02_ground_shadow_with_leaves.png` | Elevated view aimed at the sunlit oak ground shadow beneath the canopy with leaves casting shadows. |
| `02b_ground_shadow_trunk_only.png` | Exact same camera, light, locked exposure, frozen pose, and visible leaves as `02`, toggling **only** `LeafInstances` shadow casting (`SetCastShadow(false)` / `bCastDynamicShadow = false`), strictly isolating the cast leaf shadow delta. |
| `03_bark_macro_closeup.png` | Tight macro close-up of the sunlit lower oak trunk and root flare under 30° raking sunlight, verifying 4-pass fracture bark plates, POM, directional horizon self-shadowing, close-up micro-fibre, lichen rosettes, and girth-gated 3D trunk silhouette displacement. |
| `03b_bark_rotated_sun.png` | Exact same camera as `03` with the sun azimuth rotated by +95° (at constant `-30°` pitch) to verify directional sunlight/normal lighting response (combined direct N·L + POM horizon response, not isolated POM-only proof). |
| `03d_bark_3m.png`, `03e_bark_10m.png` | The same bark, lens, side and sun as `03`, from 3 m and 10 m off the trunk: the relief must fade with its size on the picture, not at a distance of its own. |
| `04_canopy_leaf_closeup.png` | Close-up of an outer sunlit/side-lit oak foliage cluster and twigs, verifying 1024² SDF `BLEND_Masked` lobed silhouettes, bullation/venation normals, per-instance color variation, physical dielectric cuticle reflectance (`leaf_sheen` bounded non-metallic), unboosted canonical `leaf_optical_transmittance` backlit SSS, and twig attachment. |
| `05_maple_full_tree.png` | 3/4 establishing view of Age-20 Japanese Maple showing crimson crown silhouette, smooth fine grey-brown bark, and ground shadow. |
| `06_maple_leaf_closeup.png` | Close-up of sunlit outer Japanese Maple 7-ray serrated palmate leaves verifying crisp `BLEND_Masked` SDF cutouts, palmate venation, cuticle sheen, and unboosted backlit SSS. |
| `06b_maple_leaf_grazing.png` | Grazing-angle close-up of the same outer Japanese Maple leaf cluster to permanently regression-test against double-Fresnel blue-cyan / purple metallic foil at shallow viewing angles. |
| `07_maple_ground_shadow_with_leaves.png` | Elevated view of the Japanese Maple cast canopy shadow with masked palmate leaves casting shadows. |
| `07b_maple_ground_shadow_trunk_only.png` | Exact A/B counterpart to `07` toggling only `LeafInstances` shadow casting to prove masked palmate leaves cast real VSM shadows. |
| `08_maple_bark_closeup.png` | Tight macro close-up of the sunlit Age-20 Japanese Maple lower trunk, from the side nearest the sun view where the fewest leaves and twigs hang before it, verifying smooth grey-brown periderm bark with fine micro-fibre and zero oak-style coarse ridges. |

## 4. Quantitative Pass / Fail Gates (`scripts/check-ue-visual-qa.py`)

| Gate | Threshold | Catches |
|---|---|---|
| **Material Slot & Shadow Flags** | `leaf_section_material_index == 0`, `cherry_leaf_section_material_index == 0`, `cherry_flower_section_material_index == 0` (`flowers > 0`), `wood_material_bound == true`, `leaf_material_bound == true`, `leaf_cast_shadow == true`, `leaf_evaluate_wpo == true` | Unbound `Section.MaterialIndex = -1` causing Virtual Shadow Maps to drop leaf/flower shadows. |
| **Sun Light Calibration** | `sun_pitch_deg == -30.0 ± 1.0`, `sun_yaw_deg == 140.0 ± 1.0` logged from actual `UDirectionalLightComponent::GetComponentRotation()` | UE 5.9 `ADirectionalLight` `-46°` root-pitch composition bug turning 30° raking daylight into ~76° overhead sun on shots `01–03`. |
| **Leaf Shadow A/B Proof** | Comparing `02` vs `02b` on sunlit neutral ground pixels (excluding green foreground foliage): `>= 5%` of ground pixels darken by `>= 15%` relative luminance (`>= 0.04` absolute), and mean luminance drop across newly shadowed ground pixels is `>= 20%` | Missing/invisible leaf shadows even when trunk shadow is present. |
| **Bark Texture & Relief** | On strict central interior trunk bark mask of `03`: coverage `>= 15%`, normalized luminance std `>= 0.14`, normalized Sobel gradient energy `>= 0.10` (calibrated to WebGPU Studio's `0.127` at daylight `mean_luma ~ 0.44`), `p90 - p10 >= 0.06` | Flat, smooth, untextured bark or missing normal mapping. |
| **Bark Parity & Shadow Floor** | On strict central trunk masks of `03`, `03b`, `08`, and lower Oak trunk of `01`: `03` median `>= 0.25`, `< 0.10 <= 20%`, `< 0.03 <= 8%`, `p10 >= 0.04`; `03b` median `>= 0.20`; `01` trunk median `>= 0.20`, `< 0.10 <= 35%`; `08` median in `[0.38, 0.62]`, `< 0.03 <= 8%` | Triple-darkened crevices, overhead self-shadowing, charred black Oak trunk, or obsidian-crushed shadows. |
| **Shadow Floor & Neutral Daylight Cast** | On newly shadowed neutral ground pixels of `02`/`02b` (Oak) and `07`/`07b` (Maple): `mean_shadow_luma >= 0.14`, `p10_shadow_luma >= 0.06`, `mean_blue_excess <= 0.085`, `mean_B / mean_R <= 1.55` | Uninitialized near-black SkyLight (pitch-black / deep-navy ink shadows) or uncalibrated electric-blue ground shadows. |
| **Foliage Daylight Parity & No Metallic Wash** | Reference-calibrated lower AND upper bounds: Oak `01` (`median` in `[0.32, 0.52]`, channel spread `<= 72`, green `> 175 <= 2.5%`), Oak `04` (`median` in `[0.32, 0.50]`, spread `<= 65`, green `> 175 <= 2.0%`), Maple `05` (`median` in `[0.193, 0.42]`, spread `<= 85`, orange-red clip `<= 2.0%`), Maple `06` (`median` in `[0.22, 0.42]`, `< 0.10 <= 15%`, orange-red clip `<= 2.0%`). On foreground foliage pixels of `04`, `06`, and grazing `06b` (sky/ground exclusion guarded by `±2px` local smoothness `<= 6` so metallic glare on textured leaves cannot hide): blue-cyan foil `<= 1.5%`, Maple purple foil `<= 2.0%` | Both under-lit dark-burgundy/shadowed foliage AND over-boosted fluorescent-lime Oak / orange-clipped Maple SSS, plus double-Fresnel sheen or glossy `0.24` lacquer turning grazing leaves into metallic foil. |
| **Bark Directional Response** | Comparing `03` vs `03b` (+95° sun yaw at constant `-30°` pitch) strictly on the eroded central trunk intersection (zero background leakage): `trunk_px >= 50,000`, `mean_abs_luma_diff >= 0.04` | Static/unlit bark ignoring directional sunlight/normal changes across azimuth rotation. |
| **Canopy Outward Shading** | On living leaf pixels of `04`: coverage `>= 12%`, `mean_luma >= 0.08`, `p90 - p10 >= 0.10` | Inverted winding / dark inside-out leaves or flat unshaded foliage. |
| **Japanese Maple SDF, Bark & Shadows** | On Age-20 Maple (`06`, `07`/`07b`, `08`): leaf coverage `>= 8%`, background gaps `>= 8%`, `p90 - p10 >= 0.08`, shadow ground darkening `>= 3%` (`drop >= 18%`), maple bark coverage `>= 12%` (`std_norm >= 0.08`, `grad_norm >= 0.05`), and `maple_gpu_fps >= 60.0` | Broken 1024² SDF palmate masking, missing masked leaf shadows, or flat maple bark. |
| **Frame Health & Zero Artifacts** | All 14 PNGs `>= 1280x720`, `mean_luma >= 0.04`, `p95_luma >= 0.15`, `0` magenta shader-error pixels (`R>200, G<40, B>200`) | Black frames, broken cameras, failed material compilation. |
| **Age-40 Vulkan Performance** | `preset_id == "oregon-white-oak"`, `age_years >= 40`, `bench_frames >= 120`, `bench_sim_elapsed_s >= 1.9` (`GFrameCounter`/`GFrameNumber` advanced each tick), `bench_gpu_synced == true` (`RHICmdList.SubmitAndBlockUntilGPUIdle()` at both boundaries), `gpu_fps >= 60.0` at `1280x720` | CPU per-frame vertex/instance upload regressions, skipped ticks, unsynchronized GPU queues, wrong benchmark workload, or heavy shader collapse. |

## 5. Mandatory Visual Inspection Rule

Passing `scripts/check-ue-visual-qa.py` is **necessary but never sufficient**. Every agent or contributor modifying UE rendering MUST open and inspect **all 14 PNGs** in `/tmp/telperion-gallery/ue-visual-qa/` (using `read_file` for agents) to confirm with their own eyes:
- Dappled, realistic leaf shadows extending well beyond the trunk shadow (`01`, `02` vs `02b`, `05`, `07` vs `07b`).
- Unmistakable, crisp 3D fissured procedural oak bark relief, directional light/horizon response, and smooth grey-brown maple bark (`03`, `03b`, `08`).
- Natural leaf venation, crisp 1024² SDF lobed & 7-ray palmate cutouts, per-leaf color variation, dual-lobe cuticle sheen, backlit subsurface scattering, and solid branch attachment (`04`, `06`).
- Zero visual defects (inverted faces, washed-out lighting, UV seams, or floating geometry).

## One tree at three distances

`--distances` shows how a tree's wood and shoots get simpler with distance. It
draws one tree at 1080p with a 90° lens from 5, 15 and 40 m in front of its
crown, writes `distance_05_m.png`, `distance_15_m.png` and
`distance_40_m.png`, and logs a `DISTANCE` line each with the wood level drawn,
its triangles and memory, and the median of 120 frames. Look for leaves with no wood
beneath them. Compare the times only with runs on an equally quiet machine.

```bash
scripts/ue-visual-qa.sh --skip-cargo --distances --preset=scots-pine --age=40 --out=DIR
```

## Cuts close up

`--views` takes the bark of a bare tree from cameras you name, to lay beside the
Studio's still of the same place. `cargo run --example bark_close -p telperion-render`
prints them. Each view gives a picture and the time of a frame.

`--cuts` cuts the trunk through at knee height with each of the four tools. It writes
`cut_<tool>_stump.png` and, once the piece has lain down, `cut_<tool>_piece.png`, and the
whole scene as `cut_falling.png` and `cut_fallen.png`. Look for rings centred on the pith, a
heartwood of its own colour where the species has one, bark that meets the wood without a gap,
and the tool's own marks: strokes, a step, chips or splinters.

```bash
scripts/ue-visual-qa.sh --skip-cargo --cuts --preset=silver-birch --age=30 --out=DIR
```

## Matched leaf optics gallery

After the normal QA run, capture the same seed and cameras on both engines.
The commandlet exports centimetres and horizontal field of view. The Studio
example converts these to metres, Y up and vertical field of view. It uses
the native wgpu backend of the Studio renderer. Check the browser separately
as described in [GPU tests](gpu-tests.md).

```bash
gallery=/tmp/telperion-gallery/engine-agnostic-leaf-translucency
for id in oregon-white-oak japanese-maple silver-birch norway-spruce; do
  age=40
  mode=--leaf-optics
  if [[ $id != norway-spruce ]]; then mode=--leaf-detail; fi
  if [[ $id == japanese-maple ]]; then age=20; mode=--leaf-tip; fi
  scripts/ue-visual-qa.sh --skip-cargo "$mode" --preset="$id" --age="$age" --out="$gallery/ue/$id" || break
done
env VK_LOADER_LAYERS_DISABLE=~implicit~ \
  cargo run --profile ci -p telperion-render --example leaf_optics -- "$gallery"
```

Compare the oak faces at 10 cm. The key turns with the camera for `lower`,
while the backlight is offset 12° horizontally and vertically from the
view axis. Compare `backlit` to `backlit-opaque` (only strength changes)
and `sky-only` (only the sun is disabled). The check images mark upper tissue
red and lower tissue blue. With the browser tree captures in `browser/<id>/`,
run `python3 scripts/check-leaf-optics.py "$gallery"` for winding, tip,
spruce, front-lit ordering, twig continuity, maple red clipping and
zero-light checks. For static browser shots, call `frame()` on animation
frames until it returns false so that wood demand has settled.
Inspect the outer and interior branches and compare the interior with Lumen
enabled in the same view. Read the Substrate state from the commandlet log.
The forest pass prints mean red- and green-pixel luminance and tier counts for every
metre from 50 to 10, keeping three stills. Inspect them together with the
mip error test since a moving view also changes the visible leaves.

### Felted underside

The oak `--leaf-detail` pass also writes `felt-upper-0.png` through
`felt-upper-4.png` and matching `felt-lower` and `felt-grazing` sequences.
The five columns use a glossy cuticle and lower-face hair densities of
0, 0.25, 0.5, 0.75 and 1. Compare each row at a fixed pose. The green upper
blade retains its glint as the underside becomes pale and matte.
