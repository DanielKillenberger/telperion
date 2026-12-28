// CutTree and the strikes that go through, on a tree ticked by hand: what stays drawn until the
// halves are ready, that both are what the plane left, and that the piece is a body of the wood's weight.
#include "TelperionCheckStage.h"

#include "Components/CapsuleComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Engine/Texture.h"
#include "HAL/PlatformTime.h"
#include "Materials/Material.h"
#include "Misc/CoreMisc.h"
#include "StaticMeshResources.h"
#include "TelperionCoords.h"
#include "TelperionTreeChecksCommandlet.h"

namespace
{
    const FStaticMeshLODResources* FinestWood(const UTelperionTreeComponent& Tree)
    {
        const UStaticMeshComponent* Wood = Tree.GetWoodStaticMeshComponent();
        const FStaticMeshRenderData* Data = Wood && Wood->GetStaticMesh() ? Wood->GetStaticMesh()->GetRenderData() : nullptr;
        return Data && Data->LODResources.Num() > 0 ? &Data->LODResources[0] : nullptr;
    }

    double WoodTopCm(const UTelperionTreeComponent& Tree)
    {
        return Tree.GetWoodStaticMeshComponent()->GetStaticMesh()->GetBoundingBox().Max.Z;
    }

    bool HasCutWood(const UTelperionTreeComponent& Tree)
    {
        const FStaticMeshLODResources* Wood = FinestWood(Tree);
        const UMaterialInterface* Material = Tree.GetWoodStaticMeshComponent()->GetMaterial(1);
        // The table of the tree's own cuts, not the one texel row the material is made with.
        UTexture* Rows = nullptr;
        return Wood && Wood->Sections.Num() == 2 && Wood->Sections[1].NumTriangles > 0u && Wood->Sections[1].MaterialIndex == 1 &&
            Material && Material->GetMaterial()->GetName() == TEXT("M_TelperionDefaultCutWood") &&
            Material->GetTextureParameterValue(FMaterialParameterInfo(TEXT("CutRows")), Rows) && Rows && Rows->GetSurfaceWidth() == 256.0f;
    }

    /** What the wood a cut laid bare covers of its plane, in the world. */
    double FaceCm2(const UTelperionTreeComponent& Tree, const FVector& Normal)
    {
        const FStaticMeshLODResources& Wood = *FinestWood(Tree);
        const FIndexArrayView Indices = Wood.IndexBuffer.GetArrayView();
        const FStaticMeshSection& Cut = Wood.Sections[1];
        const auto At = [&](uint32 i)
        {
            return Tree.GetComponentTransform().TransformPosition(FVector(Wood.VertexBuffers.PositionVertexBuffer.VertexPosition(Indices[i])));
        };
        double Out = 0.0;
        for (uint32 i = Cut.FirstIndex; i < Cut.FirstIndex + 3u * Cut.NumTriangles; i += 3u)
        {
            Out += 0.5 * (FVector::CrossProduct(At(i + 1u) - At(i), At(i + 2u) - At(i)) | Normal);
        }
        return FMath::Abs(Out);
    }

    /** How far the wood a cut laid bare stands off the plane at most, at rest where the tree stood: the wind moves a piece from there. */
    double OffPlaneCm(const UTelperionTreeComponent& Tree, const FTransform& Stood, const FVector& Point, const FVector& Normal)
    {
        const FStaticMeshLODResources& Wood = *FinestWood(Tree);
        const FIndexArrayView Indices = Wood.IndexBuffer.GetArrayView();
        const FStaticMeshSection& Cut = Wood.Sections[1];
        double Out = 0.0;
        for (uint32 i = Cut.FirstIndex; i < Cut.FirstIndex + 3u * Cut.NumTriangles; ++i)
        {
            const FVector At(Wood.VertexBuffers.PositionVertexBuffer.VertexPosition(Indices[i]));
            Out = FMath::Max(Out, FMath::Abs((Stood.TransformPosition(At) - Point) | Normal));
        }
        return Out;
    }

