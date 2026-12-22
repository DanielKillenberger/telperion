// The two pose textures a motion vector is drawn from, read back frame by frame.
#include "TelperionCheckStage.h"

#include "Components/StaticMeshComponent.h"
#include "Engine/Texture2D.h"
#include "Materials/MaterialInterface.h"
#include "RenderingThread.h"
#include "TextureResource.h"

namespace
{
    /** The pose a texture parameter of the tree's wood holds on the GPU. */
    TArray<FLinearColor> PoseIn(const UTelperionTreeComponent& Tree, const TCHAR* Name)
    {
        TArray<FLinearColor> Out;
        UTexture* Texture = nullptr;
        if (Tree.GetWoodStaticMeshComponent()->GetMaterial(0)->GetTextureParameterValue(FMaterialParameterInfo(Name), Texture) && Texture)
        {
            ENQUEUE_RENDER_COMMAND(TelperionReadPose)([Resource = Texture->GetResource(), &Out](FRHICommandListImmediate& Cmd)
            {
                Cmd.ReadSurfaceData(Resource->TextureRHI, FIntRect(0, 0, Resource->GetSizeX(), 6), Out, FReadSurfaceDataFlags(RCM_MinMax));
            });
            FlushRenderingCommands();
        }
        return Out;
    }

    /** Whether two poses agree limb for limb, whatever the textures' widths. */
    bool SamePose(const TArray<FLinearColor>& A, const TArray<FLinearColor>& B)
    {
        const int32 WideA = A.Num() / 6, WideB = B.Num() / 6, Limbs = FMath::Min(WideA, WideB);
        bool bSame = Limbs > 0;
        for (int32 i = 0; bSame && i < 6 * Limbs; ++i)
        {
            bSame = A[i / Limbs * WideA + i % Limbs] == B[i / Limbs * WideB + i % Limbs];
        }
        return bSame;
    }

    TArray<FLinearColor> ThisPose(const UTelperionTreeComponent& Tree) { return PoseIn(Tree, TEXT("LimbPoseTex")); }
    TArray<FLinearColor> LastPose(const UTelperionTreeComponent& Tree) { return PoseIn(Tree, TEXT("LimbPoseTexPrev")); }
}

void CheckLastFramesPose(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen)
{
    UTelperionTreeComponent& Tree = *Stage.Plant(Specimen);
    for (int32 i = 0; i < 20; ++i)
    {
        Stage.Frame();
    }
    float Seconds = 9.0f;
    auto Blow = [&]
    {
        telperion_wind_step(Tree.GetWindSolver(), Seconds += 0.5f, 0.6f, 0.0f, 0.5f);
        Tree.UpdateGpuPosesNow();
    };
    TArray<FLinearColor> Before = ThisPose(Tree);
    auto Moves = [&](const TCHAR* What)
    {
        Stage.Check(SamePose(LastPose(Tree), Before) && !SamePose(ThisPose(Tree), Before), What);
        Before = ThisPose(Tree);
    };
    auto Stands = [&](const TCHAR* What)
    {
        Stage.Check(LastPose(Tree) == ThisPose(Tree), What);
        Before = ThisPose(Tree);
    };
    Stage.Frame();
    Moves(TEXT("a motion vector starts at last frame's pose"));
    Stage.Frame([] {});
    Stands(TEXT("a frame without a new pose stands still"));
    Stage.Frame([&] { Blow(); Blow(); });
    Moves(TEXT("two poses in one frame keep last frame's"));
    // One collider more than the textures have room for, all of them out of the tree's reach.
    const int32 Width = Tree.GetLimbPoseTexture()->GetSizeX();
    TArray<TelperionContact> Contacts;
    TArray<float> Radii;
    Contacts.Init({ { 400.0f, 1.0f, 0.0f }, 0.1f, { 1.0f, 0.0f, 0.0f } }, Width - 7);
    Radii.Init(0.1f, Contacts.Num());
    Stage.Frame([&] { Tree.SetCustomWindContacts(Contacts, Radii); Blow(); });
    Moves(TEXT("a crowd of colliders widens the textures, and the tree still moves from last frame's pose"));
    Stage.Check(Tree.GetLimbPoseTexture()->GetSizeX() > Width, TEXT("  (they were widened)"));
    Stage.Frame(Blow);
    Moves(TEXT("  and in the frame after"));
    for (bool bFast : { false, true })
    {
        Stage.Frame([&]
        {
            Tree.StepGrowthYearOnly(1);
            Tree.FinalizeGrowthMesh(bFast);
            Blow();
        });
        Stands(bFast ? TEXT("a fast growth step moves from nowhere") : TEXT("a new year moves from nowhere"));
        Stage.Frame(Blow);
        Moves(TEXT("  and moves from there on"));
    }
    Stage.Clear();
}
