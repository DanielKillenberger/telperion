#pragma once

#include "CoreMinimal.h"
#include "TelperionCut.generated.h"

/** What a tree is cut with, which shows on the wood. In the order of TelperionCutToolKind. */
UENUM(BlueprintType)
enum class ETelperionCutTool : uint8
{
    Chainsaw,
    Handsaw,
    Axe,
    /** Wind, snow or a fall: no blade at all. */
    Break
};

/** A cut a tree has had: what lay behind all of its planes fell. In the tree's own space, for a saved game. */
USTRUCT(BlueprintType)
struct TELPERIONRUNTIME_API FTelperionCutRecord
{
    GENERATED_BODY()

    /** The tree's age when it was cut. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, SaveGame, Category = "Telperion")
    int32 AgeYears = 0;

    /** A point on each plane, in the component's centimetres. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, SaveGame, Category = "Telperion")
    TArray<FVector> Points;

    /** The way out of what fell, one for each point. */
    UPROPERTY(EditAnywhere, BlueprintReadWrite, SaveGame, Category = "Telperion")
    TArray<FVector> Normals;

    UPROPERTY(EditAnywhere, BlueprintReadWrite, SaveGame, Category = "Telperion")
    ETelperionCutTool Tool = ETelperionCutTool::Chainsaw;
};
