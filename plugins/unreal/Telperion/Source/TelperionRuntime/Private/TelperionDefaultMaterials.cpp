#include "TelperionDefaultMaterials.h"

#include "Engine/Texture2D.h"
#include "MaterialDomain.h"
#include "Materials/Material.h"
#include "Materials/MaterialInterface.h"
#include "MaterialShared.h"
#include "Runtime/Launch/Resources/Version.h"
#include "TextureResource.h"
#include "UObject/Package.h"
#include "UObject/StrongObjectPtr.h"

#if WITH_EDITOR
#include "HAL/FileManager.h"
#include "Materials/MaterialExpressionAppendVector.h"
#include "Materials/MaterialExpressionComponentMask.h"
#include "Materials/MaterialExpressionConstant.h"
#include "Materials/MaterialExpressionCustom.h"
#include "Materials/MaterialExpressionLocalPosition.h"
#include "Materials/MaterialExpressionMultiply.h"
#include "Materials/MaterialExpressionPerInstanceCustomData.h"
#include "Materials/MaterialExpressionScalarParameter.h"
#include "Materials/MaterialExpressionTextureCoordinate.h"
#include "Materials/MaterialExpressionTextureObjectParameter.h"
#include "Materials/MaterialExpressionTextureSample.h"
#include "Materials/MaterialExpressionVectorParameter.h"
#include "Materials/MaterialExpressionVertexColor.h"
#include "Misc/PackageName.h"
#include "Misc/Paths.h"
#include "UObject/SavePackage.h"
#endif

namespace
{
    const TCHAR* IdentityPoseAssetPath = TEXT("/Telperion/Materials/T_TelperionIdentityLimbPose.T_TelperionIdentityLimbPose");
    const TCHAR* DefaultBarkAssetPath = TEXT("/Telperion/Materials/M_TelperionDefaultBark.M_TelperionDefaultBark");
    const TCHAR* DefaultFoliageAssetPath = TEXT("/Telperion/Materials/M_TelperionDefaultFoliage.M_TelperionDefaultFoliage");

    TStrongObjectPtr<UTexture2D> GIdentityPoseTexture;
    TStrongObjectPtr<UMaterialInterface> GDefaultBarkMaterial;
    TStrongObjectPtr<UMaterialInterface> GDefaultFoliageMaterial;

#if WITH_EDITOR
    template <typename TExpr>
    TExpr* AddExpr(UMaterial* Mat)
    {
        TExpr* Expr = NewObject<TExpr>(Mat);
        Mat->GetExpressionCollection().AddExpression(Expr);
        Expr->Material = Mat;
        return Expr;
    }

