#include "TelperionVisualQACommandlet.h"

#include "AssetCompilingManager.h"
#include "Components/BoxComponent.h"
#include "Components/CapsuleComponent.h"
#include "Components/DirectionalLightComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/SceneCaptureComponent2D.h"
#include "Components/SkyAtmosphereComponent.h"
#include "Components/SkyLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/DirectionalLight.h"
#include "Engine/Engine.h"
#include "Engine/SceneCapture2D.h"
#include "Engine/SkyLight.h"
#include "Engine/StaticMesh.h"
#include "Engine/StaticMeshActor.h"
#include "Engine/Texture2D.h"
#include "Engine/TextureRenderTarget2D.h"
#include "Engine/World.h"
#include "EngineUtils.h"
#include "HAL/FileManager.h"
#include "HAL/IConsoleManager.h"
#include "HAL/PlatformTime.h"
#include "ImageUtils.h"
#include "Materials/Material.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Materials/MaterialExpressionConstant.h"
#include "Materials/MaterialExpressionConstant3Vector.h"
#include "Misc/FileHelper.h"
#include "Misc/PackageName.h"
#include "Misc/Parse.h"
#include "Misc/Paths.h"
#include "ProceduralMeshComponent.h"
#include "GlobalShader.h"
#include "RenderGraphUtils.h"
#include "RHICommandList.h"
#include "RHIGPUReadback.h"
#include "RenderUtils.h"
#include "RenderingThread.h"
#include "ShaderCompiler.h"
#include "TelperionCoords.h"
#include "TelperionDefaultMaterials.h"
#include "TelperionTreeActor.h"
#include "TelperionTreeComponent.h"
#include "TextureResource.h"
#include "UObject/Package.h"
#include "UObject/SavePackage.h"

DEFINE_LOG_CATEGORY_STATIC(LogTelperionVisualQA, Log, All);

UTelperionVisualQACommandlet::UTelperionVisualQACommandlet()
{
    IsClient = true;
    IsEditor = true;
    IsServer = false;
    LogToConsole = true;
}

class FTelperionClearanceTest : public FGlobalShader
{
    DECLARE_GLOBAL_SHADER(FTelperionClearanceTest);
    SHADER_USE_PARAMETER_STRUCT(FTelperionClearanceTest, FGlobalShader);
    BEGIN_SHADER_PARAMETER_STRUCT(FParameters, )
        SHADER_PARAMETER_TEXTURE(Texture2D, Pose)
        SHADER_PARAMETER_SAMPLER(SamplerState, PoseSampler)
        SHADER_PARAMETER(float, Width)
        SHADER_PARAMETER(float, Count)
        SHADER_PARAMETER(FVector3f, Pivot)
        SHADER_PARAMETER_RDG_BUFFER_UAV(RWStructuredBuffer<float4>, Result)
    END_SHADER_PARAMETER_STRUCT()
};

IMPLEMENT_GLOBAL_SHADER(FTelperionClearanceTest,
    "/Plugin/Telperion/Private/TelperionClearanceTest.usf", "Main", SF_Compute);

namespace
{
    // Dispatch the material's actual clearance function against the live upload.
    // The synchronous readback is confined to QA, outside both timing windows.
    bool CheckGpuPivot(UTelperionTreeComponent& Tree, const FVector& Pivot, const FVector& Expected, int32 Count)
    {
        Tree.UpdateGpuPosesNow();
        UTexture2D* Pose = Tree.GetLimbPoseTexture();
        if (!Pose || !Pose->GetResource()) return false;
        for (auto* Comp : {Tree.GetActiveWoodComponent(), static_cast<UPrimitiveComponent*>(Tree.GetLeafInstancesComponent())})
        {
            float Bound = -1;
            if (!Comp || !Comp->GetMaterial(0) ||
                !Comp->GetMaterial(0)->GetScalarParameterValue(FMaterialParameterInfo(TEXT("LiveCount")), Bound) ||
                Bound != Count)
            {
                UE_LOG(LogTelperionVisualQA, Error, TEXT("LiveCount %f expected %d"), Bound, Count);
                return false;
            }
        }

        FVector4f Output(0, 0, 0, 0);
        ENQUEUE_RENDER_COMMAND(TelperionReadClearance)(
            [Resource = Pose->GetResource(), Width = Tree.GetLimbPoseTextureWidth(), Count, Pivot, &Output]
            (FRHICommandListImmediate& Cmd)
        {
            FRHIGPUBufferReadback Readback(TEXT("TelperionClearance"));
            FRDGBuilder Graph(Cmd);
            auto* Buffer = Graph.CreateBuffer(FRDGBufferDesc::CreateStructuredDesc(sizeof(Output), 1), TEXT("Clearance"));
            auto* Params = Graph.AllocParameters<FTelperionClearanceTest::FParameters>();
            Params->Pose = Resource->TextureRHI;
            Params->PoseSampler = TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp>::GetRHI();
            Params->Width = Width;
            Params->Count = Count;
            Params->Pivot = FVector3f(Pivot);
            Params->Result = Graph.CreateUAV(Buffer);
            TShaderMapRef<FTelperionClearanceTest> Shader(GetGlobalShaderMap(GMaxRHIFeatureLevel));
            FComputeShaderUtils::AddPass(Graph, RDG_EVENT_NAME("ClearanceTest"), Shader, Params, FIntVector(1, 1, 1));
            AddEnqueueCopyPass(Graph, &Readback, Buffer, sizeof(Output));
            Graph.Execute();
            Cmd.SubmitAndBlockUntilGPUIdle();
            Output = *static_cast<const FVector4f*>(Readback.Lock(sizeof(Output)));
            Readback.Unlock();
        });
        FlushRenderingCommands();
        const FVector Actual(Output.X, Output.Y, Output.Z);
        if (Output.W != 1 || !Actual.Equals(Expected, 0.0001))
        {
            UE_LOG(LogTelperionVisualQA, Error, TEXT("LiveCount %d GPU=%s CPU=%s"), Count, *Actual.ToString(), *Expected.ToString());
            return false;
        }
        return true;
    }

    // A fixed pose isolates clearance from spring motion. The contact must work
    // even when no retained impulse has ever been written at this position.
    bool CheckColliderSweep(UTelperionTreeComponent& Tree)
    {
        const float Rest[3] = {0, 1, 0};
        Tree.SetCustomWindContacts({});
        const FVector Pivot = Tree.EvaluateDeformedPointLocal(0, Rest);
        int32 Samples = 0;
        for (int32 Sweep = 0; Sweep < 15 * 16; ++Sweep)
        {
            const int32 Rate = Sweep % 16;
            // Both shoulders and the push axis. A fixed transverse bias
            // cancels the radial normal on the opposite shoulder.
            const int32 Track = (Sweep / 16) % 5;
            const int32 Angle = Sweep / 80;
            const double Offset = Track == 0 ? 18.0 : Track == 1 ? -19.5 : Track == 2 ? 0.0 : -21.2;
            const double Height = Track == 3 ? -16.0 : Track == 4 ? 16.0 : 0.0;
            const double Step = Rate ? Rate : 6.8;
            for (int32 Phase = 0; Phase < 4; ++Phase)
            {
                Tree.SetCustomWindContacts({});
                double LastDepth = -100;
                double LastMove = 0;
                FVector Previous = Pivot;
                for (int32 Frame = 0; Frame <= FMath::CeilToInt(100.0 / Step); ++Frame)
                {
                    const double X = FMath::Min(100.0, (Frame + Phase * 0.25) * Step);
                    const FVector Center = Pivot + FVector(X - 50, Offset, Height);
                    TelperionContact Contact{};
                    TelperionCoords::PositionToTelperion(Center, Contact.center);
                    Contact.radius = 0.88f;
                    Contact.push[0] = Angle == 0 ? 0 : 1;
                    Contact.push[2] = Angle == 2 ? 0 : 1;
                    Tree.SetCustomWindContacts({Contact}, {0.35f});
                    const FVector Wood = Tree.EvaluateDeformedPointLocal(0, Rest);
                    const FVector Base = Tree.EvaluateDeformedFoliageVertexLocal(0, Rest, FVector::ZeroVector);
                    const FVector Tip = Tree.EvaluateDeformedFoliageVertexLocal(0, Rest, FVector(0, 5, 0));
                    const double Depth = 35 - (Pivot - Center).Size();
                    const double Move = (Wood - Pivot).Size();
                    if (!CheckGpuPivot(Tree, Pivot, Wood, 1) || (Wood - Center).Size() < 34.999 || (Tip - Center).Size() < 34.999 ||
                        !Base.Equals(Wood, 1e-4) || FMath::Abs((Tip - Base).Size() - 5) > 1e-4 ||
                        (Move - LastMove) * (Depth - LastDepth) < -0.001 ||
                        (Frame != 0 && (Wood - Previous).Size() > Step * 3))
                    {
                        UE_LOG(LogTelperionVisualQA, Error, TEXT("Collider sweep failed speed=%.1f angle=%d offset=%.1f height=%.1f phase=%d frame=%d clearance=%.5f stretch=%.6f"),
                            Step, Angle * 45, Offset, Height, Phase, Frame, (Wood - Center).Size(), (Tip - Base).Size() / 5);
                        return false;
                    }
                    LastDepth = Depth;
                    LastMove = Move;
                    Previous = Wood;
                    ++Samples;
                }
            }
        }
        // A branch straddling the travel axis must not span the sphere
        // even when both of its vertices are individually clear.
        FVector Edge[2];
        for (int32 Side = 0; Side < 2; ++Side)
        {
            Tree.SetCustomWindContacts({});
            TelperionContact Directed{};
            Directed.radius = 0.88f;
            Directed.push[0] = 1;
            Directed.push[2] = 1;
            for (double X : {-6.8, 0.0})
            {
                TelperionCoords::PositionToTelperion(Pivot + FVector(X, Side ? -1 : 1, 0), Directed.center);
                Tree.SetCustomWindContacts({Directed}, {0.35f});
            }
            Edge[Side] = Tree.EvaluateDeformedPointLocal(0, Rest);
            if (!CheckGpuPivot(Tree, Pivot, Edge[Side], 1)) return false;
        }
        if ((Edge[1] - Edge[0]).Size() > 6.0)
        {
            UE_LOG(LogTelperionVisualQA, Error, TEXT("Split branch edge %.4f"), (Edge[1] - Edge[0]).Size());
            return false;
        }

        TelperionContact A{}, B{};
        A.radius = B.radius = 0.88f;
        A.push[2] = B.push[2] = 1;
        const FVector First = Pivot - FVector(10, 0, 0);
        const FVector Second = Pivot + FVector(30, 0, 0);
        TelperionCoords::PositionToTelperion(First, A.center);
        TelperionCoords::PositionToTelperion(Second, B.center);
        Tree.SetCustomWindContacts({A, B}, {0.35f, 0.35f});
        const FVector Both = Tree.EvaluateDeformedPointLocal(0, Rest);
        if ((Both - First).Size() < 34.999 || (Both - Second).Size() < 34.999 ||
            !CheckGpuPivot(Tree, Pivot, Both, 2))
        {
            UE_LOG(LogTelperionVisualQA, Error, TEXT("Overlap failed %s"), *Both.ToString());
            return false;
        }
        TelperionContact Bad = A;
        Bad.radius = 0;
        Tree.SetCustomWindContacts({Bad}, {0.35f});
        if (!CheckGpuPivot(Tree, Pivot, Both, 2)) return false;
        Tree.SetCustomWindContacts({A}, {INFINITY});
        if (!CheckGpuPivot(Tree, Pivot, Both, 2)) return false;

        // Measure this specimen's padded radius at the center. When the two
        // transition bands meet, stay near the gap instead of exiting through a pole.
        Tree.SetCustomWindContacts({});
        TelperionCoords::PositionToTelperion(Pivot, A.center);
        Tree.SetCustomWindContacts({A}, {0.35f});
        const double Radius = (Tree.EvaluateDeformedPointLocal(0, Rest) - Pivot).Size();
        for (double Gap : {0.2, -0.5})
        {
            Tree.SetCustomWindContacts({});
            const FVector Left = Pivot - FVector(Radius, 0, 0);
            const FVector Right = Pivot + FVector(Radius + Gap, 0, 0);
            TelperionCoords::PositionToTelperion(Left, A.center);
            TelperionCoords::PositionToTelperion(Right, B.center);
            Tree.SetCustomWindContacts({A, B}, {0.35f, 0.35f});
            const FVector Pinched = Tree.EvaluateDeformedPointLocal(0, Rest);
            if ((Pinched - Left).Size() < Radius - 0.001 || (Pinched - Right).Size() < Radius - 0.001 ||
                (Pinched - Pivot).Size() > 10 || !CheckGpuPivot(Tree, Pivot, Pinched, 2))
            {
                UE_LOG(LogTelperionVisualQA, Error, TEXT("Pinched gap %.2f moved %.4f"), Gap, (Pinched - Pivot).Size());
                return false;
            }
        }
        Tree.SetCustomWindContacts({});
        if (!CheckGpuPivot(Tree, Pivot, Pivot, 0)) return false;
        UE_LOG(LogTelperionVisualQA, Display, TEXT("Collider sweep passed %d samples"), Samples);
        return Tree.EvaluateDeformedPointLocal(0, Rest).Equals(Pivot, 1e-4);
    }

