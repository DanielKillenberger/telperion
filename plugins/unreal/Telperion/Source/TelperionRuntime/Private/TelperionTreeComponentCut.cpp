// Cutting the tree: by a plane, by strikes that go through, and what falls off. Both halves
// are made on a worker (TelperionYearBuild.h) and the whole tree stays drawn until they are.
#include "TelperionTreeComponent.h"

#include "Engine/World.h"
#include "Kismet/GameplayStatics.h"
#include "TelperionCoords.h"
#include "TelperionCuts.h"
#include "TelperionRuntimeModule.h"
#include "TelperionTimed.h"
#include "TelperionTreeActor.h"
#include "TelperionTreeDraft.h"
#include "TelperionYearBuild.h"

bool UTelperionTreeComponent::FindNearestLimb(
    const FVector& LocalTelperionPoint,
    uint32& OutLimbId,
    float& OutChordS
) const
{
    if (!Solver.IsValid())
    {
        return false;
    }
    const float QueryPtT[3] = {
        static_cast<float>(LocalTelperionPoint.X),
        static_cast<float>(LocalTelperionPoint.Y),
        static_cast<float>(LocalTelperionPoint.Z)
    };

    // 1. Honor exact deformed wood-vertex provenance only within floating-point
    //    coordinate-conversion tolerance (0.01 cm = 0.1 mm), using the full-profile
    //    picker for all general point queries so buried twig vertices never override.
    const int32 VCount = Drawn.IsValid() ? Drawn->RestWood.Num() : 0;
    if (VCount > 0)
    {
        const bool bHaveCpuCache = bCpuFallbackActive && Drawn->ProceduralWood.Positions.Num() == VCount;
        const TelperionLimbPose* Poses = nullptr;
        uint32 PoseCount = 0u;
        if (!bHaveCpuCache)
        {
            telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount);
        }

        const FVector QueryUE = TelperionCoords::PositionToUE(QueryPtT);
        float BestVertDistSq = 0.01f * 0.01f; // 0.01 cm (0.1 mm) exact vertex tolerance
        uint32 MatchedLimb = TELPERION_LIMB_NONE;
        for (int32 i = 0; i < VCount; ++i)
        {
            const FTelperionWoodVertex& Rv = Drawn->RestWood[i];
            const uint32 Lid = Rv.LimbId;
            FVector VertUE;
            if (bHaveCpuCache)
            {
                VertUE = Drawn->ProceduralWood.Positions[i];
            }
            else if (Poses && PoseCount > 0u)
            {
                const uint32 SafeLid = Lid < PoseCount ? Lid : 0u;
                float OutPos[3];
                telperion_wind_deform_point(&Poses[SafeLid], Rv.Pos, OutPos, nullptr);
                VertUE = TelperionCoords::PositionToUE(OutPos);
            }
            else
            {
                VertUE = TelperionCoords::PositionToUE(Rv.Pos);
            }
            const float DistSq = FVector::DistSquared(QueryUE, VertUE);
            if (DistSq < BestVertDistSq)
            {
                BestVertDistSq = DistSq;
                MatchedLimb = Lid;
            }
        }
        if (MatchedLimb != TELPERION_LIMB_NONE &&
            telperion_wind_pick_limb(Solver.Get(), QueryPtT, &MatchedLimb, 1u, &OutLimbId, &OutChordS) == TELPERION_OK)
        {
            return true;
        }
    }

    // 2. Otherwise project directly onto every deformed segment of the exact retained
    //    curve profiles via telperion_wind_pick_limb (no coarse N-segment approximation).
    return telperion_wind_pick_limb(Solver.Get(), QueryPtT, nullptr, 0u, &OutLimbId, &OutChordS) == TELPERION_OK;
}

FTelperionStrikeOutcome UTelperionTreeComponent::ApplyAxeStrike(
    FVector WorldPoint,
    FVector WorldDir,
    float ImpulseNs,
    float CutWidthMeters
)
{
    return Strike(WorldPoint, WorldDir, ImpulseNs, CutWidthMeters, ETelperionCutTool::Axe);
}

bool UTelperionTreeComponent::PruneAtPoint(FVector WorldPoint, FVector WorldDir, float RadiusMeters)
{
    const float ThroughM = FMath::Max(RadiusMeters * 2.5f, 0.25f);
    return Strike(WorldPoint, WorldDir, 30.0f, ThroughM, ETelperionCutTool::Chainsaw).bFractured;
}