    /**
     * Builds the exact O(N_limbs) GPU WorldPositionOffset subgraph reproducing
     * telperion_core::wind::LimbPose::deform from the 5-row PF_A32B32G32R32F
     * LimbPoseTex:
     *   Row 0 (v=0.1): RestPivotUE.xyz (cm), w = InvLenCm (1/L_cm)
     *   Row 1 (v=0.3): DeformedPivotUE.xyz (cm), w = Gust
     *   Row 2 (v=0.5): BaseQuatUE.xyzw (ancestor rotation)
     *   Row 3 (v=0.7): DirUE.xyz (unit rest axis), w = signed flex weight (<0 ground-anchored)
     *   Row 4 (v=0.9): BendUE.xyz (cantilever rotvec in radians)
     *
     * When LeafPivotExpr is non-null (foliage/flowers), evaluates LimbPose::deform
     * at the leaf's petiole pivot and rigidly rotates the blade offset by BaseQuat * q_tan.
     */
    UMaterialExpressionCustom* BuildLimbPoseWPO(
        UMaterial* Mat,
        UTexture2D* IdentityTex,
        UMaterialExpression* LimbIdExpr,
        int32 LimbIdOutputIndex,
        UMaterialExpression* LeafPivotExpr
    )
    {
        auto* TexParam = AddExpr<UMaterialExpressionTextureObjectParameter>(Mat);
        TexParam->ParameterName = TEXT("LimbPoseTex");
        TexParam->Texture = IdentityTex;
        TexParam->SamplerType = SAMPLERTYPE_LinearColor;

        auto* WidthParam = AddExpr<UMaterialExpressionScalarParameter>(Mat);
        WidthParam->ParameterName = TEXT("LimbPoseTexWidth");
        WidthParam->DefaultValue = 1.0f;

        auto* UExpr = AddExpr<UMaterialExpressionCustom>(Mat);
        UExpr->Description = TEXT("TelperionLimbPoseU");
        UExpr->OutputType = CMOT_Float1;
        UExpr->Code = TEXT("return (floor(LimbId + 0.5) + 0.5) / max(TexWidth, 1.0);");
        UExpr->Inputs.Reset();
        {
            FCustomInput InLimb;
            InLimb.InputName = TEXT("LimbId");
            InLimb.Input.Connect(LimbIdOutputIndex, LimbIdExpr);
            UExpr->Inputs.Add(InLimb);

            FCustomInput InWidth;
            InWidth.InputName = TEXT("TexWidth");
            InWidth.Input.Connect(0, WidthParam);
            UExpr->Inputs.Add(InWidth);
        }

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
        if (LeafPivotExpr)
        {
            WpoExpr->Code = TEXT(
                "float3 rel = LeafPivot - RestPivot.xyz;\n"
                "float proj = dot(rel, DirFlex.xyz);\n"
                "float s = saturate((DirFlex.w < 0.0 ? LeafPivot.z : proj) * RestPivot.w);\n"
                "float3 axial = DirFlex.xyz * proj;\n"
                "float3 off = rel - axial;\n"
                "float3 rvC = Bend.xyz * (0.5 * s);\n"
                "float thC = length(rvC);\n"
                "float4 qC = (thC < 1e-6) ? normalize(float4(0.5 * rvC, 1.0)) : float4(rvC * (sin(0.5 * thC) / thC), cos(0.5 * thC));\n"
                "float3 rvT = Bend.xyz * s;\n"
                "float thT = length(rvT);\n"
                "float4 qT = (thT < 1e-6) ? normalize(float4(0.5 * rvT, 1.0)) : float4(rvT * (sin(0.5 * thT) / thT), cos(0.5 * thT));\n"
                "float3 tA = 2.0 * cross(qC.xyz, axial);\n"
                "float3 rotAxial = axial + qC.w * tA + cross(qC.xyz, tA);\n"
                "float3 tO = 2.0 * cross(qT.xyz, off);\n"
                "float3 rotOff = off + qT.w * tO + cross(qT.xyz, tO);\n"
                "float3 localDef = rotAxial + rotOff;\n"
                "float3 tB = 2.0 * cross(BaseQuat.xyz, localDef);\n"
                "float3 defPivot = DefPivot.xyz + localDef + BaseQuat.w * tB + cross(BaseQuat.xyz, tB);\n"
                "float3 bladeOff = LocalPos - LeafPivot;\n"
                "float3 tL1 = 2.0 * cross(qT.xyz, bladeOff);\n"
                "float3 rL1 = bladeOff + qT.w * tL1 + cross(qT.xyz, tL1);\n"
                "float3 tL2 = 2.0 * cross(BaseQuat.xyz, rL1);\n"
                "float3 rL2 = rL1 + BaseQuat.w * tL2 + cross(BaseQuat.xyz, tL2);\n"
                "return mul((defPivot + rL2) - LocalPos, GetLocalToWorld3x3(Parameters));"
            );
        }
        else
        {
            WpoExpr->Code = TEXT(
                "float3 rel = LocalPos - RestPivot.xyz;\n"
                "float proj = dot(rel, DirFlex.xyz);\n"
                "float s = saturate((DirFlex.w < 0.0 ? LocalPos.z : proj) * RestPivot.w);\n"
                "float3 axial = DirFlex.xyz * proj;\n"
                "float3 off = rel - axial;\n"
                "float3 rvC = Bend.xyz * (0.5 * s);\n"
                "float thC = length(rvC);\n"
                "float4 qC = (thC < 1e-6) ? normalize(float4(0.5 * rvC, 1.0)) : float4(rvC * (sin(0.5 * thC) / thC), cos(0.5 * thC));\n"
                "float3 rvT = Bend.xyz * s;\n"
                "float thT = length(rvT);\n"
                "float4 qT = (thT < 1e-6) ? normalize(float4(0.5 * rvT, 1.0)) : float4(rvT * (sin(0.5 * thT) / thT), cos(0.5 * thT));\n"
                "float3 tA = 2.0 * cross(qC.xyz, axial);\n"
                "float3 rotAxial = axial + qC.w * tA + cross(qC.xyz, tA);\n"
                "float3 tO = 2.0 * cross(qT.xyz, off);\n"
                "float3 rotOff = off + qT.w * tO + cross(qT.xyz, tO);\n"
                "float3 localDef = rotAxial + rotOff;\n"
                "float3 tB = 2.0 * cross(BaseQuat.xyz, localDef);\n"
                "float3 defPos = DefPivot.xyz + localDef + BaseQuat.w * tB + cross(BaseQuat.xyz, tB);\n"
                "return mul(defPos - LocalPos, GetLocalToWorld3x3(Parameters));"
            );
        }

        WpoExpr->Inputs.Reset();
        auto AddCustomIn = [&](const TCHAR* Name, UMaterialExpression* Expr, int32 OutIdx)
        {
            FCustomInput In;
            In.InputName = Name;
            In.Input.Connect(OutIdx, Expr);
            WpoExpr->Inputs.Add(In);
        };
        AddCustomIn(TEXT("LocalPos"), LocalPos, 0);
        if (LeafPivotExpr)
        {
            AddCustomIn(TEXT("LeafPivot"), LeafPivotExpr, 0);
        }
        // Output index 5 on UMaterialExpressionTextureSample is RGBA (float4).
        AddCustomIn(TEXT("RestPivot"), SampleRest, 5);
        AddCustomIn(TEXT("DefPivot"), SampleDef, 5);
        AddCustomIn(TEXT("BaseQuat"), SampleBaseQ, 5);
        AddCustomIn(TEXT("DirFlex"), SampleDir, 5);
        AddCustomIn(TEXT("Bend"), SampleBend, 5);
        return WpoExpr;
    }
#endif // WITH_EDITOR
}

