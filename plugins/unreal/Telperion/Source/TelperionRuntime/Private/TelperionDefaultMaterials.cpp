#include "TelperionDefaultMaterials.h"

#include "Engine/Texture2D.h"
#include "MaterialDomain.h"
#include "Materials/Material.h"
#include "Materials/MaterialInterface.h"
#include "MaterialShared.h"
#include "TextureResource.h"
#include "UObject/Package.h"
#include "UObject/StrongObjectPtr.h"

#if WITH_EDITOR
#include "HAL/FileManager.h"
#include "HAL/PlatformFileManager.h"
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

    const TCHAR* GameIdentityPoseAssetPath = TEXT("/Game/TelperionDefaults/T_TelperionIdentityLimbPose.T_TelperionIdentityLimbPose");
    const TCHAR* GameDefaultBarkAssetPath = TEXT("/Game/TelperionDefaults/M_TelperionDefaultBark.M_TelperionDefaultBark");
    const TCHAR* GameDefaultFoliageAssetPath = TEXT("/Game/TelperionDefaults/M_TelperionDefaultFoliage.M_TelperionDefaultFoliage");

    template <typename T>
    T* LoadPackagedDefaultAsset(const TCHAR* PluginPath, const TCHAR* GamePath)
    {
        if (T* Obj = LoadObject<T>(nullptr, PluginPath, nullptr, LOAD_Quiet | LOAD_NoWarn))
        {
            return Obj;
        }
        return LoadObject<T>(nullptr, GamePath, nullptr, LOAD_Quiet | LOAD_NoWarn);
    }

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
    Mat->SetUsageByFlag(MATUSAGE_InstancedStaticMeshes, true);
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
    // Load each default asset individually from /Telperion/Materials/ or /Game/TelperionDefaults/
    // so valid/customized existing assets are always preserved (never overwritten).
    UTexture2D* IdentityTex = LoadPackagedDefaultAsset<UTexture2D>(IdentityPoseAssetPath, GameIdentityPoseAssetPath);
    UMaterialInterface* BarkMat = LoadPackagedDefaultAsset<UMaterialInterface>(DefaultBarkAssetPath, GameDefaultBarkAssetPath);
    UMaterialInterface* FolMat = LoadPackagedDefaultAsset<UMaterialInterface>(DefaultFoliageAssetPath, GameDefaultFoliageAssetPath);
    if (IdentityTex && BarkMat && FolMat)
    {
        RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
        return true;
    }

    auto IsPackageRootWritable = [](const FString& RootMount, const FString& FolderPkg) -> bool
    {
        if (!FPackageName::MountPointExists(RootMount))
        {
            return false;
        }
        FString ProbePkgFile;
        if (!FPackageName::TryConvertLongPackageNameToFilename(
                FolderPkg + TEXT("/_TelperionProbe"),
                ProbePkgFile,
                FPackageName::GetAssetPackageExtension()))
        {
            return false;
        }
        const FString Dir = FPaths::GetPath(ProbePkgFile);
        IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
        if (!PlatformFile.DirectoryExists(*Dir) && !PlatformFile.CreateDirectoryTree(*Dir))
        {
            return false;
        }
        const FString ProbeFile = FPaths::Combine(Dir, TEXT(".telperion_write_probe"));
        if (IFileHandle* Handle = PlatformFile.OpenWrite(*ProbeFile))
        {
            delete Handle;
            PlatformFile.DeleteFile(*ProbeFile);
            return true;
        }
        return false;
    };

    auto PickTargetFolder = [&](bool bAllowPluginRoot) -> FString
    {
        if (bAllowPluginRoot && IsPackageRootWritable(TEXT("/Telperion/"), TEXT("/Telperion/Materials")))
        {
            return TEXT("/Telperion/Materials");
        }
        if (IsPackageRootWritable(TEXT("/Game/"), TEXT("/Game/TelperionDefaults")))
        {
            return TEXT("/Game/TelperionDefaults");
        }
        return FString();
    };

    auto PrepareFreshPackage = [](const FString& LongPkgName) -> UPackage*
    {
        if (UPackage* Existing = FindPackage(nullptr, *LongPkgName))
        {
            ResetLoaders(Existing);
        }
        return CreatePackage(*LongPkgName);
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

    // 1. Regenerate identity pose texture only if missing/incompatible.
    if (!IdentityTex)
    {
        const FString TargetFolder = PickTargetFolder(true);
        if (TargetFolder.IsEmpty())
        {
            RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
            return false;
        }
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
        const float IdentityPixels[PoseTextureRows * 4] = {
            0.0f, 0.0f, 0.0f, 0.0f,
            0.0f, 0.0f, 0.0f, 0.0f,
            0.0f, 0.0f, 0.0f, 1.0f,
            0.0f, 0.0f, 1.0f, 0.0f,
            0.0f, 0.0f, 0.0f, 0.0f
        };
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

    // Plugin packages cannot reference /Game/ packages; if IdentityTex lives in /Game/,
    // place any newly generated materials in /Game/TelperionDefaults as well.
    const bool bAllowPluginMaterials =
        !IdentityTex->GetOutermost()->GetName().StartsWith(TEXT("/Game/"));

    // 2. Regenerate bark material only if missing/incompatible.
    if (!BarkMat)
    {
        const FString TargetFolder = PickTargetFolder(bAllowPluginMaterials);
        if (TargetFolder.IsEmpty())
        {
            RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
            return false;
        }
        UPackage* BarkPkg = PrepareFreshPackage(TargetFolder + TEXT("/M_TelperionDefaultBark"));
        UMaterial* NewBark = NewObject<UMaterial>(
            BarkPkg, TEXT("M_TelperionDefaultBark"), RF_Public | RF_Standalone);
        PopulateDefaultBarkMaterial(NewBark, IdentityTex);
        if (!SavePkg(BarkPkg, NewBark))
        {
            RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
            return false;
        }
        BarkMat = NewBark;
    }

    // 3. Regenerate foliage material only if missing/incompatible.
    if (!FolMat)
    {
        const FString TargetFolder = PickTargetFolder(bAllowPluginMaterials);
        if (TargetFolder.IsEmpty())
        {
            RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
            return false;
        }
        UPackage* FolPkg = PrepareFreshPackage(TargetFolder + TEXT("/M_TelperionDefaultFoliage"));
        UMaterial* NewFol = NewObject<UMaterial>(
            FolPkg, TEXT("M_TelperionDefaultFoliage"), RF_Public | RF_Standalone);
        PopulateDefaultFoliageMaterial(NewFol, IdentityTex);
        if (!SavePkg(FolPkg, NewFol))
        {
            RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
            return false;
        }
        FolMat = NewFol;
    }

    RegisterCookedDefaults(IdentityTex, BarkMat, FolMat);
    return IdentityTex != nullptr && BarkMat != nullptr && FolMat != nullptr;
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

UTexture2D* FTelperionDefaultMaterials::LoadPackagedIdentityPoseTexture()
{
    return LoadPackagedDefaultAsset<UTexture2D>(IdentityPoseAssetPath, GameIdentityPoseAssetPath);
}

UMaterialInterface* FTelperionDefaultMaterials::LoadPackagedDefaultBarkMaterial()
{
    return LoadPackagedDefaultAsset<UMaterialInterface>(DefaultBarkAssetPath, GameDefaultBarkAssetPath);
}

UMaterialInterface* FTelperionDefaultMaterials::LoadPackagedDefaultFoliageMaterial()
{
    return LoadPackagedDefaultAsset<UMaterialInterface>(DefaultFoliageAssetPath, GameDefaultFoliageAssetPath);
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

void FTelperionDefaultMaterials::Shutdown()
{
    GDefaultFoliageMaterial.Reset();
    GDefaultBarkMaterial.Reset();
    GIdentityPoseTexture.Reset();
}