    /** How deep the capsules of a piece, its body's own too, reach into its tree's at most, and how many of them do. */
    double OverlapCm(const ATelperionTreeActor& Piece, const UTelperionTreeComponent& Tree, int32& Count)
    {
        const auto Half = [](const UCapsuleComponent& Cap)
        {
            return Cap.GetScaledCapsuleHalfHeight_WithoutHemisphere() * Cap.GetUpVector();
        };
        double Deepest = 0.0;
        Count = 0;
        TArray<const UCapsuleComponent*> Body{ Piece.PhysicsRoot.Get() };
        for (const UCapsuleComponent* Cap : Piece.TreeComponent->GetLimbCapsules())
        {
            Body.Add(Cap);
        }
        for (const UCapsuleComponent* A : Body)
        {
            double Deep = 0.0;
            const FVector AtA = A->GetComponentLocation();
            for (const UCapsuleComponent* B : Tree.GetLimbCapsules())
            {
                const FVector AtB = B->GetComponentLocation();
                FVector OnA, OnB;
                FMath::SegmentDistToSegmentSafe(AtA - Half(*A), AtA + Half(*A), AtB - Half(*B), AtB + Half(*B), OnA, OnB);
                Deep = FMath::Max(Deep, A->GetScaledCapsuleRadius() + B->GetScaledCapsuleRadius() - FVector::Dist(OnA, OnB));
            }
            Count += Deep > 0.0 ? 1 : 0;
            Deepest = FMath::Max(Deepest, Deep);
        }
        return Deepest;
    }

    /** The limb that starts highest, and its foot at rest: the piece of a felled tree has it too. */
    uint32 HighestLimb(const UTelperionTreeComponent& Tree, float OutFoot[3])
    {
        uint32 Out = 0u;
        OutFoot[1] = -1.0f;
        for (uint32 i = 0u; i < telperion_wind_limb_count(Tree.GetWindSolver()); ++i)
        {
            TelperionLimbInfo Info{};
            if (telperion_wind_limb_info(Tree.GetWindSolver(), i, &Info) == TELPERION_OK && Info.pivot[1] > OutFoot[1])
            {
                Out = i;
                FMemory::Memcpy(OutFoot, Info.pivot, sizeof(Info.pivot));
            }
        }
        return Out;
    }

    /** Where the wind holds a point of a limb now, in the world. */
    FVector HeldAt(const UTelperionTreeComponent& Tree, uint32 Limb, const float Rest[3])
    {
        return Tree.GetComponentTransform().TransformPosition(Tree.EvaluateDeformedPointLocal(Limb, Rest));
    }

    /** How a piece stands at the moment it is let go. The engine may move it within that frame. */
    struct FTelperionLetGo
    {
        double Height = 0.0;
        double OffCm = 0.0, JumpCm = 0.0, LeanCm = 0.0, BentCm = 0.0, Deep = 0.0;
        int32 Touching = 0;
        FTransform Placed;
        double CmPerS = 0.0, DegreesPerS = 0.0;

        void Read(const ATelperionTreeActor& Actor, const UTelperionTreeComponent& Tree, uint32 High, const float Rest[3], const FVector& Held)
        {
            const UTelperionTreeComponent& Piece = *Actor.TreeComponent;
            Height = Actor.GetActorLocation().Z;
            OffCm = FVector::Dist(Piece.GetComponentLocation(), Tree.GetComponentLocation());
            JumpCm = FVector::Dist(HeldAt(Piece, High, Rest), Held);
            LeanCm = FVector::Dist(Tree.GetComponentTransform().TransformPosition(TelperionCoords::PositionToUE(Rest)), Held);
            BentCm = FVector::Dist(Piece.EvaluateDeformedPointLocal(High, Rest), TelperionCoords::PositionToUE(Rest));
            Deep = OverlapCm(Actor, Tree, Touching);
            Placed = Piece.GetComponentTransform().GetRelativeTransform(Tree.GetComponentTransform());
            CmPerS = Actor.PhysicsRoot->GetPhysicsLinearVelocity().Size();
            DegreesPerS = Actor.PhysicsRoot->GetPhysicsAngularVelocityInDegrees().Size();
        }