#if WITH_EDITOR
void FTelperionDefaultMaterials::PopulateDefaultBarkMaterial(UMaterial* Mat, UTexture2D* IdentityPoseTex)
{
    if (!Mat || !IdentityPoseTex)
    {
        return;
    }
    Mat->MaterialDomain = MD_Surface;
    Mat->BlendMode = BLEND_Opaque;
    Mat->SetShadingModel(MSM_DefaultLit);
    Mat->TwoSided = false;
    Mat->bAlwaysEvaluateWorldPositionOffset = true;

    auto* VertColor = AddExpr<UMaterialExpressionVertexColor>(Mat);
    auto* Roughness = AddExpr<UMaterialExpressionConstant>(Mat);
    Roughness->R = 0.86f;
    auto* Specular = AddExpr<UMaterialExpressionConstant>(Mat);
    Specular->R = 0.25f;

    // Wood stores LimbId in UV1.y.
    auto* UV1 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV1->CoordinateIndex = 1;
    auto* LimbIdMask = AddExpr<UMaterialExpressionComponentMask>(Mat);
    LimbIdMask->R = false;
    LimbIdMask->G = true;
    LimbIdMask->B = false;
    LimbIdMask->A = false;
    LimbIdMask->Input.Connect(0, UV1);

    UMaterialExpressionCustom* WpoExpr = BuildLimbPoseWPO(Mat, IdentityPoseTex, LimbIdMask, 0, nullptr);

    UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
    EditorData->BaseColor.Connect(0, VertColor);
    EditorData->Roughness.Connect(0, Roughness);
    EditorData->Specular.Connect(0, Specular);
    EditorData->WorldPositionOffset.Connect(0, WpoExpr);

    Mat->PreEditChange(nullptr);
    Mat->PostEditChange();
}

