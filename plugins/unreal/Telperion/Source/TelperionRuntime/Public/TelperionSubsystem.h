#pragma once

#include "CoreMinimal.h"
#include "Subsystems/GameInstanceSubsystem.h"
#include "TelperionSubsystem.generated.h"

USTRUCT(BlueprintType)
struct TELPERIONRUNTIME_API FTelperionPresetMetadata
{
    GENERATED_BODY()

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    int32 AbiId = 0;

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    FString Id;

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    FString DisplayName;

    UPROPERTY(BlueprintReadOnly, Category = "Telperion")
    FString ScientificNote;
};

/**
 * Game-instance subsystem providing preset discovery, 463-float continuous
 * parameter blending, and shared global wind state across all Telperion trees.
 */
UCLASS()
class TELPERIONRUNTIME_API UTelperionSubsystem : public UGameInstanceSubsystem
{
    GENERATED_BODY()

public:
    virtual void Initialize(FSubsystemCollectionBase& Collection) override;
    virtual void Deinitialize() override;

    UFUNCTION(BlueprintCallable, Category = "Telperion")
    TArray<FTelperionPresetMetadata> GetPresets() const;

    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool GetPresetParams(const FString& PresetId, TArray<float>& OutParams) const;

    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool BlendPresetParams(
        const FString& PresetIdA,
        const FString& PresetIdB,
        float Alpha,
        TArray<float>& OutParams
    ) const;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Wind", meta = (ClampMin = "0.0", ClampMax = "2.0"))
    float GlobalWindStrength = 0.25f;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Wind")
    float GlobalWindDirectionDegrees = 0.0f;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Wind", meta = (ClampMin = "0.0", ClampMax = "1.0"))
    float GlobalWindGust = 0.45f;

private:
    TArray<FTelperionPresetMetadata> CachedPresets;
    int32 ParamCount = 0;
};
