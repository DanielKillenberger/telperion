#pragma once

#include "CoreMinimal.h"

/** Where a camera sees a low trunk's bark with nothing before it. */
struct FTelperionBarkView
{
    /** The middle of the trunk at the height asked for, and its radius there. */
    FVector Trunk = FVector::ZeroVector;
    double RadiusCm = 0.0;
    /** From the trunk toward the camera, level. */
    FVector Side = FVector::ZeroVector;
    /** Leaves and twigs still before the bark. */
    int32 Hiding = 0;

    /** Follows the trunk up from its foot, so that a limb hanging at the same height does not count as trunk. Then
     *  turns from `Wanted` by up to 60 degrees to the nearest side with the fewest leaves and twigs before the bark. */
    static FTelperionBarkView Find(const TArray<FVector>& Wood, const TArray<FVector>& Leaves, const FVector& Foot,
        double HeightCm, const FVector& Wanted, double GapCm);
};
