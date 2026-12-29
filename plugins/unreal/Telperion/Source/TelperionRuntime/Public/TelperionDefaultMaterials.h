#pragma once

#include "CoreMinimal.h"
#include "Engine/Texture2D.h"
#include "TelperionFFIWrappers.h"
#include "TextureResource.h"
#include "UObject/StrongObjectPtr.h"

class UMaterialInterface;

struct FTelperionAtlasTexturePair
{
    UTexture2D* AtlasA = nullptr;
    UTexture2D* AtlasB = nullptr;
    /** Fraction of leaf atlas pixels inside the SDF silhouette (1.0 for bark / solid geometry). */
    float AlphaCoverage = 1.0f;
};

/** One species' two atlases before they are textures: their texels as Unreal keeps them, or the textures another tree made. */
struct FTelperionAtlasMaps
{
    TUniquePtr<FTexturePlatformData> A;
    TUniquePtr<FTexturePlatformData> B;
    /** Kept from the garbage collector until this tree wears them. */
    TStrongObjectPtr<UTexture2D> MadeA;
    TStrongObjectPtr<UTexture2D> MadeB;
    float AlphaCoverage = 1.0f;
    uint64 Key = 0u;
};

/**
 * Provides built-in GPU-WPO Path B materials (canonical 4-pass fracture bark with POM,
 * directional horizon self-shadowing, close-up micro-fibre, and girth-gated trunk displacement
 * + 1024^2 SDF BLEND_Masked two-sided foliage with dual-lobe cuticle & shared leaf transmittance),
 * a 1x10 float32 identity limb-pose kinematics LUT, and a weak-referenced hash-keyed runtime
 * CPU-synthesized linear RGBA8 mip-chain atlas cache backed by libtelperion_ffi (zero static
 * bitmap textures on disk).
 */
class TELPERIONRUNTIME_API FTelperionDefaultMaterials
{
public:
    /**
     * 10-row PF_A32B32G32R32F pose texture (width covers limbs and 8 + live contacts):
     *   Row 0: RestPivotUE.xyz, InvLenCm
     *   Row 1: DeformedPivotUE.xyz, Gust
     *   Row 2: BaseQuatUE.xyzw
     *   Row 3: DirUE.xyz, SignedFlexWeight (< 0 = ground-anchored trunk)
     *   Row 4: BendUE.xyz (rad), GroundPinZCm (passive grounded aerial prop)
     *   Row 5: TwigWhipUE.xyz (rad, rest-limb space), CoreCm
     *   Row 6: TwigReachCm, TwigRootCm, 0, 0
     *   Row 7 (cols 0..7): TwigImpulseSlot.StartUE.xyz (cm), RadiusCm
     *   Row 8 (cols 0..7): TwigImpulseSlot.SpanUE.xyz (cm), InvSpanLenSqCm
     *   Row 9 (cols 0..7): TwigImpulseSlot.FlexUE.xyz (rad), unused
     *   Rows 7..9 (cols 8 onward): center + solid radius cm, push + blade reach cm, travel
     */
    static constexpr int32 PoseTextureRows = 10;
    static constexpr int32 TwigImpulseSlots = 8;

    /** The bark material's vector parameters: the rows telperion_mesh_bark_rows returns, then telperion_mesh_exfoliation's. */
    static constexpr const TCHAR* BarkRows[24] = {
        TEXT("BarkBase"), TEXT("BarkRelief"), TEXT("BarkStructure"), TEXT("BarkMottle"),
        TEXT("BarkFissureTint"), TEXT("BarkCrestTint"), TEXT("BarkWeatheringTint"), TEXT("BarkOrientationTint"),
        TEXT("BarkShoot"), TEXT("BarkMature"), TEXT("BarkMaturityParams"), TEXT("BarkInnerPeriderm"),
        TEXT("BarkLichen"), TEXT("BarkLenticels"), TEXT("BarkPeel"), TEXT("BarkReflectance"),
        TEXT("BarkPlates"), TEXT("BarkPlateEdge"), TEXT("BarkGrain"), TEXT("BarkMoss"),
        TEXT("PeelFresh"), TEXT("PeelEarly"), TEXT("PeelLate"), TEXT("PeelZones")
    };

