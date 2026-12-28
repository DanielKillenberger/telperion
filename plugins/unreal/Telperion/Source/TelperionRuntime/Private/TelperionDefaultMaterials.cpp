#include "TelperionDefaultMaterials.h"

#include "Engine/Texture2D.h"
#include "MaterialDomain.h"
#include "Materials/Material.h"
#include "Materials/MaterialInterface.h"
#include "MaterialShared.h"
#include "TelperionFFIWrappers.h"
#include "TelperionRuntimeModule.h"
#include "TextureResource.h"
#include "UObject/Package.h"
#include "UObject/StrongObjectPtr.h"

#if WITH_EDITOR
#include "HAL/FileManager.h"
#include "Materials/MaterialExpressionActorPositionWS.h"
#include "Materials/MaterialExpressionAppendVector.h"
#include "Materials/MaterialExpressionAtmosphericLightVector.h"
#include "Materials/MaterialExpressionCameraPositionWS.h"
#include "Materials/MaterialExpressionCameraVectorWS.h"
#include "Materials/MaterialExpressionComponentMask.h"
#include "Materials/MaterialExpressionConstant.h"
#include "Materials/MaterialExpressionConstant3Vector.h"
#include "Materials/MaterialExpressionCustom.h"
#include "Materials/MaterialExpressionDistance.h"
#include "Materials/MaterialExpressionLocalPosition.h"
#include "Materials/MaterialExpressionPerInstanceCustomData.h"
#include "Materials/MaterialExpressionPerInstanceRandom.h"
#include "Materials/MaterialExpressionPreviousFrameSwitch.h"
#include "Materials/MaterialExpressionRayTracingQualitySwitch.h"
#include "Materials/MaterialExpressionScalarParameter.h"
#include "Materials/MaterialExpressionTextureCoordinate.h"
#include "Materials/MaterialExpressionTextureObjectParameter.h"
#include "Materials/MaterialExpressionTextureSample.h"
#include "Materials/MaterialExpressionTransform.h"
#include "Materials/MaterialExpressionTwoSidedSign.h"
#include "Materials/MaterialExpressionVectorParameter.h"
#include "Materials/MaterialExpressionVertexColor.h"
#include "Materials/MaterialExpressionVertexInterpolator.h"
#include "Materials/MaterialExpressionVertexNormalWS.h"
#include "Materials/MaterialExpressionWorldPosition.h"
#include "Misc/PackageName.h"
#include "Misc/Paths.h"
#include "UObject/SavePackage.h"
#endif

namespace
{
    const TCHAR* IdentityPoseAssetPath = TEXT("/Telperion/Materials/T_TelperionIdentityLimbPose.T_TelperionIdentityLimbPose");
    const TCHAR* DefaultBarkAssetPath = TEXT("/Telperion/Materials/M_TelperionDefaultBark.M_TelperionDefaultBark");
    const TCHAR* DefaultFoliageAssetPath = TEXT("/Telperion/Materials/M_TelperionDefaultFoliage.M_TelperionDefaultFoliage");
    const TCHAR* DefaultFoliageRtAssetPath = TEXT("/Telperion/Materials/M_TelperionDefaultFoliageRt.M_TelperionDefaultFoliageRt");
    const TCHAR* DefaultCutWoodAssetPath = TEXT("/Telperion/Materials/M_TelperionDefaultCutWood.M_TelperionDefaultCutWood");

    const TCHAR* GameIdentityPoseAssetPath = TEXT("/Game/TelperionDefaults/T_TelperionIdentityLimbPose.T_TelperionIdentityLimbPose");
    const TCHAR* GameDefaultBarkAssetPath = TEXT("/Game/TelperionDefaults/M_TelperionDefaultBark.M_TelperionDefaultBark");
    const TCHAR* GameDefaultFoliageAssetPath = TEXT("/Game/TelperionDefaults/M_TelperionDefaultFoliage.M_TelperionDefaultFoliage");
    const TCHAR* GameDefaultFoliageRtAssetPath = TEXT("/Game/TelperionDefaults/M_TelperionDefaultFoliageRt.M_TelperionDefaultFoliageRt");
    const TCHAR* GameDefaultCutWoodAssetPath = TEXT("/Game/TelperionDefaults/M_TelperionDefaultCutWood.M_TelperionDefaultCutWood");

    const TCHAR* GrowthUsh = TEXT("/Plugin/Telperion/Private/TelperionGrowth.ush");
    const TCHAR* CanonicalMaterialMathUsh = TEXT("/Plugin/Telperion/Private/TelperionMaterialMath.ush");
    const TCHAR* CutWoodUsh = TEXT("/Plugin/Telperion/Private/TelperionCutWood.ush");
    const TCHAR* StalkUsh = TEXT("/Plugin/Telperion/Private/TelperionStalk.ush");
    const TCHAR* MaterialGraphVersionParamName = TEXT("TelperionPathBGraphVersion");
    constexpr float CurrentPathBBarkMaterialGraphVersion = 6.0f;
    constexpr float CurrentPathBFoliageMaterialGraphVersion = 6.0f;
    constexpr float CurrentCutWoodMaterialGraphVersion = 2.0f;

#if WITH_EDITOR
    // The core drops a leaf when its senescence reaches 1 (foliage_pack.rs), and
    // leaf_tint is that senescence, so the pose and every mask ask it alike.
    const TCHAR* LeafShedHlsl = TEXT(
        "float tint = AxisSeed < 0.0 ? 0.0 : leaf_tint(Phase, Sky, 2.0 * AxisSeed - 1.0);\n"
        "bool shed = tint >= 1.0;\n");

    // A floret's opening: 0 outside its own span of the bloom. A rachis (-1)
    // stands through the whole bloom; -2 is a flower with no draw of its own.
    // So does the stalk of a flower in a forked cluster (StalkSeat.x above 0),
    // since it may bear a flower that opens before its own.
    const TCHAR* FlowerOpenHlsl = TEXT(
        "float fScale = 1.0;\n"
        "if (SeasonFlowerParams.z > 1e-5 && AxisSeed >= -1.5) {\n"
        "    if (AxisSeed < -0.5) {\n"
        "        float wx = frac(SeasonFlowerParams.x - SeasonFlowerParams.y + 2.0) / SeasonFlowerParams.z;\n"
        "        fScale = (wx >= 1.0) ? 0.0 : 1.0;\n"
        "    } else {\n"
        "        float life = max(SeasonFlowerParams.z * (1.0 - 0.5 * SeasonFlowerParams.w), 1e-5);\n"
        "        float offset = saturate(AxisSeed) * (SeasonFlowerParams.z - life);\n"
        "        float x = frac(SeasonFlowerParams.x - SeasonFlowerParams.y - offset + 2.0) / life;\n"
        "        fScale = (x >= 1.0) ? 0.0 : min(smoothstep(0.0, 0.25, x), smoothstep(0.0, 0.25, 1.0 - x));\n"
        "    }\n"
        "}\n"
        "bool stalkStands = fScale > 0.001 || (StalkSeat.x > 0.0 &&\n"
        "    frac(SeasonFlowerParams.x - SeasonFlowerParams.y + 2.0) < SeasonFlowerParams.z);\n");

    // An inflorescence moves with the wood at its seat (LeafPivot). A floret
    // opens about its own base; a stalk vertex, folded on that base in the mesh,
    // grows out by the maths TelperionStalk.ush shares with stalk.wgsl. `anchor`
    // is how far from the seat a point stands that no blade reach accounts for.
    const TCHAR* FlowerPoseHlsl = TEXT(
        "float3x3 worldToLocal = DFToFloat3x3(GetWorldToLocalDF(Parameters));\n"
        "float3x3 instToLocal = mul(DFToFloat3x3(GetInstanceToWorldDF(Parameters)), worldToLocal);\n"
        "float3 fromBase = mul(MeshLocalPos, instToLocal);\n"
        "if (LeafUV0.x > -0.5) {\n"
        "    anchor = bladeOff - fromBase;\n"
        "    bladeOff = anchor + fromBase * fScale;\n"
        "} else if (stalkStands) {\n"
        "    FTelperionStalk stalk = TelperionStalkVertex(LeafUV0, TelperionStalkFromUE(LocalPos - fromBase) * 0.01,\n"
        "        normalize(TelperionStalkFromUE(-instToLocal[1])), normalize(TelperionStalkFromUE(instToLocal[2])),\n"
        "        normalize(TelperionStalkFromUE(instToLocal[0])), StalkSeat.x, StalkShare, FlowerStalkParams,\n"
        "        TelperionStalkFromUE(LocalPos - mul(CamRelPosNoOff, worldToLocal)) * 0.01);\n"
        "    anchor = TelperionStalkToUE(stalk.At) * 100.0 - LeafPivot;\n"
        "    bladeOff = anchor;\n"
        "    OutPosedNormalWS = normalize(mul(TelperionStalkToUE(stalk.Normal), GetLocalToWorld3x3(Parameters)));\n"
        "}\n");
#endif

    void FillIdentityPosePixels(float* OutPixels)
    {
        FMemory::Memzero(OutPixels, static_cast<size_t>(FTelperionDefaultMaterials::PoseTextureRows * 4) * sizeof(float));
        // Row 2: identity quaternion (0, 0, 0, 1)
        OutPixels[2 * 4 + 3] = 1.0f;
        // Row 3: unit +Z axis (0, 0, 1, 0)
        OutPixels[3 * 4 + 2] = 1.0f;
    }

    bool HasCurrentMaterialGraphVersion(UMaterialInterface* Mat, float RequiredVersion)
    {
        float Version = 0.0f;
        return Mat
            && Mat->GetScalarParameterValue(FMaterialParameterInfo(MaterialGraphVersionParamName), Version)
            && Version >= (RequiredVersion - 0.01f);
    }

    /**
     * The plugin's own asset, or the one EnsureEngineCompatiblePluginAssets built for this project. One that
     * is not current is passed over, so a copy built in place of an outdated plugin asset is found again.
     */
    template <typename T>
    T* LoadPackagedDefaultAsset(const TCHAR* PluginPath, const TCHAR* GamePath, bool (*IsCurrent)(T*) = nullptr)
    {
        for (const TCHAR* Path : { PluginPath, GamePath })
        {
            T* Obj = LoadObject<T>(nullptr, Path, nullptr, LOAD_Quiet | LOAD_NoWarn);
            if (Obj && (!IsCurrent || IsCurrent(Obj)))
            {
                return Obj;
            }
        }
        return nullptr;
    }

    bool IsCurrentPathBBarkMaterial(UMaterialInterface* Mat)
    {
        if (!HasCurrentMaterialGraphVersion(Mat, CurrentPathBBarkMaterialGraphVersion))
        {
            return false;
        }
        UTexture* DummyTex = nullptr;
        FLinearColor DummyCol;
        float DummyScalar = 0.0f;
        return Mat->GetTextureParameterValue(FMaterialParameterInfo(TEXT("BarkAtlasA")), DummyTex)
            && Mat->GetTextureParameterValue(FMaterialParameterInfo(TEXT("LimbPoseTexPrev")), DummyTex)
            && Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("BarkMaturityParams")), DummyCol)
            && Mat->GetScalarParameterValue(FMaterialParameterInfo(TEXT("TwigSlotCount")), DummyScalar)
            && Mat->GetScalarParameterValue(FMaterialParameterInfo(TEXT("LiveCount")), DummyScalar);
    }

    bool IsCurrentPathBFoliageMaterial(UMaterialInterface* Mat)
    {
        if (!HasCurrentMaterialGraphVersion(Mat, CurrentPathBFoliageMaterialGraphVersion))
        {
            return false;
        }
        UTexture* DummyTex = nullptr;
        FLinearColor DummyCol;
        float DummyScalar = 0.0f;
        return Mat->GetTextureParameterValue(FMaterialParameterInfo(TEXT("LeafAtlasA")), DummyTex)
            && Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("LeafOpticalExtra")), DummyCol)
            && Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("LeafPoseParams")), DummyCol)
            && Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("SeasonLeafParams")), DummyCol)
            && Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("SeasonFlowerParams")), DummyCol)
            && Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("FlowerStalkParams")), DummyCol)
            && Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("StalkCupColor")), DummyCol)
            && Mat->GetTextureParameterValue(FMaterialParameterInfo(TEXT("LimbPoseTexPrev")), DummyTex)
            && Mat->GetScalarParameterValue(FMaterialParameterInfo(TEXT("TwigSlotCount")), DummyScalar)
            && Mat->GetScalarParameterValue(FMaterialParameterInfo(TEXT("LiveCount")), DummyScalar);
    }

    bool IsCurrentPathBFoliageRtMaterial(UMaterialInterface* Mat)
    {
        if (!Mat)
        {
            return false;
        }
        FLinearColor DummyCol;
        return Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("LeafRtColor")), DummyCol)
            && Mat->GetVectorParameterValue(FMaterialParameterInfo(TEXT("LeafRtSubsurfaceColor")), DummyCol);
    }

    bool IsCurrentCutWoodMaterial(UMaterialInterface* Mat)
    {
        UTexture* Rows = nullptr;
        return HasCurrentMaterialGraphVersion(Mat, CurrentCutWoodMaterialGraphVersion)
            && Mat->GetTextureParameterValue(FMaterialParameterInfo(TEXT("CutRows")), Rows);
    }

    struct FCachedAtlasEntry
    {
        TWeakObjectPtr<UTexture2D> AtlasA;
        TWeakObjectPtr<UTexture2D> AtlasB;
        float AlphaCoverage = 1.0f;
    };

    /** Guards the atlas caches: a year build on a worker asks them what is already baked. */
    FCriticalSection GAtlasLock;

    void PruneExpiredAtlasCache(TMap<uint64, FCachedAtlasEntry>& Cache)
    {
        for (auto It = Cache.CreateIterator(); It; ++It)
        {
            if (!It.Value().AtlasA.IsValid() || !It.Value().AtlasB.IsValid())
            {
                It.RemoveCurrent();
            }
        }
    }

    TStrongObjectPtr<UTexture2D> GIdentityPoseTexture;
    TStrongObjectPtr<UMaterialInterface> GDefaultBarkMaterial;
    TStrongObjectPtr<UMaterialInterface> GDefaultFoliageMaterial;
    TStrongObjectPtr<UMaterialInterface> GDefaultFoliageRtMaterial;
    TStrongObjectPtr<UMaterialInterface> GDefaultCutWoodMaterial;
    TMap<uint64, FCachedAtlasEntry> GBarkAtlasCache;
    TMap<uint64, FCachedAtlasEntry> GLeafAtlasCache;

    UTexture2D* CreateRuntimeLinearMipAtlas(
        uint32 Edge,
        uint32 MipCount,
        const uint8* MipChainBytes,
        uint32 TotalBytes,
        TextureAddress AddrMode,
        const TCHAR* DebugBaseName
    )
    {
        if (Edge == 0u || MipCount == 0u || !MipChainBytes || TotalBytes < Edge * Edge * 4u)
        {
            return nullptr;
        }

        const FName UniqueName = MakeUniqueObjectName(
            GetTransientPackage(), UTexture2D::StaticClass(), FName(DebugBaseName));
        UTexture2D* Tex = UTexture2D::CreateTransient(
            static_cast<int32>(Edge), static_cast<int32>(Edge), PF_R8G8B8A8, UniqueName);
        if (!Tex)
        {
            return nullptr;
        }

        Tex->SRGB = false;
        Tex->CompressionSettings = TC_VectorDisplacementmap;
        Tex->Filter = TF_Trilinear;
        Tex->AddressX = AddrMode;
        Tex->AddressY = AddrMode;
        Tex->LODGroup = TEXTUREGROUP_World;
        Tex->NeverStream = true;
#if WITH_EDITORONLY_DATA
        Tex->MipGenSettings = TMGS_LeaveExistingMips;
#endif

        FTexturePlatformData* PlatformData = Tex->GetPlatformData();
        if (!PlatformData)
        {
            return nullptr;
        }

        PlatformData->SizeX = static_cast<int32>(Edge);
        PlatformData->SizeY = static_cast<int32>(Edge);
        PlatformData->PixelFormat = PF_R8G8B8A8;
        PlatformData->Mips.Empty();

        size_t Offset = 0;
        uint32 Dim = Edge;
        for (uint32 Level = 0u; Level < MipCount; ++Level)
        {
            const size_t LevelBytes = static_cast<size_t>(Dim) * static_cast<size_t>(Dim) * 4u;
            if (Offset + LevelBytes > static_cast<size_t>(TotalBytes))
            {
                break;
            }
            FTexture2DMipMap* Mip = new FTexture2DMipMap(Dim, Dim, 1u);
            Mip->BulkData.Lock(LOCK_READ_WRITE);
            void* Dst = Mip->BulkData.Realloc(static_cast<int64>(LevelBytes));
            FMemory::Memcpy(Dst, MipChainBytes + Offset, LevelBytes);
            Mip->BulkData.Unlock();
            PlatformData->Mips.Add(Mip);
            Offset += LevelBytes;
            Dim = FMath::Max(1u, Dim >> 1u);
        }

        Tex->UpdateResource();
        return Tex;
    }