FTelperionStrikeOutcome UTelperionTreeComponent::Strike(
    const FVector& WorldPoint, const FVector& WorldDir, float ImpulseNs, float CutWidthMeters, ETelperionCutTool Tool)
{
    FTelperionStrikeOutcome Out;
    if (!Solver.IsValid())
    {
        return Out;
    }

    const FVector LocalUEPt = GetComponentTransform().InverseTransformPosition(WorldPoint);
    const FVector LocalUEDir = GetComponentTransform().InverseTransformVector(WorldDir).GetSafeNormal();

    float PtT[3], DirT[3];
    TelperionCoords::PositionToTelperion(LocalUEPt, PtT);
    TelperionCoords::VectorToTelperion(LocalUEDir, DirT);

    uint32 LimbId = 0;
    float ChordS = 0.5f;
    if (!FindNearestLimb(FVector(PtT[0], PtT[1], PtT[2]), LimbId, ChordS))
    {
        return Out;
    }

    TelperionStrikeResult Res{};
    if (telperion_wind_apply_strike(
            Solver.Get(), LimbId, ChordS, DirT, ImpulseNs, CutWidthMeters, &Res) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("A strike failed: %s"), *FTelperionSession::LastError());
        return Out;
    }

    Out.bHit = true;
    Out.LimbId = static_cast<int32>(Res.limb_id);
    Out.CutDepth = Res.cut_depth;
    Out.StiffnessFactor = Res.stiffness_factor;
    ActiveContactTimer = FMath::Max(ActiveContactTimer, 2.5f);

    // On a fallen piece a limb may break, but nothing comes off it.
    Out.bFractured = TakeBreaks(Tool) && Res.fractured != 0;
    TelperionLimbInfo Info{};
    Out.bTrunkFelled = Out.bFractured &&
        telperion_wind_limb_info(Solver.Get(), Res.limb_id, &Info) == TELPERION_OK && Info.is_trunk != 0;
    // Without threads the cut is made here and now, and the solver is another after it.
    StartCuts();
    return Out;
}

bool UTelperionTreeComponent::TakeBreaks(ETelperionCutTool Tool)
{
    uint32 EventCount = 0;
    uint32 LimbCount = 0;
    if (!Solver.IsValid() ||
        telperion_wind_take_fractures(Solver.Get(), nullptr, 0, &EventCount, nullptr, 0, &LimbCount) != TELPERION_OK ||
        EventCount == 0)
    {
        return false;
    }
    TArray<TelperionFractureEvent> Events;
    Events.SetNumZeroed(static_cast<int32>(EventCount));
    TArray<uint32> SeveredLimbs;
    SeveredLimbs.SetNumZeroed(static_cast<int32>(LimbCount));
    if (telperion_wind_take_fractures(
            Solver.Get(),
            Events.GetData(), EventCount, &EventCount,
            SeveredLimbs.GetData(), LimbCount, &LimbCount) != TELPERION_OK ||
        (!Session.IsValid() && YearBuilds.IsEmpty()))
    {
        return false;
    }
    for (const TelperionFractureEvent& Event : Events)
    {
        const TSharedPtr<FTelperionCut> Cut = MakeShared<FTelperionCut>();
        Cut->Region = Event.cut_region;
        Cut->Tool = Tool;
        Cut->Break = Event;
        Cut->Age = MeshAge;
        // A push of 85,000 kg cm/s on a trunk of 350 kg, and of 12,000 on a branch of 35.
        const double Speed = Event.kind == TELPERION_FRACTURE_TRUNK_FELL ? 85000.0 / 350.0 : 12000.0 / 35.0;
        Cut->ThrowCmPerS = Speed * TelperionCoords::VectorToUE(Event.impulse_dir).GetSafeNormal();
        WaitingCuts.Add(Cut);
    }
    return true;
}

