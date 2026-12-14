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
#endif

namespace
{
    TStrongObjectPtr<UTexture2D> GIdentityPoseTexture;
    TStrongObjectPtr<UMaterial> GDefaultBarkMaterial;
    TStrongObjectPtr<UMaterial> GDefaultFoliageMaterial;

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
     * Builds the shared O(N_limbs) GPU WorldPositionOffset subgraph that reads
     * the 3-row PF_A32B32G32R32F LimbPoseTex (Row 0 = RestPivotUE + ground flag,
     * Row 1 = DeformedPivotUE + gust, Row 2 = DeltaQuatUE) for the given LimbId
     * scalar expression and returns the component-to-world displacement vector.
     */
    UMaterialExpressionCustom* BuildLimbPoseWPO(
        UMaterial* Mat,
        UMaterialExpression* LimbIdExpr,
        int32 LimbIdOutputIndex
    )
    {
        UTexture2D* IdentityTex = FTelperionDefaultMaterials::GetIdentityPoseTexture();

        auto* TexParam = AddExpr<UMaterialExpressionTextureObjectParameter>(Mat);
        TexParam->ParameterName = TEXT("LimbPoseTex");
        TexParam->Texture = IdentityTex;
        TexParam->SamplerType = SAMPLERTYPE_LinearColor;

        auto* WidthParam = AddExpr<UMaterialExpressionScalarParameter>(Mat);
        WidthParam->ParameterName = TEXT("LimbPoseTexWidth");
        WidthParam->DefaultValue = 1.0f;

        // Compute centered texel U = (round(LimbId) + 0.5) / max(LimbPoseTexWidth, 1.0).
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

        auto SampleRow = [&](float RowCenterV) -> UMaterialExpressionTextureSample*
        {
            auto* RowV = AddExpr<UMaterialExpressionConstant>(Mat);
            RowV->R = RowCenterV;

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

        UMaterialExpressionTextureSample* SampleRest = SampleRow(0.5f / 3.0f);
        UMaterialExpressionTextureSample* SampleDef = SampleRow(1.5f / 3.0f);
        UMaterialExpressionTextureSample* SampleQuat = SampleRow(2.5f / 3.0f);

        auto* LocalPos = AddExpr<UMaterialExpressionLocalPosition>(Mat);
        LocalPos->LocalOrigin = ELocalPositionOrigin::Primitive;
        LocalPos->IncludedOffsets = EPositionIncludedOffsets::ExcludeOffsets;

        auto* WpoExpr = AddExpr<UMaterialExpressionCustom>(Mat);
        WpoExpr->Description = TEXT("TelperionLimbPoseWPO");
        WpoExpr->OutputType = CMOT_Float3;
        WpoExpr->Code = TEXT(
            "if (RestPivot.w > 0.5 && LocalPos.z < 0.0) { return float3(0.0, 0.0, 0.0); }\n"
            "float3 rel = LocalPos - RestPivot.xyz;\n"
            "float3 t = 2.0 * cross(DeltaQuat.xyz, rel);\n"
            "float3 defLocal = DefPivot.xyz + rel + DeltaQuat.w * t + cross(DeltaQuat.xyz, t);\n"
            "float3 deltaLocal = defLocal - LocalPos;\n"
            "return mul(deltaLocal, GetLocalToWorld3x3(Parameters));"
        );
        WpoExpr->Inputs.Reset();
        {
            FCustomInput InPos;
            InPos.InputName = TEXT("LocalPos");
            InPos.Input.Connect(0, LocalPos);
            WpoExpr->Inputs.Add(InPos);

            // Output index 5 on UMaterialExpressionTextureSample is RGBA (float4).
            FCustomInput InRest;
            InRest.InputName = TEXT("RestPivot");
            InRest.Input.Connect(5, SampleRest);
            WpoExpr->Inputs.Add(InRest);

            FCustomInput InDef;
            InDef.InputName = TEXT("DefPivot");
            InDef.Input.Connect(5, SampleDef);
            WpoExpr->Inputs.Add(InDef);

            FCustomInput InQuat;
            InQuat.InputName = TEXT("DeltaQuat");
            InQuat.Input.Connect(5, SampleQuat);
            WpoExpr->Inputs.Add(InQuat);
        }
        return WpoExpr;
    }
#endif // WITH_EDITOR
}

UTexture2D* FTelperionDefaultMaterials::GetIdentityPoseTexture()
{
    if (!GIdentityPoseTexture.IsValid())
    {
        UTexture2D* Tex = UTexture2D::CreateTransient(1, 3, PF_A32B32G32R32F, TEXT("TelperionIdentityLimbPoseTex"));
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
                        float IdentityPixels[12] = {
                            0.0f, 0.0f, 0.0f, 0.0f, // Row 0: RestPivotUE
                            0.0f, 0.0f, 0.0f, 0.0f, // Row 1: DeformedPivotUE
                            0.0f, 0.0f, 0.0f, 1.0f  // Row 2: DeltaQuatUE (identity)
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
#if WITH_EDITOR
    if (!GDefaultBarkMaterial.IsValid())
    {
        UMaterial* Mat = NewObject<UMaterial>(GetTransientPackage(), TEXT("M_TelperionDefaultBark"), RF_Transient);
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

        UMaterialExpressionCustom* WpoExpr = BuildLimbPoseWPO(Mat, LimbIdMask, 0);

        UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
        EditorData->BaseColor.Connect(0, VertColor);
        EditorData->Roughness.Connect(0, Roughness);
        EditorData->Specular.Connect(0, Specular);
        EditorData->WorldPositionOffset.Connect(0, WpoExpr);

        Mat->PreEditChange(nullptr);
        Mat->PostEditChange();
        GDefaultBarkMaterial.Reset(Mat);
    }
    return GDefaultBarkMaterial.Get();
#else
    return UMaterial::GetDefaultMaterial(MD_Surface);
#endif
}

UMaterialInterface* FTelperionDefaultMaterials::GetDefaultFoliageMaterial()
{
#if WITH_EDITOR
    if (!GDefaultFoliageMaterial.IsValid())
    {
        UMaterial* Mat = NewObject<UMaterial>(GetTransientPackage(), TEXT("M_TelperionDefaultFoliage"), RF_Transient);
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

        // Leaves & flowers carry LimbId in PerInstanceCustomData[0].
        auto* CustomLimbId = AddExpr<UMaterialExpressionPerInstanceCustomData>(Mat);
        CustomLimbId->DataIndex = 0u;
        CustomLimbId->ConstDefaultValue = 0.0f;

        UMaterialExpressionCustom* WpoExpr = BuildLimbPoseWPO(Mat, CustomLimbId, 0);

        UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
        EditorData->BaseColor.Connect(0, BaseColorParam);
        EditorData->SubsurfaceColor.Connect(0, SssColor);
        EditorData->Roughness.Connect(0, Roughness);
        EditorData->Specular.Connect(0, Specular);
        EditorData->WorldPositionOffset.Connect(0, WpoExpr);

        Mat->PreEditChange(nullptr);
        Mat->PostEditChange();
        GDefaultFoliageMaterial.Reset(Mat);
    }
    return GDefaultFoliageMaterial.Get();
#else
    return UMaterial::GetDefaultMaterial(MD_Surface);
#endif
}

void FTelperionDefaultMaterials::Shutdown()
{
    GDefaultFoliageMaterial.Reset();
    GDefaultBarkMaterial.Reset();
    GIdentityPoseTexture.Reset();
}