#if WITH_EDITOR
    template <typename TExpr>
    TExpr* AddExpr(UMaterial* Mat)
    {
        TExpr* Expr = NewObject<TExpr>(Mat);
        Mat->GetExpressionCollection().AddExpression(Expr);
        Expr->Material = Mat;
        return Expr;
    }

    UMaterialExpressionVectorParameter* AddVecParam(UMaterial* Mat, const TCHAR* Name, const FLinearColor& DefaultVal)
    {
        auto* P = AddExpr<UMaterialExpressionVectorParameter>(Mat);
        P->ParameterName = Name;
        P->DefaultValue = DefaultVal;
        return P;
    }

    UMaterialExpressionScalarParameter* AddScalarParam(UMaterial* Mat, const TCHAR* Name, float DefaultVal)
    {
        auto* P = AddExpr<UMaterialExpressionScalarParameter>(Mat);
        P->ParameterName = Name;
        P->DefaultValue = DefaultVal;
        return P;
    }

    UMaterialExpressionTextureObjectParameter* AddLinearTexParam(UMaterial* Mat, const TCHAR* Name, UTexture2D* DefaultTex)
    {
        auto* P = AddExpr<UMaterialExpressionTextureObjectParameter>(Mat);
        P->ParameterName = Name;
        P->Texture = DefaultTex;
        P->SamplerType = SAMPLERTYPE_LinearColor;
        return P;
    }

    void AddCustomIn(UMaterialExpressionCustom* Node, const TCHAR* Name, UMaterialExpression* Expr, int32 OutIdx)
    {
        FCustomInput In;
        In.InputName = Name;
        In.Input.Connect(OutIdx, Expr);
        Node->Inputs.Add(In);
    }

    /** `Current` this frame, `Previous` where the velocity pass asks for last frame's position. */
    UMaterialExpression* AddFrameSwitch(UMaterial* Mat, UMaterialExpression* Current, UMaterialExpression* Previous)
    {
        auto* Sw = AddExpr<UMaterialExpressionPreviousFrameSwitch>(Mat);
        Sw->CurrentFrame.Connect(0, Current);
        Sw->PreviousFrame.Connect(0, Previous);
        return Sw;
    }

    /**
     * Builds the exact O(N_limbs) GPU WorldPositionOffset subgraph reproducing
     * telperion_core::wind::LimbPose::deform + TwigPose/TwigImpulseSlot flex_twig
     * from the 10-row PF_A32B32G32R32F LimbPoseTex.
     */
    UMaterialExpressionCustom* BuildLimbPoseWPO(
        UMaterial* Mat,
        UTexture2D* IdentityTex,
        UMaterialExpression* LimbIdExpr,
        int32 LimbIdOutputIndex,
        UMaterialExpression* LeafPivotExpr,
        UMaterialExpressionTextureObjectParameter* BarkAtlasAParam = nullptr,
        UMaterialExpression* WoodUV0Expr = nullptr,
        UMaterialExpression* WoodUV2Expr = nullptr,
        UMaterialExpression* BarkReliefParamsExpr = nullptr,
        UMaterialExpression* BarkSkinParamsExpr = nullptr,
        UMaterialExpression* BarkMaturityParamsExpr = nullptr,
        UMaterialExpression* LeafUV0Expr = nullptr,
        UMaterialExpression* LeafInstRandExpr = nullptr,
        UMaterialExpression* LeafOpticsParamsExpr = nullptr,
        UMaterialExpression* LeafIsFlowerExpr = nullptr,
        UMaterialExpression* LeafExtraExpr = nullptr,
        UMaterialExpression* PhaseExpr = nullptr,
        UMaterialExpression* SeedExpr = nullptr,
        UMaterialExpression* SkyExpr = nullptr,
        UMaterialExpression* LeafPoseParamsExpr = nullptr,
        UMaterialExpression* SeasonLeafParamsExpr = nullptr,
        UMaterialExpression* SeasonFlowerParamsExpr = nullptr,
        UMaterialExpression* TreeDistCmExpr = nullptr,
        UMaterialExpression* GrowthCohort = nullptr,
        UMaterialExpression* GrowthDelta = nullptr
    )
    {
        UMaterialExpression* TexParam = AddFrameSwitch(Mat,
            AddLinearTexParam(Mat, TEXT("LimbPoseTex"), IdentityTex),
            AddLinearTexParam(Mat, TEXT("LimbPoseTexPrev"), IdentityTex));
        auto* WidthParam = AddScalarParam(Mat, TEXT("LimbPoseTexWidth"), 1.0f);
        UMaterialExpression* LiveCountParam = AddFrameSwitch(Mat,
            AddScalarParam(Mat, TEXT("LiveCount"), 0.0f), AddScalarParam(Mat, TEXT("LiveCountPrev"), 0.0f));
        UMaterialExpression* TwigSlotCountParam = AddFrameSwitch(Mat,
            AddScalarParam(Mat, TEXT("TwigSlotCount"), 0.0f), AddScalarParam(Mat, TEXT("TwigSlotCountPrev"), 0.0f));

        auto* UExpr = AddExpr<UMaterialExpressionCustom>(Mat);
        UExpr->Description = TEXT("TelperionLimbPoseU");
        UExpr->OutputType = CMOT_Float1;
        UExpr->Code = TEXT("return (floor(LimbId + 0.5) + 0.5) / max(TexWidth, 1.0);");
        UExpr->Inputs.Reset();
        AddCustomIn(UExpr, TEXT("LimbId"), LimbIdExpr, LimbIdOutputIndex);
        AddCustomIn(UExpr, TEXT("TexWidth"), WidthParam, 0);

        auto SampleRow = [&](int32 RowIndex) -> UMaterialExpressionTextureSample*
        {
            auto* RowV = AddExpr<UMaterialExpressionConstant>(Mat);
            RowV->R = (static_cast<float>(RowIndex) + 0.5f) / static_cast<float>(FTelperionDefaultMaterials::PoseTextureRows);

            auto* UV = AddExpr<UMaterialExpressionAppendVector>(Mat);
            UV->A.Connect(0, UExpr);
            UV->B.Connect(0, RowV);

            auto* Sample = AddExpr<UMaterialExpressionTextureSample>(Mat);
            Sample->TextureObject.Connect(0, TexParam);
            Sample->Coordinates.Connect(0, UV);
            Sample->MipValueMode = TMVM_MipLevel;
            Sample->ConstMipValue = 0;
            Sample->AutomaticViewMipBias = false;
            Sample->SamplerType = SAMPLERTYPE_LinearColor;
            Sample->SamplerSource = SSM_FromTextureAsset;
            return Sample;
        };

        UMaterialExpressionTextureSample* SampleRest = SampleRow(0);
        UMaterialExpressionTextureSample* SampleDef = SampleRow(1);
        UMaterialExpressionTextureSample* SampleBaseQ = SampleRow(2);
        UMaterialExpressionTextureSample* SampleDir = SampleRow(3);
        UMaterialExpressionTextureSample* SampleBend = SampleRow(4);

        auto* LocalPos = AddExpr<UMaterialExpressionLocalPosition>(Mat);
        LocalPos->LocalOrigin = ELocalPositionOrigin::Primitive;
        LocalPos->IncludedOffsets = EPositionIncludedOffsets::ExcludeOffsets;

        auto* WpoExpr = AddExpr<UMaterialExpressionCustom>(Mat);
        WpoExpr->Description = TEXT("TelperionLimbPoseWPO");
        WpoExpr->OutputType = CMOT_Float3;
        WpoExpr->Inputs.Reset();
        WpoExpr->IncludeFilePaths.Add(GrowthUsh);

        // Shared HLSL preamble for cantilever limb pose + exact GPU twig brush-flex (`wind.wgsl::flex_twig`).
        const FString SharedTwigBlock = TEXT(
            "float3 axial = DirFlex.xyz * proj;\n"
            "float3 off = rel - axial;\n"
            "float3 rvC = Bend.xyz * (0.5 * s);\n"
            "float thC = length(rvC);\n"
            "float4 qC = (thC < 1e-6) ? normalize(float4(0.5 * rvC, 1.0)) : float4(rvC * (sin(0.5 * thC) / thC), cos(0.5 * thC));\n"
            "float4 qT = float4(2.0 * qC.w * qC.xyz, 2.0 * qC.w * qC.w - 1.0);\n"
            "float3 tA = 2.0 * cross(qC.xyz, axial);\n"
            "float3 rotAxial = axial + qC.w * tA + cross(qC.xyz, tA);\n"
            "float3 tO = 2.0 * cross(qT.xyz, off);\n"
            "float3 rotOff = off + qT.w * tO + cross(qT.xyz, tO);\n"
            "float3 localDef = rotAxial + rotOff;\n"
            "float3 tB = 2.0 * cross(BaseQuat.xyz, localDef);\n"
            "float3 defPt = DefPivot.xyz + localDef + BaseQuat.w * tB + cross(BaseQuat.xyz, tB);\n"
            "float4 posedRot = float4(\n"
            "    BaseQuat.w * qT.x + BaseQuat.x * qT.w + BaseQuat.y * qT.z - BaseQuat.z * qT.y,\n"
            "    BaseQuat.w * qT.y - BaseQuat.x * qT.z + BaseQuat.y * qT.w + BaseQuat.z * qT.x,\n"
            "    BaseQuat.w * qT.z + BaseQuat.x * qT.y - BaseQuat.y * qT.x + BaseQuat.z * qT.w,\n"
            "    BaseQuat.w * qT.w - BaseQuat.x * qT.x - BaseQuat.y * qT.y - BaseQuat.z * qT.z);\n"
            "float4 totalRot = posedRot;\n"
            "// Exact GPU twig whip & 8-slot contact brush-flex matching wind.wgsl::flex_twig\n"
            "uint slotCount = min((uint)(TwigSlotCount + 0.5), 8u);\n"
            "if (slotCount > 0u || TwigDetailGate > 0.5) {\n"
            "    float4 TwigWhipCore = PoseTex.SampleLevel(PoseTexSampler, float2(LimbU, 5.5 / 10.0), 0);\n"
            "    if (slotCount > 0u || dot(TwigWhipCore.xyz, TwigWhipCore.xyz) > 0.0) {\n"
            "        float4 TwigReachRoot = PoseTex.SampleLevel(PoseTexSampler, float2(LimbU, 6.5 / 10.0), 0);\n"
            "        float limbLen = 1.0 / max(RestPivot.w, 1e-6);\n"
            "        float stands = clamp(proj, 0.0, limbLen);\n"
            "        float3 leverRest = rel - DirFlex.xyz * stands;\n"
            "        float far = length(leverRest);\n"
            "        float coreCm = TwigWhipCore.w;\n"
            "        float leverLen = far - coreCm;\n"
            "        float rootCm = TwigReachRoot.y;\n"
            "        float freeW = (rootCm > 0.0) ? saturate((stands - rootCm) / max(coreCm, 1e-4)) : 1.0;\n"
            "        if (leverLen > 0.0 && freeW > 0.0) {\n"
            "            float3 dirL = leverRest / far;\n"
            "            float3 tAlong = 2.0 * cross(posedRot.xyz, dirL);\n"
            "            float3 along = dirL + posedRot.w * tAlong + cross(posedRot.xyz, tAlong);\n"
            "            float3 lever = along * leverLen;\n"
            "            float3 foot = defPt - lever;\n"
            "            float reach = max(TwigReachRoot.x, leverLen);\n"
            "            float3 tWhip = 2.0 * cross(posedRot.xyz, TwigWhipCore.xyz);\n"
            "            float3 turn = TwigWhipCore.xyz + posedRot.w * tWhip + cross(posedRot.xyz, tWhip);\n"
            "            float invTexW = 1.0 / max(PoseTexWidth, 1.0);\n"
            "            float3 segU = along * reach;\n"
            "            float segA = dot(segU, segU);\n"
            "            float invSegA = (segA > 0.0) ? (1.0 / segA) : 0.0;\n"
            "            [loop] for (uint k = 0u; k < slotCount; ++k) {\n"
            "                float su = ((float)k + 0.5) * invTexW;\n"
            "                float4 slStart = PoseTex.SampleLevel(PoseTexSampler, float2(su, 7.5 / 10.0), 0);\n"
            "                if (slStart.w <= 0.0) { continue; }\n"
            "                float4 slSpan = PoseTex.SampleLevel(PoseTexSampler, float2(su, 8.5 / 10.0), 0);\n"
            "                float4 slFlex = PoseTex.SampleLevel(PoseTexSampler, float2(su, 9.5 / 10.0), 0);\n"
            "                float3 rSeg = foot - slStart.xyz;\n"
            "                float bSeg = dot(segU, slSpan.xyz);\n"
            "                float cSeg = dot(segU, rSeg);\n"
            "                float fSeg = dot(slSpan.xyz, rSeg);\n"
            "                float denom = segA - bSeg * bSeg * slSpan.w;\n"
            "                float ss = (denom > 1e-9) ? saturate((bSeg * fSeg * slSpan.w - cSeg) / denom) : 0.0;\n"
            "                float tt = (bSeg * ss + fSeg) * slSpan.w;\n"
            "                if (tt < 0.0) { tt = 0.0; ss = saturate(-cSeg * invSegA); }\n"
            "                else if (tt > 1.0) { tt = 1.0; ss = saturate((bSeg - cSeg) * invSegA); }\n"
            "                float3 gapV = rSeg + segU * ss - slSpan.xyz * tt;\n"
            "                float gapSq = dot(gapV, gapV);\n"
            "                float wSlot = 1.0 - (gapSq / slStart.w) / slStart.w;\n"
            "                if (wSlot > 0.0) {\n"
            "                    turn += cross(along, slFlex.xyz) * (wSlot * wSlot);\n"
            "                }\n"
            "            }\n"
            "            turn -= along * dot(turn, along);\n"
            "            float tAng = length(turn);\n"
            "            if (tAng > 1e-6) {\n"
            "                turn *= freeW * min(1.0, 0.6 / tAng);\n"
            "                float bendLen = 0.5 * reach;\n"
            "                float arcLen = min(leverLen, bendLen);\n"
            "                float3 here = turn * (arcLen / max(bendLen, 1e-4));\n"
            "                float halfA = 0.5 * length(here);\n"
            "                float chordF = (halfA > 1e-3) ? (sin(halfA) / halfA) : 1.0;\n"
            "                float3 rvH = 0.5 * here;\n"
            "                float thH = length(rvH);\n"
            "                float4 qHalf = (thH < 1e-5) ? normalize(float4(0.5 * rvH, 1.0)) : float4(rvH * (sin(0.5 * thH) / thH), cos(0.5 * thH));\n"
            "                float4 qFull = float4(2.0 * qHalf.w * qHalf.xyz, 2.0 * qHalf.w * qHalf.w - 1.0);\n"
            "                float3 tE1 = 2.0 * cross(qHalf.xyz, along);\n"
            "                float3 elbowDir = along + qHalf.w * tE1 + cross(qHalf.xyz, tE1);\n"
            "                float3 tE2 = 2.0 * cross(qFull.xyz, along);\n"
            "                float3 beyondDir = along + qFull.w * tE2 + cross(qFull.xyz, tE2);\n"
            "                float3 endPt = elbowDir * (arcLen * chordF) + beyondDir * (leverLen - arcLen);\n"
            "                defPt += (endPt - lever);\n"
            "                totalRot = normalize(float4(\n"
            "                    qFull.w * posedRot.x + qFull.x * posedRot.w + qFull.y * posedRot.z - qFull.z * posedRot.y,\n"
            "                    qFull.w * posedRot.y - qFull.x * posedRot.z + qFull.y * posedRot.w + qFull.z * posedRot.x,\n"
            "                    qFull.w * posedRot.z + qFull.x * posedRot.y - qFull.y * posedRot.x + qFull.z * posedRot.w,\n"
            "                    qFull.w * posedRot.w - qFull.x * posedRot.x - qFull.y * posedRot.y - qFull.z * posedRot.z));\n"
            "            }\n"
            "        }\n"
            "    }\n"
            "}\n"
        );
        WpoExpr->IncludeFilePaths.Add(TEXT("/Plugin/Telperion/Private/TelperionClearance.ush"));
        const FString SharedClearanceBlock(TEXT(
            "clearPt = TelperionClearPivot(clearPt, PoseTex, PoseTexSampler, PoseTexWidth, LiveCount);\n"));

        if (LeafPivotExpr)
        {
            auto* MeshLocalPos = AddExpr<UMaterialExpressionLocalPosition>(Mat);
            MeshLocalPos->LocalOrigin = ELocalPositionOrigin::Instance;
            MeshLocalPos->IncludedOffsets = EPositionIncludedOffsets::ExcludeOffsets;
            auto* LeafVertNrmWS = AddExpr<UMaterialExpressionVertexNormalWS>(Mat);
            WpoExpr->IncludeFilePaths.Add(CanonicalMaterialMathUsh);
            WpoExpr->IncludeFilePaths.Add(StalkUsh);
            WpoExpr->Code =
                FString(TEXT(
                    "OutExpandedMeshLocalPos = MeshLocalPos;\n"
                    "OutPosedNormalWS = normalize(LeafVertNormalWS);\n"
                    "float TwigDetailGate = (TreeDistCm < 1250.0) ? 1.0 : 0.0;\n"
                    "float fold = SeasonLeafParams.z;\n"
                    "float3 bladeOff = LocalPos - LeafPivot;\n"
                    "float3 anchor = float3(0.0, 0.0, 0.0);\n"
                    "if (fold > 0.0001 && IsFlowerOrgan < 0.5 && GrowthCohort >= -0.001) {\n"
                    "    LeafPivot += GrowthDelta * (GrowthCohort > 0.001 ? TelperionShootFold(fold) : smoothstep(0.0, 1.0, fold));\n"
                    "}\n"
                    "float3 rel = LeafPivot - RestPivot.xyz;\n"
                    "float proj = dot(rel, DirFlex.xyz);\n"
                    "float s = saturate((DirFlex.w < 0.0 ? LeafPivot.z : proj) * RestPivot.w);\n"))
                + SharedTwigBlock
                + FString(TEXT(
                    "float3 defPivot = defPt;\n"
                    "// Zero-rebuild GPU seasonal phenology + single-pass blade pose (shared with BasePass interpolators)\n"
                    "if (IsFlowerOrgan < 0.5) {\n"))
                + LeafShedHlsl
                + FString(TEXT(
                    "    float keepRamp = (SeasonLeafParams.y >= 0.999) ? 1.0 : smoothstep(0.0, 0.05, SeasonLeafParams.y - saturate(LeafInstRand));\n"
                    "    float seasonScale = SeasonLeafParams.x * keepRamp * TelperionGrowthScale(GrowthCohort, fold);\n"
                    "    if (shed || seasonScale <= 0.001) {\n"
                    "        return mul(defPivot - LocalPos, GetLocalToWorld3x3(Parameters));\n"
                    "    }\n"
                    "    if (TreeDistCm < 1250.0) {\n"
                    "        uint instId = (uint)(saturate(LeafInstRand) * 16777215.0);\n"
                    "        float4 frame = float4(FrameXY, FrameZW);\n"
                    "        float4 pivot = float4(PivotXY, PivotZW);\n"
                    "        float chir = leaf_chirality(vary_ch(instId, 5u).x, LeafExtra.z);\n"
                    "        float3 pT = float3(-MeshLocalPos.y, MeshLocalPos.z, MeshLocalPos.x) * 0.01;\n"
                    "        float3 expT = pT;\n"
                    "        float3 posT = pT;\n"
                    "        float3x3 instToWorld = DFToFloat3x3(GetInstanceToWorldDF(Parameters));\n"
                    "        float3 nInst = normalize(mul(instToWorld, LeafVertNormalWS));\n"
                    "        float3 nT = normalize(float3(-nInst.y, nInst.z, nInst.x));\n"
                    "        if (LeafUV0.x > 0.0) {\n"
                    "            float2 seedShape = blade_seed(frame, pivot, vary_ch(instId, 0u), 0u);\n"
                    "            float fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, tint);\n"
                    "            expT += leaf_offset(frame, nT, LeafUV0.x, seedShape, LeafExtra.z);\n"
                    "            float3 curl = leaf_surface_curl(LeafUV0, seedShape, LeafOpticsParams.x, LeafExtra.z, length(frame.xyz), fold, float2(leaf_half_width(frame, LeafUV0.y), 0.0));\n"
                    "            if (frame.w < 1024.0) {\n"
                    "                float3 upInst = normalize(mul(instToWorld, float3(0.0, 0.0, 1.0)));\n"
                    "                float3 sprayUp = float3(-upInst.y, upInst.z, upInst.x);\n"
                    "                float4 q = leaf_blade_pose(frame, blade_seed(frame, pivot, vary_ch(instId, 1u), 1u), blade_seed(frame, pivot, vary_ch(instId, 2u), 2u), Sky, LeafOpticsParams.x, LeafExtra.z, LeafPoseParams.x, LeafPoseParams.y, sprayUp, chir);\n"
                    "                expT = pivot.xyz + leaf_qrot(q, expT - pivot.xyz);\n"
                    "                nT = leaf_qrot(q, nT);\n"
                    "            }\n"
                    "            posT = expT + nT * curl.x;\n"
                    "        }\n"
                    "        expT.x *= chir;\n"
                    "        posT.x *= chir;\n"
                    "        nT.x *= chir;\n"
                    "        OutExpandedMeshLocalPos = float3(expT.z, -expT.x, expT.y) * 100.0;\n"
                    "        OutPosedNormalWS = normalize(mul(float3(nT.z, -nT.x, nT.y), instToWorld));\n"
                    "        if (abs(seasonScale - 1.0) > 0.001) {\n"
                    "            posT *= seasonScale;\n"
                    "        }\n"
                    "        float3 dT = posT - pT;\n"
                    "        float3 worldDelta = mul(float3(dT.z, -dT.x, dT.y) * 100.0, instToWorld);\n"
                    "        bladeOff += mul(worldDelta, DFToFloat3x3(GetWorldToLocalDF(Parameters)));\n"
                    "    } else if (abs(seasonScale - 1.0) > 0.001) {\n"
                    "        bladeOff *= seasonScale;\n"
                    "    }\n"
                    "} else {\n"))
                + FlowerOpenHlsl
                + FlowerPoseHlsl
                + FString(TEXT(
                    "}\n"
                    "bladeOff -= anchor;\n"
                    "float3 tL = 2.0 * cross(totalRot.xyz, bladeOff);\n"
                    "float3 rL = bladeOff + totalRot.w * tL + cross(totalRot.xyz, tL);\n"
                    "float3 clearPt = defPivot;\n"))
                + SharedClearanceBlock
                + FString(TEXT(
                    "if (dot(anchor, anchor) > 0.0) {\n"
                    "    clearPt += anchor + 2.0 * cross(totalRot.xyz, cross(totalRot.xyz, anchor) + totalRot.w * anchor);\n"))
                + SharedClearanceBlock
                + FString(TEXT(
                    "}\n"
                    "return mul(clearPt + rL - LocalPos, GetLocalToWorld3x3(Parameters));"));
            WpoExpr->AdditionalOutputs.Reset();
            {
                FCustomOutput OutExp;
                OutExp.OutputName = TEXT("OutExpandedMeshLocalPos");
                OutExp.OutputType = CMOT_Float3;
                WpoExpr->AdditionalOutputs.Add(OutExp);

                FCustomOutput OutPN;
                OutPN.OutputName = TEXT("OutPosedNormalWS");
                OutPN.OutputType = CMOT_Float3;
                WpoExpr->AdditionalOutputs.Add(OutPN);
            }
            WpoExpr->RebuildOutputs();
            AddCustomIn(WpoExpr, TEXT("LocalPos"), LocalPos, 0);
            AddCustomIn(WpoExpr, TEXT("MeshLocalPos"), MeshLocalPos, 0);
            AddCustomIn(WpoExpr, TEXT("GrowthCohort"), GrowthCohort, 0);
            AddCustomIn(WpoExpr, TEXT("GrowthDelta"), GrowthDelta, 0);
            AddCustomIn(WpoExpr, TEXT("LeafPivot"), LeafPivotExpr, 0);
            AddCustomIn(WpoExpr, TEXT("LeafVertNormalWS"), LeafVertNrmWS, 0);
            auto* FrameXY = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
            auto* FrameZW = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
            auto* PivotXY = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
            auto* PivotZW = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
            FrameXY->CoordinateIndex = 1;
            FrameZW->CoordinateIndex = 2;
            PivotXY->CoordinateIndex = 3;
            PivotZW->CoordinateIndex = 4;
            AddCustomIn(WpoExpr, TEXT("FrameXY"), FrameXY, 0);
            AddCustomIn(WpoExpr, TEXT("FrameZW"), FrameZW, 0);
            AddCustomIn(WpoExpr, TEXT("PivotXY"), PivotXY, 0);
            AddCustomIn(WpoExpr, TEXT("PivotZW"), PivotZW, 0);
            AddCustomIn(WpoExpr, TEXT("LeafUV0"), LeafUV0Expr, 0);
            AddCustomIn(WpoExpr, TEXT("LeafInstRand"), LeafInstRandExpr, 0);
            AddCustomIn(WpoExpr, TEXT("LeafOpticsParams"), LeafOpticsParamsExpr, 5);
            AddCustomIn(WpoExpr, TEXT("Phase"), PhaseExpr, 5);
            AddCustomIn(WpoExpr, TEXT("AxisSeed"), SeedExpr, 0);
            AddCustomIn(WpoExpr, TEXT("Sky"), SkyExpr, 0);
            AddCustomIn(WpoExpr, TEXT("LeafExtra"), LeafExtraExpr, 5);
            AddCustomIn(WpoExpr, TEXT("LeafPoseParams"), LeafPoseParamsExpr, 5);
            AddCustomIn(WpoExpr, TEXT("IsFlowerOrgan"), LeafIsFlowerExpr, 0);
            AddCustomIn(WpoExpr, TEXT("SeasonLeafParams"), SeasonLeafParamsExpr, 5);
            AddCustomIn(WpoExpr, TEXT("SeasonFlowerParams"), SeasonFlowerParamsExpr, 5);
            AddCustomIn(WpoExpr, TEXT("TreeDistCm"), TreeDistCmExpr, 0);
            AddCustomIn(WpoExpr, TEXT("StalkShare"), GrowthCohort, 0);
            AddCustomIn(WpoExpr, TEXT("StalkSeat"), GrowthDelta, 0);
            AddCustomIn(WpoExpr, TEXT("FlowerStalkParams"),
                AddVecParam(Mat, TEXT("FlowerStalkParams"), FLinearColor(0.0f, 0.0f, 0.0f, 0.0f)), 5);
            auto* CamRelNoOff = AddExpr<UMaterialExpressionWorldPosition>(Mat);
            CamRelNoOff->WorldPositionShaderOffset = WPT_CameraRelativeNoOffsets;
            AddCustomIn(WpoExpr, TEXT("CamRelPosNoOff"), CamRelNoOff, 0);
        }
        else if (WoodUV2Expr)
        {
            auto* CamRelNoOff = AddExpr<UMaterialExpressionWorldPosition>(Mat);
            CamRelNoOff->WorldPositionShaderOffset = WPT_CameraRelativeNoOffsets;

            auto* UV5 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
            UV5->CoordinateIndex = 5;
            auto* UV6 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
            UV6->CoordinateIndex = 6;
            AddCustomIn(WpoExpr, TEXT("UV5"), UV5, 0);
            AddCustomIn(WpoExpr, TEXT("UV6"), UV6, 0);
            AddCustomIn(WpoExpr, TEXT("BarkGrowthFold"), AddScalarParam(Mat, TEXT("BarkGrowthFold"), 0.0f), 0);
            WpoExpr->Code =
                FString(TEXT(
                    "float3 rest = LocalPos;\n"
                    "if (BarkGrowthFold > 0.0001) LocalPos += float3(UV5.y, UV6.xy) * TelperionShootFold(BarkGrowthFold);\n"
                    "float TwigDetailGate = (length(CamRelPosNoOff) < 1250.0 && UV2.x < 0.035) ? 1.0 : 0.0;\n"
                    "float3 rel = LocalPos - RestPivot.xyz;\n"
                    "float proj = dot(rel, DirFlex.xyz);\n"
                    "float s = saturate((DirFlex.w < 0.0 ? LocalPos.z : proj) * RestPivot.w);\n"))
                + SharedTwigBlock
                + FString(TEXT("float3 clearPt = defPt;\n"))
                + SharedClearanceBlock
                + FString(TEXT(
                    "float3 defPos = clearPt;\n"
                    "if (Bend.w > 0.0 && LocalPos.z < Bend.w) {\n"
                    "    defPos = lerp(LocalPos, defPos, smoothstep(0.0, Bend.w, LocalPos.z));\n"
                    "}\n"
                    "return mul(defPos - rest, GetLocalToWorld3x3(Parameters));"));
            AddCustomIn(WpoExpr, TEXT("LocalPos"), LocalPos, 0);
            AddCustomIn(WpoExpr, TEXT("CamRelPosNoOff"), CamRelNoOff, 0);
            AddCustomIn(WpoExpr, TEXT("UV2"), WoodUV2Expr, 0);
        }
        else
        {
            WpoExpr->Code =
                FString(TEXT(
                    "float TwigDetailGate = 1.0;\n"
                    "float3 rel = LocalPos - RestPivot.xyz;\n"
                    "float proj = dot(rel, DirFlex.xyz);\n"
                    "float s = saturate((DirFlex.w < 0.0 ? LocalPos.z : proj) * RestPivot.w);\n"))
                + SharedTwigBlock
                + FString(TEXT("float3 clearPt = defPt;\n"))
                + SharedClearanceBlock
                + FString(TEXT(
                    "float3 defPos = clearPt;\n"
                    "if (Bend.w > 0.0 && LocalPos.z < Bend.w) {\n"
                    "    defPos = lerp(LocalPos, defPos, smoothstep(0.0, Bend.w, LocalPos.z));\n"
                    "}\n"
                    "return mul(defPos - LocalPos, GetLocalToWorld3x3(Parameters));"));
            AddCustomIn(WpoExpr, TEXT("LocalPos"), LocalPos, 0);
        }

        // Output index 5 on UMaterialExpressionTextureSample is RGBA (float4).
        AddCustomIn(WpoExpr, TEXT("RestPivot"), SampleRest, 5);
        AddCustomIn(WpoExpr, TEXT("DefPivot"), SampleDef, 5);
        AddCustomIn(WpoExpr, TEXT("BaseQuat"), SampleBaseQ, 5);
        AddCustomIn(WpoExpr, TEXT("DirFlex"), SampleDir, 5);
        AddCustomIn(WpoExpr, TEXT("Bend"), SampleBend, 5);
        AddCustomIn(WpoExpr, TEXT("LimbU"), UExpr, 0);
        AddCustomIn(WpoExpr, TEXT("PoseTex"), TexParam, 0);
        AddCustomIn(WpoExpr, TEXT("PoseTexWidth"), WidthParam, 0);
        AddCustomIn(WpoExpr, TEXT("LiveCount"), LiveCountParam, 0);
        AddCustomIn(WpoExpr, TEXT("TwigSlotCount"), TwigSlotCountParam, 0);
        return WpoExpr;
    }
