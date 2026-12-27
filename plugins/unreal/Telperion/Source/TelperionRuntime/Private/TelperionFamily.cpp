#include "TelperionFamily.h"

#include "TelperionFFIWrappers.h"
#include "TelperionRuntimeModule.h"

namespace
{
    /** Takes the text the library handed out, or logs why it handed out none. */
    bool Take(TelperionStatus Status, char* Text, const FString& Asked, FString& Out)
    {
        if (Status != TELPERION_OK)
        {
            UE_LOG(LogTelperion, Error, TEXT("%s refused: %s"), *Asked, *FTelperionSession::LastError());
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
    char* Text = nullptr;
    return LibraryFits() &&
        Take(telperion_preset_family(TCHAR_TO_UTF8(*PresetId), &Text), Text, FString::Printf(TEXT("Preset '%s'"), *PresetId), Out);
}

bool TelperionFamily::Read(const FString& Document, FString& Out, int32* OutSeed, int32* OutAgeYears)
{
    char* Text = nullptr;
    uint32 Seed = 0u;
    uint32 Age = 0u;
    if (!LibraryFits() ||
        !Take(telperion_family_read(TCHAR_TO_UTF8(*Document), &Text, &Seed, OutAgeYears ? &Age : nullptr), Text, TEXT("Family JSON"), Out))
    {
        return false;
    }
    if (OutSeed)
    {
        *OutSeed = static_cast<int32>(Seed);
    }
    if (OutAgeYears)
    {
        *OutAgeYears = static_cast<int32>(Age);
    }
    return true;
}

bool TelperionFamily::Change(const FString& Family, const TMap<FString, double>& Rows, FString& Out)
{
    FString Json;
    char* Text = nullptr;
    return LibraryFits() && WriteRows(Rows, Json) &&
        Take(telperion_family_change(TCHAR_TO_UTF8(*Family), TCHAR_TO_UTF8(*Json), &Text), Text, TEXT("Changed parameters"), Out);
}

bool TelperionFamily::Blend(const FString& FamilyA, const FString& FamilyB, double Alpha, FString& Out)
{
    char* Text = nullptr;
    return LibraryFits() &&
        Take(telperion_family_blend(TCHAR_TO_UTF8(*FamilyA), TCHAR_TO_UTF8(*FamilyB), FMath::Clamp(Alpha, 0.0, 1.0), &Text), Text,
            TEXT("Blend"), Out);
}

bool TelperionFamily::At(const FString& Family, int32 Seed, int32 AgeYears, FString& Out)
{
    return Change(Family, {
        { TEXT("/skeleton/seed"), static_cast<double>(static_cast<uint32>(Seed)) },
        { TEXT("/age"), static_cast<double>(FMath::Max(AgeYears, 1)) },
    }, Out);
}
