// The autumn crown as the default foliage material itself draws it, leaf by leaf: every
// leaf of a tree is laid out in a cell of its own, photographed, and held to the core's count.
#include "TelperionCheckStage.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/SceneCaptureComponent2D.h"
#include "Engine/SceneCapture2D.h"
#include "Engine/StaticMesh.h"
#include "Engine/TextureRenderTarget2D.h"
#include "Engine/World.h"
#include "Materials/MaterialInterface.h"
#include "ShaderCompiler.h"
#include "TextureResource.h"

namespace
{
    /** A tree's leaves on a square sheet, seen from above by a camera without perspective. */
    class FLeafSheet
    {
    public:
        FLeafSheet(FTelperionCheckStage& InStage, UInstancedStaticMeshComponent& InLeaves)
            : Stage(InStage), Leaves(InLeaves), Count(InLeaves.GetInstanceCount()), Side(FMath::CeilToInt32(FMath::Sqrt(float(Count))))
        {
            // A leaf never leaves its cell: it turns and curls about its base, in the middle.
            const FBox Box = Leaves.GetStaticMesh()->GetBoundingBox();
            CellCm = 2.1f * static_cast<float>(FMath::Max(Box.Min.Length(), Box.Max.Length()));

            Target = NewObject<UTextureRenderTarget2D>();
            Target->InitCustomFormat(Side * CellPixels, Side * CellPixels, PF_A32B32G32R32F, true);
            Target->UpdateResourceImmediate(true);
            const float Width = Side * CellCm;
            Camera = Leaves.GetWorld()->SpawnActor<ASceneCapture2D>(
                Corner + FVector(0.5 * Width, 0.5 * Width, 1000.0), FRotator(-90.0, 0.0, 0.0));
            USceneCaptureComponent2D* Capture = Camera->GetCaptureComponent2D();
            Capture->TextureTarget = Target;
            Capture->CaptureSource = ESceneCaptureSource::SCS_SceneDepth;
            Capture->ProjectionType = ECameraProjectionMode::Orthographic;
            Capture->OrthoWidth = Width;
            Capture->bCaptureEveryFrame = false;
            Capture->bCaptureOnMovement = false;
            Capture->ShowFlags.SetAntiAliasing(false);
            Empty = Shoot();
            Lay();
        }

        ~FLeafSheet() { Camera->Destroy(); }

        /** Which leaves the camera sees anything of. */
        TArray<bool> Drawn() const
        {
            const TArray<FLinearColor> Picture = Shoot();
            const int32 Edge = Side * CellPixels;
            TArray<bool> Out;
            Out.Init(false, Side * Side);
            for (int32 i = 0; i < Picture.Num(); ++i)
            {
                // The camera looks down with +X up the picture and +Y to its right.
                const int32 Along = Side - 1 - i / Edge / CellPixels, Across = i % Edge / CellPixels;
                Out[Along * Side + Across] |= Picture[i].R != Empty[i].R;
            }
            Out.SetNum(Count);
            return Out;
        }

    private:
        static constexpr int32 CellPixels = 32;
        const FVector Corner{ 20000.0, 0.0, 0.0 };

        void Lay()
        {
            // The blade stands upright in its mesh and faces +X: turned to the camera, which would else see only its edge.
            const FQuat Flat = FRotator(90.0, 0.0, 0.0).Quaternion();
            TArray<FTransform> Cells;
            for (int32 i = 0; i < Count; ++i)
            {
                Cells.Add(FTransform(Flat, Corner + CellCm * FVector(i / Side + 0.5, i % Side + 0.5, 0.0)));
            }
            Leaves.BatchUpdateInstancesTransforms(0, Cells, false, true, true);
        }

        TArray<FLinearColor> Shoot() const
        {
            // Twice: the first may find shaders still to compile and draw a stand-in.
            for (int32 i = 0; i < 2; ++i)
            {
                Stage.Frame([this] { Camera->GetWorld()->SendAllEndOfFrameUpdates(); Camera->GetCaptureComponent2D()->CaptureScene(); });
                if (GShaderCompilingManager)
                {
                    GShaderCompilingManager->FinishAllCompilation();
                }
            }
            TArray<FLinearColor> Out;
            Target->GameThread_GetRenderTargetResource()->ReadLinearColorPixels(Out, FReadSurfaceDataFlags(RCM_MinMax));
            return Out;
        }

        FTelperionCheckStage& Stage;
        UInstancedStaticMeshComponent& Leaves;
        int32 Count = 0;
        int32 Side = 0;
        float CellCm = 0.0f;
        UTextureRenderTarget2D* Target = nullptr;
        ASceneCapture2D* Camera = nullptr;
        TArray<FLinearColor> Empty;
    };
}

void CheckShedPicture(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen)
{
    UTelperionTreeComponent& Tree = *Stage.Plant(Specimen);
    UInstancedStaticMeshComponent& Leaves = *Tree.GetLeafInstancesComponent();
    const float* FallsAt = nullptr;
    uint32 Count = 0u;
    telperion_mesh_leaf_fall_clocks(Tree.GetTelperionMesh(), &FallsAt, &Count);
    if (!Stage.Check(Count > 0u && Leaves.GetInstanceCount() == static_cast<int32>(Count),
            FString::Printf(TEXT("%s: every leaf has its clock"), *Specimen.Species)))
    {
        return;
    }
    const FLeafSheet Sheet(Stage, Leaves);
    int32 Whole = 0, Partly = 0, Bare = 0, Missing = 0, Extra = 0;
    for (double Fraction = 0.02; Fraction <= 1.0 && Bare == 0; Fraction += 0.02)
    {
        FLinearColor Phase;
        Tree.SetSeason(static_cast<float>(Fraction));
        Leaves.GetMaterial(0)->GetVectorParameterValue(FMaterialParameterInfo(TEXT("LeafPhase")), Phase);
        if (Phase.R <= 0.0f)
        {
            continue;
        }
        const TArray<bool> Drawn = Sheet.Drawn();
        int32 Standing = 0, Seen = 0;
        for (int32 i = 0; i < Drawn.Num(); ++i)
        {
            const bool bStands = FallsAt[i] > Phase.R;
            Standing += bStands ? 1 : 0;
            Seen += Drawn[i] ? 1 : 0;
            // The phase is sent again once it has moved by a thousandth: a leaf that near its clock may go either way.
            const bool bSettled = FMath::Abs(FallsAt[i] - Phase.R) > 0.001f;
            Missing += bSettled && bStands && !Drawn[i] ? 1 : 0;
            Extra += bSettled && !bStands && Drawn[i] ? 1 : 0;
        }
        ++(Standing == Drawn.Num() ? Whole : Standing > 0 ? Partly : Bare);
        UE_LOG(LogTelperionChecks, Display, TEXT("  year %.2f clock %.3f: %d of %d leaves seen, %d stand"),
            Fraction, Phase.R, Seen, Drawn.Num(), Standing);
    }
    Stage.Check(Whole > 0 && Partly >= 5 && Bare > 0 && Missing + Extra == 0, FString::Printf(
        TEXT("%s: the material draws each leaf until it falls, at %d whole, %d half shed and %d bare phases (%d missing, %d too many)"),
        *Specimen.Species, Whole, Partly, Bare, Missing, Extra));
    Stage.Clear();
}