        void Check(FTelperionCheckStage& Stage) const
        {
            Stage.Check(OffCm < 5.0, FString::Printf(TEXT("  from its place on the tree, %.2f cm off"), OffCm));
            Stage.Check(JumpCm < 5.0, FString::Printf(
                TEXT("  its crown %.2f cm from where the wind held it, which was %.2f cm from rest"), JumpCm, LeanCm));
            UE_LOG(LogTelperionChecks, Display, TEXT("  HANDOVER the piece is bent %.2f cm there, moved %s cm and turned %.3f degrees; %.0f cm/s, %.0f degrees/s; %d of its capsules %.1f cm in the stump's"),
                BentCm, *Placed.GetTranslation().ToString(), FMath::RadiansToDegrees(Placed.GetRotation().GetAngle()),
                CmPerS, DegreesPerS, Touching, Deep);
            Stage.Check(Deep < 1.0, FString::Printf(TEXT("  it starts beside its stump, %.1f cm in it at most"), Deep));
        }
    };

    struct FCutChecks
    {
        FTelperionCheckStage& Stage;

        /** Both halves bare the same wood, at the plane. */
        void SameFace(const UTelperionTreeComponent& Stump, const UTelperionTreeComponent& Piece, const FVector& Point, const FVector& Normal) const
        {
            const FTransform& Stood = Stump.GetComponentTransform();
            const double Off = FMath::Max(OffPlaneCm(Stump, Stood, Point, Normal), OffPlaneCm(Piece, Stood, Point, Normal));
            const double Stands = FaceCm2(Stump, Normal), Falls = FaceCm2(Piece, Normal);
            Stage.Check(Off < 3.0 && Stands > 10.0 && FMath::Abs(Stands - Falls) < 0.02 * Stands, FString::Printf(
                TEXT("  the stump bares %.0f cm2 and the piece %.0f, %.1f cm off the plane at most"), Stands, Falls, Off));
        }

        UTelperionTreeComponent& Plant(const FTelperionSpecimen& Specimen, UTelperionPieceCounter& Fallen) const
        {
            UTelperionTreeComponent& Tree = *Stage.Plant(Specimen);
            Fallen.Pieces.Reset();
            Tree.OnPieceFell.AddDynamic(&Fallen, &UTelperionPieceCounter::Count);
            return Tree;
        }

        /**
         * The frames until a cut is shown: the whole tree stands in each of them.
         * Returns how high the piece was let go, in the world.
         */
        double Waits(UTelperionTreeComponent& Tree, UTelperionPieceCounter& Fallen, const FVector& Point, const TCHAR* Name) const
        {
            double Usual = 0.0;
            FTelperionFrameTime Longest;
            for (int32 i = 0; i < 20; ++i)
            {
                Usual = FMath::Max(i > 4 ? Usual : 0.0, Stage.Frame().Whole());
            }
            const UStaticMesh* Whole = Tree.GetWoodStaticMeshComponent()->GetStaticMesh();
            const int32 Leaves = Tree.GetLeafInstancesComponent()->GetInstanceCount();
            const double Started = FPlatformTime::Seconds();
            const bool bAsked = Tree.CutTree(Point, FVector::DownVector);
            const double Launched = FPlatformTime::Seconds();
            int32 Frames = 0;
            bool bStood = true;
            float Rest[3];
            const uint32 High = HighestLimb(Tree, Rest);
            FVector Held = HeldAt(Tree, High, Rest);
            FTelperionLetGo LetGo;
            Fallen.Look = [&](ATelperionTreeActor& Piece) { LetGo.Read(Piece, Tree, High, Rest, Held); };
            while ((Tree.IsGrowthBuildRunning() || Fallen.Pieces.IsEmpty()) && Frames < 10000)
            {
                bStood &= !Tree.IsGrowthBuildRunning() ||
                    (Tree.GetWoodStaticMeshComponent()->GetStaticMesh() == Whole && Fallen.Pieces.IsEmpty() &&
                        Tree.GetLeafInstancesComponent()->GetInstanceCount() == Leaves);
                Held = Tree.IsGrowthBuildRunning() ? HeldAt(Tree, High, Rest) : Held;
                const FTelperionFrameTime Frame = Stage.Frame();
                Longest = Frame.Whole() > Longest.Whole() ? Frame : Longest;
                ++Frames;
                if (Frame.Whole() > 1.0 / 60.0)
                {
                    UE_LOG(LogTelperionChecks, Display, TEXT("  CUT %s: frame %d took %.2f ms: %.2f tick, %.2f sending, %.2f renderer"), Name,
                        Frames, 1000.0 * Frame.Whole(), 1000.0 * Frame.Tick, 1000.0 * Frame.Updates, 1000.0 * Frame.Render);
                }
            }
            Fallen.Look = nullptr;
            Stage.Check(bAsked && Frames > 0 && bStood && Fallen.Pieces.Num() == 1, FString::Printf(
                TEXT("%s: the whole tree stands for %d frames, then one piece falls"), Name, Frames));
            if (Fallen.Pieces.Num() == 1)
            {
                LetGo.Check(Stage);
            }
            UE_LOG(LogTelperionChecks, Display, TEXT("  CUT %s: call %.2f ms, ready after %.1f ms, longest frame %.2f ms where %.2f is usual"),
                Name, 1000.0 * (Launched - Started), 1000.0 * (FPlatformTime::Seconds() - Started), 1000.0 * Longest.Whole(), 1000.0 * Usual);
            UE_LOG(LogTelperionChecks, Display, TEXT("  CUT %s: of the longest frame %.2f ms tick, %.2f sending, %.2f waiting for the renderer"),
                Name, 1000.0 * Longest.Tick, 1000.0 * Longest.Updates, 1000.0 * Longest.Render);
            // The bar is 33 ms, read from the line above. On a shared machine only a stall fails.
            Stage.Check(Longest.Whole() < 0.1 && Launched - Started < 0.1, FString::Printf(TEXT("%s: no frame of the cut stalls"), Name));
            return LetGo.Height;
        }

