#include "TelperionRuntimeModule.h"
#include "HAL/PlatformProcess.h"
#include "Interfaces/IPluginManager.h"
#include "Misc/Paths.h"
#include "TelperionDefaultMaterials.h"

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
}

void FTelperionRuntimeModule::ShutdownModule()
{
    FTelperionDefaultMaterials::Shutdown();
    if (LibraryHandle != nullptr)
    {
        FPlatformProcess::FreeDllHandle(LibraryHandle);
        LibraryHandle = nullptr;
    }
}

IMPLEMENT_MODULE(FTelperionRuntimeModule, TelperionRuntime)
