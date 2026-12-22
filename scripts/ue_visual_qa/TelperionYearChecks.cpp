// StepGrowthYearAsync against everything a game can do while it builds, each time
// held to a twin of the same seed that took the same steps one after the other.
#include "TelperionCheckStage.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Engine/Texture2D.h"
#include "HAL/PlatformTime.h"
#include "Materials/MaterialInterface.h"
#include "RenderingThread.h"
#include "StaticMeshResources.h"
#include "TelperionCoords.h"
#include "TextureResource.h"

namespace
{
    uint32 CrcOf(const UStaticMesh* Mesh, uint32 Crc)
    {
        const FStaticMeshRenderData* Data = Mesh ? Mesh->GetRenderData() : nullptr;
        for (int32 l = 0; Data && l < Data->LODResources.Num(); ++l)
        {
            const FPositionVertexBuffer& Positions = Data->LODResources[l].VertexBuffers.PositionVertexBuffer;
            for (uint32 v = 0; v < Positions.GetNumVertices(); ++v)
            {
                Crc = FCrc::TypeCrc32(Positions.VertexPosition(v), Crc);
            }
        }
        return Crc;
    }

    uint32 CrcOf(const UInstancedStaticMeshComponent* Component, uint32 Crc)
    {
        if (!Component)
        {
            return Crc;
        }
        for (const FInstancedStaticMeshInstanceData& Instance : Component->PerInstanceSMData)
        {
            Crc = FCrc::MemCrc32(&Instance.Transform, sizeof(Instance.Transform), Crc);
        }
        const TArray<float>& Floats = Component->PerInstanceSMCustomData;
        return FCrc::MemCrc32(Floats.GetData(), Floats.Num() * sizeof(float), CrcOf(Component->GetStaticMesh(), Crc));
    }

    FLinearColor VectorOf(const UPrimitiveComponent* Component, const TCHAR* Name)
    {
        FLinearColor Out(-9.0f, -9.0f, -9.0f, -9.0f);
        Component->GetMaterial(0)->GetVectorParameterValue(FMaterialParameterInfo(Name), Out);
        return Out;
    }

    /** Everything drawn of the tree, its season included. */
    uint32 DrawnCrc(const UTelperionTreeComponent& Tree)
    {
        const UStaticMeshComponent* Wood = Tree.GetWoodStaticMeshComponent();
        const UInstancedStaticMeshComponent* Leaves = Tree.GetLeafInstancesComponent();
        uint32 Crc = CrcOf(Leaves, CrcOf(Wood->GetStaticMesh(), 0u));
        Crc = CrcOf(Tree.GetRachisInstancesComponent(), CrcOf(Tree.GetFlowerInstancesComponent(), Crc));
        for (const UStaticMeshComponent* Piece : Tree.GetLeafShadowPieces())
        {
            Crc = CrcOf(Piece->GetStaticMesh(), FCrc::TypeCrc32(Piece->ShouldComponentAddToScene(), Crc));
        }
        Crc = FCrc::TypeCrc32(VectorOf(Leaves, TEXT("LeafPhase")), Crc);
        return FCrc::TypeCrc32(VectorOf(Leaves, TEXT("SeasonLeafParams")), Crc);
    }

    uint32 PoseCrc(const UTelperionTreeComponent& Tree)
    {
        const TelperionLimbPose* Poses = nullptr;
        uint32 Count = 0u;
        telperion_wind_limb_poses(Tree.GetWindSolver(), &Poses, &Count);
        return FCrc::MemCrc32(Poses, Count * sizeof(TelperionLimbPose));
    }

    /** A point halfway up the first limb that is not the trunk and is thicker than `RadiusM`. */
    FVector BoughAt(const UTelperionTreeComponent& Tree, float RadiusM)
    {
        const uint32 Count = telperion_wind_limb_count(Tree.GetWindSolver());
        for (uint32 i = 0u; i < Count; ++i)
        {
            TelperionLimbInfo Info{};
            float At[3]{}, Radius = 0.0f;
            if (telperion_wind_limb_info(Tree.GetWindSolver(), i, &Info) == TELPERION_OK && !Info.is_trunk &&
                telperion_wind_limb_sample(Tree.GetWindSolver(), i, 0.5f, At, nullptr, &Radius) == TELPERION_OK && Radius > RadiusM)
            {
                return TelperionCoords::PositionToUE(At);
            }
        }
        return FVector::ZeroVector;
    }

    int32 NotchedLimbs(const UTelperionTreeComponent& Tree)
    {
        int32 Notched = 0;
        for (uint32 i = 0u; i < telperion_wind_limb_count(Tree.GetWindSolver()); ++i)
        {
            TelperionLimbDamage Damage{};
            telperion_wind_limb_damage(Tree.GetWindSolver(), i, &Damage);
            Notched += Damage.cut_depth > 0.0f && !Damage.severed ? 1 : 0;
        }
        return Notched;
    }