#endif // WITH_EDITOR
}

#if WITH_EDITOR
void FTelperionDefaultMaterials::PopulateDefaultBarkMaterial(
    UMaterial* Mat,
    UTexture2D* IdentityPoseTex
)
{
    if (!Mat || !IdentityPoseTex)
    {
        return;
    }

    Mat->MaterialDomain = MD_Surface;
    Mat->BlendMode = BLEND_Opaque;
    Mat->SetShadingModel(MSM_DefaultLit);
    Mat->TwoSided = false;
    // Allow component bEvaluateWorldPositionOffset and WorldPositionOffsetDisableDistance to gate WPO.
    Mat->bAlwaysEvaluateWorldPositionOffset = false;

    // Wood UVs:
    //   UV0 = (along_m, angle_turn), both from where the tree's seed starts its bark
    //   UV1 = (bark maturation, LimbId + 0.2 * share of the bark's relief the mesh carries)
    //   UV2 = (radius_m, volumetric_sky_visibility)
    //   UV3 = (parent_along_m * share, parent_radius_m * share) for welded root/branch collars
    //   UV4 = (cos(parent_angle) * share, sin(parent_angle) * share) — periodic wrap-safe circle
    //   UV5 = (parent_share, collapse.x), UV6 = collapse.yz (cm)
    auto* UV0 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV0->CoordinateIndex = 0;

    auto* UV1 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV1->CoordinateIndex = 1;

    auto* UV2 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV2->CoordinateIndex = 2;

    auto* UV3 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV3->CoordinateIndex = 3;

    auto* UV4 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV4->CoordinateIndex = 4;

    auto* UV5 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV5->CoordinateIndex = 5;

    auto* LimbIdMask = AddExpr<UMaterialExpressionComponentMask>(Mat);
    LimbIdMask->R = false;
    LimbIdMask->G = true;
    LimbIdMask->B = false;
    LimbIdMask->A = false;
    LimbIdMask->Input.Connect(0, UV1);

    auto* VertColor = AddExpr<UMaterialExpressionVertexColor>(Mat);
    auto* VertNormalWS = AddExpr<UMaterialExpressionVertexNormalWS>(Mat);
    auto* LocalPos = AddExpr<UMaterialExpressionLocalPosition>(Mat);
    LocalPos->LocalOrigin = ELocalPositionOrigin::Primitive;
    LocalPos->IncludedOffsets = EPositionIncludedOffsets::ExcludeOffsets;

    auto* CamRelPos = AddExpr<UMaterialExpressionWorldPosition>(Mat);
    CamRelPos->WorldPositionShaderOffset = WPT_CameraRelative;
    auto* ViewDirWS = AddExpr<UMaterialExpressionCameraVectorWS>(Mat);
    auto* SunDirWS = AddExpr<UMaterialExpressionAtmosphericLightVector>(Mat);

    // Reuse the existing float32 identity limb-pose LUT as the linear compile-time texture
    // placeholder (zero static bitmap textures). Runtime trees always bind hash-cached 1024^2
    // CPU-synthesized Path B atlases from libtelperion_ffi.
    auto* BarkAtlasAParam = AddLinearTexParam(Mat, TEXT("BarkAtlasA"), IdentityPoseTex);
    auto* BarkAtlasBParam = AddLinearTexParam(Mat, TEXT("BarkAtlasB"), IdentityPoseTex);

    // Packed continuous Path B bark parameter vectors matching TelperionUnifiedMaterialParams.
    auto* BarkReliefParams = AddVecParam(Mat, TEXT("BarkReliefParams"), FLinearColor(0.032f, 0.45f, 0.92f, 0.60f));
    auto* BarkMaturityParams = AddVecParam(Mat, TEXT("BarkMaturityParams"), FLinearColor(0.0f, 0.05f, 0.0f, 1.0f));
    auto* BarkMicroParams = AddVecParam(Mat, TEXT("BarkMicroParams"), FLinearColor(0.008f, 0.25f, 0.18f, 0.20f));
    auto* BarkFinishParams = AddVecParam(Mat, TEXT("BarkFinishParams"), FLinearColor(0.86f, 0.18f, 0.35f, 0.50f));
    auto* BarkSkinParams = AddVecParam(Mat, TEXT("BarkSkinParams"), FLinearColor(0.04f, 0.0f, 0.0f, 0.16f));
    auto* BarkLichenColor = AddVecParam(Mat, TEXT("BarkLichenColor"), FLinearColor(0.26f, 0.29f, 0.23f, 1.0f));
    auto* BarkFissureTint = AddVecParam(Mat, TEXT("BarkFissureTint"), FLinearColor(-0.08f, -0.07f, -0.05f, 0.25f));
    auto* BarkCrestTint = AddVecParam(Mat, TEXT("BarkCrestTint"), FLinearColor(0.06f, 0.05f, 0.04f, 0.20f));
    auto* BarkWeatheringTint = AddVecParam(Mat, TEXT("BarkWeatheringTint"), FLinearColor(0.04f, 0.04f, 0.035f, 0.15f));
    auto* BarkOrientationTint = AddVecParam(Mat, TEXT("BarkOrientationTint"), FLinearColor(-0.02f, 0.02f, -0.02f, 0.08f));
    auto* PeelFresh = AddVecParam(Mat, TEXT("PeelFresh"), FLinearColor::Transparent);
    auto* PeelEarly = AddVecParam(Mat, TEXT("PeelEarly"), FLinearColor::Transparent);
    auto* PeelLate = AddVecParam(Mat, TEXT("PeelLate"), FLinearColor::Transparent);
    auto* PeelZones = AddVecParam(Mat, TEXT("PeelZones"), FLinearColor(0.0f, 3.44f, 0.0f, 0.0f));
    auto* BarkInnerPeriderm = AddVecParam(Mat, TEXT("BarkInnerPeriderm"), FLinearColor::Transparent);
    auto* BarkMossStrength = AddScalarParam(Mat, TEXT("BarkMossStrength"), 0.5f);
    auto* BarkGraphVersion = AddScalarParam(Mat, MaterialGraphVersionParamName, CurrentPathBBarkMaterialGraphVersion);

    // Unified Path B Bark PBR shader consuming canonical WGSL->HLSL math from TelperionMaterialMath.ush
    // and runtime-synthesized 1024^2 4-pass fracture bark atlases (zero static bitmaps, zero species switches).
    auto* BarkPbr = AddExpr<UMaterialExpressionCustom>(Mat);
    BarkPbr->Description = TEXT("TelperionUnifiedPathBBarkPBR");
    BarkPbr->OutputType = CMOT_Float3;
    BarkPbr->IncludeFilePaths.Add(CanonicalMaterialMathUsh);
    BarkPbr->Code = TEXT(
        "float alongM = UV0.x;\n"
        "float angleRad = UV0.y * 6.2831855;\n"
        "float2 circle = float2(cos(angleRad), sin(angleRad));\n"
        "float radiusM = max(UV2.x, 0.002);\n"
        "float skyVis = saturate(UV2.y);\n"
        "float aboveM = max(LocalPos.z * 0.01, 0.0);\n"
        "float barkAge = bark_age_eval(radiusM, aboveM, BarkMaturityParams.x, BarkMaturityParams.y, BarkMaturityParams.z, BarkMaturityParams.w);\n"
        "\n"
        "float ridgeM = BarkReliefParams.x;\n"
        "float2 tileM = bark_tile_size(ridgeM, PeelZones.y);\n"
        "float furrow = (BarkMaturityParams.x > 0.0 || BarkMaturityParams.z > 0.0) ? lerp(BarkReliefParams.y, BarkReliefParams.z, barkAge) : BarkReliefParams.y;\n"
        "float depthStrength = BarkReliefParams.w;\n"
        "float grainScale = BarkMicroParams.x;\n"
        "float grainStrength = BarkMicroParams.y;\n"
        "float mottleScale = max(BarkMicroParams.z, 0.0001);\n"
        "float mottleStrength = BarkMicroParams.w;\n"
        "float baseRough = BarkFinishParams.x;\n"
        "float roughDetail = BarkFinishParams.y;\n"
        "float cavityStrength = BarkFinishParams.z;\n"
        "float skyOccStrength = BarkFinishParams.w;\n"
        "float f0 = BarkSkinParams.x;\n"
        "float lenticels = saturate(BarkSkinParams.y);\n"
        "float peelCurl = saturate(BarkSkinParams.z);\n"
        "float lichenStrength = saturate(BarkSkinParams.w);\n"
        "float dirOcclusion = saturate(BarkLichenColor.w);\n"
        "float papery = saturate(lenticels + peelCurl);\n"
        "\n"
        "// Dual-chart seam-free projection with canonical branch-collar flow swirl.\n"
        "float ridgeFlow = bark_relief(radiusM, ridgeM) * smoothstep(0.012, 0.032, ridgeM) * (1.0 - smoothstep(0.08, 0.35, papery));\n"
        "float4 uv0 = bark_coords_collar(circle, alongM, radiusM, tileM, ridgeFlow);\n"
        "float4 dux = ddx(uv0);\n"
        "float4 duy = ddy(uv0);\n"
        "float3 worldM = CamRelPos * 0.01;\n"
        "float3 dx = ddx(worldM);\n"
        "float3 dy = ddy(worldM);\n"
        "float2 arc = circle * radiusM;\n"
        "float2 footprint = float2(length(ddx(arc)) + length(ddy(arc)), fwidth(alongM));\n"
        "float pixelM = max(length(dx), length(dy));\n"
        "float distM = length(worldM);\n"
        "float3 nWS = normalize(VertNormalWS);\n"
        "float3 viewWS = normalize(ViewDirWS);\n"
        "float3 sunDir = (dot(SunDirWS, SunDirWS) > 0.01) ? normalize(SunDirWS) : normalize(float3(0.45, 0.52, 0.72));\n"
        "float facing = dot(viewWS, nWS);\n"
        "float sunCos = dot(nWS, sunDir);\n"
        "float blend = bark_blend(circle);\n"
        "\n"
        "// One relief: the mesh carries the share UV1.y holds past its whole limb, the traced\n"
        "// ray the rest, and the furrows shade themselves whichever carries them.\n"
        "float meshShare = saturate(5.0 * (UV1.y - floor(UV1.y + 0.5)));\n"
        "float paperyGate = 1.0 - smoothstep(0.08, 0.35, papery);\n"
        "float pomDepthM = bark_relief_metres(radiusM, ridgeM, furrow, depthStrength);\n"
        "float furrowed = bark_furrowed(furrow * paperyGate);\n"
        "float pomFade = (1.0 - meshShare) * bark_pom_fade(distM, pomDepthM, pixelM, radiusM, ridgeM, facing, furrowed);\n"
        "float shadeFade = lerp(pomFade, bark_pass(pixelM / max(0.84 * ridgeM, 0.0001)), meshShare);\n"
        "float4 hitUV = uv0;\n"
        "float horizonShade = 1.0;\n"
        "if (pomDepthM * max(pomFade, shadeFade) > 0.0001) {\n"
        "    float3 rx = cross(dy, nWS);\n"
        "    float3 ry = cross(nWS, dx);\n"
        "    float det = dot(dx, rx);\n"
        "    float invDet = (det >= 0.0 ? 1.0 : -1.0) / max(abs(det), 1e-10);\n"
        "    float2 stepV = float2(dot(viewWS, rx), dot(viewWS, ry)) * (invDet * pomDepthM / max(facing, 0.38));\n"
        "    float4 ray = (dux * stepV.x + duy * stepV.y) * pomFade;\n"
        "    float closePom = 1.0 - smoothstep(2.8, 4.5, distM);\n"
        "    float farLod = log2(max(max(1.0, pomDepthM / 0.006), 4.0 * distM));\n"
        "    float nearLod = log2(max(1.0, 2.0 * distM));\n"
        "    float lod = lerp(farLod, nearLod, closePom);\n"
        "    float nearSteps = lerp(8.0, 12.0, smoothstep(0.012, 0.042, pomDepthM));\n"
        "    float pomSteps = lerp(4.0, nearSteps, closePom);\n"
        "    float stride = 1.0 / pomSteps;\n"
        "    float crest = 127.0 / 255.0;\n"
        "    float4 startUV = bark_lay(uv0 + crest * ray);\n"
        "    float h0 = 0.0;\n"
        "    if (blend < 1.0) { h0 = BarkAtlasA.SampleLevel(BarkAtlasASampler, startUV.xy, lod).z; }\n"
        "    if (blend > 0.0) { h0 = lerp(h0, BarkAtlasA.SampleLevel(BarkAtlasASampler, startUV.zw, lod).z, blend); }\n"
        "    float gap = crest - (h0 - 128.0 / 255.0);\n"
        "    float travel = (pomFade > 0.0) ? 0.0 : gap;\n"
        "    [loop] for (int i = 1; i <= 12 && travel < 1.0 && pomFade > 0.0; ++i) {\n"
        "        float nextT = min(1.0, (float)i * stride);\n"
        "        float4 qUV = bark_lay(uv0 + (crest - nextT) * ray);\n"
        "        float hq = 0.0;\n"
        "        if (blend < 1.0) { hq = BarkAtlasA.SampleLevel(BarkAtlasASampler, qUV.xy, lod).z; }\n"
        "        if (blend > 0.0) { hq = lerp(hq, BarkAtlasA.SampleLevel(BarkAtlasASampler, qUV.zw, lod).z, blend); }\n"
        "        float residual = crest - nextT - (hq - 128.0 / 255.0);\n"
        "        if (residual <= 0.0) {\n"
        "            travel = bark_pom_refine(gap, residual, travel, nextT);\n"
        "            break;\n"
        "        }\n"
        "        gap = residual;\n"
        "        travel = nextT;\n"
        "    }\n"
        "    float offset = travel - crest;\n"
        "    hitUV = uv0 - offset * ray;\n"
        "    if (sunCos > 0.0 && dirOcclusion > 0.0) {\n"
        "        float2 east = float2(dot(sunDir, rx), dot(sunDir, ry)) * (invDet * pomDepthM);\n"
        "        float4 lightRay = dux * east.x + duy * east.y;\n"
        "        float curH = crest - travel;\n"
        "        float hor = 0.0;\n"
        "        [unroll] for (int k = 1; k <= 3; ++k) {\n"
        "            float reach = 0.075 * (float)(k * k);\n"
        "            float4 lUV = bark_lay(hitUV + reach * lightRay);\n"
        "            float bh = 0.0;\n"
        "            if (blend < 1.0) { bh = BarkAtlasA.SampleLevel(BarkAtlasASampler, lUV.xy, lod).z; }\n"
        "            if (blend > 0.0) { bh = lerp(bh, BarkAtlasA.SampleLevel(BarkAtlasASampler, lUV.zw, lod).z, blend); }\n"
        "            hor = max(hor, bark_horizon_step(bh - 128.0 / 255.0, curH, reach, sunCos));\n"
        "        }\n"
        "        horizonShade = bark_horizon_shade(dirOcclusion, shadeFade, sunCos, hor);\n"
        "    }\n"
        "}\n"
        "\n"
        "// Dual-chart filtered atlas sample (with explicit gradients).\n"
        "float4 atUV = bark_lay(hitUV);\n"
        "float4 atX = bark_lay(dux);\n"
        "float4 atY = bark_lay(duy);\n"
        "float4 sampA = (float4)0;\n"
        "float4 sampB = (float4)0;\n"
        "float4 detail = (float4)0;\n"
        "if (blend < 1.0) {\n"
        "    sampA = BarkAtlasA.SampleGrad(BarkAtlasASampler, atUV.xy, atX.xy, atY.xy);\n"
        "    detail = BarkAtlasB.SampleGrad(BarkAtlasBSampler, atUV.xy, atX.xy, atY.xy);\n"
        "}\n"
        "if (blend > 0.0) {\n"
        "    sampB = BarkAtlasA.SampleGrad(BarkAtlasASampler, atUV.zw, atX.zw, atY.zw);\n"
        "    detail = lerp(detail, BarkAtlasB.SampleGrad(BarkAtlasBSampler, atUV.zw, atX.zw, atY.zw), blend);\n"
        "}\n"
        "float centre = 128.0 / 255.0;\n"
        "float4 packed = lerp(sampA, sampB, blend);\n"
        "float skin = smoothstep(0.004, 0.013, radiusM);\n"
        "float relief = skin * bark_relief(radiusM, ridgeM);\n"
        "// Wood thinner than one ridge has not split yet (bark.wgsl, bark_surface).\n"
        "float split = lerp(0.15, 1.0, smoothstep(1.0, 2.5, radiusM / max(ridgeM, 0.0001)));\n"
        "// Where it lies on its bearer it shows the bearer's bark, open as that is.\n"
        "float bearerM = UV3.y / max(saturate(UV5.x), 1e-4);\n"
        "split = lerp(split, lerp(0.15, 1.0, smoothstep(1.0, 2.5, bearerM / max(ridgeM, 0.0001))), saturate(UV5.x));\n"
        "float shallow = skin * split * (0.32 + 0.24 * smoothstep(0.01, 0.05, radiusM));\n"
        "float ridged = smoothstep(0.0, 0.002, ridgeM);\n"
        "float strength = bark_macro_slope_strength(ridgeM, furrow);\n"
        "float viewFacing = abs(facing);\n"
        "float grazingN = lerp(0.18, 1.0, smoothstep(0.10, 0.58, viewFacing));\n"
        "float grazingH = lerp(0.32, 1.0, smoothstep(0.10, 0.54, viewFacing));\n"
        "float slope = max(relief, shallow) * lerp(0.32, strength, ridged);\n"
        "\n"
        "// Atlas tangent normal: xy.x = circumferential (UE TangentY), xy.y = axial (UE TangentX).\n"
        "float2 xy = float2(lerp(-circle.y * (sampA.x - centre), circle.x * (sampB.x - centre), blend), packed.y - centre) * (255.0 / 127.0);\n"
        "float parentShare = saturate(UV5.x);\n"
        "[branch] if (parentShare > 0.001) {\n"
        "    float invShare = 1.0 / max(parentShare, 1e-4);\n"
        "    float pAlong = UV3.x * invShare;\n"
        "    float pRadiusM = max(UV3.y * invShare, 0.002);\n"
        "    float pCircleLen = length(UV4);\n"
        "    float2 pCircle = (pCircleLen > 1e-4) ? (UV4 / pCircleLen) : float2(1.0, 0.0);\n"
        "    float pFlow = bark_relief(pRadiusM, ridgeM) * smoothstep(0.012, 0.032, ridgeM) * (1.0 - smoothstep(0.08, 0.35, papery));\n"
        "    float4 pUv = bark_lay(bark_coords_collar(pCircle, pAlong, pRadiusM, tileM, pFlow));\n"
        "    float pBlend = bark_blend(pCircle);\n"
        "    float pLod = clamp(log2(max(1.0, 2.5 * distM)), 0.0, 6.0);\n"
        "    float4 pSampA = (float4)0;\n"
        "    float4 pSampB = (float4)0;\n"
        "    float4 pDetail = (float4)0;\n"
        "    if (pBlend < 1.0) {\n"
        "        pSampA = BarkAtlasA.SampleLevel(BarkAtlasASampler, pUv.xy, pLod);\n"
        "        pDetail = BarkAtlasB.SampleLevel(BarkAtlasBSampler, pUv.xy, pLod);\n"
        "    }\n"
        "    if (pBlend > 0.0) {\n"
        "        pSampB = BarkAtlasA.SampleLevel(BarkAtlasASampler, pUv.zw, pLod);\n"
        "        pDetail = lerp(pDetail, BarkAtlasB.SampleLevel(BarkAtlasBSampler, pUv.zw, pLod), pBlend);\n"
        "    }\n"
        "    float4 pPacked = lerp(pSampA, pSampB, pBlend);\n"
        "    float2 pXy = float2(lerp(-pCircle.y * (pSampA.x - centre), pCircle.x * (pSampB.x - centre), pBlend), pPacked.y - centre) * (255.0 / 127.0);\n"
        "    packed = lerp(packed, pPacked, parentShare);\n"
        "    detail = lerp(detail, pDetail, parentShare);\n"
        "    xy = lerp(xy, pXy, parentShare);\n"
        "}\n"
        "float zN = sqrt(max(0.02, 1.0 - dot(xy, xy)));\n"
        "float tsScale = slope * grazingN * 1.10;\n"
        "float3 tsNormal = normalize(float3(xy.y * tsScale, xy.x * tsScale, zN));\n"
        "\n"
        "// Canonical fwidth-clamped cork grain & close-up 3-octave bark_micro_fibre.\n"
        "float4 uvWidth = abs(dux) + abs(duy);\n"
        "float cell = max(1.15 * grainScale, 1e-5);\n"
        "float micro = grainStrength * skin * smoothstep(0.0, 0.001, grainScale) * bark_pass(pixelM / cell);\n"
        "if (micro > 0.0) {\n"
        "    float3 fibre = (float3)0;\n"
        "    if (blend < 1.0) { fibre = cork(hitUV.xy, cell, uvWidth.xy, tileM) * float3(1.0, -circle.y, 1.0); }\n"
        "    if (blend > 0.0) { fibre = lerp(fibre, cork(hitUV.zw, cell, uvWidth.zw, tileM) * float3(1.0, circle.x, 1.0), blend); }\n"
        "    fibre *= micro;\n"
        "    detail.z += 0.28 * fibre.x;\n"
        "    tsNormal = normalize(tsNormal - 0.24 * float3(fibre.z, fibre.y, 0.0));\n"
        "}\n"
        "float closeMicro = (1.0 - smoothstep(1.4, 2.35, distM)) * (1.0 - smoothstep(0.0007, 0.0016, pixelM)) * smoothstep(0.18, 0.55, viewFacing) * skin;\n"
        "if (closeMicro > 0.0) {\n"
        "    float3 mf = (float3)0;\n"
        "    if (blend < 1.0) { mf = bark_micro_fibre(hitUV.xy, uvWidth.xy, pixelM, ridged, papery, tileM) * float3(1.0, -circle.y, 1.0); }\n"
        "    if (blend > 0.0) { mf = lerp(mf, bark_micro_fibre(hitUV.zw, uvWidth.zw, pixelM, ridged, papery, tileM) * float3(1.0, circle.x, 1.0), blend); }\n"
        "    float ridgeTier = smoothstep(0.004, 0.020, ridgeM);\n"
        "    float amp = closeMicro * lerp(0.24, 0.56, relief) * lerp(0.32, 1.0, ridgeTier) * (1.0 - 0.44 * papery);\n"
        "    detail.z += 0.42 * amp * mf.x;\n"
        "    detail.w += lerp(0.26, 0.64, ridgeTier) * amp * mf.x;\n"
        "    tsNormal = normalize(tsNormal - (0.86 * amp) * float3(mf.z, mf.y, 0.0));\n"
        "}\n"
        "float3 exposed = VertexColor.rgb;\n"
        "float2 pigmentDetail = 2.0 * skin * (detail.zw - centre);\n"
        "float detailZ = pigmentDetail.x;\n"
        "float freshShare = 0.0;\n"
        "float lipShadow = 0.0;\n"
        "[branch] if (PeelEarly.w > 0.0) {\n"
        "    PeelResponse tissue = peel_response(circle * UV2.x, alongM, UV2.x, BarkMaturityParams.x, footprint, exposed, PeelFresh, PeelEarly, PeelLate, PeelZones);\n"
        "    exposed = lerp(exposed, tissue.pigment, tissue.replaced);\n"
        "    float outer = peel_outer(tissue.fresh);\n"
        "    tsNormal = normalize(lerp(float3(0, 0, 1), tsNormal, outer));\n"
        "    tsNormal = normalize(tsNormal - smoothstep(0.0, 0.6, viewFacing) * float3(tissue.slope.yx, 0.0));\n"
        "    detailZ = peel_grain(detailZ, outer, tissue.amount);\n"
        "    slope *= outer;\n"
        "    horizonShade = lerp(1.0, horizonShade, outer);\n"
        "    freshShare = tissue.fresh;\n"
        "    lipShadow = tissue.shadow;\n"
        "}\n"
        "\n"
        "// Height, cavity AO, pore contrast, and biological pigmentation matching wood.wgsl & bark.wgsl.\n"
        "float hRaw = packed.z - centre;\n"
        "float sampleHeight = hRaw * slope * ridged * grazingH;\n"
        "float sampleCavity = lerp(1.0, packed.w, slope * grazingH);\n"
        "float poreBlur = smoothstep(0.0005, 0.002, pixelM);\n"
        "float poreContrast = 1.0 - 0.82 * poreBlur;\n"
        "float detailW = pigmentDetail.y * poreContrast;\n"
        "\n"
        "float mottle = 1.0;\n"
        "if (BarkMicroParams.z > 0.0 && mottleStrength > 0.0) {\n"
        "    float mn = bark_noise2_filtered(float2(dot(arc, float2(0.8, 0.6)), alongM) / mottleScale, footprint / mottleScale);\n"
        "    mottle += mottleStrength * (2.0 * mn - 1.0);\n"
        "}\n"
        "float cover = detail.y * lichenStrength;\n"
        "float3 baseCol = lerp(exposed, BarkLichenColor.rgb, saturate(cover));\n"
        "float crestH = max(sampleHeight, 0.0);\n"
        "float recessH = max(-sampleHeight, 0.0);\n"
        "float grey0 = dot(baseCol, float3(0.2126, 0.7152, 0.0722));\n"
        "float3 weathered = float3(grey0, grey0, grey0) - baseCol + BarkWeatheringTint.rgb;\n"
        "float awaySun = saturate(0.5 - 0.5 * sunCos);\n"
        "float orientWeight = 0.55 * awaySun * lerp(0.55, 1.0, 1.0 - smoothstep(0.0, 2.5, aboveM));\n"
        "float3 albedo = baseCol + BarkFissureTint.rgb * BarkFissureTint.w * recessH\n"
        "              + (BarkCrestTint.rgb * BarkCrestTint.w + weathered * BarkWeatheringTint.w) * crestH\n"
        "              + BarkOrientationTint.rgb * BarkOrientationTint.w * orientWeight;\n"
        "\n"
        "// Canonical geometry-driven biological weathering (velvet moss overcoat, runoff & humus).\n"
        "BarkWeatherOut weather = bark_weathering_eval(aboveM, radiusM, nWS.z, sunCos, mottle, recessH, sampleCavity, 0.0, baseRough, cover, ValleyConcavity, arc, alongM, footprint);\n"
        "float damp = weather.damp;\n"
        "float mossMask = bark_moss_cover(weather.moss_mask, BarkMossStrength);\n"
        "float grainMod = 1.0 + detailZ + 0.6 * mottleStrength * smoothstep(0.0, 0.02, BarkMicroParams.z) * detailW;\n"
        "float3 bareCol = saturate(albedo * mottle * grainMod * weather.stain) * (1.0 - 0.16 * damp);\n"
        "float3 col = lerp(bareCol, weather.moss_albedo, mossMask);\n"
        "if (mossMask > 0.001) {\n"
        "    tsNormal = normalize(lerp(tsNormal, float3(0.0, 0.0, 1.0), 0.52 * mossMask));\n"
        "}\n"
        "\n"
        "// Close-up inner-periderm stratification, weathered ash-grey ridge crowns, flecking & macro-clumped lichen.\n"
        "float close = 1.0 - smoothstep(24.0, 36.0, distM);\n"
        "float rough = bark_roughness_eval(sampleHeight, detail.x, detailZ, baseRough, roughDetail, furrow, barkAge, cover, damp);\n"
        "rough = lerp(rough, 0.95, 0.85 * mossMask);\n"
        "float ridgeMature = bark_relief(radiusM, ridgeM) * smoothstep(0.015, 0.032, ridgeM) * (1.0 - smoothstep(0.08, 0.35, papery));\n"
        "float totalLichen = cover;\n"
        "float cavityDepth = saturate(-2.4 * sampleHeight) * close;\n"
        "float greyC = dot(col, float3(0.30, 0.60, 0.10));\n"
        "if (close > 0.0) {\n"
        "    float4 surfaceMod = bark_close_surface_mod(col, sampleHeight, sampleCavity, detailW, ridgeMature, close, rough, BarkInnerPeriderm, BarkWeatheringTint.w);\n"
        "    col = surfaceMod.rgb;\n"
        "    rough = surfaceMod.w;\n"
        "    float crestGate = ridgeMature * (1.0 - smoothstep(5.5, 8.5, distM)) * smoothstep(0.24, 0.56, viewFacing) * smoothstep(0.008, 0.095, sampleHeight) * smoothstep(0.55, 0.88, sampleCavity) * (1.0 - 0.85 * mossMask) * close;\n"
        "    if (crestGate > 0.005) {\n"
        "        float3 ros = bark_rosette_patina(hitUV, blend, uvWidth, detailW, tileM, arc, alongM);\n"
        "        float rosette = ros.x * crestGate;\n"
        "        if (rosette > 0.001) {\n"
        "            float3 chalk = float3(0.26, 0.29, 0.23) * clamp(greyC * 2.0 + 0.42, 0.48, 1.25);\n"
        "            col = lerp(col, chalk, 0.60 * rosette);\n"
        "            totalLichen = max(totalLichen, rosette);\n"
        "            float rimAmt = 0.22 * crestGate * (1.0 - smoothstep(2.0, 5.0, distM));\n"
        "            tsNormal = normalize(tsNormal - rimAmt * float3(ros.z, ros.y, 0.0));\n"
        "        }\n"
        "    }\n"
        "    float innerOpen = saturate(BarkInnerPeriderm.w * smoothstep(0.01, 0.25, -sampleHeight));\n"
        "    float dryCrevice = cavityDepth * smoothstep(0.58, 0.84, rough) * (1.0 - 0.75 * innerOpen);\n"
        "    rough = saturate(rough + close * (0.14 * totalLichen - 0.10 * detailZ - 0.08 * detailW));\n"
        "    rough = lerp(rough, 0.96, saturate(0.80 * totalLichen));\n"
        "    rough = lerp(rough, 0.95, saturate(0.85 * mossMask));\n"
        "    rough = lerp(rough, 0.95, dryCrevice);\n"
        "}\n"
        "OutNormal = tsNormal;\n"
        "\n"
        "// Physical deep-cavity bark PBR: un-clamped deep crevice AO (0.06 floor), full\n"
        "// horizon self-shadowing (0.80 weight), and widened roughness [0.52, 0.98].\n"
        "float footContact = 1.0 - smoothstep(0.0, 0.22 + radiusM, aboveM);\n"
        "float skyOcc = volumetric_sky_occlusion(skyVis, skyOccStrength, 1.05, 0.40);\n"
        "float vis = sampleCavity * (1.0 - cavityStrength * 0.45 * footContact);\n"
        "float horizonAo = lerp(1.0, horizonShade, 0.80 * dirOcclusion);\n"
        "OutRoughness = max(0.18, clamp(rough, 0.52, 0.98) - 0.19 * freshShare);\n"
        "OutAO = clamp(vis * skyOcc * horizonAo, 0.06, 1.0) * (1.0 - lipShadow);\n"
        "OutSpecular = min(saturate((f0 / 0.08) * sampleCavity * (1.0 - 0.80 * totalLichen) * (1.0 - 0.88 * mossMask) * (1.0 - 0.80 * cavityDepth)), 0.36);\n"
        "return saturate(col + 0.0 * GraphVersion);"
    );

    BarkPbr->Inputs.Reset();
    AddCustomIn(BarkPbr, TEXT("UV0"), UV0, 0);
    AddCustomIn(BarkPbr, TEXT("UV1"), UV1, 0);
    AddCustomIn(BarkPbr, TEXT("UV2"), UV2, 0);
    AddCustomIn(BarkPbr, TEXT("UV3"), UV3, 0);
    AddCustomIn(BarkPbr, TEXT("UV4"), UV4, 0);
    AddCustomIn(BarkPbr, TEXT("UV5"), UV5, 0);
    AddCustomIn(BarkPbr, TEXT("LocalPos"), LocalPos, 0);
    AddCustomIn(BarkPbr, TEXT("CamRelPos"), CamRelPos, 0);
    AddCustomIn(BarkPbr, TEXT("ViewDirWS"), ViewDirWS, 0);
    AddCustomIn(BarkPbr, TEXT("SunDirWS"), SunDirWS, 0);
    AddCustomIn(BarkPbr, TEXT("VertexColor"), VertColor, 0);
    AddCustomIn(BarkPbr, TEXT("ValleyConcavity"), VertColor, 4);
    AddCustomIn(BarkPbr, TEXT("VertNormalWS"), VertNormalWS, 0);
    AddCustomIn(BarkPbr, TEXT("BarkAtlasA"), BarkAtlasAParam, 0);
    AddCustomIn(BarkPbr, TEXT("BarkAtlasB"), BarkAtlasBParam, 0);
    AddCustomIn(BarkPbr, TEXT("BarkReliefParams"), BarkReliefParams, 5);
    AddCustomIn(BarkPbr, TEXT("BarkMaturityParams"), BarkMaturityParams, 5);
    AddCustomIn(BarkPbr, TEXT("BarkMicroParams"), BarkMicroParams, 5);
    AddCustomIn(BarkPbr, TEXT("BarkFinishParams"), BarkFinishParams, 5);
    AddCustomIn(BarkPbr, TEXT("BarkSkinParams"), BarkSkinParams, 5);
    AddCustomIn(BarkPbr, TEXT("BarkLichenColor"), BarkLichenColor, 5);
    AddCustomIn(BarkPbr, TEXT("BarkFissureTint"), BarkFissureTint, 5);
    AddCustomIn(BarkPbr, TEXT("BarkCrestTint"), BarkCrestTint, 5);
    AddCustomIn(BarkPbr, TEXT("BarkWeatheringTint"), BarkWeatheringTint, 5);
    AddCustomIn(BarkPbr, TEXT("PeelFresh"), PeelFresh, 5);
    AddCustomIn(BarkPbr, TEXT("PeelEarly"), PeelEarly, 5);
    AddCustomIn(BarkPbr, TEXT("PeelLate"), PeelLate, 5);
    AddCustomIn(BarkPbr, TEXT("PeelZones"), PeelZones, 5);
    AddCustomIn(BarkPbr, TEXT("BarkInnerPeriderm"), BarkInnerPeriderm, 5);
    AddCustomIn(BarkPbr, TEXT("BarkOrientationTint"), BarkOrientationTint, 5);
    AddCustomIn(BarkPbr, TEXT("BarkMossStrength"), BarkMossStrength, 0);
    AddCustomIn(BarkPbr, TEXT("GraphVersion"), BarkGraphVersion, 0);

    BarkPbr->AdditionalOutputs.Reset();
    {
        FCustomOutput OutN;
        OutN.OutputName = TEXT("OutNormal");
        OutN.OutputType = CMOT_Float3;
        BarkPbr->AdditionalOutputs.Add(OutN);

        FCustomOutput OutR;
        OutR.OutputName = TEXT("OutRoughness");
        OutR.OutputType = CMOT_Float1;
        BarkPbr->AdditionalOutputs.Add(OutR);

        FCustomOutput OutA;
        OutA.OutputName = TEXT("OutAO");
        OutA.OutputType = CMOT_Float1;
        BarkPbr->AdditionalOutputs.Add(OutA);

        FCustomOutput OutS;
        OutS.OutputName = TEXT("OutSpecular");
        OutS.OutputType = CMOT_Float1;
        BarkPbr->AdditionalOutputs.Add(OutS);
    }
    BarkPbr->RebuildOutputs();

    UMaterialExpressionCustom* WpoExpr = BuildLimbPoseWPO(
        Mat,
        IdentityPoseTex,
        LimbIdMask,
        0,
        nullptr,
        BarkAtlasAParam,
        UV0,
        UV2,
        BarkReliefParams,
        BarkSkinParams,
        BarkMaturityParams);

    auto MakeRtSwitch = [&](UMaterialExpression* NormalExpr, int32 NormalIdx, UMaterialExpression* RtExpr, int32 RtIdx)
    {
        auto* Sw = AddExpr<UMaterialExpressionRayTracingQualitySwitch>(Mat);
        Sw->Normal.Connect(NormalIdx, NormalExpr);
        Sw->RayTraced.Connect(RtIdx, RtExpr);
        return Sw;
    };
    auto* RtFlatNormal = AddExpr<UMaterialExpressionConstant3Vector>(Mat);
    RtFlatNormal->Constant = FLinearColor(0.0f, 0.0f, 1.0f, 1.0f);
    auto* RtBarkRough = AddExpr<UMaterialExpressionConstant>(Mat);
    RtBarkRough->R = 0.85f;
    auto* RtBarkAO = AddExpr<UMaterialExpressionConstant>(Mat);
    RtBarkAO->R = 1.0f;
    auto* RtBarkSpec = AddExpr<UMaterialExpressionConstant>(Mat);
    RtBarkSpec->R = 0.25f;

    UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
    EditorData->BaseColor.Connect(0, MakeRtSwitch(BarkPbr, 0, VertColor, 0));
    EditorData->Normal.Connect(0, MakeRtSwitch(BarkPbr, 1, RtFlatNormal, 0));
    EditorData->Roughness.Connect(0, MakeRtSwitch(BarkPbr, 2, RtBarkRough, 0));
    EditorData->AmbientOcclusion.Connect(0, MakeRtSwitch(BarkPbr, 3, RtBarkAO, 0));
    EditorData->Specular.Connect(0, MakeRtSwitch(BarkPbr, 4, RtBarkSpec, 0));
    EditorData->WorldPositionOffset.Connect(0, WpoExpr);

    Mat->PreEditChange(nullptr);
    Mat->PostEditChange();
}

