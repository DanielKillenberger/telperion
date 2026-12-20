#include "TelperionTreeComponent.h"

#include "Components/CapsuleComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/GameInstance.h"
#include "Engine/OverlapResult.h"
#include "Engine/StaticMesh.h"
#include "Engine/Texture2D.h"
#include "Engine/World.h"
#include "Kismet/GameplayStatics.h"
#include "LandscapeHeightfieldCollisionComponent.h"
#include "LandscapeProxy.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "MeshDescription.h"
#include "ProceduralMeshComponent.h"
#include "StaticMeshAttributes.h"
#include "StaticMeshResources.h"
#include "TelperionCoords.h"
#include "TelperionDefaultMaterials.h"
#include "TelperionRuntimeModule.h"
#include "TelperionSubsystem.h"
#include "TelperionTreeActor.h"
#include "TextureResource.h"
#if WITH_EDITOR
#include "UObject/ObjectSaveContext.h"
#endif

namespace
{
    constexpr float MinStructuralCapsuleRadiusMeters = 0.015f; // 1.5 cm
    constexpr int32 MaxLimbCapsules = 64;
    constexpr float CapsulePosEpsilonSqCm = 0.1f * 0.1f; // 1 mm
    constexpr float CapsuleRotEpsilon = 0.001f;
}

UTelperionTreeComponent::UTelperionTreeComponent()
{
    PrimaryComponentTick.bCanEverTick = true;
    PrimaryComponentTick.TickGroup = TG_PostPhysics;
    DetachedPieceClass = ATelperionTreeActor::StaticClass();

    // Hard CDO references ensure UE's cooker automatically packages the default
    // GPU-WPO materials and identity pose texture for UnrealGame Dev & Shipping builds.
    // Use LOAD_Quiet | LOAD_NoWarn so earlier engines (UE 5.4-5.8) do not emit CDO load
    // errors before StartupModule regenerates engine-compatible /Telperion/Materials assets.
    if (HasAnyFlags(RF_ClassDefaultObject))
    {
        BuiltInIdentityPoseTexture = FTelperionDefaultMaterials::LoadPackagedIdentityPoseTexture();
        BuiltInBarkMaterial = FTelperionDefaultMaterials::LoadPackagedDefaultBarkMaterial();
        BuiltInFoliageMaterial = FTelperionDefaultMaterials::LoadPackagedDefaultFoliageMaterial();
    }
    else if (const UTelperionTreeComponent* CDO = GetDefault<UTelperionTreeComponent>())
    {
        BuiltInIdentityPoseTexture = CDO->BuiltInIdentityPoseTexture;
        BuiltInBarkMaterial = CDO->BuiltInBarkMaterial;
        BuiltInFoliageMaterial = CDO->BuiltInFoliageMaterial;
    }
}

UMeshComponent* UTelperionTreeComponent::GetActiveWoodComponent() const
{
    if (bStaticWoodActive)
    {
        return WoodStaticMeshComponent.Get();
    }
    return WoodMesh.Get();
}

void UTelperionTreeComponent::EnsureRenderSubcomponents()
{
    AActor* Owner = GetOwner();
    if (!Owner)
    {
        return;
    }

    if (bUseStaticMeshWood && !bUseCpuPoseFallback)
    {
        if (!WoodStaticMeshComponent)
        {
            WoodStaticMeshComponent = NewObject<UStaticMeshComponent>(Owner, TEXT("TelperionWoodStaticMesh"));
            WoodStaticMeshComponent->SetupAttachment(this);
            WoodStaticMeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision);
            WoodStaticMeshComponent->BoundsScale = 1.35f;
            WoodStaticMeshComponent->CastShadow = true;
            WoodStaticMeshComponent->bCastDynamicShadow = true;
            WoodStaticMeshComponent->bCastStaticShadow = true;
            WoodStaticMeshComponent->bAffectDistanceFieldLighting = true;
            WoodStaticMeshComponent->bEvaluateWorldPositionOffset = true;
            WoodStaticMeshComponent->WorldPositionOffsetDisableDistance = 0;
            WoodStaticMeshComponent->SetEvaluateWorldPositionOffsetInRayTracing(true);
            WoodStaticMeshComponent->RegisterComponent();
        }
    }
    else if (!WoodMesh)
    {
        WoodMesh = NewObject<UProceduralMeshComponent>(Owner, TEXT("TelperionWoodMesh"));
        WoodMesh->SetupAttachment(this);
        WoodMesh->RegisterComponent();
        WoodMesh->bUseAsyncCooking = true;
        WoodMesh->BoundsScale = 1.35f;
        WoodMesh->CastShadow = true;
        WoodMesh->bCastDynamicShadow = true;
        WoodMesh->bCastStaticShadow = true;
        WoodMesh->bAffectDistanceFieldLighting = true;
        WoodMesh->SetCastShadow(true);
        WoodMesh->MarkRenderStateDirty();
    }
    if (!LeafInstances)
    {
        LeafInstances = NewObject<UInstancedStaticMeshComponent>(Owner, TEXT("TelperionLeafInstances"));
        LeafInstances->SetupAttachment(this);
        LeafInstances->RegisterComponent();
        LeafInstances->SetCollisionEnabled(ECollisionEnabled::NoCollision);
        LeafInstances->BoundsScale = 1.35f;
        LeafInstances->CastShadow = true;
        LeafInstances->bCastDynamicShadow = true;
        LeafInstances->bCastStaticShadow = true;
        LeafInstances->bAffectDistanceFieldLighting = true;
        LeafInstances->bEvaluateWorldPositionOffset = true;
        LeafInstances->WorldPositionOffsetDisableDistance = 0;
        LeafInstances->SetEvaluateWorldPositionOffsetInRayTracing(true);
        LeafInstances->SetCastShadow(true);
        LeafInstances->MarkRenderStateDirty();
    }
    if (!FlowerInstances)
    {
        FlowerInstances = NewObject<UInstancedStaticMeshComponent>(Owner, TEXT("TelperionFlowerInstances"));
        FlowerInstances->SetupAttachment(this);
        FlowerInstances->RegisterComponent();
        FlowerInstances->SetCollisionEnabled(ECollisionEnabled::NoCollision);
        FlowerInstances->BoundsScale = 1.35f;
        FlowerInstances->CastShadow = true;
        FlowerInstances->bCastDynamicShadow = true;
        FlowerInstances->bCastStaticShadow = true;
        FlowerInstances->bAffectDistanceFieldLighting = true;
        FlowerInstances->bEvaluateWorldPositionOffset = true;
        FlowerInstances->WorldPositionOffsetDisableDistance = 0;
        FlowerInstances->SetEvaluateWorldPositionOffsetInRayTracing(true);
        FlowerInstances->SetCastShadow(true);
        FlowerInstances->MarkRenderStateDirty();
    }
}

void UTelperionTreeComponent::AssignBuiltInDefaults(
    UTexture2D* InIdentityTex,
    UMaterialInterface* InBarkMat,
    UMaterialInterface* InFoliageMat
)
{
    if (InIdentityTex)
    {
        BuiltInIdentityPoseTexture = InIdentityTex;
    }
    if (InBarkMat)
    {
        BuiltInBarkMaterial = InBarkMat;
    }
    if (InFoliageMat)
    {
        BuiltInFoliageMaterial = InFoliageMat;
    }
}