    struct FYearChecks
    {
        FTelperionCheckStage& Stage;
        FTelperionSpecimen Specimen;
        bool bAnimated = false;

        UTelperionTreeComponent& Plant() const
        {
            return *Stage.Plant(Specimen, [this](UTelperionTreeComponent& Tree) { Tree.bEnableIntraYearGrowthTransition = bAnimated; });
        }

        /** A tree whose next year is being built at this moment: the worker has not finished. */
        UTelperionTreeComponent& Building(const TCHAR* Case) const
        {
            UTelperionTreeComponent& Tree = Plant();
            const bool bLaunched = Tree.StepGrowthYearAsync(1);
            Stage.Check(bLaunched && Tree.IsGrowthBuildRunning() && !Tree.CommitGrowthBuild(false),
                FString::Printf(TEXT("%s, while the worker still builds"), Case));
            return Tree;
        }

        void Same(const UTelperionTreeComponent& Tree, const UTelperionTreeComponent& Twin, const TCHAR* What) const
        {
            Stage.Check(DrawnCrc(Tree) == DrawnCrc(Twin) && !Tree.IsGrowthBuildRunning(), What);
        }

        void KeepsMoving() const
        {
            UTelperionTreeComponent& Tree = Plant();
            for (int32 i = 0; i < 4; ++i)
            {
                Stage.Frame();
            }
            const uint32 Before = DrawnCrc(Tree);
            const double Started = FPlatformTime::Seconds();
            Tree.StepGrowthYearAsync(1);
            const double Launched = FPlatformTime::Seconds();
            int32 Frames = 0, Moved = 0;
            bool bStood = true;
            double Longest = 0.0;
            while (Tree.IsGrowthBuildRunning() && Frames < 10000)
            {
                const uint32 Pose = PoseCrc(Tree);
                const double From = FPlatformTime::Seconds();
                Stage.Frame();
                Longest = FMath::Max(Longest, FPlatformTime::Seconds() - From);
                if (Tree.IsGrowthBuildRunning())
                {
                    ++Frames;
                    Moved += PoseCrc(Tree) != Pose ? 1 : 0;
                    bStood &= DrawnCrc(Tree) == Before;
                }
            }
            Stage.Check(Frames >= 2 && Moved == Frames && bStood, FString::Printf(
                TEXT("the old tree stands and moves in %d of %d frames meanwhile"), Moved, Frames));
            UE_LOG(LogTelperionChecks, Display, TEXT("  launch %.2f ms, year %.1f ms, longest frame %.2f ms"),
                1000.0 * (Launched - Started), 1000.0 * (FPlatformTime::Seconds() - Started), 1000.0 * Longest);
            UTelperionTreeComponent& Twin = Plant();
            Twin.StepYears(1);
            Same(Tree, Twin, TEXT("  and the new tree is the one StepYears builds"));
            Stage.Clear();
        }

        void Cut() const
        {
            UTelperionTreeComponent& Tree = Building(TEXT("a bough is cut"));
            const int32 Trees = Stage.TreeCount();
            const bool bCut = Tree.PruneAtPoint(BoughAt(Tree, 0.01f), FVector::DownVector);
            Stage.Check(bCut && !Tree.IsGrowthBuildRunning() && Stage.TreeCount() > Trees,
                TEXT("  the year is shown, and the bough falls from it"));
            UTelperionTreeComponent& Twin = Plant();
            Twin.StepYears(1);
            const int32 Whole = Twin.GetLeafInstancesComponent()->GetInstanceCount();
            Stage.Check(Tree.GetLeafInstancesComponent()->GetInstanceCount() < Whole, TEXT("  the new tree stands without it"));
            Stage.Check(Tree.StepYears(1) && Twin.StepYears(1) && DrawnCrc(Tree) != DrawnCrc(Twin), TEXT("  and grows on from the cut"));
            Stage.Clear();
        }

        void Notch() const
        {
            UTelperionTreeComponent& Tree = Building(TEXT("a bough is notched"));
            const FTelperionStrikeOutcome Hit = Tree.ApplyAxeStrike(BoughAt(Tree, 0.01f), FVector::DownVector, 5.0f, 0.004f);
            Stage.Check(Hit.bHit && !Hit.bFractured && Tree.IsGrowthBuildRunning() && NotchedLimbs(Tree) == 1,
                TEXT("  the old tree takes the notch at once"));
            Stage.Check(Tree.CommitGrowthBuild(true) && NotchedLimbs(Tree) == 1, TEXT("  the new one still has it"));
            Stage.Clear();
        }