    UMaterial* CreateMatteGroundMaterial(UObject* Outer)
    {
        UMaterial* Mat = NewObject<UMaterial>(Outer, TEXT("M_TelperionQAGround"), RF_Transient);
        Mat->MaterialDomain = MD_Surface;
        Mat->BlendMode = BLEND_Opaque;
        Mat->SetShadingModel(MSM_DefaultLit);
        Mat->TwoSided = false;

        auto* ColorExpr = NewObject<UMaterialExpressionConstant3Vector>(Mat);
        // Realistic neutral matte daylight ground (~0.18 linear, matching WebGPU Studio's neutral ground)
        // so shadows read cleanly without blowing out sunlit ground or crushing bark/foliage by contrast.
        ColorExpr->Constant = FLinearColor(0.175f, 0.175f, 0.180f, 1.0f);
        Mat->GetExpressionCollection().AddExpression(ColorExpr);
        ColorExpr->Material = Mat;

        auto* RoughExpr = NewObject<UMaterialExpressionConstant>(Mat);
        RoughExpr->R = 0.94f;
        Mat->GetExpressionCollection().AddExpression(RoughExpr);
        RoughExpr->Material = Mat;

        auto* SpecExpr = NewObject<UMaterialExpressionConstant>(Mat);
        SpecExpr->R = 0.06f;
        Mat->GetExpressionCollection().AddExpression(SpecExpr);
        SpecExpr->Material = Mat;

        UMaterialEditorOnlyData* EditorData = Mat->GetEditorOnlyData();
        EditorData->BaseColor.Connect(0, ColorExpr);
        EditorData->Roughness.Connect(0, RoughExpr);
        EditorData->Specular.Connect(0, SpecExpr);

        Mat->PreEditChange(nullptr);
        Mat->PostEditChange();
        return Mat;
    }

    bool SaveRenderTargetPNG(UTextureRenderTarget2D* RT, const FString& FilePath)
    {
        if (!RT)
        {
            return false;
        }
        FTextureRenderTargetResource* Res = RT->GameThread_GetRenderTargetResource();
        if (!Res)
        {
            return false;
        }
        const int32 W = RT->SizeX;
        const int32 H = RT->SizeY;
        TArray<FColor> Pixels;
        if (RT->RenderTargetFormat == RTF_RGBA16f)
        {
            TArray<FLinearColor> LinearPixels;
            LinearPixels.Reserve(W * H);
            FReadSurfaceDataFlags ReadFlags(RCM_MinMax, CubeFace_MAX);
            ReadFlags.SetLinearToGamma(false);
            if (!Res->ReadLinearColorPixels(LinearPixels, ReadFlags) || LinearPixels.Num() != W * H)
            {
                return false;
            }
            Pixels.SetNumUninitialized(W * H);
            for (int32 i = 0; i < W * H; ++i)
            {
                const FLinearColor Clamped(
                    FMath::Clamp(LinearPixels[i].R, 0.0f, 1.0f),
                    FMath::Clamp(LinearPixels[i].G, 0.0f, 1.0f),
                    FMath::Clamp(LinearPixels[i].B, 0.0f, 1.0f),
                    1.0f);
                Pixels[i] = Clamped.ToFColor(true);
                Pixels[i].A = 255;
            }
        }
        else
        {
            Pixels.Reserve(W * H);
            FReadSurfaceDataFlags ReadFlags(RCM_UNorm, CubeFace_MAX);
            ReadFlags.SetLinearToGamma(false);
            if (!Res->ReadPixels(Pixels, ReadFlags) || Pixels.Num() != W * H)
            {
                return false;
            }
            for (FColor& P : Pixels)
            {
                P.A = 255;
            }
        }
        TArray64<uint8> PngData;
        FImageUtils::PNGCompressImageArray(W, H, TArrayView64<const FColor>(Pixels.GetData(), Pixels.Num()), PngData);
        if (PngData.Num() == 0)
        {
            return false;
        }
        return FFileHelper::SaveArrayToFile(PngData, *FilePath);
    }

    FString EscapeQAString(const FString& In)
    {
        FString Out = In;
        Out.ReplaceInline(TEXT("\\"), TEXT("\\\\"));
        Out.ReplaceInline(TEXT("\""), TEXT("\\\""));
        return Out;
    }
}

int32 UTelperionVisualQACommandlet::Main(const FString& Params)
{
    FString RecookDir;
    if (FParse::Value(*Params, TEXT("RecookDefaults="), RecookDir) && !RecookDir.IsEmpty())
    {
        return RunRecookDefaults(RecookDir);
    }

    FString OutDir = TEXT("/tmp/telperion-gallery/ue-visual-qa");
    FParse::Value(*Params, TEXT("OutDir="), OutDir);

    FString PresetId = TEXT("oregon-white-oak");
    FParse::Value(*Params, TEXT("Preset="), PresetId);

    int32 AgeYears = 40;
    FParse::Value(*Params, TEXT("Age="), AgeYears);

    int32 Seed = 42;
    FParse::Value(*Params, TEXT("Seed="), Seed);

    return RunVisualQA(OutDir, PresetId, AgeYears, Seed);
}

int32 UTelperionVisualQACommandlet::RunRecookDefaults(const FString& TargetDir)
{
    UE_LOG(LogTelperionVisualQA, Display, TEXT("Re-cooking Telperion default Path B PBR assets into %s"), *TargetDir);
    IFileManager::Get().MakeDirectory(*TargetDir, true);

    auto PreparePkg = [](const FString& LongPkgName) -> UPackage*
    {
        if (UPackage* Existing = FindPackage(nullptr, *LongPkgName))
        {
            ResetLoaders(Existing);
        }
        return CreatePackage(*LongPkgName);
    };

    auto SaveAsset = [](UPackage* Pkg, UObject* Obj, const FString& OutFile) -> bool
    {
        IFileManager::Get().MakeDirectory(*FPaths::GetPath(OutFile), true);
        FSavePackageArgs Args;
        Args.TopLevelFlags = RF_Public | RF_Standalone;
        Args.SaveFlags = SAVE_NoError;
        return UPackage::SavePackage(Pkg, Obj, *OutFile, Args);
    };

    // 1. Identity 1xPoseTextureRows RGBA32F pose texture.
    UPackage* TexPkg = PreparePkg(TEXT("/Telperion/Materials/T_TelperionIdentityLimbPose"));
    UTexture2D* IdentityTex = FindObject<UTexture2D>(TexPkg, TEXT("T_TelperionIdentityLimbPose"));
    if (!IdentityTex)
    {
        IdentityTex = NewObject<UTexture2D>(
            TexPkg, TEXT("T_TelperionIdentityLimbPose"), RF_Public | RF_Standalone);
    }
    IdentityTex->SRGB = false;
    IdentityTex->CompressionSettings = TC_HDR_F32;
    IdentityTex->Filter = TF_Nearest;
    IdentityTex->AddressX = TA_Clamp;
    IdentityTex->AddressY = TA_Clamp;
    IdentityTex->LODGroup = TEXTUREGROUP_Pixels2D;
    IdentityTex->NeverStream = true;
    IdentityTex->MipGenSettings = TMGS_NoMipmaps;
    float IdentityPixels[FTelperionDefaultMaterials::PoseTextureRows * 4];
    FMemory::Memzero(IdentityPixels, sizeof(IdentityPixels));
    IdentityPixels[2 * 4 + 3] = 1.0f; // Identity BaseQuat W
    IdentityPixels[3 * 4 + 2] = 1.0f; // Default DirUE +Z
    IdentityTex->Source.Init(
        1, FTelperionDefaultMaterials::PoseTextureRows, 1, 1, TSF_RGBA32F,
        reinterpret_cast<const uint8*>(IdentityPixels));
    IdentityTex->PostEditChange();

    const FString TexFile = FPaths::Combine(TargetDir, TEXT("T_TelperionIdentityLimbPose.uasset"));
    if (!SaveAsset(TexPkg, IdentityTex, TexFile))
    {
        UE_LOG(LogTelperionVisualQA, Error, TEXT("Failed to save %s"), *TexFile);
        return 1;
    }

    auto ObtainFreshMaterial = [&](const TCHAR* PkgPath, const TCHAR* ObjName, UPackage*& OutPkg) -> UMaterial*
    {
        OutPkg = PreparePkg(PkgPath);
        UMaterial* Mat = FindObject<UMaterial>(OutPkg, ObjName);
        if (!Mat)
        {
            Mat = NewObject<UMaterial>(OutPkg, ObjName, RF_Public | RF_Standalone);
        }
        else
        {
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
        }
        return Mat;
    };

    // 2. Path B procedural PBR bark material (reuses float32 IdentityTex as linear compile placeholder; zero static bitmaps).
    UPackage* BarkPkg = nullptr;
    UMaterial* BarkMat = ObtainFreshMaterial(
        TEXT("/Telperion/Materials/M_TelperionDefaultBark"), TEXT("M_TelperionDefaultBark"), BarkPkg);
    FTelperionDefaultMaterials::PopulateDefaultBarkMaterial(BarkMat, IdentityTex);

    // 3. Path B procedural PBR foliage material.
    UPackage* FolPkg = nullptr;
    UMaterial* FolMat = ObtainFreshMaterial(
        TEXT("/Telperion/Materials/M_TelperionDefaultFoliage"), TEXT("M_TelperionDefaultFoliage"), FolPkg);
    FTelperionDefaultMaterials::PopulateDefaultFoliageMaterial(FolMat, IdentityTex);

    // 4. Lightweight opaque two-sided HWRT canopy proxy material (zero AnyHit, zero textures).
    UPackage* FolRtPkg = nullptr;
    UMaterial* FolRtMat = ObtainFreshMaterial(
        TEXT("/Telperion/Materials/M_TelperionDefaultFoliageRt"), TEXT("M_TelperionDefaultFoliageRt"), FolRtPkg);
    FTelperionDefaultMaterials::PopulateDefaultFoliageRtMaterial(FolRtMat);

    // 5. The wood a cut lays bare.
    UPackage* CutPkg = nullptr;
    UMaterial* CutMat = ObtainFreshMaterial(
        TEXT("/Telperion/Materials/M_TelperionDefaultCutWood"), TEXT("M_TelperionDefaultCutWood"), CutPkg);
    FTelperionDefaultMaterials::PopulateDefaultCutWoodMaterial(CutMat, IdentityTex);

    if (GShaderCompilingManager)
    {
        GShaderCompilingManager->FinishAllCompilation();
    }
    FAssetCompilingManager::Get().FinishAllCompilation();

    // Fail loudly if either HLSL shader produced a compile error or failed to produce a valid shadermap.
    auto VerifyMaterialCompiled = [](UMaterial* Mat, const TCHAR* Name) -> bool
    {
        if (!Mat)
        {
            return false;
        }
        FMaterialResource* Res = Mat->GetMaterialResource(GMaxRHIShaderPlatform);
        if (!Res)
        {
            UE_LOG(LogTelperionVisualQA, Error, TEXT("%s has no FMaterialResource for GMaxRHIShaderPlatform"), Name);
            return false;
        }
        // The editor compiles a shader when it is first drawn, so ask for all of them here.
        Res->CacheShaders(EMaterialShaderPrecompileMode::Synchronous);
        Res->SubmitCompileJobs_GameThread(EShaderCompileJobPriority::High);
        GShaderCompilingManager->FinishAllCompilation();
        if (Res->GetCompileErrors().Num() > 0)
        {
            for (const FString& Err : Res->GetCompileErrors())
            {
                UE_LOG(LogTelperionVisualQA, Error, TEXT("%s HLSL compile error: %s"), Name, *Err);
            }
            return false;
        }
        if (!Res->GetGameThreadShaderMap())
        {
            UE_LOG(LogTelperionVisualQA, Error, TEXT("%s produced no valid GameThreadShaderMap (shader compile failed)"), Name);
            return false;
        }
        return true;
    };

    if (!VerifyMaterialCompiled(BarkMat, TEXT("M_TelperionDefaultBark")) ||
        !VerifyMaterialCompiled(FolMat, TEXT("M_TelperionDefaultFoliage")) ||
        !VerifyMaterialCompiled(FolRtMat, TEXT("M_TelperionDefaultFoliageRt")) ||
        !VerifyMaterialCompiled(CutMat, TEXT("M_TelperionDefaultCutWood")))
    {
        return 2;
    }

    const FString BarkFile = FPaths::Combine(TargetDir, TEXT("M_TelperionDefaultBark.uasset"));
    const FString FolFile = FPaths::Combine(TargetDir, TEXT("M_TelperionDefaultFoliage.uasset"));
    const FString FolRtFile = FPaths::Combine(TargetDir, TEXT("M_TelperionDefaultFoliageRt.uasset"));
    const FString CutFile = FPaths::Combine(TargetDir, TEXT("M_TelperionDefaultCutWood.uasset"));
    if (!SaveAsset(BarkPkg, BarkMat, BarkFile) ||
        !SaveAsset(FolPkg, FolMat, FolFile) ||
        !SaveAsset(FolRtPkg, FolRtMat, FolRtFile) ||
        !SaveAsset(CutPkg, CutMat, CutFile))
    {
        UE_LOG(LogTelperionVisualQA, Error, TEXT("Failed to save material uassets into %s"), *TargetDir);
        return 3;
    }

    UE_LOG(LogTelperionVisualQA, Display, TEXT("Successfully re-cooked all 4 default materials and the pose texture into %s"), *TargetDir);
    return 0;
}