        void Halves() const
        {
            const FTelperionSpecimen Birch{ TEXT("silver-birch"), 7, 20 };
            UTelperionPieceCounter& Fallen = *NewObject<UTelperionPieceCounter>();
            Fallen.AddToRoot();
            UTelperionTreeComponent& Tree = Plant(Birch, Fallen);
            const FStaticMeshLODResources* Uncut = FinestWood(Tree);
            Stage.Check(Uncut && Uncut->Sections.Num() == 1 && Tree.GetCuts().IsEmpty(), TEXT("a tree never cut has no cut wood"));

            const UStaticMesh* Whole = Tree.GetWoodStaticMeshComponent()->GetStaticMesh();
            const double TopCm = WoodTopCm(Tree);
            const int32 Leaves = Tree.GetLeafInstancesComponent()->GetInstanceCount();
            Tree.CutTree(FVector(0.0, 0.0, 2.0 * TopCm), FVector::DownVector);
            FinishBuilds(Tree);
            Stage.Check(Tree.GetWoodStaticMeshComponent()->GetStaticMesh() == Whole && Fallen.Pieces.IsEmpty() && Tree.GetCuts().IsEmpty(),
                TEXT("a cut above the tree changes nothing"));

            const FVector Point(0.0, 0.0, 0.5 * TopCm);
            const double From = Waits(Tree, Fallen, Point, TEXT("silver-birch 20"));
            if (Fallen.Pieces.Num() == 1)
            {
                UTelperionTreeComponent& Piece = *Fallen.Pieces[0]->TreeComponent;
                if (Stage.Check(HasCutWood(Tree) && HasCutWood(Piece), TEXT("  both halves show their cut wood")))
                {
                    SameFace(Tree, Piece, Point, FVector::DownVector);
                }
                const int32 Kept = Tree.GetLeafInstancesComponent()->GetInstanceCount(), Lost = Piece.GetLeafInstancesComponent()->GetInstanceCount();
                Stage.Check(Kept > 0 && Lost > 0 && Kept + Lost == Leaves, FString::Printf(
                    TEXT("  %d leaves stay and %d fall, of %d"), Kept, Lost, Leaves));
                Stage.Check(!Piece.CutTree(Point, FVector::DownVector) && Piece.GetCuts().IsEmpty(), TEXT("  the piece is not cut again"));
                Body(Piece, From);
            }
            Saved(Tree, Birch, Fallen);
            Stage.Check(Tree.StepYears(1) && HasCutWood(Tree), TEXT("  a year later the tree still shows the cut"));
            Fallen.RemoveFromRoot();
            Stage.Clear();
        }