    static UTexture2D* GetIdentityPoseTexture();
    static UMaterialInterface* GetDefaultBarkMaterial();
    static UMaterialInterface* GetDefaultFoliageMaterial();
    static UMaterialInterface* GetDefaultFoliageRtMaterial();
    /** The wood a cut lays bare, which reads its rings and tool marks from the component's "CutRows". */
    static UMaterialInterface* GetDefaultCutWoodMaterial();

    /** What a tree's atlases are made from, or the textures themselves where a tree of the species wears them already.
     *  Any thread may ask. */
    static FTelperionAtlasMaps BakeBarkMapsOnce(const TelperionMesh* Mesh, uint64 BarkParamHash);
    static FTelperionAtlasMaps BakeLeafMapsOnce(const TelperionMesh* Mesh, uint64 LeafParamHash, float& OutAlphaCoverage);

    /** Returns cached runtime-synthesized 1024^2 + full mip-chain Path B bark atlases keyed by BarkParamHash. */
    static FTelperionAtlasTexturePair GetOrBakeBarkAtlases(const TelperionMesh* Mesh, uint64 BarkParamHash);

    /** Returns cached runtime-synthesized 1024^2 + full mip-chain Path B leaf atlases keyed by LeafParamHash. */
    static FTelperionAtlasTexturePair GetOrBakeLeafAtlases(const TelperionMesh* Mesh, uint64 LeafParamHash);

    /** The same atlases from maps BakeBarkMapsOnce or BakeLeafMapsOnce already baked; empty maps are baked here. */
    static FTelperionAtlasTexturePair BarkAtlasesFrom(
        FTelperionAtlasMaps&& Maps, const TelperionMesh* Mesh, uint64 BarkParamHash);
    static FTelperionAtlasTexturePair LeafAtlasesFrom(
        FTelperionAtlasMaps&& Maps, const TelperionMesh* Mesh, uint64 LeafParamHash);

    /** Quietly loads cooked/packaged defaults from /Telperion/Materials/ or /Game/TelperionDefaults/ without creating fallbacks. */
    static UTexture2D* LoadPackagedIdentityPoseTexture();
    static UMaterialInterface* LoadPackagedDefaultBarkMaterial();
    static UMaterialInterface* LoadPackagedDefaultFoliageMaterial();
    static UMaterialInterface* LoadPackagedDefaultFoliageRtMaterial();
    static UMaterialInterface* LoadPackagedDefaultCutWoodMaterial();

    /** Registers cooked default assets loaded from any placed component so later
     *  runtime-spawned actors and detached pieces share them even without /Telperion/Materials/. */
    static void RegisterCookedDefaults(
        UTexture2D* InIdentityTex,
        UMaterialInterface* InBarkMat,
        UMaterialInterface* InFoliageMat,
        UMaterialInterface* InFoliageRtMat = nullptr,
        UMaterialInterface* InCutWoodMat = nullptr
    );

#if WITH_EDITOR
    /** Populates a newly created UMaterial with the default Telperion Path B GPU-WPO bark graph. */
    static void PopulateDefaultBarkMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex);
    /** Populates a newly created UMaterial with the default Telperion Path B GPU-WPO BLEND_Masked foliage graph. */
    static void PopulateDefaultFoliageMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex);
    /** Populates a lightweight BLEND_Opaque two-sided canopy proxy material for Hardware Ray Tracing (zero AnyHit). */
    static void PopulateDefaultFoliageRtMaterial(class UMaterial* Mat);
    /** Populates the material of cut wood, the same maths as Three.js and the Studio draw it with. */
    static void PopulateDefaultCutWoodMaterial(class UMaterial* Mat, UTexture2D* IdentityPoseTex);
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
        TObjectPtr<UMaterialInterface>& InOutFoliageMat,
        TObjectPtr<UMaterialInterface>* InOutFoliageRtMat = nullptr,
        TObjectPtr<UMaterialInterface>* InOutCutWoodMat = nullptr
    );
#endif

    static void Shutdown();
};
