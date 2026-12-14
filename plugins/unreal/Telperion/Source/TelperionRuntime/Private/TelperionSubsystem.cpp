#include "TelperionSubsystem.h"
#include "TelperionRuntimeModule.h"

extern "C" {
#include "telperion.h"
}

void UTelperionSubsystem::Initialize(FSubsystemCollectionBase& Collection)
{
    Super::Initialize(Collection);

    ParamCount = static_cast<int32>(telperion_param_count());
    const uint32 Count = telperion_preset_count();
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

bool UTelperionSubsystem::GetPresetParams(const FString& PresetId, TArray<float>& OutParams) const
{
    const uint32 N = telperion_param_count();
    if (N == 0)
    {
        return false;
    }
    OutParams.SetNumZeroed(static_cast<int32>(N));
    const FTCHARToUTF8 IdUtf8(*PresetId);
    const TelperionStatus Status = telperion_preset_params_by_id(IdUtf8.Get(), OutParams.GetData(), N);
    if (Status != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("GetPresetParams('%s') failed: %s"),
            *PresetId, UTF8_TO_TCHAR(telperion_last_error()));
        return false;
    }
    return true;
}

bool UTelperionSubsystem::BlendPresetParams(
    const FString& PresetIdA,
    const FString& PresetIdB,
    float Alpha,
    TArray<float>& OutParams
) const
{
    TArray<float> ParamsA;
    TArray<float> ParamsB;
    if (!GetPresetParams(PresetIdA, ParamsA) || !GetPresetParams(PresetIdB, ParamsB))
    {
        return false;
    }
    const uint32 N = static_cast<uint32>(ParamsA.Num());
    OutParams.SetNumZeroed(ParamsA.Num());
    const float Clamped = FMath::Clamp(Alpha, 0.0f, 1.0f);
    const TelperionStatus Status = telperion_params_blend(
        ParamsA.GetData(), ParamsB.GetData(), N, Clamped, OutParams.GetData());
    if (Status != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("BlendPresetParams('%s', '%s', %.2f) failed: %s"),
            *PresetIdA, *PresetIdB, Clamped, UTF8_TO_TCHAR(telperion_last_error()));
        return false;
    }
    return true;
}