void FTelperionDefaultMaterials::PopulateDefaultFoliageMaterial(
    UMaterial* Mat,
    UTexture2D* IdentityPoseTex
)
{
    if (!Mat || !IdentityPoseTex)
    {
        return;
    }

    Mat->MaterialDomain = MD_Surface;
    Mat->BlendMode = BLEND_Masked;
    Mat->OpacityMaskClipValue = 0.5f;
    Mat->SetShadingModel(MSM_TwoSidedFoliage);
    Mat->TwoSided = true;
    Mat->bTangentSpaceNormal = false;
    Mat->SetUsageByFlag(MATUSAGE_InstancedStaticMeshes, true);
    // Allow component bEvaluateWorldPositionOffset and WorldPositionOffsetDisableDistance to gate WPO.
    Mat->bAlwaysEvaluateWorldPositionOffset = false;

    // Element UV0 stores exact Telperion leaf coordinates: (s in [0, 1], signed_side in [-1, 1]).
    auto* UV0 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV0->CoordinateIndex = 0;

    auto* InstRand = AddExpr<UMaterialExpressionPerInstanceRandom>(Mat);
    auto* TwoSidedSign = AddExpr<UMaterialExpressionTwoSidedSign>(Mat);

    // PerInstanceCustomData layout (10 floats on leaves, 8 on flowers and rachises):
    //   [0]    = LimbId
    //   [1..3] = RestPivotUE.XYZ (cm): the leaf's base, or the inflorescence's seat on the wood
    //   [4]    = Volumetric 3D sky_visibility in [0, 1]
    //   [5]    = Axis seed [0,1] or -1 for withered; on a flower its opening draw, -1 for a rachis
    //   [6]    = signed cohort; on a flower the share its stalks have grown out
    //   [7..9] = pivot shift in cm; on a rachis [7] is its radius at the seat in metres,
    //              on a flower 1 where stalks fork, else 0
    auto* GrowthCohort = AddExpr<UMaterialExpressionPerInstanceCustomData>(Mat);
    GrowthCohort->DataIndex = 6u;
    GrowthCohort->ConstDefaultValue = 0.0f;
    auto* GrowthDelta = AddExpr<UMaterialExpressionPerInstanceCustomData3Vector>(Mat);
    GrowthDelta->DataIndex = 7u;
    GrowthDelta->ConstDefaultValue = FLinearColor::Transparent;

    auto* CustomLimbId = AddExpr<UMaterialExpressionPerInstanceCustomData>(Mat);
    CustomLimbId->DataIndex = 0u;
    CustomLimbId->ConstDefaultValue = 0.0f;

    auto* CustomLeafPivot = AddExpr<UMaterialExpressionPerInstanceCustomData3Vector>(Mat);
    CustomLeafPivot->DataIndex = 1u;
    CustomLeafPivot->ConstDefaultValue = FLinearColor(0.0f, 0.0f, 0.0f, 0.0f);

    auto* CustomSkyVis = AddExpr<UMaterialExpressionPerInstanceCustomData>(Mat);
    CustomSkyVis->DataIndex = 4u;
    CustomSkyVis->ConstDefaultValue = 1.0f;

    auto* CustomWithered = AddExpr<UMaterialExpressionPerInstanceCustomData>(Mat);
    CustomWithered->DataIndex = 5u;
    CustomWithered->ConstDefaultValue = 0.0f;

    // Reuse the existing float32 identity limb-pose LUT as the linear compile-time texture
    // placeholder (zero static bitmap textures). Runtime trees always bind hash-cached 1024^2
    // CPU-synthesized SDF leaf atlases from libtelperion_ffi.
    auto* LeafAtlasAParam = AddLinearTexParam(Mat, TEXT("LeafAtlasA"), IdentityPoseTex);
    auto* LeafAtlasBParam = AddLinearTexParam(Mat, TEXT("LeafAtlasB"), IdentityPoseTex);

    // Packed continuous Path B foliage parameters matching TelperionUnifiedMaterialParams.
    auto* LeafFrontColor = AddVecParam(Mat, TEXT("LeafFrontColor"), FLinearColor(0.14f, 0.28f, 0.07f, 0.35f));
    auto* LeafBackColor = AddVecParam(Mat, TEXT("LeafBackColor"), FLinearColor(0.20f, 0.35f, 0.11f, 0.30f));
    auto* Phase = AddVecParam(Mat, TEXT("LeafPhase"), FLinearColor::Black);
    auto* LeafDeadColor = AddVecParam(Mat, TEXT("LeafDeadColor"), FLinearColor(0.32f, 0.22f, 0.09f, 0.0f));
    auto* LeafTransColor = AddVecParam(Mat, TEXT("LeafTransColor"), FLinearColor(0.24f, 0.52f, 0.07f, 0.55f));
    auto* LeafMarginColor = AddVecParam(Mat, TEXT("LeafMarginColor"), FLinearColor(0.0f, 0.0f, 0.0f, 0.0f));
    auto* LeafOpticsParams = AddVecParam(Mat, TEXT("LeafOpticsParams"), FLinearColor(0.40f, 0.40f, 0.04f, 0.25f));
    auto* LeafOpticalExtra = AddVecParam(Mat, TEXT("LeafOpticalExtra"), FLinearColor(0.35f, 0.04f, 0.0f, 0.0f));
    auto* LeafPoseParams = AddVecParam(Mat, TEXT("LeafPoseParams"), FLinearColor(0.35f, 0.35f, 0.0f, 0.0f));
    auto* LeafVariationParams = AddVecParam(Mat, TEXT("LeafVariationParams"), FLinearColor(-0.025f, 0.025f, -0.10f, 0.10f));
    auto* SeasonLeafParams = AddVecParam(Mat, TEXT("SeasonLeafParams"), FLinearColor(1.0f, 1.0f, 0.0f, 0.0f));
    auto* SeasonFlowerParams = AddVecParam(Mat, TEXT("SeasonFlowerParams"), FLinearColor(0.0f, 0.0f, 0.0f, 0.0f));
    auto* IsFlowerOrgan = AddScalarParam(Mat, TEXT("IsFlowerOrgan"), 0.0f);
    auto* FoliageGraphVersion = AddScalarParam(Mat, MaterialGraphVersionParamName, CurrentPathBFoliageMaterialGraphVersion);

    auto* FrameXY = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    auto* FrameZW = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    auto* PivotXY = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    auto* PivotZW = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    FrameXY->CoordinateIndex = 1;
    FrameZW->CoordinateIndex = 2;
    PivotXY->CoordinateIndex = 3;
    PivotZW->CoordinateIndex = 4;

    auto* ActorPosWS = AddExpr<UMaterialExpressionActorPositionWS>(Mat);
    auto* CamPosWS = AddExpr<UMaterialExpressionCameraPositionWS>(Mat);
    auto* TreeDistCm = AddExpr<UMaterialExpressionDistance>(Mat);
    TreeDistCm->A.Connect(0, ActorPosWS);
    TreeDistCm->B.Connect(0, CamPosWS);

    // Lightweight dedicated OpacityMask node so Depth Prepass & Virtual Shadow Map depth passes
    // apply the exact same per-blade SDF warp + weathering cut + canonical leaf_alpha_eval.
    auto* LeafMaskExpr = AddExpr<UMaterialExpressionCustom>(Mat);
    LeafMaskExpr->Description = TEXT("TelperionLeafOpacityMask");
    LeafMaskExpr->OutputType = CMOT_Float1;
    LeafMaskExpr->IncludeFilePaths.Add(CanonicalMaterialMathUsh);
    LeafMaskExpr->IncludeFilePaths.Add(GrowthUsh);
    LeafMaskExpr->Code = FString(TEXT(
        "if (IsFlowerOrgan > 0.5) {\n"))
        + FlowerOpenHlsl
        + FString(TEXT(
        "    return (UV0.x > -0.5 ? fScale > 0.001 : stalkStands) ? 1.0 : 0.0;\n"
        "}\n"))
        + LeafShedHlsl
        + FString(TEXT(
        "float keepMask = (SeasonLeafParams.y >= 0.999) ? 1.0 : smoothstep(0.0, 0.05, SeasonLeafParams.y - saturate(InstRand));\n"
        "if (shed || SeasonLeafParams.x * keepMask * TelperionGrowthScale(GrowthCohort, SeasonLeafParams.z) <= 0.001) { return 0.0; }\n"
        "if (TreeDistCm >= 1250.0) {\n"
        "    if (UV0.x <= 0.0) { return 1.0; }\n"
        "    float2 uv = float2(UV0.x, 0.5 + 0.5 * UV0.y);\n"
        "    return saturate(1.30 * Texture2DSample(LeafAtlasB, LeafAtlasBSampler, uv).z);\n"
        "}\n"
        "uint instId = (uint)(saturate(InstRand) * 16777215.0);\n"
        "float4 frame = float4(FrameXY, FrameZW);\n"
        "float4 pivot = float4(PivotXY, PivotZW);\n"
        "float edgeActive = (Extra.z > 0.0 && frame.w < 1024.0) ? Extra.z : 0.0;\n"
        "float2 seedEdge = (edgeActive > 0.0) ? blade_seed(frame, pivot, vary_ch(instId, 4u), 4u) : float2(0.5, 0.5);\n"
        "float2 wcoord = leaf_sdf_warp_coord(UV0, seedEdge, edgeActive);\n"
        "float2 uv = float2(wcoord.x, 0.5 + 0.5 * wcoord.y);\n"
        "float rawField = Texture2DSample(LeafAtlasB, LeafAtlasBSampler, uv).z;\n"
        "float field = leaf_edge_cut(wcoord, rawField, seedEdge, edgeActive, Phase.x);\n"
        "return leaf_alpha_eval(field, fwidth(field), wcoord, fwidth(wcoord), false);"
    ));
    LeafMaskExpr->Inputs.Reset();
    AddCustomIn(LeafMaskExpr, TEXT("UV0"), UV0, 0);
    AddCustomIn(LeafMaskExpr, TEXT("FrameXY"), FrameXY, 0);
    AddCustomIn(LeafMaskExpr, TEXT("FrameZW"), FrameZW, 0);
    AddCustomIn(LeafMaskExpr, TEXT("PivotXY"), PivotXY, 0);
    AddCustomIn(LeafMaskExpr, TEXT("PivotZW"), PivotZW, 0);
    AddCustomIn(LeafMaskExpr, TEXT("InstRand"), InstRand, 0);
    AddCustomIn(LeafMaskExpr, TEXT("Extra"), LeafOpticalExtra, 5);
    AddCustomIn(LeafMaskExpr, TEXT("Phase"), Phase, 5);
    AddCustomIn(LeafMaskExpr, TEXT("LeafAtlasB"), LeafAtlasBParam, 0);
    AddCustomIn(LeafMaskExpr, TEXT("IsFlowerOrgan"), IsFlowerOrgan, 0);
    AddCustomIn(LeafMaskExpr, TEXT("TreeDistCm"), TreeDistCm, 0);
    AddCustomIn(LeafMaskExpr, TEXT("GrowthCohort"), GrowthCohort, 0);
    AddCustomIn(LeafMaskExpr, TEXT("SeasonLeafParams"), SeasonLeafParams, 5);
    AddCustomIn(LeafMaskExpr, TEXT("SeasonFlowerParams"), SeasonFlowerParams, 5);
    AddCustomIn(LeafMaskExpr, TEXT("AxisSeed"), CustomWithered, 0);
    AddCustomIn(LeafMaskExpr, TEXT("Sky"), CustomSkyVis, 0);
    AddCustomIn(LeafMaskExpr, TEXT("StalkSeat"), GrowthDelta, 0);

    // Single-pass vertex-stage blade pose + limb WPO: WpoExpr computes WPO (output 0),
    // OutExpandedMeshLocalPos (output 1), and OutPosedNormalWS (output 2) once per BasePass vertex.
    auto* LeafVertNrmWS = AddExpr<UMaterialExpressionVertexNormalWS>(Mat);
    UMaterialExpressionCustom* WpoExpr = BuildLimbPoseWPO(
        Mat,
        IdentityPoseTex,
        CustomLimbId,
        0,
        CustomLeafPivot,
        nullptr,
        nullptr,
        nullptr,
        nullptr,
        nullptr,
        nullptr,
        UV0,
        InstRand,
        LeafOpticsParams,
        IsFlowerOrgan,
        LeafOpticalExtra, Phase, CustomWithered, CustomSkyVis, LeafPoseParams,
        SeasonLeafParams, SeasonFlowerParams, TreeDistCm, GrowthCohort, GrowthDelta);
    auto* FoliageMeshLocalPosInterp = AddExpr<UMaterialExpressionVertexInterpolator>(Mat);
    auto* PosedNormalInterp = AddExpr<UMaterialExpressionVertexInterpolator>(Mat);
    FoliageMeshLocalPosInterp->Input.Connect(1, WpoExpr);
    PosedNormalInterp->Input.Connect(2, WpoExpr);

    auto* LeafWorldPosExpr = AddExpr<UMaterialExpressionWorldPosition>(Mat);
    LeafWorldPosExpr->WorldPositionShaderOffset = WPT_CameraRelativeNoOffsets;
    // Where the posed blade stands, for a normal made from its own axis.
    auto* PosedWorldPosExpr = AddExpr<UMaterialExpressionWorldPosition>(Mat);
    PosedWorldPosExpr->WorldPositionShaderOffset = WPT_CameraRelative;

    auto* FoliagePbr = AddExpr<UMaterialExpressionCustom>(Mat);
    FoliagePbr->Description = TEXT("TelperionUnifiedPathBFoliagePBR");
    FoliagePbr->OutputType = CMOT_Float3;
    FoliagePbr->IncludeFilePaths.Add(CanonicalMaterialMathUsh);
    FoliagePbr->Code = TEXT(
        "bool flower = (IsFlowerOrgan > 0.5);\n"
        "uint instId = (uint)(saturate(InstRand) * 16777215.0);\n"
        "float4 frame = float4(FrameXY, FrameZW);\n"
        "float4 pivot = float4(PivotXY, PivotZW);\n"
        "bool isLeaf = !flower;\n"
        "bool nearTree = (TreeDistCm < 1250.0);\n"
        "bool mirrored = isLeaf && nearTree && (leaf_chirality(vary_ch(instId, 5u).x, LeafOpticalExtra.z) < 0.0);\n"
        "bool toward = (TwoSidedSign >= 0.0) != mirrored;\n"
        "float3 geomN = normalize(toward ? PosedNormalWS : -PosedNormalWS);\n"
        "// A closed shaft has no underside, and a coarser level's blade may stand for one side alone.\n"
        "bool front = isLeaf ? leaf_front(frame.w, toward) : toward;\n"
        "// Such a blade is shaded as the round parts it stands for.\n"
        "if (isLeaf && leaf_is_flat(frame.w)) {\n"
        "    geomN = leaf_round_normal(geomN, LeafView, UV0.y, ddx(PosedWorldPos), ddy(PosedWorldPos), ddx(UV0), ddy(UV0));\n"
        "}\n"
        "float WitheredFlag = AxisSeed < 0 ? 1.0 : 0.0;\n"
        "float tint = flower || AxisSeed < 0 ? 0 : leaf_tint(Phase, SkyVisibility, 2*AxisSeed-1);\n"
        "float sen = max(tint, 0.0);\n"
        "float dry = smoothstep(0.42, 0.92, sen);\n"
        "float skyVis = saturate(SkyVisibility);\n"
        "if (flower && UV0.x < -0.5) {\n"
        "    // A stalk and its cup are matte, and pass no light. Only a cup's triangle has a\n"
        "    // corner of kind -1.25, between a stalk's -1 and a rachis's -2.\n"
        "    OutNormal = normalize(dot(PosedNormalWS, LeafView) < 0.0 ? -PosedNormalWS : PosedNormalWS);\n"
        "    OutSSS = float3(0.0, 0.0, 0.0);\n"
        "    OutRoughness = 0.9;\n"
        "    OutSpecular = 0.0;\n"
        "    OutAO = clamp(volumetric_sky_occlusion(skyVis, LeafBackColor.w, 1.75, 0.12), 0.12, 1.0);\n"
        "    return UV0.x < -1.001 && UV0.x > -1.5 ? StalkCupColor.rgb : StalkColor.rgb;\n"
        "}\n"
        "float4 through = LeafTransColor;\n"
        "if (!flower) through.rgb = leaf_season(through.rgb, LeafDeadColor.rgb, SkyVisibility, Phase.z, sen, max(-tint, 0.0));\n"
        "if (!nearTree) {\n"
        "    OutNormal = geomN;\n"
        "    float3 face = leaf_face(LeafFrontColor.rgb, LeafBackColor.rgb, LeafDeadColor, front, WitheredFlag);\n"
        "    float3 col = face;\n"
        "    if (!flower) {\n"
        "        col = leaf_season(col, LeafDeadColor.rgb, SkyVisibility, Phase.z, sen, max(-tint, 0.0));\n"
        "        float2 rnd = vary(instId);\n"
        "        float lumShift = lerp(LeafVariationParams.z, LeafVariationParams.w, rnd.x) * (1.0 - WitheredFlag);\n"
        "        col = leaf_aces_diffuse(saturate(col * (1.0 + lumShift)));\n"
        "    }\n"
        "    float crownDepth = 1.0 - skyVis;\n"
        "    float interior = 1.0 - LeafFrontColor.w * crownDepth;\n"
        "    float skyOcc = volumetric_sky_occlusion(skyVis, LeafBackColor.w, 1.75, 0.12);\n"
        "    OutAO = clamp(interior * skyOcc, 0.12, 1.0);\n"
        "    OutRoughness = clamp(lerp(LeafOpticsParams.y, 0.93, dry), 0.52, 0.94);\n"
        "    OutSpecular = min(saturate((LeafOpticsParams.z / 0.08) * 0.65), 0.40);\n"
        "    float encDepth = LeafOpticsParams.x / (1.0 + LeafOpticsParams.x);\n"
        "    float3 transmittedRGB = leaf_optical_transmittance(through, encDepth, UV0.x, flower, WitheredFlag) * (1.0 - 0.72 * dry);\n"
        "    float redExcess = transmittedRGB.r - max(transmittedRGB.g, transmittedRGB.b);\n"
        "    OutSSS = transmittedRGB * (1.0 - 0.22 * smoothstep(0.05, 0.32, redExcess));\n"
        "    return saturate(col + 0.0 * GraphVersion);\n"
        "}\n"
        "float2 baseRnd = vary(instId);\n"
        "float2 seedShape = isLeaf ? blade_seed(frame, pivot, vary_ch(instId, 0u), 0u) : baseRnd;\n"
        "float2 seedCol = isLeaf ? blade_seed(frame, pivot, vary_ch(instId, 3u), 3u) : baseRnd;\n"
        "float2 seedEdge = isLeaf ? blade_seed(frame, pivot, vary_ch(instId, 4u), 4u) : baseRnd;\n"
        "float edgeActive = (isLeaf && LeafOpticalExtra.z > 0.0 && frame.w < 1024.0) ? LeafOpticalExtra.z : 0.0;\n"
        "float2 wcoord = (edgeActive > 0.0) ? leaf_sdf_warp_coord(UV0, seedEdge, edgeActive) : UV0;\n"
        "float2 uv = float2(wcoord.x, 0.5 + 0.5 * wcoord.y);\n"
        "float4 shape = float4(128.0 / 255.0, 128.0 / 255.0, 0.0, LeafOpticsParams.x / (1.0 + LeafOpticsParams.x));\n"
        "float4 surface = float4(128.0 / 255.0, 128.0 / 255.0, 1.0, 0.0);\n"
        "if (!flower) {\n"
        "    shape = Texture2DSample(LeafAtlasA, LeafAtlasASampler, uv);\n"
        "    surface = Texture2DSample(LeafAtlasB, LeafAtlasBSampler, uv);\n"
        "}\n"
        "if (flower) {\n"
        "    float rad = saturate(length(float2(UV0.x, 0.48 * UV0.y)));\n"
        "    float th = LeafOpticsParams.x * lerp(1.08, 0.52, smoothstep(0.0, 1.0, rad));\n"
        "    shape = float4(128.0 / 255.0, 128.0 / 255.0, 0.0, th / (1.0 + th));\n"
        "    surface = float4(128.0 / 255.0, 128.0 / 255.0, 1.0, 0.0);\n"
        "}\n"
        "float field = (edgeActive > 0.0) ? leaf_edge_cut(wcoord, surface.z, seedEdge, edgeActive, Phase.x) : surface.z;\n"
        "float fieldFw = fwidth(field);\n"
        "float2 dpdxUV = ddx(UV0);\n"
        "float2 dpdyUV = ddy(UV0);\n"
        "float2 coordFw = abs(dpdxUV) + abs(dpdyUV);\n"
        "float3 meshPosM = MeshLocalPos * 0.01;\n"
        "float3 dpdxM = ddx(meshPosM);\n"
        "float3 dpdyM = ddy(meshPosM);\n"
        "float3 worldPosM = LeafWorldPos * 0.01;\n"
        "\n"
        "// Bullation + multi-order venation + exact analytical 3D blade-curl world-space normal.\n"
        "float width = max(coordFw.x, coordFw.y);\n"
        "float subpixel = leaf_filter(width, surface.w);\n"
        "float fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, sen);\n"
        "float lateral = leaf_lateral(frame, UV0.y);\n"
        "float2 curlSlope = (flower || UV0.x <= 0.0) ? float2(0.0, 0.0) : leaf_surface_curl_slopes(UV0, seedShape, LeafOpticsParams.x, LeafOpticalExtra.z, length(frame.xyz), fold, dpdxM, dpdyM, dpdxUV, dpdyUV, float2(ddx(lateral), ddy(lateral))) * (1.0 - 0.5 * subpixel);\n"
        "OutNormal = leaf_surface_normal(geomN, ddx(worldPosM), ddy(worldPosM), dpdxUV, dpdyUV, shape.xy, curlSlope, toward ? 1.0 : -1.0, subpixel);\n"
        "\n"
        "// Canonical front/back albedo, withered blend, margin, pigment, cohort & per-blade color.\n"
        "float3 face = leaf_face(LeafFrontColor.rgb, LeafBackColor.rgb, LeafDeadColor, front, WitheredFlag);\n"
        "float2 fields = leaf_detail_fields(surface);\n"
        "float margin = leaf_margin_eval(field, fieldFw, LeafMarginColor.w);\n"
        "float modulation = 1.0 + 0.36 * shape.z + 0.60 * fields.x + LeafOpticsParams.w * fields.y * 1.48;\n"
        "float leafAge = (seedCol.x - 0.5) * (LeafVariationParams.w - LeafVariationParams.z);\n"
        "float2 seedFlush = leaf_flush_seed(seedCol, seedEdge);\n"
        "float3 pigment = flower ? face : leaf_pigment(front, face, shape.z, leafAge, modulation - 1.0);\n"
        "float chromaAct = flower ? 0.0 : LeafOpticalExtra.w;\n"
        "if (!flower) pigment = leaf_flush(pigment, UV0, seedFlush, skyVis, chromaAct * (1.0 - WitheredFlag));\n"
        "if (!flower) pigment = leaf_season(pigment, LeafDeadColor.rgb, SkyVisibility, Phase.z, sen, max(-tint, 0.0));\n"
        "float density = (front || flower || UV0.x <= 0.0 || UV0.x > 1.0) ? 0.0 : LeafBackPubescence;\n"
        "float nv = abs(dot(normalize(LeafView), geomN));\n"
        "pigment = leaf_felt(pigment, density, nv, fields.y, subpixel);\n"
        "float3 localSeatM = float3(-LeafPivot.y, LeafPivot.z, LeafPivot.x) * 0.01;\n"
        "float varSpan = abs(LeafVariationParams.y - LeafVariationParams.x) + abs(LeafVariationParams.w - LeafVariationParams.z);\n"
        "float2 cohort = flower ? float2(0.0, 0.0) : leaf_cohort_shift((uint)(LimbId + 0.5), true, localSeatM, varSpan, chromaAct);\n"
        "float3 varied = leaf_blade_color(pigment, seedCol, LeafVariationParams.xy, LeafVariationParams.zw, pivot.w, cohort, chromaAct, WitheredFlag);\n"
        "float3 col = saturate(varied * modulation + margin * LeafMarginColor.rgb);\n"
        "if (!flower) {\n"
        "    col = leaf_aces_diffuse(col);\n"
        "}\n"
        "\n"
        "// Keep the existing AO response independent of pigment development.\n"
        "float crownDepth = 1.0 - skyVis;\n"
        "float interior = 1.0 - LeafFrontColor.w * crownDepth;\n"
        "float skyOcc = volumetric_sky_occlusion(skyVis, LeafBackColor.w, 1.75, 0.12);\n"
        "OutAO = clamp(interior * skyOcc, 0.12, 1.0);\n"
        "\n"
        "// Physical dielectric cuticle specular & per-blade/sky-exposure roughness & translucency.\n"
        "float rough = leaf_roughness(LeafOpticsParams.y, shape.z, fields.x, surface.w, subpixel);\n"
        "rough = lerp(rough, 0.93, dry);\n"
        "float2 surfVar = leaf_surface_variation(rough, skyVis, seedFlush, chromaAct * (1.0 - WitheredFlag));\n"
        "rough = surfVar.x;\n"
        "float3 coat = leaf_cuticle(front, LeafOpticsParams.z, rough, saturate(LeafOpticalExtra.y), density, fields.y * (1.0 - subpixel));\n"
        "float leafSheen = coat.z * (1.0 - subpixel);\n"
        "OutRoughness = clamp(coat.y - 0.14 * leafSheen, 0.48, lerp(0.94, 0.99, density));\n"
        "OutSpecular = min(saturate(((coat.x + 0.012 * leafSheen) / 0.08) * (1.0 - 0.35 * subpixel)), 0.50);\n"
        "float3 transmittedRGB = leaf_optical_transmittance(through, shape.w, UV0.x, flower, WitheredFlag) * (1.0 - 0.72 * dry) * surfVar.y;\n"
        "float redExcess = transmittedRGB.r - max(transmittedRGB.g, transmittedRGB.b);\n"
        "OutSSS = transmittedRGB * (1.0 - 0.22 * smoothstep(0.05, 0.32, redExcess));\n"
        "return saturate(col + 0.0 * GraphVersion);"
    );

    FoliagePbr->Inputs.Reset();
    AddCustomIn(FoliagePbr, TEXT("FrameXY"), FrameXY, 0);
    AddCustomIn(FoliagePbr, TEXT("FrameZW"), FrameZW, 0);
    AddCustomIn(FoliagePbr, TEXT("PivotXY"), PivotXY, 0);
    AddCustomIn(FoliagePbr, TEXT("PivotZW"), PivotZW, 0);
    AddCustomIn(FoliagePbr, TEXT("UV0"), UV0, 0);
    AddCustomIn(FoliagePbr, TEXT("MeshLocalPos"), FoliageMeshLocalPosInterp, 0);
    AddCustomIn(FoliagePbr, TEXT("PosedNormalWS"), PosedNormalInterp, 0);
    AddCustomIn(FoliagePbr, TEXT("LeafWorldPos"), LeafWorldPosExpr, 0);
    AddCustomIn(FoliagePbr, TEXT("PosedWorldPos"), PosedWorldPosExpr, 0);
    AddCustomIn(FoliagePbr, TEXT("LimbId"), CustomLimbId, 0);
    AddCustomIn(FoliagePbr, TEXT("LeafPivot"), CustomLeafPivot, 0);
    AddCustomIn(FoliagePbr, TEXT("InstRand"), InstRand, 0);
    AddCustomIn(FoliagePbr, TEXT("TwoSidedSign"), TwoSidedSign, 0);
    AddCustomIn(FoliagePbr, TEXT("SkyVisibility"), CustomSkyVis, 0);
    AddCustomIn(FoliagePbr, TEXT("Phase"), Phase, 5);
    AddCustomIn(FoliagePbr, TEXT("AxisSeed"), CustomWithered, 0);
    AddCustomIn(FoliagePbr, TEXT("LeafAtlasA"), LeafAtlasAParam, 0);
    AddCustomIn(FoliagePbr, TEXT("LeafAtlasB"), LeafAtlasBParam, 0);
    AddCustomIn(FoliagePbr, TEXT("LeafFrontColor"), LeafFrontColor, 5);
    AddCustomIn(FoliagePbr, TEXT("LeafBackColor"), LeafBackColor, 5);
    AddCustomIn(FoliagePbr, TEXT("LeafDeadColor"), LeafDeadColor, 5);
    AddCustomIn(FoliagePbr, TEXT("LeafTransColor"), LeafTransColor, 5);
    AddCustomIn(FoliagePbr, TEXT("StalkColor"),
        AddVecParam(Mat, TEXT("StalkColor"), FLinearColor(0.1f, 0.08f, 0.04f, 0.0f)), 5);
    AddCustomIn(FoliagePbr, TEXT("StalkCupColor"),
        AddVecParam(Mat, TEXT("StalkCupColor"), FLinearColor(0.1f, 0.08f, 0.04f, 0.0f)), 5);
    AddCustomIn(FoliagePbr, TEXT("LeafMarginColor"), LeafMarginColor, 5);
    AddCustomIn(FoliagePbr, TEXT("LeafOpticsParams"), LeafOpticsParams, 5);
    AddCustomIn(FoliagePbr, TEXT("LeafOpticalExtra"), LeafOpticalExtra, 5);
    AddCustomIn(FoliagePbr, TEXT("LeafVariationParams"), LeafVariationParams, 5);
    AddCustomIn(FoliagePbr, TEXT("IsFlowerOrgan"), IsFlowerOrgan, 0);
    AddCustomIn(FoliagePbr, TEXT("LeafBackPubescence"), AddScalarParam(Mat, TEXT("LeafBackPubescence"), 0.0f), 0);
    AddCustomIn(FoliagePbr, TEXT("LeafView"), AddExpr<UMaterialExpressionCameraVectorWS>(Mat), 0);
    AddCustomIn(FoliagePbr, TEXT("TreeDistCm"), TreeDistCm, 0);
    AddCustomIn(FoliagePbr, TEXT("GraphVersion"), FoliageGraphVersion, 0);

    FoliagePbr->AdditionalOutputs.Reset();
    {
        FCustomOutput OutN;
        OutN.OutputName = TEXT("OutNormal");
        OutN.OutputType = CMOT_Float3;
        FoliagePbr->AdditionalOutputs.Add(OutN);

        FCustomOutput OutSss;
        OutSss.OutputName = TEXT("OutSSS");
        OutSss.OutputType = CMOT_Float3;
        FoliagePbr->AdditionalOutputs.Add(OutSss);

        FCustomOutput OutR;
        OutR.OutputName = TEXT("OutRoughness");
        OutR.OutputType = CMOT_Float1;
        FoliagePbr->AdditionalOutputs.Add(OutR);

        FCustomOutput OutSpec;
        OutSpec.OutputName = TEXT("OutSpecular");
        OutSpec.OutputType = CMOT_Float1;
        FoliagePbr->AdditionalOutputs.Add(OutSpec);

        FCustomOutput OutA;
        OutA.OutputName = TEXT("OutAO");
        OutA.OutputType = CMOT_Float1;
        FoliagePbr->AdditionalOutputs.Add(OutA);
    }
    FoliagePbr->RebuildOutputs();

    auto MakeRtSwitch = [&](UMaterialExpression* NormalExpr, int32 NormalIdx, UMaterialExpression* RtExpr, int32 RtIdx)
    {
        auto* Sw = AddExpr<UMaterialExpressionRayTracingQualitySwitch>(Mat);
        Sw->Normal.Connect(NormalIdx, NormalExpr);
        Sw->RayTraced.Connect(RtIdx, RtExpr);
        return Sw;
    };

    // Lightweight RayTracing HitLighting shader (Lumen GI bounces): zero texture fetches, zero ddx/ddy.
    auto* FoliageRtPbr = AddExpr<UMaterialExpressionCustom>(Mat);
    FoliageRtPbr->Description = TEXT("TelperionFoliageRayTracingPBR");
    FoliageRtPbr->OutputType = CMOT_Float3;
    FoliageRtPbr->IncludeFilePaths.Add(CanonicalMaterialMathUsh);
    FoliageRtPbr->Code = TEXT(
        "bool front = (TwoSidedSign >= 0.0);\n"
        "float3 baseCol = front ? LeafFrontColor.rgb : LeafBackColor.rgb;\n"
        "float3 through = LeafTransColor.rgb;\n"
        "if (IsFlowerOrgan < 0.5) {\n"
        "    float tint = AxisSeed < 0.0 ? 0.0 : leaf_tint(Phase, SkyVisibility, 2.0 * AxisSeed - 1.0);\n"
        "    through = leaf_season(through, LeafDeadColor.rgb, SkyVisibility, Phase.z, max(tint, 0.0), max(-tint, 0.0));\n"
        "    float sen = saturate(Phase.x);\n"
        "    baseCol = lerp(baseCol, LeafDeadColor.rgb, sen * 0.65);\n"
        "}\n"
        "float shade = lerp(0.55, 1.0, saturate(SkyVisibility));\n"
        "OutSubsurface = through * (LeafTransColor.a * shade);\n"
        "return baseCol * shade;");
    FoliageRtPbr->Inputs.Reset();
    AddCustomIn(FoliageRtPbr, TEXT("TwoSidedSign"), TwoSidedSign, 0);
    AddCustomIn(FoliageRtPbr, TEXT("LeafFrontColor"), LeafFrontColor, 5);
    AddCustomIn(FoliageRtPbr, TEXT("LeafBackColor"), LeafBackColor, 5);
    AddCustomIn(FoliageRtPbr, TEXT("LeafDeadColor"), LeafDeadColor, 5);
    AddCustomIn(FoliageRtPbr, TEXT("LeafTransColor"), LeafTransColor, 5);
    AddCustomIn(FoliageRtPbr, TEXT("Phase"), Phase, 5);
    AddCustomIn(FoliageRtPbr, TEXT("AxisSeed"), CustomWithered, 0);
    AddCustomIn(FoliageRtPbr, TEXT("SkyVisibility"), CustomSkyVis, 0);
    AddCustomIn(FoliageRtPbr, TEXT("IsFlowerOrgan"), IsFlowerOrgan, 0);
    FoliageRtPbr->AdditionalOutputs.Reset();
    {
        FCustomOutput OutSss;
        OutSss.OutputName = TEXT("OutSubsurface");
        OutSss.OutputType = CMOT_Float3;
        FoliageRtPbr->AdditionalOutputs.Add(OutSss);
    }
    FoliageRtPbr->RebuildOutputs();

    // Lightweight Vulkan RT-safe AnyHit OpacityMask (single explicit-LOD mip tap, zero warp/edge_cut/fwidth).
    auto* LeafRtMask = AddExpr<UMaterialExpressionCustom>(Mat);
    LeafRtMask->Description = TEXT("TelperionFoliageRayTracingMask");
    LeafRtMask->OutputType = CMOT_Float1;
    LeafRtMask->IncludeFilePaths.Add(GrowthUsh);
    LeafRtMask->IncludeFilePaths.Add(CanonicalMaterialMathUsh);
    LeafRtMask->Code = FString(TEXT("if (IsFlowerOrgan > 0.5) { return 1.0; }\n")) + LeafShedHlsl + FString(TEXT(
        "if (shed || TelperionGrowthScale(GrowthCohort, SeasonLeafParams.z) <= 0.001) return 0.0;\n"
        "float2 uv = float2(UV0.x, 0.5 + 0.5 * UV0.y);\n"
        "float rawField = LeafAtlasB.SampleLevel(LeafAtlasBSampler, uv, 2.0).z;\n"
        "return step(0.45, rawField);"));
    LeafRtMask->Inputs.Reset();
    AddCustomIn(LeafRtMask, TEXT("GrowthCohort"), GrowthCohort, 0);
    AddCustomIn(LeafRtMask, TEXT("SeasonLeafParams"), SeasonLeafParams, 5);
    AddCustomIn(LeafRtMask, TEXT("Phase"), Phase, 5);
    AddCustomIn(LeafRtMask, TEXT("Sky"), CustomSkyVis, 0);
    AddCustomIn(LeafRtMask, TEXT("AxisSeed"), CustomWithered, 0);
    AddCustomIn(LeafRtMask, TEXT("UV0"), UV0, 0);
    AddCustomIn(LeafRtMask, TEXT("LeafAtlasB"), LeafAtlasBParam, 0);
    AddCustomIn(LeafRtMask, TEXT("IsFlowerOrgan"), IsFlowerOrgan, 0);

    auto* RtFolRough = AddExpr<UMaterialExpressionConstant>(Mat);
    RtFolRough->R = 0.62f;
    auto* RtFolSpec = AddExpr<UMaterialExpressionConstant>(Mat);
    RtFolSpec->R = 0.25f;
    auto* RtFolAO = AddExpr<UMaterialExpressionConstant>(Mat);
    RtFolAO->R = 1.0f;

    UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
    EditorData->BaseColor.Connect(0, MakeRtSwitch(FoliagePbr, 0, FoliageRtPbr, 0));
    EditorData->Normal.Connect(0, MakeRtSwitch(FoliagePbr, 1, LeafVertNrmWS, 0));
    EditorData->SubsurfaceColor.Connect(0, MakeRtSwitch(FoliagePbr, 2, FoliageRtPbr, 1));
    EditorData->Roughness.Connect(0, MakeRtSwitch(FoliagePbr, 3, RtFolRough, 0));
    EditorData->Specular.Connect(0, MakeRtSwitch(FoliagePbr, 4, RtFolSpec, 0));
    EditorData->AmbientOcclusion.Connect(0, MakeRtSwitch(FoliagePbr, 5, RtFolAO, 0));
    EditorData->OpacityMask.Connect(0, MakeRtSwitch(LeafMaskExpr, 0, LeafRtMask, 0));
    EditorData->WorldPositionOffset.Connect(0, WpoExpr);

    Mat->PreEditChange(nullptr);
    Mat->PostEditChange();
}

