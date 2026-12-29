#pragma once

#include "CoreMinimal.h"
#include "Modules/ModuleManager.h"

DECLARE_LOG_CATEGORY_EXTERN(LogTelperion, Log, All);

class FTelperionRuntimeModule : public IModuleInterface
{
public:
    virtual void StartupModule() override;
    virtual void ShutdownModule() override;

private:
    void* LibraryHandle = nullptr;
    FDelegateHandle EnginePreExitHandle;
#if WITH_EDITOR
    FDelegateHandle PostEngineInitHandle;
    FDelegateHandle ModifyCookHandle;
#endif
};
