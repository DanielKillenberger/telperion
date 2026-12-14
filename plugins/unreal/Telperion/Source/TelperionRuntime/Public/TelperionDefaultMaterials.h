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

    /** Quietly loads cooked/packaged defaults from /Telperion/Materials/ or /Game/TelperionDefaults/ without creating fallbacks. */
    static UTexture2D* LoadPackagedIdentityPoseTexture();
    static UMaterialInterface* LoadPackagedDefaultBarkMaterial();
    static UMaterialInterface* LoadPackagedDefaultFoliageMaterial();

    /** Registers cooked default assets loaded from any placed component so later
     *  runtime-spawned actors and detached pieces share them even without /Telperion/Materials/. */
    static void RegisterCookedDefaults(
        UTexture2D* InIdentityTex,
        UMaterialInterface* InBarkMat,
        UMaterialInterface* InFoliageMat
    );

#if WITH_EDITOR
    /** Populates a newly created UMaterial with the default Telperion GPU WPO bark graph. */
    static void PopulateDefaultBarkMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex);
    /** Populates a newly created UMaterial with the default Telperion GPU WPO foliage graph. */
    static void PopulateDefaultFoliageMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex);
    /**
     * Ensures /Telperion/Materials default assets exist and are loadable by the current
     * engine version; on earlier engines (UE 5.4-5.8) that cannot load UE 5.9 uassets,
     * regenerates engine-compatible assets on disk if the plugin Content dir is writable.
     * Returns true when all three cookable /Telperion/Materials assets are loaded/saved.
     */
    static bool EnsureEngineCompatiblePluginAssets();
    /**
     * Fallback for read-only plugin mounts on UE 5.4-5.8: generates cookable default
     * texture/materials inside InOuter during cooking so packaged builds always ship
     * compiled GPU-WPO defaults.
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