void UTelperionTreeComponent::BreakAgain(const FTelperionCut& Cut)
{
    const TelperionFractureEvent& Event = Cut.Break.GetValue();
    uint32 Limb = 0u;
    float ChordS = 0.0f, RadiusM = 0.0f;
    if (Solver.IsValid() &&
        telperion_wind_pick_limb(Solver.Get(), Event.cut_point, nullptr, 0u, &Limb, &ChordS) == TELPERION_OK &&
        telperion_wind_limb_sample(Solver.Get(), Limb, ChordS, nullptr, nullptr, &RadiusM) == TELPERION_OK)
    {
        const float ThroughM = 2.5f * FMath::Max(RadiusM, Event.cut_radius);
        telperion_wind_apply_strike(Solver.Get(), Limb, ChordS, Event.impulse_dir, 0.0f, ThroughM, nullptr);
        TakeBreaks(Cut.Tool);
    }
}

bool UTelperionTreeComponent::CutTree(FVector WorldPoint, FVector WorldNormal, ETelperionCutTool Tool)
{
    if (bIsDetachedPiece || !Mesh.IsValid() || (!Session.IsValid() && YearBuilds.IsEmpty()))
    {
        return false;
    }
    // A plane's normal goes the other way through a scale than a direction does.
    const FTransform& ToWorld = GetComponentTransform();
    FTelperionCutRecord Plane;
    Plane.Points.Add(ToWorld.InverseTransformPosition(WorldPoint));
    Plane.Normals.Add(ToWorld.InverseTransformVectorNoScale(WorldNormal) * ToWorld.GetScale3D());
    const TSharedPtr<FTelperionCut> Cut = MakeShared<FTelperionCut>();
    if (!TelperionCuts::RegionOf(Plane, Cut->Region))
    {
        return false;
    }
    Cut->Tool = Tool;
    Cut->Age = MeshAge;
    WaitingCuts.Add(Cut);
    StartCuts();
    return true;
}

bool UTelperionTreeComponent::ApplyCuts(const TArray<FTelperionCutRecord>& Cuts)
{
    // A copy: the rebuild replaces the family it is given.
    const FString Family = CurrentFamily;
    return !Family.IsEmpty() && MeshAge > 0u && RebuildSession(Family, static_cast<int32>(MeshAge), Cuts);
}

void UTelperionTreeComponent::StartCuts()
{
    if (WaitingCuts.IsEmpty() || !YearBuilds.IsEmpty() || !Session.IsValid())
    {
        return;
    }
    const TArray<TSharedPtr<FTelperionCut>> Asked = MoveTemp(WaitingCuts);
    WaitingCuts.Reset();
    for (const TSharedPtr<FTelperionCut>& Cut : Asked)
    {
        if (Cut->Break.IsSet() && Cut->Age != MeshAge)
        {
            // The limb has grown a year since it broke.
            BreakAgain(*Cut);
        }
        else
        {
            WaitingCuts.Add(Cut);
        }
    }
    if (WaitingCuts.IsEmpty())
    {
        return;
    }
    PlaceHeldObstacles(Session);
    FTelperionYearRequest Request = YearRequest(0, false);
    for (const TSharedPtr<FTelperionCut>& Cut : WaitingCuts)
    {
        Request.Cuts.Add(*Cut);
    }
    WaitingCuts.Reset();
    Request.Uncut = Mesh;
    Request.UncutAge = MeshAge;
    LaunchBuild(Session, MoveTemp(Request));
}

void UTelperionTreeComponent::CommitCuts(FTelperionYear& Year)
{
    for (const FTelperionCut& Cut : Year.Cuts)
    {
        CutRecords.Add(TelperionCuts::RecordOf(Cut.Region, Cut.Tool, Cut.Age));
    }
    for (FTelperionPiece& Piece : Year.Pieces)
    {
        DropPiece(MoveTemp(Piece));
    }
}