void FTelperionDefaultMaterials::PopulateDefaultFoliageRtMaterial(UMaterial* Mat)
{
    if (!Mat)
    {
        return;
    }

    Mat->MaterialDomain = MD_Surface;
    Mat->BlendMode = BLEND_Opaque;
    Mat->SetShadingModel(MSM_TwoSidedFoliage);
    Mat->TwoSided = true;
    Mat->bAlwaysEvaluateWorldPositionOffset = false;

    auto* LeafRtColor = AddVecParam(Mat, TEXT("LeafRtColor"), FLinearColor(0.14f, 0.28f, 0.07f, 1.0f));
    auto* LeafRtSubsurface = AddVecParam(Mat, TEXT("LeafRtSubsurfaceColor"), FLinearColor(0.14f, 0.30f, 0.04f, 1.0f));
    auto* RtRough = AddExpr<UMaterialExpressionConstant>(Mat);
    RtRough->R = 0.65f;
    auto* RtSpec = AddExpr<UMaterialExpressionConstant>(Mat);
    RtSpec->R = 0.18f;

    UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
    EditorData->BaseColor.Connect(0, LeafRtColor);
    EditorData->SubsurfaceColor.Connect(0, LeafRtSubsurface);
    EditorData->Roughness.Connect(0, RtRough);
    EditorData->Specular.Connect(0, RtSpec);

    Mat->PreEditChange(nullptr);
    Mat->PostEditChange();
}

