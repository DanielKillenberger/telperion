// Bringing a cut's pieces into the scene: one part a frame while the whole tree still stands, far
// below the ground where nothing meets them, then all at once to their place, and a frame later the fall.
#include "TelperionTreeComponent.h"

#include "Components/PrimitiveComponent.h"
#include "Engine/World.h"
#include "HAL/PlatformTime.h"
#include "Kismet/GameplayStatics.h"
#include "TelperionCoords.h"
#include "TelperionRuntimeModule.h"
#include "TelperionTreeActor.h"
#include "TelperionTreeDraft.h"
#include "TelperionYearBuild.h"

namespace
{
    /** Where a piece waits: a tree there is smaller than a pixel, and lights and shades nothing. */
    const FVector Waiting(0.0, 0.0, -1.0e7);
    /** So long a frame goes on bringing in small parts. */
    constexpr double PrepareSeconds = 0.002;
}

ATelperionTreeActor* UTelperionTreeComponent::SpawnPiece()
{
    UWorld* World = GetWorld();
    if (!World || !DetachedPieceClass)
    {
        return nullptr;
    }
    const FTransform Place = GetComponentTransform();
    ATelperionTreeActor* Actor = World->SpawnActorDeferred<ATelperionTreeActor>(
        DetachedPieceClass, Place, GetOwner(), nullptr, ESpawnActorCollisionHandlingMethod::AlwaysSpawn);
    if (!Actor)
    {
        return nullptr;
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
        Tree->SetComponentTickEnabled(false);
        Tree->AddWorldOffset(Waiting, false, nullptr, ETeleportType::TeleportPhysics);
    }
    return Actor;
}

bool UTelperionTreeComponent::PreparePieces()
{
    TArray<FTelperionPiece>& Pieces = YearBuilds[0]->Year.Pieces;
    int64 Largest = 1;
    for (const FTelperionPiece& Piece : Pieces)
    {
        Largest = FMath::Max(Largest, Piece.Size);
    }
    // A frame takes on one part of the largest piece, or as much of smaller ones.
    const double Started = FPlatformTime::Seconds();
    int64 Taken = 0;
    while (Taken < Largest && FPlatformTime::Seconds() - Started < PrepareSeconds)
    {
        if (!PreparePart(Pieces))
        {
            break;
        }
        Taken += Pieces[Falling.Num() - 1].Size;
    }
    return Taken == 0;
}

bool UTelperionTreeComponent::PreparePart(TArray<FTelperionPiece>& Pieces)
{
    if (Falling.Num() > 0)
    {
        const ATelperionTreeActor* Actor = Falling.Last().Get();
        if (Actor && Actor->TreeComponent && Actor->TreeComponent->TakePart(Pieces[Falling.Num() - 1]))
        {
            return true;
        }
    }
    if (Falling.Num() == Pieces.Num())
    {
        return false;
    }
    Falling.Add(SpawnPiece());
    return true;
}

bool UTelperionTreeComponent::TakePart(FTelperionPiece& Piece)
{
    if (PartsTaken == 0)
    {
        Mesh = MoveTemp(Piece.Mesh);
        Solver = MoveTemp(Piece.Solver);
        bTwigs = Piece.Settings.bTwigs;
        if (!DraftSettings(false).Fits(Piece.Settings))
        {
            // The tree was set to draw another way while the piece was made.
            RedrawMesh();
            PartsTaken = INDEX_NONE;
            return true;
        }
    }
    if (PartsTaken == INDEX_NONE || !CommitDraftPart(Piece.Draft, PartsTaken, false, false))
    {
        PartsTaken = INDEX_NONE;
        return false;
    }
    ++PartsTaken;
    return true;
}

void UTelperionTreeComponent::DropPieces(TArray<FTelperionPiece>& Pieces, const FTelperionWindSolver& Whole, bool bNow)
{
    const TArray<TWeakObjectPtr<ATelperionTreeActor>> Prepared = MoveTemp(Falling);
    Falling.Reset();
    for (int32 i = 0; i < Pieces.Num(); ++i)
    {
        ATelperionTreeActor* Actor = Prepared.IsValidIndex(i) ? Prepared[i].Get() : SpawnPiece();
        if (!Actor)
        {
            continue;
        }
        UTelperionTreeComponent* Tree = Actor->TreeComponent;
        if (!Tree)
        {
            OnPieceFell.Broadcast(Actor);
            continue;
        }
        while (Tree->TakePart(Pieces[i]))
        {
        }
        Tree->ComeFrom(this, Pieces[i], Whole, bNow);
    }
}