void FTelperionDefaultMaterials::PopulateDefaultFoliageMaterial(UMaterial* Mat, UTexture2D* IdentityPoseTex)
{
    if (!Mat || !IdentityPoseTex)
    {
        return;
    }
    Mat->MaterialDomain = MD_Surface;
    Mat->BlendMode = BLEND_Opaque;
    Mat->SetShadingModel(MSM_TwoSidedFoliage);
    Mat->TwoSided = true;
#if ENGINE_MAJOR_VERSION > 5 || (ENGINE_MAJOR_VERSION == 5 && ENGINE_MINOR_VERSION >= 9)
    Mat->SetMaterialUsage(MATUSAGE_InstancedStaticMeshes);
#else
    bool bNeedsRecompile = false;
    Mat->SetMaterialUsage(bNeedsRecompile, MATUSAGE_InstancedStaticMeshes);
#endif
    Mat->bAlwaysEvaluateWorldPositionOffset = true;

    auto* BaseColorParam = AddExpr<UMaterialExpressionVectorParameter>(Mat);
    BaseColorParam->ParameterName = TEXT("FoliageBaseColor");
    BaseColorParam->DefaultValue = FLinearColor(0.14f, 0.28f, 0.07f, 1.0f);

    auto* SssScale = AddExpr<UMaterialExpressionConstant>(Mat);
    SssScale->R = 0.45f;
    auto* SssColor = AddExpr<UMaterialExpressionMultiply>(Mat);
    SssColor->A.Connect(0, BaseColorParam);
    SssColor->B.Connect(0, SssScale);

    auto* Roughness = AddExpr<UMaterialExpressionConstant>(Mat);
    Roughness->R = 0.52f;
    auto* Specular = AddExpr<UMaterialExpressionConstant>(Mat);
    Specular->R = 0.30f;

    // Leaves & flowers carry (LimbId, RestPivotUE.X, RestPivotUE.Y, RestPivotUE.Z) in PerInstanceCustomData[0..3].
    auto* CustomLimbId = AddExpr<UMaterialExpressionPerInstanceCustomData>(Mat);
    CustomLimbId->DataIndex = 0u;
    CustomLimbId->ConstDefaultValue = 0.0f;

    auto* CustomLeafPivot = AddExpr<UMaterialExpressionPerInstanceCustomData3Vector>(Mat);
    CustomLeafPivot->DataIndex = 1u;
    CustomLeafPivot->ConstDefaultValue = FLinearColor(0.0f, 0.0f, 0.0f, 0.0f);

    UMaterialExpressionCustom* WpoExpr = BuildLimbPoseWPO(Mat, IdentityPoseTex, CustomLimbId, 0, CustomLeafPivot);

    UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
    EditorData->BaseColor.Connect(0, BaseColorParam);
    EditorData->SubsurfaceColor.Connect(0, SssColor);
    EditorData->Roughness.Connect(0, Roughness);
    EditorData->Specular.Connect(0, Specular);
    EditorData->WorldPositionOffset.Connect(0, WpoExpr);

    Mat->PreEditChange(nullptr);
    Mat->PostEditChange();
}

