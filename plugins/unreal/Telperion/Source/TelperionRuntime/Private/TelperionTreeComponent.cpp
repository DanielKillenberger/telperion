#include "TelperionTreeComponent.h"

#include "Components/CapsuleComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/GameInstance.h"
#include "Engine/OverlapResult.h"
#include "Engine/StaticMesh.h"
#include "Engine/World.h"
#include "Kismet/GameplayStatics.h"
#include "LandscapeHeightfieldCollisionComponent.h"
#include "LandscapeProxy.h"
#include "MeshDescription.h"
#include "ProceduralMeshComponent.h"
#include "StaticMeshAttributes.h"
#include "TelperionCoords.h"
#include "TelperionRuntimeModule.h"
#include "TelperionSubsystem.h"
#include "TelperionTreeActor.h"

UTelperionTreeComponent::UTelperionTreeComponent()
{
    PrimaryComponentTick.bCanEverTick = true;
    PrimaryComponentTick.TickGroup = TG_PostPhysics;
    DetachedPieceClass = ATelperionTreeActor::StaticClass();
}

void UTelperionTreeComponent::BeginPlay()
{
    Super::BeginPlay();

    AActor* Owner = GetOwner();
    if (!Owner)
    {
        return;
    }

    if (!WoodMesh)
    {
        WoodMesh = NewObject<UProceduralMeshComponent>(Owner, TEXT("TelperionWoodMesh"));
        WoodMesh->SetupAttachment(this);
        WoodMesh->RegisterComponent();
        WoodMesh->bUseAsyncCooking = true;
        if (BarkMaterial)
        {
            WoodMesh->SetMaterial(0, BarkMaterial);
        }
    }
    if (!LeafInstances)
    {
        LeafInstances = NewObject<UInstancedStaticMeshComponent>(Owner, TEXT("TelperionLeafInstances"));
        LeafInstances->SetupAttachment(this);
        LeafInstances->RegisterComponent();
        LeafInstances->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    }
    if (!FlowerInstances)
    {
        FlowerInstances = NewObject<UInstancedStaticMeshComponent>(Owner, TEXT("TelperionFlowerInstances"));
        FlowerInstances->SetupAttachment(this);
        FlowerInstances->RegisterComponent();
        FlowerInstances->SetCollisionEnabled(ECollisionEnabled::NoCollision);
    }

    // Detached pieces are initialized directly via InitializeDetachedPiece.
    if (bAutoGenerateOnBeginPlay && !bIsDetachedPiece && !Session.IsValid())
    {
        SetPreset(PresetId);
    }
}

void UTelperionTreeComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
{
    Solver.Reset();
    Mesh.Reset();
    Session.Reset();
    Super::EndPlay(EndPlayReason);
}

bool UTelperionTreeComponent::SetPreset(const FString& NewPresetId)
{
    PresetId = NewPresetId;
    const uint32 ParamCount = telperion_param_count();
    if (ParamCount == 0)
    {
        return false;
    }
    TArray<float> Params;
    Params.SetNumZeroed(static_cast<int32>(ParamCount));
    const FTCHARToUTF8 Utf8(*PresetId);
    if (telperion_preset_params_by_id(Utf8.Get(), Params.GetData(), ParamCount) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("SetPreset('%s') failed: %s"),
            *PresetId, *FTelperionSession::LastError());
        return false;
    }
    return RebuildSessionFromParams(Params, InitialAgeYears);
}

