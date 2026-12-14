#pragma once

#include "CoreMinimal.h"

class UMaterialInterface;
class UTexture2D;

/**
 * Provides built-in GPU-WPO materials (bark with VertexColor and two-sided
 * subsurface foliage) plus a 1x5 identity pose texture so ATelperionTreeActor
 * visibly deforms wood & leaves on the GPU out of the box in both Editor and
 * packaged Development/Shipping builds with zero manual material setup.
 */
class TELPERIONRUNTIME_API FTelperionDefaultMaterials
{
public:
    static constexpr int32 PoseTextureRows = 5;

    static UTexture2D* GetIdentityPoseTexture();
    static UMaterialInterface* GetDefaultBarkMaterial();
    static UMaterialInterface* GetDefaultFoliageMaterial();

#if WITH_EDITOR
    /** Populates a newly created UMaterial with the default Telperion GPU WPO bark graph. */
    static void PopulateDefaultBarkMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex);
    /** Populates a newly created UMaterial with the default Telperion GPU WPO foliage graph. */
    static void PopulateDefaultFoliageMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex);
    /**
     * Generates cookable default texture/materials inside InOuter when the shipped
     * Content/Materials assets cannot be loaded by an earlier engine version (UE 5.4-5.8)
     * during cooking so packaged builds always ship compiled GPU-WPO defaults.
     */
    static void EnsureCookableDefaultsForOuter(
        UObject* InOuter,
        TObjectPtr<UTexture2D>& InOutIdentityTex,
        TObjectPtr<UMaterialInterface>& InOutBarkMat,
        TObjectPtr<UMaterialInterface>& InOutFoliageMat
    );
#endif

    static void Shutdown();
};
