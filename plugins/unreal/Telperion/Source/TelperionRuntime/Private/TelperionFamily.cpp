#include "TelperionFamily.h"

#include "Misc/FileHelper.h"
#include "TelperionFFIWrappers.h"
#include "TelperionRuntimeModule.h"

namespace
{
    /** What to do with a file that states only some parameters: the library names the first one it misses. */
    const TCHAR* WayOut(const FString& Why)
    {
        return Why.Contains(TEXT("states no /"))
            ? TEXT(". Family JSON states every parameter of a tree. To change only some, set PresetId to the preset nearest to it, ")
              TEXT("such as oregon-white-oak, leave FamilyJsonPath empty, and call ChangeParameters with them once the tree stands")
            : TEXT("");
    }

    /** Asks the library for a text and takes it, or logs why it handed out none. */
    bool Take(const FString& Asked, FString& Out, TFunctionRef<TelperionStatus(char**)> Ask)
    {
        char* Text = nullptr;
        if (!TelperionFamily::LibraryFits())
        {
            return false;
        }
        if (Ask(&Text) != TELPERION_OK)
        {
            const FString Why = FTelperionSession::LastError();
            UE_LOG(LogTelperion, Error, TEXT("%s refused: %s%s"), *Asked, *Why, WayOut(Why));
            return false;
        }
        Out = UTF8_TO_TCHAR(Text);
        telperion_text_free(Text);
        return true;
    }

    /** Rows as a JSON object. Seventeen digits carry a double whole. */
    bool WriteRows(const TMap<FString, double>& Rows, FString& Out)
    {
        TArray<FString> Members;
        for (const TPair<FString, double>& Row : Rows)
        {
            if (!FMath::IsFinite(Row.Value))
            {
                UE_LOG(LogTelperion, Error, TEXT("%s refused: its value is not a finite number"), *Row.Key);
                return false;
            }
            const FString Path = Row.Key.Replace(TEXT("\\"), TEXT("\\\\")).Replace(TEXT("\""), TEXT("\\\""));
            Members.Add(FString::Printf(TEXT("\"%s\":%.17g"), *Path, Row.Value));
        }
        Out = TEXT("{") + FString::Join(Members, TEXT(",")) + TEXT("}");
        return true;
    }
}

bool TelperionFamily::LibraryFits()
{
    static const bool bFits = []
    {
        const uint32 Library = telperion_abi_version();
        if (Library != TELPERION_ABI_VERSION)
        {
            UE_LOG(LogTelperion, Error,
                TEXT("The Telperion library has interface version %u and this plugin needs %u. No tree will grow. Install the library that came with the plugin."),
                Library, TELPERION_ABI_VERSION);
        }
        return Library == TELPERION_ABI_VERSION;
    }();
    return bFits;
}

bool TelperionFamily::OfPreset(const FString& PresetId, FString& Out)
{
    return Take(FString::Printf(TEXT("Preset '%s'"), *PresetId), Out,
        [&](char** Text) { return telperion_preset_family(TCHAR_TO_UTF8(*PresetId), Text); });
}

bool TelperionFamily::Open(const FString& Document, FString& Out, int32& OutSeed, int32& OutAgeYears)
{
    uint32 Seed = 0u;
    uint32 Age = 0u;
    if (!Take(TEXT("Family JSON"), Out,
        [&](char** Text) { return telperion_family_open(TCHAR_TO_UTF8(*Document), Text, &Seed, &Age); }))
    {
        return false;
    }
    OutSeed = static_cast<int32>(Seed);
    OutAgeYears = static_cast<int32>(Age);
    return true;
}

bool TelperionFamily::OpenFile(const FString& FilePath, FString& Out, int32& OutSeed, int32& OutAgeYears)
{
    FString Document;
    if (!FFileHelper::LoadFileToString(Document, *FilePath))
    {
        UE_LOG(LogTelperion, Error, TEXT("Cannot read Family JSON file '%s'"), *FilePath);
        return false;
    }
    if (!Open(Document, Out, OutSeed, OutAgeYears))
    {
        UE_LOG(LogTelperion, Error, TEXT("Family JSON file '%s' grew no tree"), *FilePath);
        return false;
    }
    return true;
}

bool TelperionFamily::Change(const FString& Family, const TMap<FString, double>& Rows, FString& Out)
{
    FString Json;
    return WriteRows(Rows, Json) && Take(TEXT("Changed parameters"), Out,
        [&](char** Text) { return telperion_family_change(TCHAR_TO_UTF8(*Family), TCHAR_TO_UTF8(*Json), Text); });
}

bool TelperionFamily::Blend(const FString& FamilyA, const FString& FamilyB, double Alpha, FString& Out)
{
    return Take(TEXT("Blend"), Out, [&](char** Text)
        { return telperion_family_blend(TCHAR_TO_UTF8(*FamilyA), TCHAR_TO_UTF8(*FamilyB), FMath::Clamp(Alpha, 0.0, 1.0), Text); });
}

bool TelperionFamily::At(const FString& Family, int32 Seed, int32 AgeYears, FString& Out)
{
    return Change(Family, {
        { TEXT("/skeleton/seed"), static_cast<double>(static_cast<uint32>(Seed)) },
        { TEXT("/age"), static_cast<double>(FMath::Max(AgeYears, 1)) },
    }, Out);
}
