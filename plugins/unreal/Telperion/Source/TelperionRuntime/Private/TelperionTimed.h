#pragma once

#include "HAL/PlatformTime.h"
#include "TelperionRuntimeModule.h"

/** One part of what the game thread does to put a tree on screen, timed in the log.
 *  For measuring only. */
struct FTelperionTimed
{
    explicit FTelperionTimed(const TCHAR* InName) : Name(InName), From(FPlatformTime::Seconds()) {}
    ~FTelperionTimed()
    {
        UE_LOG(LogTelperion, Display, TEXT("TakeOver %s: %.2f ms"), Name, 1000.0 * (FPlatformTime::Seconds() - From));
    }

    FTelperionTimed(const FTelperionTimed&) = delete;
    FTelperionTimed& operator=(const FTelperionTimed&) = delete;

private:
    const TCHAR* Name;
    double From;
};
