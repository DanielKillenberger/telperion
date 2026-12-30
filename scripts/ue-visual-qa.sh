#!/usr/bin/env bash
# Automated Offscreen Unreal Engine 5.9 Vulkan Visual QA Harness for Telperion.
#
# Usage:
#   scripts/ue-visual-qa.sh                     # Build FFI (if needed), build QA project, capture 5 PNGs + metrics.json, run pixel verifier
#   scripts/ue-visual-qa.sh --recook-defaults   # Re-cook plugins/unreal/Telperion/Content/Materials/*.uasset in UE 5.9
#   scripts/ue-visual-qa.sh --distances         # The tree at 1080p from 5, 15 and 40 m before its crown: a picture and a frame time each
#   scripts/ue-visual-qa.sh --views=NAME:x,y,z,x,y,z;...  # The bark from cameras `bark_close` printed: a picture and a frame time each
#   scripts/ue-visual-qa.sh --cuts              # The tree cut through with each tool: stump and fallen end, close up
#   scripts/ue-visual-qa.sh --tree-checks       # Count what a picture cannot settle: loose blossoms, standing leaves, async years
#
# GPU & Desktop Safety:
#   - NEVER opens a visible desktop window (-AllowCommandletRendering -RenderOffScreen -vulkan -unattended -nop4 -nosplash -nosound).
#   - Run it with nothing else on the card: it measures frame times. The editor runs with
#     VK_LOADER_LAYERS_DISABLE=~implicit~ and is ended after ten minutes.
#   - Operates strictly inside ephemeral /var/tmp/telperion-ue-qa-project/ (never touches user sandbox projects).

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
UE_ROOT="${UE_ROOT:-/home/daniel/UnrealEngine/UE_5.9}"
# Fixed ephemeral staging path (never overridable so user projects like
# ~/Projects/TelperionUE5Demo can never be touched).
readonly QA_PROJECT_DIR="/var/tmp/telperion-ue-qa-project"
readonly QA_STAGE_LOCK="/var/tmp/telperion-ue-qa-stage.lock"
OUT_DIR="${OUT_DIR:-/tmp/telperion-gallery/ue-visual-qa}"
PRESET_ID="${PRESET_ID:-oregon-white-oak}"
AGE_YEARS="${AGE_YEARS:-}"
SEED="${SEED:-}"

RECOOK_DEFAULTS=0
TREE_CHECKS=()
ONLY=(Start Blossoms FarFlowers Fruit Autumn Picture Levels Families Wind Pose Years Cuts)
SKIP_CARGO=0
OPTICS=()
for arg in "$@"; do
  case "$arg" in
    --recook-defaults) RECOOK_DEFAULTS=1 ;;
    --tree-checks) TREE_CHECKS+=(-TreeChecks) ;;
    --family=*) TREE_CHECKS+=("-Family=$(realpath -e -- "${arg#*=}")") ;;
    --only=*) ONLY=("${arg#*=}") ;;
    --distances) OPTICS=(-Distances) ;;
    --views=*) OPTICS=("-Views=\"${arg#*=}\"") ;;
    --cuts) OPTICS=(-Cuts) ;;
    --leaf-optics) OPTICS=(-LeafOptics) ;;
    --leaf-tip) OPTICS=(-LeafOptics -LeafDetail -LeafTip) ;;
    --leaf-gallery) OPTICS=(-LeafOptics -LeafDetail -LeafGallery) ;;
    --leaf-detail) OPTICS=(-LeafOptics -LeafDetail) ;;
    --skip-cargo) SKIP_CARGO=1 ;;
    --out=*) OUT_DIR="${arg#*=}" ;;
    --preset=*) PRESET_ID="${arg#*=}" ;;
    --age=*) AGE_YEARS="${arg#*=}" ;;
    --seed=*) SEED="${arg#*=}" ;;
    -h|--help)
      echo "Usage: $0 [--recook-defaults] [--tree-checks [--family=FILE] [--only=NAME]] [--skip-cargo] [--distances|--views=...|--cuts|--leaf-optics|--leaf-detail|--leaf-gallery|--leaf-tip] [--out=DIR] [--preset=ID] [--age=N] [--seed=N]"
      exit 0
      ;;
    *)
      echo "Unknown argument: $arg" >&2
      exit 2
      ;;
  esac
done

