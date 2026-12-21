#!/usr/bin/env bash
# Checks UTelperionTreeComponent's custom-parameter and Family JSON API in UE 5.9, offscreen on Vulkan.
# Stages its own project under /tmp/telperion-ue-param-loader-qa/ and writes its stills there.
# Needs target/release/libtelperion_ffi.so, and bun to write the documents with the Library's own schema.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../../../.." && pwd)"
UE_ROOT="${UE_ROOT:-/home/daniel/UnrealEngine/UE_5.9}"
STAGE=/tmp/telperion-ue-param-loader-qa/project
OUT=/tmp/telperion-ue-param-loader-qa/stills
PLUGIN="$STAGE/Plugins/Telperion"
MODULE="$STAGE/Source/TelperionParamQA"

mkdir -p "$PLUGIN/ThirdParty/Telperion/include" "$PLUGIN/Binaries/Linux" "$MODULE" \
  "$STAGE/Content/Species" "$STAGE/Config" "$OUT"
cp -a "$REPO"/plugins/unreal/Telperion/{Telperion.uplugin,Config,Shaders,Content,Source} "$PLUGIN/"
cp "$REPO/crates/telperion-ffi/include/telperion.h" "$PLUGIN/ThirdParty/Telperion/include/"
cp "$REPO/target/release/libtelperion_ffi.so" "$PLUGIN/Binaries/Linux/"
cp "$HERE"/TelperionParamQACommandlet.{h,cpp} "$MODULE/"
bun "$HERE/make-species.mjs" "$REPO" "$STAGE/Content/Species"

cat > "$STAGE/TelperionParamQA.uproject" <<'JSON'
{ "FileVersion": 3, "EngineAssociation": "5.9",
  "Modules": [{ "Name": "TelperionParamQA", "Type": "Editor", "LoadingPhase": "PostConfigInit" }],
  "Plugins": [{ "Name": "Telperion", "Enabled": true }] }
JSON
cat > "$STAGE/Config/DefaultEngine.ini" <<'INI'
[/Script/Engine.RendererSettings]
r.GenerateMeshDistanceFields=True
r.Shadow.Virtual.Enable=1
INI
cat > "$STAGE/Source/TelperionParamQAEditor.Target.cs" <<'CS'
using UnrealBuildTool;
public class TelperionParamQAEditorTarget : TargetRules
{
    public TelperionParamQAEditorTarget(TargetInfo Target) : base(Target)
    {
        Type = TargetType.Editor;
        DefaultBuildSettings = BuildSettingsVersion.Latest;
        IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
        ExtraModuleNames.Add("TelperionParamQA");
    }
}
CS
cat > "$MODULE/TelperionParamQA.Build.cs" <<'CS'
using UnrealBuildTool;
public class TelperionParamQA : ModuleRules
{
    public TelperionParamQA(ReadOnlyTargetRules Target) : base(Target)
    {
        PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
        PublicDependencyModuleNames.AddRange(new string[]
            { "Core", "CoreUObject", "Engine", "ProceduralMeshComponent", "RenderCore", "RHI", "TelperionRuntime" });
    }
}
CS
cat > "$MODULE/Module.cpp" <<'CPP'
#include "Modules/ModuleManager.h"
IMPLEMENT_PRIMARY_GAME_MODULE(FDefaultGameModuleImpl, TelperionParamQA, "TelperionParamQA");
CPP

env -u TELPERION_REPO_ROOT -u LD_LIBRARY_PATH "$UE_ROOT/Engine/Build/BatchFiles/Linux/Build.sh" \
  TelperionParamQAEditor Linux Development -Project="$STAGE/TelperionParamQA.uproject" -WaitMutex
flock /tmp/telperion-gpu.lock env -u TELPERION_REPO_ROOT -u LD_LIBRARY_PATH VK_LOADER_LAYERS_DISABLE=~implicit~ \
  "$UE_ROOT/Engine/Binaries/Linux/UnrealEditor-Cmd" "$STAGE/TelperionParamQA.uproject" \
  -run=TelperionParamQA -OutDir="$OUT" \
  -AllowCommandletRendering -RenderOffScreen -vulkan -unattended -nop4 -nosplash -nosound -NoShaderDistrib
