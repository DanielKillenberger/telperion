#include "TelperionRuntimeModule.h"
#include "Engine/Texture2D.h"
#include "GameDelegates.h"
#include "HAL/PlatformProcess.h"
#include "Interfaces/IPluginManager.h"
#include "Materials/MaterialInterface.h"
#include "Misc/Paths.h"
#include "TelperionDefaultMaterials.h"
#include "TelperionTreeComponent.h"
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
#if PLATFORM_WINDOWS
    const FString BaseDir = IPluginManager::Get().FindPlugin(TEXT("Telperion"))
        ? IPluginManager::Get().FindPlugin(TEXT("Telperion"))->GetBaseDir()
        : FString();
    const FString DllPath = FPaths::Combine(BaseDir, TEXT("ThirdParty/Telperion/lib/Win64/telperion_ffi.dll"));
    if (FPaths::FileExists(DllPath))
    {
        LibraryHandle = FPlatformProcess::GetDllHandle(*DllPath);
    }
#endif

    const uint32 AbiVersion = telperion_abi_version();
    if (AbiVersion != TELPERION_ABI_VERSION)
    {
        UE_LOG(LogTelperion, Error, TEXT("Telperion FFI ABI mismatch: runtime=%u, header=%u"),
            AbiVersion, TELPERION_ABI_VERSION);
    }
    else
    {
        UE_LOG(LogTelperion, Log, TEXT("TelperionRuntime initialized (ABI v%u, %u parameters, %u presets)."),
            AbiVersion, telperion_param_count(), telperion_preset_count());
    }
#if WITH_EDITOR
    // Ensure default WPO assets are compatible with this engine version (UE 5.4-5.9)
    // before cooking or level startup, populate UTelperionTreeComponent's CDO, and
    // register their packages via ModifyCookDelegate so packaged builds with zero
    // placed actors (even with read-only plugin content) always cook them.
    if (IsRunningCommandlet() || GIsEditor)
    {
        if (FTelperionDefaultMaterials::EnsureEngineCompatiblePluginAssets())
        {
            if (UTelperionTreeComponent* CDO = GetMutableDefault<UTelperionTreeComponent>())
            {
                CDO->AssignBuiltInDefaults(
                    FTelperionDefaultMaterials::GetIdentityPoseTexture(),
                    FTelperionDefaultMaterials::GetDefaultBarkMaterial(),
                    FTelperionDefaultMaterials::GetDefaultFoliageMaterial());
            }
        }
        ModifyCookHandle = FGameDelegates::Get().GetModifyCookDelegate().AddLambda(
            [](TConstArrayView<const ITargetPlatform*>, TArray<FName>& InOutPackagesToCook, TArray<FName>&)
            {
                if (FTelperionDefaultMaterials::EnsureEngineCompatiblePluginAssets())
                {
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
                    if (PackageFiles.Num() > 0)
                    {
                        if (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
                        {
                            AssetRegistry->ScanFilesSynchronous(PackageFiles, /*bForceRescan=*/true);
                        }
                    }
                }
            });
    }
#endif
}

void FTelperionRuntimeModule::ShutdownModule()
{
#if WITH_EDITOR
    if (ModifyCookHandle.IsValid())
    {
        FGameDelegates::Get().GetModifyCookDelegate().Remove(ModifyCookHandle);
        ModifyCookHandle.Reset();
    }
#endif
    FTelperionDefaultMaterials::Shutdown();
    if (LibraryHandle != nullptr)
    {
        FPlatformProcess::FreeDllHandle(LibraryHandle);
        LibraryHandle = nullptr;
    }
}

IMPLEMENT_MODULE(FTelperionRuntimeModule, TelperionRuntime)
