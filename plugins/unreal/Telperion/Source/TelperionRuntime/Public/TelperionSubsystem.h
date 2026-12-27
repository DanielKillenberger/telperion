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
 * The presets, their families and blends of them, and the one wind that moves every tree.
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

    /** A preset's parameters as Family JSON, for LoadFamilyJson and BlendFamilies. */
    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool GetPresetFamily(const FString& PresetId, FString& OutFamilyJson) const;

    /** The family Alpha of the way from A to B, Alpha in [0, 1], at A's seed. Its age may fall within a year:
     *  grow it with LoadFamilyJson and bUseJsonSeedAndAge off. */
    UFUNCTION(BlueprintCallable, Category = "Telperion")
    bool BlendFamilies(
        const FString& FamilyJsonA,
        const FString& FamilyJsonB,
        float Alpha,
        FString& OutFamilyJson
    ) const;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Wind", meta = (ClampMin = "0.0", ClampMax = "2.0"))
    float GlobalWindStrength = 0.25f;

    /** Where the wind blows to, the same for every tree however it is turned: 0 is the world's -Y, 90 is +X. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Wind")
    float GlobalWindDirectionDegrees = 0.0f;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Telperion|Wind", meta = (ClampMin = "0.0", ClampMax = "1.0"))
    float GlobalWindGust = 0.45f;

private:
    TArray<FTelperionPresetMetadata> CachedPresets;
};
