#pragma once

#include "CoreMinimal.h"

class UTelperionTreeComponent;

struct FTelperionBlossomCount
{
    int32 Flowers = 0;
    int32 Loose = 0;
};

/**
 * Counts the flowers nothing joins to the wood, on the meshes the component draws:
 * the finest wood level, the flower element's level `FlowerLod` and the rachis tubes,
 * at rest. Two pieces join where a vertex of one stands within `TouchCm` of the other.
 * Without `bStalks` only the petals count, as the plugin drew them before the stalks.
 */
FTelperionBlossomCount AuditBlossoms(const UTelperionTreeComponent& Tree, int32 FlowerLod, bool bStalks, float TouchCm);
