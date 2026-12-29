#pragma once

#include "CoreMinimal.h"
#include "Commandlets/Commandlet.h"
#include "TelperionTreeChecksCommandlet.generated.h"

class ATelperionTreeActor;

/** Hears of every piece that falls. */
UCLASS()
class UTelperionPieceCounter : public UObject
{
    GENERATED_BODY()

public:
    UFUNCTION()
    void Count(ATelperionTreeActor* Piece)
    {
        Pieces.Add(Piece);
        if (Look && Piece)
        {
            Look(*Piece);
        }
    }

    /** The one actor of the stems too light to be pieces. */
    UFUNCTION()
    void CountTwigs(ATelperionTreeActor* Fell) { Twigs.Add(Fell); }

    void Forget()
    {
        Pieces.Reset();
        Twigs.Reset();
    }

    /** All that fell. */
    TArray<ATelperionTreeActor*> All() const
    {
        TArray<ATelperionTreeActor*> Out;
        for (const TArray<TObjectPtr<ATelperionTreeActor>>* Some : { &Pieces, &Twigs })
        {
            for (const TObjectPtr<ATelperionTreeActor>& Fell : *Some)
            {
                Out.Add(Fell.Get());
            }
        }
        return Out;
    }

    /** What is to be read of a piece as it is let go, before the engine moves it. */
    TFunction<void(ATelperionTreeActor&)> Look;

    UPROPERTY()
    TArray<TObjectPtr<ATelperionTreeActor>> Pieces;

    UPROPERTY()
    TArray<TObjectPtr<ATelperionTreeActor>> Twigs;
};

/**
 * What a picture cannot settle about the drawn tree, counted: no blossom without a
 * stalk to the wood, as many leaves standing in autumn as the core keeps and those drawn, every level
 * of a conifer's shoot drawn, last frame's pose behind every motion vector, a year
 * built on a worker while the game does everything else to the tree, and a tree cut in two.
 *
 *   -run=TelperionTreeChecks [-Family=<cherry.family.json>] [-Only=<Blossoms|Autumn|Picture|Levels|Pose|Years|Cuts>]
 */
UCLASS()
class UTelperionTreeChecksCommandlet : public UCommandlet
{
    GENERATED_BODY()

public:
    UTelperionTreeChecksCommandlet();
    virtual int32 Main(const FString& Params) override;
};