void FTelperionDefaultMaterials::PopulateDefaultCutWoodMaterial(UMaterial* Mat, UTexture2D* IdentityPoseTex)
{
    if (!Mat || !IdentityPoseTex)
    {
        return;
    }
    Mat->MaterialDomain = MD_Surface;
    Mat->BlendMode = BLEND_Opaque;
    Mat->SetShadingModel(MSM_DefaultLit);
    Mat->TwoSided = false;
    Mat->bTangentSpaceNormal = false;
    Mat->bAlwaysEvaluateWorldPositionOffset = false;

    // The vertices' UVs are PackCuts' (TelperionWoodDraft.cpp).
    auto AddUV = [Mat](int32 Index)
    {
        auto* UV = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
        UV->CoordinateIndex = Index;
        return UV;
    };
    UMaterialExpression* UV0 = AddUV(0);
    UMaterialExpression* UV1 = AddUV(1);
    UMaterialExpression* UV2 = AddUV(2);
    UMaterialExpression* UV3 = AddUV(3);
    auto AddMask = [Mat](UMaterialExpression* From, bool bSecond)
    {
        auto* Mask = AddExpr<UMaterialExpressionComponentMask>(Mat);
        Mask->R = !bSecond;
        Mask->G = bSecond;
        Mask->B = false;
        Mask->A = false;
        Mask->Input.Connect(0, From);
        return Mask;
    };
    auto* VertColor = AddExpr<UMaterialExpressionVertexColor>(Mat);
    auto* VertNormalWS = AddExpr<UMaterialExpressionVertexNormalWS>(Mat);
    auto AddTurn = [Mat](UMaterialExpression* From, EMaterialVectorCoordTransformSource Source, EMaterialVectorCoordTransform To)
    {
        auto* Turn = AddExpr<UMaterialExpressionTransform>(Mat);
        Turn->TransformSourceType = Source;
        Turn->TransformType = To;
        Turn->Input.Connect(0, From);
        return Turn;
    };
    // The wood is grown in the tree's own space, so it is asked for where the vertex was before the wind.
    auto* LocalPos = AddExpr<UMaterialExpressionLocalPosition>(Mat);
    LocalPos->LocalOrigin = ELocalPositionOrigin::Primitive;
    LocalPos->IncludedOffsets = EPositionIncludedOffsets::ExcludeOffsets;
    auto* Rest = AddExpr<UMaterialExpressionVertexInterpolator>(Mat);
    Rest->Input.Connect(0, LocalPos);
    auto* CutRows = AddLinearTexParam(Mat, TEXT("CutRows"), IdentityPoseTex);

    auto* NormalIn = AddTurn(VertNormalWS, TRANSFORMSOURCE_World, TRANSFORM_Local);
    auto* GraphVersion = AddScalarParam(Mat, MaterialGraphVersionParamName, CurrentCutWoodMaterialGraphVersion);
    // The pixel's two sides on the wood come from its neighbours. A ray has none: its hit is 3 mm square on the face.
    auto AddWood = [&](const TCHAR* Name, const TCHAR* Pixel)
    {
        auto* Wood = AddExpr<UMaterialExpressionCustom>(Mat);
        Wood->Description = Name;
        Wood->OutputType = CMOT_Float3;
        Wood->IncludeFilePaths.Add(CutWoodUsh);
        Wood->Code = FString::Printf(TEXT(
            "float side = UV3.x < 0.0 ? -1.0 : 1.0;\n"
            "float3 rest = float3(-RestCm.y, RestCm.z, RestCm.x) * 0.01;\n"
            "float3 form = side * float3(-NormalLS.y, NormalLS.z, NormalLS.x);\n"
            "%s"
            "float4x4 look = tree_cut(CutRows, float3(UV0, UV1.x), rest, form, dx, dy, VertexColor.rgb);\n"
            "float3 looks = side * look[1].xyz;\n"
            "OutNormalLS = float3(looks.z, -looks.x, looks.y);\n"
            "OutRoughness = look[0].w;\n"
            "return saturate(look[0].xyz + 0.0 * GraphVersion);"), Pixel);
        Wood->Inputs.Reset();
        AddCustomIn(Wood, TEXT("CutRows"), CutRows, 0);
        AddCustomIn(Wood, TEXT("UV0"), UV0, 0);
        AddCustomIn(Wood, TEXT("UV1"), UV1, 0);
        AddCustomIn(Wood, TEXT("UV3"), UV3, 0);
        AddCustomIn(Wood, TEXT("RestCm"), Rest, 0);
        AddCustomIn(Wood, TEXT("NormalLS"), NormalIn, 0);
        AddCustomIn(Wood, TEXT("VertexColor"), VertColor, 0);
        AddCustomIn(Wood, TEXT("GraphVersion"), GraphVersion, 0);
        Wood->AdditionalOutputs.Reset();
        FCustomOutput OutN;
        OutN.OutputName = TEXT("OutNormalLS");
        OutN.OutputType = CMOT_Float3;
        Wood->AdditionalOutputs.Add(OutN);
        FCustomOutput OutR;
        OutR.OutputName = TEXT("OutRoughness");
        OutR.OutputType = CMOT_Float1;
        Wood->AdditionalOutputs.Add(OutR);
        Wood->RebuildOutputs();
        return Wood;
    };
    auto* Wood = AddWood(TEXT("TelperionCutWood"), TEXT("float3 dx = ddx(rest), dy = ddy(rest);\n"));
    auto* RtWood = AddWood(TEXT("TelperionCutWoodRayTraced"), TEXT(
        "float3 dx = 0.003 * normalize(cross(form, abs(form.y) < 0.9 ? float3(0.0, 1.0, 0.0) : float3(1.0, 0.0, 0.0)));\n"
        "float3 dy = cross(normalize(form), dx);\n"));
    auto AddRtSwitch = [&](int32 Output)
    {
        auto* Switch = AddExpr<UMaterialExpressionRayTracingQualitySwitch>(Mat);
        Switch->Normal.Connect(Output, Wood);
        Switch->RayTraced.Connect(Output, RtWood);
        return Switch;
    };
    auto* NormalLS = AddExpr<UMaterialExpressionComponentMask>(Mat);
    NormalLS->R = NormalLS->G = NormalLS->B = true;
    NormalLS->A = false;
    NormalLS->Input.Connect(0, AddRtSwitch(1));

    UMaterialExpressionCustom* Wind = BuildLimbPoseWPO(
        Mat, IdentityPoseTex, AddMask(UV1, true), 0, nullptr, nullptr, nullptr, UV2);
    auto* CamRelPos = AddExpr<UMaterialExpressionWorldPosition>(Mat);
    CamRelPos->WorldPositionShaderOffset = WPT_CameraRelativeNoOffsets;
    // Older wood where two limbs share a cut is drawn over the younger, a hair nearer on the same line of sight.
    auto* Nearer = AddExpr<UMaterialExpressionCustom>(Mat);
    Nearer->Description = TEXT("TelperionOlderWoodNearer");
    Nearer->OutputType = CMOT_Float3;
    Nearer->Code = TEXT(
        "float3 at = CamRelPosNoOff + Wind;\n"
        "float far = max(length(at), 0.001);\n"
        "return Wind - at * min(Years * (0.002 / far + 0.00001), 0.5);");
    Nearer->Inputs.Reset();
    AddCustomIn(Nearer, TEXT("Wind"), Wind, 0);
    AddCustomIn(Nearer, TEXT("CamRelPosNoOff"), CamRelPos, 0);
    AddCustomIn(Nearer, TEXT("Years"), AddMask(UV3, true), 0);

    UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
    EditorData->BaseColor.Connect(0, AddRtSwitch(0));
    EditorData->Normal.Connect(0, AddTurn(NormalLS, TRANSFORMSOURCE_Local, TRANSFORM_World));
    EditorData->Roughness.Connect(0, AddRtSwitch(2));
    EditorData->AmbientOcclusion.Connect(0, AddMask(UV2, true));
    EditorData->WorldPositionOffset.Connect(0, Nearer);

    Mat->PreEditChange(nullptr);
    Mat->PostEditChange();
}