void UTelperionTreeComponent::BeginPlay()
{
    Super::BeginPlay();

    EnsureRenderSubcomponents();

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

void UTelperionTreeComponent::PostLoad()
{
    Super::PostLoad();
    // Register any cooked default assets carried by a placed/serialized component so
    // later runtime-spawned actors and detached pieces resolve them automatically.
    FTelperionDefaultMaterials::RegisterCookedDefaults(
        BuiltInIdentityPoseTexture.Get(),
        BuiltInBarkMaterial.Get(),
        BuiltInFoliageMaterial.Get());
}

#if WITH_EDITOR
void UTelperionTreeComponent::PreSave(FObjectPreSaveContext SaveContext)
{
    if (SaveContext.IsCooking() &&
        (!BuiltInIdentityPoseTexture || !BuiltInBarkMaterial || !BuiltInFoliageMaterial))
    {
        const bool bSharedReady = FTelperionDefaultMaterials::EnsureEngineCompatiblePluginAssets();
        if (bSharedReady)
        {
            AssignBuiltInDefaults(
                FTelperionDefaultMaterials::GetIdentityPoseTexture(),
                FTelperionDefaultMaterials::GetDefaultBarkMaterial(),
                FTelperionDefaultMaterials::GetDefaultFoliageMaterial());
        }
        // If plugin Content dir was read-only (assets remain missing/transient), fall back to outer-owned cookables.
        if (!bSharedReady ||
            !BuiltInIdentityPoseTexture || BuiltInIdentityPoseTexture->GetOutermost() == GetTransientPackage() ||
            !BuiltInBarkMaterial || BuiltInBarkMaterial->GetOutermost() == GetTransientPackage() ||
            !BuiltInFoliageMaterial || BuiltInFoliageMaterial->GetOutermost() == GetTransientPackage())
        {
            BuiltInIdentityPoseTexture = nullptr;
            BuiltInBarkMaterial = nullptr;
            BuiltInFoliageMaterial = nullptr;
            FTelperionDefaultMaterials::EnsureCookableDefaultsForOuter(
                GetOutermost(),
                BuiltInIdentityPoseTexture,
                BuiltInBarkMaterial,
                BuiltInFoliageMaterial);
        }
    }
    Super::PreSave(SaveContext);
}
#endif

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

    EnsureRenderSubcomponents();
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
    if (bCpuFallbackActive && DeformedWoodPositions.Num() > 0)
    {
        FBox Box(ForceInit);
        for (const FVector& P : DeformedWoodPositions)
        {
            Box += P;
        }
        OutCenterUE = Box.GetCenter();
        OutRadiusCm = FMath::Max(static_cast<float>(Box.GetExtent().GetMin()) * 0.25f, 6.0f);
        return;
    }
    if (!RestWoodBounds.IsValid)
    {
        OutCenterUE = FVector::ZeroVector;
        OutRadiusCm = 12.0f;
        return;
    }
    OutCenterUE = RestWoodBounds.GetCenter();
    OutRadiusCm = FMath::Max(static_cast<float>(RestWoodBounds.GetExtent().GetMin()) * 0.25f, 6.0f);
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

    EnsureRenderSubcomponents();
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

static UStaticMesh* BuildRuntimeMesh(UObject* Outer, FName MeshName, FMeshDescription& Desc, FName SlotName)
{
    UStaticMesh* StaticMesh = NewObject<UStaticMesh>(Outer, MakeUniqueObjectName(Outer, UStaticMesh::StaticClass(), MeshName), RF_Transient);
    StaticMesh->bSupportRayTracing = true;
    FStaticMaterial StaticMat(nullptr, SlotName);
#if WITH_EDITORONLY_DATA
    StaticMat.ImportedMaterialSlotName = SlotName;
#endif
    StaticMesh->GetStaticMaterials().Add(StaticMat);

    UStaticMesh::FBuildMeshDescriptionsParams Params;
    Params.bBuildSimpleCollision = false;
    Params.bFastBuild = true;
    Params.bCommitMeshDescription = false;
    // UV1.y stores the integer pose index. Half precision aliases adjacent limbs above 2048.
    Params.PerLODOverrides.AddDefaulted_GetRef().bUseFullPrecisionUVs = true;
    if (!StaticMesh->BuildFromMeshDescriptions({ &Desc }, Params))
    {
        UE_LOG(LogTelperion, Error, TEXT("Failed building %s"), *MeshName.ToString());
        return nullptr;
    }

    const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
    const int32 SectionMatIdx = (RenderData && RenderData->LODResources.Num() > 0 && RenderData->LODResources[0].Sections.Num() > 0)
        ? RenderData->LODResources[0].Sections[0].MaterialIndex
        : INDEX_NONE;
    if (SectionMatIdx != 0)
    {
        UE_LOG(LogTelperion, Error,
            TEXT("CreateRuntimeStaticMesh('%s') expected LOD0 Section 0 MaterialIndex == 0, got %d (shadows will break)"),
            *MeshName.ToString(), SectionMatIdx);
    }
    return StaticMesh;
}

static UStaticMesh* BuildWoodMesh(
    UObject* Outer, const TArray<FVector>& Positions, const TArray<int32>& Indices,
    const TArray<FVector>& Normals, const TArray<FVector2D>& UV0, const TArray<FVector2D>& UV1,
    const TArray<FVector2D>& UV2, const TArray<FLinearColor>& Colors, const TArray<FProcMeshTangent>& Tangents)
{
    if (Indices.IsEmpty())
    {
        return nullptr;
    }
    FMeshDescription Desc;
    FStaticMeshAttributes Attrs(Desc);
    Attrs.Register();
    auto Pos = Attrs.GetVertexPositions();
    auto Normal = Attrs.GetVertexInstanceNormals();
    auto Tangent = Attrs.GetVertexInstanceTangents();
    auto Sign = Attrs.GetVertexInstanceBinormalSigns();
    auto Color = Attrs.GetVertexInstanceColors();
    auto UV = Attrs.GetVertexInstanceUVs();
    UV.SetNumChannels(3);
    const FName Slot(TEXT("TelperionBark"));
    const FPolygonGroupID Group = Desc.CreatePolygonGroup();
    Attrs.GetPolygonGroupMaterialSlotNames()[Group] = Slot;
    Desc.ReserveNewVertices(Positions.Num());
    Desc.ReserveNewVertexInstances(Positions.Num());
    Desc.ReserveNewTriangles(Indices.Num() / 3);
    // FFI vertices already split at seams. Keep one render vertex per input vertex.
    TArray<FVertexInstanceID> Instances;
    Instances.Reserve(Positions.Num());
    for (int32 i = 0; i < Positions.Num(); ++i)
    {
        const FVertexID V = Desc.CreateVertex();
        Pos[V] = FVector3f(Positions[i]);
        const FVertexInstanceID VI = Desc.CreateVertexInstance(V);
        Instances.Add(VI);
        Normal[VI] = FVector3f(Normals[i]);
        Tangent[VI] = FVector3f(Tangents[i].TangentX);
        Sign[VI] = Tangents[i].bFlipTangentY ? -1.f : 1.f;
        UV.Set(VI, 0, FVector2f(UV0[i]));
        UV.Set(VI, 1, FVector2f(UV1[i]));
        UV.Set(VI, 2, FVector2f(UV2[i]));
        // Fast build encodes sRGB. Preserve procedural section bytes (linear UNorm).
        Color[VI] = FVector4f(FLinearColor::FromSRGBColor(Colors[i].ToFColor(false)));
    }
    for (int32 i = 0; i < Indices.Num(); i += 3)
    {
        const FVertexInstanceID Face[] = { Instances[Indices[i]], Instances[Indices[i+1]], Instances[Indices[i+2]] };
        Desc.CreateTriangle(Group, Face);
    }
    return BuildRuntimeMesh(Outer, TEXT("TelperionWood"), Desc, Slot);
}

void UTelperionTreeComponent::PopulateVisualComponentsFromMesh()
{
    if (!Mesh.IsValid() || (!WoodMesh && !WoodStaticMeshComponent))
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

    TelperionMaterialInfo MatInfo{};
    if (telperion_mesh_material(Mesh.Get(), &MatInfo) == TELPERION_OK)
    {
        const float Ap = FMath::Clamp(MatInfo.autumn_progress, 0.0f, 1.0f);
        CachedLeafColor = FLinearColor(
            FMath::Lerp(MatInfo.leaf_rgb[0], MatInfo.autumn_rgb[0], Ap),
            FMath::Lerp(MatInfo.leaf_rgb[1], MatInfo.autumn_rgb[1], Ap),
            FMath::Lerp(MatInfo.leaf_rgb[2], MatInfo.autumn_rgb[2], Ap),
            1.0f);
        CachedFlowerColor = FLinearColor(
            MatInfo.petal_rgb[0],
            MatInfo.petal_rgb[1],
            MatInfo.petal_rgb[2],
            1.0f);
    }
    TelperionProceduralPbrInfo PbrInfo{};
    if (telperion_mesh_procedural_pbr(Mesh.Get(), &PbrInfo) == TELPERION_OK)
    {
        CachedPbrInfo = PbrInfo;
        bHasCachedPbrInfo = true;
    }

    TelperionWoodAttributesView WoodAttrs{};
    const bool bHasWoodAttrs = (telperion_mesh_wood_attributes(Mesh.Get(), &WoodAttrs) == TELPERION_OK) &&
        WoodAttrs.vertex_count == Wood.vertex_count &&
        WoodAttrs.radii != nullptr &&
        WoodAttrs.sky_visibility != nullptr;

    TelperionFoliageAttributesView FoliageAttrs{};
    const bool bHasFoliageAttrs = (telperion_mesh_foliage_attributes(Mesh.Get(), &FoliageAttrs) == TELPERION_OK) &&
        FoliageAttrs.total_count == Foliage.total_count &&
        FoliageAttrs.sky_visibility != nullptr;

    TelperionUnifiedMaterialParams UnifiedMat{};
    if (telperion_mesh_material_params_v2(Mesh.Get(), &UnifiedMat) == TELPERION_OK)
    {
        if (telperion_mesh_blade_variation(Mesh.Get(), BladeVariation) != TELPERION_OK ||
            telperion_mesh_leaf_back_pubescence(Mesh.Get(), &LeafBackPubescence) != TELPERION_OK)
        {
            UE_LOG(LogTelperion, Error, TEXT("Could not read leaf variation"));
            return;
        }
        if (telperion_mesh_exfoliation(Mesh.Get(), Shedding) != TELPERION_OK)
        {
            UE_LOG(LogTelperion, Error, TEXT("Could not read bark exfoliation"));
            return;
        }
        CachedUnifiedMaterial = UnifiedMat;
        bHasCachedUnifiedMaterial = true;
        const FTelperionAtlasTexturePair BarkAtlases = FTelperionDefaultMaterials::GetOrBakeBarkAtlases(
            Mesh.Get(), CachedUnifiedMaterial.bark_param_hash);
        const FTelperionAtlasTexturePair LeafAtlases = FTelperionDefaultMaterials::GetOrBakeLeafAtlases(
            Mesh.Get(), CachedUnifiedMaterial.leaf_param_hash);
        CachedBarkAtlasA = BarkAtlases.AtlasA;
        CachedBarkAtlasB = BarkAtlases.AtlasB;
        CachedLeafAtlasA = LeafAtlases.AtlasA;
        CachedLeafAtlasB = LeafAtlases.AtlasB;
    }

    const bool bFilter = IncludedLimbs.Num() > 0;
    TArray<int32> OldToNew;
    OldToNew.Init(-1, static_cast<int32>(Wood.vertex_count));

    RestWoodVertices.Reset();
    RestWoodBounds = FBox(ForceInit);
    DeformedWoodPositions.Reset();
    DeformedWoodNormals.Reset();
    WoodUV0.Reset();
    WoodUV1.Reset();
    WoodUV2.Reset();
    WoodColors.Reset();
    WoodTangents.Reset();
    WoodIndices.Reset();

    TArray<FVector> StaticWoodPositions;
    TArray<FVector> StaticWoodNormals;
    TArray<FVector2D> StaticWoodUV0;
    TArray<FVector2D> StaticWoodUV1;
    TArray<FVector2D> StaticWoodUV2;
    TArray<FLinearColor> StaticWoodColors;
    TArray<FProcMeshTangent> StaticWoodTangents;
    TArray<int32> StaticWoodIndices;

    const int32 ReserveVerts = static_cast<int32>(Wood.vertex_count);
    RestWoodVertices.Reserve(ReserveVerts);
    StaticWoodPositions.Reserve(ReserveVerts);
    StaticWoodNormals.Reserve(ReserveVerts);
    StaticWoodUV0.Reserve(ReserveVerts);
    StaticWoodUV1.Reserve(ReserveVerts);
    StaticWoodUV2.Reserve(ReserveVerts);
    StaticWoodColors.Reserve(ReserveVerts);
    StaticWoodTangents.Reserve(ReserveVerts);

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

        const FVector PosUE = TelperionCoords::PositionToUE(Rv.Pos);
        RestWoodBounds += PosUE;
        StaticWoodPositions.Add(PosUE);
        StaticWoodNormals.Add(TelperionCoords::VectorToUE(Rv.Normal).GetSafeNormal());
        StaticWoodUV0.Add(FVector2D(Wood.uvs[i * 2 + 0], Wood.uvs[i * 2 + 1]));
        StaticWoodUV1.Add(FVector2D(Wood.bark_maturation[i], static_cast<double>(Lid)));
        const double RadiusM = bHasWoodAttrs ? static_cast<double>(WoodAttrs.radii[i]) : 0.05;
        const double SkyVis = bHasWoodAttrs ? static_cast<double>(WoodAttrs.sky_visibility[i]) : 1.0;
        StaticWoodUV2.Add(FVector2D(RadiusM, SkyVis));
        StaticWoodColors.Add(FLinearColor(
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
        // Reflection det(M) = -1 negates cross(N_ue, T_ue) relative to Telperion space,
        // so TangentY = cross(N_ue, T_ue) * (bFlipBitangent ? -1 : +1) needs > 0.0f.
        const bool bFlipBitangent = Wood.tangents[i * 4 + 3] > 0.0f;
        StaticWoodTangents.Add(FProcMeshTangent(TanUE, bFlipBitangent));
    }

    // TelperionCoords::PositionToUE has det(M) = -1, which already converts right-handed
    // CCW outward faces into Unreal's left-handed CW front faces (dot((B-A)x(C-A), N) < 0).
    // Preserve (A, B, C) directly without reversing winding.
    StaticWoodIndices.Reserve(static_cast<int32>(Wood.index_count));
    for (uint32 t = 0; t + 2 < Wood.index_count; t += 3)
    {
        const int32 A = OldToNew[Wood.indices[t + 0]];
        const int32 B = OldToNew[Wood.indices[t + 1]];
        const int32 C = OldToNew[Wood.indices[t + 2]];
        if (A >= 0 && B >= 0 && C >= 0)
        {
            StaticWoodIndices.Add(A);
            StaticWoodIndices.Add(B);
            StaticWoodIndices.Add(C);
        }
    }

    bStaticWoodActive = bUseStaticMeshWood && !bUseCpuPoseFallback;
    if (WoodMesh)
    {
        WoodMesh->ClearAllMeshSections();
    }
    if (bStaticWoodActive)
    {
        WoodStaticMeshComponent->SetStaticMesh(BuildWoodMesh(this, StaticWoodPositions, StaticWoodIndices,
            StaticWoodNormals, StaticWoodUV0, StaticWoodUV1, StaticWoodUV2, StaticWoodColors, StaticWoodTangents));
    }
    else
    {
        if (WoodStaticMeshComponent)
        {
            WoodStaticMeshComponent->SetStaticMesh(nullptr);
        }
        WoodMesh->CreateMeshSection_LinearColor(0, StaticWoodPositions, StaticWoodIndices, StaticWoodNormals,
            StaticWoodUV0, StaticWoodUV1, StaticWoodUV2, TArray<FVector2D>(), StaticWoodColors, StaticWoodTangents,
            false /* collision handled by limb capsules */);
    }

    if (bUseCpuPoseFallback)
    {
        DeformedWoodPositions = MoveTemp(StaticWoodPositions);
        DeformedWoodNormals = MoveTemp(StaticWoodNormals);
        WoodUV0 = MoveTemp(StaticWoodUV0);
        WoodUV1 = MoveTemp(StaticWoodUV1);
        WoodUV2 = MoveTemp(StaticWoodUV2);
        WoodColors = MoveTemp(StaticWoodColors);
        WoodTangents = MoveTemp(StaticWoodTangents);
        WoodIndices = MoveTemp(StaticWoodIndices);
    }

    BuildElementStaticMeshes(LeafElem, OrganElem);

    RestLeaves.Reset();
    RestFlowers.Reset();
    ScratchLeafTransforms.Reset();
    ScratchFlowerTransforms.Reset();

    TArray<FTransform> LeafTransforms;
    TArray<FTransform> FlowerTransforms;
    TArray<float> LeafCustomData;
    TArray<float> FlowerCustomData;
    LeafTransforms.Reserve(static_cast<int32>(Foliage.leaf_count));
    LeafCustomData.Reserve(static_cast<int32>(Foliage.leaf_count) * 6);
    FlowerTransforms.Reserve(static_cast<int32>(Foliage.organ_count));
    FlowerCustomData.Reserve(static_cast<int32>(Foliage.organ_count) * 6);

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
        const FTransform RestUETransform = TelperionCoords::MatrixToUETransform(Inst.transform);
        const FVector RestPivotUE = RestUETransform.GetLocation();
        const bool bIsFlower = (Inst.organ_flag & TELPERION_ORGAN_FLOWER) != 0;
        const float InstSkyVis = bHasFoliageAttrs ? FoliageAttrs.sky_visibility[i] : 1.0f;
        const float WitheredFlag = ((Inst.organ_flag & TELPERION_ORGAN_WITHERED_BIT) != 0 && !bIsFlower) ? 1.0f : 0.0f;

        if (bIsFlower)
        {
            FlowerTransforms.Add(RestUETransform);
            FlowerCustomData.Add(static_cast<float>(Inst.limb_id));
            FlowerCustomData.Add(static_cast<float>(RestPivotUE.X));
            FlowerCustomData.Add(static_cast<float>(RestPivotUE.Y));
            FlowerCustomData.Add(static_cast<float>(RestPivotUE.Z));
            FlowerCustomData.Add(InstSkyVis);
            FlowerCustomData.Add(0.0f);
            if (bUseCpuPoseFallback)
            {
                FRestFoliageItem Item;
                Item.Pivot[0] = PivotT[0];
                Item.Pivot[1] = PivotT[1];
                Item.Pivot[2] = PivotT[2];
                Item.RestUETransform = RestUETransform;
                Item.LimbId = Inst.limb_id;
                Item.bIsFlower = true;
                RestFlowers.Add(Item);
            }
        }
        else
        {
            LeafTransforms.Add(RestUETransform);
            LeafCustomData.Add(static_cast<float>(Inst.limb_id));
            LeafCustomData.Add(static_cast<float>(RestPivotUE.X));
            LeafCustomData.Add(static_cast<float>(RestPivotUE.Y));
            LeafCustomData.Add(static_cast<float>(RestPivotUE.Z));
            LeafCustomData.Add(InstSkyVis);
            LeafCustomData.Add(WitheredFlag);
            if (bUseCpuPoseFallback)
            {
                FRestFoliageItem Item;
                Item.Pivot[0] = PivotT[0];
                Item.Pivot[1] = PivotT[1];
                Item.Pivot[2] = PivotT[2];
                Item.RestUETransform = RestUETransform;
                Item.LimbId = Inst.limb_id;
                Item.bIsFlower = false;
                RestLeaves.Add(Item);
            }
        }
    }

    if (LeafInstances)
    {
        LeafInstances->ClearInstances();
        LeafInstances->SetNumCustomDataFloats(6);
        // Zero asks UE for a random seed. Keep rebuilds of a tree reproducible.
        LeafInstances->InstancingRandomSeed = Seed == 0 ? 1 : Seed;
        if (LeafTransforms.Num() > 0)
        {
            LeafInstances->AddInstances(LeafTransforms, false, false);
            LeafInstances->SetCustomData(0, LeafTransforms.Num() - 1, LeafCustomData, true);
        }
    }
    if (FlowerInstances)
    {
        FlowerInstances->ClearInstances();
        FlowerInstances->SetNumCustomDataFloats(6);
        if (FlowerTransforms.Num() > 0)
        {
            FlowerInstances->AddInstances(FlowerTransforms, false, false);
            FlowerInstances->SetCustomData(0, FlowerTransforms.Num() - 1, FlowerCustomData, true);
        }
    }

    bCpuFallbackActive = bUseCpuPoseFallback;
    ContactTickCounter = 0u;
    bActorContactsCleared = false;
    bTerrainPlanesCleared = false;

    RebuildLimbCapsules(Colliders);

    if (Solver.IsValid())
    {
        const TelperionLimbPose* Poses = nullptr;
        uint32 PoseCount = 0u;
        if (telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) == TELPERION_OK && PoseCount > 0u)
        {
            UpdateLimbPoseTexture(Poses, PoseCount);
        }
    }
    RefreshMaterialInstances();
    BindLimbPoseParameters();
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
            : CreateRuntimeStaticMesh(LeafView, TEXT("TelperionLeafElement"), telperion_mesh_leaf_frames(Mesh.Get()));
        GeneratedLeafMesh = LeafMesh;
        LeafInstances->SetStaticMesh(LeafMesh);
        LeafInstances->CastShadow = true;
        LeafInstances->bCastDynamicShadow = true;
        LeafInstances->bCastStaticShadow = true;
        LeafInstances->bAffectDistanceFieldLighting = true;
        LeafInstances->bEvaluateWorldPositionOffset = true;
        LeafInstances->WorldPositionOffsetDisableDistance = 0;
        LeafInstances->SetEvaluateWorldPositionOffsetInRayTracing(true);
        LeafInstances->SetCastShadow(true);
        LeafInstances->MarkRenderStateDirty();
    }
    if (FlowerInstances && OrganView.vertex_count > 0)
    {
        UStaticMesh* OrganMesh = FlowerStaticMeshOverride
            ? FlowerStaticMeshOverride.Get()
            : CreateRuntimeStaticMesh(OrganView, TEXT("TelperionFlowerElement"));
        GeneratedFlowerMesh = OrganMesh;
        FlowerInstances->SetStaticMesh(OrganMesh);
        FlowerInstances->CastShadow = true;
        FlowerInstances->bCastDynamicShadow = true;
        FlowerInstances->bCastStaticShadow = true;
        FlowerInstances->bAffectDistanceFieldLighting = true;
        FlowerInstances->bEvaluateWorldPositionOffset = true;
        FlowerInstances->WorldPositionOffsetDisableDistance = 0;
        FlowerInstances->SetEvaluateWorldPositionOffsetInRayTracing(true);
        FlowerInstances->SetCastShadow(true);
        FlowerInstances->MarkRenderStateDirty();
    }
}