void UTelperionTreeComponent::DropPiece(FTelperionPiece&& Piece)
{
    const FTelperionTimed Whole(TEXT("piece, all of it"));
    UWorld* World = GetWorld();
    if (!World || !DetachedPieceClass)
    {
        return;
    }
    const FTransform Place = GetComponentTransform();
    ATelperionTreeActor* Actor = World->SpawnActorDeferred<ATelperionTreeActor>(
        DetachedPieceClass, Place, GetOwner(), nullptr, ESpawnActorCollisionHandlingMethod::AlwaysSpawn);
    if (!Actor)
    {
        return;
    }
    UTelperionTreeComponent* Tree = Actor->TreeComponent;
    if (Tree)
    {
        Tree->bAutoGenerateOnBeginPlay = false;
        Tree->bIsDetachedPiece = true;
        Tree->Seed = Seed;
        Tree->BarkMaterial = BarkMaterial;
        Tree->LeafMaterial = LeafMaterial;
        Tree->FlowerMaterial = FlowerMaterial;
        Tree->CutWoodMaterial = CutWoodMaterial;
        Tree->LeafStaticMeshOverride = LeafStaticMeshOverride;
        Tree->FlowerStaticMeshOverride = FlowerStaticMeshOverride;
        Tree->BuiltInIdentityPoseTexture = BuiltInIdentityPoseTexture;
        Tree->BuiltInBarkMaterial = BuiltInBarkMaterial;
        Tree->BuiltInFoliageMaterial = BuiltInFoliageMaterial;
        Tree->BuiltInFoliageRtMaterial = BuiltInFoliageRtMaterial;
        Tree->BuiltInCutWoodMaterial = BuiltInCutWoodMaterial;
        Tree->bUseCpuPoseFallback = bUseCpuPoseFallback;
        Tree->bUseStaticMeshWood = bUseStaticMeshWood;
        Tree->bEnableMultiLodWood = bEnableMultiLodWood;
        Tree->bUseMergedFoliageRayTracingProxy = bUseMergedFoliageRayTracingProxy;
        Tree->bEvaluateWpoInRayTracing = bEvaluateWpoInRayTracing;
        Tree->WindWpoDisableDistanceCm = WindWpoDisableDistanceCm;
        Tree->FoliageLodPixelError = FoliageLodPixelError;
        Tree->MinWoodRadiusMeters = MinWoodRadiusMeters;
        Tree->WoodRadialSegmentsCap = WoodRadialSegmentsCap;
        Tree->SeasonFraction = SeasonFraction;
        Tree->CachedSeasonState = CachedSeasonState;
        Tree->bHasCachedSeasonState = bHasCachedSeasonState;
    }
    UGameplayStatics::FinishSpawningActor(Actor, Place);
    if (Tree)
    {
        Tree->TakePiece(MoveTemp(Piece));
    }
    OnPieceFell.Broadcast(Actor);
}

void UTelperionTreeComponent::TakePiece(FTelperionPiece&& Piece)
{
    Mesh = MoveTemp(Piece.Mesh);
    Solver = MoveTemp(Piece.Solver);
    if (DraftSettings(false).Fits(Piece.Settings))
    {
        CommitDraft(MoveTemp(Piece.Draft), false, false);
    }
    else
    {
        // The tree was set to draw another way while the piece was made.
        RedrawMesh();
    }

    if (ATelperionTreeActor* Actor = Cast<ATelperionTreeActor>(GetOwner()))
    {
        const FTransform& ToWorld = GetComponentTransform();
        const float Centre[3] = {
            static_cast<float>(Piece.Mass.center[0]),
            static_cast<float>(Piece.Mass.center[1]),
            static_cast<float>(Piece.Mass.center[2])
        };
        FVector BoundsCentre = FVector::ZeroVector;
        float AnchorRadiusCm = 12.0f;
        GetActiveWoodLocalBounds(BoundsCentre, AnchorRadiusCm);
        const double MassKg = Piece.Mass.mass_kg * FMath::Abs(ToWorld.GetScale3D().X * ToWorld.GetScale3D().Y * ToWorld.GetScale3D().Z);
        const FTelperionTimed Timed(TEXT("rigid body"));
        Actor->EnableDynamicRigidBody(
            ToWorld.TransformVectorNoScale(Piece.ThrowCmPerS) * MassKg,
            static_cast<float>(MassKg),
            TelperionCoords::PositionToUE(Centre),
            AnchorRadiusCm);
    }
}

void UTelperionTreeComponent::HealSolver()
{
    TelperionWindSolver* Raw = nullptr;
    if (!Mesh.IsValid() || telperion_wind_create(Mesh.Get(), &Raw) != TELPERION_OK)
    {
        return;
    }
    const TArray<FSavedLimbDamage> Damage = SnapshotIntactDamage();
    Solver.Reset(Raw);
    RestoreSavedDamage(Damage);
    ForgetPoses();
}
