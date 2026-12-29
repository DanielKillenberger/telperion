#include "TelperionRuntimeModule.h"
#include "Engine/Texture2D.h"
#include "GameDelegates.h"
#include "HAL/PlatformProcess.h"
#include "Interfaces/IPluginManager.h"
#include "Materials/MaterialInterface.h"
#include "Misc/CoreDelegates.h"
#include "Misc/Paths.h"
#include "Runtime/Launch/Resources/Version.h"
#include "ShaderCore.h"
#include "TelperionDefaultMaterials.h"
#include "TelperionFamily.h"
#include "TelperionTreeComponent.h"
#include "TelperionYearBuild.h"
#include "UObject/Package.h"
#if WITH_EDITOR
#include "AssetRegistry/IAssetRegistry.h"
#include "Misc/PackageName.h"
#endif

extern "C" {
#include "telperion.h"
}

DEFINE_LOG_CATEGORY(LogTelperion);

void FTelperionRuntimeModule::StartupModule()
{
    const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("Telperion"));
    const FString BaseDir = Plugin.IsValid() ? Plugin->GetBaseDir() : FString();

    // Register /Plugin/Telperion virtual shader directory during PostConfigInit so
    // TelperionMaterialMath.ush (auto-generated from telperion-materials canonical WGSL)
    // is visible to UE5's shader compiler before any material compiles.
    if (!BaseDir.IsEmpty())
    {
        const FString ShaderDir = FPaths::Combine(BaseDir, TEXT("Shaders"));
        if (FPaths::DirectoryExists(ShaderDir) &&
            !AllShaderSourceDirectoryMappings().Contains(TEXT("/Plugin/Telperion")))
        {
            AddShaderSourceDirectoryMapping(TEXT("/Plugin/Telperion"), ShaderDir);
        }
    }

#if PLATFORM_WINDOWS
    const FString DllPath = FPaths::Combine(BaseDir, TEXT("ThirdParty/Telperion/lib/Win64/telperion_ffi.dll"));
    if (FPaths::FileExists(DllPath))
    {
        LibraryHandle = FPlatformProcess::GetDllHandle(*DllPath);
    }
#endif

    // A tree still in work uploads to the card, which has to be over before the renderer goes.
    EnginePreExitHandle = FCoreDelegates::OnEnginePreExit.AddStatic(&FTelperionYearBuild::WaitForAll);

    if (TelperionFamily::LibraryFits())
    {
        FTelperionYearBuild::StartThreads();
        UE_LOG(LogTelperion, Log, TEXT("TelperionRuntime initialized (interface version %u, %u presets)."),
            telperion_abi_version(), telperion_preset_count());
    }
#if WITH_EDITOR
    // LoadingPhase is PostConfigInit so /Plugin/Telperion shader mapping is registered early;
    // defer UObject CDO / AssetRegistry asset checks to OnPostEngineInit once UObjects are ready.
#if ENGINE_MAJOR_VERSION > 5 || (ENGINE_MAJOR_VERSION == 5 && ENGINE_MINOR_VERSION >= 8)
    PostEngineInitHandle = FCoreDelegates::GetOnPostEngineInit().AddLambda([this]()
#else
    PostEngineInitHandle = FCoreDelegates::OnPostEngineInit.AddLambda([this]()
#endif
    {
        if (IsRunningCommandlet() || GIsEditor)
        {
            if (FTelperionDefaultMaterials::EnsureEngineCompatiblePluginAssets())
            {
                if (UTelperionTreeComponent* CDO = GetMutableDefault<UTelperionTreeComponent>())
                {
                    CDO->AssignBuiltInDefaults(
                        FTelperionDefaultMaterials::GetIdentityPoseTexture(),
                        FTelperionDefaultMaterials::GetDefaultBarkMaterial(),
                        FTelperionDefaultMaterials::GetDefaultFoliageMaterial(),
                        FTelperionDefaultMaterials::GetDefaultFoliageRtMaterial(),
                        FTelperionDefaultMaterials::GetDefaultCutWoodMaterial());
                }
            }
            ModifyCookHandle = FGameDelegates::Get().GetModifyCookDelegate().AddLambda(
                [](TConstArrayView<const ITargetPlatform*>, TArray<FName>& InOutPackagesToCook, TArray<FName>&)
                {
                    // An error fails the cook: a game must not ship with wood in the engine's grey.
                    if (!FTelperionDefaultMaterials::EnsureEngineCompatiblePluginAssets())
                    {
                        UE_LOG(LogTelperion, Error, TEXT("A default material is missing or out of date and could not be saved into the project."));
                    }
                    TArray<FString> PackageFiles;
                    auto AddPkg = [&InOutPackagesToCook, &PackageFiles](const UObject* Obj)
                    {
                        if (Obj && Obj->GetOutermost() && Obj->GetOutermost() != GetTransientPackage())
                        {
                            const FName PkgName = Obj->GetOutermost()->GetFName();
                            InOutPackagesToCook.AddUnique(PkgName);
                            FString Filename;
                            if (FPackageName::TryConvertLongPackageNameToFilename(
                                    PkgName.ToString(), Filename, FPackageName::GetAssetPackageExtension()))
                            {
                                PackageFiles.AddUnique(Filename);
                            }
                        }
                    };
                    AddPkg(FTelperionDefaultMaterials::GetIdentityPoseTexture());
                    AddPkg(FTelperionDefaultMaterials::GetDefaultBarkMaterial());
                    AddPkg(FTelperionDefaultMaterials::GetDefaultFoliageMaterial());
                    AddPkg(FTelperionDefaultMaterials::GetDefaultFoliageRtMaterial());
                    AddPkg(FTelperionDefaultMaterials::GetDefaultCutWoodMaterial());
                    if (PackageFiles.Num() > 0)
                    {
                        if (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
                        {
                            AssetRegistry->ScanFilesSynchronous(PackageFiles, /*bForceRescan=*/true);
                        }
                    }
                });
        }
    });
#endif
}

void FTelperionRuntimeModule::ShutdownModule()
{
    FCoreDelegates::OnEnginePreExit.Remove(EnginePreExitHandle);
#if WITH_EDITOR
    if (PostEngineInitHandle.IsValid())
    {
#if ENGINE_MAJOR_VERSION > 5 || (ENGINE_MAJOR_VERSION == 5 && ENGINE_MINOR_VERSION >= 8)
        FCoreDelegates::GetOnPostEngineInit().Remove(PostEngineInitHandle);
#else
        FCoreDelegates::OnPostEngineInit.Remove(PostEngineInitHandle);
#endif
        PostEngineInitHandle.Reset();
    }
    if (ModifyCookHandle.IsValid())
    {
        FGameDelegates::Get().GetModifyCookDelegate().Remove(ModifyCookHandle);
        ModifyCookHandle.Reset();
    }
#endif
    FTelperionYearBuild::WaitForAll();
    // What was uploaded and never drawn is given back by code of this module.
    FlushRenderingCommands();
    FTelperionDefaultMaterials::Shutdown();
    if (LibraryHandle != nullptr)
    {
        FPlatformProcess::FreeDllHandle(LibraryHandle);
        LibraryHandle = nullptr;
    }
}

IMPLEMENT_MODULE(FTelperionRuntimeModule, TelperionRuntime)
