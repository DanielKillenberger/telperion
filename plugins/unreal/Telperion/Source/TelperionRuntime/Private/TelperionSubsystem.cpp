#include "TelperionSubsystem.h"
#include "TelperionFamily.h"

extern "C" {
#include "telperion.h"
}

void UTelperionSubsystem::Initialize(FSubsystemCollectionBase& Collection)
{
    Super::Initialize(Collection);

    const uint32 Count = TelperionFamily::LibraryFits() ? telperion_preset_count() : 0u;
    CachedPresets.Reset(Count);

    for (uint32 i = 0; i < Count; ++i)
    {
        TelperionPresetInfo Info{};
        if (telperion_preset_info(i, &Info) == TELPERION_OK)
        {
            FTelperionPresetMetadata Meta;
            Meta.AbiId = static_cast<int32>(Info.abi_id);
            Meta.Id = Info.id ? UTF8_TO_TCHAR(Info.id) : TEXT("");
            Meta.DisplayName = Info.name ? UTF8_TO_TCHAR(Info.name) : TEXT("");
            Meta.ScientificNote = Info.scientific_note ? UTF8_TO_TCHAR(Info.scientific_note) : TEXT("");
            CachedPresets.Add(MoveTemp(Meta));
        }
    }
}

void UTelperionSubsystem::Deinitialize()
{
    CachedPresets.Empty();
    Super::Deinitialize();
}

TArray<FTelperionPresetMetadata> UTelperionSubsystem::GetPresets() const
{
    return CachedPresets;
}

bool UTelperionSubsystem::GetPresetFamily(const FString& PresetId, FString& OutFamilyJson) const
{
    return TelperionFamily::OfPreset(PresetId, OutFamilyJson);
}

bool UTelperionSubsystem::BlendFamilies(
    const FString& FamilyJsonA,
    const FString& FamilyJsonB,
    float Alpha,
    FString& OutFamilyJson
) const
{
    return TelperionFamily::Blend(FamilyJsonA, FamilyJsonB, Alpha, OutFamilyJson);
}