bool FTelperionDefaultMaterials::EnsureEngineCompatiblePluginAssets()
{
    if (!FPackageName::MountPointExists(TEXT("/Telperion/")))
    {
        return false;
    }
    // Fast path: current engine version already loads the shipped /Telperion/Materials assets.
    UTexture2D* LoadedTex = LoadObject<UTexture2D>(nullptr, IdentityPoseAssetPath, nullptr, LOAD_Quiet | LOAD_NoWarn);
    UMaterialInterface* LoadedBark = LoadObject<UMaterialInterface>(nullptr, DefaultBarkAssetPath, nullptr, LOAD_Quiet | LOAD_NoWarn);
    UMaterialInterface* LoadedFol = LoadObject<UMaterialInterface>(nullptr, DefaultFoliageAssetPath, nullptr, LOAD_Quiet | LOAD_NoWarn);
    if (LoadedTex && LoadedBark && LoadedFol)
    {
        RegisterCookedDefaults(LoadedTex, LoadedBark, LoadedFol);
        return true;
    }

    // Earlier engine (UE 5.4-5.8) could not load UE 5.9-versioned uassets: regenerate
    // engine-native cookable assets under /Telperion/Materials/ when writable so both
    // placed and runtime-spawned actors get shared cooked GPU-WPO defaults.
    FString TexFilename;
    if (!FPackageName::TryConvertLongPackageNameToFilename(
            TEXT("/Telperion/Materials/T_TelperionIdentityLimbPose"),
            TexFilename,
            FPackageName::GetAssetPackageExtension()))
    {
        return false;
    }
    const FString Dir = FPaths::GetPath(TexFilename);
    IFileManager::Get().MakeDirectory(*Dir, true);

    auto PrepareFreshPackage = [](const TCHAR* LongPkgName) -> UPackage*
    {
        if (UPackage* Existing = FindPackage(nullptr, LongPkgName))
        {
            ResetLoaders(Existing);
        }
        return CreatePackage(LongPkgName);
    };

    auto SavePkg = [](UPackage* Pkg, UObject* Obj) -> bool
    {
        FString File;
        if (!FPackageName::TryConvertLongPackageNameToFilename(
                Pkg->GetName(), File, FPackageName::GetAssetPackageExtension()))
        {
            return false;
        }
        FSavePackageArgs Args;
        Args.TopLevelFlags = RF_Public | RF_Standalone;
        Args.SaveFlags = SAVE_NoError;
        return UPackage::SavePackage(Pkg, Obj, *File, Args);
    };

    UPackage* TexPkg = PrepareFreshPackage(TEXT("/Telperion/Materials/T_TelperionIdentityLimbPose"));
    UTexture2D* IdentityTex = NewObject<UTexture2D>(
        TexPkg, TEXT("T_TelperionIdentityLimbPose"), RF_Public | RF_Standalone);
    IdentityTex->SRGB = false;
    IdentityTex->CompressionSettings = TC_HDR_F32;
    IdentityTex->Filter = TF_Nearest;
    IdentityTex->AddressX = TA_Clamp;
    IdentityTex->AddressY = TA_Clamp;
    IdentityTex->LODGroup = TEXTUREGROUP_Pixels2D;
    IdentityTex->NeverStream = true;
    IdentityTex->MipGenSettings = TMGS_NoMipmaps;
    const float IdentityPixels[PoseTextureRows * 4] = {
        0.0f, 0.0f, 0.0f, 0.0f,
        0.0f, 0.0f, 0.0f, 0.0f,
        0.0f, 0.0f, 0.0f, 1.0f,
        0.0f, 0.0f, 1.0f, 0.0f,
        0.0f, 0.0f, 0.0f, 0.0f
    };
    IdentityTex->Source.Init(
        1, PoseTextureRows, 1, 1, TSF_RGBA32F,
        reinterpret_cast<const uint8*>(IdentityPixels));
    IdentityTex->PostEditChange();

    UPackage* BarkPkg = PrepareFreshPackage(TEXT("/Telperion/Materials/M_TelperionDefaultBark"));
    UMaterial* BarkMat = NewObject<UMaterial>(
        BarkPkg, TEXT("M_TelperionDefaultBark"), RF_Public | RF_Standalone);
    PopulateDefaultBarkMaterial(BarkMat, IdentityTex);

    UPackage* FolPkg = PrepareFreshPackage(TEXT("/Telperion/Materials/M_TelperionDefaultFoliage"));
    UMaterial* FolMat = NewObject<UMaterial>(
        FolPkg, TEXT("M_TelperionDefaultFoliage"), RF_Public | RF_Standalone);
    PopulateDefaultFoliageMaterial(FolMat, IdentityTex);

    const bool bSaved =
        SavePkg(TexPkg, IdentityTex) &&
        SavePkg(BarkPkg, BarkMat) &&
        SavePkg(FolPkg, FolMat);
    if (bSaved)
    {
        RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
        return true;
    }
    return false;
}

