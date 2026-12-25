#pragma once

#include "CoreMinimal.h"
#include "TelperionTreeActor.h"
#include "TelperionTreeComponent.h"

DECLARE_LOG_CATEGORY_EXTERN(LogTelperionChecks, Log, All);

struct FTelperionSpecimen
{
    /** A preset's id, or the path of a Family JSON file. */
    FString Species;
    int32 Seed = 0;
    int32 Age = 0;
};

/** `Params` with one row of its family moved, found by the two documents that differ in it alone. */
TArray<float> TelperionParamsWith(TArray<float> Params, const char* Group, const char* Name, float Value);

/** A world with nothing in it but trees, ticked by hand, and the checks' tally. */
class FTelperionCheckStage
{
public:
    FTelperionCheckStage();
    ~FTelperionCheckStage();

    UTelperionTreeComponent* Plant(const FTelperionSpecimen& Specimen, TFunctionRef<void(UTelperionTreeComponent&)> Setup);
    UTelperionTreeComponent* Plant(const FTelperionSpecimen& Specimen)
    {
        return Plant(Specimen, [](UTelperionTreeComponent&) {});
    }
    /** One frame of the game: the world's tick, or `Instead` of it. */
    void Frame();
    void Frame(TFunctionRef<void()> Instead);
    /** Destroys every tree and collects what they leave. */
    void Clear();
    int32 TreeCount() const;

    /** Logs and tallies one check. */
    bool Check(bool bPassed, const FString& What);
    /** Tallies apart what this machine cannot check. */
    void Skip(const FString& What);
    int32 Failures() const { return Failed; }

private:
    UWorld* World = nullptr;
    int32 Passed = 0;
    int32 Failed = 0;
    int32 Skipped = 0;
};

/** The default foliage material's autumn, in pictures. */
void CheckShedPicture(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen);
/** The one box every flower of a tree is culled and given its detail by. */
void CheckFlowerBounds(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry);
/** Where a conifer's shoots change their detail. */
void CheckShootLevels(FTelperionCheckStage& Stage);
/** The wood's coarser levels: none too near, and on a felled piece none short of the cut. */
void CheckWoodLevels(FTelperionCheckStage& Stage);
/** StepGrowthYearAsync against everything a game can do meanwhile. */
void CheckYearBuilds(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen);
/** The two pose textures a motion vector is drawn from. */
void CheckLastFramesPose(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen);