        /** The piece weighs what its wood does, turns about its middle, and falls. */
        void Body(const UTelperionTreeComponent& Piece, double From) const
        {
            const ATelperionTreeActor& Actor = *CastChecked<ATelperionTreeActor>(Piece.GetOwner());
            TelperionMeshMass Mass{};
            telperion_mesh_mass(Piece.GetTelperionMesh(), &Mass);
            const float Middle[3] = { float(Mass.center[0]), float(Mass.center[1]), float(Mass.center[2]) };
            const double Kg = Actor.PhysicsRoot->GetMass();
            const double OffCm = FVector::Dist(Actor.PhysicsRoot->GetCenterOfMass(),
                Piece.GetComponentTransform().TransformPosition(TelperionCoords::PositionToUE(Middle)));
            Stage.Check(Mass.mass_kg > 1.0 && FMath::Abs(Kg - Mass.mass_kg) < 0.01 * Mass.mass_kg && OffCm < 1.0, FString::Printf(
                TEXT("  the piece weighs %.1f kg where its wood does %.1f, %.2f cm off its middle"), Kg, Mass.mass_kg, OffCm));
            // Sawn level it stands on its stump until it has tipped: that takes a few seconds. Nothing may lift it.
            double Fell = From - Actor.GetActorLocation().Z, Rose = FMath::Max(0.0, -Fell);
            int32 Frames = 0;
            for (; Frames < 600 && Fell < 10.0; ++Frames)
            {
                Stage.Frame();
                Fell = From - Actor.GetActorLocation().Z;
                Rose = FMath::Max(Rose, -Fell);
            }
            Stage.Check(Fell >= 10.0 && Rose < 1.0, FString::Printf(
                TEXT("  and falls %.0f cm in %.2f s, after rising %.1f cm at most"), Fell, Frames / 60.0, Rose));
        }

        /** A saved game: the family and the cuts bring the same tree back. */
        void Saved(const UTelperionTreeComponent& Tree, const FTelperionSpecimen& Specimen, UTelperionPieceCounter& Fallen) const
        {
            UTelperionTreeComponent& Twin = Plant(Specimen, Fallen);
            const TArray<FTelperionCutRecord> Cuts = Tree.GetCuts();
            const bool bBack = Cuts.Num() == 1 && Twin.LoadFamilyJson(Tree.GetFamilyJson()) && Twin.ApplyCuts(Cuts);
            const int32 Leaves = Tree.GetLeafInstancesComponent()->GetInstanceCount(), Back = Twin.GetLeafInstancesComponent()->GetInstanceCount();
            const double OffCm = FMath::Abs(WoodTopCm(Tree) - WoodTopCm(Twin));
            Stage.Check(bBack && HasCutWood(Twin) && Fallen.Pieces.IsEmpty() && Twin.GetCuts().Num() == 1 && OffCm < 5.0 &&
                FMath::Abs(Leaves - Back) <= Leaves / 50, FString::Printf(
                TEXT("  saved and grown again it stands cut: %d leaves of %d, top %.1f cm off"), Back, Leaves, OffCm));
            if (bBack && HasCutWood(Tree) && HasCutWood(Twin))
            {
                const double Face = FaceCm2(Tree, FVector::DownVector), Again = FaceCm2(Twin, FVector::DownVector);
                Stage.Check(Twin.GetCuts()[0].Tool == Cuts[0].Tool && FMath::Abs(Face - Again) < 0.05 * Face, FString::Printf(
                    TEXT("  with the same tool's face: %.0f cm2 of %.0f"), Again, Face));
            }

            TArray<FTelperionCutRecord> Later = Cuts;
            Later[0].AgeYears = Specimen.Age + 1;
            const UStaticMesh* Before = Twin.GetWoodStaticMeshComponent()->GetStaticMesh();
            // The engine ends a run that logged an error as a failed one; this error is expected.
            FSelfRegisteringExec::StaticExec(nullptr, TEXT("log LogTelperion off"), *GLog);
            const bool bRefused = !Twin.ApplyCuts(Later);
            FSelfRegisteringExec::StaticExec(nullptr, TEXT("log LogTelperion log"), *GLog);
            Stage.Check(bRefused && Twin.GetWoodStaticMeshComponent()->GetStaticMesh() == Before, TEXT("  a cut from the future is refused"));
        }

