// CutTree and the strikes that go through, on a tree ticked by hand: what stays drawn until the
// halves are ready, that both are what the plane left, and that the piece is a body of the wood's weight.
#include "TelperionCheckStage.h"

#include "Algo/Sort.h"
#include "Components/BoxComponent.h"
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

    /** A point of a limb, and where the wind holds it. The piece of a felled tree has it too. */
    struct FTelperionHeld
    {
        uint32 Limb = 0u;
        float Rest[3] = { 0.0f, -1.0f, 0.0f };
        FVector At = FVector::ZeroVector;

        /** The foot of the limb that starts highest. */
        static FTelperionHeld Crown(const UTelperionTreeComponent& Tree)
        {
            FTelperionHeld Out;
            for (uint32 i = 0u; i < telperion_wind_limb_count(Tree.GetWindSolver()); ++i)
            {
                TelperionLimbInfo Info{};
                if (telperion_wind_limb_info(Tree.GetWindSolver(), i, &Info) == TELPERION_OK && Info.pivot[1] > Out.Rest[1])
                {
                    Out.Limb = i;
                    FMemory::Memcpy(Out.Rest, Info.pivot, sizeof(Info.pivot));
                }
            }
            return Out;
        }

        /** The trunk where a cut through `Point` goes. */
        static FTelperionHeld Trunk(const UTelperionTreeComponent& Tree, const FVector& Point)
        {
            FTelperionHeld Out;
            TelperionCoords::PositionToTelperion(Tree.GetComponentTransform().InverseTransformPosition(Point), Out.Rest);
            return Out;
        }

        /** Where the wind holds it now, in the world. */
        FVector Now(const UTelperionTreeComponent& Tree) const
        {
            return Tree.GetComponentTransform().TransformPosition(Tree.EvaluateDeformedPointLocal(Limb, Rest));
        }

        FVector Unbent(const UTelperionTreeComponent& Tree) const
        {
            return Tree.GetComponentTransform().TransformPosition(TelperionCoords::PositionToUE(Rest));
        }
    };

    /** How a piece stands at the moment it is let go. The engine may move it within that frame. */
    struct FTelperionLetGo
    {
        double Height = 0.0;
        double OffCm = 0.0, FootLeanCm = 0.0, JumpCm = 0.0, LeanCm = 0.0, BentCm = 0.0, Deep = 0.0;
        int32 Touching = 0;
        FTransform Placed;
        double CmPerS = 0.0, DegreesPerS = 0.0;

        void Read(const ATelperionTreeActor& Actor, const UTelperionTreeComponent& Tree, const FTelperionHeld& Foot, const FTelperionHeld& Crown)
        {
            const UTelperionTreeComponent& Piece = *Actor.TreeComponent;
            Height = Actor.GetActorLocation().Z;
            OffCm = FVector::Dist(Foot.Now(Piece), Foot.At);
            FootLeanCm = FVector::Dist(Foot.Unbent(Tree), Foot.At);
            JumpCm = FVector::Dist(Crown.Now(Piece), Crown.At);
            LeanCm = FVector::Dist(Crown.Unbent(Tree), Crown.At);
            BentCm = FVector::Dist(Crown.Now(Piece), Crown.Unbent(Piece));
            Deep = OverlapCm(Actor, Tree, Touching);
            Placed = Piece.GetComponentTransform().GetRelativeTransform(Tree.GetComponentTransform());
            CmPerS = Actor.PhysicsRoot->GetPhysicsLinearVelocity().Size();
            DegreesPerS = Actor.PhysicsRoot->GetPhysicsAngularVelocityInDegrees().Size();
        }

        void Check(FTelperionCheckStage& Stage) const
        {
            Stage.Check(OffCm < 5.0, FString::Printf(
                TEXT("  its foot %.2f cm from where the wind held it, which was %.2f cm from rest"), OffCm, FootLeanCm));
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

        /** The stump and all that fell bare the same wood, at the plane. */
        void SameFace(const UTelperionTreeComponent& Stump, const UTelperionPieceCounter& Fallen, const FVector& Point, const FVector& Normal) const
        {
            const FTransform& Stood = Stump.GetComponentTransform();
            const double Stands = FaceCm2(Stump, Normal);
            double Off = OffPlaneCm(Stump, Stood, Point, Normal), Falls = 0.0;
            for (const ATelperionTreeActor* Fell : Fallen.All())
            {
                Off = FMath::Max(Off, OffPlaneCm(*Fell->TreeComponent, Stood, Point, Normal));
                Falls += FaceCm2(*Fell->TreeComponent, Normal);
            }
            Stage.Check(Off < 3.0 && Stands > 10.0 && FMath::Abs(Stands - Falls) < 0.02 * Stands, FString::Printf(
                TEXT("  the stump bares %.0f cm2 and what fell %.0f, %.1f cm off the plane at most"), Stands, Falls, Off));
        }

        UTelperionTreeComponent& Plant(const FTelperionSpecimen& Specimen, UTelperionPieceCounter& Fallen) const
        {
            UTelperionTreeComponent& Tree = *Stage.Plant(Specimen);
            Fallen.Forget();
            Tree.OnPieceFell.AddDynamic(&Fallen, &UTelperionPieceCounter::Count);
            Tree.OnTwigsFell.AddDynamic(&Fallen, &UTelperionPieceCounter::CountTwigs);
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
            FTelperionHeld Foot = FTelperionHeld::Trunk(Tree, Point), Crown = FTelperionHeld::Crown(Tree);
            Foot.At = Foot.Now(Tree);
            Crown.At = Crown.Now(Tree);
            // The trunk is the heaviest piece. The others only are not to start in the stump.
            FTelperionLetGo LetGo;
            double TrunkKg = 0.0, BesideCm = 0.0;
            Fallen.Look = [&](ATelperionTreeActor& Piece)
            {
                int32 Touching = 0;
                BesideCm = FMath::Max(BesideCm, OverlapCm(Piece, Tree, Touching));
                if (Piece.PhysicsRoot->GetMass() > TrunkKg)
                {
                    TrunkKg = Piece.PhysicsRoot->GetMass();
                    LetGo.Read(Piece, Tree, Foot, Crown);
                }
            };
            while ((Tree.IsGrowthBuildRunning() || Fallen.Pieces.IsEmpty()) && Frames < 10000)
            {
                bStood &= !Tree.IsGrowthBuildRunning() ||
                    (Tree.GetWoodStaticMeshComponent()->GetStaticMesh() == Whole && Fallen.Pieces.IsEmpty() &&
                        Tree.GetLeafInstancesComponent()->GetInstanceCount() == Leaves);
                if (Tree.IsGrowthBuildRunning())
                {
                    Foot.At = Foot.Now(Tree);
                    Crown.At = Crown.Now(Tree);
                }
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
            Algo::SortBy(Fallen.Pieces, [](const ATelperionTreeActor* Fell) { return Fell->PhysicsRoot->GetMass(); }, TGreater<>());
            if (Stage.Check(bAsked && Frames > 0 && bStood && Fallen.Pieces.Num() > 0, FString::Printf(
                    TEXT("%s: the whole tree stands for %d frames, then %d pieces fall in one"), Name, Frames, Fallen.Pieces.Num())))
            {
                LetGo.Check(Stage);
                Stage.Check(BesideCm < 1.0, FString::Printf(TEXT("  every piece starts beside its stump, %.1f cm in it at most"), BesideCm));
                Stage.Check(Fallen.Pieces.Num() == 1 || Fallen.Pieces.Last()->PhysicsRoot->GetMass() > 0.99 * Tree.SmallestPieceKg, FString::Printf(
                    TEXT("  the lightest of them weighs %.2f kg"), Fallen.Pieces.Last()->PhysicsRoot->GetMass()));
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
            Stage.Check(Fallen.Pieces.Num() > 1, TEXT("  the limbs beside the trunk fall on their own"));
            if (Fallen.Pieces.Num() > 0)
            {
                UTelperionTreeComponent& Piece = *Fallen.Pieces[0]->TreeComponent;
                if (Stage.Check(HasCutWood(Tree) && HasCutWood(Piece), TEXT("  both halves show their cut wood")))
                {
                    SameFace(Tree, Fallen, Point, FVector::DownVector);
                }
                const int32 Kept = Tree.GetLeafInstancesComponent()->GetInstanceCount();
                int32 Lost = 0;
                for (const ATelperionTreeActor* Fell : Fallen.All())
                {
                    Lost += Fell->TreeComponent->GetLeafInstancesComponent()->GetInstanceCount();
                }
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
            if (Stage.Check(Fallen.Pieces.Num() > 0 && HasCutWood(Tree) && HasCutWood(*Fallen.Pieces[0]->TreeComponent),
                    TEXT("a turned and stretched tree is cut aslant")))
            {
                SameFace(Tree, Fallen, Point, Normal);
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
            Stage.Check(Blows > 1 && Blow.bFractured && Blow.bTrunkFelled && bWaits && Fallen.Pieces.Num() > 0, FString::Printf(
                TEXT("an axe fells a spruce in %d blows"), Blows));
            Stage.Check(Tree.GetCuts().Num() == 1 && Tree.GetCuts()[0].Tool == ETelperionCutTool::Axe && HasCutWood(Tree), TEXT("  and its mark is on the wood"));
            if (Fallen.Pieces.Num() > 0)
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
            UTelperionTreeComponent& Tree = Plant({ TEXT("oregon-white-oak"), 7, 60 }, Fallen);
            Waits(Tree, Fallen, FVector(0.0, 0.0, 130.0), TEXT("oregon-white-oak 60"));
            Fallen.RemoveFromRoot();
            Stage.Clear();
        }

        /** Ground through the world's origin that never moves, `Up` its normal. */
        AActor& Ground(const UTelperionTreeComponent& Tree, const FVector& Up) const
        {
            AActor& Ground = *Tree.GetWorld()->SpawnActor<AActor>();
            UBoxComponent* Box = NewObject<UBoxComponent>(&Ground);
            Box->SetBoxExtent(FVector(5000.0, 5000.0, 100.0));
            Box->SetCollisionProfileName(TEXT("BlockAll"));
            Ground.SetRootComponent(Box);
            Box->RegisterComponent();
            Ground.SetActorLocationAndRotation(-100.0 * Up, FQuat::FindBetweenNormals(FVector::UpVector, Up));
            return Ground;
        }

        /**
         * Boughs and twigs on flat ground: a bough lies on its length and not on the middle of its body, and of the
         * twigs too light for a body none stays in the air.
         */
        void Lie() const
        {
            UTelperionPieceCounter& Fallen = *NewObject<UTelperionPieceCounter>();
            Fallen.AddToRoot();
            UTelperionTreeComponent& Tree = Plant({ TEXT("silver-birch"), 7, 20 }, Fallen);
            AActor& Flat = Ground(Tree, FVector::UpVector);
            Tree.CutTree(FVector(0.0, 0.0, 350.0), FVector::DownVector);
            FinishBuilds(Tree);
            const bool bBoth = Fallen.Pieces.Num() > 1 && Fallen.Twigs.Num() == 1;
            double LightestKg = UE_BIG_NUMBER;
            for (const ATelperionTreeActor* Piece : Fallen.Pieces)
            {
                LightestKg = FMath::Min<double>(LightestKg, Piece->PhysicsRoot->GetMass());
            }
            const int32 Pieces = Fallen.Pieces.Num();
            if (Stage.Check(bBoth, FString::Printf(TEXT("a birch cut in its crown lets go of %d pieces and of twigs"), Fallen.Pieces.Num())))
            {
                const UTelperionTreeComponent& Twigs = *Fallen.Twigs[0]->TreeComponent;
                for (int32 i = 0; i < 1200; ++i)
                {
                    Stage.Frame();
                }
                const TelperionLimbPose* Poses = nullptr;
                uint32 Count = 0u;
                telperion_wind_limb_poses(Twigs.GetWindSolver(), &Poses, &Count);
                double Highest = 0.0;
                for (uint32 i = 0u; i < Count; ++i)
                {
                    Highest = FMath::Max(Highest, Twigs.GetComponentTransform().TransformPosition(
                        TelperionCoords::PositionToUE(Poses[i].base_world)).Z);
                }
                Stage.Check(Count > 1u && !Twigs.IsComponentTickEnabled() && Highest < 60.0, FString::Printf(
                    TEXT("  all %u twigs lie, the middle of the highest %.0f cm up"), Count, Highest));
                for (const ATelperionTreeActor* Piece : Fallen.Pieces)
                {
                    LiesOnItsLength(*Piece);
                }
            }
            Flat.Destroy();
            Fallen.RemoveFromRoot();
            Stage.Clear();
            if (bBoth)
            {
                Stretched(Pieces, LightestKg, FTransform(FQuat::Identity, FVector::ZeroVector, FVector(1.0, 1.0, 3.0)));
                // Upside down and mirrored back upright.
                Stretched(Pieces, LightestKg, FTransform(FRotator(180.0, 0.0, 0.0), FVector::ZeroVector, FVector(1.0, 1.0, -3.0)));
            }
        }

        /**
         * The same birch cut on a slope as `Stands` stretches it, and as it is on the slope it then has in its own
         * space: what falls is weighed as it stands in the world, and the twigs lie the same but for the stretch.
         */
        void Stretched(int32 Pieces, double LightestKg, const FTransform& Stands) const
        {
            const FVector Up = FVector(0.5, 0.0, 1.0).GetSafeNormal();
            // Its length is how much deeper a depth in the tree's own space is in the world.
            const FVector Own = Stands.InverseTransformVectorNoScale(Up) * Stands.GetScale3D();
            const double Plain = OnSlope(Pieces, LightestKg, FTransform::Identity, Own.GetSafeNormal());
            const double Deep = OnSlope(Pieces, LightestKg, Stands, Up);
            // Both fall by the same steps. Only the rounding of places in the world differs, far below a millimetre.
            Stage.Check(FMath::Abs(Deep - Plain * Own.Size()) < 0.1, FString::Printf(
                TEXT("  %.3f cm in the slope at most, %.3f unstretched, times %.3f"), Deep, Plain, Own.Size()));
        }

        /** Cuts the birch of Lie() where it `Stands`, and returns how deep its twigs lie in the slope at most. */
        double OnSlope(int32 Pieces, double LightestKg, const FTransform& Stands, const FVector& Up) const
        {
            UTelperionPieceCounter& Fallen = *NewObject<UTelperionPieceCounter>();
            Fallen.AddToRoot();
            UTelperionTreeComponent& Tree = Plant({ TEXT("silver-birch"), 7, 20 }, Fallen);
            Tree.GetOwner()->SetActorTransform(Stands);
            const double Heavier = FMath::Abs(Stands.GetDeterminant());
            Tree.SmallestPieceKg = static_cast<float>(Heavier * 0.99 * LightestKg);
            AActor& Slope = Ground(Tree, Up);
            Tree.CutTree(Stands.TransformPosition(FVector(0.0, 0.0, 350.0)), FVector::DownVector);
            FinishBuilds(Tree);
            Stage.Check(Fallen.Pieces.Num() == Pieces, FString::Printf(
                TEXT("a birch %.0f times as heavy lets go of %d pieces of as many times the weight, %d on flat ground"),
                Heavier, Fallen.Pieces.Num(), Pieces));
            double Deep = UE_BIG_NUMBER;
            if (Stage.Check(Fallen.Twigs.Num() == 1, TEXT("  and of twigs")))
            {
                const UTelperionTreeComponent& Twigs = *Fallen.Twigs[0]->TreeComponent;
                for (int32 i = 0; i < 1200; ++i)
                {
                    Stage.Frame();
                }
                Stage.Check(!Twigs.IsComponentTickEnabled(), TEXT("  which come to rest"));
                Deep = DeepestCm(Twigs, Up);
            }
            Slope.Destroy();
            Fallen.RemoveFromRoot();
            Stage.Clear();
            return Deep;
        }

        /** How deep the wood of `Twigs`, as they lie, is at most in the ground through the origin. */
        double DeepestCm(const UTelperionTreeComponent& Twigs, const FVector& Up) const
        {
            const TelperionLimbPose* Poses = nullptr;
            uint32 Count = 0u;
            telperion_wind_limb_poses(Twigs.GetWindSolver(), &Poses, &Count);
            const FStaticMeshVertexBuffers& Wood = FinestWood(Twigs)->VertexBuffers;
            double Deepest = 0.0;
            for (uint32 i = 0u; i < Wood.PositionVertexBuffer.GetNumVertices(); ++i)
            {
                // The limb a vertex sways with, see PackVertex.
                const int32 Limb = FMath::RoundToInt(Wood.StaticMeshVertexBuffer.GetVertexUV(i, 1).Y);
                float Rest[3], Lies[3];
                TelperionCoords::PositionToTelperion(FVector(Wood.PositionVertexBuffer.VertexPosition(i)), Rest);
                if (Limb >= 0 && Limb < static_cast<int32>(Count) &&
                    telperion_wind_deform_point(&Poses[Limb], Rest, Lies, nullptr) == TELPERION_OK)
                {
                    const FVector At = Twigs.GetComponentTransform().TransformPosition(TelperionCoords::PositionToUE(Lies));
                    Deepest = FMath::Max(Deepest, -(At | Up));
                }
            }
            return Deepest;
        }

        /** The capsules that touch the ground stand well apart, and the piece has come to rest. */
        void LiesOnItsLength(const ATelperionTreeActor& Piece) const
        {
            TArray<FVector> Ends, Down;
            for (const UCapsuleComponent* Cap : Piece.TreeComponent->GetLimbCapsules())
            {
                const FVector Half = Cap->GetScaledCapsuleHalfHeight_WithoutHemisphere() * Cap->GetUpVector();
                for (const FVector& End : { Cap->GetComponentLocation() - Half, Cap->GetComponentLocation() + Half })
                {
                    Ends.Add(End);
                    if (End.Z < Cap->GetScaledCapsuleRadius() + 3.0)
                    {
                        Down.Add(End);
                    }
                }
            }
            const auto Across = [](const TArray<FVector>& Points)
            {
                double Out = 0.0;
                for (const FVector& A : Points)
                {
                    for (const FVector& B : Points)
                    {
                        Out = FMath::Max(Out, FVector::Dist(A, B));
                    }
                }
                return Out;
            };
            const double Kg = Piece.PhysicsRoot->GetMass(), CmPerS = Piece.PhysicsRoot->GetPhysicsLinearVelocity().Size();
            UE_LOG(LogTelperionChecks, Display, TEXT("  LIES %.1f kg: %.1f cm/s, ball %.1f cm, touches the ground over %.0f cm of %.0f"),
                Kg, CmPerS, Piece.PhysicsRoot->GetScaledCapsuleRadius(), Across(Down), Across(Ends));
            Stage.Check(Across(Down) > 0.25 * Across(Ends), FString::Printf(TEXT("  a piece of %.1f kg lies on its length"), Kg));
            Stage.Check(CmPerS < 5.0, FString::Printf(TEXT("  and is at rest, at %.1f cm/s"), CmPerS));
        }

        /**
         * A tree grown and cut in one call: nothing is thrown up, gravity alone moves what is let go. The wind has not
         * bent such a tree yet and does so in its first tick, all at once: the stump's colliders jump with it, beside
         * the piece. After a frame of wind between the two they do not, and this would find nothing.
         */
        void AtOnce() const
        {
            for (const double Cm : { 130.0, 670.0 })
            {
                UTelperionPieceCounter& Fallen = *NewObject<UTelperionPieceCounter>();
                Fallen.AddToRoot();
                UTelperionTreeComponent& Tree = Plant({ TEXT("oregon-white-oak"), 37, 60 }, Fallen);
                // Two seconds on its clock: the first tick bends a new tree by the wind of all that time.
                for (int32 i = 0; i < 120; ++i)
                {
                    Stage.Frame();
                }
                Tree.SetPreset(TEXT("oregon-white-oak"));
                Tree.CutTree(FVector(0.0, 0.0, Cm), FVector::DownVector);
                Tree.CommitGrowthBuild(true);
                TArray<FVector> Stood;
                for (const UCapsuleComponent* Cap : Tree.GetLimbCapsules())
                {
                    Stood.Add(Cap->GetComponentLocation());
                }
                Stage.Frame();
                double JumpCm = 0.0;
                for (int32 i = 0; i < FMath::Min(Stood.Num(), Tree.GetLimbCapsules().Num()); ++i)
                {
                    JumpCm = FMath::Max(JumpCm, FVector::Dist(Stood[i], Tree.GetLimbCapsules()[i]->GetComponentLocation()));
                }
                double Up = 0.0, Kg = 0.0;
                int32 When = 0;
                for (int32 i = 1; i <= 30; ++i)
                {
                    if (i > 1)
                    {
                        Stage.Frame();
                    }
                    for (const ATelperionTreeActor* Piece : Fallen.Pieces)
                    {
                        const double Now = Piece->PhysicsRoot->GetPhysicsLinearVelocity().Z;
                        if (Now > Up)
                        {
                            Up = Now;
                            Kg = Piece->PhysicsRoot->GetMass();
                            When = i;
                        }
                    }
                }
                UE_LOG(LogTelperionChecks, Display, TEXT("  AT ONCE at %.1f m: the wind moved a collider of the stump by %.0f cm in the first frame"), 0.01 * Cm, JumpCm);
                Stage.Check(Fallen.Pieces.Num() > 0 && Up < 50.0, FString::Printf(
                    TEXT("oak 37 grown and cut at %.1f m in one call: %d pieces, none faster upward than %.0f cm/s (%.0f kg, frame %d)"),
                    0.01 * Cm, Fallen.Pieces.Num(), Up, Kg, When));
                Fallen.RemoveFromRoot();
                Stage.Clear();
            }
        }

        /** Through the boughs of the demo's oak, for what a dozen pieces cost beside the one of a cut through the trunk. */
        void Boughs() const
        {
            for (const double Cm : { 130.0, 670.0 })
            {
                UTelperionPieceCounter& Fallen = *NewObject<UTelperionPieceCounter>();
                Fallen.AddToRoot();
                UTelperionTreeComponent& Tree = Plant({ TEXT("oregon-white-oak"), 37, 60 }, Fallen);
                Waits(Tree, Fallen, FVector(0.0, 0.0, Cm), Cm < 200.0 ? TEXT("oak 37 at 1.3 m") : TEXT("oak 37 at 6.7 m"));
                Stage.Check((Fallen.Pieces.Num() > 5) == (Cm > 200.0), FString::Printf(TEXT("  %d pieces"), Fallen.Pieces.Num()));
                Fallen.RemoveFromRoot();
                Stage.Clear();
            }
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
    Checks.Boughs();
    Checks.Lie();
    Checks.AtOnce();
}
