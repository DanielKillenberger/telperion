#pragma once

#include "CoreMinimal.h"

class UMaterialInterface;
class UTexture2D;
struct TelperionMesh;

struct FTelperionAtlasTexturePair
{
    UTexture2D* AtlasA = nullptr;
    UTexture2D* AtlasB = nullptr;
};

/**
 * Provides built-in GPU-WPO Path B materials (canonical 4-pass fracture bark with POM,
 * close-up micro-fibre, and girth-gated trunk displacement + 1024^2 SDF BLEND_Masked
 * two-sided foliage), a 1x5 identity pose texture, a 1x1 neutral linear default texture,
 * and a hash-keyed runtime CPU-synthesized linear RGBA8 mip-chain atlas cache backed by
 * libtelperion_ffi (zero static bitmap textures on disk).
 */
class TELPERIONRUNTIME_API FTelperionDefaultMaterials
{
public:
    static constexpr int32 PoseTextureRows = 5;

    static UTexture2D* GetIdentityPoseTexture();
    static UTexture2D* GetNeutralAtlasTexture();
    static UMaterialInterface* GetDefaultBarkMaterial();
    static UMaterialInterface* GetDefaultFoliageMaterial();

    /** Returns cached runtime-synthesized 1024^2 + full mip-chain Path B bark atlases keyed by BarkParamHash. */
    static FTelperionAtlasTexturePair GetOrBakeBarkAtlases(const TelperionMesh* Mesh, uint64 BarkParamHash);

    /** Returns cached runtime-synthesized 1024^2 + full mip-chain Path B leaf atlases keyed by LeafParamHash. */
    static FTelperionAtlasTexturePair GetOrBakeLeafAtlases(const TelperionMesh* Mesh, uint64 LeafParamHash);

    /** Quietly loads cooked/packaged defaults from /Telperion/Materials/ or /Game/TelperionDefaults/ without creating fallbacks. */
    static UTexture2D* LoadPackagedIdentityPoseTexture();
    static UTexture2D* LoadPackagedNeutralAtlasTexture();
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
    /** Populates a newly created UMaterial with the default Telperion Path B GPU-WPO bark graph. */
    static void PopulateDefaultBarkMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex, UTexture2D* NeutralAtlasTex = nullptr);
    /** Populates a newly created UMaterial with the default Telperion Path B GPU-WPO BLEND_Masked foliage graph. */
    static void PopulateDefaultFoliageMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex, UTexture2D* NeutralAtlasTex = nullptr);
    /**
     * Ensures default GPU-WPO assets exist and are loadable by the current engine version.
     * Preserves any individually loadable assets under /Telperion/Materials/ or
     * /Game/TelperionDefaults/ without modifying installed plugin content, and generates
     * only missing/incompatible defaults under /Game/TelperionDefaults/.
     * Returns true when all three cookable assets are loaded/saved.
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
