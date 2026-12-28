// StepGrowthYearAsync against everything a game can do while it builds, each time
// held to a twin of the same seed that took the same steps one after the other.
#include "TelperionCheckStage.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "HAL/PlatformTime.h"
#include "Materials/MaterialInterface.h"
#include "Misc/CoreMisc.h"
#include "StaticMeshResources.h"
#include "UObject/StrongObjectPtr.h"
#include "TelperionCoords.h"
#include "TelperionDefaultMaterials.h"

namespace
{
    uint32 CrcOf(const UStaticMesh* Mesh, uint32 Crc)
    {
        const FStaticMeshRenderData* Data = Mesh ? Mesh->GetRenderData() : nullptr;
        for (int32 l = 0; Data && l < Data->LODResources.Num(); ++l)
        {
            Crc = FCrc::TypeCrc32(Data->ScreenSize[l].Default, Crc);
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
            Stage.Check(bCut && Tree.IsGrowthBuildRunning() && Stage.TreeCount() == Trees, TEXT("  the old tree stays whole"));
            FinishBuilds(Tree);
            Stage.Check(Stage.TreeCount() > Trees, TEXT("  the year is shown, and the bough falls from it"));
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

        /** Years built before they are shown are the ones StepYears builds, each shown in its turn. */
        void Ahead() const
        {
            constexpr int32 Years = 12, Held = 3;
            // From before the first bloom, so the flowers' own mesh changes on the way.
            FYearChecks Young = *this;
            Young.Specimen.Age = 4;
            UTelperionTreeComponent& Tree = Young.Plant();
            UTelperionTreeComponent& Twin = Young.Plant();
            Tree.GrowthYearsAhead = Held;
            int32 Right = 0, Flowers = 0;
            const UStaticMesh* Worn = nullptr;
            for (int32 Year = 1; Year <= Years; ++Year)
            {
                Twin.StepYears(1);
                BuildAhead(Tree, FMath::Min(Held, Years - Year + 1) - (Year > 1 ? FMath::Min(Held, Years - Year + 2) - 1 : 0));
                const bool bShown = Tree.CommitGrowthBuild(true) && Tree.IsGrowthBuildRunning() == (Year < Years);
                Right += bShown && DrawnCrc(Tree) == DrawnCrc(Twin) && SameCrown(Tree, Twin) ? 1 : 0;
                const UStaticMesh* Now = Tree.GetFlowerInstancesComponent()->GetStaticMesh();
                Flowers += Now != Worn ? 1 : 0;
                Worn = Now;
            }
            Stage.Check(Right == Years && Flowers > 0, FString::Printf(
                TEXT("%d of %d years built ahead are the ones StepYears builds, over %d flower meshes"), Right, Years, Flowers));

            UTelperionTreeComponent& Skipping = Plant();
            Skipping.GrowthYearsAhead = 2;
            BuildAhead(Skipping, 2);
            Stage.Check(!Skipping.StepGrowthYearAsync(1), TEXT("  no more years are built than asked for"));
            UTelperionTreeComponent& Jumping = Plant();
            Skipping.MinWoodRadiusMeters = Jumping.MinWoodRadiusMeters = 0.02f;
            Skipping.CommitGrowthBuild(true);
            Jumping.StepYears(2);
            Same(Skipping, Jumping, TEXT("  drawn another way meanwhile, the newest is built again"));
            Stage.Clear();
            AheadOfNothing();
            AheadOfTheLast();
        }

        /** The first years of a session with nothing on screen yet are shown one by one as well. */
        void AheadOfNothing() const
        {
            constexpr int32 Years = 3;
            auto Empty = [this](UTelperionTreeComponent& Tree)
            {
                Tree.bAutoGenerateOnBeginPlay = false;
                Tree.bEnableIntraYearGrowthTransition = bAnimated;
                Tree.GrowthYearsAhead = Years;
            };
            UTelperionTreeComponent& Tree = *Stage.Plant(Specimen, Empty);
            UTelperionTreeComponent& Twin = *Stage.Plant(Specimen, Empty);
            Tree.InitializeEmptySession(Specimen.Species, Specimen.Seed, 30);
            Twin.InitializeEmptySession(Specimen.Species, Specimen.Seed, 30);
            BuildAhead(Tree, Years);
            int32 Right = 0;
            for (int32 Year = 1; Year <= Years; ++Year)
            {
                Twin.StepYears(1);
                Right += Tree.CommitGrowthBuild(true) && DrawnCrc(Tree) == DrawnCrc(Twin) ? 1 : 0;
            }
            Stage.Check(Right == Years, FString::Printf(TEXT("  %d of %d years built before the first is shown"), Right, Years));
            Stage.Clear();
        }

        /** A year past the session's last fails, and the one before it is not lost with it. */
        void AheadOfTheLast() const
        {
            auto Last = [this](UTelperionTreeComponent& Tree)
            {
                Tree.bEnableIntraYearGrowthTransition = bAnimated;
                Tree.MaxAgeYears = Specimen.Age + 1;
                Tree.GrowthYearsAhead = 2;
            };
            UTelperionTreeComponent& Tree = *Stage.Plant(Specimen, Last);
            UTelperionTreeComponent& Twin = *Stage.Plant(Specimen, Last);
            // The year that fails is asked for as a quick one, the last that stands is not.
            BuildAhead(Tree, 1);
            // The engine ends a run that logged an error as a failed one; this error is expected.
            FSelfRegisteringExec::StaticExec(nullptr, TEXT("log LogTelperion off"), *GLog);
            BuildAhead(Tree, 1, true);
            Tree.MinWoodRadiusMeters = Twin.MinWoodRadiusMeters = 0.02f;
            const bool bShown = Tree.CommitGrowthBuild(true);
            FSelfRegisteringExec::StaticExec(nullptr, TEXT("log LogTelperion log"), *GLog);
            Twin.StepYears(1);
            Same(Tree, Twin, bShown ? TEXT("  past the last year, the last is shown") : TEXT("  past the last year, no year is shown"));
            Stage.Clear();
        }

        /** Starts `Years` more, each as soon as the one before it is built. */
        static void BuildAhead(UTelperionTreeComponent& Tree, int32 Years, bool bFast = false)
        {
            const double Until = FPlatformTime::Seconds() + 60.0;
            while (Years > 0 && FPlatformTime::Seconds() < Until)
            {
                Years -= Tree.StepGrowthYearAsync(1, bFast) ? 1 : 0;
                FPlatformProcess::Sleep(0.001f);
            }
        }

        static bool SameCrown(const UTelperionTreeComponent& Tree, const UTelperionTreeComponent& Twin)
        {
            TelperionCrownSummary A{}, B{};
            return Tree.GetCrownSummary(A) && Twin.GetCrownSummary(B) && FMemory::Memcmp(&A, &B, sizeof(A)) == 0;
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
            TArray<TelperionObstacle> Flat = Beside;
            Flat[0].half_extents[1] = 0.0f;
            Stage.Check(!Tree.SetGrowthObstacles(Flat), TEXT("  one with no height is refused, and the last ones stay"));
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

        /** A flower with a deeper cup is another mesh, though it has as many vertices and the first and last in place. */
        void Retune() const
        {
            UTelperionTreeComponent& Tree = Building(TEXT("the petals are cupped"));
            const FString Before = Tree.GetFamilyJson();
            const TMap<FString, double> Cupped = { { TEXT("/bloom/petalCup"), 0.3 } };
            Stage.Check(Tree.ChangeParameters(Cupped) && Tree.GetFamilyJson() != Before, TEXT("  the tree is replaced"));
            UTelperionTreeComponent& Twin = *Stage.Plant(Specimen, [](UTelperionTreeComponent& Fresh) { Fresh.bAutoGenerateOnBeginPlay = false; });
            Twin.LoadFamilyJson(Tree.GetFamilyJson());
            Same(Tree, Twin, TEXT("  and wears its own flowers"));
            Stage.Clear();
        }

        /** The year is drawn as the component stands when it is shown, not as it stood when the year was started. */
        void Settings() const
        {
            const TStrongObjectPtr<UStaticMesh> Cube(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Cube.Cube")));
            const TStrongObjectPtr<UStaticMesh> Cone(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Cone.Cone")));
            const TPair<const TCHAR*, TFunction<void(UTelperionTreeComponent&)>> Changes[] = {
                { TEXT("coarser far leaves are asked for"), [](UTelperionTreeComponent& T) { T.FoliageLodPixelError = 1.0f; } },
                { TEXT("the merged shadow is turned off"), [](UTelperionTreeComponent& T) { T.bUseMergedFoliageRayTracingProxy = false; } },
                { TEXT("the wood's far levels are turned off"), [](UTelperionTreeComponent& T) { T.bEnableMultiLodWood = false; } },
                { TEXT("the thin wood is left out"), [](UTelperionTreeComponent& T) { T.MinWoodRadiusMeters = 0.02f; } },
                { TEXT("the wood is given fewer sides"), [](UTelperionTreeComponent& T) { T.WoodRadialSegmentsCap = 5; } },
                { TEXT("the glide is switched"), [](UTelperionTreeComponent& T) { T.bEnableIntraYearGrowthTransition = !T.bEnableIntraYearGrowthTransition; } },
                { TEXT("another leaf mesh is given"), [&Cone](UTelperionTreeComponent& T) { T.LeafStaticMeshOverride = Cone.Get(); } },
            };
            for (const auto& Change : Changes)
            {
                auto Wears = [&Cube, this](UTelperionTreeComponent& T)
                {
                    T.LeafStaticMeshOverride = Cube.Get();
                    T.bEnableIntraYearGrowthTransition = bAnimated;
                };
                UTelperionTreeComponent& Tree = *Stage.Plant(Specimen, Wears);
                UTelperionTreeComponent& Twin = *Stage.Plant(Specimen, Wears);
                Tree.StepGrowthYearAsync(1);
                Change.Value(Tree);
                Change.Value(Twin);
                Tree.CommitGrowthBuild(true);
                Twin.StepYears(1);
                Same(Tree, Twin, *FString::Printf(TEXT("%s, and the new year has it"), Change.Key));
                const uint32 Folded = DrawnCrc(Tree);
                Tree.SetGrowthProgress(1.0f);
                Twin.SetGrowthProgress(1.0f);
                Stage.Check(DrawnCrc(Tree) == DrawnCrc(Twin) && (DrawnCrc(Tree) != Folded) == Tree.bEnableIntraYearGrowthTransition,
                    Tree.bEnableIntraYearGrowthTransition ? TEXT("  and it glides in") : TEXT("  and it stands at once"));
                Stage.Clear();
            }
        }

        /** A year started before the game began is not planted over. */
        void BeginPlay() const
        {
            auto Seedling = [this](UTelperionTreeComponent& Tree)
            {
                Tree.bEnableIntraYearGrowthTransition = bAnimated;
                Tree.InitializeEmptySession(Specimen.Species, Specimen.Seed, 30);
            };
            UTelperionTreeComponent& Tree = *Stage.Plant(Specimen, [&](UTelperionTreeComponent& Early)
            {
                Seedling(Early);
                Early.StepGrowthYearAsync(Specimen.Age / 2);
            });
            Stage.Check(Tree.IsGrowthBuildRunning(), TEXT("the game begins, while the first years are built"));
            UTelperionTreeComponent& Twin = *Stage.Plant(Specimen, Seedling);
            Twin.StepYears(Specimen.Age / 2);
            Tree.CommitGrowthBuild(true);
            Same(Tree, Twin, TEXT("  and they are the tree"));
            Stage.Clear();
        }

        /** Bark starts to shed as its stem thickens. The shader brings that in by degree, so the
         *  tree must wear one material with one set of numbers before, during and after. */
        void Shedding() const
        {
            FYearChecks Young = *this;
            Young.Specimen.Age = 1;
            UTelperionTreeComponent& Tree = Young.Plant();
            Stage.Check(Tree.ChangeParameters({ { TEXT("/material/barkShedding"), 0.75 }, { TEXT("/material/peelCurl"), 0.0 } }),
                TEXT("a seedling is given bark that sheds"));
            const UMaterial* Worn = Tree.GetActiveWoodComponent()->GetMaterial(0)->GetMaterial();
            TArray<FLinearColor> Rows;
            for (const TCHAR* Row : FTelperionDefaultMaterials::BarkRows)
            {
                Rows.Add(VectorOf(Tree.GetActiveWoodComponent(), Row));
            }
            constexpr int32 Years = 8;
            int32 Kept = 0;
            for (int32 Year = 0; Year < Years; ++Year)
            {
                Tree.StepYears(1);
                const UPrimitiveComponent* Wood = Tree.GetActiveWoodComponent();
                bool bSame = Wood->GetMaterial(0)->GetMaterial() == Worn;
                for (int32 Row = 0; Row < Rows.Num(); ++Row)
                {
                    bSame &= VectorOf(Wood, FTelperionDefaultMaterials::BarkRows[Row]) == Rows[Row];
                }
                Kept += bSame ? 1 : 0;
            }
            Stage.Check(Kept == Years && Rows[21].A > 0.0f, FString::Printf(
                TEXT("  it wears the same bark material in %d of %d years while the shedding starts"), Kept, Years));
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
        Checks.Ahead();
        Checks.Neighbours();
        Checks.Replace();
        Checks.Retune();
        Checks.Settings();
        Checks.BeginPlay();
        Checks.Shedding();
        Checks.Destroy();
    }
}
