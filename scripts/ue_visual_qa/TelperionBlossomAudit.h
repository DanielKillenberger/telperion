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
 * at rest. A flower is held where a vertex of its stalk stands within `TouchCm` of the wood or
 * of a rachis the wood holds; another flower holds it only where stalks fork.
 * Without `bStalks` the petals must reach the wood themselves, as the plugin drew them before the stalks.
 */
FTelperionBlossomCount AuditBlossoms(const UTelperionTreeComponent& Tree, int32 FlowerLod, bool bStalks, float TouchCm);