        /** The plane is the world's, however the tree stands in it. */
        void Turned() const
        {
            UTelperionPieceCounter& Fallen = *NewObject<UTelperionPieceCounter>();
            Fallen.AddToRoot();
            UTelperionTreeComponent& Tree = Plant({ TEXT("scots-pine"), 7, 20 }, Fallen);
            Tree.GetOwner()->SetActorTransform(FTransform(FRotator(0.0, 40.0, 0.0), FVector(300.0, 200.0, 50.0), FVector(1.2, 1.2, 1.6)));
            const FVector Point = Tree.GetComponentTransform().TransformPosition(FVector(0.0, 0.0, 0.4 * WoodTopCm(Tree)));
            const FVector Normal = FVector(0.3, 0.1, -1.0).GetSafeNormal();
            Tree.CutTree(Point, Normal, ETelperionCutTool::Handsaw);
            FinishBuilds(Tree);
            if (Stage.Check(Fallen.Pieces.Num() == 1 && HasCutWood(Tree) && HasCutWood(*Fallen.Pieces[0]->TreeComponent),
                    TEXT("a turned and stretched tree is cut aslant")))
            {
                SameFace(Tree, *Fallen.Pieces[0]->TreeComponent, Point, Normal);
            }
            Fallen.RemoveFromRoot();
            Stage.Clear();
        }

        /** An axe goes through a trunk blow by blow, and says so at once. */
        void Strikes() const
        {
            UTelperionPieceCounter& Fallen = *NewObject<UTelperionPieceCounter>();
            Fallen.AddToRoot();
            UTelperionTreeComponent& Tree = Plant({ TEXT("norway-spruce"), 7, 15 }, Fallen);
            FTelperionStrikeOutcome Blow;
            int32 Blows = 0;
            while (!Blow.bFractured && Blows < 200)
            {
                Blow = Tree.ApplyAxeStrike(FVector(0.0, 0.0, 100.0), FVector::ForwardVector);
                ++Blows;
            }
            const bool bWaits = Tree.IsGrowthBuildRunning() && Fallen.Pieces.IsEmpty();
            FinishBuilds(Tree);
            Stage.Check(Blows > 1 && Blow.bFractured && Blow.bTrunkFelled && bWaits && Fallen.Pieces.Num() == 1, FString::Printf(
                TEXT("an axe fells a spruce in %d blows"), Blows));
            Stage.Check(Tree.GetCuts().Num() == 1 && Tree.GetCuts()[0].Tool == ETelperionCutTool::Axe && HasCutWood(Tree), TEXT("  and its mark is on the wood"));
            if (Fallen.Pieces.Num() == 1)
            {
                int32 Count = 0;
                const double Deep = OverlapCm(*Fallen.Pieces[0], Tree, Count);
                UE_LOG(LogTelperionChecks, Display, TEXT("  OVERLAP %d of the piece's capsules reach into the stump's, %.1f cm at most"), Count, Deep);
                Stage.Frame(); // Chaos takes up the push with its next step.
                const FVector Speed = Fallen.Pieces[0]->PhysicsRoot->GetPhysicsLinearVelocity();
                Stage.Check(Speed.X > 100.0 && Speed.X < 400.0 && FMath::Abs(Speed.Y) < 20.0, FString::Printf(
                    TEXT("  the piece leaves the way of the blow, at %.0f cm/s"), Speed.X));
            }
            Fallen.RemoveFromRoot();
            Stage.Clear();
        }

