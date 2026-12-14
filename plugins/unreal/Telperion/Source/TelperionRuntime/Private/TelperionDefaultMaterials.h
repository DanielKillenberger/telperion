#pragma once

#include "CoreMinimal.h"

class UMaterialInterface;
class UTexture2D;

/**
 * Provides cached built-in GPU-WPO materials (bark with VertexColor and
 * two-sided subsurface foliage) plus a 1x3 identity pose texture so
 * ATelperionTreeActor visibly deforms wood & leaves on the GPU out of the box
 * with zero manual material setup.
 */
class FTelperionDefaultMaterials
{
public:
    static UTexture2D* GetIdentityPoseTexture();
    static UMaterialInterface* GetDefaultBarkMaterial();
    static UMaterialInterface* GetDefaultFoliageMaterial();
    static void Shutdown();
};