bool FTelperionDefaultMaterials::EnsureEngineCompatiblePluginAssets()
{
    UTexture2D* IdentityTex = LoadPackagedDefaultAsset<UTexture2D>(IdentityPoseAssetPath, GameIdentityPoseAssetPath);
    UMaterialInterface* BarkMat = LoadPackagedDefaultBarkMaterial();
    UMaterialInterface* FolMat = LoadPackagedDefaultFoliageMaterial();
    UMaterialInterface* FolRtMat = LoadPackagedDefaultAsset<UMaterialInterface>(DefaultFoliageRtAssetPath, GameDefaultFoliageRtAssetPath);

    UMaterialInterface* CutMat = LoadPackagedDefaultCutWoodMaterial();

    if (IdentityTex && BarkMat && FolMat && FolRtMat && CutMat)
    {
        RegisterCookedDefaults(IdentityTex, BarkMat, FolMat, FolRtMat, CutMat);
        return true;
    }

    if (!FPackageName::MountPointExists(TEXT("/Game/")))
    {
        RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
        return false;
    }

    const FString TargetFolder = TEXT("/Game/TelperionDefaults");
    FString FolderProbeFile;
    if (!FPackageName::TryConvertLongPackageNameToFilename(
            TargetFolder + TEXT("/T_TelperionIdentityLimbPose"),
            FolderProbeFile,
            FPackageName::GetAssetPackageExtension()))
    {
        RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
        return false;
    }
    IFileManager::Get().MakeDirectory(*FPaths::GetPath(FolderProbeFile), true);

    auto PrepareFreshPackage = [](const FString& LongPkgName) -> UPackage*
    {
        if (UPackage* Existing = FindPackage(nullptr, *LongPkgName))
        {
            ResetLoaders(Existing);
        }
        return CreatePackage(*LongPkgName);
    };

    auto ResetMaterialGraph = [](UMaterial* Mat)
    {
        if (!Mat)
        {
            return;
        }
        Mat->GetExpressionCollection().Empty();
        UMaterialEditorOnlyData* ED = Mat->GetEditorOnlyData();
        ED->BaseColor.Expression = nullptr;
        ED->Normal.Expression = nullptr;
        ED->Roughness.Expression = nullptr;
        ED->Specular.Expression = nullptr;
        ED->AmbientOcclusion.Expression = nullptr;
        ED->SubsurfaceColor.Expression = nullptr;
        ED->OpacityMask.Expression = nullptr;
        ED->WorldPositionOffset.Expression = nullptr;
    };

    auto SavePkg = [](UPackage* Pkg, UObject* Obj) -> bool
    {
        FString File;
        if (!FPackageName::TryConvertLongPackageNameToFilename(
                Pkg->GetName(), File, FPackageName::GetAssetPackageExtension()))
        {
            return false;
        }
        if (IFileManager::Get().FileExists(*File) && IFileManager::Get().IsReadOnly(*File))
        {
            return false;
        }
        FSavePackageArgs Args;
        Args.TopLevelFlags = RF_Public | RF_Standalone;
        Args.SaveFlags = SAVE_NoError;
        return UPackage::SavePackage(Pkg, Obj, *File, Args);
    };

    if (IdentityTex && IdentityTex->GetSizeY() != PoseTextureRows)
    {
        IdentityTex = nullptr;
    }
    if (!IdentityTex)
    {
        UPackage* TexPkg = PrepareFreshPackage(TargetFolder + TEXT("/T_TelperionIdentityLimbPose"));
        UTexture2D* NewTex = NewObject<UTexture2D>(
            TexPkg, TEXT("T_TelperionIdentityLimbPose"), RF_Public | RF_Standalone);
        NewTex->SRGB = false;
        NewTex->CompressionSettings = TC_HDR_F32;
        NewTex->Filter = TF_Nearest;
        NewTex->AddressX = TA_Clamp;
        NewTex->AddressY = TA_Clamp;
        NewTex->LODGroup = TEXTUREGROUP_Pixels2D;
        NewTex->NeverStream = true;
        NewTex->MipGenSettings = TMGS_NoMipmaps;
        float IdentityPixels[PoseTextureRows * 4];
        FillIdentityPosePixels(IdentityPixels);
        NewTex->Source.Init(
            1, PoseTextureRows, 1, 1, TSF_RGBA32F,
            reinterpret_cast<const uint8*>(IdentityPixels));
        NewTex->PostEditChange();
        if (!SavePkg(TexPkg, NewTex))
        {
            RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
            return false;
        }
        IdentityTex = NewTex;
    }

    if (!BarkMat)
    {
        UPackage* BarkPkg = PrepareFreshPackage(TargetFolder + TEXT("/M_TelperionDefaultBark"));
        UMaterial* NewBark = FindObject<UMaterial>(BarkPkg, TEXT("M_TelperionDefaultBark"));
        if (!NewBark)
        {
            NewBark = NewObject<UMaterial>(
                BarkPkg, TEXT("M_TelperionDefaultBark"), RF_Public | RF_Standalone);
        }
        else
        {
            ResetMaterialGraph(NewBark);
        }
        PopulateDefaultBarkMaterial(NewBark, IdentityTex);
        if (!SavePkg(BarkPkg, NewBark))
        {
            RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
            return false;
        }
        BarkMat = NewBark;
    }

    if (!FolMat)
    {
        UPackage* FolPkg = PrepareFreshPackage(TargetFolder + TEXT("/M_TelperionDefaultFoliage"));
        UMaterial* NewFol = FindObject<UMaterial>(FolPkg, TEXT("M_TelperionDefaultFoliage"));
        if (!NewFol)
        {
            NewFol = NewObject<UMaterial>(
                FolPkg, TEXT("M_TelperionDefaultFoliage"), RF_Public | RF_Standalone);
        }
        else
        {
            ResetMaterialGraph(NewFol);
        }
        PopulateDefaultFoliageMaterial(NewFol, IdentityTex);
        if (!SavePkg(FolPkg, NewFol))
        {
            RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
            return false;
        }
        FolMat = NewFol;
    }

    if (!FolRtMat)
    {
        UPackage* FolRtPkg = PrepareFreshPackage(TargetFolder + TEXT("/M_TelperionDefaultFoliageRt"));
        UMaterial* NewFolRt = FindObject<UMaterial>(FolRtPkg, TEXT("M_TelperionDefaultFoliageRt"));
        if (!NewFolRt)
        {
            NewFolRt = NewObject<UMaterial>(
                FolRtPkg, TEXT("M_TelperionDefaultFoliageRt"), RF_Public | RF_Standalone);
        }
        else
        {
            ResetMaterialGraph(NewFolRt);
        }
        PopulateDefaultFoliageRtMaterial(NewFolRt);
        if (SavePkg(FolRtPkg, NewFolRt))
        {
            FolRtMat = NewFolRt;
        }
    }

    if (!CutMat)
    {
        UPackage* CutPkg = PrepareFreshPackage(TargetFolder + TEXT("/M_TelperionDefaultCutWood"));
        UMaterial* NewCut = FindObject<UMaterial>(CutPkg, TEXT("M_TelperionDefaultCutWood"));
        if (!NewCut)
        {
            NewCut = NewObject<UMaterial>(CutPkg, TEXT("M_TelperionDefaultCutWood"), RF_Public | RF_Standalone);
        }
        else
        {
            ResetMaterialGraph(NewCut);
        }
        PopulateDefaultCutWoodMaterial(NewCut, IdentityTex);
        if (SavePkg(CutPkg, NewCut))
        {
            CutMat = NewCut;
        }
    }

    RegisterCookedDefaults(IdentityTex, BarkMat, FolMat, FolRtMat, CutMat);
    return IdentityTex != nullptr && BarkMat != nullptr && FolMat != nullptr && CutMat != nullptr;
}