bool UTelperionTreeComponent::BlendPresets(const FString& PresetIdA, const FString& PresetIdB, float Alpha)
{
    const uint32 ParamCount = telperion_param_count();
    TArray<float> ParamsA, ParamsB, Blended;
    ParamsA.SetNumZeroed(static_cast<int32>(ParamCount));
    ParamsB.SetNumZeroed(static_cast<int32>(ParamCount));
    Blended.SetNumZeroed(static_cast<int32>(ParamCount));

    const FTCHARToUTF8 Utf8A(*PresetIdA);
    const FTCHARToUTF8 Utf8B(*PresetIdB);
    if (telperion_preset_params_by_id(Utf8A.Get(), ParamsA.GetData(), ParamCount) != TELPERION_OK ||
        telperion_preset_params_by_id(Utf8B.Get(), ParamsB.GetData(), ParamCount) != TELPERION_OK ||
        telperion_params_blend(ParamsA.GetData(), ParamsB.GetData(), ParamCount,
            FMath::Clamp(Alpha, 0.0f, 1.0f), Blended.GetData()) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("BlendPresets failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    return RebuildSessionFromParams(Blended, InitialAgeYears);
}

bool UTelperionTreeComponent::StepYears(int32 Years)
{
    if (!Session.IsValid() || Years < 0)
    {
        return false;
    }
    uint32 CommittedAge = 0;
    if (telperion_session_step_year(Session.Get(), static_cast<uint32>(Years), &CommittedAge) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Warning, TEXT("StepYears(%d) failed: %s"), Years, *FTelperionSession::LastError());
        return false;
    }
    return RebuildMeshAndSolver();
}

bool UTelperionTreeComponent::SetSeason(float NewSeasonFraction)
{
    SeasonFraction = FMath::Clamp(NewSeasonFraction, 0.05f, 1.0f);
    if (!Session.IsValid())
    {
        return false;
    }
    return RebuildMeshAndSolver();
}

bool UTelperionTreeComponent::RebuildSessionFromParams(const TArray<float>& Params, int32 TargetAge)
{
    CurrentParams = Params;
    const uint32 SafeMaxAge = static_cast<uint32>(FMath::Max(MaxAgeYears, TargetAge));
    TelperionSession* RawSession = nullptr;
    if (telperion_session_create(
            CurrentParams.GetData(),
            static_cast<uint32>(CurrentParams.Num()),
            static_cast<uint32>(Seed),
            SafeMaxAge,
            &RawSession) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("telperion_session_create failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    Session.Reset(RawSession);
    IncludedLimbs.Empty();
    bIsDetachedPiece = false;
    bHasCutPartition = false;

    uint32 CommittedAge = 0;
    if (telperion_session_step_year(Session.Get(), static_cast<uint32>(FMath::Max(TargetAge, 1)), &CommittedAge) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("Initial step_year failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    return RebuildMeshAndSolver(false);
}

bool UTelperionTreeComponent::RebuildMeshAndSolver(bool bPreserveDamage)
{
    if (!Session.IsValid())
    {
        return false;
    }
    const uint32 CommittedAge = telperion_session_age(Session.Get());
    if (CommittedAge == 0)
    {
        return false;
    }
    const TArray<FSavedLimbDamage> SavedDamage = bPreserveDamage ? SnapshotIntactDamage() : TArray<FSavedLimbDamage>();
    const double SeasonAge = static_cast<double>(CommittedAge - 1) + static_cast<double>(FMath::Clamp(SeasonFraction, 0.05f, 1.0f));

    TelperionMesh* RawMesh = nullptr;
    if (telperion_session_build_mesh(Session.Get(), SeasonAge, 0.0f, 1.0f, 0u, &RawMesh) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("telperion_session_build_mesh failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    Mesh.Reset(RawMesh);

    TelperionWindSolver* RawSolver = nullptr;
    if (telperion_wind_create(Mesh.Get(), &RawSolver) != TELPERION_OK)
    {
        UE_LOG(LogTelperion, Error, TEXT("telperion_wind_create failed: %s"), *FTelperionSession::LastError());
        return false;
    }
    Solver.Reset(RawSolver);
    RestoreSavedDamage(SavedDamage);

    PopulateVisualComponentsFromMesh();
    return true;
}

TArray<UTelperionTreeComponent::FSavedLimbDamage> UTelperionTreeComponent::SnapshotIntactDamage() const
{
    TArray<FSavedLimbDamage> Out;
    if (!Solver.IsValid())
    {
        return Out;
    }
    const uint32 Count = telperion_wind_limb_count(Solver.Get());
    for (uint32 i = 0; i < Count; ++i)
    {
        TelperionLimbDamage Dmg{};
        TelperionLimbInfo Info{};
        if (telperion_wind_limb_damage(Solver.Get(), i, &Dmg) == TELPERION_OK &&
            Dmg.cut_depth > 0.0f && Dmg.severed == 0u &&
            telperion_wind_limb_info(Solver.Get(), i, &Info) == TELPERION_OK)
        {
            FSavedLimbDamage Entry;
            Entry.PivotT = FVector(Info.pivot[0], Info.pivot[1], Info.pivot[2]);
            Entry.ChordS = Dmg.cut_chord_s;
            Entry.CutDepthRatio = Dmg.cut_depth;
            const FVector StoredDir(Dmg.notch_dir[0], Dmg.notch_dir[1], Dmg.notch_dir[2]);
            Entry.NotchDirT = StoredDir.IsNearlyZero() ? FVector(0.0, -1.0, 0.0) : StoredDir.GetSafeNormal();
            Out.Add(Entry);
        }
    }
    return Out;
}

void UTelperionTreeComponent::RestoreSavedDamage(const TArray<FSavedLimbDamage>& Saved)
{
    if (!Solver.IsValid() || Saved.Num() == 0)
    {
        return;
    }
    const uint32 Count = telperion_wind_limb_count(Solver.Get());
    for (const FSavedLimbDamage& Entry : Saved)
    {
        uint32 BestLimb = TELPERION_LIMB_NONE;
        float BestDistSq = 0.15f * 0.15f; // match surviving limb within 15 cm of original pivot
        for (uint32 i = 0; i < Count; ++i)
        {
            TelperionLimbInfo Info{};
            if (telperion_wind_limb_info(Solver.Get(), i, &Info) != TELPERION_OK)
            {
                continue;
            }
            const float DistSq = FVector::DistSquared(Entry.PivotT, FVector(Info.pivot[0], Info.pivot[1], Info.pivot[2]));
            if (DistSq < BestDistSq)
            {
                BestDistSq = DistSq;
                BestLimb = i;
            }
        }
        if (BestLimb != TELPERION_LIMB_NONE)
        {
            float RealRadius = 0.0f;
            if (telperion_wind_limb_sample(Solver.Get(), BestLimb, Entry.ChordS, nullptr, nullptr, &RealRadius) == TELPERION_OK &&
                RealRadius > 0.0f)
            {
                const float DirT[3] = {
                    static_cast<float>(Entry.NotchDirT.X),
                    static_cast<float>(Entry.NotchDirT.Y),
                    static_cast<float>(Entry.NotchDirT.Z)
                };
                // Re-apply structural notch depth without injecting a spurious impulse.
                const float RestoredCutMeters = FMath::Min(Entry.CutDepthRatio, 0.99f) * 2.0f * RealRadius;
                telperion_wind_apply_strike(Solver.Get(), BestLimb, Entry.ChordS, DirT, 0.0f, RestoredCutMeters, nullptr);
            }
        }
    }
}

bool UTelperionTreeComponent::PassesCutPartition(uint32 LimbId, const float PosT[3]) const
{
    if (!bHasCutPartition || LimbId != CutPartitionLimbId)
    {
        return true;
    }
    const FVector P(PosT[0], PosT[1], PosT[2]);
    return FVector::DotProduct(P - CutPartitionPointT, CutPartitionNormalT) >= -0.02;
}

void UTelperionTreeComponent::GetActiveWoodLocalBounds(FVector& OutCenterUE, float& OutRadiusCm) const
{
    if (DeformedWoodPositions.Num() == 0)
    {
        OutCenterUE = FVector::ZeroVector;
        OutRadiusCm = 12.0f;
        return;
    }
    FBox Box(ForceInit);
    for (const FVector& P : DeformedWoodPositions)
    {
        Box += P;
    }
    OutCenterUE = Box.GetCenter();
    OutRadiusCm = FMath::Max(static_cast<float>(Box.GetExtent().GetMin()) * 0.25f, 6.0f);
}

void UTelperionTreeComponent::InitializeDetachedPiece(
    FTelperionMesh&& InMesh,
    FTelperionWindSolver&& InSolver,
    const TSet<uint32>& InIncludedLimbs,
    uint32 InCutLimbId,
    float InCutChordS,
    const FVector& CutPointTelperion,
    const FVector& CutNormalTelperion,
    const FVector& InitialImpulseWorld,
    bool bIsFelledTrunk
)
{
    bIsDetachedPiece = true;
    IncludedLimbs = InIncludedLimbs;
    bHasCutPartition = true;
    CutPartitionLimbId = InCutLimbId;
    CutPartitionPointT = CutPointTelperion;
    CutPartitionNormalT = CutNormalTelperion.GetSafeNormal();
    Mesh = MoveTemp(InMesh);
    Solver = MoveTemp(InSolver);

    if (Solver.IsValid() && IncludedLimbs.Num() > 0)
    {
        TArray<uint32> ActiveIds = IncludedLimbs.Array();
        telperion_wind_isolate_limbs(
            Solver.Get(),
            ActiveIds.GetData(),
            static_cast<uint32>(ActiveIds.Num()),
            CutPartitionLimbId,
            InCutChordS);
    }

    PopulateVisualComponentsFromMesh();

    if (ATelperionTreeActor* TreeActor = Cast<ATelperionTreeActor>(GetOwner()))
    {
        FVector LocalCenterUE = FVector::ZeroVector;
        float AnchorRadiusCm = 12.0f;
        GetActiveWoodLocalBounds(LocalCenterUE, AnchorRadiusCm);
        const float MassKg = bIsFelledTrunk ? 350.0f : 35.0f;
        TreeActor->EnableDynamicRigidBody(InitialImpulseWorld, MassKg, LocalCenterUE, AnchorRadiusCm);
    }
}

void UTelperionTreeComponent::PopulateVisualComponentsFromMesh()
{
    if (!Mesh.IsValid() || !WoodMesh)
    {
        return;
    }

    TelperionWoodView Wood{};
    TelperionElementView LeafElem{};
    TelperionElementView OrganElem{};
    TelperionFoliageView Foliage{};
    TelperionColliderView Colliders{};
    if (telperion_mesh_wood(Mesh.Get(), &Wood) != TELPERION_OK ||
        telperion_mesh_leaf_element(Mesh.Get(), &LeafElem) != TELPERION_OK ||
        telperion_mesh_organ_element(Mesh.Get(), &OrganElem) != TELPERION_OK ||
        telperion_mesh_foliage(Mesh.Get(), &Foliage) != TELPERION_OK ||
        telperion_mesh_colliders(Mesh.Get(), &Colliders) != TELPERION_OK)
    {
        return;
    }

    const bool bFilter = IncludedLimbs.Num() > 0;
    TArray<int32> OldToNew;
    OldToNew.Init(-1, static_cast<int32>(Wood.vertex_count));

    RestWoodVertices.Reset();
    DeformedWoodPositions.Reset();
    DeformedWoodNormals.Reset();
    WoodUV0.Reset();
    WoodUV1.Reset();
    WoodColors.Reset();
    WoodTangents.Reset();
    WoodIndices.Reset();

    for (uint32 i = 0; i < Wood.vertex_count; ++i)
    {
        const uint32 Lid = Wood.limb_ids[i];
        if (bFilter && !IncludedLimbs.Contains(Lid))
        {
            continue;
        }
        const float PosT[3] = {
            Wood.positions[i * 3 + 0],
            Wood.positions[i * 3 + 1],
            Wood.positions[i * 3 + 2]
        };
        if (!PassesCutPartition(Lid, PosT))
        {
            continue;
        }
        const int32 NewIdx = RestWoodVertices.Num();
        OldToNew[i] = NewIdx;

        FRestWoodVertex Rv;
        Rv.Pos[0] = PosT[0];
        Rv.Pos[1] = PosT[1];
        Rv.Pos[2] = PosT[2];
        Rv.Normal[0] = Wood.normals[i * 3 + 0];
        Rv.Normal[1] = Wood.normals[i * 3 + 1];
        Rv.Normal[2] = Wood.normals[i * 3 + 2];
        Rv.LimbId = Lid;
        RestWoodVertices.Add(Rv);

        DeformedWoodPositions.Add(TelperionCoords::PositionToUE(Rv.Pos));
        DeformedWoodNormals.Add(TelperionCoords::VectorToUE(Rv.Normal).GetSafeNormal());
        WoodUV0.Add(FVector2D(Wood.uvs[i * 2 + 0], Wood.uvs[i * 2 + 1]));
        WoodUV1.Add(FVector2D(Wood.bark_maturation[i], static_cast<double>(Lid)));
        WoodColors.Add(FLinearColor(
            Wood.colors[i * 4 + 0],
            Wood.colors[i * 4 + 1],
            Wood.colors[i * 4 + 2],
            Wood.colors[i * 4 + 3]));

        const float TanT[3] = {
            Wood.tangents[i * 4 + 0],
            Wood.tangents[i * 4 + 1],
            Wood.tangents[i * 4 + 2]
        };
        const FVector TanUE = TelperionCoords::VectorToUE(TanT).GetSafeNormal();
        const bool bFlipBitangent = Wood.tangents[i * 4 + 3] < 0.0f;
        WoodTangents.Add(FProcMeshTangent(TanUE, bFlipBitangent));
    }

    // Reverse triangle winding (i0, i2, i1) for right-handed -> left-handed conversion.
    for (uint32 t = 0; t + 2 < Wood.index_count; t += 3)
    {
        const int32 A = OldToNew[Wood.indices[t + 0]];
        const int32 B = OldToNew[Wood.indices[t + 1]];
        const int32 C = OldToNew[Wood.indices[t + 2]];
        if (A >= 0 && B >= 0 && C >= 0)
        {
            WoodIndices.Add(A);
            WoodIndices.Add(C);
            WoodIndices.Add(B);
        }
    }

    WoodMesh->ClearAllMeshSections();
    WoodMesh->CreateMeshSection_LinearColor(
        0,
        DeformedWoodPositions,
        WoodIndices,
        DeformedWoodNormals,
        WoodUV0,
        WoodUV1,
        TArray<FVector2D>(),
        TArray<FVector2D>(),
        WoodColors,
        WoodTangents,
        false /* collision handled by TreeColliders capsules */
    );
    if (BarkMaterial)
    {
        WoodMesh->SetMaterial(0, BarkMaterial);
    }

    BuildElementStaticMeshes(LeafElem, OrganElem);

    RestLeaves.Reset();
    RestFlowers.Reset();
    ScratchLeafTransforms.Reset();
    ScratchFlowerTransforms.Reset();

    for (uint32 i = 0; i < Foliage.total_count; ++i)
    {
        const TelperionFoliageInstance& Inst = Foliage.instances[i];
        if (bFilter && !IncludedLimbs.Contains(Inst.limb_id))
        {
            continue;
        }
        const float PivotT[3] = { Inst.transform[12], Inst.transform[13], Inst.transform[14] };
        if (!PassesCutPartition(Inst.limb_id, PivotT))
        {
            continue;
        }
        FRestFoliageItem Item;
        Item.Pivot[0] = PivotT[0];
        Item.Pivot[1] = PivotT[1];
        Item.Pivot[2] = PivotT[2];
        Item.RestUETransform = TelperionCoords::MatrixToUETransform(Inst.transform);
        Item.LimbId = Inst.limb_id;
        Item.bIsFlower = (Inst.organ_flag & TELPERION_ORGAN_FLOWER) != 0;
        if (Item.bIsFlower)
        {
            RestFlowers.Add(Item);
            ScratchFlowerTransforms.Add(Item.RestUETransform);
        }
        else
        {
            RestLeaves.Add(Item);
            ScratchLeafTransforms.Add(Item.RestUETransform);
        }
    }

    if (LeafInstances)
    {
        LeafInstances->ClearInstances();
        if (ScratchLeafTransforms.Num() > 0)
        {
            LeafInstances->AddInstances(ScratchLeafTransforms, false, false);
        }
    }
    if (FlowerInstances)
    {
        FlowerInstances->ClearInstances();
        if (ScratchFlowerTransforms.Num() > 0)
        {
            FlowerInstances->AddInstances(ScratchFlowerTransforms, false, false);
        }
    }

    RebuildLimbCapsules(Colliders);
}

void UTelperionTreeComponent::BuildElementStaticMeshes(
    const TelperionElementView& LeafView,
    const TelperionElementView& OrganView
)
{
    if (LeafInstances)
    {
        UStaticMesh* LeafMesh = LeafStaticMeshOverride
            ? LeafStaticMeshOverride.Get()
            : CreateRuntimeStaticMesh(LeafView, TEXT("TelperionLeafElement"));
        GeneratedLeafMesh = LeafMesh;
        LeafInstances->SetStaticMesh(LeafMesh);
        if (LeafMaterial)
        {
            LeafInstances->SetMaterial(0, LeafMaterial);
        }
    }
    if (FlowerInstances && OrganView.vertex_count > 0)
    {
        UStaticMesh* OrganMesh = FlowerStaticMeshOverride
            ? FlowerStaticMeshOverride.Get()
            : CreateRuntimeStaticMesh(OrganView, TEXT("TelperionFlowerElement"));
        GeneratedFlowerMesh = OrganMesh;
        FlowerInstances->SetStaticMesh(OrganMesh);
        if (FlowerMaterial)
        {
            FlowerInstances->SetMaterial(0, FlowerMaterial);
        }
    }
}

UStaticMesh* UTelperionTreeComponent::CreateRuntimeStaticMesh(
    const TelperionElementView& View,
    const FName& MeshName
)
{
    if (View.vertex_count == 0 || View.index_count < 3)
    {
        return nullptr;
    }
    FMeshDescription Desc;
    FStaticMeshAttributes Attrs(Desc);
    Attrs.Register();

    TVertexAttributesRef<FVector3f> Positions = Attrs.GetVertexPositions();
    TVertexInstanceAttributesRef<FVector3f> Normals = Attrs.GetVertexInstanceNormals();
    TVertexInstanceAttributesRef<FVector2f> UVs = Attrs.GetVertexInstanceUVs();

    TArray<FVertexID> VertexIDs;
    VertexIDs.SetNum(static_cast<int32>(View.vertex_count));
    for (uint32 i = 0; i < View.vertex_count; ++i)
    {
        const FVertexID Vid = Desc.CreateVertex();
        VertexIDs[i] = Vid;
        const FVector P = TelperionCoords::PositionToUE(&View.positions[i * 3]);
        Positions[Vid] = FVector3f(P);
    }

    const FPolygonGroupID GroupId = Desc.CreatePolygonGroup();
    for (uint32 t = 0; t + 2 < View.index_count; t += 3)
    {
        // Reverse winding for left-handed UE5.
        const uint32 Tri[3] = { View.indices[t + 0], View.indices[t + 2], View.indices[t + 1] };
        TArray<FVertexInstanceID> CornerIDs;
        CornerIDs.Reserve(3);
        for (int32 c = 0; c < 3; ++c)
        {
            const uint32 Idx = Tri[c];
            const FVertexInstanceID Vi = Desc.CreateVertexInstance(VertexIDs[Idx]);
            const FVector N = TelperionCoords::VectorToUE(&View.normals[Idx * 3]).GetSafeNormal();
            Normals[Vi] = FVector3f(N);
            UVs.Set(Vi, 0, FVector2f(View.uvs[Idx * 2 + 0], View.uvs[Idx * 2 + 1]));
            CornerIDs.Add(Vi);
        }
        Desc.CreatePolygon(GroupId, CornerIDs);
    }

    UStaticMesh* StaticMesh = NewObject<UStaticMesh>(this, MeshName, RF_Transient);
    UStaticMesh::FBuildMeshDescriptionsParams Params;
    Params.bBuildSimpleCollision = false;
    Params.bFastBuild = true;
    StaticMesh->BuildFromMeshDescriptions({ &Desc }, Params);
    return StaticMesh;
}

void UTelperionTreeComponent::RebuildLimbCapsules(const TelperionColliderView& Colliders)
{
    for (UCapsuleComponent* Cap : LimbCapsules)
    {
        if (Cap)
        {
            Cap->DestroyComponent();
        }
    }
    LimbCapsules.Reset();
    CapsuleRefs.Reset();

    AActor* Owner = GetOwner();
    if (!Owner)
    {
        return;
    }

    const bool bFilter = IncludedLimbs.Num() > 0;
    for (uint32 i = 0; i < Colliders.count; ++i)
    {
        const TelperionCapsule& C = Colliders.capsules[i];
        if (bFilter && !IncludedLimbs.Contains(C.limb_id))
        {
            continue;
        }
        float ClipA[3] = { C.a[0], C.a[1], C.a[2] };
        float ClipB[3] = { C.b[0], C.b[1], C.b[2] };
        if (bHasCutPartition && C.limb_id == CutPartitionLimbId)
        {
            const FVector PA(ClipA[0], ClipA[1], ClipA[2]);
            const FVector PB(ClipB[0], ClipB[1], ClipB[2]);
            const double dA = FVector::DotProduct(PA - CutPartitionPointT, CutPartitionNormalT);
            const double dB = FVector::DotProduct(PB - CutPartitionPointT, CutPartitionNormalT);
            if (dA < 0.0 && dB < 0.0)
            {
                continue;
            }
            if (dA < 0.0 && dB >= 0.0)
            {
                const double t = -dA / FMath::Max(dB - dA, 1e-6);
                const FVector Clipped = FMath::Lerp(PA, PB, t);
                ClipA[0] = static_cast<float>(Clipped.X);
                ClipA[1] = static_cast<float>(Clipped.Y);
                ClipA[2] = static_cast<float>(Clipped.Z);
            }
            else if (dB < 0.0 && dA >= 0.0)
            {
                const double t = -dB / FMath::Max(dA - dB, 1e-6);
                const FVector Clipped = FMath::Lerp(PB, PA, t);
                ClipB[0] = static_cast<float>(Clipped.X);
                ClipB[1] = static_cast<float>(Clipped.Y);
                ClipB[2] = static_cast<float>(Clipped.Z);
            }
            const FVector ClippedDelta(ClipB[0] - ClipA[0], ClipB[1] - ClipA[1], ClipB[2] - ClipA[2]);
            if (ClippedDelta.Size() < 0.01)
            {
                continue;
            }
        }
        FCapsuleRef Ref;
        FMemory::Memcpy(Ref.A, ClipA, sizeof(Ref.A));
        FMemory::Memcpy(Ref.B, ClipB, sizeof(Ref.B));
        Ref.Radius = C.radius;
        Ref.LimbId = C.limb_id;
        CapsuleRefs.Add(Ref);

        const FVector A_UE = TelperionCoords::PositionToUE(ClipA);
        const FVector B_UE = TelperionCoords::PositionToUE(ClipB);
        const FVector Mid = 0.5f * (A_UE + B_UE);
        const FVector Axis = B_UE - A_UE;
        const float SegLen = Axis.Size();
        const float RadiusCm = FMath::Max(C.radius * TelperionCoords::MetersToCm, 1.5f);
        const float HalfHeight = 0.5f * SegLen + RadiusCm;

        UCapsuleComponent* Cap = NewObject<UCapsuleComponent>(Owner);
        Cap->InitCapsuleSize(RadiusCm, HalfHeight);
        Cap->SetRelativeLocation(Mid);
        if (SegLen > KINDA_SMALL_NUMBER)
        {
            Cap->SetRelativeRotation(FQuat::FindBetweenNormals(FVector::UpVector, Axis / SegLen));
        }
        Cap->SetCollisionProfileName(TEXT("BlockAllDynamic"));
        Cap->ComponentTags.Add(FName(*FString::Printf(TEXT("TelperionLimb_%u"), C.limb_id)));
        Cap->SetupAttachment(this);
        Cap->RegisterComponent();
        LimbCapsules.Add(Cap);
    }
}

void UTelperionTreeComponent::TickComponent(
    float DeltaTime,
    ELevelTick TickType,
    FActorComponentTickFunction* ThisTickFunction
)
{
    Super::TickComponent(DeltaTime, TickType, ThisTickFunction);

    if (!Solver.IsValid() || DeltaTime <= KINDA_SMALL_NUMBER)
    {
        return;
    }

    UpdateBodyMotion(DeltaTime);
    if (bEnableActorContacts)
    {
        GatherActorContacts();
    }
    else
    {
        telperion_wind_set_contacts(Solver.Get(), nullptr, 0u);
    }
    if (bEnableTerrainContacts)
    {
        GatherTerrainGroundPlanes();
    }
    else
    {
        telperion_wind_apply_ground_planes(Solver.Get(), nullptr, 0u);
    }

    float WindStrength = 0.25f;
    float WindDirRad = 0.0f;
    float WindGust = 0.45f;
    if (const UWorld* World = GetWorld())
    {
        if (const UGameInstance* GI = World->GetGameInstance())
        {
            if (const UTelperionSubsystem* Sub = GI->GetSubsystem<UTelperionSubsystem>())
            {
                WindStrength = Sub->GlobalWindStrength;
                WindDirRad = FMath::DegreesToRadians(Sub->GlobalWindDirectionDegrees);
                WindGust = Sub->GlobalWindGust;
            }
        }
    }

    SimElapsedSeconds += DeltaTime;
    telperion_wind_step(Solver.Get(), SimElapsedSeconds, WindStrength, WindDirRad, WindGust);
    ApplyLimbPosesToGeometry();
    HandlePendingFractures();
}

void UTelperionTreeComponent::UpdateBodyMotion(float DeltaTime)
{
    const FTransform WorldXform = GetComponentTransform();
    const FVector WorldPos = WorldXform.GetLocation();
    const FQuat WorldQuat = WorldXform.GetRotation().GetNormalized();
    const FQuat WorldToLocal = WorldQuat.Inverse();

    FVector LinearAccelLocalUE = FVector::ZeroVector;
    FVector AngVelLocalUE = FVector::ZeroVector;
    FVector AngAccelLocalUE = FVector::ZeroVector;

    if (bHasPrevMotion && DeltaTime > KINDA_SMALL_NUMBER)
    {
        const FVector WorldVel = (WorldPos - PrevWorldPos) / DeltaTime;
        const FVector WorldAccel = (WorldVel - PrevWorldVel) / DeltaTime;
        LinearAccelLocalUE = WorldToLocal.RotateVector(WorldAccel);

        FQuat DeltaQ = (WorldQuat * PrevWorldQuat.Inverse()).GetNormalized();
        if (DeltaQ.W < 0.0f)
        {
            DeltaQ = -DeltaQ;
        }
        FVector Axis;
        float AngleRad = 0.0f;
        DeltaQ.ToAxisAndAngle(Axis, AngleRad);
        const FVector WorldAngVel = Axis * (AngleRad / DeltaTime);
        AngVelLocalUE = WorldToLocal.RotateVector(WorldAngVel);
        AngAccelLocalUE = (AngVelLocalUE - PrevLocalAngVel) / DeltaTime;

        PrevWorldVel = WorldVel;
        PrevLocalAngVel = AngVelLocalUE;
    }
    else
    {
        PrevWorldVel = FVector::ZeroVector;
        PrevLocalAngVel = FVector::ZeroVector;
        bHasPrevMotion = true;
    }
    PrevWorldPos = WorldPos;
    PrevWorldQuat = WorldQuat;

    TelperionBodyMotion Motion{};
    TelperionCoords::QuatToTelperion(WorldToLocal, Motion.world_to_local_quat);
    TelperionCoords::AccelToTelperion(LinearAccelLocalUE, Motion.linear_accel_local);
    TelperionCoords::AxialToTelperion(AngVelLocalUE, Motion.angular_vel_local);
    TelperionCoords::AxialToTelperion(AngAccelLocalUE, Motion.angular_accel_local);
    telperion_wind_set_body_motion(Solver.Get(), &Motion);
}

void UTelperionTreeComponent::GatherActorContacts()
{
    UWorld* World = GetWorld();
    AActor* Owner = GetOwner();
    if (!World || !Owner || !WoodMesh)
    {
        return;
    }

    const FBoxSphereBounds Bounds = WoodMesh->Bounds;
    if (Bounds.SphereRadius <= KINDA_SMALL_NUMBER)
    {
        return;
    }

    TArray<FOverlapResult> Overlaps;
    FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(TelperionContacts), false, Owner);
    FCollisionObjectQueryParams ObjParams;
    ObjParams.AddObjectTypesToQuery(ECC_Pawn);
    ObjParams.AddObjectTypesToQuery(ECC_PhysicsBody);
    ObjParams.AddObjectTypesToQuery(ECC_WorldDynamic);
    ObjParams.AddObjectTypesToQuery(ECC_WorldStatic);

    TArray<TelperionContact> Contacts;
    if (World->OverlapMultiByObjectType(
            Overlaps,
            Bounds.Origin,
            FQuat::Identity,
            ObjParams,
            FCollisionShape::MakeSphere(Bounds.SphereRadius + 100.0f),
            QueryParams))
    {
        const FTransform WorldToLocal = GetComponentTransform().Inverse();
        for (const FOverlapResult& Res : Overlaps)
        {
            UPrimitiveComponent* Prim = Res.GetComponent();
            if (!Prim || Prim->GetOwner() == Owner)
            {
                continue;
            }
            // Terrain heightfields are handled by GatherTerrainGroundPlanes (exact surface planes).
            if (Cast<ULandscapeHeightfieldCollisionComponent>(Prim) || Cast<ALandscapeProxy>(Prim->GetOwner()))
            {
                continue;
            }
            const FVector LocalPos = WorldToLocal.TransformPosition(Prim->Bounds.Origin);
            const FVector VelWorld = Prim->GetComponentVelocity();
            const FVector DirWorld = VelWorld.SizeSquared() > 1.0f
                ? VelWorld.GetSafeNormal() * FMath::Clamp(VelWorld.Size() * 0.005f, 0.3f, 2.5f)
                : (Bounds.Origin - Prim->Bounds.Origin).GetSafeNormal() * 0.4f;
            const FVector LocalPush = WorldToLocal.TransformVectorNoScale(DirWorld);

            TelperionContact C{};
            TelperionCoords::PositionToTelperion(LocalPos, C.center);
            C.radius = FMath::Max(static_cast<float>(Prim->Bounds.SphereRadius) * TelperionCoords::CmToMeters, 0.15f);
            TelperionCoords::VectorToTelperion(LocalPush, C.push);
            Contacts.Add(C);
        }
    }

    telperion_wind_set_contacts(Solver.Get(), Contacts.GetData(), static_cast<uint32>(Contacts.Num()));
}

void UTelperionTreeComponent::GatherTerrainGroundPlanes()
{
    UWorld* World = GetWorld();
    AActor* Owner = GetOwner();
    if (!World || !Owner || CapsuleRefs.Num() == 0)
    {
        return;
    }

    const FTransform LocalToWorld = GetComponentTransform();
    const FTransform WorldToLocal = LocalToWorld.Inverse();
    FCollisionQueryParams Params(SCENE_QUERY_STAT(TelperionGround), false, Owner);

    TArray<TelperionGroundPlane> Planes;
    // Sample up to 12 representative capsules across the tree for fast Landscape traces.
    const int32 Stride = FMath::Max(1, CapsuleRefs.Num() / 12);
    for (int32 i = 0; i < CapsuleRefs.Num(); i += Stride)
    {
        const FCapsuleRef& Cap = CapsuleRefs[i];
        const FVector TipLocalUE = TelperionCoords::PositionToUE(Cap.B);
        const FVector TipWorld = LocalToWorld.TransformPosition(TipLocalUE);
        const FVector Start = TipWorld + FVector(0.0f, 0.0f, 150.0f);
        const FVector End = TipWorld - FVector(0.0f, 0.0f, 250.0f);

        FHitResult Hit;
        if (World->LineTraceSingleByChannel(Hit, Start, End, ECC_WorldStatic, Params))
        {
            const FVector LocalHitPt = WorldToLocal.TransformPosition(Hit.ImpactPoint);
            const FVector LocalHitNorm = WorldToLocal.TransformVectorNoScale(Hit.ImpactNormal).GetSafeNormal();

            // Deduplicate nearly coplanar hits so terrain forces do not stack redundantly.
            bool bDuplicate = false;
            float PtT[3], NormT[3];
            TelperionCoords::PositionToTelperion(LocalHitPt, PtT);
            TelperionCoords::VectorToTelperion(LocalHitNorm, NormT);
            for (const TelperionGroundPlane& Existing : Planes)
            {
                const float Dot = Existing.normal[0] * NormT[0] + Existing.normal[1] * NormT[1] + Existing.normal[2] * NormT[2];
                const float Dist = FMath::Abs(
                    (PtT[0] - Existing.point[0]) * Existing.normal[0] +
                    (PtT[1] - Existing.point[1]) * Existing.normal[1] +
                    (PtT[2] - Existing.point[2]) * Existing.normal[2]);
                if (Dot > 0.985f && Dist < 0.15f)
                {
                    bDuplicate = true;
                    break;
                }
            }
            if (!bDuplicate)
            {
                TelperionGroundPlane Plane{};
                FMemory::Memcpy(Plane.point, PtT, sizeof(Plane.point));
                FMemory::Memcpy(Plane.normal, NormT, sizeof(Plane.normal));
                Plane.stiffness = TerrainContactStiffness;
                Plane.friction = TerrainContactFriction;
                Planes.Add(Plane);
            }
        }
    }

    telperion_wind_apply_ground_planes(Solver.Get(), Planes.GetData(), static_cast<uint32>(Planes.Num()));
}

void UTelperionTreeComponent::ApplyLimbPosesToGeometry()
{
    const TelperionLimbPose* Poses = nullptr;
    uint32 PoseCount = 0;
    if (telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) != TELPERION_OK || PoseCount == 0)
    {
        return;
    }

    // Update wood vertex positions and normals in place.
    const int32 VCount = RestWoodVertices.Num();
    for (int32 i = 0; i < VCount; ++i)
    {
        const FRestWoodVertex& Rv = RestWoodVertices[i];
        const uint32 Lid = Rv.LimbId < PoseCount ? Rv.LimbId : 0u;
        float OutPos[3], OutQuat[4];
        telperion_wind_deform_point(&Poses[Lid], Rv.Pos, OutPos, OutQuat);
        DeformedWoodPositions[i] = TelperionCoords::PositionToUE(OutPos);
        const FQuat RotUE = TelperionCoords::QuatToUE(OutQuat);
        DeformedWoodNormals[i] = RotUE.RotateVector(TelperionCoords::VectorToUE(Rv.Normal)).GetSafeNormal();
    }

    if (WoodMesh && VCount > 0)
    {
        WoodMesh->UpdateMeshSection_LinearColor(
            0,
            DeformedWoodPositions,
            DeformedWoodNormals,
            WoodUV0,
            WoodUV1,
            TArray<FVector2D>(),
            TArray<FVector2D>(),
            WoodColors,
            WoodTangents
        );
    }

    // Update instanced leaf & flower transforms locked to their deformed limb poses.
    auto UpdateFoliage = [&](const TArray<FRestFoliageItem>& Items, TArray<FTransform>& OutTransforms, UInstancedStaticMeshComponent* Comp)
    {
        if (!Comp || Items.Num() == 0)
        {
            return;
        }
        OutTransforms.SetNumUninitialized(Items.Num());
        for (int32 i = 0; i < Items.Num(); ++i)
        {
            const FRestFoliageItem& Item = Items[i];
            const uint32 Lid = Item.LimbId < PoseCount ? Item.LimbId : 0u;
            float OutPos[3], OutQuat[4];
            telperion_wind_deform_point(&Poses[Lid], Item.Pivot, OutPos, OutQuat);
            const FQuat DeltaRotUE = TelperionCoords::QuatToUE(OutQuat);
            FTransform Xf = Item.RestUETransform;
            Xf.SetLocation(TelperionCoords::PositionToUE(OutPos));
            Xf.SetRotation(DeltaRotUE * Item.RestUETransform.GetRotation());
            OutTransforms[i] = Xf;
        }
        Comp->BatchUpdateInstancesTransforms(0, OutTransforms, false, true, false);
    };

    UpdateFoliage(RestLeaves, ScratchLeafTransforms, LeafInstances);
    UpdateFoliage(RestFlowers, ScratchFlowerTransforms, FlowerInstances);

    // Keep per-limb collision capsules synced with deformed poses every frame.
    const int32 CapCount = FMath::Min(CapsuleRefs.Num(), LimbCapsules.Num());
    for (int32 i = 0; i < CapCount; ++i)
    {
        UCapsuleComponent* Cap = LimbCapsules[i];
        if (!Cap)
        {
            continue;
        }
        const FCapsuleRef& Ref = CapsuleRefs[i];
        const uint32 Lid = Ref.LimbId < PoseCount ? Ref.LimbId : 0u;
        float DefA[3], DefB[3];
        telperion_wind_deform_point(&Poses[Lid], Ref.A, DefA, nullptr);
        telperion_wind_deform_point(&Poses[Lid], Ref.B, DefB, nullptr);
        const FVector A_UE = TelperionCoords::PositionToUE(DefA);
        const FVector B_UE = TelperionCoords::PositionToUE(DefB);
        const FVector Mid = 0.5f * (A_UE + B_UE);
        const FVector Axis = B_UE - A_UE;
        const float SegLen = Axis.Size();
        Cap->SetRelativeLocation(Mid);
        if (SegLen > KINDA_SMALL_NUMBER)
        {
            Cap->SetRelativeRotation(FQuat::FindBetweenNormals(FVector::UpVector, Axis / SegLen));
        }
    }
}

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
    const int32 VCount = FMath::Min(RestWoodVertices.Num(), DeformedWoodPositions.Num());
    if (VCount > 0)
    {
        const FVector QueryUE = TelperionCoords::PositionToUE(QueryPtT);
        float BestVertDistSq = 0.01f * 0.01f; // 0.01 cm (0.1 mm) exact vertex tolerance
        uint32 MatchedLimb = TELPERION_LIMB_NONE;
        for (int32 i = 0; i < VCount; ++i)
        {
            const uint32 Lid = RestWoodVertices[i].LimbId;
            if (IncludedLimbs.Num() > 0 && !IncludedLimbs.Contains(Lid))
            {
                continue;
            }
            const float DistSq = FVector::DistSquared(QueryUE, DeformedWoodPositions[i]);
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
    TArray<uint32> Allowed;
    const uint32* AllowedPtr = nullptr;
    uint32 AllowedCount = 0;
    if (IncludedLimbs.Num() > 0)
    {
        Allowed = IncludedLimbs.Array();
        AllowedPtr = Allowed.GetData();
        AllowedCount = static_cast<uint32>(Allowed.Num());
    }
    return telperion_wind_pick_limb(
               Solver.Get(),
               QueryPtT,
               AllowedPtr,
               AllowedCount,
               &OutLimbId,
               &OutChordS) == TELPERION_OK;
}

FTelperionStrikeOutcome UTelperionTreeComponent::ApplyAxeStrike(
    FVector WorldPoint,
    FVector WorldDir,
    float ImpulseNs,
    float CutWidthMeters
)
{
    FTelperionStrikeOutcome Out;
    if (!Solver.IsValid())
    {
        return Out;
    }

    const FTransform WorldToLocal = GetComponentTransform().Inverse();
    const FVector LocalUEPt = WorldToLocal.TransformPosition(WorldPoint);
    const FVector LocalUEDir = WorldToLocal.TransformVectorNoScale(WorldDir).GetSafeNormal();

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
        UE_LOG(LogTelperion, Warning, TEXT("ApplyAxeStrike failed: %s"), *FTelperionSession::LastError());
        return Out;
    }

    Out.bHit = true;
    Out.LimbId = static_cast<int32>(Res.limb_id);
    Out.CutDepth = Res.cut_depth;
    Out.StiffnessFactor = Res.stiffness_factor;
    Out.bFractured = Res.fractured != 0;

    if (Out.bFractured)
    {
        TelperionLimbInfo Info{};
        if (telperion_wind_limb_info(Solver.Get(), Res.limb_id, &Info) == TELPERION_OK)
        {
            Out.bTrunkFelled = Info.is_trunk != 0;
        }
        if (!HandlePendingFractures())
        {
            Out.bFractured = false;
            Out.bTrunkFelled = false;
        }
    }
    return Out;
}

bool UTelperionTreeComponent::PruneAtPoint(FVector WorldPoint, FVector WorldDir, float RadiusMeters)
{
    const FTelperionStrikeOutcome Res = ApplyAxeStrike(WorldPoint, WorldDir, 30.0f, FMath::Max(RadiusMeters * 2.5f, 0.25f));
    return Res.bHit && Res.bFractured;
}

bool UTelperionTreeComponent::HandlePendingFractures()
{
    if (!Solver.IsValid())
    {
        return false;
    }
    uint32 EventCount = 0;
    uint32 LimbCount = 0;
    if (telperion_wind_take_fractures(
            Solver.Get(), nullptr, 0, &EventCount, nullptr, 0, &LimbCount) != TELPERION_OK ||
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
            SeveredLimbs.GetData(), LimbCount, &LimbCount) != TELPERION_OK)
    {
        return false;
    }

    UWorld* World = GetWorld();
    const FTransform ComponentWorld = GetComponentTransform();

    bool bStandingChanged = false;
    bool bHadUnappliedFracture = false;
    for (const TelperionFractureEvent& Ev : Events)
    {
        TSet<uint32> DetachedSet;
        for (uint32 k = 0; k < Ev.severed_limbs_count; ++k)
        {
            DetachedSet.Add(SeveredLimbs[Ev.severed_limbs_offset + k]);
        }

        // Snapshot pre-cut mesh & solver before applying the botanical cut, then confirm
        // the botanical cut actually severed standing wood before spawning the detached piece.
        FTelperionMesh PieceMesh;
        FTelperionWindSolver PieceSolver;
        if (World && DetachedPieceClass && Session.IsValid())
        {
            const uint32 Age = telperion_session_age(Session.Get());
            const double SeasonAge = static_cast<double>(Age - 1) + static_cast<double>(SeasonFraction);
            TelperionMesh* PieceMeshRaw = nullptr;
            if (telperion_session_build_mesh(Session.Get(), SeasonAge, 0.0f, 1.0f, 0u, &PieceMeshRaw) == TELPERION_OK)
            {
                PieceMesh.Reset(PieceMeshRaw);
                TelperionWindSolver* PieceSolverRaw = nullptr;
                if (telperion_wind_create(PieceMesh.Get(), &PieceSolverRaw) == TELPERION_OK)
                {
                    PieceSolver.Reset(PieceSolverRaw);
                }
            }
        }

        bool bCutSucceeded = false;
        if (Session.IsValid())
        {
            TelperionCutOutcome CutOutcome{};
            if (telperion_session_add_cut(Session.Get(), &Ev.cut_region, &CutOutcome) == TELPERION_OK &&
                CutOutcome.severed > 0u)
            {
                bCutSucceeded = true;
                bStandingChanged = true;
                UE_LOG(LogTelperion, Log,
                    TEXT("Registered botanical %s cut (severed=%u, removed_segments=%u)."),
                    Ev.kind == TELPERION_FRACTURE_TRUNK_FELL ? TEXT("TrunkFell") : TEXT("BranchSever"),
                    CutOutcome.severed, CutOutcome.removed_segments);
            }
            else
            {
                bHadUnappliedFracture = true;
            }
        }

        if (bCutSucceeded && World && DetachedPieceClass && PieceMesh.IsValid() && PieceSolver.IsValid())
        {
            ATelperionTreeActor* DetachedActor = World->SpawnActorDeferred<ATelperionTreeActor>(
                DetachedPieceClass,
                ComponentWorld,
                GetOwner(),
                nullptr,
                ESpawnActorCollisionHandlingMethod::AlwaysSpawn);
            if (DetachedActor && DetachedActor->TreeComponent)
            {
                DetachedActor->TreeComponent->bAutoGenerateOnBeginPlay = false;
                DetachedActor->TreeComponent->BarkMaterial = BarkMaterial;
                DetachedActor->TreeComponent->LeafMaterial = LeafMaterial;
                DetachedActor->TreeComponent->FlowerMaterial = FlowerMaterial;
                UGameplayStatics::FinishSpawningActor(DetachedActor, ComponentWorld);

                const FVector ImpulseDirUE = ComponentWorld.TransformVectorNoScale(
                    TelperionCoords::VectorToUE(Ev.impulse_dir)).GetSafeNormal();
                const bool bTrunkFell = Ev.kind == TELPERION_FRACTURE_TRUNK_FELL;
                const float ThrowStrength = bTrunkFell ? 85000.0f : 12000.0f;
                const FVector CutPtT(Ev.cut_point[0], Ev.cut_point[1], Ev.cut_point[2]);
                const FVector CutNormT(Ev.cut_normal[0], Ev.cut_normal[1], Ev.cut_normal[2]);
                DetachedActor->TreeComponent->InitializeDetachedPiece(
                    MoveTemp(PieceMesh),
                    MoveTemp(PieceSolver),
                    DetachedSet,
                    Ev.limb_id,
                    Ev.chord_s,
                    CutPtT,
                    CutNormT,
                    ImpulseDirUE * ThrowStrength,
                    bTrunkFell
                );
            }
            else if (DetachedActor)
            {
                UGameplayStatics::FinishSpawningActor(DetachedActor, ComponentWorld);
            }
        }
    }

    // Rebuild standing tree after a confirmed cut, or refresh solver state if an unapplied
    // fracture occurred so unchanged standing wood is never permanently locked as severed.
    if ((bStandingChanged || bHadUnappliedFracture) && Session.IsValid())
    {
        RebuildMeshAndSolver(true);
    }
    return bStandingChanged;
}
