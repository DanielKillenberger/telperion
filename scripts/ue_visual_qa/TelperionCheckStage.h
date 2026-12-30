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

/** Seconds one frame took: the game thread's tick, what it then hands the renderer, and the wait for that to draw.
 *  A game does not wait: its render thread works beside it. */
struct FTelperionFrameTime
{
    double Tick = 0.0;
    double Updates = 0.0;
    double Render = 0.0;
    double Whole() const { return Tick + Updates + Render; }
};

/** A world with nothing in it but trees, ticked by hand, and the checks' tally. */
class FTelperionCheckStage
{
public:
    FTelperionCheckStage();
    ~FTelperionCheckStage();

    /** A tree that stands. What Setup itself began to build is left running. */
    UTelperionTreeComponent* Plant(const FTelperionSpecimen& Specimen, TFunctionRef<void(UTelperionTreeComponent&)> Setup);
    UTelperionTreeComponent* Plant(const FTelperionSpecimen& Specimen)
    {
        return Plant(Specimen, [](UTelperionTreeComponent&) {});
    }
    /** A tree as BeginPlay leaves it, still to be made. */
    UTelperionTreeComponent* Sow(const FTelperionSpecimen& Specimen, TFunctionRef<void(UTelperionTreeComponent&)> Setup);
    /** One frame of the game: the world's tick, or `Instead` of it. */
    FTelperionFrameTime Frame();
    FTelperionFrameTime Frame(TFunctionRef<void()> Instead);
    /** Destroys every tree and collects what they leave. */
    void Clear();
    int32 TreeCount() const;
    UWorld& GetWorld() const { return *World; }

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

/** Everything drawn of a tree that the processor keeps, its season included. */
uint32 DrawnCrc(const UTelperionTreeComponent& Tree);

/** The trees BeginPlay plants: made off the game thread, one after the other, and the same as those made at once. */
void CheckStart(FTelperionCheckStage& Stage);
/** The default foliage material's autumn, in pictures. */
void CheckShedPicture(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen);
/** The one box every flower of a tree is culled and given its detail by. */
void CheckFlowerBounds(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry);
/** A far flower's few corners, and the mesh without petals. */
void CheckFarFlowers(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry);
/** Fruit that glides with the season and stays on a cut tree's halves. */
void CheckFruit(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry);
/** Where a conifer's shoots change their detail. */
void CheckShootLevels(FTelperionCheckStage& Stage);
/** The wood's coarser levels: none too near, and on a felled piece none short of the cut. */
void CheckWoodLevels(FTelperionCheckStage& Stage);
/** StepGrowthYearAsync against everything a game can do meanwhile. */
void CheckYearBuilds(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen);
/** Parameters by name, and a tree's family handed out and grown again. */
void CheckFamilies(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen);
/** One wind over trees that are turned apart. */
void CheckWind(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen);
/** The two pose textures a motion vector is drawn from. */
void CheckLastFramesPose(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen);
/** A tree cut by a plane or an axe: what is drawn meanwhile, both halves, and the piece as a body. */
void CheckCuts(FTelperionCheckStage& Stage);

/** Shows what is still being built, a cut that waited for a year too. */
inline void FinishBuilds(UTelperionTreeComponent& Tree)
{
    while (Tree.IsGrowthBuildRunning())
    {
        Tree.CommitGrowthBuild(true);
    }
}
