#pragma once

#include "CoreMinimal.h"

/**
 * A tree's parameters as the library hands them out: the text of a Family JSON object, each
 * parameter named by its path (docs/parameters.md). What is refused is logged, returns false
 * and leaves the outputs alone.
 */
namespace TelperionFamily
{
    /** Whether the library is the one this plugin was compiled against. If not, nothing grows; the log says so once. */
    bool LibraryFits();

    bool OfPreset(const FString& PresetId, FString& Out);
    /** Opens a saved tree, an older one too: its family with today's parameters, its seed and its age. */
    bool Open(const FString& Document, FString& Out, int32& OutSeed, int32& OutAgeYears);
    /** Open on a UTF-8 file. */
    bool OpenFile(const FString& FilePath, FString& Out, int32& OutSeed, int32& OutAgeYears);
    /** Family with the given rows changed, all at once. */
    bool Change(const FString& Family, const TMap<FString, double>& Rows, FString& Out);
    bool Blend(const FString& FamilyA, const FString& FamilyB, double Alpha, FString& Out);
    /** Family as the tree of this seed at this age. */
    bool At(const FString& Family, int32 Seed, int32 AgeYears, FString& Out);
}