int32 UTelperionVisualQACommandlet::RunVisualQA(
    const FString& OutDir,
    const FString& PresetId,
    int32 AgeYears,
    int32 Seed)
{
    IFileManager::Get().MakeDirectory(*OutDir, true);
    UE_LOG(LogTelperionVisualQA, Display,
        TEXT("Starting offscreen Vulkan Visual QA: preset=%s age=%d seed=%d out=%s"),
        *PresetId, AgeYears, Seed, *OutDir);

    UWorld* World = UWorld::CreateWorld(EWorldType::Game, false, TEXT("TelperionVisualQAWorld"));
    if (!World)
    {
        UE_LOG(LogTelperionVisualQA, Error, TEXT("Failed to create UWorld"));
        return 1;
    }
    FWorldContext& WorldContext = GEngine->CreateNewWorldContext(EWorldType::Game);
    WorldContext.SetCurrentWorld(World);
    World->InitializeActorsForPlay(FURL());
    World->BeginPlay();
    if (AWorldSettings* WS = World->GetWorldSettings())
    {
        WS->NotifyBeginPlay();
    }

    auto TeardownWorld = [&]()
    {
        if (World)
        {
            World->EndPlay(EEndPlayReason::Quit);
            GEngine->DestroyWorldContext(World);
            World->DestroyWorld(false);
            World = nullptr;
        }
    };

    // 1. Neutral matte sunlit ground plane (120m x 120m at Z = 0).
    //    Use SpawnActorDeferred and set Mobility = Movable BEFORE SetStaticMesh so UE5 applies mesh & scale cleanly.
    AStaticMeshActor* GroundActor = World->SpawnActorDeferred<AStaticMeshActor>(
        AStaticMeshActor::StaticClass(), FTransform::Identity);
    UStaticMesh* PlaneMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane.Plane"));
    UMaterial* GroundMat = CreateMatteGroundMaterial(GroundActor);
    if (GroundActor && PlaneMesh)
    {
        UStaticMeshComponent* GroundComp = GroundActor->GetStaticMeshComponent();
        GroundComp->SetMobility(EComponentMobility::Movable);
        GroundComp->SetStaticMesh(PlaneMesh);
        GroundComp->SetMaterial(0, GroundMat);
        GroundComp->SetCastShadow(false);
        GroundComp->SetCollisionProfileName(TEXT("BlockAll"));
        GroundActor->FinishSpawning(FTransform(FRotator::ZeroRotator, FVector::ZeroVector, FVector(6500.0f, 6500.0f, 1.0f)));
        GroundComp->MarkRenderStateDirty();
        if (FParse::Param(FCommandLine::Get(), TEXT("Cuts")))
        {
            // What falls fast may pass a sheet: 50 m of ground under it.
            GroundComp->SetCollisionEnabled(ECollisionEnabled::NoCollision);
            UBoxComponent* Earth = NewObject<UBoxComponent>(GroundActor);
            Earth->SetBoxExtent(FVector(300000.0, 300000.0, 2500.0));
            Earth->SetCollisionProfileName(TEXT("BlockAll"));
            Earth->SetWorldLocation(FVector(0.0, 0.0, -2500.0));
            Earth->RegisterComponent();
        }
    }

    // 2. Calibrated sunlit atmosphere: Movable DirectionalLight at 30 deg elevation + SkyLight + SkyAtmosphere.
    //    Yaw = 140 deg places the low-angle afternoon sun cleanly under the lower oak boughs so the
    //    trunk & root flare receive direct raking sunlight while the crown casts a crisp ground shadow.
    const FRotator SunRot(-30.0f, 140.0f, 0.0f);
    ADirectionalLight* SunActor = World->SpawnActorDeferred<ADirectionalLight>(
        ADirectionalLight::StaticClass(), FTransform(SunRot, FVector(0.0f, 0.0f, 1500.0f)));
    UDirectionalLightComponent* SunComp = SunActor ? Cast<UDirectionalLightComponent>(SunActor->GetLightComponent()) : nullptr;
    FRotator ActualSunRot = SunRot;
    if (SunActor)
    {
        if (SunComp)
        {
            SunComp->SetMobility(EComponentMobility::Movable);
            SunComp->SetIntensity(5.6f);
            SunComp->SetLightColor(FLinearColor(1.0f, 0.96f, 0.90f));
            SunComp->SetCastShadows(true);
            SunComp->CastDynamicShadows = true;
            SunComp->SetAtmosphereSunLight(true);
            SunComp->DynamicShadowDistanceMovableLight = 20000.0f;
            SunComp->DynamicShadowCascades = 4;
            SunComp->CascadeDistributionExponent = 2.0f;
            SunComp->ShadowBias = 0.25f;
            SunComp->ShadowSlopeBias = 0.35f;
        }
        SunActor->FinishSpawning(FTransform(SunRot, FVector(0.0f, 0.0f, 1500.0f)));
        // UE 5.9's ADirectionalLight constructor initializes a -46 deg relative pitch on its root
        // component, and SpawnActorDeferred defaults to MultiplyWithRoot (composing -46 + -30 = -76 deg
        // overhead!). Explicitly reset actor + component world rotation right after FinishSpawning and
        // BEFORE SkyLight warm-up so Oak 01-03, 04, and Maple 05-08 share identical 30-deg daylight.
        SunActor->SetActorRotation(SunRot);
        if (SunComp)
        {
            SunComp->SetWorldRotation(SunRot);
            SunComp->MarkRenderStateDirty();
            ActualSunRot = SunComp->GetComponentRotation().GetNormalized();
            const FVector ActualSunFwd = SunComp->GetComponentQuat().GetForwardVector().GetSafeNormal();
            UE_LOG(LogTelperionVisualQA, Display,
                TEXT("DirectionalLight calibrated: desired=(P=%.2f Y=%.2f R=%.2f) actual=(P=%.2f Y=%.2f R=%.2f) fwd=(%.4f, %.4f, %.4f)"),
                SunRot.Pitch, SunRot.Yaw, SunRot.Roll,
                ActualSunRot.Pitch, ActualSunRot.Yaw, ActualSunRot.Roll,
                ActualSunFwd.X, ActualSunFwd.Y, ActualSunFwd.Z);
            if (FMath::Abs(FMath::FindDeltaAngleDegrees(ActualSunRot.Pitch, SunRot.Pitch)) > 0.5f ||
                FMath::Abs(FMath::FindDeltaAngleDegrees(ActualSunRot.Yaw, SunRot.Yaw)) > 0.5f)
            {
                UE_LOG(LogTelperionVisualQA, Error,
                    TEXT("DirectionalLight rotation mismatch after SetActorRotation: actual=(P=%.2f Y=%.2f) desired=(P=%.2f Y=%.2f)"),
                    ActualSunRot.Pitch, ActualSunRot.Yaw, SunRot.Pitch, SunRot.Yaw);
                TeardownWorld();
                return 5;
            }
        }
    }

    ASkyAtmosphere* SkyAtmo = World->SpawnActor<ASkyAtmosphere>(FVector::ZeroVector, FRotator::ZeroRotator);
    if (SkyAtmo)
    {
        if (USkyAtmosphereComponent* AtmoComp = SkyAtmo->FindComponentByClass<USkyAtmosphereComponent>())
        {
            AtmoComp->SetGroundAlbedo(FColor(145, 140, 125, 255));
            AtmoComp->SetMultiScatteringFactor(1.35f);
            AtmoComp->SetRayleighScatteringScale(0.024f);
            AtmoComp->SetMieScatteringScale(0.015f);
        }
    }

    ASkyLight* SkyActor = World->SpawnActorDeferred<ASkyLight>(
        ASkyLight::StaticClass(), FTransform(FVector(0.0f, 0.0f, 1500.0f)));
    if (SkyActor && SkyActor->GetLightComponent())
    {
        USkyLightComponent* SkyComp = SkyActor->GetLightComponent();
        SkyComp->SetMobility(EComponentMobility::Movable);
        SkyComp->SourceType = SLS_CapturedScene;
        // SceneCapture2D in a headless commandlet has no main viewport to drive bRealTimeCapture
        // (USkyLightComponent::UpdateSkyCaptureContents skips real-time lights), so we capture
        // synchronously via RecaptureSky() + UpdateAllSkyCaptures() AFTER warm-up render frames
        // have populated the SkyAtmosphere LUTs.
        SkyComp->bRealTimeCapture = false;
        SkyComp->bLowerHemisphereIsBlack = false;
        SkyComp->LowerHemisphereColor = FLinearColor(1.75f, 1.65f, 1.46f, 1.0f);
        SkyComp->SetLightColor(FLinearColor(1.0f, 0.90f, 0.76f));
        SkyComp->SetIntensity(3.85f);
        SkyComp->SetCastShadows(false);
        SkyActor->FinishSpawning(FTransform(FVector(0.0f, 0.0f, 1500.0f)));
    }

    // 3. Spawn unconfigured ATelperionTreeActor (default Path B materials & runtime meshes).
    FActorSpawnParameters SpawnParams;
    SpawnParams.SpawnCollisionHandlingOverride = ESpawnActorCollisionHandlingMethod::AlwaysSpawn;
    ATelperionTreeActor* TreeActor = World->SpawnActorDeferred<ATelperionTreeActor>(
        ATelperionTreeActor::StaticClass(), FTransform::Identity);
    if (!TreeActor || !TreeActor->TreeComponent)
    {
        UE_LOG(LogTelperionVisualQA, Error, TEXT("Failed to spawn ATelperionTreeActor"));
        TeardownWorld();
        return 2;
    }
    UTelperionTreeComponent* TreeComp = TreeActor->TreeComponent;
    TreeComp->PresetId = PresetId;
    TreeComp->Seed = Seed;
    TreeComp->InitialAgeYears = AgeYears;
    TreeComp->MaxAgeYears = FMath::Max(80, AgeYears + 10);
    TreeComp->SeasonFraction = 1.0f;
    TreeComp->bAutoGenerateOnBeginPlay = true;
    TreeActor->FinishSpawning(FTransform::Identity);
    if (!TreeActor->HasActorBegunPlay())
    {
        TreeActor->DispatchBeginPlay();
    }

    // Secondary blooming yoshino-cherry check to prove FlowerInstances MaterialIndex == 0 as well.
    int32 CherryLeafMatIdx = INDEX_NONE;
    int32 CherryFlowerMatIdx = INDEX_NONE;
    int32 CherryFlowerCount = 0;
    {
        ATelperionTreeActor* Cherry = World->SpawnActorDeferred<ATelperionTreeActor>(
            ATelperionTreeActor::StaticClass(), FTransform(FVector(50000.0f, 0.0f, 0.0f)));
        if (Cherry && Cherry->TreeComponent)
        {
            Cherry->TreeComponent->PresetId = TEXT("yoshino-cherry");
            Cherry->TreeComponent->Seed = 42;
            Cherry->TreeComponent->InitialAgeYears = 14;
            Cherry->TreeComponent->MaxAgeYears = 30;
            Cherry->TreeComponent->SeasonFraction = 1.0f; // Canonical peak bloom.
            Cherry->TreeComponent->bAutoGenerateOnBeginPlay = true;
            Cherry->FinishSpawning(FTransform(FVector(50000.0f, 0.0f, 0.0f)));
            if (!Cherry->HasActorBegunPlay())
            {
                Cherry->DispatchBeginPlay();
            }
            CherryLeafMatIdx = Cherry->TreeComponent->GetLeafSectionMaterialIndex();
            CherryFlowerMatIdx = Cherry->TreeComponent->GetFlowerSectionMaterialIndex();
            if (UInstancedStaticMeshComponent* FC = Cherry->TreeComponent->GetFlowerInstancesComponent())
            {
                CherryFlowerCount = FC->GetInstanceCount();
            }
            Cherry->Destroy();
        }
    }

    // Finish all Vulkan shader compilations before capturing any frame.
    if (GShaderCompilingManager)
    {
        GShaderCompilingManager->FinishAllCompilation();
    }
    FAssetCompilingManager::Get().FinishAllCompilation();

    auto QueryWoodMeshStats = [](UTelperionTreeComponent* Comp, int32& OutVerts, int32& OutTris, TArray<FVector>* OutPositions)
    {
        OutVerts = 0;
        OutTris = 0;
        if (OutPositions)
        {
            OutPositions->Reset();
        }
        if (!Comp)
        {
            return;
        }
        if (UStaticMeshComponent* SMC = Comp->GetWoodStaticMeshComponent())
        {
            if (UStaticMesh* SM = SMC->GetStaticMesh())
            {
                if (const FStaticMeshRenderData* RD = SM->GetRenderData())
                {
                    if (RD->LODResources.Num() > 0)
                    {
                        const FStaticMeshLODResources& Lod0 = RD->LODResources[0];
                        OutVerts = static_cast<int32>(Lod0.VertexBuffers.PositionVertexBuffer.GetNumVertices());
                        OutTris = Lod0.GetNumTriangles();
                        if (OutPositions && OutVerts > 0)
                        {
                            OutPositions->Reserve(OutVerts);
                            for (int32 vi = 0; vi < OutVerts; ++vi)
                            {
                                OutPositions->Add(FVector(Lod0.VertexBuffers.PositionVertexBuffer.VertexPosition(vi)));
                            }
                        }
                        return;
                    }
                }
            }
        }
        if (UProceduralMeshComponent* PMC = Comp->GetWoodMeshComponent())
        {
            if (const FProcMeshSection* Sec = PMC->GetProcMeshSection(0))
            {
                OutVerts = Sec->ProcVertexBuffer.Num();
                OutTris = Sec->ProcIndexBuffer.Num() / 3;
                if (OutPositions && OutVerts > 0)
                {
                    OutPositions->Reserve(OutVerts);
                    for (const FProcMeshVertex& V : Sec->ProcVertexBuffer)
                    {
                        OutPositions->Add(V.Position);
                    }
                }
            }
        }
    };

    UPrimitiveComponent* WoodComp = TreeComp->GetActiveWoodComponent();
    UInstancedStaticMeshComponent* LeafComp = TreeComp->GetLeafInstancesComponent();
    UInstancedStaticMeshComponent* FlowerComp = TreeComp->GetFlowerInstancesComponent();
    if (!WoodComp || !LeafComp)
    {
        UE_LOG(LogTelperionVisualQA, Error, TEXT("WoodMesh or LeafInstances missing on ATelperionTreeActor"));
        TeardownWorld();
        return 3;
    }

    const int32 LeafSectionMatIdx = TreeComp->GetLeafSectionMaterialIndex();
    const int32 FlowerSectionMatIdx = TreeComp->GetFlowerSectionMaterialIndex();
    const int32 LeafCount = LeafComp->GetInstanceCount();
    const int32 FlowerCount = FlowerComp ? FlowerComp->GetInstanceCount() : 0;
    int32 WoodVerts = 0;
    int32 WoodTris = 0;
    TArray<FVector> WoodVertPositions;
    QueryWoodMeshStats(TreeComp, WoodVerts, WoodTris, &WoodVertPositions);
    const bool bWoodMatBound = WoodComp->GetMaterial(0) != nullptr;
    const bool bLeafMatBound = LeafComp->GetMaterial(0) != nullptr;
    const bool bLeafCastShadow = LeafComp->CastShadow != 0 && LeafComp->bCastDynamicShadow != 0;
    const bool bLeafEvalWPO = LeafComp->bEvaluateWorldPositionOffset != 0;

    UE_LOG(LogTelperionVisualQA, Display,
        TEXT("Tree built: wood_verts=%d wood_tris=%d leaves=%d flowers=%d leaf_mat_idx=%d cherry_flower_mat_idx=%d"),
        WoodVerts, WoodTris, LeafCount, FlowerCount, LeafSectionMatIdx, CherryFlowerMatIdx);

    // 4. Configure 1280x720 16-bit float offscreen SceneCapture2D (tone-curved linear HDR -> exact sRGB PNG)
    //    so dark bark/leaf shadows keep full smooth tonal gradation with zero 8-bit linear quantization.
    const bool bGallery = FParse::Param(FCommandLine::Get(), TEXT("LeafGallery"));
    const bool bDistances = FParse::Param(FCommandLine::Get(), TEXT("Distances"));
    const int32 Width = bGallery ? 1024 : bDistances ? 1920 : 1280;
    const int32 Height = bGallery ? 1024 : bDistances ? 1080 : 720;
    UTextureRenderTarget2D* RT = NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("TelperionVisualQART"));
    RT->RenderTargetFormat = RTF_RGBA16f;
    RT->bAutoGenerateMips = false;
    RT->ClearColor = FLinearColor(0.0f, 0.0f, 0.0f, 1.0f);
    RT->InitAutoFormat(Width, Height);
    RT->UpdateResourceImmediate(true);

    ASceneCapture2D* CapActor = World->SpawnActor<ASceneCapture2D>(FVector::ZeroVector, FRotator::ZeroRotator);
    USceneCaptureComponent2D* CapComp = CapActor->GetCaptureComponent2D();
    CapComp->TextureTarget = RT;
    CapComp->CaptureSource = ESceneCaptureSource::SCS_FinalToneCurveHDR;
    CapComp->bCaptureEveryFrame = false;
    CapComp->bCaptureOnMovement = false;
    CapComp->bAlwaysPersistRenderingState = true;
    CapComp->FOVAngle = 50.0f;
    CapComp->ShowFlags.SetDynamicShadows(true);
    CapComp->ShowFlags.SetLighting(true);
    CapComp->ShowFlags.SetAtmosphere(true);
    CapComp->ShowFlags.SetSkyLighting(true);
    CapComp->ShowFlags.SetPostProcessing(true);
    CapComp->ShowFlags.SetTonemapper(true);
    CapComp->ShowFlags.SetAntiAliasing(true);
    CapComp->ShowFlags.SetMotionBlur(false);
    CapComp->ShowFlags.SetBloom(false);

    // Lock exposure deterministically from frame 1 (AEM_Manual without physical camera EV100)
    // and disable vignette so Oak (01-04) and Maple (05-08) have identical daylight exposure
    // and honest A/B leaf shadow comparisons with zero adaptation drift.
    CapComp->PostProcessBlendWeight = 1.0f;
    CapComp->PostProcessSettings.bOverride_AutoExposureMethod = true;
    CapComp->PostProcessSettings.AutoExposureMethod = EAutoExposureMethod::AEM_Manual;
    CapComp->PostProcessSettings.bOverride_AutoExposureApplyPhysicalCameraExposure = true;
    CapComp->PostProcessSettings.AutoExposureApplyPhysicalCameraExposure = false;
    CapComp->PostProcessSettings.bOverride_AutoExposureBias = true;
    CapComp->PostProcessSettings.AutoExposureBias = 0.65f;
    CapComp->PostProcessSettings.bOverride_VignetteIntensity = true;
    CapComp->PostProcessSettings.VignetteIntensity = 0.0f;
    CapComp->PostProcessSettings.bOverride_LocalExposureHighlightContrastScale = true;
    CapComp->PostProcessSettings.LocalExposureHighlightContrastScale = 1.0f;
    CapComp->PostProcessSettings.bOverride_LocalExposureShadowContrastScale = true;
    CapComp->PostProcessSettings.LocalExposureShadowContrastScale = 1.0f;
    CapComp->PostProcessSettings.bOverride_LocalExposureDetailStrength = true;
    CapComp->PostProcessSettings.LocalExposureDetailStrength = 1.0f;
    // Soften ACES Filmic shadow toe (default 0.55 crushes deep crimson/bark shadows relative to WebGPU AgX).
    CapComp->PostProcessSettings.bOverride_FilmToe = true;
    CapComp->PostProcessSettings.FilmToe = 0.46f;

    // Helper to flush both the render thread and Vulkan GPU execution cleanly.
    auto WaitGpuIdle = []()
    {
        ENQUEUE_RENDER_COMMAND(TelperionWaitGpuIdle)([](FRHICommandListImmediate& RHICmdList)
        {
            RHICmdList.SubmitAndBlockUntilGPUIdle();
        });
        FlushRenderingCommands();
    };

    auto AdvanceWorldTick = [&](float Dt)
    {
        ++GFrameCounter;
        ++GFrameNumber;
        World->Tick(LEVELTICK_All, Dt);
    };

    // Warm up scene & render initial frames so SceneCapture2D triggers all sky, ground, and
    // material shader permutations, THEN finish all shader/asset compilation so SkyLight sees
    // bCaptureIsComplete == true (SLCS_CapturedAndComplete) on its synchronous capture before Shot 1.
    CapActor->SetActorLocationAndRotation(FVector(0.0, -1200.0, 500.0), FRotator(-15.0, 90.0, 0.0));
    for (int32 i = 0; i < 2; ++i)
    {
        AdvanceWorldTick(1.0f / 60.0f);
        CapComp->CaptureScene();
        FlushRenderingCommands();
    }
    if (GShaderCompilingManager)
    {
        GShaderCompilingManager->FinishAllCompilation();
    }
    FAssetCompilingManager::Get().FinishAllCompilation();
    for (int32 i = 0; i < 4; ++i)
    {
        AdvanceWorldTick(1.0f / 60.0f);
        CapComp->CaptureScene();
        FlushRenderingCommands();
    }
    WaitGpuIdle();
    if (SkyActor && SkyActor->GetLightComponent())
    {
        SkyActor->GetLightComponent()->RecaptureSky();
    }
    World->UpdateAllSkyCaptures();
    FlushRenderingCommands();
    WaitGpuIdle();
    for (int32 i = 0; i < 4; ++i)
    {
        AdvanceWorldTick(1.0f / 60.0f);
        CapComp->CaptureScene();
        FlushRenderingCommands();
    }
    WaitGpuIdle();
    if (SkyActor && SkyActor->GetLightComponent())
    {
        USkyLightComponent* SC = SkyActor->GetLightComponent();
        UE_LOG(LogTelperionVisualQA, Display,
            TEXT("SkyLight warm-up complete: realtime=%d intensity=%.2f"),
            SC->IsRealTimeCaptureEnabled() ? 1 : 0, SC->Intensity);
    }

    // Derive deterministic camera framing from actual spawned tree bounds and sun direction.
    const FBox WoodBox = WoodComp->Bounds.GetBox();
    const FBox LeafBox = LeafComp->Bounds.GetBox();
    FBox TreeBox = WoodBox;
    if (LeafCount > 0)
    {
        TreeBox += LeafBox;
    }
    const double TreeHeight = FMath::Max(TreeBox.Max.Z, 300.0);
    const double CrownRadius = FMath::Max(FMath::Max(TreeBox.GetExtent().X, TreeBox.GetExtent().Y), 150.0);
    const FVector TreeCenterXY(TreeBox.GetCenter().X, TreeBox.GetCenter().Y, 0.0);

    const FVector SunRayDir = SunComp
        ? SunComp->GetComponentQuat().GetForwardVector().GetSafeNormal()
        : SunRot.Vector().GetSafeNormal();
    const FVector ShadowDirXY = FVector(SunRayDir.X, SunRayDir.Y, 0.0).GetSafeNormal();
    const FVector SunSideXY = -ShadowDirXY;
    const FVector SidePerpXY(-ShadowDirXY.Y, ShadowDirXY.X, 0.0);
    const double SunElevRad = FMath::Asin(FMath::Clamp(-SunRayDir.Z, 0.05, 0.99));
    const double ShadowLen = TreeHeight / FMath::Tan(SunElevRad);

    auto CaptureShot = [&](const FVector& CamLoc, const FVector& LookAt, float FovDeg, const FString& FileName, bool bStepWorld) -> bool
    {
        const FRotator CamRot = (LookAt - CamLoc).Rotation();
        CapActor->SetActorLocationAndRotation(CamLoc, CamRot);
        CapComp->FOVAngle = FovDeg;
        for (int32 w = 0; w < 4; ++w)
        {
            if (bStepWorld)
            {
                AdvanceWorldTick(1.0f / 60.0f);
            }
            CapComp->CaptureScene();
            FlushRenderingCommands();
        }
        WaitGpuIdle();
        const FString FullPath = FPaths::Combine(OutDir, FileName);
        const bool bSaved = SaveRenderTargetPNG(RT, FullPath);
        UE_LOG(LogTelperionVisualQA, Display, TEXT("Captured %s (%s)"), *FullPath, bSaved ? TEXT("OK") : TEXT("FAIL"));
        return bSaved;
    };

    // Shot 1: 3/4 establishing shot showing full tree, crown silhouette, and stretched ground shadow.
    const FVector Shot1Dir = (SidePerpXY * 0.86 + SunSideXY * 0.51).GetSafeNormal();
    const double Shot1Dist = FMath::Max(TreeHeight * 1.95, CrownRadius * 3.3);
    const FVector Shot1Loc = TreeCenterXY + Shot1Dir * Shot1Dist + FVector(0.0, 0.0, TreeHeight * 0.46);
    const FVector Shot1Target = TreeCenterXY + ShadowDirXY * (ShadowLen * 0.12) + FVector(0.0, 0.0, TreeHeight * 0.44);

    // Shot 2 & 2b: Elevated view centered right on the cast oak canopy shadow on sunlit ground.
    const FVector ShadowCenter = TreeCenterXY + ShadowDirXY * (CrownRadius * 0.65);
    const FVector Shot2Loc = ShadowCenter + SidePerpXY * (CrownRadius * 0.75) + ShadowDirXY * (CrownRadius * 0.35) + FVector(0.0, 0.0, FMath::Max(CrownRadius * 2.1, 820.0));
    const FVector Shot2Target = ShadowCenter;

    // Shot 3: Tight macro close-up of the unobstructed sunlit lower trunk & root flare under raking 30-deg sun.
    const double TrunkFocusZ = FMath::Clamp(TreeHeight * 0.075, 60.0, 95.0);
    double TrunkRadiusCm = 28.0;
    FVector TrunkAxisXY = FVector::ZeroVector;
    if (WoodVertPositions.Num() > 0)
    {
        FVector SumXY = FVector::ZeroVector;
        int32 BandCount = 0;
        for (const FVector& Pos : WoodVertPositions)
        {
            if (Pos.Z >= TrunkFocusZ - 25.0 && Pos.Z <= TrunkFocusZ + 25.0)
            {
                SumXY.X += Pos.X;
                SumXY.Y += Pos.Y;
                ++BandCount;
            }
        }
        if (BandCount > 0)
        {
            TrunkAxisXY = SumXY / static_cast<double>(BandCount);
            double MaxR = 0.0;
            for (const FVector& Pos : WoodVertPositions)
            {
                if (Pos.Z >= TrunkFocusZ - 25.0 && Pos.Z <= TrunkFocusZ + 25.0)
                {
                    const double R = FVector2D(Pos.X - TrunkAxisXY.X, Pos.Y - TrunkAxisXY.Y).Size();
                    MaxR = FMath::Max(MaxR, R);
                }
            }
            if (MaxR > 5.0 && MaxR < 200.0)
            {
                TrunkRadiusCm = MaxR;
            }
        }
    }
    const FVector Shot3Dir = (SunSideXY * 0.90 + SidePerpXY * 0.44).GetSafeNormal();
    const FVector Shot3Target(TrunkAxisXY.X, TrunkAxisXY.Y, TrunkFocusZ);
    const FVector Shot3Loc = Shot3Target + Shot3Dir * (TrunkRadiusCm + 125.0) + FVector(0.0, 0.0, 8.0);

    // Shot 4: Close-up of a dense sunlit outer foliage cluster & twigs filling the frame.
    FVector BestClusterTarget = TreeCenterXY + SunSideXY * (CrownRadius * 0.65) + FVector(0.0, 0.0, TreeHeight * 0.56);
    if (LeafCount > 0)
    {
        const double TargetZ = LeafBox.GetCenter().Z;
        double BestScore = -1e18;
        const int32 Step = FMath::Max(1, LeafCount / 1500);
        for (int32 i = 0; i < LeafCount; i += Step)
        {
            FTransform InstXf;
            if (!LeafComp->GetInstanceTransform(i, InstXf, true))
            {
                continue;
            }
            const FVector P = InstXf.GetLocation();
            const FVector RelXY(P.X - TreeCenterXY.X, P.Y - TreeCenterXY.Y, 0.0);
            const double SunProj = FVector::DotProduct(RelXY, SunSideXY);
            const double SideProj = FVector::DotProduct(RelXY, SidePerpXY);
            const double ZPenalty = FMath::Abs(P.Z - TargetZ) * 1.2;
            const double Score = SunProj * 0.90 + SideProj * 0.35 - ZPenalty;
            if (Score > BestScore)
            {
                BestScore = Score;
                BestClusterTarget = P;
            }
        }
        // Pull aim slightly inward toward the cluster interior so dense leaves & twigs fill the frame.
        const FVector ToCenterXY = (TreeCenterXY - FVector(BestClusterTarget.X, BestClusterTarget.Y, 0.0)).GetSafeNormal();
        BestClusterTarget += ToCenterXY * 35.0;
    }
    const FVector Shot4Dir = (SunSideXY * 0.68 + SidePerpXY * 0.73).GetSafeNormal();
    const FVector Shot4Loc = BestClusterTarget + Shot4Dir * 82.0 + FVector(0.0, 0.0, 10.0);

    // The tree at 1080p and 90 degrees from these metres in front of its crown: a picture and a frame time each.
    if (bDistances)
    {
        const UStaticMeshComponent* Trunk = TreeComp->GetWoodStaticMeshComponent();
        if (!Trunk || !Trunk->GetStaticMesh())
        {
            UE_LOG(LogTelperionVisualQA, Error, TEXT("--distances: %s did not grow; is it a preset's id?"), *PresetId);
            TeardownWorld();
            return 3;
        }
        bool bSaved = true;
        const FVector Aim = TreeCenterXY + FVector(0.0, 0.0, LeafBox.GetCenter().Z);
        const FVector Side = (SunSideXY * 0.8 + SidePerpXY * 0.6).GetSafeNormal();
        for (const int32 Metres : { 5, 15, 40 })
        {
            const FVector Eye = Aim + Side * (CrownRadius + Metres * 100.0);
            bSaved &= CaptureShot(Eye, Aim, 90.0f, FString::Printf(TEXT("distance_%02d_m.png"), Metres), true);
            constexpr int32 Frames = 120;
            TArray<double> Times;
            for (int32 f = 0; f < Frames; ++f)
            {
                const double Start = FPlatformTime::Seconds();
                AdvanceWorldTick(1.0f / 60.0f);
                CapComp->CaptureScene();
                FlushRenderingCommands();
                WaitGpuIdle();
                Times.Add((FPlatformTime::Seconds() - Start) * 1000.0);
            }
            Times.Sort();
            const float Size = ComputeBoundsScreenSize(
                WoodComp->Bounds.Origin, WoodComp->Bounds.SphereRadius, Eye, FReversedZPerspectiveMatrix(PI / 4.0f, Width, Height, 10.0f));
            const auto* Wood = TreeComp->GetWoodStaticMeshComponent()->GetStaticMesh()->GetRenderData();
            int32 Level = Wood->LODResources.Num() - 1;
            while (Level > 0 && Wood->ScreenSize[Level].Default <= Size)
            {
                --Level;
            }
            UE_LOG(LogTelperionVisualQA, Display, TEXT("DISTANCE %d m: %.3f ms a frame, longest %.1f, wood level %d of %d, %d triangles, wood %.1f MiB"),
                Metres, Times[Frames / 2], Times.Last(), Level, Wood->LODResources.Num(), Wood->LODResources[Level].GetNumTriangles(),
                TreeComp->GetWoodStaticMeshComponent()->GetStaticMesh()->GetResourceSizeBytes(EResourceSizeMode::Exclusive) / 1048576.0);
        }
        TeardownWorld();
        return bSaved ? 0 : 4;
    }

    // A cut that is not waited for, one picture a frame with motion blur: the last frames of the whole
    // tree and the first of the piece. For measuring only.
    if (FParse::Param(FCommandLine::Get(), TEXT("CutSwap")))
    {
        CapComp->ShowFlags.SetMotionBlur(true);
        CapComp->PostProcessSettings.bOverride_MotionBlurAmount = true;
        CapComp->PostProcessSettings.MotionBlurAmount = 1.0f;
        bool bSaved = true;
        // The first run also meets each material for the first time.
        for (const TCHAR* View : { TEXT("cold"), TEXT("whole"), TEXT("close") })
        {
            const bool bClose = FCString::Strcmp(View, TEXT("close")) == 0;
            const FVector Eye = bClose ? Shot3Target + Shot3Dir * 600.0 + FVector(0.0, 0.0, 120.0) : Shot1Loc;
            CapActor->SetActorLocationAndRotation(Eye, ((bClose ? Shot3Target : Shot1Target) - Eye).Rotation());
            CapComp->FOVAngle = 50.0f;
            if (!TreeComp->SetPreset(PresetId))
            {
                TeardownWorld();
                return 3;
            }
            int32 Number = 0;
            const auto Draw = [&](TFunctionRef<void()> Move, bool bKeep)
            {
                const double From = FPlatformTime::Seconds();
                AdvanceWorldTick(1.0f / 60.0f);
                Move();
                const double Ticked = FPlatformTime::Seconds();
                CapComp->CaptureScene();
                FlushRenderingCommands();
                const double Sent = FPlatformTime::Seconds();
                WaitGpuIdle();
                const double Drawn = FPlatformTime::Seconds();
                UE_LOG(LogTelperionVisualQA, Display, TEXT("SWAP %s frame %d: %.2f ms tick, %.2f ms drawn, the last %.2f of it waiting for the card"),
                    View, Number, 1000.0 * (Ticked - From), 1000.0 * (Drawn - Ticked), 1000.0 * (Drawn - Sent));
                if (bKeep)
                {
                    bSaved &= SaveRenderTargetPNG(RT, FPaths::Combine(OutDir, FString::Printf(TEXT("swap_%s_%04d.png"), View, Number)));
                }
                ++Number;
            };
            const auto Still = [] {};
            for (int32 i = 0; i < 20; ++i)
            {
                Draw(Still, false);
            }
            if (!TreeComp->CutTree(Shot3Target, FVector::DownVector, ETelperionCutTool::Chainsaw))
            {
                TeardownWorld();
                return 3;
            }
            while (TreeComp->IsGrowthBuildRunning() && Number < 3000)
            {
                Draw(Still, true);
            }
            UE_LOG(LogTelperionVisualQA, Display, TEXT("SWAP %s: the piece is first drawn in frame %d"), View, Number - 1);
            for (int32 i = 0; i < 6; ++i)
            {
                Draw(Still, true);
            }
            ATelperionTreeActor* Piece = nullptr;
            for (TActorIterator<ATelperionTreeActor> It(World); It; ++It)
            {
                Piece = *It != TreeActor && IsValid(*It) ? *It : Piece;
            }
            if (!Piece)
            {
                TeardownWorld();
                return 3;
            }
            // The control: moved a metre in one frame and not told to forget it, it must smear.
            Draw([&] { Piece->AddActorWorldOffset(SidePerpXY * 100.0); }, true);
            UE_LOG(LogTelperionVisualQA, Display, TEXT("SWAP %s: the smear on purpose is frame %d"), View, Number - 1);
            Piece->Destroy();
        }
        TeardownWorld();
        return bSaved ? 0 : 4;
    }

    // One fall, a picture every 0.3 s, then the piece on the ground from near it. For measuring only.
    if (FParse::Param(FCommandLine::Get(), TEXT("CutFall")))
    {
        if (!TreeComp->SetPreset(PresetId) || !TreeComp->CutTree(Shot3Target, FVector::DownVector, ETelperionCutTool::Chainsaw) ||
            !TreeComp->CommitGrowthBuild(true))
        {
            TeardownWorld();
            return 3;
        }
        ATelperionTreeActor* Piece = nullptr;
        for (TActorIterator<ATelperionTreeActor> It(World); It; ++It)
        {
            Piece = *It != TreeActor && IsValid(*It) ? *It : Piece;
        }
        if (!Piece)
        {
            TeardownWorld();
            return 3;
        }
        CapComp->CaptureScene();
        FlushRenderingCommands();
        if (GShaderCompilingManager)
        {
            GShaderCompilingManager->FinishAllCompilation();
        }
        FAssetCompilingManager::Get().FinishAllCompilation();
        const FTransform Stood = Piece->TreeComponent->GetComponentTransform();
        const FVector Foot = Stood.InverseTransformPosition(Shot3Target);
        const FVector Middle = TreeCenterXY + FVector(0.0, 0.0, 0.35 * TreeHeight);
        bool bSaved = true;
        // Across the way it falls, once it leans enough to tell.
        FVector Beside = Shot1Dir, Ahead = FVector::ZeroVector;
        for (int32 Tick = 0; Tick <= 900; ++Tick)
        {
            const FVector Up = Piece->TreeComponent->GetComponentTransform().TransformVectorNoScale(FVector::UpVector);
            if (Ahead.IsZero() && Up.Size2D() > 0.05)
            {
                Ahead = Up.GetSafeNormal2D();
                Beside = FVector(-Ahead.Y, Ahead.X, 0.0);
                Beside *= (Beside | Shot1Dir) < 0.0 ? -1.0 : 1.0;
            }
            if (Tick % 18 == 0 && (Tick <= 450 || Tick == 900))
            {
                const FVector Aim = Middle + Ahead * (0.4 * TreeHeight);
                bSaved &= CaptureShot(Aim + Beside * (1.9 * TreeHeight), Aim, 50.0f, FString::Printf(TEXT("side_%04d.png"), Tick), false);
                UE_LOG(LogTelperionVisualQA, Display, TEXT("FALL %.1f s: leans %.1f degrees"), Tick / 60.0,
                    FMath::RadiansToDegrees(FMath::Acos(FMath::Clamp(Up.Z, -1.0, 1.0))));
            }
            if (Tick == 90)
            {
                bSaved &= CaptureShot(Shot1Loc, Shot1Target, 50.0f, TEXT("cut_falling.png"), false);
            }
            AdvanceWorldTick(1.0f / 60.0f);
        }
        const FTransform Lies = Piece->TreeComponent->GetComponentTransform();
        const FVector End = Lies.TransformPosition(Foot);
        const FVector Along = Lies.TransformVectorNoScale(FVector::UpVector).GetSafeNormal2D();
        const FVector Across(-Along.Y, Along.X, 0.0);
        for (int32 Part = 0; Part < 4; ++Part)
        {
            for (const double Side : { -1.0, 1.0 })
            {
                FVector Aim = End + Along * (TreeHeight * (0.15 + 0.22 * Part));
                Aim.Z = 100.0;
                bSaved &= CaptureShot(Aim + Across * (Side * 900.0) + FVector(0.0, 0.0, 80.0), Aim, 65.0f,
                    FString::Printf(TEXT("ground_%d_%s.png"), Part, Side < 0.0 ? TEXT("left") : TEXT("right")), false);
            }
        }
        FBox All = TreeActor->PhysicsRoot->Bounds.GetBox() + Piece->PhysicsRoot->Bounds.GetBox();
        // Leaves in cells of half a metre that touch: every heap but the crown lies apart from it.
        const UInstancedStaticMeshComponent& Leaves = *Piece->TreeComponent->GetLeafInstancesComponent();
        TMap<FIntVector, TArray<FVector>> Cells;
        for (int32 i = 0; i < Leaves.GetInstanceCount(); ++i)
        {
            FTransform Leaf;
            Leaves.GetInstanceTransform(i, Leaf, true);
            const FVector At = Leaf.GetLocation() / 50.0;
            All += Leaf.GetLocation();
            Cells.FindOrAdd(FIntVector(FMath::FloorToInt32(At.X), FMath::FloorToInt32(At.Y), FMath::FloorToInt32(At.Z))).Add(Leaf.GetLocation());
        }
        const double Wide = All.GetExtent().Size2D(), High = All.GetExtent().Z + 0.35 * Wide;
        const double Tan = FMath::Tan(FMath::DegreesToRadians(25.0));
        const double Away = Wide + 1.05 * FMath::Max(Wide / Tan, High * Width / (Height * Tan));
        bSaved &= CaptureShot(All.GetCenter() + Shot1Dir * Away + FVector(0.0, 0.0, 0.35 * Away), All.GetCenter(), 50.0f, TEXT("cut_fallen.png"), false);
        TArray<TArray<FVector>> Heaps;
        while (!Cells.IsEmpty())
        {
            TArray<FVector>& Heap = Heaps.AddDefaulted_GetRef();
            TArray<FIntVector> Open = { Cells.CreateConstIterator()->Key };
            while (!Open.IsEmpty())
            {
                const FIntVector Cell = Open.Pop();
                TArray<FVector> Found;
                if (!Cells.RemoveAndCopyValue(Cell, Found))
                {
                    continue;
                }
                Heap.Append(Found);
                for (int32 n = 0; n < 27; ++n)
                {
                    Open.Add(Cell + FIntVector(n % 3 - 1, n / 3 % 3 - 1, n / 9 - 1));
                }
            }
        }
        Heaps.Sort([](const TArray<FVector>& A, const TArray<FVector>& B) { return A.Num() > B.Num(); });
        IConsoleVariable* Level = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForceLOD"));
        for (int32 h = 1; h < FMath::Min(Heaps.Num(), 5); ++h)
        {
            const FVector Aim = FBox(Heaps[h]).GetCenter();
            double Gap = UE_BIG_NUMBER;
            for (const FVector& Leaf : Heaps[0])
            {
                Gap = FMath::Min(Gap, FVector::Dist(Leaf, Aim));
            }
            UE_LOG(LogTelperionVisualQA, Display, TEXT("HEAP %d of %d: %d leaves, %.0f cm from the crown's nearest leaf, %.0f cm up"),
                h, Heaps.Num(), Heaps[h].Num(), Gap, Aim.Z);
            const FVector Out = (Aim - Lies.GetLocation()).GetSafeNormal2D();
            const FVector Eye = Aim + FVector(-Out.Y, Out.X, 0.0) * 500.0 + FVector(0.0, 0.0, 120.0 - Aim.Z);
            for (const int32 Force : { -1, 0 })
            {
                if (Level)
                {
                    Level->Set(Force);
                }
                bSaved &= CaptureShot(Eye, Aim, 55.0f, FString::Printf(TEXT("heap_%d_%s.png"), h, Force < 0 ? TEXT("as_is") : TEXT("lod0")), false);
            }
            if (Level)
            {
                Level->Set(-1);
            }
        }
        TeardownWorld();
        return bSaved ? 0 : 4;
    }

    // The trunk cut through at knee height with each tool: the stump, and the end of what fell.
    if (FParse::Param(FCommandLine::Get(), TEXT("Cuts")))
    {
        bool bSaved = true;
        for (const TCHAR* Tool : { TEXT("chainsaw"), TEXT("handsaw"), TEXT("axe"), TEXT("break") })
        {
            const int64 Kind = StaticEnum<ETelperionCutTool>()->GetValueByNameString(Tool);
            TreeActor->SetActorHiddenInGame(false);
            if (Kind == INDEX_NONE || !TreeComp->SetPreset(PresetId) ||
                !TreeComp->CutTree(Shot3Target, FVector::DownVector, static_cast<ETelperionCutTool>(Kind)) ||
                !TreeComp->CommitGrowthBuild(true))
            {
                UE_LOG(LogTelperionVisualQA, Error, TEXT("--cuts: the %s did not cut %s"), Tool, *PresetId);
                TeardownWorld();
                return 3;
            }
            ATelperionTreeActor* Piece = nullptr;
            for (TActorIterator<ATelperionTreeActor> It(World); It; ++It)
            {
                Piece = *It != TreeActor && IsValid(*It) ? *It : Piece;
            }
            if (!Piece)
            {
                UE_LOG(LogTelperionVisualQA, Error, TEXT("--cuts: nothing fell"));
                TeardownWorld();
                return 3;
            }
            // Its materials are asked for by the first picture, which draws a stand-in for them.
            CapComp->CaptureScene();
            FlushRenderingCommands();
            if (GShaderCompilingManager)
            {
                GShaderCompilingManager->FinishAllCompilation();
            }
            FAssetCompilingManager::Get().FinishAllCompilation();
            const FTransform Stood = Piece->TreeComponent->GetComponentTransform();
            const FVector Foot = Stood.InverseTransformPosition(Shot3Target);
            const double Reach = TrunkRadiusCm + 45.0;
            Piece->SetActorHiddenInGame(true);
            bSaved &= CaptureShot(Shot3Target + Shot3Dir * Reach + FVector(0.0, 0.0, 0.9 * Reach), Shot3Target, 50.0f,
                FString::Printf(TEXT("cut_%s_stump.png"), Tool), false);
            Piece->SetActorHiddenInGame(false);
            for (int32 Tick = 0; Tick < 600; ++Tick)
            {
                AdvanceWorldTick(1.0f / 60.0f);
                if (Tick == 90 && Kind == 0)
                {
                    bSaved &= CaptureShot(Shot1Loc, Shot1Target, 50.0f, TEXT("cut_falling.png"), false);
                }
            }
            if (Kind == 0)
            {
                // The whole crown and the stump, from the side the fall was seen from.
                // By the leaves themselves: their component's box leaves room for the wind.
                FBox All = TreeActor->PhysicsRoot->Bounds.GetBox() + Piece->PhysicsRoot->Bounds.GetBox();
                const UInstancedStaticMeshComponent& Leaves = *Piece->TreeComponent->GetLeafInstancesComponent();
                for (int32 i = 0; i < Leaves.GetInstanceCount(); ++i)
                {
                    FTransform Leaf;
                    Leaves.GetInstanceTransform(i, Leaf, true);
                    All += Leaf.GetLocation();
                }
                const double Wide = All.GetExtent().Size2D(), High = All.GetExtent().Z + 0.35 * Wide;
                const double Tan = FMath::Tan(FMath::DegreesToRadians(25.0));
                const double Away = Wide + 1.05 * FMath::Max(Wide / Tan, High * Width / (Height * Tan));
                bSaved &= CaptureShot(All.GetCenter() + Shot1Dir * Away + FVector(0.0, 0.0, 0.35 * Away), All.GetCenter(),
                    50.0f, TEXT("cut_fallen.png"), false);
            }
            const FTransform Lies = Piece->TreeComponent->GetComponentTransform();
            const FVector End = Lies.TransformPosition(Foot);
            const FVector Along = Lies.TransformVectorNoScale(FVector::UpVector);
            TreeActor->SetActorHiddenInGame(true);
            double Lowest = UE_BIG_NUMBER;
            for (const UCapsuleComponent* Cap : Piece->TreeComponent->GetLimbCapsules())
            {
                Lowest = FMath::Min(Lowest, Cap->GetComponentLocation().Z - Cap->GetScaledCapsuleRadius() -
                    FMath::Abs(Cap->GetUpVector().Z) * Cap->GetScaledCapsuleHalfHeight_WithoutHemisphere());
            }
            UE_LOG(LogTelperionVisualQA, Display, TEXT("LIES %s: the middle of its end %.1f cm over the ground, its lowest capsule %.1f"),
                Tool, End.Z, Lowest);
            FVector Eye = End - Along * (2.2 * Reach);
            Eye.Z = FMath::Max(Eye.Z, 0.0) + 0.5 * Reach;
            bSaved &= CaptureShot(Eye, End, 50.0f,
                FString::Printf(TEXT("cut_%s_piece.png"), Tool), false);
            Piece->Destroy();
        }
        TeardownWorld();
        return bSaved ? 0 : 4;
    }

    // Export the actual cameras for the WebGPU Studio pass. Keep the standard
    // shadow and performance tests separate from these destructive controls.
    if (FParse::Param(FCommandLine::Get(), TEXT("LeafOptics")))
    {
        if (!SunComp || !SkyActor || !LeafCount)
        {
            TeardownWorld();
            return 3;
        }
        UE_LOG(LogTelperionVisualQA, Display, TEXT("Leaf optics Substrate=%d"), Substrate::IsSubstrateEnabled());
        FString Cameras;
        bool bSaved = true;
        auto PairShot = [&](const TCHAR* Name, FVector Eye, FVector Aim, float Horizontal)
        {
            bSaved &= CaptureShot(Eye, Aim, Horizontal, FString(Name) + TEXT(".png"), false);
            Cameras += FString::Printf(TEXT("%s %.6f %.6f %.6f %.6f %.6f %.6f %.4f\n"),
                Name, Eye.X, Eye.Y, Eye.Z, Aim.X, Aim.Y, Aim.Z, Horizontal);
        };
        const FVector Center = TreeCenterXY + FVector(0, 0, 0.50 * TreeHeight);
        const double Distance = bGallery ? FMath::Max(1.32 * TreeHeight, 2.65 * CrownRadius) : FMath::Max(2.1 * TreeHeight, 2.6 * CrownRadius);
        PairShot(TEXT("front"), Center + SunSideXY * Distance, Center, 52);
        PairShot(TEXT("back"), Center - SunSideXY * Distance, Center, 52);
        if (FParse::Param(FCommandLine::Get(), TEXT("LeafDetail")))
        {
            // Frame an actual leaf seen against the key on the outer side of the crown.
            FVector Outer = BestClusterTarget;
            double Best = -1.e20;
            for (int32 i = 0; i < LeafCount; ++i)
            {
                FTransform Leaf;
                if (!LeafComp->GetInstanceTransform(i, Leaf, true)) continue;
                const FVector Rel = Leaf.GetLocation() - LeafBox.GetCenter();
                const double Face = FMath::Abs(Leaf.GetUnitAxis(EAxis::X) | SunRayDir);
                const double Score = (Rel | SidePerpXY) + 0.35 * (Rel | SunSideXY)
                    - 0.35 * FMath::Abs(Rel.Z) + 0.30 * CrownRadius * Face;
                if (Score > Best)
                {
                    Best = Score;
                    Outer = Leaf.TransformPosition(LeafComp->GetStaticMesh()->GetBounds().Origin);
                }
            }
            const FVector Interior = LeafBox.GetCenter() + SidePerpXY * 35;
            const FVector Eye = Interior + SunRayDir * 130;
            if (bGallery)
            {
                PairShot(TEXT("macro"), Outer + SunRayDir * 42, Outer, 32);
                bSaved &= FFileHelper::SaveStringToFile(Cameras, *FPaths::Combine(OutDir, TEXT("cameras.txt")),
                    FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM);
                TeardownWorld();
                return bSaved ? 0 : 4;
            }
            PairShot(TEXT("cluster"), Outer + SunRayDir * 42, Outer, 44);
            PairShot(TEXT("interior"), Eye, Interior, 64);
            auto& Post = CapComp->PostProcessSettings;
            Post.bOverride_DynamicGlobalIlluminationMethod = true;
            Post.DynamicGlobalIlluminationMethod = EDynamicGlobalIlluminationMethod::Lumen;
            for (int32 i = 0; i < 24; ++i)
            {
                AdvanceWorldTick(1.0f / 60.0f);
                CapComp->CaptureScene();
                FlushRenderingCommands();
            }
            bSaved &= CaptureShot(Eye, Interior, 64, TEXT("interior-lumen.png"), false);
            Post.DynamicGlobalIlluminationMethod = EDynamicGlobalIlluminationMethod::None;

            // One unscaled element in its native basis at one metre height.
            WoodComp->SetVisibility(false);
            LeafComp->ClearInstances();
            LeafComp->AddInstance(FTransform(FVector(0, 0, 100)), true);
            LeafComp->SetCustomDataValue(0, 4, 1.0f, true);
            LeafComp->SetEvaluateWorldPositionOffset(false);
            CapComp->bOverride_CustomNearClippingPlane = true;
            CapComp->CustomNearClippingPlane = 0.1f;
            // Tight framing for a terminal blade on a compound shoot.
            const bool bTip = FParse::Param(FCommandLine::Get(), TEXT("LeafTip"));
            const FVector Blade(0, 0, bTip ? 110.1 : 106.0);
            const float BladeFov = bTip ? 62.f : 99.f;
            const FVector Offset(10, 0, 0);
            PairShot(TEXT("upper"), Blade + Offset, Blade, BladeFov);
            // The key sits just off the viewing axis. Only strength changes in the A/B pair.
            SunComp->SetWorldRotation(FRotator(-12, 168, 0));
            auto* Mid = Cast<UMaterialInstanceDynamic>(LeafComp->GetMaterial(0));
            FLinearColor Transmission;
            if (!Mid || !Mid->GetVectorParameterValue(FMaterialParameterInfo(TEXT("LeafTransColor")), Transmission))
            {
                TeardownWorld();
                return 3;
            }
            UE_LOG(LogTelperionVisualQA, Display, TEXT("Linear leaf transmission %s"), *Transmission.ToString());
            PairShot(TEXT("backlit"), Blade - Offset, Blade, BladeFov);
            FLinearColor Opaque = Transmission;
            Opaque.A = 0;
            Mid->SetVectorParameterValue(TEXT("LeafTransColor"), Opaque);
            PairShot(TEXT("backlit-opaque"), Blade - Offset, Blade, BladeFov);
            Mid->SetVectorParameterValue(TEXT("LeafTransColor"), Transmission);
            const float SunIntensity = SunComp->Intensity;
            SunComp->SetIntensity(0);
            PairShot(TEXT("sky-only"), Blade - Offset, Blade, BladeFov);
            SunComp->SetIntensity(SunIntensity);
            // Turn the key with the camera to keep incidence fixed on each face.
            SunComp->SetWorldRotation(FRotator(SunRot.Pitch, SunRot.Yaw - 180.0, 0.0));
            PairShot(TEXT("lower"), Blade - Offset, Blade, BladeFov);
            // Keep both lights and camera poses fixed across this density sweep.
            FLinearColor Optics;
            if (!Mid->GetVectorParameterValue(FMaterialParameterInfo(TEXT("LeafOpticsParams")), Optics))
            {
                TeardownWorld();
                return 3;
            }
            float OriginalFelt;
            if (!Mid->GetScalarParameterValue(FMaterialParameterInfo(TEXT("LeafBackPubescence")), OriginalFelt))
            {
                TeardownWorld();
                return 3;
            }
            FLinearColor Glossy = Optics;
            Glossy.G = 1.0f;
            Mid->SetVectorParameterValue(TEXT("LeafOpticsParams"), Glossy);
            for (int32 Step = 0; Step <= 4; ++Step)
            {
                Mid->SetScalarParameterValue(TEXT("LeafBackPubescence"), Step * 0.25f);
                bSaved &= CaptureShot(Blade - Offset, Blade, BladeFov,
                    FString::Printf(TEXT("felt-lower-%d.png"), Step), false);
                bSaved &= CaptureShot(Blade + FVector(-5, -10, 0), Blade, BladeFov,
                    FString::Printf(TEXT("felt-grazing-%d.png"), Step), false);
                SunComp->SetWorldRotation(SunRot);
                bSaved &= CaptureShot(Blade + Offset, Blade, BladeFov,
                    FString::Printf(TEXT("felt-upper-%d.png"), Step), false);
                SunComp->SetWorldRotation(FRotator(SunRot.Pitch, SunRot.Yaw - 180.0, 0.0));
            }
            Mid->SetScalarParameterValue(TEXT("LeafBackPubescence"), OriginalFelt);
            Mid->SetVectorParameterValue(TEXT("LeafOpticsParams"), Optics);
            const float Key = SunComp->Intensity;
            const float Sky = SkyActor->GetLightComponent()->Intensity;
            SunComp->SetIntensity(0);
            SkyActor->GetLightComponent()->SetIntensity(0);
            CapComp->ShowFlags.SetAtmosphere(false);
            PairShot(TEXT("dark"), Blade - Offset, Blade, BladeFov);

            // Independent winding proof. Override only the two pigment rows.
            CapComp->ShowFlags.SetAtmosphere(true);
            SunComp->SetIntensity(Key);
            SkyActor->GetLightComponent()->SetIntensity(Sky);
            if (auto* Mark = LeafComp->CreateDynamicMaterialInstance(0))
            {
                Mark->SetVectorParameterValue(TEXT("LeafFrontColor"), FLinearColor::Red);
                Mark->SetVectorParameterValue(TEXT("LeafBackColor"), FLinearColor::Blue);
                PairShot(TEXT("check-lower"), Blade - Offset, Blade, BladeFov);
                SunComp->SetWorldRotation(SunRot);
                PairShot(TEXT("check-upper"), Blade + Offset, Blade, BladeFov);
            }
            else { bSaved = false; }
        }
        bSaved &= FFileHelper::SaveStringToFile(Cameras, *FPaths::Combine(OutDir, TEXT("cameras.txt")),
            FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM);
        TeardownWorld();
        return bSaved ? 0 : 4;
    }

    // Project the unobstructed lower Oak trunk core (radius shrunk to 60% so every pixel inside the
    // projected box lies strictly on trunk bark, zero ground background leakage) into Shot 1 screen space.
    int32 Shot1TrunkX0 = -1, Shot1TrunkY0 = -1, Shot1TrunkX1 = -1, Shot1TrunkY1 = -1;
    {
        const FRotator Shot1Rot = (Shot1Target - Shot1Loc).Rotation();
        const FRotationMatrix CamMat(Shot1Rot);
        const FVector CamFwd = CamMat.GetUnitAxis(EAxis::X);
        const FVector CamRight = CamMat.GetUnitAxis(EAxis::Y);
        const FVector CamUp = CamMat.GetUnitAxis(EAxis::Z);
        const double TanHalfX = FMath::Tan(FMath::DegreesToRadians(52.0 * 0.5));
        const double TanHalfY = TanHalfX * (static_cast<double>(Height) / static_cast<double>(Width));
        const double CoreR = FMath::Max(TrunkRadiusCm * 0.55, 8.0);
        const double ZLo = FMath::Clamp(TreeHeight * 0.035, 25.0, 55.0);
        const double ZHi = FMath::Clamp(TreeHeight * 0.165, 110.0, 210.0);
        double MinPx = 1e9, MaxPx = -1e9, MinPy = 1e9, MaxPy = -1e9;
        const FVector Corners[4] = {
            FVector(TrunkAxisXY.X, TrunkAxisXY.Y, ZLo) - CamRight * CoreR,
            FVector(TrunkAxisXY.X, TrunkAxisXY.Y, ZLo) + CamRight * CoreR,
            FVector(TrunkAxisXY.X, TrunkAxisXY.Y, ZHi) - CamRight * CoreR,
            FVector(TrunkAxisXY.X, TrunkAxisXY.Y, ZHi) + CamRight * CoreR,
        };
        for (const FVector& Pt : Corners)
        {
            const FVector Rel = Pt - Shot1Loc;
            const double Depth = FVector::DotProduct(Rel, CamFwd);
            if (Depth > 1.0)
            {
                const double NdcX = FVector::DotProduct(Rel, CamRight) / (Depth * TanHalfX);
                const double NdcY = FVector::DotProduct(Rel, CamUp) / (Depth * TanHalfY);
                const double Px = (0.5 + 0.5 * NdcX) * static_cast<double>(Width);
                const double Py = (0.5 - 0.5 * NdcY) * static_cast<double>(Height);
                MinPx = FMath::Min(MinPx, Px);
                MaxPx = FMath::Max(MaxPx, Px);
                MinPy = FMath::Min(MinPy, Py);
                MaxPy = FMath::Max(MaxPy, Py);
            }
        }
        if (MinPx < MaxPx && MinPy < MaxPy)
        {
            Shot1TrunkX0 = FMath::Clamp(FMath::FloorToInt(MinPx), 0, Width - 1);
            Shot1TrunkX1 = FMath::Clamp(FMath::CeilToInt(MaxPx), 0, Width - 1);
            Shot1TrunkY0 = FMath::Clamp(FMath::FloorToInt(MinPy), 0, Height - 1);
            Shot1TrunkY1 = FMath::Clamp(FMath::CeilToInt(MaxPy), 0, Height - 1);
        }
    }

    bool bAllSaved = true;
    bAllSaved &= CaptureShot(Shot1Loc, Shot1Target, 52.0f, TEXT("01_full_tree_and_shadow.png"), true);
    // Freeze tree pose across 02 and 02b and keep LeafInstances visible in both so ONLY shadow casting changes.
    bAllSaved &= CaptureShot(Shot2Loc, Shot2Target, 50.0f, TEXT("02_ground_shadow_with_leaves.png"), false);

    // Shot 2b: Exact same camera, light, locked exposure, frozen pose, and visible leaves — toggle ONLY shadow casting.
    LeafComp->SetCastShadow(false);
    LeafComp->bCastDynamicShadow = false;
    LeafComp->MarkRenderStateDirty();
    bAllSaved &= CaptureShot(Shot2Loc, Shot2Target, 50.0f, TEXT("02b_ground_shadow_trunk_only.png"), false);

    // Restore LeafInstances shadow casting cleanly.
    LeafComp->SetCastShadow(true);
    LeafComp->bCastDynamicShadow = true;
    LeafComp->MarkRenderStateDirty();

    bAllSaved &= CaptureShot(Shot3Loc, Shot3Target, 36.0f, TEXT("03_bark_macro_closeup.png"), false);
    // The same bark, lens and side from 3 m and 10 m off it: its relief must fade with its size on
    // the picture, never at a distance of its own.
    for (const double Metres : { 3.0, 10.0 })
    {
        bAllSaved &= CaptureShot(Shot3Target + Shot3Dir * (TrunkRadiusCm + Metres * 100.0), Shot3Target, 36.0f,
            Metres < 5.0 ? TEXT("03d_bark_3m.png") : TEXT("03e_bark_10m.png"), false);
    }
    // Shot 3b: Same bark close-up camera with sun rotated by +95 deg yaw (preserving exact -30 deg pitch)
    // to prove directional POM horizon self-shadowing responds cleanly to sunlight azimuth.
    if (SunActor)
    {
        const FRotator RotatedSun(SunRot.Pitch, FRotator::NormalizeAxis(SunRot.Yaw + 95.0f), 0.0f);
        SunActor->SetActorRotation(RotatedSun);
        if (SunComp)
        {
            SunComp->SetWorldRotation(RotatedSun);
            SunComp->MarkRenderStateDirty();
        }
        bAllSaved &= CaptureShot(Shot3Loc, Shot3Target, 36.0f, TEXT("03b_bark_rotated_sun.png"), false);
        // Keep the geometry and light fixed while testing the material graph
        // independently of the FFI packing test. Restore all four rows before timing.
        if (auto* Bark = Cast<UMaterialInstanceDynamic>(WoodComp->GetMaterial(0)))
        {
            const FName Names[] = { TEXT("PeelFresh"), TEXT("PeelEarly"), TEXT("PeelLate"), TEXT("PeelZones") };
            const FLinearColor Probe[] = {
                {0.133209f, 0.254916f, 0.091518f, 1.0f}, {0.493616f, 0.201096f, 0.047776f, 1.0f},
                {0.230998f, 0.069727f, 0.063815f, 0.61803395f}, {0.012f, 16.0f, 1.0f, 0.023f}
            };
            FLinearColor Saved[4]{};
            for (int32 I = 0; I < 4; ++I)
            {
                bAllSaved &= Bark->GetVectorParameterValue(FMaterialParameterInfo(Names[I]), Saved[I]);
                Bark->SetVectorParameterValue(Names[I], Probe[I]);
            }
            bAllSaved &= CaptureShot(Shot3Loc, Shot3Target, 36.0f, TEXT("03c_bark_exfoliation.png"), false);
            for (int32 I = 0; I < 4; ++I)
            {
                Bark->SetVectorParameterValue(Names[I], Saved[I]);
            }
        }
        else
        {
            UE_LOG(LogTelperionVisualQA, Error, TEXT("Missing dynamic bark material for exfoliation probe"));
            bAllSaved = false;
        }
        SunActor->SetActorRotation(SunRot);
        if (SunComp)
        {
            SunComp->SetWorldRotation(SunRot);
            SunComp->MarkRenderStateDirty();
        }
    }
    bAllSaved &= CaptureShot(Shot4Loc, BestClusterTarget, 42.0f, TEXT("04_canopy_leaf_closeup.png"), false);

    // 5. Measure live Age-40 Vulkan offscreen GPU frame time & CPU tick over 120 continuous animated frames,
    //    advancing GFrameCounter/GFrameNumber each tick and synchronizing Vulkan GPU idle at both boundaries.
    CapActor->SetActorLocationAndRotation(Shot1Loc, (Shot1Target - Shot1Loc).Rotation());
    CapComp->FOVAngle = 52.0f;
    for (int32 w = 0; w < 10; ++w)
    {
        AdvanceWorldTick(1.0f / 60.0f);
        CapComp->CaptureScene();
        FlushRenderingCommands();
    }
    WaitGpuIdle();

    constexpr int32 BenchFrames = 120;
    double CpuTickSumSec = 0.0;
    const double SimElapsedStart = TreeComp->GetSimElapsedSeconds();
    const double BenchStart = FPlatformTime::Seconds();
    for (int32 f = 0; f < BenchFrames; ++f)
    {
        const double T0 = FPlatformTime::Seconds();
        AdvanceWorldTick(1.0f / 60.0f);
        CpuTickSumSec += (FPlatformTime::Seconds() - T0);
        CapComp->CaptureScene();
        FlushRenderingCommands();
    }
    WaitGpuIdle();
    const double BenchTotalSec = FPlatformTime::Seconds() - BenchStart;
    const double BenchSimElapsedSec = TreeComp->GetSimElapsedSeconds() - SimElapsedStart;
    const double GpuFrameMs = (BenchTotalSec * 1000.0) / static_cast<double>(BenchFrames);
    const double GpuFps = GpuFrameMs > 1e-6 ? (1000.0 / GpuFrameMs) : 0.0;
    const double CpuTickMs = (CpuTickSumSec * 1000.0) / static_cast<double>(BenchFrames);

    // 5b. Secondary Japanese Maple capture (age 20, seed 42 — matching WebGPU path_b_parity.rs):
    //     verifies crisp 1024^2 SDF BLEND_Masked 7-ray palmate leaves, smooth maple bark close-up,
    //     backlit SSS, VSM shadows, and GPU FPS.
    TreeActor->Destroy();
    TreeActor = nullptr;
    for (int32 i = 0; i < 2; ++i)
    {
        AdvanceWorldTick(1.0f / 60.0f);
        FlushRenderingCommands();
    }

    int32 MapleLeafMatIdx = INDEX_NONE;
    int32 MapleLeafCount = 0;
    int32 MapleWoodVerts = 0;
    bool bMapleLeafCastShadow = false;
    double MapleGpuFrameMs = 0.0;
    double MapleGpuFps = 0.0;
    {
        ATelperionTreeActor* MapleActor = World->SpawnActorDeferred<ATelperionTreeActor>(
            ATelperionTreeActor::StaticClass(), FTransform::Identity);
        if (MapleActor && MapleActor->TreeComponent)
        {
            UTelperionTreeComponent* MapleComp = MapleActor->TreeComponent;
            MapleComp->PresetId = TEXT("japanese-maple");
            MapleComp->Seed = 42;
            MapleComp->InitialAgeYears = 20;
            MapleComp->MaxAgeYears = 30;
            MapleComp->SeasonFraction = 1.0f;
            MapleComp->bAutoGenerateOnBeginPlay = true;
            MapleActor->FinishSpawning(FTransform::Identity);
            if (!MapleActor->HasActorBegunPlay())
            {
                MapleActor->DispatchBeginPlay();
            }
            if (GShaderCompilingManager)
            {
                GShaderCompilingManager->FinishAllCompilation();
            }
            FAssetCompilingManager::Get().FinishAllCompilation();

            for (int32 i = 0; i < 4; ++i)
            {
                AdvanceWorldTick(1.0f / 60.0f);
                FlushRenderingCommands();
            }
            WaitGpuIdle();

            UPrimitiveComponent* MWood = MapleComp->GetActiveWoodComponent();
            UInstancedStaticMeshComponent* MLeaf = MapleComp->GetLeafInstancesComponent();
            MapleLeafMatIdx = MapleComp->GetLeafSectionMaterialIndex();
            MapleLeafCount = MLeaf ? MLeaf->GetInstanceCount() : 0;
            bMapleLeafCastShadow = MLeaf && MLeaf->CastShadow != 0 && MLeaf->bCastDynamicShadow != 0;
            int32 MapleWoodTris = 0;
            TArray<FVector> MapleWoodPositions;
            QueryWoodMeshStats(MapleComp, MapleWoodVerts, MapleWoodTris, &MapleWoodPositions);

            FBox MBox = MWood ? MWood->Bounds.GetBox() : FBox(FVector(-100.0), FVector(100.0));
            const FBox MLeafBox = MLeaf ? MLeaf->Bounds.GetBox() : MBox;
            if (MapleLeafCount > 0)
            {
                MBox += MLeafBox;
            }
            const double MHeight = FMath::Max(MBox.Max.Z, 220.0);
            const double MRadius = FMath::Max(FMath::Max(MBox.GetExtent().X, MBox.GetExtent().Y), 100.0);
            const FVector MCenterXY(MBox.GetCenter().X, MBox.GetCenter().Y, 0.0);
            const double MShadowLen = MHeight / FMath::Tan(SunElevRad);

            // Shot 5: Japanese Maple establishing view showing crimson palmate crown + ground shadow.
            const FVector MShot1Loc = MCenterXY + Shot1Dir * FMath::Max(MHeight * 1.95, MRadius * 3.3) + FVector(0.0, 0.0, MHeight * 0.48);
            const FVector MShot1Target = MCenterXY + ShadowDirXY * (MShadowLen * 0.12) + FVector(0.0, 0.0, MHeight * 0.45);
            bAllSaved &= CaptureShot(MShot1Loc, MShot1Target, 50.0f, TEXT("05_maple_full_tree.png"), true);

            // Shot 6: Tight sunlit close-up of Japanese Maple outer upper-crown 7-ray SDF palmate leaves.
            FVector MClusterTarget = MCenterXY + SunSideXY * (MRadius * 0.65) + FVector(0.0, 0.0, MHeight * 0.68);
            if (MLeaf && MapleLeafCount > 0)
            {
                const double MTargetZ = FMath::Lerp(MLeafBox.Min.Z, MLeafBox.Max.Z, 0.72);
                const double MinCrownZ = MHeight * 0.45;
                double BestScore = -1e18;
                const int32 Step = FMath::Max(1, MapleLeafCount / 1500);
                for (int32 i = 0; i < MapleLeafCount; i += Step)
                {
                    FTransform InstXf;
                    if (!MLeaf->GetInstanceTransform(i, InstXf, true))
                    {
                        continue;
                    }
                    const FVector P = InstXf.GetLocation();
                    if (P.Z < MinCrownZ)
                    {
                        continue;
                    }
                    const FVector RelXY(P.X - MCenterXY.X, P.Y - MCenterXY.Y, 0.0);
                    const double Score = FVector::DotProduct(RelXY, SunSideXY) * 0.90
                        + FVector::DotProduct(RelXY, SidePerpXY) * 0.35
                        - FMath::Abs(P.Z - MTargetZ) * 1.1;
                    if (Score > BestScore)
                    {
                        BestScore = Score;
                        MClusterTarget = P;
                    }
                }
                const FVector ToCenterXY = (MCenterXY - FVector(MClusterTarget.X, MClusterTarget.Y, 0.0)).GetSafeNormal();
                MClusterTarget += ToCenterXY * 18.0;
            }
            const FVector MShot6Dir = (SunSideXY * 0.85 + SidePerpXY * 0.52).GetSafeNormal();
            // Keep the original sunlit pose. Fill the macro with leaves so the ground shadow
            // behind the tree is not mistaken for blue specular on the blade.
            const FVector MShot6Loc = MClusterTarget + MShot6Dir * 44.0 + FVector(0.0, 0.0, 22.0);
            bAllSaved &= CaptureShot(MShot6Loc, MClusterTarget, 24.0f, TEXT("06_maple_leaf_closeup.png"), false);
            // Shot 6b: Grazing-angle Maple leaf close-up to permanently regression-test against
            // double-Fresnel blue-cyan / purple metallic foil at shallow leaf viewing angles.
            const FVector MShot6bLoc = MClusterTarget + Shot4Dir * 44.0 + FVector(0.0, 0.0, 6.0);
            bAllSaved &= CaptureShot(MShot6bLoc, MClusterTarget, 40.0f, TEXT("06b_maple_leaf_grazing.png"), false);

            // Shot 8: Tight sunlit macro close-up of the Japanese Maple lower trunk (smooth grey-brown bark parity).
            const double MTrunkFocusZ = FMath::Clamp(MHeight * 0.14, 38.0, 75.0);
            double MTrunkRadiusCm = 10.0;
            FVector MTrunkAxisXY = FVector::ZeroVector;
            if (MapleWoodPositions.Num() > 0)
            {
                FVector MSumXY = FVector::ZeroVector;
                int32 MBandCount = 0;
                for (const FVector& Pos : MapleWoodPositions)
                {
                    if (Pos.Z >= MTrunkFocusZ - 18.0 && Pos.Z <= MTrunkFocusZ + 18.0)
                    {
                        MSumXY.X += Pos.X;
                        MSumXY.Y += Pos.Y;
                        ++MBandCount;
                    }
                }
                if (MBandCount > 0)
                {
                    MTrunkAxisXY = MSumXY / static_cast<double>(MBandCount);
                    double MMaxR = 0.0;
                    for (const FVector& Pos : MapleWoodPositions)
                    {
                        if (Pos.Z >= MTrunkFocusZ - 18.0 && Pos.Z <= MTrunkFocusZ + 18.0)
                        {
                            const double R = FVector2D(Pos.X - MTrunkAxisXY.X, Pos.Y - MTrunkAxisXY.Y).Size();
                            MMaxR = FMath::Max(MMaxR, R);
                        }
                    }
                    if (MMaxR > 2.0 && MMaxR < 100.0)
                    {
                        MTrunkRadiusCm = MMaxR;
                    }
                }
            }
            const FVector MShot8Target(MTrunkAxisXY.X, MTrunkAxisXY.Y, MTrunkFocusZ);
            const FVector MShot8Loc = MShot8Target + Shot3Dir * (MTrunkRadiusCm + 58.0) + FVector(0.0, 0.0, 4.0);
            bAllSaved &= CaptureShot(MShot8Loc, MShot8Target, 36.0f, TEXT("08_maple_bark_closeup.png"), false);

            // Shot 7 & 7b: Japanese Maple A/B masked palmate leaf shadow proof.
            const FVector MShadowCenter = MCenterXY + ShadowDirXY * (MRadius * 0.72);
            const FVector MShot7Loc = MShadowCenter + SidePerpXY * (MRadius * 0.72) + ShadowDirXY * (MRadius * 0.35) + FVector(0.0, 0.0, FMath::Max(MRadius * 2.1, 460.0));
            bAllSaved &= CaptureShot(MShot7Loc, MShadowCenter, 48.0f, TEXT("07_maple_ground_shadow_with_leaves.png"), false);

            if (MLeaf)
            {
                MLeaf->SetCastShadow(false);
                MLeaf->bCastDynamicShadow = false;
                MLeaf->MarkRenderStateDirty();
            }
            bAllSaved &= CaptureShot(MShot7Loc, MShadowCenter, 48.0f, TEXT("07b_maple_ground_shadow_trunk_only.png"), false);
            if (MLeaf)
            {
                MLeaf->SetCastShadow(true);
                MLeaf->bCastDynamicShadow = true;
                MLeaf->MarkRenderStateDirty();
            }

            // Measure Japanese Maple GPU FPS over 60 continuous GPU-synced frames.
            CapActor->SetActorLocationAndRotation(MShot1Loc, (MShot1Target - MShot1Loc).Rotation());
            CapComp->FOVAngle = 50.0f;
            for (int32 w = 0; w < 10; ++w)
            {
                AdvanceWorldTick(1.0f / 60.0f);
                CapComp->CaptureScene();
                FlushRenderingCommands();
            }
            WaitGpuIdle();
            constexpr int32 MapleBenchFrames = 60;
            const double MBenchStart = FPlatformTime::Seconds();
            for (int32 f = 0; f < MapleBenchFrames; ++f)
            {
                AdvanceWorldTick(1.0f / 60.0f);
                CapComp->CaptureScene();
                FlushRenderingCommands();
            }
            WaitGpuIdle();
            MapleGpuFrameMs = ((FPlatformTime::Seconds() - MBenchStart) * 1000.0) / static_cast<double>(MapleBenchFrames);
            MapleGpuFps = MapleGpuFrameMs > 1e-6 ? (1000.0 / MapleGpuFrameMs) : 0.0;

            bAllSaved &= CheckColliderSweep(*MapleComp);
            MapleActor->Destroy();
        }
    }

    // 6. Write metrics.json.
    const FString MetricsJson = FString::Printf(
        TEXT("{\n")
        TEXT("  \"preset_id\": \"%s\",\n")
        TEXT("  \"age_years\": %d,\n")
        TEXT("  \"seed\": %d,\n")
        TEXT("  \"resolution\": [%d, %d],\n")
        TEXT("  \"sun_pitch_deg\": %.2f,\n")
        TEXT("  \"sun_yaw_deg\": %.2f,\n")
        TEXT("  \"shot1_trunk_bbox_px\": [%d, %d, %d, %d],\n")
        TEXT("  \"wood_vertex_count\": %d,\n")
        TEXT("  \"wood_triangle_count\": %d,\n")
        TEXT("  \"leaf_instance_count\": %d,\n")
        TEXT("  \"flower_instance_count\": %d,\n")
        TEXT("  \"wood_material_bound\": %s,\n")
        TEXT("  \"leaf_material_bound\": %s,\n")
        TEXT("  \"leaf_cast_shadow\": %s,\n")
        TEXT("  \"leaf_evaluate_wpo\": %s,\n")
        TEXT("  \"leaf_section_material_index\": %d,\n")
        TEXT("  \"flower_section_material_index\": %d,\n")
        TEXT("  \"cherry_leaf_section_material_index\": %d,\n")
        TEXT("  \"cherry_flower_section_material_index\": %d,\n")
        TEXT("  \"cherry_flower_instance_count\": %d,\n")
        TEXT("  \"maple_wood_vertex_count\": %d,\n")
        TEXT("  \"maple_leaf_instance_count\": %d,\n")
        TEXT("  \"maple_leaf_section_material_index\": %d,\n")
        TEXT("  \"maple_leaf_cast_shadow\": %s,\n")
        TEXT("  \"maple_gpu_frame_ms\": %.4f,\n")
        TEXT("  \"maple_gpu_fps\": %.2f,\n")
        TEXT("  \"bench_frames\": %d,\n")
        TEXT("  \"bench_sim_elapsed_s\": %.4f,\n")
        TEXT("  \"bench_gpu_synced\": true,\n")
        TEXT("  \"cpu_tick_ms\": %.4f,\n")
        TEXT("  \"gpu_frame_ms\": %.4f,\n")
        TEXT("  \"gpu_fps\": %.2f\n")
        TEXT("}\n"),
        *EscapeQAString(PresetId),
        AgeYears,
        Seed,
        Width,
        Height,
        ActualSunRot.Pitch,
        ActualSunRot.Yaw,
        Shot1TrunkX0,
        Shot1TrunkY0,
        Shot1TrunkX1,
        Shot1TrunkY1,
        WoodVerts,
        WoodTris,
        LeafCount,
        FlowerCount,
        bWoodMatBound ? TEXT("true") : TEXT("false"),
        bLeafMatBound ? TEXT("true") : TEXT("false"),
        bLeafCastShadow ? TEXT("true") : TEXT("false"),
        bLeafEvalWPO ? TEXT("true") : TEXT("false"),
        LeafSectionMatIdx,
        FlowerSectionMatIdx,
        CherryLeafMatIdx,
        CherryFlowerMatIdx,
        CherryFlowerCount,
        MapleWoodVerts,
        MapleLeafCount,
        MapleLeafMatIdx,
        bMapleLeafCastShadow ? TEXT("true") : TEXT("false"),
        MapleGpuFrameMs,
        MapleGpuFps,
        BenchFrames,
        BenchSimElapsedSec,
        CpuTickMs,
        GpuFrameMs,
        GpuFps);

    const FString MetricsPath = FPaths::Combine(OutDir, TEXT("metrics.json"));
    const bool bMetricsSaved = FFileHelper::SaveStringToFile(
        MetricsJson, *MetricsPath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM);

    UE_LOG(LogTelperionVisualQA, Display,
        TEXT("Visual QA capture complete: gpu_frame_ms=%.3f (%.1f FPS), cpu_tick_ms=%.3f, leaf_mat_idx=%d, cherry_flower_mat_idx=%d"),
        GpuFrameMs, GpuFps, CpuTickMs, LeafSectionMatIdx, CherryFlowerMatIdx);

    // Cleanly tear down world context.
    TeardownWorld();

    return (bAllSaved && bMetricsSaved) ? 0 : 4;
}