void UTelperionTreeComponent::ComeFrom(
    UTelperionTreeComponent* Tree, const FTelperionPiece& Piece, const FTelperionWindSolver& Whole, bool bNow)
{
    AddWorldOffset(-Waiting, false, nullptr, ETeleportType::TeleportPhysics);
    // The wind held the tree bent, and the piece with it.
    FTransform Held;
    float Shift[3], Turn[4];
    if (Solver.IsValid() && Whole.IsValid() &&
        telperion_wind_go_on_from(Solver.Get(), Whole.Get(), Shift, Turn) == TELPERION_OK)
    {
        Held = FTransform(TelperionCoords::QuatToUE(Turn), TelperionCoords::PositionToUE(Shift));
        SimElapsedSeconds = Tree->SimElapsedSeconds;
        ForgetPoses();
        // The texture, and also the capsules that are to fall and the wood where the CPU bends it.
        ApplyLimbPosesToGeometry();
    }
    else
    {
        UE_LOG(LogTelperion, Warning, TEXT("A piece starts from rest, not from how the wind held it: %s"), *FTelperionSession::LastError());
    }
    // The tree may have been moved meanwhile.
    GetOwner()->SetActorTransform(Held * Tree->GetComponentTransform(), false, nullptr, ETeleportType::TeleportPhysics);
    // It has not flown here: without this, motion blur would draw it so for one frame.
    TArray<USceneComponent*> Parts;
    GetChildrenComponents(true, Parts);
    for (USceneComponent* Part : Parts)
    {
        if (UPrimitiveComponent* Drawable = Cast<UPrimitiveComponent>(Part))
        {
            Drawable->ResetSceneVelocity();
        }
    }
    CutFrom = Tree;
    FallMassKg = Piece.Mass.mass_kg;
    const float Centre[3] = {
        static_cast<float>(Piece.Mass.center[0]),
        static_cast<float>(Piece.Mass.center[1]),
        static_cast<float>(Piece.Mass.center[2])
    };
    FallCentre = TelperionCoords::PositionToUE(Centre);
    FallCmPerS = Piece.ThrowCmPerS;
    FallFrame = GFrameCounter;
    bToFall = true;
    SetComponentTickEnabled(PrimaryComponentTick.bStartWithTickEnabled);
    // Where no tick will come, as in a world that has not begun play, it falls now.
    if (bNow || !IsComponentTickEnabled() || !PrimaryComponentTick.IsTickFunctionRegistered())
    {
        Fall();
    }
}

void UTelperionTreeComponent::Fall()
{
    bToFall = false;
    ATelperionTreeActor* Actor = Cast<ATelperionTreeActor>(GetOwner());
    if (!Actor)
    {
        return;
    }
    if (bTwigs)
    {
        // No body: the solver lets each fall, and there is one actor for all.
        if (UTelperionTreeComponent* Tree = CutFrom.Get())
        {
            Tree->OnTwigsFell.Broadcast(Actor);
        }
        return;
    }
    const FTransform& ToWorld = GetComponentTransform();
    // The body's own ball stays within the wood round its middle. Where a bend has none there, it is as small as can be.
    float InWoodCm = 0.0f;
    for (const FCapsuleRef& Wood : CapsuleRefs)
    {
        const double OffCm = FMath::PointDistToSegment(
            FallCentre, TelperionCoords::PositionToUE(Wood.A), TelperionCoords::PositionToUE(Wood.B));
        InWoodCm = FMath::Max(InWoodCm, Wood.Radius * TelperionCoords::MetersToCm - static_cast<float>(OffCm));
    }
    const FVector Scale = ToWorld.GetScale3D();
    const double MassKg = FallMassKg * FMath::Abs(Scale.X * Scale.Y * Scale.Z);
    Actor->EnableDynamicRigidBody(
        ToWorld.TransformVectorNoScale(FallCmPerS) * MassKg, static_cast<float>(MassKg), FallCentre, InWoodCm);
    if (UTelperionTreeComponent* Tree = CutFrom.Get())
    {
        Tree->OnPieceFell.Broadcast(Actor);
    }
}