        /** A big tree, for the frame times. */
        void Large() const
        {
            UTelperionPieceCounter& Fallen = *NewObject<UTelperionPieceCounter>();
            Fallen.AddToRoot();
            // The second and third tell what only the first tree pays from what each tree does.
            for (const TCHAR* Name : { TEXT("oregon-white-oak 60"), TEXT("oregon-white-oak 60, second"), TEXT("oregon-white-oak 60, third") })
            {
                UTelperionTreeComponent& Tree = Plant({ TEXT("oregon-white-oak"), 7, 60 }, Fallen);
                Waits(Tree, Fallen, FVector(0.0, 0.0, 130.0), Name);
                Stage.Clear();
            }
            Fallen.RemoveFromRoot();
            Stage.Clear();
        }
    };
}

void CheckCuts(FTelperionCheckStage& Stage)
{
    const FCutChecks Checks{ Stage };
    Checks.Halves();
    Checks.Turned();
    Checks.Strikes();
    Checks.Large();
}

/** Trees destroyed while their cut is made, at many moments of it. That nothing crashes is the check. */
void CheckDroppedCuts(FTelperionCheckStage& Stage)
{
    const auto Drop = [&Stage](const FTelperionSpecimen& Specimen, double AfterMs)
    {
        UTelperionTreeComponent& Tree = *Stage.Plant(Specimen);
        Stage.Frame();
        const double From = FPlatformTime::Seconds();
        Tree.CutTree(FVector(0.0, 0.0, 130.0), FVector::DownVector);
        while (Tree.IsGrowthBuildRunning() && FPlatformTime::Seconds() - From < 0.001 * AfterMs)
        {
            Stage.Frame();
        }
        UE_LOG(LogTelperionChecks, Display, TEXT("  DROP %s after %.0f ms: %s, %d trees in the world"), *Specimen.Species,
            1000.0 * (FPlatformTime::Seconds() - From), Tree.IsGrowthBuildRunning() ? TEXT("the cut is being made") : TEXT("it was done"), Stage.TreeCount());
        Stage.Clear();
        Stage.Frame();
    };
    for (int32 i = 0; i < 16; ++i)
    {
        Drop({ TEXT("silver-birch"), 7, 20 }, 50.0 * i);
    }
    for (int32 i = 0; i < 8; ++i)
    {
        Drop({ TEXT("oregon-white-oak"), 7, 60 }, 600.0 + 300.0 * i);
    }
    // A piece on its way into the scene, with some of its parts taken.
    for (int32 Parts : { 0, 1, 2, 5, 11 })
    {
        UTelperionTreeComponent& Tree = *Stage.Plant({ TEXT("silver-birch"), 7, 20 });
        Tree.CutTree(FVector(0.0, 0.0, 130.0), FVector::DownVector);
        for (int32 i = 0; i < 100000 && Stage.TreeCount() < 2; ++i)
        {
            Stage.Frame();
        }
        for (int32 i = 0; i < Parts; ++i)
        {
            Stage.Frame();
        }
        UE_LOG(LogTelperionChecks, Display, TEXT("  DROP with %d parts taken: %s, %d trees in the world"), Parts,
            Tree.IsGrowthBuildRunning() ? TEXT("the cut is being made") : TEXT("it was done"), Stage.TreeCount());
        Stage.Clear();
        Stage.Frame();
    }
    const double From = FPlatformTime::Seconds();
    while (FPlatformTime::Seconds() - From < 3.0)
    {
        Stage.Frame();
    }
    Stage.Check(Stage.TreeCount() == 0, TEXT("trees destroyed while they are cut leave nothing behind"));
}

/** Leaves the editor while an oak is being cut. */
void CheckQuitInACut(FTelperionCheckStage& Stage, double AfterMs)
{
    UTelperionTreeComponent& Tree = *Stage.Plant({ TEXT("oregon-white-oak"), 7, 60 });
    Stage.Frame();
    const double From = FPlatformTime::Seconds();
    Tree.CutTree(FVector(0.0, 0.0, 130.0), FVector::DownVector);
    while (FPlatformTime::Seconds() - From < 0.001 * AfterMs)
    {
        Stage.Frame();
    }
    Stage.Check(Tree.IsGrowthBuildRunning(), FString::Printf(TEXT("the editor quits %.0f ms into a cut, still being made"), AfterMs));
}