void FTelperionDefaultMaterials::EnsureCookableDefaultsForOuter(
    UObject* InOuter,
    TObjectPtr<UTexture2D>& InOutIdentityTex,
    TObjectPtr<UMaterialInterface>& InOutBarkMat,
    TObjectPtr<UMaterialInterface>& InOutFoliageMat
)
{
    if (!InOuter)
    {
        return;
    }
    if (!InOutIdentityTex)
    {
        if (UTexture2D* ExistingTex = FindObject<UTexture2D>(InOuter, TEXT("T_TelperionIdentityLimbPose_Cooked")))
        {
            InOutIdentityTex = ExistingTex;
        }
        else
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
            const float IdentityPixels[PoseTextureRows * 4] = {
                0.0f, 0.0f, 0.0f, 0.0f,
                0.0f, 0.0f, 0.0f, 0.0f,
                0.0f, 0.0f, 0.0f, 1.0f,
                0.0f, 0.0f, 1.0f, 0.0f,
                0.0f, 0.0f, 0.0f, 0.0f
            };
            Tex->Source.Init(
                1, PoseTextureRows, 1, 1, TSF_RGBA32F,
                reinterpret_cast<const uint8*>(IdentityPixels));
            Tex->PostEditChange();
            InOutIdentityTex = Tex;
        }
    }
    if (!InOutBarkMat && InOutIdentityTex)
    {
        if (UMaterial* ExistingBark = FindObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultBark_Cooked")))
        {
            InOutBarkMat = ExistingBark;
        }
        else
        {
            UMaterial* Bark = NewObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultBark_Cooked"), RF_Public);
            PopulateDefaultBarkMaterial(Bark, InOutIdentityTex.Get());
            InOutBarkMat = Bark;
        }
    }
    if (!InOutFoliageMat && InOutIdentityTex)
    {
        if (UMaterial* ExistingFol = FindObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultFoliage_Cooked")))
        {
            InOutFoliageMat = ExistingFol;
        }
        else
        {
            UMaterial* Fol = NewObject<UMaterial>(InOuter, TEXT("M_TelperionDefaultFoliage_Cooked"), RF_Public);
            PopulateDefaultFoliageMaterial(Fol, InOutIdentityTex.Get());
            InOutFoliageMat = Fol;
        }
    }
}
#endif // WITH_EDITOR

void FTelperionDefaultMaterials::RegisterCookedDefaults(
    UTexture2D* InIdentityTex,
    UMaterialInterface* InBarkMat,
    UMaterialInterface* InFoliageMat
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
}

UTexture2D* FTelperionDefaultMaterials::GetIdentityPoseTexture()
{
    if (!GIdentityPoseTexture.IsValid())
    {
        if (UTexture2D* PackagedTex = LoadObject<UTexture2D>(nullptr, IdentityPoseAssetPath, nullptr, LOAD_Quiet | LOAD_NoWarn))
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
                        const float IdentityPixels[PoseTextureRows * 4] = {
                            0.0f, 0.0f, 0.0f, 0.0f, // Row 0: RestPivotUE + InvLenCm
                            0.0f, 0.0f, 0.0f, 0.0f, // Row 1: DeformedPivotUE + Gust
                            0.0f, 0.0f, 0.0f, 1.0f, // Row 2: BaseQuatUE (identity)
                            0.0f, 0.0f, 1.0f, 0.0f, // Row 3: DirUE (+Z) + FlexWeight
                            0.0f, 0.0f, 0.0f, 0.0f  // Row 4: BendUE (zero)
                        };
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

UMaterialInterface* FTelperionDefaultMaterials::GetDefaultBarkMaterial()
{
    if (!GDefaultBarkMaterial.IsValid())
    {
        if (UMaterialInterface* PackagedMat = LoadObject<UMaterialInterface>(nullptr, DefaultBarkAssetPath, nullptr, LOAD_Quiet | LOAD_NoWarn))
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
        if (UMaterialInterface* PackagedMat = LoadObject<UMaterialInterface>(nullptr, DefaultFoliageAssetPath, nullptr, LOAD_Quiet | LOAD_NoWarn))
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

void FTelperionDefaultMaterials::Shutdown()
{
    GDefaultFoliageMaterial.Reset();
    GDefaultBarkMaterial.Reset();
    GIdentityPoseTexture.Reset();
}