        void Rebuild() const
        {
            UTelperionTreeComponent& Twin = Plant();
            Twin.StepYears(1);
            Twin.FinalizeGrowthMesh();
            UTelperionTreeComponent& Tree = Building(TEXT("the mesh is rebuilt"));
            Tree.FinalizeGrowthMesh();
            Same(Tree, Twin, TEXT("  the rebuild shows the new year"));
            Stage.Clear();
        }

        void Season() const
        {
            UTelperionTreeComponent& Twin = Plant();
            UTelperionTreeComponent& Tree = Building(TEXT("the season turns"));
            Tree.SetSeason(0.4f);
            const bool bRunning = Tree.IsGrowthBuildRunning();
            Twin.SetSeason(0.4f);
            Stage.Check(bRunning && DrawnCrc(Tree) == DrawnCrc(Twin), TEXT("  the old tree turns at once"));
            Tree.CommitGrowthBuild(true);
            Twin.SetSeason(1.0f);
            Twin.StepYears(1);
            Twin.SetSeason(0.4f);
            Same(Tree, Twin, TEXT("  the new one stands in the same season"));
            Stage.Clear();
        }

        void SecondStep() const
        {
            UTelperionTreeComponent& Twin = Plant();
            Twin.StepYears(1);
            Twin.StepYears(1);
            UTelperionTreeComponent& Tree = Building(TEXT("another year is asked for"));
            Stage.Check(!Tree.StepGrowthYearAsync(1), TEXT("  a second build is refused"));
            Tree.StepYears(1);
            Same(Tree, Twin, TEXT("  StepYears grows the year after it"));
            Stage.Clear();
        }

        void Neighbours() const
        {
            TArray<TelperionObstacle> Beside;
            Beside.Add({ { 1.5f, 3.0f, 0.0f }, { 1.0f, 2.0f, 2.0f }, 0.0f, 0.9f });
            UTelperionTreeComponent& Twin = Plant();
            UTelperionTreeComponent& Alone = Plant();
            Twin.StepYears(1);
            Twin.SetGrowthObstacles(Beside);
            Twin.StepYears(1);
            Alone.StepYears(2);
            Stage.Check(DrawnCrc(Twin) != DrawnCrc(Alone), TEXT("a neighbour changes the year"));
            UTelperionTreeComponent& Tree = Building(TEXT("the neighbours change"));
            Tree.SetGrowthObstacles(Beside);
            Tree.CommitGrowthBuild(true);
            Tree.StepYears(1);
            Same(Tree, Twin, TEXT("  the year after it grows beside them"));
            Stage.Clear();
        }

        void Replace() const
        {
            FYearChecks Other = *this;
            Other.Specimen = { TEXT("norway-spruce"), Specimen.Seed, 9 };
            UTelperionTreeComponent& Twin = Other.Plant();
            UTelperionTreeComponent& Tree = Building(TEXT("another species is planted"));
            Tree.InitialAgeYears = 9;
            Tree.SetPreset(TEXT("norway-spruce"));
            Same(Tree, Twin, TEXT("  the new species stands"));
            FPlatformProcess::Sleep(0.5f);
            Stage.Frame();
            Same(Tree, Twin, TEXT("  and the old one's year never comes"));
            Stage.Clear();
        }

        void Destroy() const
        {
            for (float Delay : { 0.0f, 0.03f, 0.08f, 0.6f })
            {
                UTelperionTreeComponent& Tree = Building(TEXT("the tree is destroyed"));
                FPlatformProcess::Sleep(Delay);
                Tree.GetOwner()->Destroy();
                Stage.Clear();
            }
            FPlatformProcess::Sleep(0.5f);
            Stage.Frame();
            UTelperionTreeComponent& Tree = Building(TEXT("only the component is destroyed"));
            Tree.DestroyComponent();
            Stage.Clear();
            FPlatformProcess::Sleep(0.5f);
            Stage.Check(Plant().StepYears(1), TEXT("  and trees still grow"));
            Stage.Clear();
        }
    };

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

    TArray<FLinearColor> ThisPose(const UTelperionTreeComponent& Tree) { return PoseIn(Tree, TEXT("LimbPoseTex")); }
    TArray<FLinearColor> LastPose(const UTelperionTreeComponent& Tree) { return PoseIn(Tree, TEXT("LimbPoseTexPrev")); }
}

void CheckYearBuilds(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen)
{
    for (bool bAnimated : { false, true })
    {
        UE_LOG(LogTelperionChecks, Display, TEXT("Years, %s"), bAnimated ? TEXT("animated") : TEXT("swapped"));
        const FYearChecks Checks{ Stage, Specimen, bAnimated };
        Checks.KeepsMoving();
        Checks.Cut();
        Checks.Notch();
        Checks.Rebuild();
        Checks.Season();
        Checks.SecondStep();
        Checks.Neighbours();
        Checks.Replace();
        Checks.Destroy();
    }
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
        Stage.Check(Before.Num() > 0 && LastPose(Tree) == Before && ThisPose(Tree) != Before, What);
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
