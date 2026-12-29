#pragma once

#include "CoreMinimal.h"
#include "Commandlets/Commandlet.h"
#include "TelperionVisualQACommandlet.generated.h"

/**
 * Offscreen UE 5.9 Vulkan Visual QA & Default Material Re-cook Commandlet.
 *
 * Modes (selected via command-line switches):
 *   -RecookDefaults=<AbsoluteDir>
 *       Re-cooks T_TelperionIdentityLimbPose, M_TelperionDefaultBark,
 *       M_TelperionDefaultFoliage, M_TelperionDefaultFoliageRt and
 *       M_TelperionDefaultCutWood into /Telperion/Materials/ and copies the
 *       fresh .uasset files into <AbsoluteDir>.
 *   -OutDir=<AbsoluteDir>  (default: /tmp/telperion-gallery/ue-visual-qa)
 *       Spawns an unconfigured Age-40 oregon-white-oak ATelperionTreeActor on
 *       a sunlit matte ground plane, captures 5 deterministic 1280x720 Vulkan
 *       offscreen PNGs (including A/B ground shadow with/without leaves),
 *       verifies LOD0 Section 0 MaterialIndex == 0 on leaves and cherry
 *       blossoms, and benchmarks 120 continuous animated GPU frames into
 *       <OutDir>/metrics.json.
 */
UCLASS()
class UTelperionVisualQACommandlet : public UCommandlet
{
    GENERATED_BODY()

public:
    UTelperionVisualQACommandlet();
    virtual int32 Main(const FString& Params) override;

private:
    int32 RunRecookDefaults(const FString& TargetDir);
    /** `bOwnSeedAndAge`: a saved family grows at the seed and age it was saved with. */
    int32 RunVisualQA(const FString& OutDir, const FString& PresetId, int32 AgeYears, int32 Seed, bool bOwnSeedAndAge);
};