namespace
{
    int32 QueryStaticMeshSection0MaterialIndex(const UInstancedStaticMeshComponent* Comp)
    {
        if (!Comp)
        {
            return INDEX_NONE;
        }
        const UStaticMesh* SM = Comp->GetStaticMesh();
        if (!SM)
        {
            return INDEX_NONE;
        }
        const FStaticMeshRenderData* RD = SM->GetRenderData();
        if (!RD || RD->LODResources.Num() == 0 || RD->LODResources[0].Sections.Num() == 0)
        {
            return INDEX_NONE;
        }
        return RD->LODResources[0].Sections[0].MaterialIndex;
    }
}

int32 UTelperionTreeComponent::GetLeafSectionMaterialIndex() const
{
    return QueryStaticMeshSection0MaterialIndex(LeafInstances.Get());
}

int32 UTelperionTreeComponent::GetFlowerSectionMaterialIndex() const
{
    return QueryStaticMeshSection0MaterialIndex(FlowerInstances.Get());
}

UStaticMesh* UTelperionTreeComponent::CreateRuntimeStaticMesh(
    const TelperionElementView& View,
    const FName& MeshName,
    const float* Frames
)
{
    if (View.vertex_count == 0 || View.index_count < 3)
    {
        return nullptr;
    }

    const int32 VCount = static_cast<int32>(View.vertex_count);
    TArray<FVector3f> PosUE;
    TArray<FVector3f> NormUE;
    TArray<FVector2f> UVUE;
    TArray<FVector3f> Tan1;
    TArray<FVector3f> Tan2;
    PosUE.SetNumUninitialized(VCount);
    NormUE.SetNumUninitialized(VCount);
    UVUE.SetNumUninitialized(VCount);
    Tan1.Init(FVector3f::ZeroVector, VCount);
    Tan2.Init(FVector3f::ZeroVector, VCount);

    for (int32 i = 0; i < VCount; ++i)
    {
        PosUE[i] = FVector3f(TelperionCoords::PositionToUE(&View.positions[i * 3]));
        NormUE[i] = FVector3f(TelperionCoords::VectorToUE(&View.normals[i * 3]).GetSafeNormal());
        UVUE[i] = FVector2f(View.uvs[i * 2 + 0], View.uvs[i * 2 + 1]);
        // A rigid shoot sheath has axial UVs but no sheet frame.
        if (Frames && BladeVariation[0] > 0 && UVUE[i].X > 0 &&
            Frames[4 * i] == 0 && Frames[4 * i + 1] == 0 && Frames[4 * i + 2] == 0 && Frames[4 * i + 3] == 1)
        {
            UVUE[i] = FVector2f::ZeroVector;
        }
    }

    // Compute per-vertex UV tangent basis in UE space so procedural normal maps on
    // leaves and flowers shade accurately on both faces.
    for (uint32 t = 0; t + 2 < View.index_count; t += 3)
    {
        const uint32 I0 = View.indices[t + 0];
        const uint32 I1 = View.indices[t + 1];
        const uint32 I2 = View.indices[t + 2];
        if (I0 >= View.vertex_count || I1 >= View.vertex_count || I2 >= View.vertex_count)
        {
            continue;
        }
        const FVector3f E1 = PosUE[I1] - PosUE[I0];
        const FVector3f E2 = PosUE[I2] - PosUE[I0];
        const float Du1 = UVUE[I1].X - UVUE[I0].X;
        const float Dv1 = UVUE[I1].Y - UVUE[I0].Y;
        const float Du2 = UVUE[I2].X - UVUE[I0].X;
        const float Dv2 = UVUE[I2].Y - UVUE[I0].Y;
        const float Denom = Du1 * Dv2 - Du2 * Dv1;
        if (FMath::Abs(Denom) < 1e-8f)
        {
            continue;
        }
        const float InvDet = 1.0f / Denom;
        const FVector3f SDir = (E1 * Dv2 - E2 * Dv1) * InvDet;
        const FVector3f TDir = (E2 * Du1 - E1 * Du2) * InvDet;
        Tan1[I0] += SDir;
        Tan1[I1] += SDir;
        Tan1[I2] += SDir;
        Tan2[I0] += TDir;
        Tan2[I1] += TDir;
        Tan2[I2] += TDir;
    }

    TArray<FVector3f> TangentsUE;
    TArray<float> BinormalSigns;
    TangentsUE.SetNumUninitialized(VCount);
    BinormalSigns.SetNumUninitialized(VCount);
    for (int32 i = 0; i < VCount; ++i)
    {
        const FVector3f N = NormUE[i].IsNearlyZero() ? FVector3f(0.0f, 0.0f, 1.0f) : NormUE[i].GetSafeNormal();
        FVector3f T = Tan1[i] - N * FVector3f::DotProduct(N, Tan1[i]);
        if (!T.Normalize(1e-6f))
        {
            const FVector3f FallbackAxis = FMath::Abs(N.Z) < 0.9f
                ? FVector3f(0.0f, 0.0f, 1.0f)
                : FVector3f(1.0f, 0.0f, 0.0f);
            T = FVector3f::CrossProduct(FallbackAxis, N).GetSafeNormal();
        }
        const FVector3f CrossNT = FVector3f::CrossProduct(N, T);
        const float Sign = FVector3f::DotProduct(CrossNT, Tan2[i]) < 0.0f ? -1.0f : 1.0f;
        TangentsUE[i] = T;
        BinormalSigns[i] = Sign;
    }

    FMeshDescription Desc;
    FStaticMeshAttributes Attrs(Desc);
    Attrs.Register();

    TVertexAttributesRef<FVector3f> Positions = Attrs.GetVertexPositions();
    TVertexInstanceAttributesRef<FVector3f> Normals = Attrs.GetVertexInstanceNormals();
    TVertexInstanceAttributesRef<FVector3f> Tangents = Attrs.GetVertexInstanceTangents();
    TVertexInstanceAttributesRef<float> BinormalSignAttr = Attrs.GetVertexInstanceBinormalSigns();
    TVertexInstanceAttributesRef<FVector2f> UVs = Attrs.GetVertexInstanceUVs();
    TPolygonGroupAttributesRef<FName> SlotNames = Attrs.GetPolygonGroupMaterialSlotNames();

    TArray<FVertexID> VertexIDs;
    VertexIDs.SetNum(VCount);
    for (int32 i = 0; i < VCount; ++i)
    {
        const FVertexID Vid = Desc.CreateVertex();
        VertexIDs[i] = Vid;
        Positions[Vid] = PosUE[i];
    }

    UVs.SetNumChannels(Frames ? 3 : 1);

    // Register a named material slot on both the FMeshDescription polygon group and
    // UStaticMesh::GetStaticMaterials() BEFORE BuildFromMeshDescriptions so UE 5.9
    // binds Section.MaterialIndex = 0 (without this, MaterialIndex stays -1 and
    // VSM / shadow depth passes skip slot 0 so leaves cast zero shadows!).
    const FName SlotName(TEXT("TelperionOrganSlot0"));
    const FPolygonGroupID GroupId = Desc.CreatePolygonGroup();
    SlotNames[GroupId] = SlotName;

    for (uint32 t = 0; t + 2 < View.index_count; t += 3)
    {
        // TelperionCoords::PositionToUE (det = -1) already converts RH CCW to UE5 LH CW
        // outward front faces (dot((B_ue - A_ue) x (C_ue - A_ue), N_ue) < 0). Keep (0, 1, 2).
        const uint32 Tri[3] = { View.indices[t + 0], View.indices[t + 1], View.indices[t + 2] };
        if (Tri[0] >= View.vertex_count || Tri[1] >= View.vertex_count || Tri[2] >= View.vertex_count)
        {
            continue;
        }
        TArray<FVertexInstanceID> CornerIDs;
        CornerIDs.Reserve(3);
        for (int32 c = 0; c < 3; ++c)
        {
            const int32 Idx = static_cast<int32>(Tri[c]);
            const FVertexInstanceID Vi = Desc.CreateVertexInstance(VertexIDs[Idx]);
            Normals[Vi] = NormUE[Idx];
            Tangents[Vi] = TangentsUE[Idx];
            BinormalSignAttr[Vi] = BinormalSigns[Idx];
            UVs.Set(Vi, 0, UVUE[Idx]);
            if (Frames)
            {
                const float* F = Frames + 4 * Idx;
                UVs.Set(Vi, 1, FVector2f(F[0], F[1]));
                UVs.Set(Vi, 2, FVector2f(F[2], F[3]));
            }
            CornerIDs.Add(Vi);
        }
        Desc.CreatePolygon(GroupId, CornerIDs);
    }

    return BuildRuntimeMesh(this, MeshName, Desc, SlotName);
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

    struct FCapsuleCandidate
    {
        float A[3];
        float B[3];
        float Radius;
        uint32 LimbId;
        uint32 Order;
        uint32 OrigIndex;
    };

    TArray<FCapsuleCandidate> AllValid;
    TArray<FCapsuleCandidate> Structural;
    AllValid.Reserve(static_cast<int32>(Colliders.count));
    Structural.Reserve(FMath::Min(static_cast<int32>(Colliders.count), MaxLimbCapsules));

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
        FCapsuleCandidate Cand;
        FMemory::Memcpy(Cand.A, ClipA, sizeof(Cand.A));
        FMemory::Memcpy(Cand.B, ClipB, sizeof(Cand.B));
        Cand.Radius = C.radius;
        Cand.LimbId = C.limb_id;
        Cand.Order = C.order;
        Cand.OrigIndex = i;
        AllValid.Add(Cand);
        if (C.radius >= MinStructuralCapsuleRadiusMeters || C.order == 0u)
        {
            Structural.Add(Cand);
        }
    }

    // Fall back to unfiltered capsules on young saplings / thin detached twigs so collision is never empty.
    TArray<FCapsuleCandidate>& Chosen = Structural.Num() > 0 ? Structural : AllValid;
    if (Chosen.Num() > MaxLimbCapsules)
    {
        Chosen.Sort([](const FCapsuleCandidate& L, const FCapsuleCandidate& R)
        {
            const bool bLTrunk = L.Order == 0u;
            const bool bRTrunk = R.Order == 0u;
            if (bLTrunk != bRTrunk)
            {
                return bLTrunk;
            }
            if (!FMath::IsNearlyEqual(L.Radius, R.Radius, 1e-5f))
            {
                return L.Radius > R.Radius;
            }
            return L.OrigIndex < R.OrigIndex;
        });
        Chosen.SetNum(MaxLimbCapsules);
    }

    CapsuleRefs.Reserve(Chosen.Num());
    LimbCapsules.Reserve(Chosen.Num());
    for (const FCapsuleCandidate& Cand : Chosen)
    {
        const FVector A_UE = TelperionCoords::PositionToUE(Cand.A);
        const FVector B_UE = TelperionCoords::PositionToUE(Cand.B);
        const FVector Mid = 0.5f * (A_UE + B_UE);
        const FVector Axis = B_UE - A_UE;
        const float SegLen = Axis.Size();
        const float RadiusCm = FMath::Max(Cand.Radius * TelperionCoords::MetersToCm, 1.5f);
        const float HalfHeight = 0.5f * SegLen + RadiusCm;
        const FQuat Rot = SegLen > KINDA_SMALL_NUMBER
            ? FQuat::FindBetweenNormals(FVector::UpVector, Axis / SegLen)
            : FQuat::Identity;

        FCapsuleRef Ref;
        FMemory::Memcpy(Ref.A, Cand.A, sizeof(Ref.A));
        FMemory::Memcpy(Ref.B, Cand.B, sizeof(Ref.B));
        Ref.Radius = Cand.Radius;
        Ref.LimbId = Cand.LimbId;
        Ref.LastLocUE = Mid;
        Ref.LastRotUE = Rot;
        CapsuleRefs.Add(Ref);

        UCapsuleComponent* Cap = NewObject<UCapsuleComponent>(Owner);
        Cap->InitCapsuleSize(RadiusCm, HalfHeight);
        Cap->SetRelativeLocationAndRotation(Mid, Rot);
        Cap->SetCollisionProfileName(TEXT("BlockAllDynamic"));
        Cap->ComponentTags.Add(FName(*FString::Printf(TEXT("TelperionLimb_%u"), Cand.LimbId)));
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

    const ATelperionTreeActor* TreeActor = Cast<ATelperionTreeActor>(GetOwner());
    const bool bIsDynamic = bIsDetachedPiece || (TreeActor && TreeActor->IsDynamicRigidBody());
    const bool bHighRateContacts = bIsDynamic || ActiveContactTimer > 0.0f;
    ActiveContactTimer = FMath::Max(0.0f, ActiveContactTimer - DeltaTime);
    ++ContactTickCounter;

    if (bEnableActorContacts)
    {
        bActorContactsCleared = false;
        if (bHighRateContacts || (ContactTickCounter % 4u) == 1u)
        {
            GatherActorContacts();
        }
    }
    else if (!bActorContactsCleared)
    {
        telperion_wind_set_contacts(Solver.Get(), nullptr, 0u);
        bActorContactsCleared = true;
    }

    if (bEnableTerrainContacts)
    {
        bTerrainPlanesCleared = false;
        if (bHighRateContacts || (ContactTickCounter % 4u) == 2u)
        {
            GatherTerrainGroundPlanes();
        }
    }
    else if (!bTerrainPlanesCleared)
    {
        telperion_wind_apply_ground_planes(Solver.Get(), nullptr, 0u);
        bTerrainPlanesCleared = true;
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
    if (!World || !Owner || !GetActiveWoodComponent())
    {
        return;
    }

    const FBoxSphereBounds Bounds = GetActiveWoodComponent()->Bounds;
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

    if (Contacts.Num() > 0)
    {
        ActiveContactTimer = FMath::Max(ActiveContactTimer, 0.5f);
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

void UTelperionTreeComponent::EnsureLimbPoseTexture(uint32 PoseCount)
{
    constexpr int32 Rows = FTelperionDefaultMaterials::PoseTextureRows;
    const int32 DesiredWidth = static_cast<int32>(FMath::RoundUpToPowerOfTwo(FMath::Max(PoseCount, 1u)));
    if (LimbPoseTexture && LimbPoseTextureWidth == DesiredWidth)
    {
        return;
    }

    UTexture2D* Tex = UTexture2D::CreateTransient(DesiredWidth, Rows, PF_A32B32G32R32F);
    if (!Tex)
    {
        return;
    }
    Tex->SRGB = false;
    Tex->CompressionSettings = TC_HDR_F32;
    Tex->Filter = TF_Nearest;
    Tex->AddressX = TA_Clamp;
    Tex->AddressY = TA_Clamp;
    Tex->LODGroup = TEXTUREGROUP_Pixels2D;
    Tex->NeverStream = true;
#if WITH_EDITORONLY_DATA
    Tex->MipGenSettings = TMGS_NoMipmaps;
#endif
    if (FTexturePlatformData* PlatformData = Tex->GetPlatformData())
    {
        if (PlatformData->Mips.Num() > 0)
        {
            FTexture2DMipMap& Mip = PlatformData->Mips[0];
            if (float* Pixels = static_cast<float*>(Mip.BulkData.Lock(LOCK_READ_WRITE)))
            {
                const int32 TotalFloats = DesiredWidth * Rows * 4;
                FMemory::Memzero(Pixels, static_cast<size_t>(TotalFloats) * sizeof(float));
                float* Row2 = Pixels + DesiredWidth * 8;
                float* Row3 = Pixels + DesiredWidth * 12;
                for (int32 i = 0; i < DesiredWidth; ++i)
                {
                    Row2[i * 4 + 3] = 1.0f; // Identity BaseQuat W
                    Row3[i * 4 + 2] = 1.0f; // Default DirUE +Z
                }
                Mip.BulkData.Unlock();
            }
        }
    }
    Tex->UpdateResource();

    LimbPoseTexture = Tex;
    LimbPoseTextureWidth = DesiredWidth;
    BindLimbPoseParameters();
}

void UTelperionTreeComponent::UpdateLimbPoseTexture(const TelperionLimbPose* Poses, uint32 PoseCount)
{
    EnsureLimbPoseTexture(PoseCount);
    if (!LimbPoseTexture || !LimbPoseTexture->GetResource() || LimbPoseTextureWidth <= 0)
    {
        return;
    }

    constexpr uint32 Rows = static_cast<uint32>(FTelperionDefaultMaterials::PoseTextureRows);
    const uint32 Width = static_cast<uint32>(LimbPoseTextureWidth);
    const uint32 RowBytes = Width * 4u * static_cast<uint32>(sizeof(float));
    const uint32 TotalBytes = RowBytes * Rows;
    float* PixelData = static_cast<float*>(FMemory::Malloc(TotalBytes));
    if (!PixelData)
    {
        return;
    }

    float* Row0 = PixelData;
    float* Row1 = PixelData + Width * 4u;
    float* Row2 = PixelData + Width * 8u;
    float* Row3 = PixelData + Width * 12u;
    float* Row4 = PixelData + Width * 16u;
    const uint32 ActiveCount = FMath::Min(PoseCount, Width);

    for (uint32 i = 0u; i < ActiveCount; ++i)
    {
        const TelperionLimbPose& Pose = Poses[i];
        const FVector RestUE = TelperionCoords::PositionToUE(Pose.base_rest);
        const FVector DefUE = TelperionCoords::PositionToUE(Pose.base_world);
        const FQuat BaseQ = TelperionCoords::QuatToUE(Pose.base_quat);
        const FVector DirUE = TelperionCoords::VectorToUE(Pose.dir);
        const FVector BendUE = TelperionCoords::AxialToUE(Pose.bend);

        Row0[i * 4u + 0u] = static_cast<float>(RestUE.X);
        Row0[i * 4u + 1u] = static_cast<float>(RestUE.Y);
        Row0[i * 4u + 2u] = static_cast<float>(RestUE.Z);
        Row0[i * 4u + 3u] = Pose.base_rest[3] * TelperionCoords::CmToMeters; // 1 / length_cm

        Row1[i * 4u + 0u] = static_cast<float>(DefUE.X);
        Row1[i * 4u + 1u] = static_cast<float>(DefUE.Y);
        Row1[i * 4u + 2u] = static_cast<float>(DefUE.Z);
        Row1[i * 4u + 3u] = Pose.base_world[3];

        Row2[i * 4u + 0u] = static_cast<float>(BaseQ.X);
        Row2[i * 4u + 1u] = static_cast<float>(BaseQ.Y);
        Row2[i * 4u + 2u] = static_cast<float>(BaseQ.Z);
        Row2[i * 4u + 3u] = static_cast<float>(BaseQ.W);

        Row3[i * 4u + 0u] = static_cast<float>(DirUE.X);
        Row3[i * 4u + 1u] = static_cast<float>(DirUE.Y);
        Row3[i * 4u + 2u] = static_cast<float>(DirUE.Z);
        Row3[i * 4u + 3u] = Pose.dir[3];

        Row4[i * 4u + 0u] = static_cast<float>(BendUE.X);
        Row4[i * 4u + 1u] = static_cast<float>(BendUE.Y);
        Row4[i * 4u + 2u] = static_cast<float>(BendUE.Z);
        Row4[i * 4u + 3u] = 0.0f;
    }
    for (uint32 i = ActiveCount; i < Width; ++i)
    {
        Row0[i * 4u + 0u] = 0.0f;
        Row0[i * 4u + 1u] = 0.0f;
        Row0[i * 4u + 2u] = 0.0f;
        Row0[i * 4u + 3u] = 0.0f;

        Row1[i * 4u + 0u] = 0.0f;
        Row1[i * 4u + 1u] = 0.0f;
        Row1[i * 4u + 2u] = 0.0f;
        Row1[i * 4u + 3u] = 0.0f;

        Row2[i * 4u + 0u] = 0.0f;
        Row2[i * 4u + 1u] = 0.0f;
        Row2[i * 4u + 2u] = 0.0f;
        Row2[i * 4u + 3u] = 1.0f;

        Row3[i * 4u + 0u] = 0.0f;
        Row3[i * 4u + 1u] = 0.0f;
        Row3[i * 4u + 2u] = 1.0f;
        Row3[i * 4u + 3u] = 0.0f;

        Row4[i * 4u + 0u] = 0.0f;
        Row4[i * 4u + 1u] = 0.0f;
        Row4[i * 4u + 2u] = 0.0f;
        Row4[i * 4u + 3u] = 0.0f;
    }

    FUpdateTextureRegion2D* Region = new FUpdateTextureRegion2D(0, 0, 0, 0, Width, Rows);
    LimbPoseTexture->UpdateTextureRegions(
        0,
        1u,
        Region,
        RowBytes,
        static_cast<uint32>(4u * sizeof(float)),
        reinterpret_cast<uint8*>(PixelData),
        [](uint8* InSrcData, const FUpdateTextureRegion2D* InRegions)
        {
            FMemory::Free(InSrcData);
            delete InRegions;
        }
    );
}

void UTelperionTreeComponent::RefreshMaterialInstances()
{
    bool bAnyChanged = false;
    auto EnsureMID = [&](
        UMaterialInterface* UserMat,
        UMaterialInterface* DefaultMat,
        TObjectPtr<UMaterialInstanceDynamic>& SlotMID,
        TWeakObjectPtr<UMaterialInterface>& SourceTracker,
        UPrimitiveComponent* TargetComp)
    {
        if (!TargetComp)
        {
            return;
        }
        UMaterialInterface* EffectiveSource = UserMat ? UserMat : DefaultMat;
        if (!EffectiveSource)
        {
            return;
        }
        if (!SlotMID || SourceTracker.Get() != EffectiveSource)
        {
            // Always give each component an independent MID so sibling trees and detached
            // pieces never clobber each other's LimbPoseTex bindings, while preserving all
            // caller-supplied parameter overrides on a passed-in MID.
            if (UMaterialInstanceDynamic* ExistingMID = Cast<UMaterialInstanceDynamic>(EffectiveSource))
            {
                UMaterialInterface* ParentMat = ExistingMID->Parent ? ExistingMID->Parent.Get() : DefaultMat;
                SlotMID = UMaterialInstanceDynamic::Create(ParentMat, this);
                if (SlotMID)
                {
                    SlotMID->CopyParameterOverrides(ExistingMID);
                }
            }
            else
            {
                SlotMID = UMaterialInstanceDynamic::Create(EffectiveSource, this);
            }
            SourceTracker = EffectiveSource;
            bAnyChanged = true;
        }
        if (SlotMID && TargetComp->GetMaterial(0) != SlotMID)
        {
            TargetComp->SetMaterial(0, SlotMID);
            bAnyChanged = true;
        }
    };

    UMaterialInterface* DefaultBark = BuiltInBarkMaterial
        ? BuiltInBarkMaterial.Get()
        : FTelperionDefaultMaterials::GetDefaultBarkMaterial();
    UMaterialInterface* DefaultFoliage = BuiltInFoliageMaterial
        ? BuiltInFoliageMaterial.Get()
        : FTelperionDefaultMaterials::GetDefaultFoliageMaterial();

    EnsureMID(
        BarkMaterial.Get(),
        DefaultBark,
        BarkMID,
        BarkMIDSource,
        GetActiveWoodComponent());
    EnsureMID(
        LeafMaterial.Get(),
        DefaultFoliage,
        LeafMID,
        LeafMIDSource,
        LeafInstances.Get());
    EnsureMID(
        FlowerMaterial.Get(),
        DefaultFoliage,
        FlowerMID,
        FlowerMIDSource,
        FlowerInstances.Get());

    ApplyProceduralMaterialParameters();
    if (bAnyChanged)
    {
        BindLimbPoseParameters();
    }
}

void UTelperionTreeComponent::ApplyProceduralMaterialParameters()
{
    if (bHasCachedUnifiedMaterial)
    {
        const TelperionUnifiedMaterialParams& U = CachedUnifiedMaterial;
        if (BarkMID && !BarkMaterial)
        {
            if (CachedBarkAtlasA)
            {
                BarkMID->SetTextureParameterValue(TEXT("BarkAtlasA"), CachedBarkAtlasA.Get());
            }
            if (CachedBarkAtlasB)
            {
                BarkMID->SetTextureParameterValue(TEXT("BarkAtlasB"), CachedBarkAtlasB.Get());
            }
            BarkMID->SetVectorParameterValue(TEXT("BarkReliefParams"),
                FLinearColor(U.ridge_scale, U.furrow_strength, U.mature_furrow_strength, U.depth_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkMaturityParams"),
                FLinearColor(U.mature_radius, U.mature_span, U.upper_bark_height, U.upper_bark_span));
            BarkMID->SetVectorParameterValue(TEXT("BarkMicroParams"),
                FLinearColor(U.bark_grain_scale, U.bark_grain_strength, U.bark_mottle_scale, U.bark_mottle_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkFinishParams"),
                FLinearColor(U.bark_roughness, U.roughness_detail, U.cavity_strength, U.bark_sky_occlusion));
            static const FName PeelNames[] = { TEXT("PeelFresh"), TEXT("PeelEarly"), TEXT("PeelLate"), TEXT("PeelZones") };
            for (int32 Row = 0; Row < 4; ++Row)
            {
                const float* V = Shedding[Row];
                BarkMID->SetVectorParameterValue(PeelNames[Row], FLinearColor(V[0], V[1], V[2], V[3]));
            }
            BarkMID->SetVectorParameterValue(TEXT("BarkSkinParams"),
                FLinearColor(U.bark_reflectance, U.lenticel_strength, U.peel_curl, U.lichen_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkLichenColor"),
                FLinearColor(U.lichen_rgb[0], U.lichen_rgb[1], U.lichen_rgb[2], U.directional_occlusion));
            BarkMID->SetVectorParameterValue(TEXT("BarkFissureTint"),
                FLinearColor(U.fissure_rgb[0], U.fissure_rgb[1], U.fissure_rgb[2], U.fissure_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkCrestTint"),
                FLinearColor(U.crest_rgb[0], U.crest_rgb[1], U.crest_rgb[2], U.crest_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkWeatheringTint"),
                FLinearColor(U.weathering_rgb[0], U.weathering_rgb[1], U.weathering_rgb[2], U.weathering_strength));
            BarkMID->SetVectorParameterValue(TEXT("BarkOrientationTint"),
                FLinearColor(U.orientation_rgb[0], U.orientation_rgb[1], U.orientation_rgb[2], U.orientation_strength));
        }

        auto ApplyUnifiedFoliage = [&](UMaterialInstanceDynamic* MID, bool bIsFlower)
        {
            if (!MID)
            {
                return;
            }
            if (CachedLeafAtlasA)
            {
                MID->SetTextureParameterValue(TEXT("LeafAtlasA"), CachedLeafAtlasA.Get());
            }
            if (CachedLeafAtlasB)
            {
                MID->SetTextureParameterValue(TEXT("LeafAtlasB"), CachedLeafAtlasB.Get());
            }
            const FLinearColor FrontCol = bIsFlower
                ? FLinearColor(U.petal_rgb[0], U.petal_rgb[1], U.petal_rgb[2], U.leaf_interior_darkening * 0.5f)
                : FLinearColor(U.leaf_front_rgb[0], U.leaf_front_rgb[1], U.leaf_front_rgb[2], U.leaf_interior_darkening);
            const FLinearColor BackCol = bIsFlower
                ? FLinearColor(U.petal_rgb[0] * 0.92f, U.petal_rgb[1] * 0.92f, U.petal_rgb[2] * 0.92f, U.leaf_crown_shade)
                : FLinearColor(U.leaf_back_rgb[0], U.leaf_back_rgb[1], U.leaf_back_rgb[2], U.leaf_crown_shade);
            MID->SetVectorParameterValue(TEXT("LeafFrontColor"), FrontCol);
            MID->SetVectorParameterValue(TEXT("LeafBackColor"), BackCol);
            MID->SetVectorParameterValue(TEXT("LeafDeadColor"),
                FLinearColor(U.leaf_dead_rgb[0], U.leaf_dead_rgb[1], U.leaf_dead_rgb[2], U.leaf_dead_progress));
            const FLinearColor TransCol = bIsFlower
                ? FLinearColor(U.petal_rgb[0] * 0.92f, U.petal_rgb[1] * 0.88f, U.petal_rgb[2] * 0.88f, 0.65f)
                : FLinearColor(U.leaf_transmission_rgb[0], U.leaf_transmission_rgb[1], U.leaf_transmission_rgb[2], U.leaf_transmission_strength);
            MID->SetVectorParameterValue(TEXT("LeafTransColor"), TransCol);
            MID->SetVectorParameterValue(TEXT("LeafMarginColor"),
                FLinearColor(U.leaf_margin_rgb[0], U.leaf_margin_rgb[1], U.leaf_margin_rgb[2], bIsFlower ? 0.0f : U.leaf_margin_width));
            MID->SetVectorParameterValue(TEXT("LeafOpticsParams"),
                FLinearColor(U.leaf_thickness, bIsFlower ? 0.25f : U.leaf_cuticle_gloss, U.leaf_reflectance, bIsFlower ? 0.0f : U.leaf_mottle_strength));
            MID->SetScalarParameterValue(TEXT("LeafBackPubescence"), bIsFlower ? 0.0f : LeafBackPubescence);
            MID->SetVectorParameterValue(TEXT("LeafOpticalExtra"),
                FLinearColor(U.leaf_diffuse_transmission, bIsFlower ? 0.0f : U.leaf_sheen,
                    bIsFlower ? 0.0f : BladeVariation[0], bIsFlower ? 0.0f : BladeVariation[1]));
            MID->SetVectorParameterValue(TEXT("LeafVariationParams"),
                FLinearColor(
                    bIsFlower ? -0.01f : U.leaf_hue_low,
                    bIsFlower ? 0.01f : U.leaf_hue_high,
                    bIsFlower ? -0.05f : U.leaf_brightness_low,
                    bIsFlower ? 0.05f : U.leaf_brightness_high));
            MID->SetScalarParameterValue(TEXT("IsFlowerOrgan"), bIsFlower ? 1.0f : 0.0f);
        };

        if (LeafMID && !LeafMaterial)
        {
            ApplyUnifiedFoliage(LeafMID.Get(), false);
        }
        if (FlowerMID && !FlowerMaterial)
        {
            ApplyUnifiedFoliage(FlowerMID.Get(), true);
        }
    }

    if (!bHasCachedPbrInfo)
    {
        return;
    }
    const TelperionProceduralPbrInfo& M = CachedPbrInfo;
    if (BarkMID && !BarkMaterial)
    {
        BarkMID->SetScalarParameterValue(TEXT("BarkFissureDepth"), M.bark_fissure_depth);
        BarkMID->SetScalarParameterValue(TEXT("BarkFurrowFreq"), M.bark_furrow_freq);
        BarkMID->SetScalarParameterValue(TEXT("BarkPlateAspect"), M.bark_plate_aspect);
        BarkMID->SetScalarParameterValue(TEXT("BarkLenticelStrength"), M.bark_lenticel_strength);
        BarkMID->SetScalarParameterValue(TEXT("BarkLenticelDensity"), M.bark_lenticel_density);
        BarkMID->SetScalarParameterValue(TEXT("BarkLenticelTint"), M.bark_lenticel_tint);
        BarkMID->SetScalarParameterValue(TEXT("BarkRoughnessMin"), M.bark_roughness_min);
        BarkMID->SetScalarParameterValue(TEXT("BarkRoughnessMax"), M.bark_roughness_max);
        BarkMID->SetScalarParameterValue(TEXT("BarkCreviceDarken"), M.bark_crevice_darken);
        BarkMID->SetScalarParameterValue(TEXT("BarkCrestLighten"), M.bark_crest_lighten);
        BarkMID->SetScalarParameterValue(TEXT("BarkMossStrength"), M.bark_moss_strength);
        BarkMID->SetScalarParameterValue(TEXT("BarkGrainStrength"), M.bark_grain_strength);
    }

    auto ApplyFoliageParams = [&](UMaterialInstanceDynamic* MID, bool bIsFlower)
    {
        if (!MID)
        {
            return;
        }
        MID->SetScalarParameterValue(TEXT("LeafVeinScale"), bIsFlower ? 3.0f : M.leaf_vein_scale);
        MID->SetScalarParameterValue(TEXT("LeafVeinContrast"), bIsFlower ? 0.18f : M.leaf_vein_contrast);
        MID->SetScalarParameterValue(TEXT("LeafTransmissionStrength"), bIsFlower ? 0.65f : M.leaf_transmission);
        const FLinearColor TransColor = bIsFlower
            ? FLinearColor(CachedFlowerColor.R * 0.9f, CachedFlowerColor.G * 0.85f, CachedFlowerColor.B * 0.85f, 1.0f)
            : FLinearColor(M.leaf_transmission_rgb[0], M.leaf_transmission_rgb[1], M.leaf_transmission_rgb[2], 1.0f);
        MID->SetVectorParameterValue(TEXT("LeafTransmissionColor"), TransColor);
        MID->SetScalarParameterValue(TEXT("LeafBaseRoughness"), bIsFlower ? 0.44f : M.leaf_roughness);
        MID->SetScalarParameterValue(TEXT("LeafHueVariation"), bIsFlower ? 0.015f : M.leaf_hue_var);
        MID->SetScalarParameterValue(TEXT("LeafValueVariation"), bIsFlower ? 0.06f : M.leaf_value_var);
    };

    if (LeafMID && !LeafMaterial)
    {
        ApplyFoliageParams(LeafMID.Get(), false);
    }
    if (FlowerMID && !FlowerMaterial)
    {
        ApplyFoliageParams(FlowerMID.Get(), true);
    }
}

void UTelperionTreeComponent::BindLimbPoseParameters()
{
    // When CPU pose fallback owns deformation, bind the 1x5 identity pose texture so
    // any WPO material (including default foliage alongside custom bark) produces exact
    // zero GPU displacement instead of double-deforming geometry.
    UTexture2D* IdentityTex = BuiltInIdentityPoseTexture
        ? BuiltInIdentityPoseTexture.Get()
        : FTelperionDefaultMaterials::GetIdentityPoseTexture();
    const bool bUseLiveGpuPose = !bUseCpuPoseFallback && LimbPoseTexture != nullptr && LimbPoseTextureWidth > 0;
    UTexture2D* Tex = bUseLiveGpuPose
        ? LimbPoseTexture.Get()
        : IdentityTex;
    const float WidthFloat = bUseLiveGpuPose
        ? static_cast<float>(LimbPoseTextureWidth)
        : 1.0f;
    auto BindOne = [&](UMaterialInstanceDynamic* MID)
    {
        if (MID && Tex)
        {
            MID->SetTextureParameterValue(TEXT("LimbPoseTex"), Tex);
            MID->SetScalarParameterValue(TEXT("LimbPoseTexWidth"), WidthFloat);
        }
    };
    BindOne(BarkMID.Get());
    BindOne(LeafMID.Get());
    BindOne(FlowerMID.Get());
}

void UTelperionTreeComponent::ApplyLimbPosesCpuFallback(const TelperionLimbPose* Poses, uint32 PoseCount)
{
    // Opt-in O(N_vertices + N_leaves) CPU deformation path for custom materials without LimbPoseTex WPO.
    const int32 VCount = FMath::Min(RestWoodVertices.Num(), DeformedWoodPositions.Num());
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
            WoodUV2,
            TArray<FVector2D>(),
            WoodColors,
            WoodTangents
        );
    }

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
}

void UTelperionTreeComponent::UpdateLimbCapsules(const TelperionLimbPose* Poses, uint32 PoseCount)
{
    const int32 CapCount = FMath::Min(CapsuleRefs.Num(), LimbCapsules.Num());
    for (int32 i = 0; i < CapCount; ++i)
    {
        UCapsuleComponent* Cap = LimbCapsules[i];
        if (!Cap)
        {
            continue;
        }
        FCapsuleRef& Ref = CapsuleRefs[i];
        const uint32 Lid = Ref.LimbId < PoseCount ? Ref.LimbId : 0u;
        float DefA[3], DefB[3];
        telperion_wind_deform_point(&Poses[Lid], Ref.A, DefA, nullptr);
        telperion_wind_deform_point(&Poses[Lid], Ref.B, DefB, nullptr);
        const FVector A_UE = TelperionCoords::PositionToUE(DefA);
        const FVector B_UE = TelperionCoords::PositionToUE(DefB);
        const FVector Mid = 0.5f * (A_UE + B_UE);
        const FVector Axis = B_UE - A_UE;
        const float SegLen = Axis.Size();
        const FQuat Rot = SegLen > KINDA_SMALL_NUMBER
            ? FQuat::FindBetweenNormals(FVector::UpVector, Axis / SegLen)
            : Ref.LastRotUE;

        if (FVector::DistSquared(Mid, Ref.LastLocUE) > CapsulePosEpsilonSqCm ||
            !Rot.Equals(Ref.LastRotUE, CapsuleRotEpsilon))
        {
            Cap->SetRelativeLocationAndRotation(Mid, Rot);
            Ref.LastLocUE = Mid;
            Ref.LastRotUE = Rot;
        }
    }
}

void UTelperionTreeComponent::ApplyLimbPosesToGeometry()
{
    if (bUseCpuPoseFallback != bCpuFallbackActive || bStaticWoodActive != (bUseStaticMeshWood && !bUseCpuPoseFallback))
    {
        EnsureRenderSubcomponents();
        PopulateVisualComponentsFromMesh();
    }

    const TelperionLimbPose* Poses = nullptr;
    uint32 PoseCount = 0;
    if (telperion_wind_limb_poses(Solver.Get(), &Poses, &PoseCount) != TELPERION_OK || PoseCount == 0)
    {
        return;
    }

    // O(N_limbs) GPU pose table update (< 0.05 ms/frame): zero per-frame vertex or ISM uploads.
    UpdateLimbPoseTexture(Poses, PoseCount);
    RefreshMaterialInstances();

    if (bUseCpuPoseFallback)
    {
        ApplyLimbPosesCpuFallback(Poses, PoseCount);
    }

    UpdateLimbCapsules(Poses, PoseCount);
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
    const int32 VCount = RestWoodVertices.Num();
    if (VCount > 0)
    {
        const bool bHaveCpuCache = bCpuFallbackActive && DeformedWoodPositions.Num() == VCount;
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
            const FRestWoodVertex& Rv = RestWoodVertices[i];
            const uint32 Lid = Rv.LimbId;
            if (IncludedLimbs.Num() > 0 && !IncludedLimbs.Contains(Lid))
            {
                continue;
            }
            FVector VertUE;
            if (bHaveCpuCache)
            {
                VertUE = DeformedWoodPositions[i];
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
    ActiveContactTimer = FMath::Max(ActiveContactTimer, 2.5f);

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
                DetachedActor->TreeComponent->BuiltInIdentityPoseTexture = BuiltInIdentityPoseTexture;
                DetachedActor->TreeComponent->BuiltInBarkMaterial = BuiltInBarkMaterial;
                DetachedActor->TreeComponent->BuiltInFoliageMaterial = BuiltInFoliageMaterial;
                DetachedActor->TreeComponent->bUseStaticMeshWood = bUseStaticMeshWood;
                DetachedActor->TreeComponent->bUseCpuPoseFallback = bUseCpuPoseFallback;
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