void FTelperionDefaultMaterials::EnsureCookableDefaultsForOuter(
    UObject* InOuter,
    TObjectPtr<UTexture2D>& InOutIdentityTex,
    TObjectPtr<UMaterialInterface>& InOutBarkMat,
    TObjectPtr<UMaterialInterface>& InOutFoliageMat,
    TObjectPtr<UMaterialInterface>* InOutFoliageRtMat,
    TObjectPtr<UMaterialInterface>* InOutCutWoodMat
)
{
    if (!InOuter)
    {
        return;
    }
    if (InOutIdentityTex && InOutIdentityTex->GetSizeY() != PoseTextureRows)
    {
        InOutIdentityTex = nullptr;
    }
    if (!InOutIdentityTex)
    {
        if (UTexture2D* ExistingTex = FindObject<UTexture2D>(InOuter, TEXT("T_TelperionIdentityLimbPose_Cooked")))
        {
            if (ExistingTex->GetSizeY() == PoseTextureRows)
            {
                InOutIdentityTex = ExistingTex;
            }
        }
        if (!InOutIdentityTex)
        {
            UTexture2D* Tex = NewObject<UTexture2D>(
                InOuter, TEXT("T_TelperionIdentityLimbPose_Cooked"), RF_Public);
            Tex->SRGB = false;
            Tex->CompressionSettings = TC_HDR_F32;
            Tex->Filter = TF_Nearest;
            Tex->AddressX = TA_Clamp;
            Tex->AddressY = TA_Clamp;
            Tex->LODGroup = TEXTUREGROUP_Pixels2D;
            Tex->NeverStream = true;
            Tex->MipGenSettings = TMGS_NoMipmaps;
            float IdentityPixels[PoseTextureRows * 4];
            FillIdentityPosePixels(IdentityPixels);
            Tex->Source.Init(
                1, PoseTextureRows, 1, 1, TSF_RGBA32F,
                reinterpret_cast<const uint8*>(IdentityPixels));
            Tex->PostEditChange();
            InOutIdentityTex = Tex;
        }
    }

    if (InOutBarkMat && !IsCurrentPathBBarkMaterial(InOutBarkMat.Get()))
    {
        InOutBarkMat = nullptr;
    }
    if (InOutFoliageMat && !IsCurrentPathBFoliageMaterial(InOutFoliageMat.Get()))
    {
        InOutFoliageMat = nullptr;
    }

    if (!InOutBarkMat && InOutIdentityTex)
    {
        UMaterial* Bark = FindObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultBark_Cooked"));
        if (!Bark || !IsCurrentPathBBarkMaterial(Bark))
        {
            if (!Bark)
            {
                Bark = NewObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultBark_Cooked"), RF_Public);
            }
            else
            {
                Bark->GetExpressionCollection().Empty();
            }
            PopulateDefaultBarkMaterial(Bark, InOutIdentityTex.Get());
        }
        InOutBarkMat = Bark;
    }
    if (!InOutFoliageMat && InOutIdentityTex)
    {
        UMaterial* Fol = FindObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultFoliage_Cooked"));
        if (!Fol || !IsCurrentPathBFoliageMaterial(Fol))
        {
            if (!Fol)
            {
                Fol = NewObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultFoliage_Cooked"), RF_Public);
            }
            else
            {
                Fol->GetExpressionCollection().Empty();
            }
            PopulateDefaultFoliageMaterial(Fol, InOutIdentityTex.Get());
        }
        InOutFoliageMat = Fol;
    }
    if (InOutFoliageRtMat)
    {
        if (*InOutFoliageRtMat && !IsCurrentPathBFoliageRtMaterial(InOutFoliageRtMat->Get()))
        {
            *InOutFoliageRtMat = nullptr;
        }
        if (!*InOutFoliageRtMat)
        {
            UMaterial* FolRt = FindObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultFoliageRt_Cooked"));
            if (!FolRt || !IsCurrentPathBFoliageRtMaterial(FolRt))
            {
                if (!FolRt)
                {
                    FolRt = NewObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultFoliageRt_Cooked"), RF_Public);
                }
                else
                {
                    FolRt->GetExpressionCollection().Empty();
                }
                PopulateDefaultFoliageRtMaterial(FolRt);
            }
            *InOutFoliageRtMat = FolRt;
        }
    }
    if (InOutCutWoodMat && InOutIdentityTex && !IsCurrentCutWoodMaterial(InOutCutWoodMat->Get()))
    {
        UMaterial* Cut = FindObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultCutWood_Cooked"));
        if (!IsCurrentCutWoodMaterial(Cut))
        {
            if (!Cut)
            {
                Cut = NewObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultCutWood_Cooked"), RF_Public);
            }
            else
            {
                Cut->GetExpressionCollection().Empty();
            }
            PopulateDefaultCutWoodMaterial(Cut, InOutIdentityTex.Get());
        }
        *InOutCutWoodMat = Cut;
    }
}
#endif // WITH_EDITOR

void FTelperionDefaultMaterials::RegisterCookedDefaults(
    UTexture2D* InIdentityTex,
    UMaterialInterface* InBarkMat,
    UMaterialInterface* InFoliageMat,
    UMaterialInterface* InFoliageRtMat,
    UMaterialInterface* InCutWoodMat
)
{
    auto ShouldUpgrade = [](const UObject* Current, const UObject* Candidate) -> bool
    {
        if (!Candidate || Candidate->GetOutermost() == GetTransientPackage())
        {
            return false;
        }
        return !Current || Current->GetOutermost() == GetTransientPackage();
    };
    if (ShouldUpgrade(GIdentityPoseTexture.Get(), InIdentityTex))
    {
        GIdentityPoseTexture.Reset(InIdentityTex);
    }
    if (ShouldUpgrade(GDefaultBarkMaterial.Get(), InBarkMat))
    {
        GDefaultBarkMaterial.Reset(InBarkMat);
    }
    if (ShouldUpgrade(GDefaultFoliageMaterial.Get(), InFoliageMat))
    {
        GDefaultFoliageMaterial.Reset(InFoliageMat);
    }
    if (ShouldUpgrade(GDefaultFoliageRtMaterial.Get(), InFoliageRtMat))
    {
        GDefaultFoliageRtMaterial.Reset(InFoliageRtMat);
    }
    if (ShouldUpgrade(GDefaultCutWoodMaterial.Get(), InCutWoodMat))
    {
        GDefaultCutWoodMaterial.Reset(InCutWoodMat);
    }
}

UTexture2D* FTelperionDefaultMaterials::LoadPackagedIdentityPoseTexture()
{
    return LoadPackagedDefaultAsset<UTexture2D>(IdentityPoseAssetPath, GameIdentityPoseAssetPath);
}

UMaterialInterface* FTelperionDefaultMaterials::LoadPackagedDefaultBarkMaterial()
{
    return LoadPackagedDefaultAsset<UMaterialInterface>(
        DefaultBarkAssetPath, GameDefaultBarkAssetPath, IsCurrentPathBBarkMaterial);
}

UMaterialInterface* FTelperionDefaultMaterials::LoadPackagedDefaultFoliageMaterial()
{
    return LoadPackagedDefaultAsset<UMaterialInterface>(
        DefaultFoliageAssetPath, GameDefaultFoliageAssetPath, IsCurrentPathBFoliageMaterial);
}

UMaterialInterface* FTelperionDefaultMaterials::LoadPackagedDefaultFoliageRtMaterial()
{
    return LoadPackagedDefaultAsset<UMaterialInterface>(DefaultFoliageRtAssetPath, GameDefaultFoliageRtAssetPath);
}

UMaterialInterface* FTelperionDefaultMaterials::LoadPackagedDefaultCutWoodMaterial()
{
    return LoadPackagedDefaultAsset<UMaterialInterface>(
        DefaultCutWoodAssetPath, GameDefaultCutWoodAssetPath, IsCurrentCutWoodMaterial);
}

UTexture2D* FTelperionDefaultMaterials::GetIdentityPoseTexture()
{
    if (!GIdentityPoseTexture.IsValid())
    {
        if (UTexture2D* PackagedTex = LoadPackagedIdentityPoseTexture())
        {
            GIdentityPoseTexture.Reset(PackagedTex);
            return GIdentityPoseTexture.Get();
        }

        UTexture2D* Tex = UTexture2D::CreateTransient(
            1, PoseTextureRows, PF_A32B32G32R32F, TEXT("TelperionIdentityLimbPoseTex"));
        if (Tex)
        {
            Tex->SRGB = false;
            Tex->CompressionSettings = TC_HDR_F32;
            Tex->Filter = TF_Nearest;
            Tex->AddressX = TA_Clamp;
            Tex->AddressY = TA_Clamp;
            Tex->LODGroup = TEXTUREGROUP_Pixels2D;
            Tex->NeverStream = true;
#if WITH_EDITORONLY_DATA
            Tex->MipGenSettings = TMGS_NoMipmaps;
#endif
            if (FTexturePlatformData* PlatformData = Tex->GetPlatformData())
            {
                if (PlatformData->Mips.Num() > 0)
                {
                    FTexture2DMipMap& Mip = PlatformData->Mips[0];
                    if (void* Data = Mip.BulkData.Lock(LOCK_READ_WRITE))
                    {
                        float IdentityPixels[PoseTextureRows * 4];
                        FillIdentityPosePixels(IdentityPixels);
                        FMemory::Memcpy(Data, IdentityPixels, sizeof(IdentityPixels));
                        Mip.BulkData.Unlock();
                    }
                }
            }
            Tex->UpdateResource();
            GIdentityPoseTexture.Reset(Tex);
        }
    }
    return GIdentityPoseTexture.Get();
}

namespace
{
    /** The share of a leaf atlas inside the blade's outline. */
    float LeafMapCoverage(const TelperionBakedMapsView& View)
    {
        if (!View.atlas_b || View.edge == 0u || View.total_bytes < View.edge * View.edge * 4u)
        {
            return 1.0f;
        }
        const uint32 Stride = FMath::Max(1u, View.edge / 256u);
        uint64 Inside = 0u;
        uint64 Total = 0u;
        for (uint32 y = 0u; y < View.edge; y += Stride)
        {
            const uint8* Row = View.atlas_b + static_cast<size_t>(y) * View.edge * 4u;
            for (uint32 x = 0u; x < View.edge; x += Stride)
            {
                Inside += Row[static_cast<size_t>(x) * 4u + 2u] >= 128u ? 1u : 0u;
                ++Total;
            }
        }
        return FMath::Clamp(static_cast<float>(Inside) / static_cast<float>(Total), 0.15f, 1.0f);
    }

    /** What one kind of atlas is baked, cached and sampled with. */
    struct FAtlasKind
    {
        TMap<uint64, FCachedAtlasEntry>& Cache;
        TelperionStatus (*Bake)(const TelperionMesh*, uint32, uint32, TelperionBakedMaps**);
        TextureAddress Address;
        const TCHAR* Name;
        bool bLeaf;

        FTelperionBakedMaps BakeMaps(const TelperionMesh* Mesh) const
        {
            TelperionBakedMaps* Raw = nullptr;
            if (Mesh && Bake(Mesh, 0u, 1u, &Raw) != TELPERION_OK)
            {
                UE_LOG(LogTelperion, Warning, TEXT("Baking the %s atlas failed: %s"), Name, *FTelperionSession::LastError());
            }
            return FTelperionBakedMaps(Raw);
        }

        FTelperionBakedMaps BakeOnce(const TelperionMesh* Mesh, uint64 Hash, float& OutCoverage) const
        {
            {
                FScopeLock Lock(&GAtlasLock);
                if (const FCachedAtlasEntry* Found = Hash != 0ull ? Cache.Find(Hash) : nullptr)
                {
                    OutCoverage = Found->AlphaCoverage;
                    return FTelperionBakedMaps();
                }
            }
            FTelperionBakedMaps Maps = BakeMaps(Mesh);
            TelperionBakedMapsView View{};
            OutCoverage = bLeaf && telperion_baked_maps_view(Maps.Get(), &View) == TELPERION_OK ? LeafMapCoverage(View) : 1.0f;
            return Maps;
        }

        FTelperionAtlasTexturePair Textures(const TelperionMesh* Mesh, uint64 Hash, FTelperionBakedMaps Maps) const
        {
            FTelperionAtlasTexturePair Out;
            const FCachedAtlasEntry* Found = Hash != 0ull ? Cache.Find(Hash) : nullptr;
            if (Found && Found->AtlasA.IsValid() && Found->AtlasB.IsValid())
            {
                Out.AtlasA = Found->AtlasA.Get();
                Out.AtlasB = Found->AtlasB.Get();
                Out.AlphaCoverage = Found->AlphaCoverage;
                return Out;
            }
            if (!Maps.IsValid())
            {
                Maps = BakeMaps(Mesh);
            }
            TelperionBakedMapsView View{};
            if (telperion_baked_maps_view(Maps.Get(), &View) != TELPERION_OK)
            {
                return Out;
            }
            UTexture2D* TexA = CreateRuntimeLinearMipAtlas(View.edge, View.mip_count, View.atlas_a, View.total_bytes,
                Address, *FString::Printf(TEXT("Telperion%sAtlasA"), Name));
            UTexture2D* TexB = CreateRuntimeLinearMipAtlas(View.edge, View.mip_count, View.atlas_b, View.total_bytes,
                Address, *FString::Printf(TEXT("Telperion%sAtlasB"), Name));
            if (!TexA || !TexB)
            {
                return Out;
            }
            Out = { TexA, TexB, bLeaf ? LeafMapCoverage(View) : 1.0f };
            const uint64 Key = View.param_hash != 0ull ? View.param_hash : Hash;
            FScopeLock Lock(&GAtlasLock);
            PruneExpiredAtlasCache(Cache);
            Cache.Add(Key, FCachedAtlasEntry{ TexA, TexB, Out.AlphaCoverage });
            UE_LOG(LogTelperion, Log, TEXT("Synthesized runtime Path B %s atlas (%ux%u, %u mips, cov=%.3f, hash=0x%016llx)."),
                Name, View.edge, View.edge, View.mip_count, Out.AlphaCoverage, static_cast<unsigned long long>(Key));
            return Out;
        }
    };

    const FAtlasKind GBarkAtlases{ GBarkAtlasCache, &telperion_bake_bark_maps, TA_Wrap, TEXT("Bark"), false };
    const FAtlasKind GLeafAtlases{ GLeafAtlasCache, &telperion_bake_leaf_maps, TA_Clamp, TEXT("Leaf"), true };
}

FTelperionBakedMaps FTelperionDefaultMaterials::BakeBarkMapsOnce(const TelperionMesh* Mesh, uint64 BarkParamHash)
{
    float Coverage = 1.0f;
    return GBarkAtlases.BakeOnce(Mesh, BarkParamHash, Coverage);
}

FTelperionBakedMaps FTelperionDefaultMaterials::BakeLeafMapsOnce(
    const TelperionMesh* Mesh, uint64 LeafParamHash, float& OutAlphaCoverage)
{
    return GLeafAtlases.BakeOnce(Mesh, LeafParamHash, OutAlphaCoverage);
}

FTelperionAtlasTexturePair FTelperionDefaultMaterials::GetOrBakeBarkAtlases(const TelperionMesh* Mesh, uint64 BarkParamHash)
{
    return BarkAtlasesFrom(FTelperionBakedMaps(), Mesh, BarkParamHash);
}

FTelperionAtlasTexturePair FTelperionDefaultMaterials::GetOrBakeLeafAtlases(const TelperionMesh* Mesh, uint64 LeafParamHash)
{
    return LeafAtlasesFrom(FTelperionBakedMaps(), Mesh, LeafParamHash);
}

FTelperionAtlasTexturePair FTelperionDefaultMaterials::BarkAtlasesFrom(
    FTelperionBakedMaps&& Maps, const TelperionMesh* Mesh, uint64 BarkParamHash)
{
    return GBarkAtlases.Textures(Mesh, BarkParamHash, MoveTemp(Maps));
}

FTelperionAtlasTexturePair FTelperionDefaultMaterials::LeafAtlasesFrom(
    FTelperionBakedMaps&& Maps, const TelperionMesh* Mesh, uint64 LeafParamHash)
{
    return GLeafAtlases.Textures(Mesh, LeafParamHash, MoveTemp(Maps));
}

UMaterialInterface* FTelperionDefaultMaterials::GetDefaultBarkMaterial()
{
    if (!GDefaultBarkMaterial.IsValid())
    {
        if (UMaterialInterface* PackagedMat = LoadPackagedDefaultBarkMaterial())
        {
            GDefaultBarkMaterial.Reset(PackagedMat);
            return GDefaultBarkMaterial.Get();
        }
#if WITH_EDITOR
        UMaterial* Mat = NewObject<UMaterial>(GetTransientPackage(), TEXT("M_TelperionDefaultBark"), RF_Transient);
        PopulateDefaultBarkMaterial(Mat, GetIdentityPoseTexture());
        GDefaultBarkMaterial.Reset(Mat);
#else
        return UMaterial::GetDefaultMaterial(MD_Surface);
#endif
    }
    return GDefaultBarkMaterial.Get();
}

UMaterialInterface* FTelperionDefaultMaterials::GetDefaultFoliageMaterial()
{
    if (!GDefaultFoliageMaterial.IsValid())
    {
        if (UMaterialInterface* PackagedMat = LoadPackagedDefaultFoliageMaterial())
        {
            GDefaultFoliageMaterial.Reset(PackagedMat);
            return GDefaultFoliageMaterial.Get();
        }
#if WITH_EDITOR
        UMaterial* Mat = NewObject<UMaterial>(GetTransientPackage(), TEXT("M_TelperionDefaultFoliage"), RF_Transient);
        PopulateDefaultFoliageMaterial(Mat, GetIdentityPoseTexture());
        GDefaultFoliageMaterial.Reset(Mat);
#else
        return UMaterial::GetDefaultMaterial(MD_Surface);
#endif
    }
    return GDefaultFoliageMaterial.Get();
}

UMaterialInterface* FTelperionDefaultMaterials::GetDefaultFoliageRtMaterial()
{
    if (!GDefaultFoliageRtMaterial.IsValid())
    {
        if (UMaterialInterface* PackagedMat = LoadPackagedDefaultFoliageRtMaterial())
        {
            GDefaultFoliageRtMaterial.Reset(PackagedMat);
            return GDefaultFoliageRtMaterial.Get();
        }
#if WITH_EDITOR
        UMaterial* Mat = NewObject<UMaterial>(GetTransientPackage(), TEXT("M_TelperionDefaultFoliageRt"), RF_Transient);
        PopulateDefaultFoliageRtMaterial(Mat);
        GDefaultFoliageRtMaterial.Reset(Mat);
#else
        return GetDefaultFoliageMaterial();
#endif
    }
    return GDefaultFoliageRtMaterial.Get();
}

UMaterialInterface* FTelperionDefaultMaterials::GetDefaultCutWoodMaterial()
{
    if (!GDefaultCutWoodMaterial.IsValid())
    {
        if (UMaterialInterface* PackagedMat = LoadPackagedDefaultCutWoodMaterial())
        {
            GDefaultCutWoodMaterial.Reset(PackagedMat);
            return GDefaultCutWoodMaterial.Get();
        }
#if WITH_EDITOR
        UMaterial* Mat = NewObject<UMaterial>(GetTransientPackage(), TEXT("M_TelperionDefaultCutWood"), RF_Transient);
        PopulateDefaultCutWoodMaterial(Mat, GetIdentityPoseTexture());
        GDefaultCutWoodMaterial.Reset(Mat);
#else
        return UMaterial::GetDefaultMaterial(MD_Surface);
#endif
    }
    return GDefaultCutWoodMaterial.Get();
}

void FTelperionDefaultMaterials::Shutdown()
{
    GLeafAtlasCache.Empty();
    GBarkAtlasCache.Empty();
    GDefaultCutWoodMaterial.Reset();
    GDefaultFoliageRtMaterial.Reset();
    GDefaultFoliageMaterial.Reset();
    GDefaultBarkMaterial.Reset();
    GIdentityPoseTexture.Reset();
}
