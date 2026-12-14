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
#include "Materials/MaterialExpressionAppendVector.h"
#include "Materials/MaterialExpressionComponentMask.h"
#include "Materials/MaterialExpressionConstant.h"
#include "Materials/MaterialExpressionCustom.h"
#include "Materials/MaterialExpressionLocalPosition.h"
#include "Materials/MaterialExpressionMultiply.h"
#include "Materials/MaterialExpressionPerInstanceCustomData.h"
#include "Materials/MaterialExpressionPerInstanceRandom.h"
#include "Materials/MaterialExpressionScalarParameter.h"
#include "Materials/MaterialExpressionTextureCoordinate.h"
#include "Materials/MaterialExpressionTextureObjectParameter.h"
#include "Materials/MaterialExpressionTextureSample.h"
#include "Materials/MaterialExpressionVectorParameter.h"
#include "Materials/MaterialExpressionVertexColor.h"
#include "Materials/MaterialExpressionVertexNormalWS.h"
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

    auto* UV0 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV0->CoordinateIndex = 0;

    // Wood stores (bark_maturation, LimbId) in UV1.(x, y).
    auto* UV1 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV1->CoordinateIndex = 1;

    auto* MaturationMask = AddExpr<UMaterialExpressionComponentMask>(Mat);
    MaturationMask->R = true;
    MaturationMask->G = false;
    MaturationMask->B = false;
    MaturationMask->A = false;
    MaturationMask->Input.Connect(0, UV1);

    auto* LimbIdMask = AddExpr<UMaterialExpressionComponentMask>(Mat);
    LimbIdMask->R = false;
    LimbIdMask->G = true;
    LimbIdMask->B = false;
    LimbIdMask->A = false;
    LimbIdMask->Input.Connect(0, UV1);

    auto* VertColor = AddExpr<UMaterialExpressionVertexColor>(Mat);
    auto* VertNormalWS = AddExpr<UMaterialExpressionVertexNormalWS>(Mat);

    auto AddScalarParam = [&](const TCHAR* Name, float DefaultVal) -> UMaterialExpressionScalarParameter*
    {
        auto* P = AddExpr<UMaterialExpressionScalarParameter>(Mat);
        P->ParameterName = Name;
        P->DefaultValue = DefaultVal;
        return P;
    };

    auto* FissureDepth = AddScalarParam(TEXT("BarkFissureDepth"), 0.62f);
    auto* FurrowFreq = AddScalarParam(TEXT("BarkFurrowFreq"), 38.0f);
    auto* PlateAspect = AddScalarParam(TEXT("BarkPlateAspect"), 1.75f);
    auto* LenticelStrength = AddScalarParam(TEXT("BarkLenticelStrength"), 0.0f);
    auto* LenticelDensity = AddScalarParam(TEXT("BarkLenticelDensity"), 16.0f);
    auto* LenticelTint = AddScalarParam(TEXT("BarkLenticelTint"), -0.50f);
    auto* RoughnessMin = AddScalarParam(TEXT("BarkRoughnessMin"), 0.68f);
    auto* RoughnessMax = AddScalarParam(TEXT("BarkRoughnessMax"), 0.95f);
    auto* CreviceDarken = AddScalarParam(TEXT("BarkCreviceDarken"), 0.78f);
    auto* CrestLighten = AddScalarParam(TEXT("BarkCrestLighten"), 0.42f);
    auto* MossStrength = AddScalarParam(TEXT("BarkMossStrength"), 0.38f);
    auto* GrainStrength = AddScalarParam(TEXT("BarkGrainStrength"), 0.24f);

    // 100% mathematical Path B procedural PBR bark shader (zero bitmap textures, zero species switches).
    // Evaluates seamless circumferential periodic anisotropic Voronoi (F2 - F1) interlocking fissures
    // & bark plates, 3-octave axially stretched fibrous cork micro-grain, horizontal lenticels,
    // and calibrated tangent-space normals in a single pass.
    auto* BarkPbr = AddExpr<UMaterialExpressionCustom>(Mat);
    BarkPbr->Description = TEXT("TelperionProceduralBarkPBR");
    BarkPbr->OutputType = CMOT_Float3;
    BarkPbr->Code = TEXT(
        "struct FBarkField {\n"
        "    float Hash21(float2 p, float perY) {\n"
        "        p.y = p.y - perY * floor(p.y / perY);\n"
        "        float3 p3 = frac(float3(p.x, p.y, p.x) * 0.1031);\n"
        "        p3 += dot(p3, p3.yzx + 33.33);\n"
        "        return frac((p3.x + p3.y) * p3.z);\n"
        "    }\n"
        "    float2 Hash22(float2 p, float perY) {\n"
        "        p.y = p.y - perY * floor(p.y / perY);\n"
        "        float3 p3 = frac(float3(p.x, p.y, p.x) * float3(0.1031, 0.1030, 0.0973));\n"
        "        p3 += dot(p3, p3.yzx + 33.33);\n"
        "        return frac((p3.xx + p3.yz) * p3.zy);\n"
        "    }\n"
        "    float Noise2D(float2 p, float perY) {\n"
        "        float2 i = floor(p);\n"
        "        float2 f = frac(p);\n"
        "        float2 u = f * f * (3.0 - 2.0 * f);\n"
        "        float a = Hash21(i + float2(0.0, 0.0), perY);\n"
        "        float b = Hash21(i + float2(1.0, 0.0), perY);\n"
        "        float c = Hash21(i + float2(0.0, 1.0), perY);\n"
        "        float d = Hash21(i + float2(1.0, 1.0), perY);\n"
        "        return lerp(lerp(a, b, u.x), lerp(c, d, u.x), u.y);\n"
        "    }\n"
        "    float3 Voronoi(float2 p, float perY) {\n"
        "        float2 n = floor(p);\n"
        "        float2 f = frac(p);\n"
        "        float f1 = 8.0;\n"
        "        float f2 = 8.0;\n"
        "        float cid = 0.0;\n"
        "        for (int j = -1; j <= 1; ++j) {\n"
        "            for (int i = -1; i <= 1; ++i) {\n"
        "                float2 g = float2((float)i, (float)j);\n"
        "                float2 o = Hash22(n + g, perY);\n"
        "                float2 r = g + (0.14 + 0.72 * o) - f;\n"
        "                float d = dot(r, r);\n"
        "                if (d < f1) {\n"
        "                    f2 = f1;\n"
        "                    f1 = d;\n"
        "                    cid = o.x;\n"
        "                } else if (d < f2) {\n"
        "                    f2 = d;\n"
        "                }\n"
        "            }\n"
        "        }\n"
        "        return float3(sqrt(f2) - sqrt(f1), sqrt(f1), cid);\n"
        "    }\n"
        "    // Evaluates dry craggy procedural bark height in [0, 1], plus (plateMask, grain, lentDash, cellId).\n"
        "    float4 EvalSurface(float u, float v, float P1, float P2, float fa1, float fa2,\n"
        "                       float furrowMask, float grainStr, float lWeight, float lDens,\n"
        "                       out float outCellId) {\n"
        "        // Gentle axial meander so vertical ridges braid organically around the bole.\n"
        "        float w1 = Noise2D(float2(u * 1.9, v * 8.0), 8.0) - 0.5;\n"
        "        float w2 = Noise2D(float2(u * 5.4 + 13.7, v * 16.0), 16.0) - 0.5;\n"
        "        float vw = v + w1 * 0.022 + w2 * 0.008;\n"
        "        // 4-octave anisotropic fibrous cork micro-grain (dominates fine surface roughness so plates never look smooth/plastic).\n"
        "        float g1 = Noise2D(float2(u * 16.0 + 3.1, vw * 96.0), 96.0);\n"
        "        float g2 = Noise2D(float2(u * 42.0 + 7.3, vw * 224.0), 224.0);\n"
        "        float g3 = Noise2D(float2(u * 110.0 + 19.1, vw * 480.0), 480.0);\n"
        "        float g4 = Noise2D(float2(u * 240.0 + 41.7, vw * 860.0), 860.0);\n"
        "        float grain = 0.34 * g1 + 0.30 * g2 + 0.22 * g3 + 0.14 * g4;\n"
        "        // Fine craggy wood fibers (sharpened ridges inside every bark plate).\n"
        "        float fiber = 1.0 - abs(2.0 * (0.55 * g2 + 0.45 * g3) - 1.0);\n"
        "        // Interlocking anastomosing Voronoi fissures with jagged grain-broken edges (narrow sharp V-cracks, no smooth bevel domes).\n"
        "        float3 vor1 = Voronoi(float2(u * fa1, vw * P1), P1);\n"
        "        float3 vor2 = Voronoi(float2(u * fa2 + 11.7, vw * P2), P2);\n"
        "        outCellId = vor1.z;\n"
        "        float jagged = (g1 - 0.5) * 0.16 + (g2 - 0.5) * 0.11;\n"
        "        float plate1 = smoothstep(0.015, 0.095, vor1.x + jagged);\n"
        "        float plate2 = smoothstep(0.010, 0.075, vor2.x + (g2 - 0.5) * 0.12);\n"
        "        // Subtle horizontal/transverse bark plate checks (blocky scales on mature trunks).\n"
        "        float crossNoise = Noise2D(float2(u * fa2 * 2.8 + 5.1, vw * P1), P1);\n"
        "        float crossCrack = smoothstep(0.025, 0.11, abs(crossNoise - 0.5));\n"
        "        float plateTop = saturate(plate1 * (0.58 + 0.20 * vor1.z + 0.22 * plate2) * (0.82 + 0.18 * crossCrack));\n"
        "        // Horizontal lenticel dashes (prominent on smooth/young bark, fading inside deep fissures).\n"
        "        float lBand = Noise2D(float2(u * lDens + 2.3, v * 12.0), 12.0);\n"
        "        float lRow = Noise2D(float2(u * lDens * 0.45 + 17.9, v * 6.0), 6.0);\n"
        "        float lentDash = smoothstep(0.67, 0.84, lBand * 0.72 + lRow * 0.28) * lWeight;\n"
        "        // Combine macro fissures with strong fibrous cork relief across every plate face.\n"
        "        float h = lerp(0.68, plateTop, furrowMask)\n"
        "                + (grain - 0.5) * (0.54 * grainStr + 0.46 * furrowMask)\n"
        "                + (fiber - 0.5) * (0.30 * grainStr + 0.28 * furrowMask)\n"
        "                - 0.14 * lentDash;\n"
        "        return float4(saturate(h), plateTop, grain, lentDash);\n"
        "    }\n"
        "};\n"
        "FBarkField B;\n"
        "float u = UV0.x;\n"
        "float v = UV0.y;\n"
        "float matu = saturate(BarkMaturation);\n"
        "float hasFurrows = step(1.0, FurrowFreq);\n"
        "float furrowMask = saturate(FissureDepth) * smoothstep(0.06, 0.65, matu) * hasFurrows;\n"
        "float P1 = max(floor(FurrowFreq * 1.45 + 0.5), 14.0);\n"
        "float P2 = P1 * 2.0;\n"
        "float aspect = clamp(PlateAspect, 1.4, 8.0);\n"
        "float fa1 = max(P1 / (aspect * 7.8), 1.8);\n"
        "float fa2 = fa1 * 2.2;\n"
        "float grainStr = saturate(GrainStrength);\n"
        "float lWeight = saturate(LenticelStrength) * (1.0 - 0.68 * furrowMask);\n"
        "float lDens = max(LenticelDensity, 4.0);\n"
        "float cellId = 0.5;\n"
        "float4 s0 = B.EvalSurface(u, v, P1, P2, fa1, fa2, furrowMask, grainStr, lWeight, lDens, cellId);\n"
        "// Tight fine-step finite-difference tangent-space normal so crisp cork fibers & fissure edges shade dry & matte.\n"
        "float du = 0.0014;\n"
        "float dv = 0.0008;\n"
        "float dummyCid = 0.0;\n"
        "float4 sU = B.EvalSurface(u + du, v, P1, P2, fa1, fa2, furrowMask, grainStr, lWeight, lDens, dummyCid);\n"
        "float4 sV = B.EvalSurface(u, v + dv, P1, P2, fa1, fa2, furrowMask, grainStr, lWeight, lDens, dummyCid);\n"
        "float reliefDepthM = 0.0024 * furrowMask + 0.0022 * grainStr * (0.4 + 0.6 * matu) + 0.0014 * lWeight;\n"
        "float slopeU = clamp(((sU.x - s0.x) / du) * reliefDepthM, -0.42, 0.42);\n"
        "float slopeV = clamp(((sV.x - s0.x) / (dv * 1.4)) * reliefDepthM, -0.42, 0.42);\n"
        "OutNormal = normalize(float3(-slopeU, -slopeV, 1.0));\n"
        "// Physically grounded dry matte bark BaseColor, Roughness, Cavity AO, and ultra-low Specular.\n"
        "float cavity = saturate(lerp(0.84, s0.y, furrowMask));\n"
        "float grain = s0.z;\n"
        "float lentDash = s0.w;\n"
        "float fissureFloor = 1.0 - smoothstep(0.02, 0.36, cavity);\n"
        "float ridgeCrest = smoothstep(0.58, 0.92, cavity) * furrowMask;\n"
        "float mottle = B.Noise2D(float2(u * 1.8 + 5.7, v * 4.0), 4.0);\n"
        "float plateTone = lerp(1.0, 0.82 + 0.36 * cellId, furrowMask);\n"
        "float3 col = VertexColor * plateTone * (0.86 + 0.28 * mottle);\n"
        "col *= lerp(1.0 - 0.44 * (grainStr + 0.36 * furrowMask), 1.0 + 0.44 * (grainStr + 0.36 * furrowMask), grain);\n"
        "col *= lerp(1.0, 1.0 - 0.78 * saturate(CreviceDarken), fissureFloor);\n"
        "col = lerp(col, col * (1.0 + 0.46 * saturate(CrestLighten)) + float3(0.028, 0.023, 0.017) * saturate(CrestLighten), ridgeCrest);\n"
        "col = saturate(col * (1.0 + lentDash * clamp(LenticelTint, -1.0, 1.0) * 0.82));\n"
        "// Subtle damp/root-collar moss and lichen weathering.\n"
        "float mossNoise = B.Noise2D(float2(u * 2.6 + 21.0, v * 6.0), 6.0);\n"
        "float rootFactor = 1.0 - smoothstep(0.35, 2.8, u);\n"
        "float upFactor = smoothstep(0.18, 0.78, VertexNormalWS.z);\n"
        "float mossMask = saturate(saturate(MossStrength) * (0.60 * rootFactor + 0.55 * upFactor) * smoothstep(0.44, 0.78, mossNoise) * (0.35 + 0.65 * cavity));\n"
        "col = lerp(col, float3(0.055, 0.088, 0.034), mossMask * 0.52);\n"
        "float rMin = clamp(max(RoughnessMin, 0.88 * furrowMask), 0.48, 0.96);\n"
        "float rMax = clamp(RoughnessMax, rMin + 0.03, 0.99);\n"
        "OutRoughness = clamp(lerp(rMax, rMin, smoothstep(0.12, 0.88, cavity) * 0.50 + grain * 0.50) - 0.06 * lWeight * (1.0 - lentDash), 0.48, 0.99);\n"
        "OutAO = clamp(lerp(1.0 - 0.62 * saturate(CreviceDarken) * furrowMask, 1.0, smoothstep(0.02, 0.48, cavity)), 0.36, 1.0);\n"
        "OutSpecular = lerp(0.01, 0.04, smoothstep(0.35, 0.95, cavity)) * (1.0 - 0.5 * furrowMask) + 0.08 * lWeight;\n"
        "return saturate(col);"
    );

    BarkPbr->Inputs.Reset();
    auto AddBarkIn = [&](const TCHAR* Name, UMaterialExpression* Expr, int32 OutIdx)
    {
        FCustomInput In;
        In.InputName = Name;
        In.Input.Connect(OutIdx, Expr);
        BarkPbr->Inputs.Add(In);
    };
    AddBarkIn(TEXT("UV0"), UV0, 0);
    AddBarkIn(TEXT("BarkMaturation"), MaturationMask, 0);
    AddBarkIn(TEXT("VertexColor"), VertColor, 0);
    AddBarkIn(TEXT("VertexNormalWS"), VertNormalWS, 0);
    AddBarkIn(TEXT("FissureDepth"), FissureDepth, 0);
    AddBarkIn(TEXT("FurrowFreq"), FurrowFreq, 0);
    AddBarkIn(TEXT("PlateAspect"), PlateAspect, 0);
    AddBarkIn(TEXT("LenticelStrength"), LenticelStrength, 0);
    AddBarkIn(TEXT("LenticelDensity"), LenticelDensity, 0);
    AddBarkIn(TEXT("LenticelTint"), LenticelTint, 0);
    AddBarkIn(TEXT("RoughnessMin"), RoughnessMin, 0);
    AddBarkIn(TEXT("RoughnessMax"), RoughnessMax, 0);
    AddBarkIn(TEXT("CreviceDarken"), CreviceDarken, 0);
    AddBarkIn(TEXT("CrestLighten"), CrestLighten, 0);
    AddBarkIn(TEXT("MossStrength"), MossStrength, 0);
    AddBarkIn(TEXT("GrainStrength"), GrainStrength, 0);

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

    UMaterialExpressionCustom* WpoExpr = BuildLimbPoseWPO(Mat, IdentityPoseTex, LimbIdMask, 0, nullptr);

    UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
    EditorData->BaseColor.Connect(0, BarkPbr);
    EditorData->Normal.Connect(1, BarkPbr);
    EditorData->Roughness.Connect(2, BarkPbr);
    EditorData->AmbientOcclusion.Connect(3, BarkPbr);
    EditorData->Specular.Connect(4, BarkPbr);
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

    auto* UV0 = AddExpr<UMaterialExpressionTextureCoordinate>(Mat);
    UV0->CoordinateIndex = 0;

    auto* BaseColorParam = AddExpr<UMaterialExpressionVectorParameter>(Mat);
    BaseColorParam->ParameterName = TEXT("FoliageBaseColor");
    BaseColorParam->DefaultValue = FLinearColor(0.14f, 0.28f, 0.07f, 1.0f);

    auto* TransColorParam = AddExpr<UMaterialExpressionVectorParameter>(Mat);
    TransColorParam->ParameterName = TEXT("LeafTransmissionColor");
    TransColorParam->DefaultValue = FLinearColor(0.24f, 0.52f, 0.07f, 1.0f);

    auto* InstRand = AddExpr<UMaterialExpressionPerInstanceRandom>(Mat);

    auto AddScalarParam = [&](const TCHAR* Name, float DefaultVal) -> UMaterialExpressionScalarParameter*
    {
        auto* P = AddExpr<UMaterialExpressionScalarParameter>(Mat);
        P->ParameterName = Name;
        P->DefaultValue = DefaultVal;
        return P;
    };

    auto* VeinScale = AddScalarParam(TEXT("LeafVeinScale"), 7.0f);
    auto* VeinContrast = AddScalarParam(TEXT("LeafVeinContrast"), 0.45f);
    auto* TransStrength = AddScalarParam(TEXT("LeafTransmissionStrength"), 0.55f);
    auto* BaseRoughness = AddScalarParam(TEXT("LeafBaseRoughness"), 0.50f);
    auto* HueVar = AddScalarParam(TEXT("LeafHueVariation"), 0.03f);
    auto* ValVar = AddScalarParam(TEXT("LeafValueVariation"), 0.12f);

    // 100% mathematical Path B procedural PBR foliage shader (zero bitmap textures, zero species switches).
    // Evaluates tapering midrib + pinnate lateral veins, analytical tangent-space normals,
    // per-instance organic color variation, micro-roughness, and thickness-modulated SSS.
    auto* FoliagePbr = AddExpr<UMaterialExpressionCustom>(Mat);
    FoliagePbr->Description = TEXT("TelperionProceduralFoliagePBR");
    FoliagePbr->OutputType = CMOT_Float3;
    FoliagePbr->Code = TEXT(
        "struct FLeafField {\n"
        "    float Hash21(float2 p) {\n"
        "        float3 p3 = frac(float3(p.x, p.y, p.x) * 0.1031);\n"
        "        p3 += dot(p3, p3.yzx + 33.33);\n"
        "        return frac((p3.x + p3.y) * p3.z);\n"
        "    }\n"
        "    float3 Noise2D(float2 p) {\n"
        "        float2 i = floor(p);\n"
        "        float2 f = frac(p);\n"
        "        float2 u = f * f * (3.0 - 2.0 * f);\n"
        "        float2 du = 6.0 * f * (1.0 - f);\n"
        "        float a = Hash21(i + float2(0.0, 0.0));\n"
        "        float b = Hash21(i + float2(1.0, 0.0));\n"
        "        float c = Hash21(i + float2(0.0, 1.0));\n"
        "        float d = Hash21(i + float2(1.0, 1.0));\n"
        "        float k1 = b - a;\n"
        "        float k2 = c - a;\n"
        "        float k3 = a - b - c + d;\n"
        "        return float3(a + k1 * u.x + k2 * u.y + k3 * u.x * u.y, (k1 + k3 * u.y) * du.x, (k2 + k3 * u.x) * du.y);\n"
        "    }\n"
        "    float2 Ridge(float x) {\n"
        "        float h = max(1.0 - x * x, 0.0);\n"
        "        return float2(h * h, -4.0 * x * h);\n"
        "    }\n"
        "};\n"
        "FLeafField L;\n"
        "float s = saturate(UV0.x);\n"
        "float side = 2.0 * UV0.y - 1.0;\n"
        "float r = abs(side);\n"
        "float signSide = side >= 0.0 ? 1.0 : -1.0;\n"
        "float3 warpN = L.Noise2D(UV0 * float2(5.0, 3.5) + 11.3);\n"
        "float3 cellN = L.Noise2D(UV0 * float2(26.0, 22.0) + 31.7);\n"
        "// Tapering central midrib ridge.\n"
        "float wMid = max(0.048 - 0.028 * s, 0.014);\n"
        "float2 midR = L.Ridge(side / wMid);\n"
        "float midSlopeV = (midR.y / wMid) * 2.0;\n"
        "// Pinnate secondary lateral veins branching outward & upward toward leaf tip.\n"
        "float vCount = clamp(VeinScale, 0.0, 24.0);\n"
        "float hasVeins = smoothstep(0.5, 1.5, vCount);\n"
        "float phase = s * vCount - r * (1.15 - 0.16 * r) + 0.06 * (warpN.x - 0.5);\n"
        "float branch = frac(phase + 0.5) - 0.5;\n"
        "float wLat = max(0.072 - 0.036 * r, 0.020);\n"
        "float latFade = (1.0 - smoothstep(0.74, 1.0, r)) * smoothstep(0.05, 0.16, s) * hasVeins;\n"
        "float2 latR = L.Ridge(branch / wLat);\n"
        "float latH = latR.x * latFade;\n"
        "float dLat_ds = (latR.y / wLat) * vCount * latFade;\n"
        "float dLat_dv = (latR.y / wLat) * (-(1.15 - 0.32 * r) * signSide) * 2.0 * latFade;\n"
        "float vc = saturate(VeinContrast);\n"
        "float veinRelief = saturate(max(midR.x, 0.78 * latH) * (0.35 + 0.65 * vc));\n"
        "// Analytical tangent-space normal: veins + gentle blade camber + fine cellular lamina texture.\n"
        "float slopeU = 0.050 * vc * dLat_ds + 0.10 * (s - 0.5) + 0.040 * cellN.y;\n"
        "float slopeV = 0.050 * vc * (midSlopeV * 0.45 + dLat_dv * 0.70) + 0.14 * side + 0.040 * cellN.z;\n"
        "OutNormal = normalize(float3(-clamp(slopeU, -1.1, 1.1), -clamp(slopeV, -1.1, 1.1), 1.0));\n"
        "// Organic per-instance hue and brightness variation so canopy reads as distinct living leaves.\n"
        "float r1 = saturate(InstRand);\n"
        "float r2 = frac(r1 * 43.7585453 + 0.317);\n"
        "float hueShift = (r1 * 2.0 - 1.0) * clamp(HueVar, 0.0, 0.15);\n"
        "float valShift = 1.0 + (r2 * 2.0 - 1.0) * clamp(ValVar, 0.0, 0.35);\n"
        "float3 col = BaseColorIn.rgb * valShift;\n"
        "col = float3(\n"
        "    col.r * (1.0 + hueShift * 2.6),\n"
        "    col.g * (1.0 + hueShift * 0.6),\n"
        "    col.b * (1.0 - hueShift * 2.0));\n"
        "// Subtle botanical vein tinting, organic lamina mottle, and warm edge/tip maturity.\n"
        "float mottle = (warpN.x - 0.5) * 0.18 + (cellN.x - 0.5) * 0.09;\n"
        "float tipRim = smoothstep(0.72, 1.0, max(s, r));\n"
        "col *= (1.0 + mottle);\n"
        "col = lerp(col, col * 1.16 + float3(0.008, 0.012, 0.002), veinRelief * (0.18 + 0.36 * vc));\n"
        "col = lerp(col, col * float3(1.06, 1.02, 0.90), tipRim * 0.20);\n"
        "// Thin lamina transmits stronger backlit SSS than thick woody midrib/veins.\n"
        "float laminaThinness = 1.0 - 0.58 * veinRelief;\n"
        "float3 transTint = lerp(col * 1.15, TransColor.rgb * valShift, 0.60);\n"
        "OutSSS = saturate(transTint * clamp(TransStrength, 0.08, 1.0) * laminaThinness * 0.85);\n"
        "OutRoughness = clamp(clamp(BaseRoughness, 0.28, 0.72) - 0.11 * (1.0 - veinRelief) + 0.09 * veinRelief + 0.05 * (warpN.x - 0.5), 0.30, 0.68);\n"
        "OutSpecular = lerp(0.36, 0.22, veinRelief);\n"
        "return saturate(col);"
    );

    FoliagePbr->Inputs.Reset();
    auto AddFolIn = [&](const TCHAR* Name, UMaterialExpression* Expr, int32 OutIdx)
    {
        FCustomInput In;
        In.InputName = Name;
        In.Input.Connect(OutIdx, Expr);
        FoliagePbr->Inputs.Add(In);
    };
    AddFolIn(TEXT("UV0"), UV0, 0);
    AddFolIn(TEXT("BaseColorIn"), BaseColorParam, 0);
    AddFolIn(TEXT("InstRand"), InstRand, 0);
    AddFolIn(TEXT("VeinScale"), VeinScale, 0);
    AddFolIn(TEXT("VeinContrast"), VeinContrast, 0);
    AddFolIn(TEXT("TransStrength"), TransStrength, 0);
    AddFolIn(TEXT("TransColor"), TransColorParam, 0);
    AddFolIn(TEXT("BaseRoughness"), BaseRoughness, 0);
    AddFolIn(TEXT("HueVar"), HueVar, 0);
    AddFolIn(TEXT("ValVar"), ValVar, 0);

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
    }
    FoliagePbr->RebuildOutputs();

    // Leaves & flowers carry (LimbId, RestPivotUE.X, RestPivotUE.Y, RestPivotUE.Z) in PerInstanceCustomData[0..3].
    auto* CustomLimbId = AddExpr<UMaterialExpressionPerInstanceCustomData>(Mat);
    CustomLimbId->DataIndex = 0u;
    CustomLimbId->ConstDefaultValue = 0.0f;

    auto* CustomLeafPivot = AddExpr<UMaterialExpressionPerInstanceCustomData3Vector>(Mat);
    CustomLeafPivot->DataIndex = 1u;
    CustomLeafPivot->ConstDefaultValue = FLinearColor(0.0f, 0.0f, 0.0f, 0.0f);

    UMaterialExpressionCustom* WpoExpr = BuildLimbPoseWPO(Mat, IdentityPoseTex, CustomLimbId, 0, CustomLeafPivot);

    UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
    EditorData->BaseColor.Connect(0, FoliagePbr);
    EditorData->Normal.Connect(1, FoliagePbr);
    EditorData->SubsurfaceColor.Connect(2, FoliagePbr);
    EditorData->Roughness.Connect(3, FoliagePbr);
    EditorData->Specular.Connect(4, FoliagePbr);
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

    // Generate only missing/incompatible defaults under /Game/TelperionDefaults/ so
    // installed plugin content is never mutated (works regardless of plugin file/dir permissions
    // and keeps all references in the legal /Game -> /Telperion direction).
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

    // 1. Generate identity pose texture only if missing/incompatible.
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

    // 2. Generate bark material only if missing/incompatible.
    if (!BarkMat)
    {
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

    // 3. Generate foliage material only if missing/incompatible.
    if (!FolMat)
    {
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