# A saved family grows at its own seed and age, or at the two asked for.
AGE_AND_SEED=(${AGE_YEARS:+-Age="$AGE_YEARS"} ${SEED:+-Seed="$SEED"})
if [[ "$PRESET_ID" == *.json && ${#AGE_AND_SEED[@]} -eq 1 ]]; then
  echo "ERROR: give --age and --seed together for a saved family" >&2
  exit 2
fi

if [[ ! -x "$UE_ROOT/Engine/Binaries/Linux/UnrealEditor-Cmd" ]]; then
  echo "ERROR: Unreal Engine 5.9 not found at $UE_ROOT" >&2
  exit 1
fi

# One run at a time: a second would overwrite /var/tmp/telperion-ue-qa-project under the first.
exec 9>"$QA_STAGE_LOCK"
flock -n 9 || { echo "ERROR: another visual QA run uses $QA_PROJECT_DIR" >&2; exit 1; }

if [[ "$SKIP_CARGO" -eq 0 ]]; then
  echo "[1/4] Building release libtelperion_ffi.so..."
  (cd "$REPO_ROOT" && cargo build --release -p telperion-ffi) 9>&-
fi

if [[ ! -f "$REPO_ROOT/target/release/libtelperion_ffi.so" ]]; then
  echo "ERROR: $REPO_ROOT/target/release/libtelperion_ffi.so missing" >&2
  exit 1
fi

# The editor with the QA project, offscreen, for at most ten minutes. The stage's lock does not
# reach the helpers Unreal leaves behind (zenserver, UnrealTraceServer).
editor() {
  ${CARD_LOCK:+flock -o "$CARD_LOCK"} timeout -k 10 590 env -u TELPERION_REPO_ROOT -u LD_LIBRARY_PATH VK_LOADER_LAYERS_DISABLE=~implicit~ \
    "$UE_ROOT/Engine/Binaries/Linux/UnrealEditor-Cmd" "$QA_PROJECT_DIR/TelperionVisualQA.uproject" "$@" \
    -AllowCommandletRendering -RenderOffScreen -vulkan -unattended -nop4 -nosplash -nosound -NoShaderDistrib 9>&-
}

echo "[2/4] Staging ephemeral UE 5.9 QA project in $QA_PROJECT_DIR..."
mkdir -p "$QA_PROJECT_DIR/Config" \
         "$QA_PROJECT_DIR/Content" \
         "$QA_PROJECT_DIR/Source/TelperionVisualQA/Public" \
         "$QA_PROJECT_DIR/Source/TelperionVisualQA/Private" \
         "$QA_PROJECT_DIR/Plugins/Telperion/ThirdParty/Telperion/include" \
         "$QA_PROJECT_DIR/Plugins/Telperion/Binaries/Linux"

# Sync plugin sources, shaders, config, and packaged materials into the ephemeral project without mutating repo files.
# Remove the disposable project’s editor-generated defaults so stale graphs
# cannot hide a missing cooked asset or compile against a newer shader include.
rm -rf "$QA_PROJECT_DIR/Content/TelperionDefaults"
rm -rf "$QA_PROJECT_DIR/Plugins/Telperion/Source" \
       "$QA_PROJECT_DIR/Plugins/Telperion/Shaders" \
       "$QA_PROJECT_DIR/Plugins/Telperion/Config" \
       "$QA_PROJECT_DIR/Plugins/Telperion/Content"
cp -a "$REPO_ROOT/plugins/unreal/Telperion/Telperion.uplugin" "$QA_PROJECT_DIR/Plugins/Telperion/"
cp -a "$REPO_ROOT/plugins/unreal/Telperion/Config" "$QA_PROJECT_DIR/Plugins/Telperion/"
cp -a "$REPO_ROOT/plugins/unreal/Telperion/Shaders" "$QA_PROJECT_DIR/Plugins/Telperion/"
cp "$SCRIPT_DIR"/ue_visual_qa/*.usf "$QA_PROJECT_DIR/Plugins/Telperion/Shaders/Private/"
if [[ "$RECOOK_DEFAULTS" -eq 1 ]]; then
  mkdir -p "$QA_PROJECT_DIR/Plugins/Telperion/Content/Materials"
else
  cp -a "$REPO_ROOT/plugins/unreal/Telperion/Content" "$QA_PROJECT_DIR/Plugins/Telperion/"
fi
# Without -a: with their old times, a source compiled here for another checkout would count as up to date.
cp -r "$REPO_ROOT/plugins/unreal/Telperion/Source" "$QA_PROJECT_DIR/Plugins/Telperion/"
cp -f "$REPO_ROOT/crates/telperion-ffi/include/telperion.h" \
      "$QA_PROJECT_DIR/Plugins/Telperion/ThirdParty/Telperion/include/telperion.h"
cp -f "$REPO_ROOT/target/release/libtelperion_ffi.so" \
      "$QA_PROJECT_DIR/Plugins/Telperion/Binaries/Linux/libtelperion_ffi.so"

cat > "$QA_PROJECT_DIR/TelperionVisualQA.uproject" <<'EOF'
{
  "FileVersion": 3,
  "EngineAssociation": "5.9",
  "Category": "",
  "Description": "Ephemeral offscreen Vulkan Visual QA project for Telperion.",
  "Modules": [
    {
      "Name": "TelperionVisualQA",
      "Type": "Editor",
      "LoadingPhase": "PostConfigInit"
    }
  ],
  "Plugins": [
    {
      "Name": "Telperion",
      "Enabled": true
    }
  ]
}
EOF

cat > "$QA_PROJECT_DIR/Config/DefaultEngine.ini" <<'EOF'
[/Script/Engine.RendererSettings]
r.GenerateMeshDistanceFields=True
r.Shadow.Virtual.Enable=1
r.DefaultFeature.AutoExposure.ExtendDefaultLuminanceRange=False
r.DynamicGlobalIlluminationMethod=0
r.ReflectionMethod=0

[SystemSettings]
r.Vulkan.DynamicGlobalUBs=0
r.Vulkan.EnableDefrag=0
EOF

cat > "$QA_PROJECT_DIR/Source/TelperionVisualQAEditor.Target.cs" <<'EOF'
using UnrealBuildTool;

public class TelperionVisualQAEditorTarget : TargetRules
{
    public TelperionVisualQAEditorTarget(TargetInfo Target) : base(Target)
    {
        Type = TargetType.Editor;
        DefaultBuildSettings = BuildSettingsVersion.Latest;
        IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
        ExtraModuleNames.Add("TelperionVisualQA");
    }
}
EOF

cat > "$QA_PROJECT_DIR/Source/TelperionVisualQA/TelperionVisualQA.Build.cs" <<'EOF'
using UnrealBuildTool;

public class TelperionVisualQA : ModuleRules
{
    public TelperionVisualQA(ReadOnlyTargetRules Target) : base(Target)
    {
        PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;

        PublicDependencyModuleNames.AddRange(new string[]
        {
            "Core",
            "CoreUObject",
            "Engine",
            "ProceduralMeshComponent",
            "RenderCore",
            "RHI",
            "TelperionRuntime"
        });
    }
}
EOF

cat > "$QA_PROJECT_DIR/Source/TelperionVisualQA/Private/TelperionVisualQAModule.cpp" <<'EOF'
#include "Modules/ModuleManager.h"

IMPLEMENT_PRIMARY_GAME_MODULE(FDefaultGameModuleImpl, TelperionVisualQA, "TelperionVisualQA");
EOF

cp -f "$SCRIPT_DIR"/ue_visual_qa/*.h "$REPO_ROOT/crates/telperion-ffi/tests/hlsl_vectors.h" \
      "$QA_PROJECT_DIR/Source/TelperionVisualQA/Public/"
cp -f "$SCRIPT_DIR"/ue_visual_qa/*.cpp "$QA_PROJECT_DIR/Source/TelperionVisualQA/Private/"

echo "[3/4] Compiling TelperionVisualQAEditor against UE 5.9..."
env -u TELPERION_REPO_ROOT -u LD_LIBRARY_PATH \
  "$UE_ROOT/Engine/Build/BatchFiles/Linux/Build.sh" \
  TelperionVisualQAEditor Linux Development \
  -Project="$QA_PROJECT_DIR/TelperionVisualQA.uproject" \
  -WaitMutex

if [[ "$RECOOK_DEFAULTS" -eq 1 ]]; then
  echo "[4/4] Re-cooking Path B default .uasset files in UE 5.9 (offscreen Vulkan)..."
  editor -run=TelperionVisualQA -RecookDefaults="$REPO_ROOT/plugins/unreal/Telperion/Content/Materials"
  echo "Re-cooked assets in $REPO_ROOT/plugins/unreal/Telperion/Content/Materials:"
  ls -lh "$REPO_ROOT/plugins/unreal/Telperion/Content/Materials"
  exit 0
fi

# A game sees fewer headers than the editor, and unity builds and shared headers hide what a file
# forgot to include. A run that looks at one thing only skips this.
if (( ! ${#OPTICS[@]} && ${#ONLY[@]} > 1 )); then
  for config in Development Shipping; do
    echo "Compiling the plugin for a packaged game, $config..."
    env -u TELPERION_REPO_ROOT -u LD_LIBRARY_PATH \
      "$UE_ROOT/Engine/Build/BatchFiles/Linux/Build.sh" UnrealGame Linux "$config" \
      -Project="$QA_PROJECT_DIR/TelperionVisualQA.uproject" \
      -Plugin="$QA_PROJECT_DIR/Plugins/Telperion/Telperion.uplugin" \
      -NoPCH -NoSharedPCH -DisableUnity -WaitMutex
  done
fi

if (( ${#TREE_CHECKS[@]} )); then
  # Ray tracing on, so the crown's shadow pieces are built and counted too.
  echo "[4/4] Counting what the plugin draws..."
  FAILED=()
  for name in "${ONLY[@]}"; do  # each has its own ten minutes
    editor -run=TelperionTreeChecks "${TREE_CHECKS[@]}" "-Only=$name" \
      -ini:Engine:[/Script/Engine.RendererSettings]:r.RayTracing=1,[/Script/Engine.RendererSettings]:r.SkinCache.CompileShaders=True \
      || FAILED+=("$name")
  done
  if (( ${#FAILED[@]} )); then
    echo "ERROR: failed or cut off: ${FAILED[*]}" >&2
    exit 1
  fi
  exit 0
fi

mkdir -p "$OUT_DIR"
echo "[4/4] Running offscreen UE 5.9 Vulkan Visual QA capture into $OUT_DIR..."
editor -run=TelperionVisualQA -OutDir="$OUT_DIR" -Preset="$PRESET_ID" "${AGE_AND_SEED[@]}" "${OPTICS[@]}"

if (( ${#OPTICS[@]} )); then exit 0; fi
echo "Running deterministic pixel & metric verifier..."
python3 "$SCRIPT_DIR/check-ue-visual-qa.py" "$OUT_DIR"
